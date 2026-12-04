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
session id: 01a23f42-04a9-7cc0-bd0d-52eca0d88c37
--------
user
Adversarial review, round 27. The stock oracle run succeeded in the same guest (reports/blackwell-gb202-oracle-analysis.md, log reports/blackwell-gb202-oracle-serial.log): INIT_DONE result 0, rmmod OK. We then fixed our GSP_SET_SYSTEM_INFO to match stock. Review only these changes against stock /home/darask/src/open-gpu-kernel-modules-595.99.02 and the capture: (1) src/nvidia/src/gpu/gsp_sysinfo_595.rs for_host/encode: GB20x config mirror 0x92000/0x1000, cpl_atomics_mask from DEVCAP2 bits 7/8/9, pf0DeviceControl2Reg 0, HDMI FRL and window-channel defaults 1, ACPI 'methods absent' encoding (bValid 0xa0=1, dod.status 0xa4=0xffff, len 0xa8=0x40, jt.status 0xec=0x59, caps.status 0x33c=0x59), clPdbProperties and upstreamAddressValid; is any of it wrong on bare metal (non-VFIO) hosts, where stock would fill chipset/ACPI from real tables? (2) kernel-open/nvidia/pci_adapter.c nv_rs_pci_host_info: link_cap, device_caps2, flr_supported now read with pci_read_config_dword at fixed GB20x offsets 0x6c, 0x84, 0x64 bit 28 instead of pcie_capability helpers; correct for GB202 on bare metal and in the guest? Any risk for non-GB20x users of this struct? (3) the tests for_host_matches_the_stock_oracle_capture_byte_for_byte (src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs) and r595_gb202_wpr_meta_matches_the_stock_oracle_capture (src/nvidia/src/gpu/gsp_transport.rs): do they actually prove parity, what do they exclude. (4) Anything else in the capture (tools/blackwell/oracle_diff.py output) that still differs from what our R595 path sends at boot (e.g. LibOS args, FMC boot params, registry built in the guest with PreserveVideoMemoryAllocations), that could still make GSP-RM fail INIT_DONE. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for preparing a gate-on attempt 3 build.
codex
I’ll trace the changed fields to their stock producers, check what the two tests actually compare, and review the remaining boot payloads against the capture. I’ll keep the review read-only and offline.
exec
/bin/bash -lc "rg -n 'nv_rs_pci_host_info|device_caps2|flr_supported|wpr_meta_matches_the_stock|for_host_matches_the_stock' kernel-open src && cat reports/blackwell-gb202-oracle-analysis.md" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'cat tools/blackwell/oracle_diff.py && ls /home/darask/src/open-gpu-kernel-modules-595.99.02 && cat docs/PARITY_AND_UNLOCKS.md | head -70' in /mnt/6tb/nvdriver
 succeeded in 0ms:
#!/usr/bin/env python3
"""Compare the stock 595.99.02 init payloads (oracle guest, NVORACLE dumps) with ours.

    oracle_diff.py reports/blackwell-gb202-oracle-serial.log

Read-only. The oracle module (tools/blackwell/build_gb202_oracle_initramfs.sh) dumps every
early command-queue element as sent ("NVORACLE tx <n> len <l> fn <f>" + 32-byte hex lines)
and the GspFwWprMeta ("NVORACLE wpr <off> <hex>"). This prints:
  - the init RPCs stock sends, in order (ours: GSP_SET_SYSTEM_INFO 0x48, SET_REGISTRY 0x49);
  - GspSystemInfo (595 layout, src/nvidia/src/gpu/gsp_sysinfo_595.rs) field by field,
    flagging fields stock sets non-zero that `GspSystemInfo595::for_host` leaves at zero;
  - the packed registry, against NV_PARMS_595 + defaults (src/nvidia/src/gpu/gsp_registry_595.rs);
  - the WPR meta hex.
"""
from __future__ import annotations

import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ELEM_HDR = 0x30   # GSP_MSG_QUEUE_ELEMENT header (gsp_queues::QUEUE_ELEMENT_HDR_SIZE)
RPC_HDR = 0x20    # rpc_message_header_v
FUNCS = {0x48: "GSP_SET_SYSTEM_INFO", 0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}

# (offset, size, name) in GspSystemInfo (595), from GspSystemInfo595::encode.
SYSINFO = [
    (0x00, 8, "gpuPhysAddr"), (0x08, 8, "gpuPhysFbAddr"), (0x10, 8, "gpuPhysInstAddr"),
    (0x18, 8, "gpuPhysIoAddr"), (0x20, 8, "nvDomainBusDeviceFunc"),
    (0x28, 8, "simAccessBufPhysAddr"), (0x30, 8, "notifyOpSharedSurfacePhysAddr"),
    (0x38, 8, "pcieAtomicsOpMask"), (0x40, 8, "consoleMemSize"), (0x48, 8, "maxUserVa"),
    (0x50, 4, "pciConfigMirrorBase"), (0x54, 4, "pciConfigMirrorSize"),
    (0x58, 4, "PCIDeviceID"), (0x5c, 4, "PCISubDeviceID"), (0x60, 4, "PCIRevisionID"),
    (0x64, 4, "pcieAtomicsCplDeviceCapMask"), (0x68, 1, "oorArch"),
    (0x70, 8, "clPdbProperties"), (0x78, 4, "Chipset"), (0x7c, 1, "bGpuBehindBridge"),
    (0x7d, 1, "bFlrSupported"), (0x7e, 1, "b64bBar0Supported"), (0x7f, 1, "bMnocAvailable"),
    (0x80, 4, "chipsetL1ssEnable"), (0x84, 1, "bUpstreamL0sUnsupported"),
    (0x85, 1, "bUpstreamL1Unsupported"), (0x86, 1, "bUpstreamL1PorSupported"),
    (0x87, 1, "bUpstreamL1PorMobileOnly"), (0x88, 1, "bSystemHasMux"),
    (0x89, 1, "upstreamAddressValid"),
    (0x8a, 2, "FHBBusInfo.deviceID"), (0x8c, 2, "FHBBusInfo.vendorID"),
    (0x8e, 2, "FHBBusInfo.subdeviceID"), (0x90, 2, "FHBBusInfo.subvendorID"),
    (0x92, 1, "FHBBusInfo.revisionID"),
    (0x94, 2, "chipsetIDInfo.deviceID"), (0x96, 2, "chipsetIDInfo.vendorID"),
    (0x98, 2, "chipsetIDInfo.subdeviceID"), (0x9a, 2, "chipsetIDInfo.subvendorID"),
    (0x9c, 1, "chipsetIDInfo.revisionID"),
    (0x344, 4, "hypervisorType"), (0x348, 2, "virtualConfigBits"), (0x34a, 1, "bIsPassthru"),
    (0x350, 8, "sysTimerOffsetNs"), (0x358, 4, "gspVFInfo.totalVFs"),
    (0x35c, 4, "gspVFInfo.firstVFOffset"), (0x360, 8, "gspVFInfo.FirstVFBar0Address"),
    (0x368, 8, "gspVFInfo.FirstVFBar1Address"), (0x370, 8, "gspVFInfo.FirstVFBar2Address"),
    (0x378, 1, "gspVFInfo.b64bitBar0"), (0x379, 1, "gspVFInfo.b64bitBar1"),
    (0x37a, 1, "gspVFInfo.b64bitBar2"), (0x380, 1, "bIsPrimary"),
    (0x381, 1, "bIsUnixHdmiFrlComplianceEnabled"), (0x382, 1, "isGridBuild"),
    (0x384, 4, "pcieLinkCap"), (0x388, 4, "gridBuildCsp"),
    (0x38c, 1, "bPreserveVideoMemoryAllocations"), (0x38d, 1, "bTdrEventSupported"),
    (0x38e, 1, "bFeatureStretchVblankCapable"),
    (0x38f, 1, "bEnableDynamicGranularityPageArrays"), (0x390, 1, "bClockBoostSupported"),
    (0x398, 8, "hostPageSize"), (0x3a0, 1, "bIsCmcBasedHws"), (0x3a1, 1, "bGspNocatEnabled"),
    (0x3a2, 1, "bS0ixSupport"), (0x3a3, 1, "bWindowChannelAlwaysMapped"),
    (0x3a4, 4, "pciePowerControlValue"), (0x3a8, 1, "bPciePowerControlPresent"),
    (0x3ac, 4, "pf0DeviceControl2Reg"),
]
SYSINFO_BYTES = 0x3b0
ACPI = (0x9e, 0x344)  # acpiMethodData and padding: always zero in ours
# Our value for each field (GspSystemInfo595::for_host + the boot path in a KVM guest):
# an int is a fixed policy value (compared with stock), "host" is derived from the
# device/OS (shown, compared by eye with the guest config dump), anything else is 0.
OURS = {
    "gpuPhysAddr": "host", "gpuPhysFbAddr": "host", "gpuPhysInstAddr": "host",
    "nvDomainBusDeviceFunc": "host", "maxUserVa": "host",
    "notifyOpSharedSurfacePhysAddr": "host", "PCIDeviceID": "host",
    "PCISubDeviceID": "host", "PCIRevisionID": "host", "bFlrSupported": "host",
    "b64bBar0Supported": "host", "sysTimerOffsetNs": "host", "bIsPrimary": "host",
    "pcieLinkCap": "host", "bPreserveVideoMemoryAllocations": 0,
    "bClockBoostSupported": "host", "hostPageSize": "host", "pf0DeviceControl2Reg": 0,
    "pciConfigMirrorBase": 0x92000, "pciConfigMirrorSize": 0x1000,
    "pcieAtomicsCplDeviceCapMask": "host", "bIsUnixHdmiFrlComplianceEnabled": 1,
    "bWindowChannelAlwaysMapped": 1,
    "oorArch": 0, "clPdbProperties": (1 << 17) | (1 << 32), "upstreamAddressValid": 1,
    "hypervisorType": 3, "bIsPassthru": 1,
}
# The registry we send, in packed order: nv_parms reversed, then the per-GPU Unix keys.
PER_GPU = [("RMForcePcieConfigSave", 1), ("RMSecBusResetEnable", 1)]


class Incomplete(Exception):
    pass


# The guest's terminal stages (build_gb202_oracle_initramfs.sh).
STAGES = {"open_ok", "open_fail", "open_timeout", "node", "probe", "insmod", "no_gpu", "none"}


def one_copy(text: str) -> str:
    """The guest's dmesg block: exactly one copy of every kernel line (the serial console
    shows them a second time, interleaved)."""
    lines = text.split("\n")
    begins = [i for i, l in enumerate(lines) if l.strip() == "GB202_ORACLE_DMESG_BEGIN"]
    ends = [i for i, l in enumerate(lines) if l.strip() == "GB202_ORACLE_DMESG_END"]
    if len(begins) != 1 or len(ends) != 1 or begins[0] > ends[0]:
        raise Incomplete(f"guest dmesg markers: {len(begins)} BEGIN, {len(ends)} END "
                         "(expected exactly one of each, in order)")
    return "\n".join(lines[begins[0] + 1:ends[0]])


def parse(path: str):
    raw = open(path, errors="replace").read()
    marks = [l for l in raw.split("\n") if "GB202_ORACLE_STAGE" in l]
    stages = re.findall(r"^GB202_ORACLE_STAGE=(\w+)\s*$", raw, re.M)
    if len(marks) != 1 or len(stages) != 1 or stages[0] not in STAGES:
        raise Incomplete(f"stage markers {marks!r}: expected exactly one of {sorted(STAGES)}")
    text = one_copy(raw)
    msgs: dict[int, dict] = {}
    for m in re.finditer(r"NVORACLE tx (\d+) len (\d+) fn 0x([0-9a-f]+) seq (\d+) gpu ([0-9a-f]+)",
                         text):
        n = int(m.group(1))
        if n in msgs:
            raise Incomplete(f"message {n} announced twice")
        msgs[n] = {"len": int(m.group(2)), "fn": int(m.group(3), 16), "seq": int(m.group(4)),
                   "gpu": int(m.group(5), 16), "data": {}}
    for m in re.finditer(r"NVORACLE (\d+) ([0-9a-f]{5}) ([0-9a-f]{64})", text):
        n = int(m.group(1))
        if n not in msgs:
            raise Incomplete(f"dump line for unannounced message {n}")
        off = int(m.group(2), 16)
        if off in msgs[n]["data"]:
            raise Incomplete(f"message {n}: repeated dump line at 0x{off:x}")
        msgs[n]["data"][off] = bytes.fromhex(m.group(3))
    out = []
    for n in sorted(msgs):
        m = msgs[n]
        want = list(range(0, m["len"], 32))
        if sorted(m["data"]) != want:
            raise Incomplete(f"message {n}: dump offsets {len(m['data'])} vs {len(want)} expected")
        buf = b"".join(m["data"][o] for o in want)[:m["len"]]
        if len(buf) < ELEM_HDR + RPC_HDR:
            raise Incomplete(f"message {n}: {len(buf)} bytes, shorter than both headers")
        # GSP_MSG_QUEUE_ELEMENT.seqNum (+0x24); rpc_message_header_v: length (+8), function (+12).
        wire_seq = struct.unpack_from("<I", buf, 0x24)[0]
        length, fn_hdr = struct.unpack_from("<II", buf, ELEM_HDR + 8)
        if fn_hdr != m["fn"] or ELEM_HDR + length != m["len"] or wire_seq != m["seq"]:
            raise Incomplete(f"message {n}: wire fn 0x{fn_hdr:x}/len {length}/seq {wire_seq} "
                             f"disagree with the announcement (fn 0x{m['fn']:x}, "
                             f"len {m['len']}, seq {m['seq']})")
        out.append((n, m["fn"], buf, m["seq"], m["gpu"]))
    wpr_lines: dict[int, bytes] = {}
    for m in re.finditer(r"NVORACLE wpr ([0-9a-f]{3}) ([0-9a-f]{64})", text):
        off = int(m.group(1), 16)
        if off in wpr_lines:
            raise Incomplete(f"WPR meta: repeated line at 0x{off:x}")
        wpr_lines[off] = bytes.fromhex(m.group(2))
    wpr = None
    if wpr_lines:
        if sorted(wpr_lines) != list(range(0, 256, 32)):
            raise Incomplete(f"WPR meta: offsets {sorted(wpr_lines)} are not 0..0xe0")
        wpr = b"".join(wpr_lines[o] for o in range(0, 256, 32))
    # Each INIT_DONE line: the marker exactly once, and the record from it to the end of the
    # line exact (whatever prefix the kernel and NV_PRINTF put before it).
    raw_initdone = [l for l in text.split("\n") if "NVORACLE initdone" in l]
    initdone = []
    for l in raw_initdone:
        rec = l[l.index("NVORACLE initdone"):].rstrip("\r")  # serial CRLF only
        m = re.fullmatch(r"NVORACLE initdone result 0x([0-9a-f]+) private 0x([0-9a-f]+)", rec)
        if l.count("NVORACLE") != 1 or m is None:
            raise Incomplete(f"malformed INIT_DONE line {l!r}")
        initdone.append(m.groups())
    if len(initdone) > 1:
        raise Incomplete(f"{len(initdone)} INIT_DONE results (expected at most one)")
    return out, wpr, (initdone[0] if initdone else None), stages[0]


def payloads(msgs):
    """Each init RPC's full payload, with following CONTINUATION_RECORDs appended."""
    gpus = {m[4] for m in msgs}
    if len(gpus) != 1:
        raise Incomplete(f"messages from {len(gpus)} GPUs; expected one")
    full: list[list] = []
    prev_seq = None
    for n, fn, buf, seq, _ in msgs:
        body = buf[ELEM_HDR + RPC_HDR:]
        # Every captured init record directly follows the previous one in queue order.
        if prev_seq is not None and seq != prev_seq + 1:
            raise Incomplete(f"record {n} (seq {seq}) does not follow seq {prev_seq}")
        if fn == 0x47:
            if not full:
                raise Incomplete(f"continuation {n} without a preceding init RPC")
            full[-1][1] += body
        else:
            full.append([fn, bytearray(body)])
        prev_seq = seq
    return [(fn, bytes(b)) for fn, b in full]


def registry_ours() -> list[tuple[str, int]]:
    src = (ROOT / "src/nvidia/src/gpu/gsp_registry_595.rs").read_text()
    names = re.findall(r'^\s+"(\w+)",$', src.split("NV_PARMS_595_DEFAULTS")[0], re.M)
    vals_src = src.split("NV_PARMS_595_DEFAULTS: [u32; 37] = [")[1].split("];")[0]
    try:
        vals = [0xffffffff if v.strip() == "!0" else int(v.strip(), 0)
                for v in re.findall(r"^\s+([^,]+),", vals_src, re.M)]
    except ValueError as e:
        raise Incomplete(f"unparseable Rust registry default: {e}") from e
    if len(names) != 37 or len(vals) != 37:
        raise Incomplete("could not read NV_PARMS_595 / defaults from the Rust source")
    return list(reversed(list(zip(names, vals)))) + PER_GPU


def registry_stock(r: bytes) -> list[tuple[str, int, int, int]]:
    if len(r) < 8:
        raise Incomplete("registry shorter than its header")
    size, count = struct.unpack_from("<II", r, 0)
    if size != len(r) or 8 + 16 * count > size:
        raise Incomplete(f"registry header size {size}/count {count} vs {len(r)} bytes sent")
    out = []
    for i in range(count):
        name_off, typ, val, length = struct.unpack_from("<IB3xII", r, 8 + 16 * i)
        end = r.find(b"\0", name_off, size)
        if not 8 + 16 * count <= name_off < size or end < 0:
            raise Incomplete(f"registry entry {i}: name offset 0x{name_off:x} out of bounds")
        try:
            name = r[name_off:end].decode("ascii")
        except UnicodeDecodeError as e:
            raise Incomplete(f"registry entry {i}: name is not ASCII") from e
        out.append((name, typ, val, length))
    return out


def main(path: str) -> int:
    try:
        return compare(path)
    except (Incomplete, struct.error, UnicodeDecodeError, IndexError) as e:
        print("INCOMPLETE ORACLE EVIDENCE:", e)
        return 2


def compare(path: str) -> int:
    msgs, wpr, initdone, st = parse(path)
    print("stage:", st, "| stock INIT_DONE:",
          f"result 0x{initdone[0]} private 0x{initdone[1]}" if initdone else "missing")
    if st == "open_ok" and (initdone is None or int(initdone[0], 16) != 0):
        raise Incomplete("open_ok needs exactly one INIT_DONE with result 0")
    if not msgs:
        if st in ("open_ok", "open_fail", "open_timeout"):
            raise Incomplete("the open ran but no init RPC was captured")
        print("stock stopped before booting GSP; nothing to compare")
        return 2
    full = payloads(msgs)
    fns = [fn for fn, _ in full]
    for need in (0x48, 0x49):
        if fns.count(need) != 1:
            raise Incomplete(f"init RPC 0x{need:x} ({FUNCS[need]}) captured {fns.count(need)}x")
    if wpr is None:
        raise Incomplete("no WPR meta dump")
    print("init RPCs stock sent:", ", ".join(f"0x{fn:x} {FUNCS.get(fn, '?')} ({len(b)} B)"
                                                 for fn, b in full))
    diffs = 0
    for fn, body in full:
        if fn == 0x48:
            if len(body) != SYSINFO_BYTES:
                raise Incomplete(f"GspSystemInfo is {len(body)} bytes, expected {SYSINFO_BYTES}")
            print("\n-- GspSystemInfo: stock vs ours (* = differs from our policy value) --")
            for off, size, name in SYSINFO:
                v = int.from_bytes(body[off:off + size], "little")
                ours = OURS.get(name, 0)
                if ours == "host":
                    print(f"   0x{off:03x} {name:38} 0x{v:x}   ours: host-derived")
                    continue
                mark = "*" if v != ours else " "
                diffs += mark == "*"
                print(f" {mark} 0x{off:03x} {name:38} 0x{v:x}   ours: 0x{ours:x}")
                if name == "clPdbProperties" and v != ours:
                    print(f"      bits stock only: {[b for b in range(64) if (v & ~ours) >> b & 1]},"
                          f" ours only: {[b for b in range(64) if (ours & ~v) >> b & 1]}")
            # Ours: stock's "no ACPI methods" cache (GspSystemInfo595::acpi_methods_absent).
            want = bytearray(SYSINFO_BYTES)
            want[0xa0] = 1
            struct.pack_into("<III", want, 0xa4, 0xffff, 0x40, 0)
            struct.pack_into("<I", want, 0xec, 0x59)
            struct.pack_into("<I", want, 0x33c, 0x59)
            bad = [i for i in range(*ACPI) if body[i] != want[i]]
            diffs += bool(bad)
            print(f" {'*' if bad else ' '} 0x{ACPI[0]:03x}..0x{ACPI[1]:03x} acpiMethodData: "
                  + (f"differs at {[hex(i) for i in bad[:8]]}" if bad else "as ours (no methods)"))
        if fn == 0x49:
            stock = registry_stock(body)
            ours = registry_ours()
            print(f"\n-- registry, packed order: stock {len(stock)} entries, ours {len(ours)} --")
            for i in range(max(len(stock), len(ours))):
                sv = stock[i] if i < len(stock) else None
                ou = ours[i] if i < len(ours) else None
                s_txt = "-" if sv is None else (
                    f"{sv[0]}=0x{sv[2]:x}" if sv[1] == 1 and sv[3] == 4
                    else f"{sv[0]} type {sv[1]} len {sv[3]} val/off 0x{sv[2]:x}")
                o_txt = "-" if ou is None else f"{ou[0]}=0x{ou[1]:x}"
                same = sv is not None and ou is not None and sv[1] == 1 and sv[3] == 4 \
                    and (sv[0], sv[2]) == ou
                diffs += not same
                print(f" {' ' if same else '*'} {i:2} stock {s_txt:52} ours {o_txt}")
    print("\n-- GspFwWprMeta (stock; compare with ours at the same handoff) --")
    for off in range(0, 256, 8):
        print(f"  0x{off:02x} 0x{int.from_bytes(wpr[off:off + 8], 'little'):016x}")
    print(f"\n{diffs} difference(s) in policy fields and registry")
    return 1 if diffs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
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
# GPU Support Matrix, Verified Parity & Unlocked Restrictions

This document contains the full technical comparison tables for `nvdriver` (`nvidia_rs.ko`) against the stock closed-source NVIDIA **580.178.04** Linux kernel driver (and **620.70.06** GSP-RM for Turing–Blackwell–Rubin).

For the high-level overview and quick start, see [README.md](../README.md). For the full reverse-engineering report with disassembly and `.rodata` addresses, see [reports/nvidia-580-artificial-restrictions-rea.md](../reports/nvidia-580-artificial-restrictions-rea.md) and [docs/blog-nvidia-artificial-restrictions.md](blog-nvidia-artificial-restrictions.md).

---

## GPU Architecture Support Matrix

Comparison of all **43 discrete GPU chip tuples** in NVIDIA **580.178.04** (`src/nvidia/src/gpu/chip_arch.rs`) plus **Rubin (`GR100`)** against `nvidia_rs.ko`:

| Architecture Family | `PMC_BOOT_42` Arch | Representative GPUs (580.178.04 / 620.70.06) | Boot Path | MMU Format | Original NVIDIA Driver | `nvidia_rs.ko` Status |
|---|---|---|---|---|---|---|
| **Maxwell 1** | `0x11` | GM107, GM108 (GTX 750/750 Ti, Quadro K620/K2200) | Pre-GSP | V1 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Maxwell 2** | `0x12` | GM200, GM204, GM206 (GTX 960–980 Ti, Titan X, Tesla M40/M60) | Pre-GSP | V1 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Pascal** | `0x13` | GP100, GP102, GP104, GP106, GP107, GP108 (Tesla P100/P40/P4, GTX 1050–1080 Ti) | Pre-GSP | V2 | Supported | **HAL + Unicorn-verified offline** *(untested on physical silicon)* |
| **Volta** | `0x14` | **GV100 (Tesla V100 PCIe / SXM2 16GB & 32GB, Quadro GV100, Titan V)** | Pre-GSP | V2 | Supported | **LIVE PHYSICAL SILICON VERIFIED (0-diff)** on 8× V100-SXM2-32GB |
| **Turing** | `0x16` | TU102, TU104, TU106, TU116, TU117 (Tesla T4, RTX 2060–2080 Ti, GTX 1650–1660 Ti) | GSP-RM (`gsp_tu10x.bin`) | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Ampere** | `0x17` | GA100 (`gsp_tu10x.bin`), GA102–GA107 (`gsp_ga10x.bin`) (A100, A10/A30/A40, RTX 3050–3090 Ti) | GSP-RM | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Hopper** | `0x18` | GH100 (H100, H200) | GSP-RM (`gsp_ga10x.bin`) | V3 | Supported | **GSP-RM loader + MMU V3 + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Ada Lovelace** | `0x19` | AD102–AD107 (L4, L40/L40S, RTX 4060–4090, RTX 6000 Ada) | GSP-RM (`gsp_ga10x.bin`) | V2 | Supported | **GSP-RM loader + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Blackwell 1** | `0x1a` | GB100, GB102, GB10B (B100, B200, GB200) | GSP-RM (`gsp_ga10x.bin`) | V3 | Supported | **GSP-RM loader + MMU V3 + HALs wired & Unicorn-verified offline** *(untested on physical silicon)* |
| **Blackwell 2** | `0x1b` | GB202, GB203, GB205, GB206, GB207, GB20B (RTX 5070–5090, RTX PRO Blackwell) | GSP-RM (`620.70.06` MCTP/NVDM default, `580` compat) | V3 | Supported | **GSP-RM 620.70.06 loader + MMU V3 + HALs wired & verified offline** *(untested on physical silicon)* |
| **Rubin** | `0x1c` | GR100 | GSP-RM (`620.70.06` MCTP/NVDM) | V3 | Supported (620.x) | **Arch profile + GSP-RM 620.70.06 wired & verified offline** *(untested on physical silicon)* |
| **Tegra SoC** | `soc != 0` | T194 / T234 / T264 (Jetson Orin / Thor) | SoC | — | Tegra builds | **Not supported** (x86_64 discrete PCIe driver only) |

---

## Verified Workloads & Subsystem Parity (GV100 Tesla V100)

All live hardware workloads below were verified side-by-side against stock NVIDIA **580.178.04** on **8× physical Tesla V100-SXM2-32GB (256 GiB VRAM)** inside disposable VFIO QEMU/KVM VMs and bare-metal Linux:

| Subsystem / Workload | Verification Scope | Result vs. Stock 580.178.04 |
|---|---|---|
| **CUDA Parity Suite v19** (`tools/cuda_parity_suite.c`) | 77/77 keys: cuBLAS, cuBLASLt, cuFFT 1D/2D, cuRAND, cuSPARSE, cuSOLVER, NVRTC, VMM, Graphs, Streams, Events, IPC, Managed Memory, Multi-Process, Multi-Context | **0 diffs** (built-in UVM & stock `nvidia-uvm.ko`), `clean_unload: true` |
| **PyTorch 2.5.1+cu124 + cuDNN 9.1.0 + NCCL 2.21.5** (`tools/pytorch_nccl_cudnn_parity.py`) | 1-GPU, 4-GPU & **8-GPU (256 GiB VRAM)** FP32/FP16 GEMM, cuDNN Conv2d/BatchNorm fwd+bwd, Transformer autograd + AdamW, CUDA Graphs, NCCL AllReduce/Broadcast/AllGather/ReduceScatter + DDP | **0 diffs** on all single-GPU & NCCL collectives (`310.98 s` vs `320.75 s` stock; built-in UVM & stock `nvidia-uvm.ko`), `clean_unload: true` |
| **`llama.cpp` (CUDA 12.9.1 `sm_70`)** (`tools/llama_cpp_parity.py`) | 1-GPU, 4-GPU & **8-GPU (256 GiB VRAM)** `SmolLM2-135M-Instruct-Q4_K_M.gguf` greedy decoding (62 CUDA graphs reused) | **0 diffs** (`output_digest: 8b37b2fb5d2a89a6`, built-in UVM & stock `nvidia-uvm.ko`), `clean_unload: true` |
| **8-GPU DDP Transformer Training** (`tools/cuda_ddp_training_parity.c`) | All 8 V100-SXM2-32GB (256 GiB VRAM), FP16/FP32 Tensor Cores, Direct PCIe P2P Ring | **0 diffs** (`4.041173 -> 0.005082`, identical FP32 weights across all 8 GPUs), `clean_unload: true` |
| **Hardware PCIe P2P Mailbox** (`tools/cuda_p2p_cyclic_read_stress.c`) | `NV50_P2P` + `NV_MMU_VER2_PTE_APERTURE_PEER_MEMORY` 4-GPU simultaneous cyclic reads + 8×8 all-to-all P2P (56/56 directed pairs, up to `10.10 GB/s` same-switch Gen3 ×16 with ACS off) | **0 diffs**, `0` timeouts, `0` mismatches |
| **Hardware MMU Fault & GR Reset RC Recovery** (`tools/cuda_rc_recovery_parity.c`) | Illegal address (`CUDA_ERROR_ILLEGAL_ADDRESS = 700`), Xid 31, synchronous GR reset + ACR reload + post-fault recovery | **0 diffs**, `clean_unload: true` |
| **NVML / `nvidia-smi -q`** | Full telemetry, UUID, PCIe, clocks, power, temp, memory, ECC, processes | **0 gaps**, `clean_unload: true` |
| **Stock `nvidia-uvm.ko` Bridge** (`kernel-open/uvm_bridge/`) | `76/76` exact `CONFIG_MODVERSIONS` CRCs (`tools/check_uvm_symbol_conformance.py`) | **76/76 PASS**, runs PyTorch/NCCL/`llama.cpp`/Parity Suite live |
| **Stock `nvidia-modeset.ko` + `nvidia-drm.ko` Bridge** (`kernel-open/modeset_bridge/`) | `1/1` exact `CONFIG_MODVERSIONS` CRC (`nvidia_get_rm_ops: 0xfb08ecf0`) | **1/1 PASS**, loads unmodified and registers `/dev/nvidia-modeset`, `/dev/dri/card0`, `/dev/dri/renderD128` |
| **NVDEC / NVENC Bitstream Decode & Encode & NVLink** (`tools/cuda_nvdec_nvenc_bitstream_parity.c`) | Unmodified `libnvidia-encode.so.580.178.04` (H.264 & HEVC encode) + `libnvcuvid.so.580.178.04` (H.264 & HEVC decode to NV12) + 6-link NVLink telemetry | **0 diffs** — H.264 (`99a9bcff0644602a` / `6f6d951ec8669c51`) & HEVC (`eaa211769a4c85cf` / `87d6520c3070f9df`), `clean_unload: true` |
| **Unbounded Dynamic RM & UVM Kernel Storage** (`tools/cuda_rm_dynamic_scale_stress.c`) | 3,200 simultaneous 2 MiB VRAM allocations (6.4 GiB), 72 contexts, 3,456 streams, 13,824 events | **0 diffs** (`0xf6b741e847e6f028`), `0` slab leaks, `clean_unload: true` |
| **S3/S4 PM, RTD3, SIGKILL & Xid 31 Soak (1, 4 & 8 GPUs)** (`tools/cuda_soak_fault_lifecycle_test.c`) | Full `dev_pm_ops` suspend/resume/RTD3 + 1/4/8-GPU multi-process soak + mid-kernel `SIGKILL` + Xid 31 fault recovery + 3× `insmod`/`rmmod` reload cycles | **0 diffs** (`gpu_count: 8`, `sigkill_recovered: true`, `xid31_recovered: true`, `digest: 0xbb65933d`), `clean_unload: true` |
| **RM Control Table** (`src/nvidia/src/rmapi/`) | **`2,096 / 2,096` (100.0%)** 580.178.04 controls registered & multi-state Unicorn binary-oracle verified (`6,288` multi-state cases, `0` diffs) | **119/119** `mock_gv100_diff.py` PASS + **19/19** `oracle_gsp_620.py` PASS |
| **GV100 First-Open Engine Coverage** (`reports/first-open-coverage.json`) | Faithful `pre_init` → `init` → `load` pass callbacks | **184 / 192 (95.8%)** connected & verified |

---

## Head-to-Head Performance Benchmark (GV100 Tesla V100-SXM2-32GB)

Measured on the exact same physical Tesla V100-SXM2-32GB (`0000:b3:00.0`) inside identical disposable VFIO VMs using [tools/perf_bench.py](../tools/perf_bench.py):

| Benchmark | Proprietary `580.178.04` (`877.5 MHz` HBM2) | `nvdriver` P0 (`877.5 MHz` HBM2) | **`nvdriver` Default** (`1425 MHz` GPC + `1380 MHz` XBAR + `1410 MHz` SYS + **`1107 MHz` HBM2**) | `nvdriver` Default vs. Proprietary |
|---|---:|---:|---:|---:|
| **PyTorch STREAM Triad** (768 MiB) | `821.85 GB/s` | `831.78 GB/s` | **`1,040.75 GB/s`** | **+26.6% (>1 TB/s!)** |
| **HBM2 D2D Copy** (512 MiB) | `819.01 GB/s` | `817.51 GB/s` | **`1,018.28 GB/s`** | **+24.3% (>1 TB/s!)** |
| **FP16 Tensor Core GEMM** (8192³) | `97.69 TFLOPS` | `103.39 TFLOPS` | **`106.82 TFLOPS`** | **+9.3% faster** |
| **Memory-Bound LayerNorm + GELU** | `2.612 ms` | `2.636 ms` | **`2.130 ms`** | **1.23× faster (-18.5%)** |
| **`llama.cpp` Prompt Eval (`pp512`)** | `31,067 tok/s` | `32,886 tok/s` | **`35,162 tok/s`** | **+13.2% faster** |
| **Transformer Layer Fwd + Bwd** | `13.245 ms` | `14.174 ms` | **`12.789 ms`** | **+3.6% faster** |
| **FP32 GEMM** (8192³) | `14.45 TFLOPS` | `13.91 TFLOPS` | **`14.30 TFLOPS`** | **99.0% parity** |
| **PCIe Pinned H2D / D2H** (256 MiB) | `12.39 / 13.16 GB/s` | `12.37 / 13.16 GB/s` | **`12.36 / 13.16 GB/s`** | **100% parity** |
| **`llama.cpp` Token Gen (`tg128`, 135M)** | `516.84 tok/s` | `461.38 tok/s` | **`498.70 tok/s`** | **96.5% parity** *(+BAR1 WC `196b9e5`: eager `7.07 µs`, graph `80.20 µs`)* |
| **2-GPU NVLink 2.0 NV2 P2P** (64 MiB) | `47.80 / 48.14 GB/s` | — | **`40.05 GB/s` unidir / `79.40 GB/s` bidir** | **+10.5% unidir / +10.0% bidir (`03a3e5d`, `INITPLL=0x20` + MINION eq + MIF credits)** |

---

exec
/bin/bash -lc "pwd && git status --short && rg -n 'for_host|pub fn encode|cl_pdb|upstream_address' src/nvidia/src/gpu/gsp_sysinfo_595.rs" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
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
?? ORACLE_RUN_APPROVED.md
?? licenses/gsp-gb202-bindata-mit.txt
?? reports/blackwell-gb202-oracle-analysis.md
?? reports/blackwell-gb202-oracle-patch.diff
?? reports/blackwell-gb202-oracle-serial.log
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
?? reports/codex-review-r595-round21.md
?? reports/codex-review-r595-round22.md
?? reports/codex-review-r595-round23.md
?? reports/codex-review-r595-round24.md
?? reports/codex-review-r595-round25.md
?? reports/codex-review-r595-round26.md
?? reports/codex-review-r595-round27.md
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
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs && nl -ba src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs' in /mnt/6tb/nvdriver
 succeeded in 0ms:
     1	//! `GspSystemInfo` for the 595.99.02 `GSP_SET_SYSTEM_INFO` init RPC (`0x48`).
     2	//!
     3	//! Source of truth: `src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h` (layout, 0x3b0
     4	//! bytes, offsets checked by `tools/oracle_gsp_595.py`) and `_kgspPrepareSystemInfo` /
     5	//! `clSyncWithGsp_IMPL` in 595 (what stock fills). The 580 encoder in `gsp_rpc` has a
     6	//! different layout and must not be used for R595.
     7	//!
     8	//! `acpiMethodData` (0xa0..0x344): this driver evaluates no ACPI `_DOD`/`_DSM` methods. It
     9	//! sends what stock `_acpiCacheMethodData` caches when they are absent (byte-checked
    10	//! against the stock oracle capture, `reports/blackwell-gb202-oracle-analysis.md`): `bValid`
    11	//! set, `_DOD` failed with `NV_ERR_GENERIC` (list length left at its 0x40-byte buffer),
    12	//! JT and CAPS `_DSM` failed with `NV_ERR_OPERATING_SYSTEM`, MUX table empty.
    13	
    14	/// `sizeof(GspSystemInfo)` in 595.99.02.
    15	pub const GSP_SYSTEM_INFO_595_BYTES: usize = 0x3b0;
    16	
    17	/// `BUSINFO` (`g_chipset_nvoc.h`), 10 bytes, 2-byte aligned.
    18	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    19	pub struct BusInfo {
    20	    pub device_id: u16,
    21	    pub vendor_id: u16,
    22	    pub subdevice_id: u16,
    23	    pub subvendor_id: u16,
    24	    pub revision_id: u8,
    25	}
    26	
    27	/// `GSP_VF_INFO` (SR-IOV), all zero when SR-IOV is off.
    28	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    29	pub struct GspVfInfo {
    30	    pub total_vfs: u32,
    31	    pub first_vf_offset: u32,
    32	    pub first_vf_bar0: u64,
    33	    pub first_vf_bar1: u64,
    34	    pub first_vf_bar2: u64,
    35	    pub b64bit_bar0: bool,
    36	    pub b64bit_bar1: bool,
    37	    pub b64bit_bar2: bool,
    38	}
    39	
    40	/// Bit positions of `clPdbProperties`: the `CL_SYNC_PDB` order of 595.99.02
    41	/// `clSyncWithGsp_IMPL` (`chipset.c`), which added `WAR_4802761_ENABLED` at 10 (Codex r20:
    42	/// the 580-era 26/30/31 were stale).
    43	pub mod cl_pdb {
    44	    pub const PCIE_CONFIG_ACCESSIBLE: u32 = 0;
    45	    pub const IS_CHIPSET_IN_ASPM_POR_LIST: u32 = 7;
    46	    pub const ASPM_L1_UPSTREAM_PORT_SUPPORTED: u32 = 13;
    47	    pub const NOSNOOP_NOT_CAPABLE: u32 = 17;
    48	    pub const UPSTREAM_LTR_SUPPORTED: u32 = 27;
    49	    pub const UNSUPPORTED_CHIPSET: u32 = 31;
    50	    pub const IS_CHIPSET_IO_COHERENT: u32 = 32;
    51	}
    52	
    53	/// Every scalar `GspSystemInfo` field stock 595 fills; anything not listed is zero.
    54	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    55	pub struct GspSystemInfo595 {
    56	    pub gpu_phys_addr: u64,                           // 0x00 BAR0 bus address
    57	    pub gpu_phys_fb_addr: u64,                        // 0x08 BAR1
    58	    pub gpu_phys_inst_addr: u64,                      // 0x10 BAR2/3
    59	    pub gpu_phys_io_addr: u64,                        // 0x18
    60	    pub nv_domain_bus_device_func: u64,               // 0x20 gpuEncodeDomainBusDevice
    61	    pub sim_access_buf_phys_addr: u64,                // 0x28 simulation only
    62	    pub notify_op_shared_surface_phys_addr: u64,      // 0x30
    63	    pub pcie_atomics_op_mask: u64,                    // 0x38
    64	    pub console_mem_size: u64,                        // 0x40
    65	    pub max_user_va: u64,                             // 0x48
    66	    pub pci_config_mirror_base: u32,                  // 0x50 (GB20x: NV_EP_PCFGM)
    67	    pub pci_config_mirror_size: u32,                  // 0x54
    68	    pub pci_device_id: u32,                           // 0x58 (device << 16) | vendor
    69	    pub pci_sub_device_id: u32,                       // 0x5c (subdevice << 16) | subvendor
    70	    pub pci_revision_id: u32,                         // 0x60
    71	    pub pcie_atomics_cpl_device_cap_mask: u32,        // 0x64
    72	    pub oor_arch: u8,                                 // 0x68
    73	    pub cl_pdb_properties: u64,                       // 0x70
    74	    pub chipset: u32,                                 // 0x78
    75	    pub gpu_behind_bridge: bool,                      // 0x7c
    76	    pub flr_supported: bool,                          // 0x7d
    77	    pub b64b_bar0_supported: bool,                    // 0x7e
    78	    pub mnoc_available: bool,                         // 0x7f
    79	    pub chipset_l1ss_enable: u32,                     // 0x80
    80	    pub upstream_l0s_unsupported: bool,               // 0x84
    81	    pub upstream_l1_unsupported: bool,                // 0x85
    82	    pub upstream_l1_por_supported: bool,              // 0x86
    83	    pub upstream_l1_por_mobile_only: bool,            // 0x87
    84	    pub system_has_mux: bool,                         // 0x88
    85	    pub upstream_address_valid: u8,                   // 0x89
    86	    pub fhb_bus_info: BusInfo,                        // 0x8a
    87	    pub chipset_id_info: BusInfo,                     // 0x94
    88	    pub hypervisor_type: u32,                         // 0x344
    89	    pub virtual_config_bits: u16,                     // 0x348
    90	    pub is_passthru: bool,                            // 0x34a
    91	    pub sys_timer_offset_ns: u64,                     // 0x350
    92	    pub vf_info: GspVfInfo,                           // 0x358
    93	    pub is_primary: bool,                             // 0x380
    94	    pub unix_hdmi_frl_compliance: bool,               // 0x381
    95	    pub is_grid_build: bool,                          // 0x382
    96	    pub pcie_link_cap: u32,                           // 0x384 pcieConfigReg.linkCap
    97	    pub grid_build_csp: u32,                          // 0x388
    98	    pub preserve_video_memory_allocations: bool,      // 0x38c
    99	    pub tdr_event_supported: bool,                    // 0x38d
   100	    pub feature_stretch_vblank_capable: bool,         // 0x38e
   101	    pub enable_dynamic_granularity_page_arrays: bool, // 0x38f
   102	    pub clock_boost_supported: bool,                  // 0x390
   103	    pub host_page_size: u64,                          // 0x398
   104	    pub is_cmc_based_hws: bool,                       // 0x3a0
   105	    pub gsp_nocat_enabled: bool,                      // 0x3a1
   106	    pub s0ix_support: bool,                           // 0x3a2
   107	    pub window_channel_always_mapped: bool,           // 0x3a3
   108	    pub pcie_power_control_value: u32,                // 0x3a4
   109	    pub pcie_power_control_present: bool,             // 0x3a8
   110	    pub pf0_device_control2_reg: u32,                 // 0x3ac
   111	    /// Encode `acpiMethodData` as stock does with no ACPI methods (see module docs).
   112	    pub acpi_methods_absent: bool,
   113	}
   114	
   115	/// `NV_EP_PCFGM` (`kbifGetPciConfigSpacePriMirror_GH100`, which GB202 binds): the BAR0
   116	/// window of the GPU's config space. Only GB100/GB102/GB110/GB112 have none.
   117	pub const GB20X_PCI_CONFIG_MIRROR_BASE: u32 = 0x9_2000;
   118	pub const GB20X_PCI_CONFIG_MIRROR_SIZE: u32 = 0x1000;
   119	
   120	/// `kbifReadPcieCplCapsFromConfigSpace_GB10B` (GB202): the completer-atomics mask
   121	/// (`BIF_PCIE_CPL_ATOMICS_*`: FETCHADD_32 0, FETCHADD_64 1, SWAP_32 2, SWAP_64 3, CAS_32 4,
   122	/// CAS_64 5, CAS_128 6) from `NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2` bits 7, 8, 9.
   123	pub const fn cpl_atomics_mask(device_caps2: u32) -> u32 {
   124	    let mut m = 0;
   125	    if device_caps2 & (1 << 7) != 0 {
   126	        m |= (1 << 0) | (1 << 2) | (1 << 4);
   127	    }
   128	    if device_caps2 & (1 << 8) != 0 {
   129	        m |= (1 << 1) | (1 << 3) | (1 << 5);
   130	    }
   131	    if device_caps2 & (1 << 9) != 0 {
   132	        m |= 1 << 6;
   133	    }
   134	    m
   135	}
   136	
   137	/// `NV_ERR_GENERIC` / `NV_ERR_OPERATING_SYSTEM`, as the absent ACPI methods report them.
   138	const ACPI_DOD_ABSENT: u32 = 0xffff;
   139	const ACPI_DSM_ABSENT: u32 = 0x59;
   140	
   141	fn w16(o: &mut [u8], at: usize, v: u16) {
   142	    o[at..at + 2].copy_from_slice(&v.to_le_bytes());
   143	}
   144	fn w32(o: &mut [u8], at: usize, v: u32) {
   145	    o[at..at + 4].copy_from_slice(&v.to_le_bytes());
   146	}
   147	fn w64(o: &mut [u8], at: usize, v: u64) {
   148	    o[at..at + 8].copy_from_slice(&v.to_le_bytes());
   149	}
   150	
   151	fn bus_info(o: &mut [u8], at: usize, b: &BusInfo) {
   152	    w16(o, at, b.device_id);
   153	    w16(o, at + 2, b.vendor_id);
   154	    w16(o, at + 4, b.subdevice_id);
   155	    w16(o, at + 6, b.subvendor_id);
   156	    o[at + 8] = b.revision_id;
   157	}
   158	
   159	impl GspSystemInfo595 {
   160	    /// Writes the whole 0x3b0-byte structure (padding and ACPI data zeroed). Returns the
   161	    /// byte count, `None` if `out` is too small.
   162	    pub fn encode(&self, out: &mut [u8]) -> Option<usize> {
   163	        let o = out.get_mut(..GSP_SYSTEM_INFO_595_BYTES)?;
   164	        crate::gpu::gsp_queues::zero_bytes_novec(o);
   165	        w64(o, 0x00, self.gpu_phys_addr);
   166	        w64(o, 0x08, self.gpu_phys_fb_addr);
   167	        w64(o, 0x10, self.gpu_phys_inst_addr);
   168	        w64(o, 0x18, self.gpu_phys_io_addr);
   169	        w64(o, 0x20, self.nv_domain_bus_device_func);
   170	        w64(o, 0x28, self.sim_access_buf_phys_addr);
   171	        w64(o, 0x30, self.notify_op_shared_surface_phys_addr);
   172	        w64(o, 0x38, self.pcie_atomics_op_mask);
   173	        w64(o, 0x40, self.console_mem_size);
   174	        w64(o, 0x48, self.max_user_va);
   175	        w32(o, 0x50, self.pci_config_mirror_base);
   176	        w32(o, 0x54, self.pci_config_mirror_size);
   177	        w32(o, 0x58, self.pci_device_id);
   178	        w32(o, 0x5c, self.pci_sub_device_id);
   179	        w32(o, 0x60, self.pci_revision_id);
   180	        w32(o, 0x64, self.pcie_atomics_cpl_device_cap_mask);
   181	        o[0x68] = self.oor_arch;
   182	        w64(o, 0x70, self.cl_pdb_properties);
   183	        w32(o, 0x78, self.chipset);
   184	        o[0x7c] = self.gpu_behind_bridge as u8;
   185	        o[0x7d] = self.flr_supported as u8;
   186	        o[0x7e] = self.b64b_bar0_supported as u8;
   187	        o[0x7f] = self.mnoc_available as u8;
   188	        w32(o, 0x80, self.chipset_l1ss_enable);
   189	        o[0x84] = self.upstream_l0s_unsupported as u8;
   190	        o[0x85] = self.upstream_l1_unsupported as u8;
   191	        o[0x86] = self.upstream_l1_por_supported as u8;
   192	        o[0x87] = self.upstream_l1_por_mobile_only as u8;
   193	        o[0x88] = self.system_has_mux as u8;
   194	        o[0x89] = self.upstream_address_valid;
   195	        bus_info(o, 0x8a, &self.fhb_bus_info);
   196	        bus_info(o, 0x94, &self.chipset_id_info);
   197	        if self.acpi_methods_absent {
   198	            // ACPI_METHOD_DATA: bValid 0xa0, dod {status 0xa4, acpiIdListLen 0xa8, list},
   199	            // jt {status 0xec, ..}, mux 0xf8..0x33c (empty), caps {status 0x33c, ..}.
   200	            o[0xa0] = 1;
   201	            w32(o, 0xa4, ACPI_DOD_ABSENT);
   202	            w32(o, 0xa8, 0x40);
   203	            w32(o, 0xec, ACPI_DSM_ABSENT);
   204	            w32(o, 0x33c, ACPI_DSM_ABSENT);
   205	        }
   206	        w32(o, 0x344, self.hypervisor_type);
   207	        w16(o, 0x348, self.virtual_config_bits);
   208	        o[0x34a] = self.is_passthru as u8;
   209	        w64(o, 0x350, self.sys_timer_offset_ns);
   210	        let vf = &self.vf_info;
   211	        w32(o, 0x358, vf.total_vfs);
   212	        w32(o, 0x35c, vf.first_vf_offset);
   213	        w64(o, 0x360, vf.first_vf_bar0);
   214	        w64(o, 0x368, vf.first_vf_bar1);
   215	        w64(o, 0x370, vf.first_vf_bar2);
   216	        o[0x378] = vf.b64bit_bar0 as u8;
   217	        o[0x379] = vf.b64bit_bar1 as u8;
   218	        o[0x37a] = vf.b64bit_bar2 as u8;
   219	        o[0x380] = self.is_primary as u8;
   220	        o[0x381] = self.unix_hdmi_frl_compliance as u8;
   221	        o[0x382] = self.is_grid_build as u8;
   222	        w32(o, 0x384, self.pcie_link_cap);
   223	        w32(o, 0x388, self.grid_build_csp);
   224	        o[0x38c] = self.preserve_video_memory_allocations as u8;
   225	        o[0x38d] = self.tdr_event_supported as u8;
   226	        o[0x38e] = self.feature_stretch_vblank_capable as u8;
   227	        o[0x38f] = self.enable_dynamic_granularity_page_arrays as u8;
   228	        o[0x390] = self.clock_boost_supported as u8;
   229	        w64(o, 0x398, self.host_page_size);
   230	        o[0x3a0] = self.is_cmc_based_hws as u8;
   231	        o[0x3a1] = self.gsp_nocat_enabled as u8;
   232	        o[0x3a2] = self.s0ix_support as u8;
   233	        o[0x3a3] = self.window_channel_always_mapped as u8;
   234	        w32(o, 0x3a4, self.pcie_power_control_value);
   235	        o[0x3a8] = self.pcie_power_control_present as u8;
   236	        w32(o, 0x3ac, self.pf0_device_control2_reg);
   237	        Some(GSP_SYSTEM_INFO_595_BYTES)
   238	    }
   239	}
   240	
   241	/// `gpuEncodeDomainBusDevice` (`g_gpu_nvoc.h`: `NVGPU_BUSDEVICE_DOMAIN 63:32`, `_BUS 15:8`,
   242	/// `_DEVICE 7:0`), fed from `nv_encode_pci_info` with the PCI *slot* (no function bits).
   243	pub const fn encode_domain_bus_device(domain: u32, bus: u8, slot: u8) -> u64 {
   244	    ((domain as u64) << 32) | ((bus as u64) << 8) | slot as u64
   245	}
   246	
   247	/// What the host knows about the GPU's PCI function, as stock reads it at attach time.
   248	#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
   249	pub struct HostPciInfo {
   250	    /// CPU physical addresses of NV BAR0 (regs), BAR1 (FB) and BAR2 (IMEM: OS BAR 3 for
   251	    /// 64-bit BARs), as `nv->bars[NV_GPU_BAR_INDEX_*].cpu_address`.
   252	    pub bar0: u64,
   253	    pub bar1: u64,
   254	    pub bar2: u64,
   255	    pub bar0_is_64bit: bool,
   256	    pub domain: u32,
   257	    pub bus: u8,
   258	    pub slot: u8,
   259	    pub vendor_id: u16,
   260	    pub device_id: u16,
   261	    pub subsystem_vendor_id: u16,
   262	    pub subsystem_id: u16,
   263	    pub revision_id: u8,
   264	    /// `NV_EP_PCFG_GPU_LINK_CAPABILITIES` (0x6c, `kbifGetGpuLinkCapabilities`) and
   265	    /// `NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2` (0x84, completer atomics), read at the GPU's
   266	    /// fixed config offsets as stock does: a VFIO guest on the q35 root bus does not link
   267	    /// the PCIe capability into the chain, so capability-walking helpers find nothing.
   268	    pub link_cap: u32,
   269	    pub device_caps2: u32,
   270	    pub flr_supported: bool,
   271	    /// The VGA/boot device (`PDB_PROP_GPU_PRIMARY_DEVICE`).
   272	    pub is_primary: bool,
   273	    /// Running as a KVM guest with the GPU passed through (`bIsPassthru`, KVM type).
   274	    pub kvm_passthrough_guest: bool,
   275	    /// `TASK_SIZE` (`os_get_max_user_va`) and `PAGE_SIZE`.
   276	    pub max_user_va: u64,
   277	    pub host_page_size: u64,
   278	    /// `NVreg_PreserveVideoMemoryAllocations != 0` resolved by the caller.
   279	    pub preserve_video_memory_allocations: bool,
   280	}
   281	
   282	/// `OOR_ARCH_X86_64` (`g_gpu_nvoc.h`).
   283	pub const OOR_ARCH_X86_64: u8 = 0;
   284	/// `HYPERVISOR_TYPE` (`nv-hypervisor.h`).
   285	pub const OS_HYPERVISOR_KVM: u32 = 3;
   286	pub const OS_HYPERVISOR_UNKNOWN: u32 = 4;
   287	
   288	impl GspSystemInfo595 {
   289	    /// `_kgspPrepareSystemInfo` for a GB20x GPU on an x86-64 Linux host. Checked field by
   290	    /// field against stock 595.99.02 in the same KVM/VFIO guest (oracle capture,
   291	    /// `reports/blackwell-gb202-oracle-analysis.md`). Zero, as stock sends them there:
   292	    /// `Chipset`, `FHBBusInfo`, `chipsetIDInfo`, `chipsetL1ssEnable`, the upstream-port ASPM
   293	    /// flags, `pcieAtomicsOpMask`, `pciePowerControl*`, `consoleMemSize`,
   294	    /// `bEnableDynamicGranularityPageArrays`, `bTdrEventSupported`; SR-IOV and simulation
   295	    /// are off. On bare metal stock may also fill the chipset fields from its tables.
   296	    /// `sysTimerOffsetNs` is patched in at boot (`SYS_TIMER_OFFSET_NS_OFFSET`), as stock sets
   297	    /// it after GFW boot.
   298	    pub fn for_host(h: &HostPciInfo) -> Self {
   299	        Self {
   300	            gpu_phys_addr: h.bar0,
   301	            gpu_phys_fb_addr: h.bar1,
   302	            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
   303	            gpu_phys_inst_addr: if h.bar2 != 0 {
   304	                h.bar2
   305	            } else {
   306	                h.bar0 + 0x70_0000
   307	            },
   308	            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
   309	            max_user_va: h.max_user_va,
   310	            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
   311	            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
   312	            pci_revision_id: h.revision_id.into(),
   313	            oor_arch: OOR_ARCH_X86_64,
   314	            // `clConstruct_IMPL` sets IO coherency by default (only Tegra clears it). In an
   315	            // HVM guest `gpuDetermineVirtualMode`-path `_setPlatformNoHostbridgeDetect(TRUE)`
   316	            // skips host-bridge detection, so no chipset setup function sets
   317	            // PCIE_CONFIG_ACCESSIBLE; passthrough sets NOSNOOP_NOT_CAPABLE (Codex r21, a
   318	            // static prediction to confirm with the stock oracle capture).
   319	            cl_pdb_properties: (1 << cl_pdb::IS_CHIPSET_IO_COHERENT)
   320	                | if h.kvm_passthrough_guest {
   321	                    1 << cl_pdb::NOSNOOP_NOT_CAPABLE
   322	                } else {
   323	                    1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE
   324	                },
   325	            // `objClInitGpuPortData`: valid either for the found upstream port or, when none
   326	            // is found (hypervisor), for the assumed 0:0.0.
   327	            upstream_address_valid: 1,
   328	            flr_supported: h.flr_supported,
   329	            b64b_bar0_supported: h.bar0_is_64bit,
   330	            hypervisor_type: if h.kvm_passthrough_guest {
   331	                OS_HYPERVISOR_KVM
   332	            } else {
   333	                OS_HYPERVISOR_UNKNOWN
   334	            },
   335	            is_passthru: h.kvm_passthrough_guest,
   336	            is_primary: h.is_primary,
   337	            pcie_link_cap: h.link_cap,
   338	            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
   339	            host_page_size: h.host_page_size,
   340	            // kbifCacheDeviceControlStatus2Reg is the no-op stub off GB100/GB102/GB11x.
   341	            pf0_device_control2_reg: 0,
   342	            pci_config_mirror_base: GB20X_PCI_CONFIG_MIRROR_BASE,
   343	            pci_config_mirror_size: GB20X_PCI_CONFIG_MIRROR_SIZE,
   344	            pcie_atomics_cpl_device_cap_mask: cpl_atomics_mask(h.device_caps2),
   345	            // NVOC defaults: PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED (g_gpu_nvoc.c) and
   346	            // PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED (g_kern_disp_nvoc.c) are set.
   347	            unix_hdmi_frl_compliance: true,
   348	            window_channel_always_mapped: true,
   349	            acpi_methods_absent: true,
   350	            ..Self::default()
   351	        }
   352	    }
   353	}
   354	
   355	/// Byte offset of `bClockBoostSupported`, for setting it after the FSP capability query
   356	/// (which runs once registers are reachable, after the payload was built).
   357	pub const CLOCK_BOOST_SUPPORTED_OFFSET: usize = 0x390;
   358	
   359	/// Byte offset of `sysTimerOffsetNs` (u64, little-endian), set from
   360	/// `gsp_boot_gb20x::gb20x_set_current_time` once registers are reachable.
   361	pub const SYS_TIMER_OFFSET_NS_OFFSET: usize = 0x350;
   362	
   363	#[cfg(test)]
   364	mod tests;
     1	extern crate std;
     2	use super::*;
     3	use std::{format, string::String, vec::Vec};
     4	
     5	/// Every field distinct and non-zero, so a misplaced write shows up in the byte compare.
     6	pub(crate) fn sample() -> GspSystemInfo595 {
     7	    let bus = |k: u16| BusInfo {
     8	        device_id: 0x1000 + k,
     9	        vendor_id: 0x2000 + k,
    10	        subdevice_id: 0x3000 + k,
    11	        subvendor_id: 0x4000 + k,
    12	        revision_id: 0x50 + k as u8,
    13	    };
    14	    GspSystemInfo595 {
    15	        gpu_phys_addr: 0x1111_0000_0000_0001,
    16	        gpu_phys_fb_addr: 0x1111_0000_0000_0002,
    17	        gpu_phys_inst_addr: 0x1111_0000_0000_0003,
    18	        gpu_phys_io_addr: 0x1111_0000_0000_0004,
    19	        nv_domain_bus_device_func: encode_domain_bus_device(0x1234, 0x56, 0x07),
    20	        sim_access_buf_phys_addr: 0x1111_0000_0000_0006,
    21	        notify_op_shared_surface_phys_addr: 0x1111_0000_0000_0007,
    22	        pcie_atomics_op_mask: 0x1111_0000_0000_0008,
    23	        console_mem_size: 0x1111_0000_0000_0009,
    24	        max_user_va: 0x1111_0000_0000_000a,
    25	        pci_config_mirror_base: 0x2222_0001,
    26	        pci_config_mirror_size: 0x2222_0002,
    27	        pci_device_id: 0x2bb1_10de,
    28	        pci_sub_device_id: 0x204b_10de,
    29	        pci_revision_id: 0xa1,
    30	        pcie_atomics_cpl_device_cap_mask: 0x2222_0006,
    31	        oor_arch: 0x33,
    32	        cl_pdb_properties: 0x4444_0000_0000_0001,
    33	        chipset: 0x5555_0001,
    34	        gpu_behind_bridge: true,
    35	        flr_supported: true,
    36	        b64b_bar0_supported: true,
    37	        mnoc_available: true,
    38	        chipset_l1ss_enable: 0x5555_0002,
    39	        upstream_l0s_unsupported: true,
    40	        upstream_l1_unsupported: true,
    41	        upstream_l1_por_supported: true,
    42	        upstream_l1_por_mobile_only: true,
    43	        system_has_mux: true,
    44	        upstream_address_valid: 0x66,
    45	        fhb_bus_info: bus(1),
    46	        chipset_id_info: bus(2),
    47	        hypervisor_type: 0x7777_0001,
    48	        virtual_config_bits: 0x7702,
    49	        is_passthru: true,
    50	        sys_timer_offset_ns: 0x8888_0000_0000_0001,
    51	        vf_info: GspVfInfo {
    52	            total_vfs: 0x9999_0001,
    53	            first_vf_offset: 0x9999_0002,
    54	            first_vf_bar0: 0x9999_0000_0000_0003,
    55	            first_vf_bar1: 0x9999_0000_0000_0004,
    56	            first_vf_bar2: 0x9999_0000_0000_0005,
    57	            b64bit_bar0: true,
    58	            b64bit_bar1: true,
    59	            b64bit_bar2: true,
    60	        },
    61	        is_primary: true,
    62	        unix_hdmi_frl_compliance: true,
    63	        is_grid_build: true,
    64	        pcie_link_cap: 0xaaaa_0001,
    65	        grid_build_csp: 0xaaaa_0002,
    66	        preserve_video_memory_allocations: true,
    67	        tdr_event_supported: true,
    68	        feature_stretch_vblank_capable: true,
    69	        enable_dynamic_granularity_page_arrays: true,
    70	        clock_boost_supported: true,
    71	        host_page_size: 0xbbbb_0000_0000_1000,
    72	        is_cmc_based_hws: true,
    73	        gsp_nocat_enabled: true,
    74	        s0ix_support: true,
    75	        window_channel_always_mapped: true,
    76	        pcie_power_control_value: 0xcccc_0001,
    77	        pcie_power_control_present: true,
    78	        pf0_device_control2_reg: 0xcccc_0002,
    79	        acpi_methods_absent: false,
    80	    }
    81	}
    82	
    83	/// `(C member path, value)` for every field `sample()` sets, consumed by the oracle.
    84	pub(crate) fn c_fields(s: &GspSystemInfo595) -> Vec<(String, u64)> {
    85	    let mut v: Vec<(String, u64)> = [
    86	        ("gpuPhysAddr", s.gpu_phys_addr),
    87	        ("gpuPhysFbAddr", s.gpu_phys_fb_addr),
    88	        ("gpuPhysInstAddr", s.gpu_phys_inst_addr),
    89	        ("gpuPhysIoAddr", s.gpu_phys_io_addr),
    90	        ("nvDomainBusDeviceFunc", s.nv_domain_bus_device_func),
    91	        ("simAccessBufPhysAddr", s.sim_access_buf_phys_addr),
    92	        (
    93	            "notifyOpSharedSurfacePhysAddr",
    94	            s.notify_op_shared_surface_phys_addr,
    95	        ),
    96	        ("pcieAtomicsOpMask", s.pcie_atomics_op_mask),
    97	        ("consoleMemSize", s.console_mem_size),
    98	        ("maxUserVa", s.max_user_va),
    99	        ("pciConfigMirrorBase", s.pci_config_mirror_base.into()),
   100	        ("pciConfigMirrorSize", s.pci_config_mirror_size.into()),
   101	        ("PCIDeviceID", s.pci_device_id.into()),
   102	        ("PCISubDeviceID", s.pci_sub_device_id.into()),
   103	        ("PCIRevisionID", s.pci_revision_id.into()),
   104	        (
   105	            "pcieAtomicsCplDeviceCapMask",
   106	            s.pcie_atomics_cpl_device_cap_mask.into(),
   107	        ),
   108	        ("oorArch", s.oor_arch.into()),
   109	        ("clPdbProperties", s.cl_pdb_properties),
   110	        ("Chipset", s.chipset.into()),
   111	        ("bGpuBehindBridge", s.gpu_behind_bridge.into()),
   112	        ("bFlrSupported", s.flr_supported.into()),
   113	        ("b64bBar0Supported", s.b64b_bar0_supported.into()),
   114	        ("bMnocAvailable", s.mnoc_available.into()),
   115	        ("chipsetL1ssEnable", s.chipset_l1ss_enable.into()),
   116	        ("bUpstreamL0sUnsupported", s.upstream_l0s_unsupported.into()),
   117	        ("bUpstreamL1Unsupported", s.upstream_l1_unsupported.into()),
   118	        (
   119	            "bUpstreamL1PorSupported",
   120	            s.upstream_l1_por_supported.into(),
   121	        ),
   122	        (
   123	            "bUpstreamL1PorMobileOnly",
   124	            s.upstream_l1_por_mobile_only.into(),
   125	        ),
   126	        ("bSystemHasMux", s.system_has_mux.into()),
   127	        ("upstreamAddressValid", s.upstream_address_valid.into()),
   128	        ("hypervisorType", s.hypervisor_type.into()),
   129	        ("virtualConfigBits", s.virtual_config_bits.into()),
   130	        ("bIsPassthru", s.is_passthru.into()),
   131	        ("sysTimerOffsetNs", s.sys_timer_offset_ns),
   132	        ("gspVFInfo.totalVFs", s.vf_info.total_vfs.into()),
   133	        ("gspVFInfo.firstVFOffset", s.vf_info.first_vf_offset.into()),
   134	        ("gspVFInfo.FirstVFBar0Address", s.vf_info.first_vf_bar0),
   135	        ("gspVFInfo.FirstVFBar1Address", s.vf_info.first_vf_bar1),
   136	        ("gspVFInfo.FirstVFBar2Address", s.vf_info.first_vf_bar2),
   137	        ("gspVFInfo.b64bitBar0", s.vf_info.b64bit_bar0.into()),
   138	        ("gspVFInfo.b64bitBar1", s.vf_info.b64bit_bar1.into()),
   139	        ("gspVFInfo.b64bitBar2", s.vf_info.b64bit_bar2.into()),
   140	        ("bIsPrimary", s.is_primary.into()),
   141	        (
   142	            "bIsUnixHdmiFrlComplianceEnabled",
   143	            s.unix_hdmi_frl_compliance.into(),
   144	        ),
   145	        ("isGridBuild", s.is_grid_build.into()),
   146	        ("pcieConfigReg.linkCap", s.pcie_link_cap.into()),
   147	        ("gridBuildCsp", s.grid_build_csp.into()),
   148	        (
   149	            "bPreserveVideoMemoryAllocations",
   150	            s.preserve_video_memory_allocations.into(),
   151	        ),
   152	        ("bTdrEventSupported", s.tdr_event_supported.into()),
   153	        (
   154	            "bFeatureStretchVblankCapable",
   155	            s.feature_stretch_vblank_capable.into(),
   156	        ),
   157	        (
   158	            "bEnableDynamicGranularityPageArrays",
   159	            s.enable_dynamic_granularity_page_arrays.into(),
   160	        ),
   161	        ("bClockBoostSupported", s.clock_boost_supported.into()),
   162	        ("hostPageSize", s.host_page_size),
   163	        ("bIsCmcBasedHws", s.is_cmc_based_hws.into()),
   164	        ("bGspNocatEnabled", s.gsp_nocat_enabled.into()),
   165	        ("bS0ixSupport", s.s0ix_support.into()),
   166	        (
   167	            "bWindowChannelAlwaysMapped",
   168	            s.window_channel_always_mapped.into(),
   169	        ),
   170	        ("pciePowerControlValue", s.pcie_power_control_value.into()),
   171	        (
   172	            "bPciePowerControlPresent",
   173	            s.pcie_power_control_present.into(),
   174	        ),
   175	        ("pf0DeviceControl2Reg", s.pf0_device_control2_reg.into()),
   176	    ]
   177	    .iter()
   178	    .map(|(k, v)| (String::from(*k), *v))
   179	    .collect();
   180	    for (name, b) in [
   181	        ("FHBBusInfo", &s.fhb_bus_info),
   182	        ("chipsetIDInfo", &s.chipset_id_info),
   183	    ] {
   184	        v.push((format!("{name}.deviceID"), b.device_id.into()));
   185	        v.push((format!("{name}.vendorID"), b.vendor_id.into()));
   186	        v.push((format!("{name}.subdeviceID"), b.subdevice_id.into()));
   187	        v.push((format!("{name}.subvendorID"), b.subvendor_id.into()));
   188	        v.push((format!("{name}.revisionID"), b.revision_id.into()));
   189	    }
   190	    v
   191	}
   192	
   193	#[test]
   194	fn encodes_595_offsets() {
   195	    let mut out = [0xeeu8; GSP_SYSTEM_INFO_595_BYTES + 4];
   196	    assert_eq!(sample().encode(&mut out), Some(0x3b0));
   197	    let u32_at = |o: usize| u32::from_le_bytes(out[o..o + 4].try_into().unwrap());
   198	    let u64_at = |o: usize| u64::from_le_bytes(out[o..o + 8].try_into().unwrap());
   199	    assert_eq!(u64_at(0x20), 0x0000_1234_0000_5607);
   200	    assert_eq!(u32_at(0x58), 0x2bb1_10de);
   201	    assert_eq!(u64_at(0x70), 0x4444_0000_0000_0001);
   202	    assert_eq!(u32_at(0x344), 0x7777_0001);
   203	    assert_eq!(u64_at(0x398), 0xbbbb_0000_0000_1000);
   204	    assert_eq!(u32_at(0x3ac), 0xcccc_0002);
   205	    // ACPI method data stays invalid/zero and nothing past the struct is touched.
   206	    assert!(out[0xa0..0x344].iter().all(|&b| b == 0));
   207	    assert_eq!(&out[0x3b0..], &[0xee; 4]);
   208	    assert_eq!(sample().encode(&mut [0u8; 0x3af]), None);
   209	}
   210	
   211	/// `NV_RS_ORACLE_DUMP=1`: field values and encoded bytes for `tools/oracle_gsp_595.py`.
   212	#[test]
   213	fn dump_for_oracle() {
   214	    if std::env::var_os("NV_RS_ORACLE_DUMP").is_none() {
   215	        return;
   216	    }
   217	    let s = sample();
   218	    for (k, v) in c_fields(&s) {
   219	        std::println!("ORACLE\tfield\t{k}\t{v:#x}");
   220	    }
   221	    let mut out = [0u8; GSP_SYSTEM_INFO_595_BYTES];
   222	    s.encode(&mut out).unwrap();
   223	    let hex: String = out.iter().map(|b| format!("{b:02x}")).collect();
   224	    std::println!("ORACLE\tbytes\t{hex}");
   225	}
   226	
   227	#[test]
   228	fn for_host_maps_this_machines_gpu() {
   229	    // RTX PRO 6000 Blackwell WS at 0000:01:00.0 in a KVM guest.
   230	    let h = HostPciInfo {
   231	        bar0: 0xfb00_0000,
   232	        bar1: 0x40_0000_0000,
   233	        bar2: 0x60_0000_0000,
   234	        bar0_is_64bit: false,
   235	        domain: 0,
   236	        bus: 1,
   237	        slot: 0,
   238	        vendor_id: 0x10de,
   239	        device_id: 0x2bb1,
   240	        subsystem_vendor_id: 0x10de,
   241	        subsystem_id: 0x204b,
   242	        revision_id: 0xa1,
   243	        link_cap: 0x0047_a845,
   244	        device_caps2: 0x0007_0993,
   245	        flr_supported: true,
   246	        is_primary: false,
   247	        kvm_passthrough_guest: true,
   248	        max_user_va: 0x7fff_ffff_f000,
   249	        host_page_size: 4096,
   250	        preserve_video_memory_allocations: true,
   251	    };
   252	    let s = GspSystemInfo595::for_host(&h);
   253	    assert_eq!(s.pci_device_id, 0x2bb1_10de);
   254	    assert_eq!(s.pci_sub_device_id, 0x204b_10de);
   255	    assert_eq!(s.nv_domain_bus_device_func, 0x100);
   256	    assert_eq!(
   257	        (s.hypervisor_type, s.is_passthru),
   258	        (OS_HYPERVISOR_KVM, true)
   259	    );
   260	    // NOSNOOP_NOT_CAPABLE (17, passthrough) and IS_CHIPSET_IO_COHERENT (32, clConstruct
   261	    // default) in 595 clSyncWithGsp order; no host-bridge detection in an HVM guest, so
   262	    // no PCIE_CONFIG_ACCESSIBLE (0).
   263	    assert_eq!(s.cl_pdb_properties, (1 << 17) | (1 << 32));
   264	    assert_eq!(s.upstream_address_valid, 1);
   265	    let bare = GspSystemInfo595::for_host(&HostPciInfo {
   266	        kvm_passthrough_guest: false,
   267	        ..h
   268	    });
   269	    assert_eq!(
   270	        (bare.hypervisor_type, bare.is_passthru),
   271	        (OS_HYPERVISOR_UNKNOWN, false)
   272	    );
   273	    assert_eq!(bare.cl_pdb_properties, 1 | (1 << 32));
   274	}
   275	
   276	/// The `GspSystemInfo` stock 595.99.02 sent GSP-RM (INIT_DONE result 0) in the same
   277	/// KVM/VFIO guest as attempt 2 (`reports/blackwell-gb202-oracle-serial.log`, 2026-12-04).
   278	const STOCK_GB202_KVM_GUEST: &[u8; GSP_SYSTEM_INFO_595_BYTES] =
   279	    include_bytes!("stock_gb202_kvm_guest.bin");
   280	
   281	#[test]
   282	fn for_host_matches_the_stock_oracle_capture_byte_for_byte() {
   283	    // The guest's facts, from its config/resource dump in the oracle log.
   284	    let h = HostPciInfo {
   285	        bar0: 0xf800_0000,
   286	        bar1: 0xe00_0000_0000,
   287	        bar2: 0xe20_0000_0000,
   288	        bar0_is_64bit: false,
   289	        domain: 0,
   290	        bus: 0,
   291	        slot: 3,
   292	        vendor_id: 0x10de,
   293	        device_id: 0x2bb1,
   294	        subsystem_vendor_id: 0x10de,
   295	        subsystem_id: 0x204b,
   296	        revision_id: 0xa1,
   297	        link_cap: 0x0045_7905,     // config 0x6c
   298	        device_caps2: 0x0007_0993, // config 0x84
   299	        flr_supported: true,       // config 0x64 bit 28
   300	        is_primary: false,
   301	        kvm_passthrough_guest: true,
   302	        max_user_va: 0x7fff_ffff_f000,
   303	        host_page_size: 4096,
   304	        preserve_video_memory_allocations: false,
   305	    };
   306	    let mut ours = [0u8; GSP_SYSTEM_INFO_595_BYTES];
   307	    GspSystemInfo595::for_host(&h).encode(&mut ours).unwrap();
   308	    // Set later in the boot from run-specific state: the notifier surface address, the
   309	    // timer offset (wall clock) and the FSP clock-boost answer.
   310	    let s = STOCK_GB202_KVM_GUEST;
   311	    ours[0x30..0x38].copy_from_slice(&s[0x30..0x38]);
   312	    ours[SYS_TIMER_OFFSET_NS_OFFSET..SYS_TIMER_OFFSET_NS_OFFSET + 8]
   313	        .copy_from_slice(&s[SYS_TIMER_OFFSET_NS_OFFSET..SYS_TIMER_OFFSET_NS_OFFSET + 8]);
   314	    ours[CLOCK_BOOST_SUPPORTED_OFFSET] = s[CLOCK_BOOST_SUPPORTED_OFFSET];
   315	    let diff: Vec<usize> = (0..GSP_SYSTEM_INFO_595_BYTES)
   316	        .filter(|&i| ours[i] != s[i])
   317	        .collect();
   318	    assert!(diff.is_empty(), "bytes differ from stock at {diff:x?}");
   319	}
   320	
   321	#[test]
   322	fn completer_atomics_mask_follows_devcap2_bits() {
   323	    assert_eq!(cpl_atomics_mask(0x0007_0993), 0x3f);
   324	    assert_eq!(cpl_atomics_mask(1 << 9), 1 << 6);
   325	    assert_eq!(cpl_atomics_mask(0), 0);
   326	}

exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-oracle-analysis.md && grep -n -A70 -B6 'wpr_meta_matches_the_stock' src/nvidia/src/gpu/gsp_transport.rs && grep -n -A112 'int nv_rs_pci_host_info' kernel-open/nvidia/pci_adapter.c" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
1952-
1953-    /// The GspFwWprMeta stock 595.99.02 built for this GB202 in the KVM/VFIO guest where
1954-    /// GSP-RM initialised (oracle capture, `reports/blackwell-gb202-oracle-analysis.md`).
1955-    const STOCK_GB202_WPR_META: &[u8; 256] = include_bytes!("stock_gb202_wpr_meta.bin");
1956-
1957-    #[test]
1958:    fn r595_gb202_wpr_meta_matches_the_stock_oracle_capture() {
1959-        let u64_at =
1960-            |o: usize| u64::from_le_bytes(STOCK_GB202_WPR_META[o..o + 8].try_into().unwrap());
1961-        let boot_id = BootId::from_pmc_boot(0x1b20_00a1, 0x1b20_0000);
1962-        let elf = build_sim_gsp_elf(b"595.99.02\0", ".fwsignature_gb20x", 0x1_0000);
1963-        // The same DMA addresses stock used, so every field is comparable.
1964-        let cfg = GspBootConfig {
1965-            boot_id,
1966-            fb_size: 97_887 << 20,
1967-            wpr_meta_dma: 0x1_0000_0000,
1968-            radix3_elf_dma: u64_at(0x10),
1969-            bootloader_dma: u64_at(0x20),
1970-            bootloader_size: u64_at(0x28),
1971-            signature_dma: u64_at(0x48),
1972-            crash_report_dma: u64_at(0xe0),
1973-            crash_report_size: 0x1000,
1974-            ring_pages: 4,
1975-            max_poll_iters: 1,
1976-            confidential_compute: false,
1977-        };
1978-        let mut m = GspFwWprMeta::zeroed();
1979-        prepare_gsp_boot(&elf, &cfg, &mut m, GspAbiVersion::R595).unwrap();
1980-        let mut ours = [0u8; 256];
1981-        let mut put = |o: usize, b: &[u8]| ours[o..o + b.len()].copy_from_slice(b);
1982-        for (o, v) in [
1983-            (0x00, m.magic),
1984-            (0x08, m.revision),
1985-            (0x10, m.sysmem_addr_of_radix3_elf),
1986-            (0x18, m.size_of_radix3_elf),
1987-            (0x20, m.sysmem_addr_of_bootloader),
1988-            (0x28, m.size_of_bootloader),
1989-            (0x30, m.bootloader_code_offset),
1990-            (0x38, m.bootloader_data_offset),
1991-            (0x40, m.bootloader_manifest_offset),
1992-            (0x48, m.sysmem_addr_of_signature),
1993-            (0x50, m.size_of_signature),
1994-            (0x58, m.gsp_fw_rsvd_start),
1995-            (0x60, m.non_wpr_heap_offset),
1996-            (0x68, m.non_wpr_heap_size),
1997-            (0x70, m.gsp_fw_wpr_start),
1998-            (0x78, m.gsp_fw_heap_offset),
1999-            (0x80, m.gsp_fw_heap_size),
2000-            (0x88, m.gsp_fw_offset),
2001-            (0x90, m.boot_bin_offset),
2002-            (0x98, m.frts_offset),
2003-            (0xa0, m.frts_size),
2004-            (0xa8, m.gsp_fw_wpr_end),
2005-            (0xb0, m.fb_size),
2006-            (0xb8, m.vga_workspace_offset),
2007-            (0xc0, m.vga_workspace_size),
2008-            (0xc8, m.boot_count),
2009-            (0xe0, m.sysmem_addr_of_crash_report),
2010-            (0xf8, m.verified),
2011-        ] {
2012-            put(o, &v.to_le_bytes());
2013-        }
2014-        for (i, w) in m.partition_rpc_padding.iter().enumerate() {
2015-            put(0xd0 + 4 * i, &w.to_le_bytes());
2016-        }
2017-        put(0xe8, &m.size_of_crash_report.to_le_bytes());
2018-        put(0xec, &m.ls_ucode_version.to_le_bytes());
2019-        put(
2020-            0xf0,
2021-            &[
2022-                m.gsp_fw_heap_vf_partition_count,
2023-                m.flags,
2024-                m.padding[0],
2025-                m.padding[1],
2026-            ],
2027-        );
2028-        put(0xf4, &m.pmu_reserved_size.to_le_bytes());
604:int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
605-{
606-    struct pci_dev *d;
607-    u32 v = 0;
608-    if (!p || !out) return -EINVAL;
609-    if (nv_rs_pci_is_removed(p)) return -ENODEV;
610-    d = p->pdev;
611-    memset(out, 0, sizeof(*out));
612-    /* nv->bars[NV_GPU_BAR_INDEX_{REGS,FB,IMEM}].cpu_address as nv_pci_probe fills them:
613-     * REGS is the first valid memory BAR; FB and IMEM are the following valid memory BARs
614-     * from OS BAR 1 on (a 64-bit BAR's upper half is empty, hence invalid, and skipped;
615-     * I/O BARs are skipped). NV_PCI_RESOURCE_VALID: non-zero start and size. */
616-    {
617-        u64 *dst[3] = { &out->bar0, &out->bar1, &out->bar2 };
618-        unsigned int i, j = 0;
619-#define NV_RS_BAR_OK(n) (pci_resource_start(d, n) != 0 && pci_resource_len(d, n) != 0 && \
620-                         (pci_resource_flags(d, n) & PCI_BASE_ADDRESS_SPACE) == \
621-                             PCI_BASE_ADDRESS_SPACE_MEMORY)
622-        for (i = 0; i < PCI_STD_NUM_BARS; i++) {
623-            if (NV_RS_BAR_OK(i)) {
624-                out->bar0 = pci_resource_start(d, i);
625-                break;
626-            }
627-        }
628-        for (i = 0, j = 0; i < PCI_STD_NUM_BARS && j < 3; i++) {
629-            if (j == 0) { j++; continue; } /* REGS slot, as in nv_pci_probe */
630-            if (NV_RS_BAR_OK(i))
631-                *dst[j++] = pci_resource_start(d, i);
632-        }
633-#undef NV_RS_BAR_OK
634-    }
635-    out->bar0_is_64bit = !!(pci_resource_flags(d, 0) & PCI_BASE_ADDRESS_MEM_TYPE_64);
636-    out->max_user_va = TASK_SIZE;
637-    out->page_size = PAGE_SIZE;
638-    out->domain = pci_domain_nr(d->bus);
639-    out->bus = d->bus->number;
640-    out->slot = PCI_SLOT(d->devfn);
641-    out->vendor = d->vendor;
642-    out->device = d->device;
643-    out->subsystem_vendor = d->subsystem_vendor;
644-    out->subsystem_device = d->subsystem_device;
645-    out->revision = d->revision;
646-    /* GB20x NV_EP_PCFG_GPU_* at the GPU's fixed config offsets, read the way stock does
647-     * (GPU_BUS_CFG_RD32 at the register address, no capability walk): a VFIO guest on the
648-     * q35 root bus does not link the PCIe capability into the chain (attempt 2 / oracle). */
649-    if (pci_read_config_dword(d, 0x6c, &v) == 0) out->link_cap = v;       /* LINK_CAPABILITIES */
650-    v = 0;
651-    if (pci_read_config_dword(d, 0x84, &v) == 0) out->device_caps2 = v;   /* DEVICE_CAPABILITIES_2 */
652-    v = 0;
653-    /* kbifCacheFlrSupport_GH100: DEVICE_CAPABILITIES (0x64) bit 28. */
654-    if (pci_read_config_dword(d, 0x64, &v) == 0)
655-        out->flr_supported = !!(v & (1u << 28));
656-    out->is_primary = (vga_default_device() == d);
657-#ifdef CONFIG_X86
658-    out->kvm_guest = hypervisor_is_type(X86_HYPER_KVM);
659-#endif
660-    return 0;
661-}
662-#else
663:int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
664-{
665-    (void)p; (void)out;
666-    return -ENODEV;
667-}
668-#endif

exec
/bin/bash -lc 'python3 -B tools/blackwell/oracle_diff.py reports/blackwell-gb202-oracle-serial.log' in /mnt/6tb/nvdriver
 succeeded in 0ms:
stage: open_ok | stock INIT_DONE: result 0x0 private 0x0
init RPCs stock sent: 0x48 GSP_SET_SYSTEM_INFO (944 B), 0x49 SET_REGISTRY (1454 B)

-- GspSystemInfo: stock vs ours (* = differs from our policy value) --
   0x000 gpuPhysAddr                            0xf8000000   ours: host-derived
   0x008 gpuPhysFbAddr                          0xe0000000000   ours: host-derived
   0x010 gpuPhysInstAddr                        0xe2000000000   ours: host-derived
   0x018 gpuPhysIoAddr                          0x0   ours: 0x0
   0x020 nvDomainBusDeviceFunc                  0x3   ours: host-derived
   0x028 simAccessBufPhysAddr                   0x0   ours: 0x0
   0x030 notifyOpSharedSurfacePhysAddr          0x102098000   ours: host-derived
   0x038 pcieAtomicsOpMask                      0x0   ours: 0x0
   0x040 consoleMemSize                         0x0   ours: 0x0
   0x048 maxUserVa                              0x7ffffffff000   ours: host-derived
   0x050 pciConfigMirrorBase                    0x92000   ours: 0x92000
   0x054 pciConfigMirrorSize                    0x1000   ours: 0x1000
   0x058 PCIDeviceID                            0x2bb110de   ours: host-derived
   0x05c PCISubDeviceID                         0x204b10de   ours: host-derived
   0x060 PCIRevisionID                          0xa1   ours: host-derived
   0x064 pcieAtomicsCplDeviceCapMask            0x3f   ours: host-derived
   0x068 oorArch                                0x0   ours: 0x0
   0x070 clPdbProperties                        0x100020000   ours: 0x100020000
   0x078 Chipset                                0x0   ours: 0x0
   0x07c bGpuBehindBridge                       0x0   ours: 0x0
   0x07d bFlrSupported                          0x1   ours: host-derived
   0x07e b64bBar0Supported                      0x0   ours: host-derived
   0x07f bMnocAvailable                         0x0   ours: 0x0
   0x080 chipsetL1ssEnable                      0x0   ours: 0x0
   0x084 bUpstreamL0sUnsupported                0x0   ours: 0x0
   0x085 bUpstreamL1Unsupported                 0x0   ours: 0x0
   0x086 bUpstreamL1PorSupported                0x0   ours: 0x0
   0x087 bUpstreamL1PorMobileOnly               0x0   ours: 0x0
   0x088 bSystemHasMux                          0x0   ours: 0x0
   0x089 upstreamAddressValid                   0x1   ours: 0x1
   0x08a FHBBusInfo.deviceID                    0x0   ours: 0x0
   0x08c FHBBusInfo.vendorID                    0x0   ours: 0x0
   0x08e FHBBusInfo.subdeviceID                 0x0   ours: 0x0
   0x090 FHBBusInfo.subvendorID                 0x0   ours: 0x0
   0x092 FHBBusInfo.revisionID                  0x0   ours: 0x0
   0x094 chipsetIDInfo.deviceID                 0x0   ours: 0x0
   0x096 chipsetIDInfo.vendorID                 0x0   ours: 0x0
   0x098 chipsetIDInfo.subdeviceID              0x0   ours: 0x0
   0x09a chipsetIDInfo.subvendorID              0x0   ours: 0x0
   0x09c chipsetIDInfo.revisionID               0x0   ours: 0x0
   0x344 hypervisorType                         0x3   ours: 0x3
   0x348 virtualConfigBits                      0x0   ours: 0x0
   0x34a bIsPassthru                            0x1   ours: 0x1
   0x350 sysTimerOffsetNs                       0x18e9984da8ef6da8   ours: host-derived
   0x358 gspVFInfo.totalVFs                     0x0   ours: 0x0
   0x35c gspVFInfo.firstVFOffset                0x0   ours: 0x0
   0x360 gspVFInfo.FirstVFBar0Address           0x0   ours: 0x0
   0x368 gspVFInfo.FirstVFBar1Address           0x0   ours: 0x0
   0x370 gspVFInfo.FirstVFBar2Address           0x0   ours: 0x0
   0x378 gspVFInfo.b64bitBar0                   0x0   ours: 0x0
   0x379 gspVFInfo.b64bitBar1                   0x0   ours: 0x0
   0x37a gspVFInfo.b64bitBar2                   0x0   ours: 0x0
   0x380 bIsPrimary                             0x0   ours: host-derived
   0x381 bIsUnixHdmiFrlComplianceEnabled        0x1   ours: 0x1
   0x382 isGridBuild                            0x0   ours: 0x0
   0x384 pcieLinkCap                            0x457905   ours: host-derived
   0x388 gridBuildCsp                           0x0   ours: 0x0
   0x38c bPreserveVideoMemoryAllocations        0x0   ours: 0x0
   0x38d bTdrEventSupported                     0x0   ours: 0x0
   0x38e bFeatureStretchVblankCapable           0x0   ours: 0x0
   0x38f bEnableDynamicGranularityPageArrays    0x0   ours: 0x0
   0x390 bClockBoostSupported                   0x1   ours: host-derived
   0x398 hostPageSize                           0x1000   ours: host-derived
   0x3a0 bIsCmcBasedHws                         0x0   ours: 0x0
   0x3a1 bGspNocatEnabled                       0x0   ours: 0x0
   0x3a2 bS0ixSupport                           0x0   ours: 0x0
   0x3a3 bWindowChannelAlwaysMapped             0x1   ours: 0x1
   0x3a4 pciePowerControlValue                  0x0   ours: 0x0
   0x3a8 bPciePowerControlPresent               0x0   ours: 0x0
   0x3ac pf0DeviceControl2Reg                   0x0   ours: 0x0
   0x09e..0x344 acpiMethodData: as ours (no methods)

-- registry, packed order: stock 39 entries, ours 39 --
    0 stock EnableSystemMemoryPools=0x211                        ours EnableSystemMemoryPools=0x211
    1 stock CreateImexChannel0=0x0                               ours CreateImexChannel0=0x0
    2 stock ImexChannelCount=0x800                               ours ImexChannelCount=0x800
    3 stock DmaRemapPeerMmio=0x1                                 ours DmaRemapPeerMmio=0x1
    4 stock OpenRmEnableUnsupportedGpus=0x1                      ours OpenRmEnableUnsupportedGpus=0x1
    5 stock EnableDbgBreakpoint=0x0                              ours EnableDbgBreakpoint=0x0
    6 stock RmNvlinkBandwidthLinkCount=0x0                       ours RmNvlinkBandwidthLinkCount=0x0
    7 stock EnableGpuFirmwareLogs=0x2                            ours EnableGpuFirmwareLogs=0x2
    8 stock EnableGpuFirmware=0x12                               ours EnableGpuFirmware=0x12
    9 stock EnableResizableBar=0x0                               ours EnableResizableBar=0x0
   10 stock EnablePCIERelaxedOrderingMode=0x0                    ours EnablePCIERelaxedOrderingMode=0x0
   11 stock RegisterPCIDriver=0x1                                ours RegisterPCIDriver=0x1
   12 stock TegraGpuPgMask=0xffffffff                            ours TegraGpuPgMask=0xffffffff
   13 stock DynamicPowerManagementVideoMemoryThreshold=0xc8      ours DynamicPowerManagementVideoMemoryThreshold=0xc8
   14 stock DynamicPowerManagement=0x3                           ours DynamicPowerManagement=0x3
   15 stock S0ixPowerManagementVideoMemoryThreshold=0x100        ours S0ixPowerManagementVideoMemoryThreshold=0x100
   16 stock EnableS0ixPowerManagement=0x0                        ours EnableS0ixPowerManagement=0x0
   17 stock UseKernelSuspendNotifiers=0x0                        ours UseKernelSuspendNotifiers=0x0
   18 stock PreserveVideoMemoryAllocations=0x2                   ours PreserveVideoMemoryAllocations=0x2
   19 stock RmProfilingAdminOnly=0x1                             ours RmProfilingAdminOnly=0x1
   20 stock NvLinkDisable=0x0                                    ours NvLinkDisable=0x0
   21 stock EnableUserNUMAManagement=0x1                         ours EnableUserNUMAManagement=0x1
   22 stock EnableStreamMemOPs=0x0                               ours EnableStreamMemOPs=0x0
   23 stock IgnoreMMIOCheck=0x0                                  ours IgnoreMMIOCheck=0x0
   24 stock VMallocHeapMaxSize=0x0                               ours VMallocHeapMaxSize=0x0
   25 stock KMallocHeapMaxSize=0x0                               ours KMallocHeapMaxSize=0x0
   26 stock MemoryPoolSize=0x0                                   ours MemoryPoolSize=0x0
   27 stock EnablePCIeGen3=0x0                                   ours EnablePCIeGen3=0x0
   28 stock EnableMSI=0x1                                        ours EnableMSI=0x1
   29 stock UsePageAttributeTable=0xffffffff                     ours UsePageAttributeTable=0xffffffff
   30 stock InitializeSystemMemoryAllocations=0x1                ours InitializeSystemMemoryAllocations=0x1
   31 stock DeviceFileMode=0x1b6                                 ours DeviceFileMode=0x1b6
   32 stock DeviceFileGID=0x0                                    ours DeviceFileGID=0x0
   33 stock DeviceFileUID=0x0                                    ours DeviceFileUID=0x0
   34 stock ModifyDeviceFiles=0x1                                ours ModifyDeviceFiles=0x1
   35 stock RmLogonRC=0x1                                        ours RmLogonRC=0x1
   36 stock ResmanDebugLevel=0xffffffff                          ours ResmanDebugLevel=0xffffffff
   37 stock RMForcePcieConfigSave=0x1                            ours RMForcePcieConfigSave=0x1
   38 stock RMSecBusResetEnable=0x1                              ours RMSecBusResetEnable=0x1

-- GspFwWprMeta (stock; compare with ours at the same handoff) --
  0x00 0xdc3aae21371a60b3
  0x08 0x0000000000000001
  0x10 0x0000000111400000
  0x18 0x0000000004575000
  0x20 0x0000000111100000
  0x28 0x0000000000047000
  0x30 0x000000000000f200
  0x38 0x0000000000000a00
  0x40 0x0000000000000000
  0x48 0x00000001020a0000
  0x50 0x0000000000001000
  0x58 0x0000000000000000
  0x60 0x0000000000000000
  0x68 0x0000000000300000
  0x70 0x0000000000000000
  0x78 0x0000000000000000
  0x80 0x0000000008d00000
  0x88 0x0000000000000000
  0x90 0x0000000000000000
  0x98 0x0000000000000000
  0xa0 0x0000000000100000
  0xa8 0x0000000000000000
  0xb0 0x0000000000000000
  0xb8 0x0000000000000000
  0xc0 0x0000000000020000
  0xc8 0x0000000000000000
  0xd0 0x0000000000000000
  0xd8 0x0000000000000000
  0xe0 0x0000000102090000
  0xe8 0x0000000000001000
  0xf0 0x0192000000000000
  0xf8 0x0000000000000000

0 difference(s) in policy fields and registry

exec
/bin/bash -lc "grep -RInE 'pf0DeviceControl2Reg|pcieAtomicsCplDeviceCapMask|pciConfigMirrorBase|bWindowChannelAlwaysMapped|bIsUnixHdmiFrlComplianceEnabled' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src | head -150" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1352:    kbifReadPcieCplCapsFromConfigSpace_HAL(pGpu, pKernelBif, &pKernelBif->pcieAtomicsCplDeviceCapMask);
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c:1570:    pKernelBif->pf0DeviceControl2Reg = regVal;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4421:                                                    &rpcInfo->pciConfigMirrorBase,
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4439:        rpcInfo->pf0DeviceControl2Reg = pKernelBif->pf0DeviceControl2Reg;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4468:    rpcInfo->pcieAtomicsCplDeviceCapMask = GPU_GET_KERNEL_BIF(pGpu) ?
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4469:        GPU_GET_KERNEL_BIF(pGpu)->pcieAtomicsCplDeviceCapMask : 0U;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4513:    rpcInfo->bIsUnixHdmiFrlComplianceEnabled =
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4530:        rpcInfo->bWindowChannelAlwaysMapped = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED);

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_sysinfo_595.rs | sed -n '290,352p'
nl -ba src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs | tail -115
nl -ba src/nvidia/src/gpu/gsp_transport.rs | sed -n '2025,2045p'
nl -ba reports/blackwell-gb202-oracle-analysis.md | head -76
grep -RInE 'nv_rs_pci_host_info\\(|preserve_video_memory_allocations|NV_PARMS_595_DEFAULTS' src/nvidia/kernel kernel-open/nvidia tools/blackwell | head -150" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   290	    /// field against stock 595.99.02 in the same KVM/VFIO guest (oracle capture,
   291	    /// `reports/blackwell-gb202-oracle-analysis.md`). Zero, as stock sends them there:
   292	    /// `Chipset`, `FHBBusInfo`, `chipsetIDInfo`, `chipsetL1ssEnable`, the upstream-port ASPM
   293	    /// flags, `pcieAtomicsOpMask`, `pciePowerControl*`, `consoleMemSize`,
   294	    /// `bEnableDynamicGranularityPageArrays`, `bTdrEventSupported`; SR-IOV and simulation
   295	    /// are off. On bare metal stock may also fill the chipset fields from its tables.
   296	    /// `sysTimerOffsetNs` is patched in at boot (`SYS_TIMER_OFFSET_NS_OFFSET`), as stock sets
   297	    /// it after GFW boot.
   298	    pub fn for_host(h: &HostPciInfo) -> Self {
   299	        Self {
   300	            gpu_phys_addr: h.bar0,
   301	            gpu_phys_fb_addr: h.bar1,
   302	            // gpumgrAttachGpu: no IMEM BAR → the BAR0 PRAMIN window.
   303	            gpu_phys_inst_addr: if h.bar2 != 0 {
   304	                h.bar2
   305	            } else {
   306	                h.bar0 + 0x70_0000
   307	            },
   308	            nv_domain_bus_device_func: encode_domain_bus_device(h.domain, h.bus, h.slot),
   309	            max_user_va: h.max_user_va,
   310	            pci_device_id: (u32::from(h.device_id) << 16) | u32::from(h.vendor_id),
   311	            pci_sub_device_id: (u32::from(h.subsystem_id) << 16) | u32::from(h.subsystem_vendor_id),
   312	            pci_revision_id: h.revision_id.into(),
   313	            oor_arch: OOR_ARCH_X86_64,
   314	            // `clConstruct_IMPL` sets IO coherency by default (only Tegra clears it). In an
   315	            // HVM guest `gpuDetermineVirtualMode`-path `_setPlatformNoHostbridgeDetect(TRUE)`
   316	            // skips host-bridge detection, so no chipset setup function sets
   317	            // PCIE_CONFIG_ACCESSIBLE; passthrough sets NOSNOOP_NOT_CAPABLE (Codex r21, a
   318	            // static prediction to confirm with the stock oracle capture).
   319	            cl_pdb_properties: (1 << cl_pdb::IS_CHIPSET_IO_COHERENT)
   320	                | if h.kvm_passthrough_guest {
   321	                    1 << cl_pdb::NOSNOOP_NOT_CAPABLE
   322	                } else {
   323	                    1 << cl_pdb::PCIE_CONFIG_ACCESSIBLE
   324	                },
   325	            // `objClInitGpuPortData`: valid either for the found upstream port or, when none
   326	            // is found (hypervisor), for the assumed 0:0.0.
   327	            upstream_address_valid: 1,
   328	            flr_supported: h.flr_supported,
   329	            b64b_bar0_supported: h.bar0_is_64bit,
   330	            hypervisor_type: if h.kvm_passthrough_guest {
   331	                OS_HYPERVISOR_KVM
   332	            } else {
   333	                OS_HYPERVISOR_UNKNOWN
   334	            },
   335	            is_passthru: h.kvm_passthrough_guest,
   336	            is_primary: h.is_primary,
   337	            pcie_link_cap: h.link_cap,
   338	            preserve_video_memory_allocations: h.preserve_video_memory_allocations,
   339	            host_page_size: h.host_page_size,
   340	            // kbifCacheDeviceControlStatus2Reg is the no-op stub off GB100/GB102/GB11x.
   341	            pf0_device_control2_reg: 0,
   342	            pci_config_mirror_base: GB20X_PCI_CONFIG_MIRROR_BASE,
   343	            pci_config_mirror_size: GB20X_PCI_CONFIG_MIRROR_SIZE,
   344	            pcie_atomics_cpl_device_cap_mask: cpl_atomics_mask(h.device_caps2),
   345	            // NVOC defaults: PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED (g_gpu_nvoc.c) and
   346	            // PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED (g_kern_disp_nvoc.c) are set.
   347	            unix_hdmi_frl_compliance: true,
   348	            window_channel_always_mapped: true,
   349	            acpi_methods_absent: true,
   350	            ..Self::default()
   351	        }
   352	    }
   212	#[test]
   213	fn dump_for_oracle() {
   214	    if std::env::var_os("NV_RS_ORACLE_DUMP").is_none() {
   215	        return;
   216	    }
   217	    let s = sample();
   218	    for (k, v) in c_fields(&s) {
   219	        std::println!("ORACLE\tfield\t{k}\t{v:#x}");
   220	    }
   221	    let mut out = [0u8; GSP_SYSTEM_INFO_595_BYTES];
   222	    s.encode(&mut out).unwrap();
   223	    let hex: String = out.iter().map(|b| format!("{b:02x}")).collect();
   224	    std::println!("ORACLE\tbytes\t{hex}");
   225	}
   226	
   227	#[test]
   228	fn for_host_maps_this_machines_gpu() {
   229	    // RTX PRO 6000 Blackwell WS at 0000:01:00.0 in a KVM guest.
   230	    let h = HostPciInfo {
   231	        bar0: 0xfb00_0000,
   232	        bar1: 0x40_0000_0000,
   233	        bar2: 0x60_0000_0000,
   234	        bar0_is_64bit: false,
   235	        domain: 0,
   236	        bus: 1,
   237	        slot: 0,
   238	        vendor_id: 0x10de,
   239	        device_id: 0x2bb1,
   240	        subsystem_vendor_id: 0x10de,
   241	        subsystem_id: 0x204b,
   242	        revision_id: 0xa1,
   243	        link_cap: 0x0047_a845,
   244	        device_caps2: 0x0007_0993,
   245	        flr_supported: true,
   246	        is_primary: false,
   247	        kvm_passthrough_guest: true,
   248	        max_user_va: 0x7fff_ffff_f000,
   249	        host_page_size: 4096,
   250	        preserve_video_memory_allocations: true,
   251	    };
   252	    let s = GspSystemInfo595::for_host(&h);
   253	    assert_eq!(s.pci_device_id, 0x2bb1_10de);
   254	    assert_eq!(s.pci_sub_device_id, 0x204b_10de);
   255	    assert_eq!(s.nv_domain_bus_device_func, 0x100);
   256	    assert_eq!(
   257	        (s.hypervisor_type, s.is_passthru),
   258	        (OS_HYPERVISOR_KVM, true)
   259	    );
   260	    // NOSNOOP_NOT_CAPABLE (17, passthrough) and IS_CHIPSET_IO_COHERENT (32, clConstruct
   261	    // default) in 595 clSyncWithGsp order; no host-bridge detection in an HVM guest, so
   262	    // no PCIE_CONFIG_ACCESSIBLE (0).
   263	    assert_eq!(s.cl_pdb_properties, (1 << 17) | (1 << 32));
   264	    assert_eq!(s.upstream_address_valid, 1);
   265	    let bare = GspSystemInfo595::for_host(&HostPciInfo {
   266	        kvm_passthrough_guest: false,
   267	        ..h
   268	    });
   269	    assert_eq!(
   270	        (bare.hypervisor_type, bare.is_passthru),
   271	        (OS_HYPERVISOR_UNKNOWN, false)
   272	    );
   273	    assert_eq!(bare.cl_pdb_properties, 1 | (1 << 32));
   274	}
   275	
   276	/// The `GspSystemInfo` stock 595.99.02 sent GSP-RM (INIT_DONE result 0) in the same
   277	/// KVM/VFIO guest as attempt 2 (`reports/blackwell-gb202-oracle-serial.log`, 2026-12-04).
   278	const STOCK_GB202_KVM_GUEST: &[u8; GSP_SYSTEM_INFO_595_BYTES] =
   279	    include_bytes!("stock_gb202_kvm_guest.bin");
   280	
   281	#[test]
   282	fn for_host_matches_the_stock_oracle_capture_byte_for_byte() {
   283	    // The guest's facts, from its config/resource dump in the oracle log.
   284	    let h = HostPciInfo {
   285	        bar0: 0xf800_0000,
   286	        bar1: 0xe00_0000_0000,
   287	        bar2: 0xe20_0000_0000,
   288	        bar0_is_64bit: false,
   289	        domain: 0,
   290	        bus: 0,
   291	        slot: 3,
   292	        vendor_id: 0x10de,
   293	        device_id: 0x2bb1,
   294	        subsystem_vendor_id: 0x10de,
   295	        subsystem_id: 0x204b,
   296	        revision_id: 0xa1,
   297	        link_cap: 0x0045_7905,     // config 0x6c
   298	        device_caps2: 0x0007_0993, // config 0x84
   299	        flr_supported: true,       // config 0x64 bit 28
   300	        is_primary: false,
   301	        kvm_passthrough_guest: true,
   302	        max_user_va: 0x7fff_ffff_f000,
   303	        host_page_size: 4096,
   304	        preserve_video_memory_allocations: false,
   305	    };
   306	    let mut ours = [0u8; GSP_SYSTEM_INFO_595_BYTES];
   307	    GspSystemInfo595::for_host(&h).encode(&mut ours).unwrap();
   308	    // Set later in the boot from run-specific state: the notifier surface address, the
   309	    // timer offset (wall clock) and the FSP clock-boost answer.
   310	    let s = STOCK_GB202_KVM_GUEST;
   311	    ours[0x30..0x38].copy_from_slice(&s[0x30..0x38]);
   312	    ours[SYS_TIMER_OFFSET_NS_OFFSET..SYS_TIMER_OFFSET_NS_OFFSET + 8]
   313	        .copy_from_slice(&s[SYS_TIMER_OFFSET_NS_OFFSET..SYS_TIMER_OFFSET_NS_OFFSET + 8]);
   314	    ours[CLOCK_BOOST_SUPPORTED_OFFSET] = s[CLOCK_BOOST_SUPPORTED_OFFSET];
   315	    let diff: Vec<usize> = (0..GSP_SYSTEM_INFO_595_BYTES)
   316	        .filter(|&i| ours[i] != s[i])
   317	        .collect();
   318	    assert!(diff.is_empty(), "bytes differ from stock at {diff:x?}");
   319	}
   320	
   321	#[test]
   322	fn completer_atomics_mask_follows_devcap2_bits() {
   323	    assert_eq!(cpl_atomics_mask(0x0007_0993), 0x3f);
   324	    assert_eq!(cpl_atomics_mask(1 << 9), 1 << 6);
   325	    assert_eq!(cpl_atomics_mask(0), 0);
   326	}
  2025	                m.padding[1],
  2026	            ],
  2027	        );
  2028	        put(0xf4, &m.pmu_reserved_size.to_le_bytes());
  2029	        // sizeOfRadix3Elf and sizeOfSignature come from the image: the simulated ELF has a
  2030	        // 64-byte signature (-> 0x100 after the 256-byte alignment) where the real
  2031	        // `.fwsignature_gb20x` is 0x1000 (stock's value, and align_up(0x1000) == 0x1000).
  2032	        assert_eq!(m.size_of_signature, 0x100);
  2033	        let from_image = |i: usize| (0x18..0x20).contains(&i) || (0x50..0x58).contains(&i);
  2034	        let diff: std::vec::Vec<usize> = (0..256)
  2035	            .filter(|&i| !from_image(i) && ours[i] != STOCK_GB202_WPR_META[i])
  2036	            .collect();
  2037	        assert!(diff.is_empty(), "WPR meta differs from stock at {diff:x?}");
  2038	    }
  2039	
  2040	    #[test]
  2041	    fn r595_gb202_wpr_meta_uses_595_sizes() {
  2042	        // GB202 (arch 0x1b, impl 0x2), 96 GiB, 595.99.02 container.
  2043	        let boot_id = BootId::from_pmc_boot(0x1b20_00a1, 0x1b20_0000);
  2044	        let elf = build_sim_gsp_elf(b"595.99.02\0", ".fwsignature_gb20x", 0x1_0000);
  2045	        let mut cfg = GspBootConfig {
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
src/nvidia/kernel/gsp_bringup.rs:2368:    fn nv_rs_pci_host_info(pci: *mut core::ffi::c_void, out: *mut HostPciInfoFfi) -> i32;
src/nvidia/kernel/gsp_bringup.rs:2391:    let rc = unsafe { nv_rs_pci_host_info(pci, &mut f) };
src/nvidia/kernel/gsp_bringup.rs:2415:        preserve_video_memory_allocations: false,
src/nvidia/kernel/gsp_bringup.rs:2421:        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
kernel-open/nvidia/pci_adapter.c:604:int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
kernel-open/nvidia/pci_adapter.c:663:int nv_rs_pci_host_info(struct nv_rs_pci *p, struct nv_rs_host_pci_info *out)
kernel-open/nvidia/pci_adapter.h:42:int nv_rs_pci_host_info(struct nv_rs_pci *pci, struct nv_rs_host_pci_info *out);
tools/blackwell/oracle_diff.py:197:    names = re.findall(r'^\s+"(\w+)",$', src.split("NV_PARMS_595_DEFAULTS")[0], re.M)
tools/blackwell/oracle_diff.py:198:    vals_src = src.split("NV_PARMS_595_DEFAULTS: [u32; 37] = [")[1].split("];")[0]

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2330,2505p'
grep -nEi 'libos|FMC|registry|sysinfo|boot_args|r595.*input|preserve' src/nvidia/kernel/gsp_bringup.rs | tail -130
grep -nEi 'NVORACLE|libos|FMC|registry' reports/blackwell-gb202-oracle-patch.diff | head -120" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
  2352	    device_caps2: u32,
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
  2409	        device_caps2: f.device_caps2,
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
  2445	}
  2446	
  2447	/// Bring-up notes `0x47530030..` for a failed R595 boot step, in
  2448	/// `r595_failure_snapshot` order.
  2449	const NOTE_R595_FAILURE: u32 = 0x4753_0030;
  2450	
  2451	#[inline(never)]
  2452	#[allow(clippy::too_many_arguments)]
  2453	fn note_r595_failure(
  2454	    pci: *mut core::ffi::c_void,
  2455	    host: &mut R595Host<'_>,
  2456	    step: nv_rs_core::gpu::gsp_boot_r595::R595Step,
  2457	    status: NvStatus,
  2458	    elem: &[u8; nv_rs_core::gpu::gsp_msgq::ELEMENT_BUF_BYTES],
  2459	    q: &GspRpcQueue,
  2460	    fsp_pkt: &[u8; nv_rs_core::gpu::gsp_fsp::FSP_PACKET_BYTES],
  2461	    gsp_regs_accessible: bool,
  2462	) {
  2463	    // Everything that needs no MMIO first (Codex rounds 16/17): step and status, what FSP
  2464	    // last answered, and the boot-event evidence. A register read that wedges below must
  2465	    // not cost the primary diagnosis.
  2466	    unsafe {
  2467	        nv_rs_bringup_note(pci, NOTE_R595_FAILURE, step as u32);
  2468	        nv_rs_bringup_note(pci, NOTE_R595_FAILURE + 1, status.0);
  2469	    }
  2470	    // NVDM type, taskId, commandNvdmType, errorCode (after the snapshot words).
  2471	    let fsp = nv_rs_core::gpu::gsp_fsp::last_response_fields(fsp_pkt);
  2472	    let base = NOTE_R595_FAILURE + nv_rs_core::gpu::gsp_boot_r595::R595_SNAPSHOT_WORDS as u32;
  2473	    for (i, v) in fsp.iter().enumerate() {
  2474	        unsafe { nv_rs_bringup_note(pci, base + i as u32, *v) };
  2475	    }
  2476	    // `gsp_boot_r595::diag`: host-service requests, the first OS_ERROR_LOG with its text,
  2477	    // the first HS-binary request's parameters, at notes 0x47530050..77.
  2478	    for (i, v) in q.rpc_diag.iter().enumerate() {
  2479	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_BOOT_EVENTS + i as u32, *v) };
  2480	    }
  2481	    // Registers last; GSP falcon registers only once FSP released the target mask.
  2482	    let words = nv_rs_core::gpu::gsp_boot_r595::r595_failure_snapshot(
  2483	        host,
  2484	        step,
  2485	        status,
  2486	        elem,
  2487	        q,
  2488	        gsp_regs_accessible,
  2489	    );
  2490	    for (i, v) in words.iter().enumerate().skip(2) {
  2491	        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
  2492	    }
  2493	}
  2494	
  2495	const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
  2496	
  2497	/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
  2498	/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
  2499	/// page. No sysmem FRTS: `PF_KERNEL_ONLY` disables it. The params page points pointing at the WPR meta
  2500	/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
  2501	/// as `_kgspMemdescToDmaTarget` maps them. `regkeys` is 0: no CC, no NVLink encryption.
  2502	#[inline(never)]
  2503	fn prepare_r595_fsp_dma(
  2504	    ws: &mut GspWorkspace,
  2505	    dma: &mut LinuxDma,
44:        gsp_boot_args::{log_regions, LibosVersion, LIBOS_INIT_ARGS_BYTES},
261:    r595_libos: Option<DmaBuffer>,
264:    r595_logs: [Option<DmaBuffer>; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS],
265:    r595_libos_page: [u8; LIBOS_INIT_ARGS_BYTES],
266:    r595_rmargs_page: [u8; LIBOS_INIT_ARGS_BYTES],
271:    r595_fmc_image: Option<DmaBuffer>,
272:    r595_fmc_params: Option<DmaBuffer>,
277:    r595_fmc_params_page: [u8; nv_rs_core::gpu::gsp_fsp::GSP_FMC_BOOT_PARAMS_BYTES],
278:    // Init-RPC payloads (`GspSystemInfo`, packed registry).
279:    r595_sysinfo: [u8; nv_rs_core::gpu::gsp_sysinfo_595::GSP_SYSTEM_INFO_595_BYTES],
280:    r595_registry: [u8; R595_REGISTRY_BYTES],
281:    r595_registry_len: usize,
292:/// Room for the stock registry table (`gsp_registry_595`, ~1.6 KiB).
293:const R595_REGISTRY_BYTES: usize = 2048;
339:        addr_of_mut!((*ws).r595_libos).write(None);
342:        for i in 0..nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS {
345:        addr_of_mut!((*ws).r595_fmc_image).write(None);
346:        addr_of_mut!((*ws).r595_fmc_params).write(None);
1065:                        // Other async GSP notification events (e.g. POST_EVENT, UCODE_LIBOS_PRINT)
1683:/// R595 boot memory that FSP / GSP-FMC may still address after a failed boot whose stop
2181:    ok &= release_slot(&mut ws.r595_libos, dma);
2185:    ok &= release_slot(&mut ws.r595_fmc_image, dma);
2186:    ok &= release_slot(&mut ws.r595_fmc_params, dma);
2218:/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
2227:    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
2241:    ws.r595_libos = Some(DmaBuffer::allocate(dma, LIBOS_INIT_ARGS_BYTES as u64)?);
2244:        nv_rs_core::gpu::gsp_boot_args::RMARGS_BYTES,
2246:    ws.r595_addrs.logs = [0; nv_rs_core::gpu::gsp_boot_args::MAX_LOG_REGIONS];
2266:    let (Some(libos), Some(rmargs)) = (ws.r595_libos.as_ref(), ws.r595_rmargs.as_ref()) else {
2275:    ws.r595_addrs.libos_args = libos.mapping.address;
2298:            &mut ws.r595_libos_page,
2307:        dma.write_backing(&libos.backing, 0, &ws.r595_libos_page)
2378:/// function (`_kgspPrepareSystemInfo`) and the stock registry table
2379:/// (`_kgspPrepareRegistry`, `nv-reg.h` defaults).
2386:    use nv_rs_core::gpu::{gsp_registry_595, gsp_sysinfo_595};
2395:    let h = gsp_sysinfo_595::HostPciInfo {
2415:        preserve_video_memory_allocations: false,
2417:    let mut info = gsp_sysinfo_595::GspSystemInfo595::for_host(&h);
2419:    info.encode(&mut ws.r595_sysinfo).ok_or(-22)?;
2420:    ws.r595_registry_len = gsp_registry_595::encode_stock_registry_595(
2421:        &gsp_registry_595::NV_PARMS_595_DEFAULTS,
2422:        &mut ws.r595_registry,
2436:        d.fmc_error,
2497:/// FSP start memory (`kgspPrepareForBootstrap_GH100`): the GSP-FMC image (mapped and
2498:/// zeroed at `align_up(size, 4 KiB)` like stock, then copied) and the `GSP_FMC_BOOT_PARAMS`
2500:/// (cached sysmem → coherent target) and the LibOS init args (uncached → non-coherent),
2508:    use nv_rs_core::gpu::gsp_fsp::{GspDmaTarget, GspFmcBootParams};
2509:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2510:    let image_alloc = (fmc.image.len() as u64).next_multiple_of(0x1000);
2511:    ws.r595_fmc_image = Some(DmaBuffer::allocate(dma, image_alloc)?);
2512:    ws.r595_fmc_params = Some(DmaBuffer::allocate(dma, 0x1000)?);
2513:    let img = ws.r595_fmc_image.as_ref().ok_or(-12)?;
2514:    unsafe { dma.write_backing(&img.backing, 0, fmc.image) }.map_err(|e| e.0)?;
2517:    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
2518:    GspFmcBootParams {
2523:        libos_args_target: GspDmaTarget::NoncoherentSystem,
2524:        libos_args_offset: libos,
2526:    .encode(&mut ws.r595_fmc_params_page);
2527:    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
2528:    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
2639:    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
2667:    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
2695:            let o = nv_rs_core::gpu::gsp_sysinfo_595::SYS_TIMER_OFFSET_NS_OFFSET;
2697:                st.r595_sysinfo[o + i] = *b;
2705:            st.r595_sysinfo[nv_rs_core::gpu::gsp_sysinfo_595::CLOCK_BOOST_SUPPORTED_OFFSET] =
2756:            system_info: &state.r595_sysinfo,
2757:            registry: &state.r595_registry[..state.r595_registry_len],
2760:            fmc_image_dma: state.r595_fmc_image.as_ref().ok_or(-12)?.mapping.address,
2761:            fmc_hash384: fmc.hash384,
2762:            fmc_signature: fmc.signature,
2763:            fmc_public_key: fmc.public_key,
2764:            fmc_params_dma: state.r595_fmc_params.as_ref().ok_or(-12)?.mapping.address,
3059:    // Preserve software-only no-write gate when bringup=0.
3257:            // Push Dynamic BAR1 P2P + unprivileged profiling + optional ECC disable registry table.
3265:                    let reg_cfg = nv_rs_core::gpu::gsp_rpc::GspUnlockRegistryConfig {
3271:                    if let Ok(reg_len) = nv_rs_core::gpu::gsp_rpc::pack_unlock_registry(
3297:                            func::SET_REGISTRY,
8:+    // NVORACLE: the populated GspFwWprMeta (256 bytes). Diagnostic build only.
22:+            NV_PRINTF(LEVEL_ERROR, "NVORACLE wpr %03x %s\n", off, line);
33:+    // NVORACLE: the INIT_DONE verdict GSP-RM gave stock. Diagnostic build only.
34:+    NV_PRINTF(LEVEL_ERROR, "NVORACLE initdone result 0x%x private 0x%x\n",
46:+    // NVORACLE: dump the first command-queue messages (init RPCs) as sent, for a byte
49:+        static NvU32 nvOracleSent = 0;
51:+        // Init RPCs only (GSP_SET_SYSTEM_INFO, SET_REGISTRY, CONTINUATION_RECORD), bounded.
52:+        if ((fn == 0x48 || fn == 0x49 || fn == 0x47) && nvOracleSent < 16)
55:+            NV_PRINTF(LEVEL_ERROR, "NVORACLE tx %u len %u fn 0x%x seq %u gpu %x\n", nvOracleSent,
68:+                NV_PRINTF(LEVEL_ERROR, "NVORACLE %u %05x %s\n", nvOracleSent, off, line);
70:+            nvOracleSent++;

exec
/bin/bash -lc "grep -nEi 'config|"'^.{0,10}(60|80):|preserve|libos|fmc|rmmod_ok|INIT_DONE|NVORACLE tx'"' reports/blackwell-gb202-oracle-serial.log | head -100
cat reports/blackwell-gb202-r595-attempt-2-analysis.md | head -100
nl -ba src/nvidia/src/gpu/gsp_registry_595.rs | head -280" in /mnt/6tb/nvdriver
 succeeded in 0ms:
38:[    0.000316] x86/PAT: Configuration [0-7]: WB  WC  UC- UC  WB  WP  UC- WT  
60:[    0.002620] No NUMA configuration found
71:[    0.002959] ACPI: Using ACPI (MADT) for SMP configuration information
185:[    0.132953] smpboot: x86: Booting SMP configuration:
211:[    0.143913] PCI: Using configuration type 1 for base access
229:[    0.153169] acpi PNP0A08:00: _OSC: OS supports [ExtendedConfig ASPM ClockPM Segments MSI EDR HPX-Type3]
270:[    0.168776] ACPI: PCI: Interrupt link LNKA configured for IRQ 10
271:[    0.168812] ACPI: PCI: Interrupt link LNKB configured for IRQ 10
272:[    0.168843] ACPI: PCI: Interrupt link LNKC configured for IRQ 11
273:[    0.168886] ACPI: PCI: Interrupt link LNKD configured for IRQ 11
274:[    0.168928] ACPI: PCI: Interrupt link LNKE configured for IRQ 10
275:[    0.168967] ACPI: PCI: Interrupt link LNKF configured for IRQ 10
276:[    0.168967] ACPI: PCI: Interrupt link LNKG configured for IRQ 11
277:[    0.168967] ACPI: PCI: Interrupt link LNKH configured for IRQ 11
278:[    0.168967] ACPI: PCI: Interrupt link GSIA configured for IRQ 16
279:[    0.168967] ACPI: PCI: Interrupt link GSIB configured for IRQ 17
280:[    0.168967] ACPI: PCI: Interrupt link GSIC configured for IRQ 18
281:[    0.168967] ACPI: PCI: Interrupt link GSID configured for IRQ 19
282:[    0.168967] ACPI: PCI: Interrupt link GSIE configured for IRQ 20
283:[    0.168967] ACPI: PCI: Interrupt link GSIF configured for IRQ 21
284:[    0.168967] ACPI: PCI: Interrupt link GSIG configured for IRQ 22
285:[    0.168967] ACPI: PCI: Interrupt link GSIH configured for IRQ 23
328:[    0.263381] TCP: Hash tables configured (established 65536 bind 65536)
376:[    0.308493] device-mapper: core: CONFIG_IMA_DISABLE_HTABLE is disabled. Duplicate IMA measurements will not be recorded in the IMA log.
439:GB202_ORACLE_CONFIG_BEGIN 0000:00:03.0
466:GB202_ORACLE_CONFIG_END
484:[    3.790670] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE tx 0 len 1024 fn 0x48 seq 0 gpu 0
517:[    3.790688] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE tx 1 len 1534 fn 0x49 seq 1 gpu 0
569:GB202_ORACLE_RMMOD_OK
610:[    0.000316] x86/PAT: Configuration [0-7]: WB  WC  UC- UC  WB  WP  UC- WT  
632:[    0.002620] No NUMA configuration found
643:[    0.002959] ACPI: Using ACPI (MADT) for SMP configuration information
759:[    0.132953] smpboot: x86: Booting SMP configuration:
785:[    0.143913] PCI: Using configuration type 1 for base access
803:[    0.153169] acpi PNP0A08:00: _OSC: OS supports [ExtendedConfig ASPM ClockPM Segments MSI EDR HPX-Type3]
844:[    0.168776] ACPI: PCI: Interrupt link LNKA configured for IRQ 10
845:[    0.168812] ACPI: PCI: Interrupt link LNKB configured for IRQ 10
846:[    0.168843] ACPI: PCI: Interrupt link LNKC configured for IRQ 11
847:[    0.168886] ACPI: PCI: Interrupt link LNKD configured for IRQ 11
848:[    0.168928] ACPI: PCI: Interrupt link LNKE configured for IRQ 10
849:[    0.168967] ACPI: PCI: Interrupt link LNKF configured for IRQ 10
850:[    0.168967] ACPI: PCI: Interrupt link LNKG configured for IRQ 11
851:[    0.168967] ACPI: PCI: Interrupt link LNKH configured for IRQ 11
852:[    0.168967] ACPI: PCI: Interrupt link GSIA configured for IRQ 16
853:[    0.168967] ACPI: PCI: Interrupt link GSIB configured for IRQ 17
854:[    0.168967] ACPI: PCI: Interrupt link GSIC configured for IRQ 18
855:[    0.168967] ACPI: PCI: Interrupt link GSID configured for IRQ 19
856:[    0.168967] ACPI: PCI: Interrupt link GSIE configured for IRQ 20
857:[    0.168967] ACPI: PCI: Interrupt link GSIF configured for IRQ 21
858:[    0.168967] ACPI: PCI: Interrupt link GSIG configured for IRQ 22
859:[    0.168967] ACPI: PCI: Interrupt link GSIH configured for IRQ 23
904:[    0.263381] TCP: Hash tables configured (established 65536 bind 65536)
952:[    0.308493] device-mapper: core: CONFIG_IMA_DISABLE_HTABLE is disabled. Duplicate IMA measurements will not be recorded in the IMA log.
1035:[    3.790670] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE tx 0 len 1024 fn 0x48 seq 0 gpu 0
1068:[    3.790688] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE tx 1 len 1534 fn 0x49 seq 1 gpu 0
# GB202 R595 attempt 2: analysis (2026-12-04)

The operator ran attempt 2 at 12:19 JST. Inputs:
- module `e431b9bf…`, gate 1, `bringup=1`
- Codex round 19 GO
- QEMU exit 0, guest powered off

Verdict: **FAIL** (`GB202_R595_ATTEMPT_FAIL`, `OPEN_RC=1`). The run got much further than
attempt 1.

- Log: `reports/blackwell-gb202-r595-attempt-serial.log`
- Attempt 1 log: `reports/blackwell-gb202-r595-attempt-1-serial.log`
- Decoded with `tools/blackwell/decode_r595_notes.py`.

## What happened

| t (s) | Evidence | Meaning |
|---|---|---|
| 0.438 | `47530002 9`, `47530001 1` | GB20x family, R595 boot entered |
| 0.481 | `47530003 0457f7f0` | Firmware loaded (72,875,504 bytes) |
| 3.593 | `47530001 2` | Staging done, WPR meta written |
| ≈3.6–4.4 | FSP fields: type 0x15 (`FSP_RESPONSE`), command 0x14 (COT), errorCode 0 | **FSP accepted the chain of trust** |
| | `FSP_BOOT_SCRATCH 0xff`, `GSP_FMC_ERROR 0`, `MAILBOX0 0`, `RISCV_CPUCTL 0x180` (active) | GSP-FMC started GSP-RM without an error. The lockdown and mailbox checks passed |
| | `rx_records 6` (statq `read_ptr` = `write_ptr` = 6): history `UCODE_LIBOS_PRINT` ×3, then `GSP_INIT_DONE` | **GSP-RM ran, linked the queues and sent messages** |
| | INIT_DONE record: `header_version 0x03000000`, `length 0x21`, **`rpc_result 0x40`** | **GSP-RM reports its own init failed: `NV_ERR_INVALID_STATE`** |
| | Snapshot step 6 (wait INIT_DONE), status 0x40, no reject (`last_rx_reject 0`), no `LOAD_EXEC` request, no `OS_ERROR_LOG` | Not a transport, queue or host-service problem |
| 4.403 | `47530005 dead0001`, `47530007 00050005` | Boot phase failed with −EIO; parked (COT sent, HALTED not observed) |

`cmdq.read_ptr(GSP) 0` is not evidence. That field is refreshed only when the host next checks for
send space, which never happened after boot.

## Conclusions

1. **The chain of trust works.** The FSP COT, GSP-FMC, WPR2, GSP-RM start, queue linking and the
   R595 message transport all ran on real GB202 hardware.
2. **Attempt 1 was most likely the same failure.** Attempt 1 failed the same way about 0.8 s after
   stage 2. Its strict header-version check (since removed) rejected the INIT_DONE record before its
   result could be read.
3. **GSP-RM's initialisation fails internally with `NV_ERR_INVALID_STATE`.** Stock handles this the
   same way: `kgspWaitForRmInitDone_IMPL` returns `rpc_result` through `NV_ASSERT_OK_OR_RETURN`. The
   host side behaved correctly. GSP-RM rejected something it was given or found.
4. **Ruled out:** `GSP_LOAD_EXEC_HS_BINARY` (never requested), queue or header strictness (no
   rejects), and an `OS_ERROR_LOG` crash (none). **Not ruled out:** the GSP-RM inputs.
   - **Most likely:** `GspSystemInfo` fields left at zero, unlike stock. These are the chipset IDs,
     `FHBBusInfo`, the ASPM and PCIe atomics masks, `acpiMethodData` and `consoleMemSize`.
   - **Also possible:** the registry content, or `GspFwWprMeta` and heap sizing.
5. **The cause cannot be determined from the host side.** GSP-RM writes the reason into its LibOS
   log buffers (`LOGINIT`, `LOGRM`), which we allocate but never read. The three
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
  bus without a PCIe root port, so the next attempt should put it behind
  `-device pcie-root-port`.
- **Stock succeeds:** the diff names the inputs to fix.

It is lower risk than our attempts, because stock tears GSP-RM down cleanly on close.

Operator procedure: steps 0–1 are the same as `vfio_gb202_plan.py`. Start from a GPU reset and
the group bound to vfio-pci. Then:

    timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 \
      -global q35-pcihost.pci-hole64-size=512G \
      -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 \
      -kernel target/vm/vmlinuz -initrd target/vm-gb202-oracle/initramfs.cpio.gz \
      -append 'console=ttyS0 panic=-1' -nographic -no-reboot -serial mon:stdio \
      > reports/blackwell-gb202-oracle-serial.log 2>&1; echo $? > target/vm-gb202-oracle/qemu.rc

Then run `python3 tools/blackwell/oracle_diff.py reports/blackwell-gb202-oracle-serial.log`.
Fix the inputs, run a Codex review, build gate-on, archive, reach READY, and only then make an
approved attempt 3.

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
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4390,4550p'
grep -RInE 'upstreamAddressValid|_acpiCacheMethodData\\(|PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED|PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED' src/nvidia/src | head -130" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
src/nvidia/src/kernel/platform/acpi_common.c:1201:    _acpiCacheMethodData(pGpu);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4492:    rpcInfo->upstreamAddressValid     = pGpu->gpuClData.upstreamPort.addr.valid;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4514:        pGpu->getProperty(pGpu, PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4530:        rpcInfo->bWindowChannelAlwaysMapped = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED);

exec
/bin/bash -lc "nl -ba reports/blackwell-gb202-oracle-serial.log | sed -n '435,468p;484,489p;517,521p'
nl -ba src/nvidia/src/gpu/gsp_boot_args.rs | head -340
grep -nE 'build_.*(args|boot)|libos|log_regions|regkeys' src/nvidia/src/gpu/gsp_boot_r595.rs | head -100" in /mnt/6tb/nvdriver
 succeeded in 0ms:
   435	[    0.455708] Freeing unused kernel image (rodata/data gap) memory: 1712K
   436	[    0.461035] x86/mm: Checked W+X mappings: passed, no W+X pages found.
   437	[    0.461039] Run /init as init process
   438	GB202_ORACLE_START
   439	GB202_ORACLE_CONFIG_BEGIN 0000:00:03.0
   440	00000000  de 10 b1 2b 03 01 10 00  a1 00 00 03 00 00 00 00  |...+............|
   441	00000010  00 00 00 f8 0c 00 00 00  00 0e 00 00 0c 00 00 00  |................|
   442	00000020  20 0e 00 00 01 c0 00 00  00 00 00 00 de 10 4b 20  | .............K |
   443	00000030  00 00 08 fc 40 00 00 00  00 00 00 00 0b 01 00 00  |....@...........|
   444	00000040  01 48 13 00 08 00 00 00  05 9c 88 01 00 00 00 00  |.H..............|
   445	00000050  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   446	00000060  10 9c 12 00 21 8e 2c 11  3f 19 00 00 05 79 45 00  |....!.,.?....yE.|
   447	00000070  40 01 05 11 00 00 00 00  00 00 00 00 00 00 00 00  |@...............|
   448	00000080  00 00 00 00 93 09 07 00  49 04 00 00 3e 00 80 01  |........I...>...|
   449	00000090  05 00 1e 00 00 00 00 00  00 00 00 00 09 00 14 01  |................|
   450	000000a0  00 00 00 00 00 00 00 00  00 00 00 00 00 00 00 00  |................|
   451	*
   452	00000100
   453	0x00000000f8000000 0x00000000fbffffff 0x0000000000040200
   454	0x00000e0000000000 0x00000e1fffffffff 0x000000000014220c
   455	0x0000000000000000 0x0000000000000000 0x0000000000000000
   456	0x00000e2000000000 0x00000e2001ffffff 0x000000000014220c
   457	0x0000000000000000 0x0000000000000000 0x0000000000000000
   458	0x000000000000c000 0x000000000000c07f 0x0000000000040101
   459	0x00000000000c0000 0x00000000000dffff 0x0000000000000212
   460	0x0000000000000000 0x0000000000000000 0x0000000000000000
   461	0x0000000000000000 0x0000000000000000 0x0000000000000000
   462	0x0000000000000000 0x0000000000000000 0x0000000000000000
   463	0x0000000000000000 0x0000000000000000 0x0000000000000000
   464	0x0000000000000000 0x0000000000000000 0x0000000000000000
   465	0x0000000000000000 0x0000000000000000 0x0000000000000000
   466	GB202_ORACLE_CONFIG_END
   467	[    0.482304] nvidia: loading out-of-tree module taints kernel.
   468	[    0.482310] nvidia: module verification failed: signature and/or required key missing - tainting kernel
   484	[    3.790670] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE tx 0 len 1024 fn 0x48 seq 0 gpu 0
   485	[    3.790672] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 0 00000 0000000000000000000000000000000000000000000000000000000000000000
   486	[    3.790672] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 0 00020 d10c15ff0000000001000000000000000000000356525043d003000048000000
   487	[    3.790673] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 0 00040 ffffffffffffffff0000000000000000000000f80000000000000000000e0000
   488	[    3.790673] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 0 00060 00000000200e0000000000000000000003000000000000000000000000000000
   489	[    3.790674] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 0 00080 00800902010000000000000000000000000000000000000000f0ffffff7f0000
   517	[    3.790688] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE tx 1 len 1534 fn 0x49 seq 1 gpu 0
   518	[    3.790688] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 1 00000 0000000000000000000000000000000000000000000000000000000000000000
   519	[    3.790689] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 1 00020 9bbabd950100000001000000000000000000000356525043ce05000049000000
   520	[    3.790689] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 1 00040 ffffffffffffffff0000000000000000ae050000270000007802000001000000
   521	[    3.790690] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE 1 00060 110200000400000090020000010000000000000004000000a302000001000000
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
   221	
   222	    #[test]
   223	    fn init_args_page_layout() {
   224	        let mut page = [0xffu8; LIBOS_INIT_ARGS_BYTES];
   225	        let n = write_init_args(
   226	            &mut page,
   227	            LibosVersion::V3,
   228	            |i| 0x1_0000_0000 + i as u64 * 0x10_0000,
   229	            0x2_0000_0000,
   230	        );
   231	        assert_eq!(n, 9);
   232	        let u64_at = |o: usize| u64::from_le_bytes(page[o..o + 8].try_into().unwrap());
   233	        assert_eq!(u64_at(0), encode_libos_id8(b"LOGINIT"));
   234	        assert_eq!(u64_at(8), 0x1_0000_0000);
   235	        assert_eq!(u64_at(16), 0x1_0000);
   236	        assert_eq!((page[24], page[25]), (1, 1));
   237	        assert_eq!(u64_at(7 * 32), encode_libos_id8(b"LOGKRNL"));
   238	        assert_eq!(u64_at(7 * 32 + 16), 0x1_0000);
   239	        assert_eq!(u64_at(8 * 32), encode_libos_id8(b"RMARGS"));
   240	        assert_eq!(u64_at(8 * 32 + 8), 0x2_0000_0000);
   241	        assert_eq!(u64_at(8 * 32 + 16), RMARGS_BYTES);
   242	        assert!(page[9 * 32..].iter().all(|&b| b == 0));
   243	    }
   244	
   245	    #[test]
   246	    fn log_buffer_carries_its_own_address() {
   247	        let mut b = [0u8; 64];
   248	        init_log_buffer(&mut b, 0xabc_d000).unwrap();
   249	        assert_eq!(u64::from_le_bytes(b[8..16].try_into().unwrap()), 0xabc_d000);
   250	        assert!(b[..8].iter().all(|&x| x == 0));
   251	    }
   252	
   253	    /// Bytes for `tools/oracle_gsp_595.py`; silent unless `NV_RS_ORACLE_DUMP=1`.
   254	    #[test]
   255	    fn dump_for_oracle() {
   256	        extern crate std;
   257	        if std::env::var("NV_RS_ORACLE_DUMP").as_deref() != Ok("1") {
   258	            return;
   259	        }
   260	        for (name, v) in [
   261	            ("libos_init_args_v2", LibosVersion::V2),
   262	            ("libos_init_args_v3", LibosVersion::V3),
   263	        ] {
   264	            let mut page = [0u8; LIBOS_INIT_ARGS_BYTES];
   265	            write_init_args(
   266	                &mut page,
   267	                v,
   268	                |i| 0x1_0000_0000 + i as u64 * 0x10_0000,
   269	                0x2_0000_0000,
   270	            );
   271	            let hex: std::string::String = page.iter().map(|x| std::format!("{x:02x}")).collect();
   272	            std::println!("ORACLE\t{name}\t{hex}");
   273	        }
   274	    }
   275	}
55:    pub libos_args: u64,
58:    /// Log buffers in `gsp_boot_args::log_regions` order; unused slots ignored.
66:/// `queue` is the zeroed shared block; `libos_page` / `rmargs_page` are the CPU images of
67:/// those two pages for the caller to place at `dma.libos_args` / `dma.rmargs`. The log
77:    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
88:        libos_page,
106:    libos_page: &mut [u8; LIBOS_INIT_ARGS_BYTES],
148:        libos_page,

exec
/bin/bash -lc "grep -nE 'init_rpc|system_info|registry|sequence|rpc_write|enqueue' src/nvidia/src/gpu/gsp_boot_r595.rs src/nvidia/src/gpu/gsp_msgq.rs src/nvidia/src/gpu/gsp_boot_r595/*.rs | head -160
cd /home/darask/src/open-gpu-kernel-modules-595.99.02
grep -RInE 'objClInitGpuPortData|upstreamPort.addr.valid|clSyncWithGsp_IMPL' src/nvidia/src | head -90
grep -RInE 'PROP_(GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED|KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED)' src/nvidia --include='*.c' | head -75
grep -RIn 'kbifReadPcieCplCapsFromConfigSpace_GB10B\\|kbifCacheFlrSupport_GH100\\|kbifGetPciConfigSpacePriMirror_GH100\\|kbifGetGpuLinkCapabilities_G' src/nvidia/src/kernel/gpu/bif | head -70" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot_r595.rs:12://!    sequence 0), doorbell `QUEUE_HEAD(0) = 0` after each;
src/nvidia/src/gpu/gsp_boot_r595.rs:15://! 7. `kgspWaitForRmInitDone`: `GSP_INIT_DONE` with sequence 0. 595 has no CPU
src/nvidia/src/gpu/gsp_boot_r595.rs:16://!    sequencer: `GSP_RUN_CPU_SEQUENCER` is not executed; the host-service events
src/nvidia/src/gpu/gsp_boot_r595.rs:21://! registry payloads, so it refuses the R595 boot before allocating anything
src/nvidia/src/gpu/gsp_boot_r595.rs:34:use super::gsp_sequencer::{Deadline, SequencerHost};
src/nvidia/src/gpu/gsp_boot_r595.rs:252:/// Builds one RPC in `elem`, queues it, and rings the doorbell. `sequence` is the RPC
src/nvidia/src/gpu/gsp_boot_r595.rs:253:/// header sequence: 0 for the asynchronous boot RPCs (`_issueRpcAsync` →
src/nvidia/src/gpu/gsp_boot_r595.rs:264:    sequence: u32,
src/nvidia/src/gpu/gsp_boot_r595.rs:270:    let rpc = RpcHeader::request(function, payload.len() as u32, sequence, 0);
src/nvidia/src/gpu/gsp_boot_r595.rs:305:    // checksum and sequence; it never checks `header_version` or `signature` of what GSP
src/nvidia/src/gpu/gsp_boot_r595.rs:317:        sequence: rd(24),
src/nvidia/src/gpu/gsp_boot_r595.rs:360:    /// `_kgspProcessRpcEvent` has no handler, and an `INIT_DONE` with a nonzero sequence.
src/nvidia/src/gpu/gsp_boot_r595.rs:370:    /// `pRpc->sequence` after the init RPCs: the sequence the next `_issueRpcAndWait`
src/nvidia/src/gpu/gsp_boot_r595.rs:371:    /// (e.g. `UNLOADING_GUEST_DRIVER`) uses. 0 unless the registry needed continuations.
src/nvidia/src/gpu/gsp_boot_r595.rs:372:    pub next_rpc_sequence: u32,
src/nvidia/src/gpu/gsp_boot_r595.rs:383:/// `kgspWaitForRmInitDone` → `rpcRecvPoll(INIT_DONE, sequence 0)`: process events until
src/nvidia/src/gpu/gsp_boot_r595.rs:384:/// `GSP_INIT_DONE` with sequence 0. The two host-service boot events
src/nvidia/src/gpu/gsp_boot_r595.rs:532:        event::GSP_INIT_DONE if rpc.sequence == 0 => {
src/nvidia/src/gpu/gsp_boot_r595.rs:605:/// sent with `_issueRpcAndWait` (header sequence `sequence`, the RPC counter), wait for
src/nvidia/src/gpu/gsp_boot_r595.rs:719:/// Synchronous-RPC state of one GSP-RM instance: `pRpc->sequence` and `bFatalError`.
src/nvidia/src/gpu/gsp_boot_r595.rs:722:    pub sequence: u32,
src/nvidia/src/gpu/gsp_boot_r595.rs:727:/// with the next counted sequence, wait for the reply with that function and sequence
src/nvidia/src/gpu/gsp_boot_r595.rs:746:    let seq = st.sequence;
src/nvidia/src/gpu/gsp_boot_r595.rs:747:    st.sequence = st.sequence.wrapping_add(1);
src/nvidia/src/gpu/gsp_boot_r595.rs:755:/// every record taking a counted sequence. The reply comes back the same way: the record
src/nvidia/src/gpu/gsp_boot_r595.rs:756:/// for `(function, first sequence)`, then one `CONTINUATION_RECORD` per extra request
src/nvidia/src/gpu/gsp_boot_r595.rs:757:/// record at the following sequences; their payloads are concatenated into `rx_out`.
src/nvidia/src/gpu/gsp_boot_r595.rs:777:    let first = st.sequence;
src/nvidia/src/gpu/gsp_boot_r595.rs:784:        let seq = st.sequence;
src/nvidia/src/gpu/gsp_boot_r595.rs:785:        st.sequence = st.sequence.wrapping_add(1);
src/nvidia/src/gpu/gsp_boot_r595.rs:842:/// `rpcRecvPoll(function, sequence)`: the shared wait of the synchronous RPCs (fatal events
src/nvidia/src/gpu/gsp_boot_r595.rs:860:/// `rpcRecvPoll(function, sequence)` without evaluating the reply's `rpc_result`:
src/nvidia/src/gpu/gsp_boot_r595.rs:879:                if rpc.function == function && rpc.sequence == seq {
src/nvidia/src/gpu/gsp_boot_r595.rs:943:/// Payloads of the two init RPCs (`GspSystemInfo`, packed registry table).
src/nvidia/src/gpu/gsp_boot_r595.rs:946:    pub system_info: &'a [u8],
src/nvidia/src/gpu/gsp_boot_r595.rs:947:    pub registry: &'a [u8],
src/nvidia/src/gpu/gsp_boot_r595.rs:956:    init_rpcs: R595InitRpcs<'_>,
src/nvidia/src/gpu/gsp_boot_r595.rs:965:        host, bootstrap, init_rpcs, q, mem, layout, elem, polls, &mut step,
src/nvidia/src/gpu/gsp_boot_r595.rs:990:    init_rpcs: R595InitRpcs<'_>,
src/nvidia/src/gpu/gsp_boot_r595.rs:1001:    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
src/nvidia/src/gpu/gsp_boot_r595.rs:1008:        init_rpcs.system_info,
src/nvidia/src/gpu/gsp_boot_r595.rs:1013:    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
src/nvidia/src/gpu/gsp_boot_r595.rs:1014:    let mut rpc_sequence = 0u32;
src/nvidia/src/gpu/gsp_boot_r595.rs:1022:        init_rpcs.registry,
src/nvidia/src/gpu/gsp_boot_r595.rs:1023:        &mut rpc_sequence,
src/nvidia/src/gpu/gsp_boot_r595.rs:1032:    done.next_rpc_sequence = rpc_sequence;
src/nvidia/src/gpu/gsp_boot_r595.rs:1110:/// RPC sequence 0 (`rpcSendMessage(pSequence = NULL)`) and leaves `sequence` alone.
src/nvidia/src/gpu/gsp_boot_r595.rs:1113:/// takes `*sequence` and increments it (`pRpc->sequence++`).
src/nvidia/src/gpu/gsp_boot_r595.rs:1123:    sequence: &mut u32,
src/nvidia/src/gpu/gsp_boot_r595.rs:1132:        // `_kgspRpcSendMessage` takes `pRpc->sequence++` before it sends, so a failed
src/nvidia/src/gpu/gsp_boot_r595.rs:1133:        // record still consumes its sequence.
src/nvidia/src/gpu/gsp_boot_r595.rs:1134:        let seq = *sequence;
src/nvidia/src/gpu/gsp_boot_r595.rs:1135:        *sequence = sequence.wrapping_add(1);
src/nvidia/src/gpu/gsp_msgq.rs:488:    /// 2 = incomplete record, 3 = checksum, 4 = sequence, 5 = RPC length, 6 = consume.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:50:    /// (function, rpc sequence, rpc_result) sent once both init RPCs arrived.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:59:    /// `GET_GSP_STATIC_INFO` reply payload (answered with the request's sequence).
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:66:    /// continuations) arrive, send each payload back with the same function and sequence.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:113:            self.received.push((rpc.function, rpc.sequence));
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:119:                self.echo_buf.push((rpc.function, rpc.sequence, body));
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:122:                guest_req = Some(rpc.sequence);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:125:                unload = Some(rpc.sequence);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:128:                static_req = Some(rpc.sequence);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:177:                // A sequencer payload that would write 0xCAFEBABE to 0x1234 if executed.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:386:    system_info: &[0x11; 24],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:387:    registry: &[0x22; 12],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:425:fn boots_to_init_done_with_stock_ordering_and_sequences() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:437:    // Both init RPCs arrived in order with RPC sequence 0 (asynchronous sends).
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:442:    // 595 has no CPU sequencer: its payload must not be executed.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:452:            next_rpc_sequence: 0,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:485:fn init_done_with_nonzero_sequence_is_not_the_boot_reply() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:802:fn large_registry_goes_out_as_continuation_records_with_counted_sequences() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:810:        system_info: &[0x11; 24],
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:811:        registry: &big,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:833:    assert_eq!(done.next_rpc_sequence, 2);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:888:    let mut d = crate::gpu::gsp_sequencer::Deadline::new(&mut h, 50, 1);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:898:    let mut d = crate::gpu::gsp_sequencer::Deadline::new(&mut h, 50, 3);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:981:fn gsp_static_info_is_requested_with_the_counted_sequence_and_decoded() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1006:    assert_eq!(st.sequence, 1);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1023:    // The unload that follows uses the next sequence.
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1127:fn post_init_sequence_is_guest_info_then_static_info_then_unload() {
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1135:    let v = set_guest_system_info_r595(
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1187:    let v = set_guest_system_info_r595(
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1199:    assert_eq!(st.sequence, 2); // the retry is a second counted RPC
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1206:        set_guest_system_info_r595(
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1218:    assert_eq!(st.sequence, 1);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1225:    encode_guest_system_info(VGX_MAJOR, VGX_MINOR, &mut b).unwrap();
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1292:        sequence: 5,
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1311:    assert_eq!(st.sequence, 8);
src/nvidia/src/gpu/gsp_boot_r595/tests.rs:1337:    assert_eq!((n, rx, st.sequence), (16, [9u8; 16], 9));
src/nvidia/src/kernel/platform/hwbc.c:391:    if (!pGpu || !pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset.c:582:    if (pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset.c:626:    if (!pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset.c:727:void clSyncWithGsp_IMPL(OBJCL *pCl, GspSystemInfo *pGSI)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:60:static NvBool    objClInitGpuPortData(OBJGPU *, OBJCL *pCl);
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:105:    if (!objClInitGpuPortData(pGpu, pCl))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:395:    if (!objClInitGpuPortData(pGpu, pCl))
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1184:objClInitGpuPortData
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1201:    if (pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1223:        pGpu->gpuClData.upstreamPort.addr.valid  = 0x1;
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1248:        pGpu->gpuClData.upstreamPort.addr.valid  = 0x1;
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1333:        pGpu->gpuClData.boardUpstreamPort.addr.valid  = pGpu->gpuClData.upstreamPort.addr.valid;
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1352:    if (pGpu->gpuClData.rootPort.addr.valid && pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1369:        if (pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1410:        if (pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1890:        !pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1929:        !pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1975:        !pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:709:    if (pGpu->gpuClData.upstreamPort.addr.valid)
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4492:    rpcInfo->upstreamAddressValid     = pGpu->gpuClData.upstreamPort.addr.valid;
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4514:        pGpu->getProperty(pGpu, PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4530:        rpcInfo->bWindowChannelAlwaysMapped = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED);
src/nvidia/generated/g_kern_disp_nvoc.c:310:    pThis->setProperty(pThis, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED, (1));
src/nvidia/generated/g_gpu_nvoc.c:375:    // NVOC Property Hal field -- PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED
src/nvidia/generated/g_gpu_nvoc.c:376:    pThis->setProperty(pThis, PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED, NV_TRUE);
src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:596:kbifGetPciConfigSpacePriMirror_GH100
src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c:1122:kbifCacheFlrSupport_GH100
src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb10b.c:31:kbifReadPcieCplCapsFromConfigSpace_GB10B

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
nl -ba src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb10b.c | sed -n '25,110p'
nl -ba src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | sed -n '595,616p;1122,1158p'
nl -ba src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c | sed -n '1285,1369p'
nl -ba src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | sed -n '1184,1253p'
nl -ba src/nvidia/src/kernel/platform/chipset/chipset.c | sed -n '727,806p'
grep -RInE '"'^kbifGetGpuLinkCapabilities|LINK_CAPABILITIES'"\\)' src/nvidia/src/kernel/gpu/bif | head -80
grep -n 'kbifCacheDeviceControlStatus2Reg\\|kbifReadPcieCplCapsFromConfigSpace\\|kbifGetPciConfigSpacePriMirror' src/nvidia/generated/g_kernel_bif_nvoc.c | tail -45
grep -nE '_acpiCacheMethodData|dod\\.|jt\\.|caps\\.|bValid' src/nvidia/src/kernel/platform/acpi_common.c | tail -55" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    25	#include "gpu/bif/kernel_bif.h"
    26	
    27	#include "published/blackwell/gb10b/dev_xtl_ep_pcfg_gpu.h"
    28	#include "published/blackwell/gb10b/dev_xtl_ep_pri.h"
    29	
    30	void
    31	kbifReadPcieCplCapsFromConfigSpace_GB10B
    32	(
    33	    OBJGPU    *pGpu,
    34	    KernelBif *pKernelBif,
    35	    NvU32     *pBifAtomicsmask
    36	)
    37	{
    38	    NvU32 deviceCaps2;
    39	
    40	    NV_ASSERT_OR_RETURN_VOID(pBifAtomicsmask != NULL);
    41	
    42	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2, &deviceCaps2) != NV_OK)
    43	    {
    44	        NV_PRINTF(LEVEL_ERROR,
    45	                  "Unable to read NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2\n");
    46	        return;
    47	    }
    48	
    49	    *pBifAtomicsmask = 0;
    50	
    51	    if (FLD_TEST_DRF(_EP_PCFG_GPU, _DEVICE_CAPABILITIES_2, _ATOMIC_COMPLETER_32BIT, _SUPPORTED, deviceCaps2))
    52	    {
    53	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_FETCHADD_32;
    54	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_SWAP_32;
    55	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_CAS_32;
    56	    }
    57	    if (FLD_TEST_DRF(_EP_PCFG_GPU, _DEVICE_CAPABILITIES_2, _ATOMIC_COMPLETER_64BIT, _SUPPORTED, deviceCaps2))
    58	    {
    59	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_FETCHADD_64;
    60	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_SWAP_64;
    61	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_CAS_64;
    62	    }
    63	    if (FLD_TEST_DRF(_EP_PCFG_GPU, _DEVICE_CAPABILITIES_2, _CAS_COMPLETER_128BIT, _SUPPORTED, deviceCaps2))
    64	    {
    65	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_CAS_128;
    66	    }
    67	}
    68	
    69	void
    70	kbifConstructXtlAperture_GB10B
    71	(
    72	    OBJGPU *pGpu,
    73	    KernelBif *pKernelBif
    74	)
    75	{
    76	    NvU32 xtlBaseAddress = gpuGetXtlBaseAddr_HAL(pGpu);
    77	    NV_ASSERT_OR_RETURN_VOID(ioaprtInit(&pKernelBif->pBifXtlAperture,
    78	                                        pGpu->pIOApertures[DEVICE_INDEX_GPU],
    79	                                        xtlBaseAddress, DRF_SIZE(NV_XTL_EP_PRI)) == NV_OK);
    80	}
   595	NV_STATUS
   596	kbifGetPciConfigSpacePriMirror_GH100
   597	(
   598	    OBJGPU    *pGpu,
   599	    KernelBif *pKernelBif,
   600	    NvU32     *pBase,
   601	    NvU32     *pSize
   602	)
   603	{
   604	    *pBase = DEVICE_BASE(NV_EP_PCFGM);
   605	    *pSize = DEVICE_EXTENT(NV_EP_PCFGM) - DEVICE_BASE(NV_EP_PCFGM) + 1;
   606	    return NV_OK;
   607	}
   608	
   609	/*!
   610	 * Kernel-RM only function to enable PCIe requester atomics by
   611	 * using OS HAL interface and to cache the completer side capabilities returned
   612	 * by the OS HAL interface. RM regkeys "RMSysmemSelectAtomicsConfig" and
   613	 * "RMSysmemOverridePcieReqAtomicOps" can be used to force override the
   614	 * settings.
   615	 *
   616	 *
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
  1285	(
  1286	    OBJGPU    *pGpu,
  1287	    KernelBif *pKernelBif,
  1288	    RMTIMEOUT *pTimeout
  1289	)
  1290	{
  1291	    NvU32     regVal = 0;
  1292	    NV_STATUS status = NV_OK;
  1293	
  1294	    while (NV_TRUE)
  1295	    {
  1296	        //
  1297	        // This read only register should be accessible over config cycle
  1298	        // once devinit is complete without RM having to restore config space.
  1299	        // This register is not really reset on FLR.
  1300	        //
  1301	        if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_VENDOR_ID, &regVal) == NV_OK)
  1302	        {
  1303	            if (FLD_TEST_DRF(_PF0, _DEVICE_VENDOR_ID, _VENDOR_ID, _DEFAULT, regVal))
  1304	            {
  1305	                break;
  1306	            }
  1307	        }
  1308	        status = gpuCheckTimeout(pGpu, pTimeout);
  1309	        if (status == NV_ERR_TIMEOUT)
  1310	        {
  1311	            NV_ASSERT_FAILED("Timed out waiting for devinit to complete\n");
  1312	            return status;
  1313	        }
  1314	
  1315	        //
  1316	        // Put ourself into wait state for 1ms. This function runs in the context
  1317	        // of DxgkDdiResetFromTimeout which is at PASSIVE_LEVEL(lower priority)
  1318	        // which means it can be in wait state for longer delays of the order of
  1319	        // milliseconds
  1320	        //
  1321	        osDelay(1);
  1322	    }
  1323	
  1324	    return status;
  1325	}
  1326	
  1327	/*!
  1328	 * @brief Returns size of MSIX vector control table
  1329	 *
  1330	 * @param[in] pGpu        GPU object pointer
  1331	 * @param[in] pKernelBif  KernelBif object pointer
  1332	 */
  1333	NvU32
  1334	kbifGetMSIXTableVectorControlSize_GB100
  1335	(
  1336	    OBJGPU *pGpu,
  1337	    KernelBif *pKernelBif
  1338	)
  1339	{
  1340	    return NV_VIRTUAL_FUNCTION_PRIV_MSIX_TABLE_VECTOR_CONTROL__SIZE_1;
  1341	}
  1342	
  1343	/*!
  1344	 * @brief Caches the value of the config space devcap2 register.
  1345	 *        The value is forwarded to GSP.
  1346	 *
  1347	 * @param[in] pGpu        GPU object pointer
  1348	 * @param[in] pKernelBif  KernelBif object pointer
  1349	 */
  1350	void kbifProbePcieCplAtomicCaps_GB100(OBJGPU *pGpu, KernelBif *pKernelBif)
  1351	{
  1352	    kbifReadPcieCplCapsFromConfigSpace_HAL(pGpu, pKernelBif, &pKernelBif->pcieAtomicsCplDeviceCapMask);
  1353	}
  1354	
  1355	/*
  1356	 * @brief Reads the device caps register and returns an NvU32 mask describing
  1357	 *        the types of completer atomics that the device exposes.
  1358	 *        The mask is decoded using BIF_PCIE_CPL_ATOMICS_* defines.
  1359	 *
  1360	 * @param[in]  pGpu        OBJGPU object pointer
  1361	 * @param[in]  pKernelBif  KernelBif object pointer
  1362	 * @param[out] pBifAtomicsmask NvU32* Parameter containing the mask describing
  1363	 *             support for completing atomic operations.
  1364	 *
  1365	 * @return void
  1366	 */
  1367	void
  1368	kbifReadPcieCplCapsFromConfigSpace_GB100
  1369	(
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
src/nvidia/src/kernel/gpu/bif/kernel_bif.c:1287:kbifGetGpuLinkCapabilities_IMPL
470:    // kbifCacheDeviceControlStatus2Reg -- halified (2 hals) body
474:        pThis->__kbifCacheDeviceControlStatus2Reg__ = &kbifCacheDeviceControlStatus2Reg_GB100;
479:        pThis->__kbifCacheDeviceControlStatus2Reg__ = &kbifCacheDeviceControlStatus2Reg_d44104;
932:    // kbifReadPcieCplCapsFromConfigSpace -- halified (3 hals) body
936:        pThis->__kbifReadPcieCplCapsFromConfigSpace__ = &kbifReadPcieCplCapsFromConfigSpace_GB100;
941:        pThis->__kbifReadPcieCplCapsFromConfigSpace__ = &kbifReadPcieCplCapsFromConfigSpace_GB10B;
946:        pThis->__kbifReadPcieCplCapsFromConfigSpace__ = &kbifReadPcieCplCapsFromConfigSpace_d44104;
1025:    // kbifGetPciConfigSpacePriMirror -- halified (4 hals) body
1028:        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_GM107;
1033:        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_d91cdc;
1038:        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_GH100;
1043:        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_395e98;
37:#include "jt.h"
1120:_acpiCacheMethodData
1131:    pGpu->acpiMethodData.bValid = NV_TRUE;
1201:    _acpiCacheMethodData(pGpu);

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2218,2312p;2515,2528p;2580,2715p'
grep -nE 'size_of_radix3_elf|size_of_signature|build_sim_gsp_elf|write_wpr_meta' src/nvidia/src/gpu/gsp_transport.rs src/nvidia/kernel/gsp_bringup.rs
grep -nE 'signature|radix|fmc|libos|registry|arg' reports/oracle-gsp-595.json | cut -c1-190 | head -100
ls -l target/debug/deps/*nvidia* | head -30
ls -lt target | head -60" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  2218	/// LibOS init arguments, `RMARGS`, log buffers. Leaves the CPU queue state in
  2219	/// `ws.r595_q` and the bus addresses in `ws.r595_addrs`.
  2220	#[inline(never)]
  2221	fn prepare_r595_dma(
  2222	    ws: &mut GspWorkspace,
  2223	    dma: &mut LinuxDma,
  2224	    fw_family: GspFirmwareChipFamily,
  2225	    layout: &SharedQueueLayout,
  2226	) -> Result<(), i32> {
  2227	    let v = LibosVersion::for_family(fw_family).ok_or(-95)?;
  2228	    ws.r595_wpr = Some(DmaBuffer::allocate(dma, GSP_WPR_META_DMA_BYTES)?);
  2229	    if layout.total_bytes() != (R595_QUEUE_PAGES as u64) * 0x1000 {
  2230	        return Err(-22);
  2231	    }
  2232	    // Contiguous first; under DMA32 pressure fall back to single pages, as stock does.
  2233	    match DmaBuffer::allocate(dma, layout.total_bytes()) {
  2234	        Ok(b) => ws.r595_queue = Some(b),
  2235	        Err(_) => {
  2236	            for i in 0..R595_QUEUE_PAGES {
  2237	                ws.r595_queue_pages[i] = Some(DmaBuffer::allocate(dma, 0x1000)?);
  2238	            }
  2239	        }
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
  2515	    dma.flush_backing(&img.backing).map_err(|e| e.0)?;
  2516	    let wpr = ws.r595_wpr.as_ref().ok_or(-12)?.mapping.address;
  2517	    let libos = ws.r595_libos.as_ref().ok_or(-12)?.mapping.address;
  2518	    GspFmcBootParams {
  2519	        regkeys: 0,
  2520	        wpr_meta_target: GspDmaTarget::CoherentSystem,
  2521	        wpr_meta_size: 256, // sizeof(GspFwWprMeta)
  2522	        wpr_meta_offset: wpr,
  2523	        libos_args_target: GspDmaTarget::NoncoherentSystem,
  2524	        libos_args_offset: libos,
  2525	    }
  2526	    .encode(&mut ws.r595_fmc_params_page);
  2527	    let params = ws.r595_fmc_params.as_ref().ok_or(-12)?;
  2528	    unsafe { dma.write_backing(&params.backing, 0, &ws.r595_fmc_params_page) }.map_err(|e| e.0)?;
  2580	    Boot = 5,
  2581	    /// Teardown: clock-boost disable, release or park.
  2582	    Teardown = 6,
  2583	}
  2584	
  2585	const NOTE_R595_EXIT: u32 = 0x4753_0007;
  2586	
  2587	#[inline(never)]
  2588	fn boot_gsp_rm_r595_phased(
  2589	    lease: &GpuLease,
  2590	    boot_id: BootId,
  2591	    fw_family: GspFirmwareChipFamily,
  2592	    family: ArchFamily,
  2593	    loaded: &LoadedGspFirmware,
  2594	    level: u32,
  2595	    phase: &mut R595Phase,
  2596	) -> Result<(), i32> {
  2597	    let pci = lease.pci_token();
  2598	    let Some(class) = GspBootstrapClass::from_fw_family(fw_family) else {
  2599	        return Err(-95);
  2600	    };
  2601	    let _ = class;
  2602	    if !r595_bootstrap_available(fw_family) {
  2603	        return Err(-95);
  2604	    }
  2605	    // A previous boot left memory the device may still address: never re-enable mastering
  2606	    // or boot again until the GPU has been reset (stock marks it for recovery as well).
  2607	    let gpu_id = unsafe { nv_rs_pci_gpu_id(pci) };
  2608	    if r595_recovery_required(gpu_id) {
  2609	        return Err(-16); // -EBUSY (also checked, with the boot claim, by `boot_gsp_rm`)
  2610	    }
  2611	    // Every failure from here on may park the workspace and DMA context. Admit the boot
  2612	    // only if a parking slot is free, so a park never falls into the overflow path that
  2613	    // forgets its owner (Codex K3). The boot claim keeps it free until the boot returns.
  2614	    if !r595_park_slot_free() {
  2615	        return Err(-16);
  2616	    }
  2617	    // Level >= 9 keeps GSP-RM running as a live session: make sure a slot is free before
  2618	    // anything is booted (the boot claim keeps it free until install).
  2619	    if level >= 9 && R595_LIVE_SESSION_ENABLED {
  2620	        let pool = unsafe { &*ptr::addr_of!(GSP_SESSIONS) };
  2621	        if !pool.sessions.iter().any(|s| !s.active) {
  2622	            return Err(-12);
  2623	        }
  2624	    }
  2625	    let layout = SharedQueueLayout::silicon_default();
  2626	    *phase = R595Phase::Prepare;
  2627	    let mut ws = HeapWorkspace::allocate()?;
  2628	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  2629	    let prepared = prepare_boot_payload_dma(ws.as_mut(), &mut dma, loaded.bytes(), boot_id)
  2630	        .and_then(|()| prepare_r595_dma(ws.as_mut(), &mut dma, fw_family, &layout))
  2631	        .and_then(|()| prepare_r595_fsp_dma(ws.as_mut(), &mut dma, fw_family))
  2632	        .and_then(|()| prepare_r595_payloads(ws.as_mut(), &mut dma, pci));
  2633	    if let Err(e) = prepared {
  2634	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2635	        return Err(e);
  2636	    }
  2637	
  2638	    *phase = R595Phase::PreBootChecks;
  2639	    let fmc = nv_rs_core::gpu::gsp_ucode::r595_fmc_for(fw_family).ok_or(-95)?;
  2640	    // kgspInitRm: GFW boot complete, production fuse, no CC mode, all read-only and before
  2641	    // bus mastering is enabled. A secure-boot timeout leaves the GPU needing a reset
  2642	    // (stock marks it so), so the latch is set even though nothing was published.
  2643	    let admitted = (|| {
  2644	        let mut guard = unsafe { lease.lock_register_io() }?;
  2645	        let mut probe = R595Host {
  2646	            regs: &mut guard,
  2647	            reg_save_area: [0; 8],
  2648	        };
  2649	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_pre_boot_checks(
  2650	            &mut probe,
  2651	            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
  2652	        )
  2653	        .map_err(|e| {
  2654	            if e == nv_rs_core::gpu::gsp_fsp::status::TIMEOUT {
  2655	                r595_latch_recovery(gpu_id);
  2656	            }
  2657	            status_errno(e)
  2658	        })?;
  2659	        // A live WPR2 means an earlier GSP may still run and DMA: refuse before bus
  2660	        // mastering is enabled (read-only; checked again where stock checks it).
  2661	        nv_rs_core::gpu::gsp_boot_gb20x::gb20x_check_wpr2_down(&mut probe).map_err(status_errno)
  2662	    })();
  2663	    if let Err(e) = admitted {
  2664	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2665	        return Err(e);
  2666	    }
  2667	    // nv_pci_probe's pci_set_master: FSP and GSP-FMC fetch the staged images by DMA. The
  2668	    // cold first-open path reaches here without any other bring-up stage enabling it.
  2669	    *phase = R595Phase::BusMaster;
  2670	    if unsafe { nv_rs_pci_bus_master(pci, true) } != 0 {
  2671	        let _ = retire_r595(gpu_id, pci, ws, dma);
  2672	        return Err(-5);
  2673	    }
  2674	    let mut touched = false;
  2675	    let mut cot_sent = false;
  2676	    // Level >= 9 and the post-INIT_DONE RPCs succeeded: install instead of unloading.
  2677	    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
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
src/nvidia/src/gpu/gsp_transport.rs:832:                size_of_radix3_elf: fwimage_bytes,
src/nvidia/src/gpu/gsp_transport.rs:839:                size_of_signature: signature_bytes,
src/nvidia/src/gpu/gsp_transport.rs:869:            let size_of_signature = if abi == GspAbiVersion::R595 {
src/nvidia/src/gpu/gsp_transport.rs:877:                size_of_radix3_elf: fwimage_bytes,
src/nvidia/src/gpu/gsp_transport.rs:884:                size_of_signature,
src/nvidia/src/gpu/gsp_transport.rs:1290:        let elf = build_sim_gsp_elf(b"580.178.04\0", ".fwsignature_tu10x", 0x1_0000);
src/nvidia/src/gpu/gsp_transport.rs:1575:        let elf = build_sim_gsp_elf(b"580.178.04\0", ".fwsignature_tu10x", fwimage_len);
src/nvidia/src/gpu/gsp_transport.rs:1634:        let elf = build_sim_gsp_elf(b"580.178.04\0", ".fwsignature_tu10x", 0x2000);
src/nvidia/src/gpu/gsp_transport.rs:1666:        let elf_620_73 = build_sim_gsp_elf(b"620.73.04\0", ".fwsignature_tu10x", 0x2000);
src/nvidia/src/gpu/gsp_transport.rs:1673:        let elf_unknown = build_sim_gsp_elf(b"550.000.00\0", ".fwsignature_tu10x", 0x2000);
src/nvidia/src/gpu/gsp_transport.rs:1682:    fn build_sim_gsp_elf(
src/nvidia/src/gpu/gsp_transport.rs:1754:        let elf = build_sim_gsp_elf(b"580.178.04\0", sig_section, 0x1_0000);
src/nvidia/src/gpu/gsp_transport.rs:1962:        let elf = build_sim_gsp_elf(b"595.99.02\0", ".fwsignature_gb20x", 0x1_0000);
src/nvidia/src/gpu/gsp_transport.rs:1986:            (0x18, m.size_of_radix3_elf),
src/nvidia/src/gpu/gsp_transport.rs:1993:            (0x50, m.size_of_signature),
src/nvidia/src/gpu/gsp_transport.rs:2032:        assert_eq!(m.size_of_signature, 0x100);
src/nvidia/src/gpu/gsp_transport.rs:2044:        let elf = build_sim_gsp_elf(b"595.99.02\0", ".fwsignature_gb20x", 0x1_0000);
src/nvidia/src/gpu/gsp_transport.rs:2067:        let elf580 = build_sim_gsp_elf(b"580.178.04\0", ".fwsignature_gb20x", 0x1_0000);
src/nvidia/src/gpu/gsp_transport.rs:2089:        let elf_ok = build_sim_gsp_elf(b"580.178.04\0", ".fwsignature_tu10x", 0x4000);
src/nvidia/src/gpu/gsp_transport.rs:2090:        let elf_bad_ver = build_sim_gsp_elf(b"550.000.00\0", ".fwsignature_tu10x", 0x4000);
src/nvidia/src/gpu/gsp_transport.rs:2256:        let elf = build_sim_gsp_elf(b"620.73.04\0", ".fwsignature_tu10x", 0x2000);
34:      "rmargs"
40:      "rmargs": "0070563412000000810000000000000000100000000000000010040000000000300000000000000000100000000000000000010000000000040000000c000000000000000000000000000000030000000100000000
42:    "libos_init_args": {
44:        "libos_init_args_v2",
45:        "libos_init_args_v3"
48:        "libos_init_args_v2": 3,
49:        "libos_init_args_v3": 9
75:        "fmc_boot_params",
ls: cannot access 'target/debug/deps/*nvidia*': No such file or directory
total 124
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 rom-capture-bridge
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 registry
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 pci-bridge
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 native-compute
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 gpu-registry
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 gpu-arch-codegen
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 file-cleanup
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 clock-store
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 dma-bridge
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 pf-software
drwxrwxr-x 2 darask darask  4096 Dec  4 13:14 timeout-runtime
drwxrwxr-x 2 darask darask  4096 Dec  4 13:13 software-manager
drwxrwxr-x 2 darask darask  4096 Dec  4 13:13 device-software
drwxrwxr-x 3 darask darask  4096 Dec  4 13:07 vm-gb202-oracle
drwxrwxr-x 3 darask darask  4096 Dec  4 12:44 vm
drwxrwxr-x 2 darask darask 12288 Dec  4 12:44 vm-module
drwxrwxr-x 2 darask darask  4096 Dec  4 12:44 codegen
drwxrwxr-x 2 darask darask  4096 Dec  4 12:43 wpr-shadow-owner
drwxrwxr-x 2 darask darask  4096 Dec  4 12:43 thread-state
drwxrwxr-x 2 darask darask  4096 Dec  4 12:43 system-memory-bridge
drwxrwxr-x 4 darask darask  4096 Dec  4 12:24 ext
drwxrwxr-x 3 darask darask  4096 Dec  4 11:54 vm-gb202
drwxrwxr-x 5 darask darask  4096 Dec  4 06:04 debug
drwxrwxr-x 8 darask darask  4096 Dec  3 16:51 doc
drwxrwxr-x 2 darask darask  4096 Dec  3 09:55 validate-logs
drwxrwxr-x 2 darask darask  4096 Dec  3 06:02 blackwell
drwxrwxr-x 2 darask darask  4096 Dec  2 10:29 build-product
drwxrwxr-x 2 darask darask  4096 Dec  2 10:28 tmp
-rw-rw-r-- 1 darask darask   177 Dec  2 10:28 CACHEDIR.TAG

exec
/bin/bash -lc "find target/debug/deps -maxdepth 1 -type f -executable | head -70
ls -l /lib/firmware/nvidia/595.99.02/ target/vm-gb202/root/lib/firmware/nvidia/595.99.02/
grep -nEi 'registry|PreserveVideo|insmod' tools/blackwell/*sh | head -110
nl -ba src/nvidia/src/gpu/gsp_transport.rs | sed -n '713,765p;853,916p'
nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '100,157p;262,293p'
grep -nE 'fn request\\(|NV_VGPU_MSG_RESULT|RPC_RESULT|rpc_result_private' src/nvidia/src/gpu/{gsp_queues,gsp_rpc}.rs | head -50
cd /home/darask/src/open-gpu-kernel-modules-595.99.02
nl -ba src/nvidia/src/kernel/gpu/bif/kernel_bif.c | sed -n '1285,1320p'
nl -ba src/nvidia/src/kernel/platform/acpi_common.c | sed -n '1120,1192p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
find: ‘target/debug/deps’: No such file or directory
/lib/firmware/nvidia/595.99.02/:
total 100544
-rw-r--r-- 1 nobody nogroup 72873968 Aug 26 13:34 gsp_ga10x.bin
-rw-r--r-- 1 nobody nogroup 30077824 Aug 26 13:34 gsp_tu10x.bin

target/vm-gb202/root/lib/firmware/nvidia/595.99.02/:
total 71172
-rw-r--r-- 1 darask darask 72873968 Dec  4 11:54 gsp_ga10x.bin
tools/blackwell/build_gb202_initramfs.sh:49:elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
tools/blackwell/build_gb202_initramfs.sh:66:    echo GB202_R595_INSMOD_FAIL
tools/blackwell/build_gb202_oracle_initramfs.sh:13:#   GB202_ORACLE_STAGE=open_fail|open_timeout|node|probe|insmod|no_gpu   where it stopped;
tools/blackwell/build_gb202_oracle_initramfs.sh:57:    if ! insmod /nvidia.ko; then
tools/blackwell/build_gb202_oracle_initramfs.sh:58:        stage=insmod
tools/blackwell/build_gb202_oracle_initramfs.sh:81:        # Teardown evidence on every path after a successful insmod.
   713	    }
   714	
   715	    Ok(sizes)
   716	}
   717	
   718	/// Zeroes a page with 64-bit stores; `fill` would lower to a `memset` call that the
   719	/// kernel-module codegen gate rejects.
   720	fn zero_words(buf: &mut [u8]) {
   721	    // `black_box` stops the compiler folding this loop into a `memset` call, which the
   722	    // kernel-module codegen gate rejects.
   723	    let (words, _) = buf.as_chunks_mut::<8>();
   724	    for word in words {
   725	        *word = core::hint::black_box(0u64).to_le_bytes();
   726	    }
   727	}
   728	
   729	const fn align_up(value: u64, align: u64) -> u64 {
   730	    let mask = align - 1;
   731	    (value + mask) & !mask
   732	}
   733	
   734	/// Validated pre-boot plan produced by [`prepare_gsp_boot`].
   735	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   736	pub struct GspBootPlan {
   737	    pub profile: ChipProfile,
   738	    pub fw_family: GspFirmwareChipFamily,
   739	    pub radix3: GspRadix3Layout,
   740	    pub fwimage_bytes: u64,
   741	    pub signature_bytes: u64,
   742	}
   743	
   744	/// Result of a completed [`boot_gsp_rm`] handshake.
   745	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
   746	pub struct GspBootOutcome {
   747	    pub plan: GspBootPlan,
   748	    pub indices: RingIndices,
   749	    pub sequencer_cmds_executed: u32,
   750	    pub init_done_received: bool,
   751	}
   752	
   753	/// Validates the GSP-RM ELF64 image (`.fwversion == "580.178.04"`, `.fwimage`, per-chip
   754	/// `.fwsignature_*`), computes [`GspRadix3Layout`], and writes the architecture-exact 256-byte
   755	/// [`GspFwWprMeta`] into `wpr_meta_out`.
   756	#[inline(never)]
   757	pub fn prepare_gsp_boot(
   758	    fw_bytes: &[u8],
   759	    cfg: &GspBootConfig,
   760	    wpr_meta_out: &mut GspFwWprMeta,
   761	    abi: GspAbiVersion,
   762	) -> Result<GspBootPlan, NvStatus> {
   763	    let profile = cfg.boot_id.profile().ok_or(NvStatus::NOT_SUPPORTED)?;
   764	    if !profile.family.uses_gsp_rm() || !profile.gsp_supported {
   765	        return Err(NvStatus::NOT_SUPPORTED);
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
   902	        }
   903	        ArchFamily::Maxwell1 | ArchFamily::Maxwell2 | ArchFamily::Pascal | ArchFamily::Volta => {
   904	            return Err(NvStatus::NOT_SUPPORTED);
   905	        }
   906	    };
   907	
   908	    Ok(GspBootPlan {
   909	        profile,
   910	        fw_family,
   911	        radix3,
   912	        fwimage_bytes,
   913	        signature_bytes,
   914	    })
   915	}
   916	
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
src/nvidia/src/gpu/gsp_rpc.rs:14:/// Sentinel stored in `rpc_result` and `rpc_result_private` before dispatch.
src/nvidia/src/gpu/gsp_rpc.rs:15:pub const RPC_RESULT_SENTINEL: u32 = 0xffff_ffff;
src/nvidia/src/gpu/gsp_rpc.rs:286:    pub rpc_result_private: u32,
src/nvidia/src/gpu/gsp_rpc.rs:293:    pub const fn request(function: u32, payload_bytes: u32, sequence: u32, gfid: u32) -> Self {
src/nvidia/src/gpu/gsp_rpc.rs:299:            rpc_result: RPC_RESULT_SENTINEL,
src/nvidia/src/gpu/gsp_rpc.rs:300:            rpc_result_private: RPC_RESULT_SENTINEL,
src/nvidia/src/gpu/gsp_rpc.rs:315:        out[20..24].copy_from_slice(&self.rpc_result_private.to_le_bytes());
src/nvidia/src/gpu/gsp_rpc.rs:333:            rpc_result_private: rd(20),
src/nvidia/src/gpu/gsp_rpc.rs:459:    pub const fn request(command: u32, size: u32, sequence: u64, max_response_size: u32) -> Self {
src/nvidia/src/gpu/gsp_rpc.rs:1511:            primary_status: RPC_RESULT_SENTINEL,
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
  1161	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxModeTable[acpiidIndex].status = status;
  1162	
  1163	            status = osCallACPI_MXID(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex], &muxPartId);
  1164	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxPartTable[acpiidIndex].acpiId = pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex];
  1165	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxPartTable[acpiidIndex].mode = muxPartId;
  1166	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxPartTable[acpiidIndex].status = status;
  1167	
  1168	            status = osCallACPI_MXDS(pGpu, pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex], &state);
  1169	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxStateTable[acpiidIndex].acpiId = pGpu->acpiMethodData.dodMethodData.acpiIdList[acpiidIndex];
  1170	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxStateTable[acpiidIndex].mode = state;
  1171	            pGpu->acpiMethodData.muxMethodData.acpiIdMuxStateTable[acpiidIndex].status = status;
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

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
grep -nE 'kgspSetupLibosInitArgs_IMPL|_kgspInitLibosLoggingStructures|_setupLogBufferBaremetal|registeredIdx|rmStateMonitor|pLibosInitArgs' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -105
grep -nE 'bootArgs(Target|Offset)|wprMeta|regkeys|frts' src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | tail -85
grep -n 'kbifGetBusOptionsAddr' src/nvidia/generated/g_kernel_bif_nvoc.c
cd /mnt/6tb/nvdriver
readelf -WS target/vm-gb202/root/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin | grep -E '\\.fwimage |\\.fwsignature_gb20x '
find . -type f -executable -name 'nv_rs_core-*' | head -15
nl -ba reports/blackwell-gb202-oracle-patch.diff | sed -n '1,82p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
3437:_setupLogBufferBaremetal
3514:_kgspInitLibosLoggingStructures
3562:    NvU32      registeredIdx = 0;
3587:        nvStatus = _setupLogBufferBaremetal(
3590:            registeredIdx,
3599:        registeredIdx++;
3611:            nvStatus = _setupLogBufferBaremetal(
3614:                    registeredIdx,
3623:            registeredIdx++;
4932:    status = _kgspInitLibosLoggingStructures(pGpu, pKernelGsp);
4966:    kgspSetupLibosInitArgs(pGpu, pKernelGsp);
5402:    portMemSet(&pGspArgs->rmStateMonitorBufferArgs, 0, sizeof(pGspArgs->rmStateMonitorBufferArgs));
5407:        pGspArgs->rmStateMonitorBufferArgs.pa = memdescGetPhysAddr(pKernelGsp->pRmStateMonitorBufferMD, AT_GPU, 0);
5408:        pGspArgs->rmStateMonitorBufferArgs.size = memdescGetSize(pKernelGsp->pRmStateMonitorBufferMD);
6015:kgspSetupLibosInitArgs_IMPL
6021:    LibosMemoryRegionInitArgument *pLibosInitArgs = pKernelGsp->pLibosInitArgumentsCached;
6023:    portMemSet(pLibosInitArgs, 0, LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX);
6032:        pLibosInitArgs[idx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
6033:        pLibosInitArgs[idx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
6034:        pLibosInitArgs[idx].id8  = pKernelGsp->rmLibosLogMem[idx].id8;
6035:        pLibosInitArgs[idx].pa   = pKernelGsp->rmLibosLogMem[idx].pTaskLogBuffer[1];
6036:        pLibosInitArgs[idx].size = memdescGetSize(pKernelGsp->rmLibosLogMem[idx].pTaskLogDescriptor);
6040:    pLibosInitArgs[idx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
6041:    pLibosInitArgs[idx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
6042:    pLibosInitArgs[idx].id8  = _kgspGenerateInitArgId("RMARGS");
6043:    pLibosInitArgs[idx].pa   = memdescGetPhysAddr(pKernelGsp->pGspArgumentsDescriptor, AT_GPU, 0);
6044:    pLibosInitArgs[idx].size = memdescGetSize(pKernelGsp->pGspArgumentsDescriptor);
6047:    pLibosInitArgs[idx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
6048:    pLibosInitArgs[idx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
6049:    pLibosInitArgs[idx].id8  = pKernelGsp->taskRmInstrumentation.id8;
6050:    pLibosInitArgs[idx].pa   = memdescGetPhysAddr(pKernelGsp->taskRmInstrumentation.pTaskInstrumentationDescriptor, AT_GPU, 0);
6051:    pLibosInitArgs[idx].size = memdescGetSize(pKernelGsp->taskRmInstrumentation.pTaskInstrumentationDescriptor);
277: *   ---------------------------- <- gspFwWprEnd + frtsSize + pmuReservedSize
279: *   ---------------------------- <- gspFwWprEnd (128K aligned) + frtsSize
281: *   | ------------------------ | <- frtsOffset
365:    pWprMeta->frtsSize = kgspGetFrtsSize_HAL(pGpu, pKernelGsp);
433:        pGspFmcBootParams->initParams.regkeys = pCC->gspProxyRegkeys;
449:        pGspFmcBootParams->initParams.regkeys |= knvlinkGetGSPProxyRegkeys(pGpu, pKernelNvlink);
467:    pGspFmcBootParams->gspRmParams.bootArgsOffset = memdescGetPhysAddr(pKernelGsp->pLibosInitArgumentsDescriptor, AT_GPU, 0);
733:    // CC needs additional "regkeys" stuffed in a separate mailbox for the init partition
966:            pKernelFsp->pCotPayload->frtsVidmemOffset = 0;
967:            pKernelFsp->pCotPayload->frtsVidmemSize = 0;
1046:    // kbifGetBusOptionsAddr -- halified (4 hals) body
1049:        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_GM107;
1054:        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_GB100;
1059:        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_GH100;
1064:        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_395e98;
  [ 1] .fwimage          PROGBITS        0000000000000000 000040 4575000 00  WA  0   0  1
  [ 6] .fwsignature_gb20x PROGBITS        0000000000000000 457706e 001000 00      0   0  1
./target/debug/build/nv-rs-core/f9a1ba13d35304a6/out/nv_rs_core-f9a1ba13d35304a6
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

exec
/bin/bash -lc "grep -nE 'pub struct GspFwWprMeta|partition_rpc_padding|pub struct RpcHeader|pub const RPC_.*VERSION|pub const.*SIGNATURE' src/nvidia/src/gpu/{gsp_boot,gsp_rpc}.rs
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '2710,2756p'
cd /home/darask/src/open-gpu-kernel-modules-595.99.02
nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '3509,3628p;5382,5448p;6018,6058p'
nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '409,473p'
grep -RIn -E 'bPreserveComptagBackingStoreOnSuspend[[:space:]]*=' src/nvidia | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/src/gpu/gsp_boot.rs:31:pub struct GspFwWprMeta {
src/nvidia/src/gpu/gsp_boot.rs:58:    pub partition_rpc_padding: [u32; 4],    // +0xd0
src/nvidia/src/gpu/gsp_boot.rs:100:            partition_rpc_padding: [0; 4],
src/nvidia/src/gpu/gsp_boot.rs:165:        put32(out, 0xd0, self.partition_rpc_padding[0]);
src/nvidia/src/gpu/gsp_boot.rs:166:        put32(out, 0xd4, self.partition_rpc_padding[1]);
src/nvidia/src/gpu/gsp_boot.rs:167:        put32(out, 0xd8, self.partition_rpc_padding[2]);
src/nvidia/src/gpu/gsp_boot.rs:168:        put32(out, 0xdc, self.partition_rpc_padding[3]);
src/nvidia/src/gpu/gsp_rpc.rs:11:pub const RPC_HEADER_VERSION: u32 = 0x0300_0000;
src/nvidia/src/gpu/gsp_rpc.rs:13:pub const RPC_SIGNATURE: u32 = 0x4350_5256;
src/nvidia/src/gpu/gsp_rpc.rs:280:pub struct RpcHeader {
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
  2746	            dma: &mut dma,
  2747	            buf: state.r595_queue.as_ref(),
  2748	            pages: &state.r595_queue_pages,
  2749	            len: layout.total_bytes() as usize,
  2750	        };
  2751	        let mut host = R595Host {
  2752	            regs: &mut guard,
  2753	            reg_save_area: [0; 8],
  2754	        };
  2755	        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
  2756	            system_info: &state.r595_sysinfo,
  3509	
  3510	/*!
  3511	 * Initialize LIBOS task logging structures
  3512	 */
  3513	static NV_STATUS
  3514	_kgspInitLibosLoggingStructures
  3515	(
  3516	    OBJGPU *pGpu,
  3517	    KernelGsp *pKernelGsp
  3518	)
  3519	{
  3520	    NvU32 taskInitLogSize;
  3521	    NvU32 taskIntrLogSize;
  3522	    NvU32 taskRmLogSize;
  3523	    NvU32 taskMnocLogSize;
  3524	
  3525	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INIT, &taskInitLogSize) != NV_OK)
  3526	    {
  3527	        taskInitLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INIT_DEFAULT;
  3528	    }
  3529	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INTR, &taskIntrLogSize) != NV_OK)
  3530	    {
  3531	        taskIntrLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INTR_DEFAULT;
  3532	    }
  3533	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_RM, &taskRmLogSize) != NV_OK)
  3534	    {
  3535	        taskRmLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_RM_DEFAULT;
  3536	    }
  3537	    if (osReadRegistryDword(pGpu, NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_MNOC, &taskMnocLogSize) != NV_OK)
  3538	    {
  3539	        taskMnocLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_MNOC_DEFAULT;
  3540	    }
  3541	
  3542	    const struct
  3543	    {
  3544	        nv_firmware_task_t taskId;
  3545	        NvU32       size;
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
  5421	    OBJGPU *pGpu,
  5422	    KernelGsp *pKernelGsp
  5423	)
  5424	{
  5425	    NV_STATUS status;
  5426	    BINDATA_STORAGE *pBinStorageImage;
  5427	    BINDATA_STORAGE *pBinStorageDesc;
  5428	    NvU32 bufSize;
  5429	    NvU32 bufSizeAligned;
  5430	    RM_RISCV_UCODE_DESC *pDesc = NULL;
  5431	    NvP64 pVa = NvP64_NULL;
  5432	    NvP64 pPriv = NvP64_NULL;
  5433	    NvU64 flags = MEMDESC_FLAGS_NONE;
  5434	
  5435	    NV_ASSERT_OR_RETURN(pKernelGsp->pGspRmBootUcodeImage == NULL, NV_ERR_INVALID_STATE);
  5436	    NV_ASSERT_OR_RETURN(pKernelGsp->pGspRmBootUcodeDesc  == NULL, NV_ERR_INVALID_STATE);
  5437	
  5438	    // get the bindata storage for the image/descriptor
  5439	    kgspGetGspRmBootUcodeStorage_HAL(pGpu, pKernelGsp, &pBinStorageImage, &pBinStorageDesc);
  5440	
  5441	    // copy the image to sysmem
  5442	    bufSize = bindataGetBufferSize(pBinStorageImage);
  5443	    bufSizeAligned = NV_ALIGN_UP(bufSize, 0x1000);
  5444	
  5445	    flags |= MEMDESC_FLAGS_ALLOC_IN_UNPROTECTED_MEMORY;
  5446	
  5447	    NV_ASSERT_OK_OR_GOTO(status,
  5448	                        memdescCreate(&pKernelGsp->pGspRmBootUcodeMemdesc,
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
src/nvidia/arch/nvalloc/unix/src/dynamic-power.c:2424:                pKernelMemorySystem->bPreserveComptagBackingStoreOnSuspend = NV_TRUE;
src/nvidia/arch/nvalloc/unix/src/dynamic-power.c:2447:                    pKernelMemorySystem->bPreserveComptagBackingStoreOnSuspend = nv->preserve_vidmem_allocations;
src/nvidia/arch/nvalloc/unix/src/dynamic-power.c:2524:                pKernelMemorySystem->bPreserveComptagBackingStoreOnSuspend = nv->preserve_vidmem_allocations;
src/nvidia/arch/nvalloc/unix/src/osinit.c:971:                pKernelMemorySystem->bPreserveComptagBackingStoreOnSuspend = NV_TRUE;
src/nvidia/generated/g_kern_mem_sys_nvoc.c:287:    pThis->bPreserveComptagBackingStoreOnSuspend = NV_FALSE;

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
nl -ba src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '468,532p'
nl -ba src/nvidia/arch/nvalloc/unix/src/osinit.c | sed -n '946,980p'
grep -RInE 'PROP_(GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED|KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED)' src/nvidia/arch | head -60
cd /mnt/6tb/nvdriver
nl -ba src/nvidia/src/gpu/gsp_boot.rs | sed -n '114,185p'
nl -ba tools/blackwell/oracle_diff.py | sed -n '237,329p'
nl -ba reports/blackwell-gb202-oracle-serial.log | sed -n '474,484p'
target/debug/build/nv-rs-core/f9a1ba13d35304a6/out/nv_rs_core-f9a1ba13d35304a6 --list | grep -E 'for_host_matches_the_stock|wpr_meta_matches_the_stock|dump_for_oracle.*test' | head -30" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   946	
   947	    if ((osReadRegistryDword(NULL,
   948	                             NV_REG_PRESERVE_VIDEO_MEMORY_ALLOCATIONS,
   949	                             &data) == NV_OK) && data)
   950	    {
   951	        if (data == NV_REG_PRESERVE_VIDEO_MEMORY_ALLOCATIONS_ENABLED)
   952	        {
   953	            nv->preserve_vidmem_allocations = NV_TRUE;
   954	        }
   955	        else if (data == NV_REG_PRESERVE_VIDEO_MEMORY_ALLOCATIONS_AUTO)
   956	        {
   957	            /* If the kernel supports suspend notifiers, enable video memory allocations */
   958	            nv->preserve_vidmem_allocations = os_supports_kernel_suspend_notifiers();
   959	        }
   960	
   961	        if (nv->preserve_vidmem_allocations && nv_dev_needs_vidmem_preservation(nv))
   962	        {
   963	            KernelMemorySystem *pKernelMemorySystem = GPU_GET_KERNEL_MEMORY_SYSTEM(pGpu);
   964	            MemoryManager *pMemoryManager = GPU_GET_MEMORY_MANAGER(pGpu);
   965	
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
   181	
   182	/// Inputs for computing Turing/Ampere/Ada WPR2 metadata (`_nv041392rm`).
   183	#[derive(Clone, Copy, Debug)]
   184	pub struct Tu102WprInputs {
   185	    pub fb_size: u64,
   237	def compare(path: str) -> int:
   238	    msgs, wpr, initdone, st = parse(path)
   239	    print("stage:", st, "| stock INIT_DONE:",
   240	          f"result 0x{initdone[0]} private 0x{initdone[1]}" if initdone else "missing")
   241	    if st == "open_ok" and (initdone is None or int(initdone[0], 16) != 0):
   242	        raise Incomplete("open_ok needs exactly one INIT_DONE with result 0")
   243	    if not msgs:
   244	        if st in ("open_ok", "open_fail", "open_timeout"):
   245	            raise Incomplete("the open ran but no init RPC was captured")
   246	        print("stock stopped before booting GSP; nothing to compare")
   247	        return 2
   248	    full = payloads(msgs)
   249	    fns = [fn for fn, _ in full]
   250	    for need in (0x48, 0x49):
   251	        if fns.count(need) != 1:
   252	            raise Incomplete(f"init RPC 0x{need:x} ({FUNCS[need]}) captured {fns.count(need)}x")
   253	    if wpr is None:
   254	        raise Incomplete("no WPR meta dump")
   255	    print("init RPCs stock sent:", ", ".join(f"0x{fn:x} {FUNCS.get(fn, '?')} ({len(b)} B)"
   256	                                                 for fn, b in full))
   257	    diffs = 0
   258	    for fn, body in full:
   259	        if fn == 0x48:
   260	            if len(body) != SYSINFO_BYTES:
   261	                raise Incomplete(f"GspSystemInfo is {len(body)} bytes, expected {SYSINFO_BYTES}")
   262	            print("\n-- GspSystemInfo: stock vs ours (* = differs from our policy value) --")
   263	            for off, size, name in SYSINFO:
   264	                v = int.from_bytes(body[off:off + size], "little")
   265	                ours = OURS.get(name, 0)
   266	                if ours == "host":
   267	                    print(f"   0x{off:03x} {name:38} 0x{v:x}   ours: host-derived")
   268	                    continue
   269	                mark = "*" if v != ours else " "
   270	                diffs += mark == "*"
   271	                print(f" {mark} 0x{off:03x} {name:38} 0x{v:x}   ours: 0x{ours:x}")
   272	                if name == "clPdbProperties" and v != ours:
   273	                    print(f"      bits stock only: {[b for b in range(64) if (v & ~ours) >> b & 1]},"
   274	                          f" ours only: {[b for b in range(64) if (ours & ~v) >> b & 1]}")
   275	            # Ours: stock's "no ACPI methods" cache (GspSystemInfo595::acpi_methods_absent).
   276	            want = bytearray(SYSINFO_BYTES)
   277	            want[0xa0] = 1
   278	            struct.pack_into("<III", want, 0xa4, 0xffff, 0x40, 0)
   279	            struct.pack_into("<I", want, 0xec, 0x59)
   280	            struct.pack_into("<I", want, 0x33c, 0x59)
   281	            bad = [i for i in range(*ACPI) if body[i] != want[i]]
   282	            diffs += bool(bad)
   283	            print(f" {'*' if bad else ' '} 0x{ACPI[0]:03x}..0x{ACPI[1]:03x} acpiMethodData: "
   284	                  + (f"differs at {[hex(i) for i in bad[:8]]}" if bad else "as ours (no methods)"))
   285	        if fn == 0x49:
   286	            stock = registry_stock(body)
   287	            ours = registry_ours()
   288	            print(f"\n-- registry, packed order: stock {len(stock)} entries, ours {len(ours)} --")
   289	            for i in range(max(len(stock), len(ours))):
   290	                sv = stock[i] if i < len(stock) else None
   291	                ou = ours[i] if i < len(ours) else None
   292	                s_txt = "-" if sv is None else (
   293	                    f"{sv[0]}=0x{sv[2]:x}" if sv[1] == 1 and sv[3] == 4
   294	                    else f"{sv[0]} type {sv[1]} len {sv[3]} val/off 0x{sv[2]:x}")
   295	                o_txt = "-" if ou is None else f"{ou[0]}=0x{ou[1]:x}"
   296	                same = sv is not None and ou is not None and sv[1] == 1 and sv[3] == 4 \
   297	                    and (sv[0], sv[2]) == ou
   298	                diffs += not same
   299	                print(f" {' ' if same else '*'} {i:2} stock {s_txt:52} ours {o_txt}")
   300	    print("\n-- GspFwWprMeta (stock; compare with ours at the same handoff) --")
   301	    for off in range(0, 256, 8):
   302	        print(f"  0x{off:02x} 0x{int.from_bytes(wpr[off:off + 8], 'little'):016x}")
   303	    print(f"\n{diffs} difference(s) in policy fields and registry")
   304	    return 1 if diffs else 0
   305	
   306	
   307	if __name__ == "__main__":
   308	    sys.exit(main(sys.argv[1]))
   474	[    3.125333] GPU UUID cache not valid!
   475	GB202_ORACLE_BOUND driver=nvidia minor=0
   476	[    3.642320] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 000 b3601a3721ae3adc010000000000000000004011010000000050570400000000
   477	[    3.642324] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 020 0000101101000000007004000000000000f2000000000000000a000000000000
   478	[    3.642324] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 040 000000000000000000000a020100000000100000000000000000000000000000
   479	[    3.642325] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 060 0000000000000000000030000000000000000000000000000000000000000000
   480	[    3.642325] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 080 0000d00800000000000000000000000000000000000000000000000000000000
   481	[    3.642325] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 0a0 0000100000000000000000000000000000000000000000000000000000000000
   482	[    3.642326] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 0c0 0000020000000000000000000000000000000000000000000000000000000000
   483	[    3.642326] NVRM: GPU0 _kgspBootGspRm: NVORACLE wpr 0e0 0000090201000000001000000000000000000000000092010000000000000000
   484	[    3.790670] NVRM: GPU0 GspMsgQueueSendCommand: NVORACLE tx 0 len 1024 fn 0x48 seq 0 gpu 0
gpu::gsp_boot_args::tests::dump_for_oracle: test
gpu::gsp_fsp::tests::dump_for_oracle: test
gpu::gsp_msgq::tests::dump_for_oracle: test
gpu::gsp_queues::tests::dump_for_oracle: test
gpu::gsp_sysinfo_595::tests::dump_for_oracle: test
gpu::gsp_sysinfo_595::tests::for_host_matches_the_stock_oracle_capture_byte_for_byte: test
gpu::gsp_transport::tests::r595_gb202_wpr_meta_matches_the_stock_oracle_capture: test

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4704,4812p'
nl -ba src/nvidia/src/gpu/gsp_boot_r595.rs | sed -n '990,1036p'
grep -nEi 'header|checksum|padding|pub fn send' src/nvidia/src/gpu/gsp_msgq.rs | tail -80
grep -nE 'regkeys|libos|rmargs' tools/oracle_gsp_595.py | head -90
grep -nE 'TASK_SIZE_MAX|#define TASK_SIZE' /usr/src/linux-headers-*/arch/x86/include/asm/page_64_types.h | head -20
target/debug/build/nv-rs-core/f9a1ba13d35304a6/out/nv_rs_core-f9a1ba13d35304a6 matches_the_stock_oracle_capture" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  4704	
  4705	    return NV_OK;
  4706	}
  4707	
  4708	static NV_STATUS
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
   990	    init_rpcs: R595InitRpcs<'_>,
   991	    q: &mut GspRpcQueue,
   992	    mem: &mut (impl QueueMem + ?Sized),
   993	    layout: &SharedQueueLayout,
   994	    elem: &mut [u8; ELEMENT_BUF_BYTES],
   995	    polls: R595Polls,
   996	    step: &mut R595Step,
   997	) -> Result<R595InitDone, NvStatus> {
   998	    *step = R595Step::Start;
   999	    bootstrap.start(host)?;
  1000	    *step = R595Step::SendSystemInfo;
  1001	    // `kgspSendInitRpcs`: both asynchronous, RPC sequence 0.
  1002	    send_rpc_r595(
  1003	        host,
  1004	        q,
  1005	        mem,
  1006	        elem,
  1007	        func::GSP_SET_SYSTEM_INFO,
  1008	        init_rpcs.system_info,
  1009	        0,
  1010	        polls.send,
  1011	    )?;
  1012	    // `rpcSetRegistry_v17_00`: a table larger than one RPC goes out as
  1013	    // `_issueRpcAsyncLarge` (first record + CONTINUATION_RECORDs, counted sequences).
  1014	    let mut rpc_sequence = 0u32;
  1015	    *step = R595Step::SendRegistry;
  1016	    send_rpc_large_r595(
  1017	        host,
  1018	        q,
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
20:    MsgqTxHeader, MSGQ_FLAGS_SWAP_RX, MSGQ_TX_HEADER_BYTES, MSGQ_VERSION, QUEUE_ELEMENT_HDR_SIZE,
36:const TX_WRITE_PTR: usize = 16; // offsetof(msgqTxHeader, writePtr)
38:const MSGQ_RX_HEADER_BYTES: u32 = 4;
52:    /// Bulk copies of queue entries and headers.
85:fn read_tx_header(mem: &mut (impl QueueMem + ?Sized), off: usize) -> Option<MsgqTxHeader> {
86:    let mut b = [0u8; MSGQ_TX_HEADER_BYTES];
89:    Some(MsgqTxHeader {
101:/// `Option<MsgqTxHeader>` whose all-zero bit pattern is `None`, so a `GspRpcQueue` in
105:    hdr: MsgqTxHeader,
111:        hdr: MsgqTxHeader {
123:    fn get(&self) -> Option<MsgqTxHeader> {
126:    fn set(&mut self, v: Option<MsgqTxHeader>) {
138:/// (`Option<NonZeroUsize>`). Real locations are never 0: they are header words at
232:        let tx = MsgqTxHeader::create(size, msg_size, hdr_align, entry_align, flags).ok_or(-1)?;
236:        // Publish the header first; commit local state only once that worked, so a failed
277:        let rx = read_tx_header(mem, off).ok_or(-5)?;
292:        if (rx.rx_hdr_off as usize) < MSGQ_TX_HEADER_BYTES
293:            || (rx.entry_off as u64) < our_rx_hdr_off as u64 + MSGQ_RX_HEADER_BYTES as u64
299:        // header and its first entry, so a corrupt status-queue header cannot point our
302:            || u64::from(rx.rx_hdr_off) + u64::from(MSGQ_RX_HEADER_BYTES) > u64::from(rx.entry_off)
460:const ELEM_CHECKSUM: usize = 0x20;
463:/// `offsetof(rpc_message_header_v, length)` within the element.
465:/// `sizeof(GSP_MSG_QUEUE_ELEMENT)`: element header + 32-byte RPC header.
471:/// `_checkSum32` over `len` bytes rounded up to 8 (the C reads the zero padding).
472:fn checksum32(buf: &[u8], len: usize) -> u32 {
488:    /// 2 = incomplete record, 3 = checksum, 4 = sequence, 5 = RPC length, 6 = consume.
510:    pub const CHECKSUM: u32 = 3;
560:    /// the RPC (header + payload) the caller wrote; the element header is filled here.
565:    pub fn send(
579:        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&0u32.to_le_bytes());
580:        let sum = checksum32(elem, msg_len);
581:        elem[ELEM_CHECKSUM..ELEM_CHECKSUM + 4].copy_from_slice(&sum.to_le_bytes());
603:    /// element (header + RPC). `Ok(None)` = `NV_WARN_NOTHING_TO_DO`.
632:                    // The C trusts `elemCount` and checksums the logical length. Here it
633:                    // must at least cover the advertised RPC (else the checksum and decoder
659:                if len > ELEMENT_BUF_BYTES || checksum32(elem, len) != 0 {
660:                    self.note_reject(rx_reject::CHECKSUM, elem);
163:    ldiffs, linfo = libos_args_oracle()
178:    qinfo = dict(qinfo, libos_init_args=linfo, msgq_exchange=minfo, fsp=finfo, system_info=sinfo,
272:    hex("rmargs", &a, sizeof a);
320:#include "libos_init_args.h"
370:    hex("libos_init_args_v2", page, sizeof page);
372:    hex("libos_init_args_v3", page, sizeof page);
378:def libos_args_oracle():
385:        return [{"field": "libos_probe_extract", "rust": None, "c_595": "source pattern not found"}], {}
399:            return [{"field": "libos_probe_build", "rust": None, "c_595": res.stderr[-3000:]}], {}
407:        return [{"field": "rust_dump_libos", "rust": out.stderr[-2000:], "c_595": None}], {}
408:    diffs = [{"field": f"libos::{k}", "rust": r.get(k, "")[:256], "c_595": v[:256]}
750:    p.initParams.regkeys = 0;
/usr/src/linux-headers-7.0.0-43-generic/arch/x86/include/asm/page_64_types.h:53:#define TASK_SIZE_MAX		task_size_max()
/usr/src/linux-headers-7.0.0-43-generic/arch/x86/include/asm/page_64_types.h:62:#define TASK_SIZE_LOW		(test_thread_flag(TIF_ADDR32) ? \
/usr/src/linux-headers-7.0.0-43-generic/arch/x86/include/asm/page_64_types.h:64:#define TASK_SIZE		(test_thread_flag(TIF_ADDR32) ? \
/usr/src/linux-headers-7.0.0-43-generic/arch/x86/include/asm/page_64_types.h:65:					IA32_PAGE_OFFSET : TASK_SIZE_MAX)
/usr/src/linux-headers-7.0.0-43-generic/arch/x86/include/asm/page_64_types.h:66:#define TASK_SIZE_OF(child)	((test_tsk_thread_flag(child, TIF_ADDR32)) ? \
/usr/src/linux-headers-7.0.0-43-generic/arch/x86/include/asm/page_64_types.h:67:					IA32_PAGE_OFFSET : TASK_SIZE_MAX)
/usr/src/linux-headers-7.0.0-43-generic/arch/x86/include/asm/page_64_types.h:70:#define STACK_TOP_MAX		TASK_SIZE_MAX
/usr/src/linux-headers-7.0.0-43/arch/x86/include/asm/page_64_types.h:53:#define TASK_SIZE_MAX		task_size_max()
/usr/src/linux-headers-7.0.0-43/arch/x86/include/asm/page_64_types.h:62:#define TASK_SIZE_LOW		(test_thread_flag(TIF_ADDR32) ? \
/usr/src/linux-headers-7.0.0-43/arch/x86/include/asm/page_64_types.h:64:#define TASK_SIZE		(test_thread_flag(TIF_ADDR32) ? \
/usr/src/linux-headers-7.0.0-43/arch/x86/include/asm/page_64_types.h:65:					IA32_PAGE_OFFSET : TASK_SIZE_MAX)
/usr/src/linux-headers-7.0.0-43/arch/x86/include/asm/page_64_types.h:66:#define TASK_SIZE_OF(child)	((test_tsk_thread_flag(child, TIF_ADDR32)) ? \
/usr/src/linux-headers-7.0.0-43/arch/x86/include/asm/page_64_types.h:67:					IA32_PAGE_OFFSET : TASK_SIZE_MAX)
/usr/src/linux-headers-7.0.0-43/arch/x86/include/asm/page_64_types.h:70:#define STACK_TOP_MAX		TASK_SIZE_MAX
/usr/src/linux-headers-7.0.0-44-generic/arch/x86/include/asm/page_64_types.h:53:#define TASK_SIZE_MAX		task_size_max()
/usr/src/linux-headers-7.0.0-44-generic/arch/x86/include/asm/page_64_types.h:62:#define TASK_SIZE_LOW		(test_thread_flag(TIF_ADDR32) ? \
/usr/src/linux-headers-7.0.0-44-generic/arch/x86/include/asm/page_64_types.h:64:#define TASK_SIZE		(test_thread_flag(TIF_ADDR32) ? \
/usr/src/linux-headers-7.0.0-44-generic/arch/x86/include/asm/page_64_types.h:65:					IA32_PAGE_OFFSET : TASK_SIZE_MAX)
/usr/src/linux-headers-7.0.0-44-generic/arch/x86/include/asm/page_64_types.h:66:#define TASK_SIZE_OF(child)	((test_tsk_thread_flag(child, TIF_ADDR32)) ? \
/usr/src/linux-headers-7.0.0-44-generic/arch/x86/include/asm/page_64_types.h:67:					IA32_PAGE_OFFSET : TASK_SIZE_MAX)

running 2 tests
test gpu::gsp_sysinfo_595::tests::for_host_matches_the_stock_oracle_capture_byte_for_byte ... ok
test gpu::gsp_transport::tests::r595_gb202_wpr_meta_matches_the_stock_oracle_capture ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1143 filtered out; finished in 0.00s


exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
nl -ba src/nvidia/generated/g_kernel_bif_nvoc.c | sed -n '468,481p;931,948p;1024,1064p'
grep -RInE '"'^#define GPU_BUS_CFG_RD32|''^#define GPU_BUS_CFG_CYCLE_RD32'"' src/nvidia | head -25
grep -nE 'BUS_OPTIONS_LINK_CAPABILITIES' src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c
cd /mnt/6tb/nvdriver
nl -ba src/nvidia/src/gpu/gsp_msgq.rs | sed -n '468,486p;565,596p'
python3 -B - <<'PY'
import runpy,struct
from pathlib import Path
d=runpy.run_path('tools/blackwell/oracle_diff.py')
msgs,w,_,_=d['parse']('reports/blackwell-gb202-oracle-serial.log');p=dict(d['payloads'](msgs))
print(\"fixtures exact\",p[72]==Path('src/nvidia/src/gpu/gsp_sysinfo_595/stock_gb202_kvm_guest.bin').read_bytes(),w==Path('src/nvidia/src/gpu/stock_gb202_wpr_meta.bin').read_bytes())
pairs=d['registry_ours']()
o=8+16*len(pairs); entries=bytearray();names=bytearray()
for name,v in pairs:
 entries.extend(struct.pack('<IB3xII',o+len(names),1,v,4)); names.extend(name.encode()+b'\\0')
r=struct.pack('<II',o+len(names),len(pairs))+entries+names
print(\"registry full bytes match packer layout\",len(r),r==p[73])
PY" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
   931	
   932	    // kbifReadPcieCplCapsFromConfigSpace -- halified (3 hals) body
   933	    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
   934	        ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000301UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 | GB20B | GB20C */ 
   935	    {
   936	        pThis->__kbifReadPcieCplCapsFromConfigSpace__ = &kbifReadPcieCplCapsFromConfigSpace_GB100;
   937	    }
   938	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x20000000UL) ) ||
   939	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000000f8UL) )) /* ChipHal: GB10B | GB202 | GB203 | GB205 | GB206 | GB207 */ 
   940	    {
   941	        pThis->__kbifReadPcieCplCapsFromConfigSpace__ = &kbifReadPcieCplCapsFromConfigSpace_GB10B;
   942	    }
   943	    // default
   944	    else
   945	    {
   946	        pThis->__kbifReadPcieCplCapsFromConfigSpace__ = &kbifReadPcieCplCapsFromConfigSpace_d44104;
   947	    }
   948	
  1024	
  1025	    // kbifGetPciConfigSpacePriMirror -- halified (4 hals) body
  1026	    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
  1027	    {
  1028	        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_GM107;
  1029	    }
  1030	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
  1031	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
  1032	    {
  1033	        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_d91cdc;
  1034	    }
  1035	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
  1036	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
  1037	    {
  1038	        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_GH100;
  1039	    }
  1040	    // default
  1041	    else
  1042	    {
  1043	        pThis->__kbifGetPciConfigSpacePriMirror__ = &kbifGetPciConfigSpacePriMirror_395e98;
  1044	    }
  1045	
  1046	    // kbifGetBusOptionsAddr -- halified (4 hals) body
  1047	    if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x01f0ffe0UL) )) /* ChipHal: TU102 | TU104 | TU106 | TU116 | TU117 | GA100 | GA102 | GA103 | GA104 | GA106 | GA107 | AD102 | AD103 | AD104 | AD106 | AD107 */ 
  1048	    {
  1049	        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_GM107;
  1050	    }
  1051	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x98000000UL) ) ||
  1052	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x00000001UL) )) /* ChipHal: GB100 | GB102 | GB110 | GB112 */ 
  1053	    {
  1054	        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_GB100;
  1055	    }
  1056	    else if (( ((chipHal_HalVarIdx >> 5) == 1UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x24000000UL) ) ||
  1057	             ( ((chipHal_HalVarIdx >> 5) == 2UL) && ((1UL << (chipHal_HalVarIdx & 0x1f)) & 0x000003f8UL) )) /* ChipHal: GH100 | GB10B | GB202 | GB203 | GB205 | GB206 | GB207 | GB20B | GB20C */ 
  1058	    {
  1059	        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_GH100;
  1060	    }
  1061	    // default
  1062	    else
  1063	    {
  1064	        pThis->__kbifGetBusOptionsAddr__ = &kbifGetBusOptionsAddr_395e98;
src/nvidia/generated/g_gpu_access_nvoc.h:350:#define GPU_BUS_CFG_RD32(g,r,d)             gpuReadBusConfigReg_HAL(g, r, d)
src/nvidia/generated/g_gpu_access_nvoc.h:355:#define GPU_BUS_CFG_RD32_EX(g,r,d,t)        gpuReadBusConfigRegEx_HAL(g, r, d, t)
src/nvidia/generated/g_gpu_access_nvoc.h:367:#define GPU_BUS_CFG_CYCLE_RD32(g,r,d)                  gpuReadBusConfigCycle_HAL(g, r, d)
720:        case BUS_OPTIONS_LINK_CAPABILITIES:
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
   481	#[derive(Clone, Copy, Debug)]
   482	pub struct GspRpcQueue {
   483	    pub msgq: MsgqEndpoint,
   484	    pub tx_seq: u32,
   485	    pub rx_seq: u32,
   486	    /// Diagnostics only. Why the last `receive` rejected a record:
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
   587	                .msgq
   588	                .tx_write_buffer(mem, i as u32)
   589	                .ok_or(status::BUSY_RETRY)?;
   590	            mem.write(dst, &elem[i * PAGE..(i + 1) * PAGE])
   591	                .ok_or(status::INVALID_STATE)?;
   592	        }
   593	        // Entries must be visible before the write pointer publishes them.
   594	        mem.fence();
   595	        self.msgq
   596	            .tx_submit(mem, count as u32)
fixtures exact True True
registry full bytes match packer layout 1454 True

exec
/bin/bash -lc "grep -n -A38 'fn payload_boot_dma' src/nvidia/kernel/gsp_bringup.rs
grep -nE 'bootloader.*(size|allocate)|u\\.image\\.len|u\\.mapped|boot\\.image\\.len' src/nvidia/kernel/gsp_bringup.rs
wc -c src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
grep -RInE 'gpuReadBusConfigReg_.*|gpuReadBusConfigRegEx_.*' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu | head -65
grep -n 'CacheFlrSupport\\|ProbePcieCplAtomicCaps\\|GetGpuLinkCapabilities' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/kernel_bif.c | head -45
cat reports/codex-review-r595-round27.md | head -25" in /mnt/6tb/nvdriver
 succeeded in 0ms:
581:fn payload_boot_dma(ws: &mut GspWorkspace) -> Result<(u64, u64, u64, (u64, u64)), i32> {
582-    match (
583-        ws.radix3_dma.as_ref(),
584-        ws.signature_dma.as_ref(),
585-        ws.crash_report_dma.as_ref(),
586-        ws.bootloader_dma.as_ref(),
587-    ) {
588-        (Some(r), Some(s), Some(c), Some(b)) => Ok((
589-            r.mapping.address,
590-            s.mapping.address,
591-            c.mapping.address,
592-            (b.mapping.address, ws.bootloader_bytes),
593-        )),
594-        _ => Err(-12),
595-    }
596-}
597-
598-/// Stops the GSP RISC-V core before its boot payload DMA goes back to the allocator.
599-///
600-/// `reset_gsp_falcon` is `kflcnReset_TU102`, the sequence `kgspTeardown_TU102` reaches
601-/// through `kflcnReset_HAL` (`kflcnPreResetWait_GA102`, `kgspResetHw_TU102` then
602-/// `kflcnWaitForResetToFinish_TU102`), so `true` means the pre-reset handshake, the
603-/// `ENGINE.RESET` toggle and the IMEM/DMEM scrubbers all completed before the caller
604-/// frees these buffers. Keeping the register lease and its `Result` out of line leaves
605-/// `boot_gsp_rm`'s frame under its 1,024-byte budget.
606-///
607-/// Families whose `kflcnResetHw` we have not implemented (`kgspResetHw_GH100`,
608-/// `kgspResetHw_GB100` wait on `ENGINE.RESET_STATUS` instead of just the propagation
609-/// reads) report `false`, so their buffers stay allocated rather than being freed on a
610-/// reset that does not prove the engine stopped.
611-#[inline(never)]
612-fn stop_gsp_engine(lease: &GpuLease, family: ArchFamily) -> bool {
613-    if !reset_gsp_falcon_applies_to(family) {
614-        return false;
615-    }
616-    unsafe { lease.lock_register_io() }
617-        .map(|mut guard| reset_gsp_falcon(&mut guard).is_ok())
618-        .unwrap_or(false)
619-}
502:    let bootloader = match DmaBuffer::allocate(dma, bootloader_alloc_bytes) {
577:/// queue, and the bootloader image with its `sizeOfBootloader`. Every one is mandatory once
2728:            bootloader_size: payload.3 .1,
3194:            bootloader_size: payload.3.1,
290816 src/nvidia/src/gpu/ucode/gsp_rm_boot_gb202_prod.bin
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/hopper/kern_gpu_gh100.c:81:gpuReadBusConfigReg_GH100
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/maxwell/kern_gpu_gm107.c:160: * @brief gpuReadBusConfigRegEx_GM107
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/maxwell/kern_gpu_gm107.c:168:gpuReadBusConfigRegEx_GM107
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/maxwell/kern_gpu_gm107.c:192: * @brief gpuReadBusConfigReg_GM107()
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/maxwell/kern_gpu_gm107.c:199:gpuReadBusConfigReg_GM107
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/arch/maxwell/kern_gpu_gm107.c:206:    return gpuReadBusConfigRegEx_HAL(pGpu, index, data, NULL);
85:    kbifCacheFlrSupport_HAL(pGpu, pKernelBif);
94:    kbifGetGpuLinkCapabilities(pGpu, pKernelBif);
1287:kbifGetGpuLinkCapabilities_IMPL
1482:            data = kbifGetGpuLinkCapabilities(pGpu, pKernelBif);
1499:                data = kbifGetGpuLinkCapabilities(pGpu, pKernelBif);
1863:                 pParams->paramVal[id] = kbifGetGpuLinkCapabilities(pGpu, pKernelBif);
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
session id: 01a23f42-04a9-7cc0-bd0d-52eca0d88c37
--------
user
Adversarial review, round 27. The stock oracle run succeeded in the same guest (reports/blackwell-gb202-oracle-analysis.md, log reports/blackwell-gb202-oracle-serial.log): INIT_DONE result 0, rmmod OK. We then fixed our GSP_SET_SYSTEM_INFO to match stock. Review only these changes against stock /home/darask/src/open-gpu-kernel-modules-595.99.02 and the capture: (1) src/nvidia/src/gpu/gsp_sysinfo_595.rs for_host/encode: GB20x config mirror 0x92000/0x1000, cpl_atomics_mask from DEVCAP2 bits 7/8/9, pf0DeviceControl2Reg 0, HDMI FRL and window-channel defaults 1, ACPI 'methods absent' encoding (bValid 0xa0=1, dod.status 0xa4=0xffff, len 0xa8=0x40, jt.status 0xec=0x59, caps.status 0x33c=0x59), clPdbProperties and upstreamAddressValid; is any of it wrong on bare metal (non-VFIO) hosts, where stock would fill chipset/ACPI from real tables? (2) kernel-open/nvidia/pci_adapter.c nv_rs_pci_host_info: link_cap, device_caps2, flr_supported now read with pci_read_config_dword at fixed GB20x offsets 0x6c, 0x84, 0x64 bit 28 instead of pcie_capability helpers; correct for GB202 on bare metal and in the guest? Any risk for non-GB20x users of this struct? (3) the tests for_host_matches_the_stock_oracle_capture_byte_for_byte (src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs) and r595_gb202_wpr_meta_matches_the_stock_oracle_capture (src/nvidia/src/gpu/gsp_transport.rs): do they actually prove parity, what do they exclude. (4) Anything else in the capture (tools/blackwell/oracle_diff.py output) that still differs from what our R595 path sends at boot (e.g. LibOS args, FMC boot params, registry built in the guest with PreserveVideoMemoryAllocations), that could still make GSP-RM fail INIT_DONE. Do not modify files. Output a concise markdown table: severity, finding, evidence (file:line), fix. Then one line: GO or NO-GO for preparing a gate-on attempt 3 build.
codex
I’ll trace the changed fields to their stock producers, check what the two tests actually compare, and review the remaining boot payloads against the capture. I’ll keep the review read-only and offline.
exec
/bin/bash -lc "rg -n 'nv_rs_pci_host_info|device_caps2|flr_supported|wpr_meta_matches_the_stock|for_host_matches_the_stock' kernel-open src && cat reports/blackwell-gb202-oracle-analysis.md" in /mnt/6tb/nvdriver
 exited 127 in 0ms:
/bin/bash: line 1: rg: command not found

exec
/bin/bash -lc 'cat tools/blackwell/oracle_diff.py && ls /home/darask/src/open-gpu-kernel-modules-595.99.02 && cat docs/PARITY_AND_UNLOCKS.md | head -70' in /mnt/6tb/nvdriver
 succeeded in 0ms:
#!/usr/bin/env python3

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
nl -ba src/nvidia/src/kernel/gpu/arch/hopper/kern_gpu_gh100.c | sed -n '77,117p'
nl -ba src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '5323,5385p'
grep -RInE 'PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED|PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED' src --include='*.c' | head -35
nl -ba src/nvidia/src/kernel/gpu/bif/arch/blackwell/kernel_bif_gb100.c | sed -n '1368,1411p'
grep -nE '"'^#define NV_(PF0_PCIE_DEVICE_CAPABILITIES_2|PF0_DEVICE_CAPABILITIES_2|EP_PCFG_GPU_DEVICE_CAPABILITIES_2) '"' "'$(find src -name '"'dev_nv_pcfg_xve_regmap.h' -o -name 'dev_xtl_ep_pcfg_gpu.h' -o -name 'dev_pcie_device.h') | tail -36
cd /mnt/6tb/nvdriver
nl -ba src/nvidia/src/gpu/gsp_queues.rs | grep -A48 'fn normal_boot' | head -100
grep -nE 'GSP_CRASH_REPORT_BYTES|GSP_BOOTLOADER_DMA_ALIGN' src/nvidia/src/gpu/gsp_transport.rs" in /mnt/6tb/nvdriver
 succeeded in 0ms:
    77	 *
    78	 * @returns    NV_OK on success
    79	 */
    80	NV_STATUS
    81	gpuReadBusConfigReg_GH100
    82	(
    83	    OBJGPU    *pGpu,
    84	    NvU32      index,
    85	    NvU32     *pData
    86	)
    87	{
    88	    return gpuReadBusConfigCycle_HAL(pGpu, index, pData);
    89	}
    90	
    91	/*!
    92	 * @brief Read the non-private registers on vGPU through mirror space
    93	 *
    94	 * @param[in]  pGpu   GPU object pointer
    95	 * @param[in]  index  Register offset in PCIe config space
    96	 * @param[out] pData  Value of the register
    97	 *
    98	 * @returns    NV_OK on success
    99	 */
   100	NV_STATUS
   101	gpuReadPassThruConfigReg_GH100
   102	(
   103	    OBJGPU    *pGpu,
   104	    NvU32      index,
   105	    NvU32     *pData
   106	)
   107	{
   108	    *pData = GPU_REG_RD32_UNCHECKED(pGpu, DEVICE_BASE(NV_EP_PCFGM) + index);
   109	
   110	    return NV_OK;
   111	}
   112	
   113	/*!
   114	 * @brief Get GPU ID based on PCIE config reads.
   115	 * Also determine other properties of the PCIE capabilities.
   116	 *
   117	 * @param[in]   pGpu  OBJGPU pointer
  5323	    instrumentationmanagerMerge(pSys->pInstrumentationManager, 0, pGpu->gpuInstance, pSysmemBuffer);
  5324	}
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
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4514:        pGpu->getProperty(pGpu, PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED);
src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4530:        rpcInfo->bWindowChannelAlwaysMapped = pKernelDisplay->getProperty(pKernelDisplay, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED);
src/nvidia/generated/g_kern_disp_nvoc.c:310:    pThis->setProperty(pThis, PDB_PROP_KDISP_WINDOW_CHANNEL_ALWAYS_MAPPED, (1));
src/nvidia/generated/g_gpu_nvoc.c:375:    // NVOC Property Hal field -- PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED
src/nvidia/generated/g_gpu_nvoc.c:376:    pThis->setProperty(pThis, PDB_PROP_GPU_UNIX_HDMI_FRL_COMPLIANCE_ENABLED, NV_TRUE);
  1368	kbifReadPcieCplCapsFromConfigSpace_GB100
  1369	(
  1370	    OBJGPU *pGpu,
  1371	    KernelBif *pKernelBif,
  1372	    NvU32  *pBifAtomicsmask
  1373	)
  1374	{
  1375	    NvU32 deviceCaps2;
  1376	
  1377	    NV_ASSERT_OR_RETURN_VOID(pBifAtomicsmask != NULL);
  1378	
  1379	    if (GPU_BUS_CFG_CYCLE_RD32(pGpu, NV_PF0_DEVICE_CAPABILITIES_2, &deviceCaps2) != NV_OK)
  1380	    {
  1381	        NV_PRINTF(LEVEL_ERROR, "Unable to read NV_PF0_DEVICE_CAPABILITIES_2\n");
  1382	        return;
  1383	    }
  1384	
  1385	    *pBifAtomicsmask = 0;
  1386	
  1387	    if (DRF_VAL(_PF0, _DEVICE_CAPABILITIES_2, _32_BIT_ATOMICOP_COMPLETER_SUPPORTED, deviceCaps2) == NV_TRUE)
  1388	    {
  1389	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_FETCHADD_32;
  1390	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_SWAP_32;
  1391	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_CAS_32;
  1392	    }
  1393	    if (DRF_VAL(_PF0, _DEVICE_CAPABILITIES_2, _64_BIT_ATOMICOP_COMPLETER_SUPPORTED, deviceCaps2) == NV_TRUE)
  1394	    {
  1395	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_FETCHADD_64;
  1396	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_SWAP_64;
  1397	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_CAS_64;
  1398	    }
  1399	    if (DRF_VAL(_PF0, _DEVICE_CAPABILITIES_2, _128_BIT_CAS_COMPLETER_SUPPORTED, deviceCaps2) == NV_TRUE)
  1400	    {
  1401	        *pBifAtomicsmask |= BIF_PCIE_CPL_ATOMICS_CAS_128;
  1402	    }
  1403	}
  1404	
  1405	/*!
  1406	 * @brief  Get the NV_PMC_ENABLE bit of the valid Engines to reset.
  1407	 *
  1408	 * @param[in]  pGpu       The GPU object
  1409	 * @param[in]  pKernelBif KernelBif object pointer
  1410	 * 
  1411	 * @return All valid engines in NV_PMC_ENABLE.
src/common/inc/swref/published/blackwell/gb202/dev_xtl_ep_pcfg_gpu.h:35:#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2                                                                   0x00000084           /* R--4R */
src/common/inc/swref/published/blackwell/gb10b/dev_xtl_ep_pcfg_gpu.h:28:#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2                                                                   0x00000084           /* R--4R */
   260	    pub const fn normal_boot(
   261	        layout: &SharedQueueLayout,
   262	        shared_mem_pa: u64,
   263	        gpu_instance: u32,
   264	        state_monitor_pa: u64,
   265	    ) -> Self {
   266	        Self {
   267	            shared_mem_phys_addr: shared_mem_pa,
   268	            page_table_entry_count: layout.page_table_entry_count,
   269	            cmd_queue_offset: layout.cmdq_offset(),
   270	            stat_queue_offset: layout.statq_offset(),
   271	            sr_old_level: 0,
   272	            sr_flags: 0,
   273	            sr_in_pm_transition: false,
   274	            gpu_instance,
   275	            dmem_stack: true,
   276	            profiler: (0, 0),
   277	            sysmem_heap: (0, 0),
   278	            rm_state_monitor: if state_monitor_pa != 0 {
   279	                (state_monitor_pa, RM_PAGE_SIZE)
   280	            } else {
   281	                (0, 0)
   282	            },
   283	        }
   284	    }
   285	
   286	    pub fn encode(&self) -> [u8; GSP_ARGUMENTS_CACHED_595_BYTES] {
   287	        let mut b = [0u8; GSP_ARGUMENTS_CACHED_595_BYTES];
   288	        let mut put =
   289	            |off: usize, bytes: &[u8]| copy_bytes_novec(&mut b[off..off + bytes.len()], bytes);
   290	        // MESSAGE_QUEUE_INIT_ARGUMENTS (64 bytes)
   291	        put(0x00, &self.shared_mem_phys_addr.to_le_bytes());
   292	        put(0x08, &self.page_table_entry_count.to_le_bytes());
   293	        put(0x10, &self.cmd_queue_offset.to_le_bytes());
   294	        put(0x18, &self.stat_queue_offset.to_le_bytes());
   295	        put(0x20, &QUEUE_ELEMENT_HDR_SIZE.to_le_bytes());
   296	        put(0x28, &QUEUE_ELEMENT_SIZE_MIN.to_le_bytes());
   297	        put(0x30, &QUEUE_ELEMENT_SIZE_MAX.to_le_bytes());
   298	        put(0x38, &(QUEUE_HEADER_ALIGN_LOG2).to_le_bytes());
   299	        put(0x3c, &(QUEUE_ELEMENT_ALIGN_LOG2).to_le_bytes());
   300	        // GSP_SR_INIT_ARGUMENTS (12 bytes)
   301	        put(0x40, &self.sr_old_level.to_le_bytes());
   302	        put(0x44, &self.sr_flags.to_le_bytes());
   303	        put(0x48, &[self.sr_in_pm_transition as u8]);
   304	        put(0x4c, &self.gpu_instance.to_le_bytes());
   305	        put(0x50, &[self.dmem_stack as u8]);
   306	        put(0x58, &self.profiler.0.to_le_bytes());
   307	        put(0x60, &self.profiler.1.to_le_bytes());
   308	        put(0x68, &self.sysmem_heap.0.to_le_bytes());
554:pub const GSP_CRASH_REPORT_BYTES: u64 = 0x1000;
708:        &scratch[..GSP_CRASH_REPORT_BYTES as usize],
1628:        assert_eq!(sink.crash, vec![0u8; GSP_CRASH_REPORT_BYTES as usize]);
2281:            crash_report_size: GSP_CRASH_REPORT_BYTES as u32,

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
grep -nE 'Alloc.*Profiler|alloc.*Profiler|pProfilerSamplesMD' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -50
grep -RIn 'NV_PF0_DEVICE_CAPABILITIES_2  ' src/common/inc/swref | head
grep -n 'kbifCacheFlrSupport' src/nvidia/generated/g_kernel_bif_nvoc.c | head -15
nl -ba src/common/inc/swref/published/blackwell/gb202/dev_xtl_ep_pcfg_gpu.h | head -66 | tail -43
cd /mnt/6tb/nvdriver
grep -nE 'Gb20[bBcC]|Gb20x' src/nvidia/src/gpu/gsp_boot.rs | head -40
nl -ba reports/oracle-gsp-595.json | sed -n '41,52p;69,92p' | cut -c1-160" in /mnt/6tb/nvdriver
 succeeded in 0ms:
5384:        pKernelGsp->pProfilerSamplesMD != NULL)
5386:        pGspArgs->profilerArgs.pa = memdescGetPhysAddr(pKernelGsp->pProfilerSamplesMD, AT_GPU, 0);
5387:        pGspArgs->profilerArgs.size = memdescGetSize(pKernelGsp->pProfilerSamplesMD);
src/common/inc/swref/published/blackwell/gb100/dev_pcfg_pf0.h:226:#define NV_PF0_DEVICE_CAPABILITIES_2                                                                 0x00000064          /* R--4R */
1153:    // kbifCacheFlrSupport -- halified (5 hals) body
1156:        pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_d44104;
1162:            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_TU102;
1167:            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_GB100;
1172:            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_GH100;
1177:            pThis->__kbifCacheFlrSupport__ = &kbifCacheFlrSupport_d44104;
    21	 * DEALINGS IN THE SOFTWARE.
    22	 */
    23	
    24	#ifndef __gb202_dev_xtl_ep_pcfg_gpu_h__
    25	#define __gb202_dev_xtl_ep_pcfg_gpu_h__
    26	
    27	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_1                                                                        0x000002B4           /* R--4R */
    28	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_2                                                                        0x000002B8           /* R--4R */
    29	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_2_IFF_POS                                                                31:25                /* R-CVF */
    30	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_2_IFF_POS_INIT                                                           0x00000000           /* R-C-V */
    31	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_2_IFF_POS_OVERRIDEABLE                                                   0                    /*       */
    32	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_2_BAR_FIREWALL_ENGAGE                                                    24:24                /* R-CVF */
    33	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_2_BAR_FIREWALL_ENGAGE_INIT                                               0x00000000           /* R-C-V */
    34	#define NV_EP_PCFG_GPU_VSEC_DEBUG_SEC_2_BAR_FIREWALL_ENGAGE_OVERRIDEABLE                                       0                    /*       */
    35	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2                                                                   0x00000084           /* R--4R */
    36	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_32BIT                                            7:7                  /* R-IVF */
    37	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_32BIT_SUPPORTED                                  0x00000001           /* R-I-V */
    38	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_32BIT_NOT_SUPPORTED                              0x00000000           /* R---V */
    39	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_32BIT_OVERRIDEABLE                               1                    /*       */
    40	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_64BIT                                            8:8                  /* R-IVF */
    41	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_64BIT_SUPPORTED                                  0x00000001           /* R-I-V */
    42	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_64BIT_NOT_SUPPORTED                              0x00000000           /* R---V */
    43	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_ATOMIC_COMPLETER_64BIT_OVERRIDEABLE                               1                    /*       */
    44	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_CAS_COMPLETER_128BIT                                              9:9                  /* R-IVF */
    45	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_CAS_COMPLETER_128BIT_NOT_SUPPORTED                                0x00000000           /* R-I-V */
    46	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_CAS_COMPLETER_128BIT_SUPPORTED                                    0x00000001           /* R---V */
    47	#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES_2_CAS_COMPLETER_128BIT_OVERRIDEABLE                                 1                    /*       */
    48	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2                                                                 0x00000088           /* RW-4R */
    49	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2_CPL_TIMEOUT_VALUES                                              3:0                  /* RWIVF */
    50	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2_CPL_TIMEOUT_VALUES_DEFAULT                                      0x00000000           /* RWI-V */
    51	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2_CPL_TIMEOUT_DISABLE                                             4:4                  /* RWIVF */
    52	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2_CPL_TIMEOUT_DISABLE_ENABLED                                     0x00000000           /* RWI-V */
    53	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2_CPL_TIMEOUT_DISABLE_DISABLED                                    0x00000001           /* RW--V */
    54	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2_LTR_ENABLE                                                      10:10                /* RWIVF */
    55	#define NV_EP_PCFG_GPU_DEVICE_CONTROL_STATUS_2_LTR_ENABLE_DEFAULT                                              0x00000000           /* RWI-V */
    56	#define NV_EP_PCFG_GPU_CTRL_CMD_AND_STATUS                                                                     0x00000004           /* RW-4R */
    57	#define NV_EP_PCFG_GPU_CTRL_CMD_AND_STATUS_CMD_IO_SPACE                                                        0:0                  /* RWIVF */
    58	#define NV_EP_PCFG_GPU_CTRL_CMD_AND_STATUS_CMD_IO_SPACE_DISABLE                                                0x00000000           /* RWI-V */
    59	#define NV_EP_PCFG_GPU_CTRL_CMD_AND_STATUS_CMD_IO_SPACE_ENABLE                                                 0x00000001           /* RW--V */
    60	
    61	
    62	#endif // __gb202_dev_xtl_ep_pcfg_gpu_h__
    63	
1189:    Gb20x = 9,
1212:            (ArchFamily::Blackwell2 | ArchFamily::Rubin, _) => Self::Gb20x,
1228:            Self::Gb20x => "gb20x",
1243:            | Self::Gb20x
1322:            | GspFirmwareChipFamily::Gb20x
    41	    },
    42	    "libos_init_args": {
    43	      "checked": [
    44	        "libos_init_args_v2",
    45	        "libos_init_args_v3"
    46	      ],
    47	      "entries_c_595": {
    48	        "libos_init_args_v2": 3,
    49	        "libos_init_args_v3": 9
    50	      }
    51	    },
    52	    "msgq_exchange": {
    69	        "msgq_sent_01": "120"
    70	      }
    71	    },
    72	    "fsp": {
    73	      "checked": [
    74	        "cot_payload",
    75	        "fmc_boot_params",
    76	        "fsp_big_trace",
    77	        "fsp_cot_trace"
    78	      ],
    79	      "traces": {
    80	        "fsp_cot_trace": "5dd60862d5536f0b:243:true",
    81	        "fsp_big_trace": "d411e0f736943da7:673:true"
    82	      }
    83	    },
    84	    "system_info": {
    85	      "sizeof": 944,
    86	      "members_checked": 70,
    87	      "acpiMethodData": "zero (not evaluated)"
    88	    },
    89	    "static_info": {
    90	      "sizeof": 1592,
    91	      "fields_checked": 16,
    92	      "size_checks": 1

exec
/bin/bash -lc "nl -ba src/nvidia/src/gpu/gsp_boot.rs | sed -n '1194,1219p'
grep -nE 'Gb20x|Blackwell2|gb202' src/nvidia/src/gpu/gsp_ucode.rs | tail -40
grep -nE 'R595|Gb20x|595' src/nvidia/src/gpu/gsp_image.rs | head -70
grep -nE 'R595|Gb20x|gb202|Blackwell2' src/nvidia/kernel/gsp_bringup.rs | tail -55
cd /home/darask/src/open-gpu-kernel-modules-595.99.02
grep -nE 'pProfilerSamplesMD' "'$(grep -Rl '"'pProfilerSamplesMD' src/nvidia/src | head -25) | head -45
nl -ba src/nvidia/generated/g_kernel_bif_nvoc.c | sed -n '1152,1179p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  1194	impl GspFirmwareChipFamily {
  1195	    /// Resolves the 580.178.04 `nv_firmware_chip_family_t` from a decoded [`super::chip_arch::BootId`].
  1196	    pub const fn from_boot_id(boot: &super::chip_arch::BootId) -> Self {
  1197	        use super::chip_arch::ArchFamily;
  1198	        let Some(family) = boot.arch_family() else {
  1199	            return Self::Null;
  1200	        };
  1201	        match (family, boot.implementation) {
  1202	            (ArchFamily::Turing, 7 | 8) => Self::Tu11x,
  1203	            (ArchFamily::Turing, _) => Self::Tu10x,
  1204	            (ArchFamily::Ampere, 0) => Self::Ga100,
  1205	            (ArchFamily::Ampere, _) => Self::Ga10x,
  1206	            (ArchFamily::Ada, _) => Self::Ad10x,
  1207	            (ArchFamily::Hopper, _) => Self::Gh100,
  1208	            (ArchFamily::Blackwell1, 0xb) => Self::Gb10y,
  1209	            (ArchFamily::Blackwell1, _) => Self::Gb10x,
  1210	            // `nv_firmware_get_chip_family`: GB2XX impl >= GB20B (GB20B, GB20C) is gb20y.
  1211	            (ArchFamily::Blackwell2, 0xb..) => Self::Gb20y,
  1212	            (ArchFamily::Blackwell2 | ArchFamily::Rubin, _) => Self::Gb20x,
  1213	            _ => Self::Null,
  1214	        }
  1215	    }
  1216	
  1217	    /// Matches `nv_firmware_chip_family_to_string()` in 580.178.04 `nv-firmware.h`.
  1218	    pub const fn as_str(self) -> &'static str {
  1219	        match self {
57:/// 61952+225280, monitor enabled. Licence: `licenses/gsp-gb202-bindata-mit.txt`.
59:    image: include_bytes!("ucode/gsp_rm_boot_gb202_prod.bin"),
70:        GspFirmwareChipFamily::Gb20x => Some(GB20X_595_PROD),
86:    image: include_bytes!("ucode/gsp_fmc_gb202_prod_image.bin"),
87:    hash384: include_bytes!("ucode/gsp_fmc_gb202_prod_hash.bin"),
88:    signature: include_bytes!("ucode/gsp_fmc_gb202_prod_sig.bin"),
89:    public_key: include_bytes!("ucode/gsp_fmc_gb202_prod_pkey.bin"),
96:        GspFirmwareChipFamily::Gb20x => Some(GB20X_595_FMC),
106:    fn gb202_595_images_match_their_descriptors() {
107:        let b = r595_bootloader_for(GspFirmwareChipFamily::Gb20x).unwrap();
110:        let d = include_bytes!("ucode/gsp_rm_boot_gb202_prod_desc.bin");
119:        let f = r595_fmc_for(GspFirmwareChipFamily::Gb20x).unwrap();
130:        assert!(bootloader_for(GspFirmwareChipFamily::Gb20x).is_none());
156:            GspFirmwareChipFamily::Gb20x,
16:/// Expected `.fwversion` string embedded in NVIDIA 595.99.02 GSP-RM ELF containers.
17:pub const EXPECTED_FW_VERSION_595: &str = "595.99.02";
26:    V595_99_02,
36:            Self::V595_99_02 => EXPECTED_FW_VERSION_595,
46:            Self::V595_99_02 => "595.99.02",
58:        GspAbiVersion::R595 => &[GspFwRelease::V595_99_02],
67:        GspAbiVersion::R595 => &[EXPECTED_FW_VERSION_595],
76:        GspAbiVersion::R595 => EXPECTED_FW_VERSION_595,
102:            GspAbiVersion::R595,
103:        ) => Some("nvidia/595.99.02/gsp_tu10x.bin"),
109:            | GspFirmwareChipFamily::Gb20x
119:            | GspFirmwareChipFamily::Gb20x
129:            | GspFirmwareChipFamily::Gb20x
132:            GspAbiVersion::R595,
133:        ) => Some("nvidia/595.99.02/gsp_ga10x.bin"),
160:            GspAbiVersion::R595,
161:        ) => Some(b"nvidia/595.99.02/gsp_tu10x.bin\0"),
167:            | GspFirmwareChipFamily::Gb20x
177:            | GspFirmwareChipFamily::Gb20x
187:            | GspFirmwareChipFamily::Gb20x
190:            GspAbiVersion::R595,
191:        ) => Some(b"nvidia/595.99.02/gsp_ga10x.bin\0"),
224:            GspFwRelease::V595_99_02,
225:        ) => Some("nvidia/595.99.02/gsp_tu10x.bin"),
231:            | GspFirmwareChipFamily::Gb20x
241:            | GspFirmwareChipFamily::Gb20x
251:            | GspFirmwareChipFamily::Gb20x
261:            | GspFirmwareChipFamily::Gb20x
264:            GspFwRelease::V595_99_02,
265:        ) => Some("nvidia/595.99.02/gsp_ga10x.bin"),
298:            GspFwRelease::V595_99_02,
299:        ) => Some(b"nvidia/595.99.02/gsp_tu10x.bin\0"),
305:            | GspFirmwareChipFamily::Gb20x
315:            | GspFirmwareChipFamily::Gb20x
325:            | GspFirmwareChipFamily::Gb20x
335:            | GspFirmwareChipFamily::Gb20x
338:            GspFwRelease::V595_99_02,
339:        ) => Some(b"nvidia/595.99.02/gsp_ga10x.bin\0"),
646:    /// `NV_RS_GSP_CONTAINER=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin`. Skipped when unset.
663:            GspAbiVersion::R595,
717:    fn r595_sessions_load_only_595_99_02() {
721:            GspAbiVersion, GspFirmwareChipFamily, GspFwRelease, EXPECTED_FW_VERSION_595,
724:            releases_for_abi(GspAbiVersion::R595),
725:            &[GspFwRelease::V595_99_02]
727:        assert_eq!(accepted_fw_versions(GspAbiVersion::R595), &["595.99.02"]);
729:            expected_fw_version(GspAbiVersion::R595),
730:            EXPECTED_FW_VERSION_595
732:        assert_eq!(GspFwRelease::V595_99_02.dir(), "595.99.02");
733:        // GB202 (RTX PRO 6000 Blackwell) loads the container its stock 595 install ships.
735:            firmware_filename_for_abi(GspFirmwareChipFamily::Gb20x, GspAbiVersion::R595),
736:            Some("nvidia/595.99.02/gsp_ga10x.bin")
739:            firmware_filename_cstr_for_abi(GspFirmwareChipFamily::Gb20x, GspAbiVersion::R595),
740:            Some(&b"nvidia/595.99.02/gsp_ga10x.bin\0"[..])
743:            firmware_filename_for_abi(GspFirmwareChipFamily::Tu10x, GspAbiVersion::R595),
744:            Some("nvidia/595.99.02/gsp_tu10x.bin")
747:            firmware_filename_for_release(GspFirmwareChipFamily::Gb20x, GspFwRelease::V595_99_02),
748:            Some("nvidia/595.99.02/gsp_ga10x.bin")
752:            assert!(!accepted_fw_versions(other).contains(&EXPECTED_FW_VERSION_595));
778:            firmware_filename_for_release(GspFirmwareChipFamily::Gb20x, GspFwRelease::V620_73_04),
787:            firmware_filename_for_abi(GspFirmwareChipFamily::Gb20x, GspAbiVersion::R620),
2491:        unsafe { nv_rs_bringup_note(pci, NOTE_R595_FAILURE + i as u32, *v) };
2495:const NOTE_R595_BOOT_EVENTS: u32 = 0x4753_0050;
2536:/// because R595 has no live RPC session yet (level >= 9 then reports `-EOPNOTSUPP`). If
2548:    let mut phase = R595Phase::Admission;
2556:/// `NOTE_R595_EXIT`: 0 on success, else `phase << 16 | -errno`. Phase 0 is the R595 entry
2564:    unsafe { nv_rs_bringup_note(pci, NOTE_R595_EXIT, v) };
2567:/// Where a `gsp_abi=595` boot was when it returned (`NOTE_R595_EXIT` bits 16..).
2570:enum R595Phase {
2585:const NOTE_R595_EXIT: u32 = 0x4753_0007;
2595:    phase: &mut R595Phase,
2619:    if level >= 9 && R595_LIVE_SESSION_ENABLED {
2626:    *phase = R595Phase::Prepare;
2638:    *phase = R595Phase::PreBootChecks;
2645:        let mut probe = R595Host {
2651:            nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.secure_boot,
2669:    *phase = R595Phase::BusMaster;
2677:    let mut keep: Option<nv_rs_core::gpu::gsp_boot_r595::R595Rpc> = None;
2680:    *phase = R595Phase::Boot;
2684:            let mut probe = R595Host {
2703:                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
2736:        gsp_transport::prepare_gsp_boot(loaded.bytes(), &cfg, &mut state.wpr_meta, GspAbiVersion::R595)
2751:        let mut host = R595Host {
2755:        let rpcs = nv_rs_core::gpu::gsp_boot_r595::R595InitRpcs {
2759:        let inp = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspInputs {
2768:            polls: nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON,
2770:        let mut bootstrap = nv_rs_core::gpu::gsp_boot_gb20x::Gb20xFspBootstrap {
2779:        let mut step = nv_rs_core::gpu::gsp_boot_r595::R595Step::Start;
2788:            nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON,
2807:        if ran.is_err() && bootstrap.diag.stage != nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::None {
2812:            if bootstrap.diag.stage == nv_rs_core::gpu::gsp_boot_gb20x::Gb20xStage::SecureBoot {
2827:        let mut rpc = nv_rs_core::gpu::gsp_boot_r595::R595Rpc {
2833:        let send = nv_rs_core::gpu::gsp_boot_r595::R595Polls::SILICON.send;
2834:        let reply = nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON.reply;
2867:        if level >= 9 && R595_LIVE_SESSION_ENABLED && post_init.is_ok() {
2872:        // No live R595 session yet: unload right away (`kgspUnloadRm` →
2881:            nv_rs_core::gpu::gsp_boot_r595::R595UnloadPolls::SILICON,
2918:    // No R595 live session yet: stop GSP and release, as for a boot that is not kept.
2927:        *phase = R595Phase::Teardown;
2934:            let mut host = R595Host {
2941:                nv_rs_core::gpu::gsp_boot_gb20x::Gb20xPolls::SILICON.fsp,
2961:    if decision == nv_rs_core::gpu::gsp_boot_r595::R595Teardown::Release {
2989:        // Without a live R595 session the boot was torn down again.
2990:        Ok(()) if level >= 9 && !R595_LIVE_SESSION_ENABLED => Err(-95),
2995:/// Installs a booted R595 GSP-RM as the live session of `gpu_id`: the workspace (every
2997:/// forwarding reaches the queue through the engine's `R595Link`. A free slot was reserved
2998:/// at boot entry under the R595 boot claim.
3006:    rpc: nv_rs_core::gpu::gsp_boot_r595::R595Rpc,
3026:    slot.engine.r595 = R595Link {
3072:    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
3074:    if gsp_abi() == GspAbiVersion::R595
3080:    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
3082:    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
3083:        let Some(claim) = R595BootClaim::take() else {
3104:            if gsp_abi() == GspAbiVersion::R595 {
3111:    if gsp_abi() == GspAbiVersion::R595 {
5384:        pKernelGsp->pProfilerSamplesMD != NULL)
5386:        pGspArgs->profilerArgs.pa = memdescGetPhysAddr(pKernelGsp->pProfilerSamplesMD, AT_GPU, 0);
5387:        pGspArgs->profilerArgs.size = memdescGetSize(pKernelGsp->pProfilerSamplesMD);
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

exec
/bin/bash -lc "nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '3060,3118p'
grep -nE 'Rubin|GR100' src/nvidia/src/gpu/chip_arch.rs
grep -n -A32 'from_fw_family' src/nvidia/src/gpu/gsp_boot_r595.rs src/nvidia/src/gpu/gsp_boot.rs | head -55
grep -nE 'osPcieAtomicsOpMask|SetPcieAtomics|EnablePcieAtomics' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/bif/arch/hopper/kernel_bif_gh100.c | head -40" in /mnt/6tb/nvdriver
 succeeded in 0ms:
  3060	    if level == 0 {
  3061	        return Err(-95);
  3062	    }
  3063	
  3064	    // A live session already owns this GPU's GSP, so a second open of the node must reuse
  3065	    // it. Booting again would hand GSP a second set of payload addresses, and
  3066	    // `GspSessionPool::install` would then tear down (reset included) the session it had
  3067	    // just created, publishing a session whose engine is stopped.
  3068	    if level >= 9 && has_session_for(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3069	        return Ok(());
  3070	    }
  3071	
  3072	    // R595 with no bootstrap for this chip: refuse before requesting (and discarding) a
  3073	    // 70+ MB firmware image, so the result is always -EOPNOTSUPP, never -ENOENT.
  3074	    if gsp_abi() == GspAbiVersion::R595
  3075	        && !r595_bootstrap_available(fw_family)
  3076	    {
  3077	        note_r595_exit(pci, 0, Err(-95));
  3078	        return Err(-95);
  3079	    }
  3080	    // R595: one boot at a time, and never for a GPU latched "reset required"; both are
  3081	    // decided before the firmware request and held until the boot returns.
  3082	    let _r595_claim = if gsp_abi() == GspAbiVersion::R595 {
  3083	        let Some(claim) = R595BootClaim::take() else {
  3084	            note_r595_exit(pci, 0, Err(-16));
  3085	            return Err(-16);
  3086	        };
  3087	        if r595_recovery_required(unsafe { nv_rs_pci_gpu_id(pci) }) {
  3088	            note_r595_exit(pci, 0, Err(-16));
  3089	            return Err(-16);
  3090	        }
  3091	        Some(claim)
  3092	    } else {
  3093	        None
  3094	    };
  3095	
  3096	    // Request firmware in sleepable process context before locking registers.
  3097	    let loaded = match unsafe { LoadedGspFirmware::request(pci, fw_family) } {
  3098	        Ok(fw) => {
  3099	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, fw.size as u32) };
  3100	            fw
  3101	        }
  3102	        Err(err) => {
  3103	            unsafe { nv_rs_bringup_note(pci, NOTE_GSP_FW_STATUS, err as u32) };
  3104	            if gsp_abi() == GspAbiVersion::R595 {
  3105	                note_r595_exit(pci, 0, Err(err));
  3106	            }
  3107	            return Err(err);
  3108	        }
  3109	    };
  3110	
  3111	    if gsp_abi() == GspAbiVersion::R595 {
  3112	        return boot_gsp_rm_r595(lease, boot_id, fw_family, family, &loaded, level);
  3113	    }
  3114	
  3115	    let mut ws = HeapWorkspace::allocate()?;
  3116	    let mut dma = unsafe { LinuxDma::from_owned_pci(pci, 32) }.map_err(|e| e.0)?;
  3117	    let wpr_dma = DmaBuffer::allocate(&mut dma, GSP_WPR_META_DMA_BYTES)?;
  3118	    let cmdq_dma = match DmaBuffer::allocate(&mut dma, GSP_RING_BYTES as u64) {
73:/// GPU architecture families supported by `nvdriver` (Maxwell–Blackwell + 620.70.06 Rubin).
86:    /// Rubin (`GR100`, `NV_PMC_BOOT_42_ARCHITECTURE_GR100 = 0x1c`, 620.70.06).
87:    Rubin,
104:            0x1c => Some(Self::Rubin),
114:            Self::Hopper | Self::Blackwell1 | Self::Blackwell2 | Self::Rubin => MmuFormat::Ver3,
211:            (ArchFamily::Rubin, _) => (0xcfc0, 0xcf97, 0xcb6f, 0xcbb5),
222:        | ArchFamily::Rubin => Some(0xc661),
src/nvidia/src/gpu/gsp_boot.rs:1314:    pub const fn from_fw_family(family: GspFirmwareChipFamily) -> Option<Self> {
src/nvidia/src/gpu/gsp_boot.rs-1315-        match family {
src/nvidia/src/gpu/gsp_boot.rs-1316-            GspFirmwareChipFamily::Tu10x
src/nvidia/src/gpu/gsp_boot.rs-1317-            | GspFirmwareChipFamily::Tu11x
src/nvidia/src/gpu/gsp_boot.rs-1318-            | GspFirmwareChipFamily::Ga100 => Some(Self::Tu10xGa100),
src/nvidia/src/gpu/gsp_boot.rs-1319-            GspFirmwareChipFamily::Ga10x | GspFirmwareChipFamily::Ad10x => Some(Self::Ga10xAd10x),
src/nvidia/src/gpu/gsp_boot.rs-1320-            GspFirmwareChipFamily::Gh100
src/nvidia/src/gpu/gsp_boot.rs-1321-            | GspFirmwareChipFamily::Gb10x
src/nvidia/src/gpu/gsp_boot.rs-1322-            | GspFirmwareChipFamily::Gb20x
src/nvidia/src/gpu/gsp_boot.rs-1323-            | GspFirmwareChipFamily::Gb10y
src/nvidia/src/gpu/gsp_boot.rs-1324-            | GspFirmwareChipFamily::Gb20y => Some(Self::Gh100Blackwell),
src/nvidia/src/gpu/gsp_boot.rs-1325-            GspFirmwareChipFamily::Null => None,
src/nvidia/src/gpu/gsp_boot.rs-1326-        }
src/nvidia/src/gpu/gsp_boot.rs-1327-    }
src/nvidia/src/gpu/gsp_boot.rs-1328-}
src/nvidia/src/gpu/gsp_boot.rs-1329-
src/nvidia/src/gpu/gsp_boot.rs-1330-/// Inputs for `bootstrap_riscv_os_early` matching `_nv041223rm` (TU10x/GA10x/AD10x)
src/nvidia/src/gpu/gsp_boot.rs-1331-/// and `_nv041222rm` (GH100/GB10x/GB20x).
src/nvidia/src/gpu/gsp_boot.rs-1332-#[derive(Clone, Copy, Debug)]
src/nvidia/src/gpu/gsp_boot.rs-1333-pub struct GspRiscvBootstrapArgs {
src/nvidia/src/gpu/gsp_boot.rs-1334-    pub class: GspBootstrapClass,
src/nvidia/src/gpu/gsp_boot.rs-1335-    pub wpr_meta_dma: u64,
src/nvidia/src/gpu/gsp_boot.rs-1336-    pub libos_args_dma: u64,
src/nvidia/src/gpu/gsp_boot.rs-1337-    pub bootloader_dma: u64,
src/nvidia/src/gpu/gsp_boot.rs-1338-    pub bootloader_code_offset: u32,
src/nvidia/src/gpu/gsp_boot.rs-1339-    pub bootloader_data_offset: u32,
src/nvidia/src/gpu/gsp_boot.rs-1340-    pub bootloader_manifest_offset: u32,
src/nvidia/src/gpu/gsp_boot.rs-1341-    pub os_version: u32,
src/nvidia/src/gpu/gsp_boot.rs-1342-    pub cc_scratch_val: u32,
src/nvidia/src/gpu/gsp_boot.rs-1343-}
src/nvidia/src/gpu/gsp_boot.rs-1344-
src/nvidia/src/gpu/gsp_boot.rs-1345-/// Upper bound on the pre-reset handshake poll: `PRE_RESET_TIMEOUT_US` in
src/nvidia/src/gpu/gsp_boot.rs-1346-/// `kernel_falcon_ga102.c`. Each iteration is one MMIO read of `HWCFG2`.
645:    pKernelBif->osPcieAtomicsOpMask = osAtomicsMask;
648:    kbifEnablePcieAtomics_HAL(pGpu, pKernelBif);
661:kbifEnablePcieAtomics_GH100

exec
/bin/bash -lc "grep -RInE 'fn from_owned_pci\\(|dma_set_mask_and_coherent|DMA_BIT_MASK' src/nvidia/kernel kernel-open/nvidia/dma_adapter.c | head -55
sed -n '3044,3061p' src/nvidia/kernel/gsp_bringup.rs
grep -n 'pub fn fw_family\\|from_boot_id' src/nvidia/kernel/gsp_bringup.rs
grep -nE 'fwimage_bytes =|image_bytes|payload_boot_dma' src/nvidia/src/gpu/gsp_transport.rs | sed -n '1,25p'
ls -l target/debug/build/nv-rs-core/f9a1ba13d35304a6/out/nv_rs_core-f9a1ba13d35304a6
nl -ba reports/blackwell-gb202-r595-attempt-2-analysis.md | sed -n '18,28p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
src/nvidia/kernel/dma.rs:134:    pub unsafe fn from_owned_pci(pci: *mut c_void, bits: u32) -> Result<Self, BackendError> {
src/nvidia/kernel/pci_mock.h:20:#define DMA_BIT_MASK(bits) ((bits)==64?UINT64_MAX:((1ULL<<(bits))-1))
src/nvidia/kernel/pci_mock.h:77:static int dma_set_mask_and_coherent(struct device*d,u64 mask){if(fail_at==5)return -EIO;d->mask=mask;return 0;}
kernel-open/nvidia/dma_adapter.c:75:    mask = DMA_BIT_MASK(bits);
#[inline(never)]
pub fn boot_gsp_rm(lease: &GpuLease, boot_id: BootId, level: u32) -> Result<(), i32> {
    let family = boot_id.arch_family().ok_or(-95)?;
    if !family.uses_gsp_rm() {
        return Err(-95);
    }
    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
    if fw_family == GspFirmwareChipFamily::Null {
        return Err(-95);
    }
    let pci = lease.pci_token();
    unsafe {
        nv_rs_bringup_note(pci, NOTE_GSP_FAMILY, fw_family as u32);
        nv_rs_bringup_note(pci, NOTE_GSP_STAGE, 1);
    }
    // Preserve software-only no-write gate when bringup=0.
    if level == 0 {
        return Err(-95);
439:    let fw_family = nv_rs_core::gpu::gsp_boot::GspFirmwareChipFamily::from_boot_id(&boot_id);
3050:    let fw_family = GspFirmwareChipFamily::from_boot_id(&boot_id);
560:    pub fwimage_bytes: u64,
595:        fwimage_bytes: fwimage.len() as u64,
660:    let layout = GspRadix3Layout::compute(sizes.fwimage_bytes).ok_or(NvStatus(0x5b))?;
685:    let tail = sizes.radix3_total_bytes - layout.data_offset() - sizes.fwimage_bytes;
690:            sizes.fwimage_bytes,
740:    pub fwimage_bytes: u64,
796:    let fwimage_bytes = fwimage.len() as u64;
798:    let radix3 = GspRadix3Layout::compute(fwimage_bytes).ok_or(NvStatus(0x5b))?;
832:                size_of_radix3_elf: fwimage_bytes,
877:                size_of_radix3_elf: fwimage_bytes,
912:        fwimage_bytes,
1577:        assert_eq!(sizes.fwimage_bytes, fwimage_len as u64);
-rwxrwxr-x 1 darask darask 98883792 Dec  4 13:13 target/debug/build/nv-rs-core/f9a1ba13d35304a6/out/nv_rs_core-f9a1ba13d35304a6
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

exec
/bin/bash -lc "grep -n -A33 'fn system_time' src/nvidia/kernel/clock.rs
grep -n -A43 'fn gb20x_set_current_time' src/nvidia/src/gpu/gsp_boot_gb20x.rs
nl -ba kernel-open/nvidia/dma_adapter.c | sed -n '68,102p'
nl -ba src/nvidia/kernel/gsp_bringup.rs | sed -n '435,459p'" in /mnt/6tb/nvdriver
 succeeded in 0ms:
10:    pub fn system_time(&mut self) -> nv_rs_core::gpu::timer::init::SystemTime {
11-        let mut result = nv_rs_core::gpu::timer::init::SystemTime {
12-            seconds: 0,
13-            microseconds: 0,
14-        };
15-        unsafe { nv_rs_clock_system_time(&mut result.seconds, &mut result.microseconds) };
16-        result
17-    }
18-    pub fn monotonic_ns(&mut self) -> u64 {
19-        unsafe { nv_rs_clock_monotonic_ns() }
20-    }
21-    pub fn tick_resolution_ns(&mut self) -> u64 {
22-        unsafe { nv_rs_clock_tick_resolution_ns() }
23-    }
24-}
391:pub fn gb20x_set_current_time(h: &mut impl SequencerHost, os_time_ns: u64) -> Option<u64> {
392-    // Hi-lo-hi read for a consistent 64-bit value. Bounded: stock loops until stable,
393-    // a dead bus would spin forever.
394-    let mut hi2 = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_1).ok()?;
395-    let mut sec = None;
396-    for _ in 0..8 {
397-        let hi = hi2;
398-        let lo = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_0).ok()?;
399-        hi2 = h.read32(NV_PGC6_SCI_SEC_TIMER_TIME_1).ok()?;
400-        if hi == hi2 {
401-            sec = Some(u64::from(lo) | (u64::from(hi) << 32));
402-            break;
403-        }
404-    }
405-    let sec = sec?;
406-    if !super::gsp_boot_r595::valid_reg_read(hi2) || sec >= os_time_ns {
407-        return None;
408-    }
409-    let off = os_time_ns - sec;
410-    h.write32(NV_PGC6_SCI_SYS_TIMER_OFFSET_1, (off >> 32) as u32)
411-        .ok()?;
412-    h.write32(
413-        NV_PGC6_SCI_SYS_TIMER_OFFSET_0,
414-        off as u32 | SYS_TIMER_OFFSET_0_UPDATE_TRIGGER,
415-    )
416-    .ok()?;
417-    Some(off)
418-}
419-#[cfg(test)]
420-mod tests;
    68	    if (!pci || !nv_rs_pci_get(pci)) return -ENODEV;
    69	    error = nv_rs_pci_dma_acquire(pci, bits);
    70	    if (error) { nv_rs_pci_put(pci); return error; }
    71	    dev = nv_rs_pci_device(pci);
    72	    if (!dev || !result || bits == 0 || bits > 64 || !dev->dma_mask)
    73	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -EINVAL; }
    74	    if (nv_rs_pci_is_removed(pci)) { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENODEV; }
    75	    mask = DMA_BIT_MASK(bits);
    76	    if (mask > *dev->dma_mask || mask > dev->coherent_dma_mask)
    77	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ERANGE; }
    78	    ctx = kzalloc(sizeof(*ctx), GFP_KERNEL);
    79	    if (!ctx)
    80	        { nv_rs_pci_dma_release(pci); nv_rs_pci_put(pci); return -ENOMEM; }
    81	    ctx->device = dev;
    82	    ctx->pci = pci;
    83	    mutex_init(&ctx->lock);
    84	    ctx->mask = mask;
    85	    *result = ctx;
    86	    return 0;
    87	}
    88	int nv_rs_dma_context_close(struct nv_rs_dma_context *ctx)
    89	{
    90	    unsigned int i;
    91	    if (!ctx) return -EINVAL;
    92	    mutex_lock(&ctx->lock);
    93	    for (i = 0; i < NV_RS_DMA_SLOTS; ++i)
    94	        if (ctx->slots[i].cpu) { mutex_unlock(&ctx->lock); return -EBUSY; }
    95	    mutex_unlock(&ctx->lock);
    96	    nv_rs_pci_dma_release(ctx->pci);
    97	    nv_rs_pci_put(ctx->pci);
    98	    kfree(ctx);
    99	    return 0;
   100	}
   101	int nv_rs_dma_context_force_close(struct nv_rs_dma_context *ctx, unsigned int *freed)
   102	{
   435	    // The bootloader is its own ucode image (`kgspPrepareBootBinaryImage_IMPL`). 580.178.04
   436	    // always gets one from `kgspGetGspRmBootUcodeStorage_HAL`, and without it the RISC-V
   437	    // core would execute whatever happens to be at the address we hand it, so a family with
   438	    // no bundled image is refused here instead of booting with the command queue as ucode.
   439	    let fw_family = nv_rs_core::gpu::gsp_boot::GspFirmwareChipFamily::from_boot_id(&boot_id);
   440	    let ucode = if gsp_abi() == GspAbiVersion::R595 {
   441	        nv_rs_core::gpu::gsp_ucode::r595_bootloader_for(fw_family)
   442	    } else {
   443	        nv_rs_core::gpu::gsp_ucode::bootloader_for(fw_family)
   444	    };
   445	    let Some(ucode) = ucode else {
   446	        return Err(-95);
   447	    };
   448	    let sizes = gsp_transport::boot_payload_sizes(fw_bytes, boot_id, false, gsp_abi())
   449	        .map_err(status_errno)?;
   450	    let layout = GspRadix3Layout::compute(sizes.fwimage_bytes).ok_or(-22)?;
   451	    // Page tables stay one small contiguous allocation; only the firmware data pages are
   452	    // scattered, and the level-2 entries carry each page's real address.
   453	    let radix3 = DmaBuffer::allocate(dma, layout.pt_bytes)?;
   454	    // The run list lives in the heap workspace: 32 entries on this frame would blow the
   455	    // 1 KiB budget, and moving an array of them lowers to `memcpy`, which the module gate
   456	    // rejects.
   457	    for chunk in ws.radix3_data.iter_mut() {
   458	        *chunk = None;
   459	    }

exec
/bin/bash -lc "cd /home/darask/src/open-gpu-kernel-modules-595.99.02
grep -n 'pNotifyOpSurfMemDesc\\|NOTIFY_OP.*SIZE' src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | head -55
cd /mnt/6tb/nvdriver
nl -ba src/nvidia/src/gpu/gsp_transport.rs | sed -n '568,600p'
nl -ba src/nvidia/src/gpu/chip_arch.rs | grep -E 'Rubin|GR100|profile\\(' | head -22
grep -nE 'upstreamPort|cl.*GpuPort' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c | head -10" in /mnt/6tb/nvdriver
 succeeded in 0ms:
4072:        memdescCreate(&pKernelGsp->pNotifyOpSurfMemDesc,
4081:                NV_FB_ALLOC_RM_INTERNAL_OWNER_GSP_NOTIFY_OP_SURFACE, pKernelGsp->pNotifyOpSurfMemDesc);
4085:        memdescMap(pKernelGsp->pNotifyOpSurfMemDesc, 0,
4086:                   memdescGetSize(pKernelGsp->pNotifyOpSurfMemDesc),
4094:    portMemSet(pKernelGsp->pNotifyOpSurf, 0, memdescGetSize(pKernelGsp->pNotifyOpSurfMemDesc));
4106:    if (pKernelGsp->pNotifyOpSurfMemDesc != NULL)
4108:        memdescUnmap(pKernelGsp->pNotifyOpSurfMemDesc,
4112:        memdescFree(pKernelGsp->pNotifyOpSurfMemDesc);
4113:        memdescDestroy(pKernelGsp->pNotifyOpSurfMemDesc);
4116:    pKernelGsp->pNotifyOpSurfMemDesc = NULL;
4458:    if (pKernelGsp->pNotifyOpSurfMemDesc != NULL)
4460:        rpcInfo->notifyOpSharedSurfacePhysAddr = memdescGetPhysAddr(pKernelGsp->pNotifyOpSurfMemDesc, AT_GPU, 0);
   568	
   569	/// Parses the GSP container and returns the exact sizes of the radix3, signature and
   570	/// crash-report payloads, so the caller can allocate them before building
   571	/// [`GspBootConfig`]. Mirrors `_kgspFwContainerGetSection` + `kgspCreateRadix3` sizing.
   572	pub fn boot_payload_sizes(
   573	    fw_bytes: &[u8],
   574	    boot_id: BootId,
   575	    confidential_compute: bool,
   576	    abi: GspAbiVersion,
   577	) -> Result<GspBootPayloadSizes, NvStatus> {
   578	    let profile = boot_id.profile().ok_or(NvStatus::NOT_SUPPORTED)?;
   579	    if abi == GspAbiVersion::R595 && profile.family == ArchFamily::Rubin {
   580	        // 595's `nv_firmware_get_chip_family` has no Rubin case.
   581	        return Err(NvStatus::NOT_SUPPORTED);
   582	    }
   583	    let fw = GspFirmware::parse(fw_bytes).map_err(|_| NvStatus(0x25))?;
   584	    // Any release the session's ABI is defined for: R580 has one, R620 has two patch
   585	    // releases (620.70.06 and 620.73.04), and workstations ship only one of them.
   586	    if !fw.validate_version_any(accepted_fw_versions(abi)) {
   587	        return Err(NvStatus(0x25));
   588	    }
   589	    let fwimage = fw.fwimage().ok_or(NvStatus(0x25))?;
   590	    let signature = fw
   591	        .signature_for(&profile, confidential_compute)
   592	        .ok_or(NvStatus(0x25))?;
   593	    let radix3 = GspRadix3Layout::compute(fwimage.len() as u64).ok_or(NvStatus(0x5b))?;
   594	    Ok(GspBootPayloadSizes {
   595	        fwimage_bytes: fwimage.len() as u64,
   596	        radix3_total_bytes: radix3.total_bytes(),
   597	        signature_bytes: signature.len() as u64,
   598	        signature_alloc_bytes: align_up(signature.len() as u64, GSP_SIGNATURE_DMA_ALIGN),
   599	    })
   600	}
    68	    pub fn profile(&self) -> Option<ChipProfile> {
    73	/// GPU architecture families supported by `nvdriver` (Maxwell–Blackwell + 620.70.06 Rubin).
    86	    /// Rubin (`GR100`, `NV_PMC_BOOT_42_ARCHITECTURE_GR100 = 0x1c`, 620.70.06).
    87	    Rubin,
   104	            0x1c => Some(Self::Rubin),
   114	            Self::Hopper | Self::Blackwell1 | Self::Blackwell2 | Self::Rubin => MmuFormat::Ver3,
   211	            (ArchFamily::Rubin, _) => (0xcfc0, 0xcf97, 0xcb6f, 0xcbb5),
   222	        | ArchFamily::Rubin => Some(0xc661),
   385	pub const fn tegra_soc_profile(soc_id: TegraSocId) -> &'static TegraSocProfile {
407:    domain = pGpu->gpuClData.upstreamPort.addr.domain;
410:    NvU8 childBus = pGpu->gpuClData.upstreamPort.addr.bus;
451:    for (i = 0; upstreamPortInfo[i].vendorID; i++)
453:        if (pGpu->gpuClData.upstreamPort.VendorID == upstreamPortInfo[i].vendorID &&
454:            pGpu->gpuClData.upstreamPort.DeviceID == upstreamPortInfo[i].deviceID)
460:    if (upstreamPortInfo[i].setupFunc)
462:        if (NV_OK != upstreamPortInfo[i].setupFunc(pGpu, pCl))
1069:              pGpu->gpuClData.upstreamPort.addr.domain,
1070:              pGpu->gpuClData.upstreamPort.addr.bus,
1071:              pGpu->gpuClData.upstreamPort.addr.device,

exec
/bin/bash -lc "nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c | sed -n '4062,4081p'
nl -ba /home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/arch/hopper/kernel_gsp_gh100.c | sed -n '387,412p'
grep -nEi 'LIBOS|fmc|args|profiler|warn|fail' reports/blackwell-gb202-oracle-serial.log | tail -25" in /mnt/6tb/nvdriver
 succeeded in 0ms:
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
468:[    0.482310] nvidia: module verification failed: signature and/or required key missing - tainting kernel
1020:[    0.482310] nvidia: module verification failed: signature and/or required key missing - tainting kernel

exec
/bin/bash -lc "grep -RIn -B8 -A3 '} NotifyOpSharedSurface;' /home/darask/src/open-gpu-kernel-modules-595.99.02/src | head -25
grep -nE 'NV_EP_PCFG_GPU_(LINK_CAPABILITIES|DEVICE_CAPABILITIES) ' /home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/inc/swref/published/hopper/gh100/dev_xtl_ep_pcfg_gpu.h" in /mnt/6tb/nvdriver
 succeeded in 0ms:
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-300-    NvU32 seqNum;                                   // Read by KernelRM; Written by GSP. Provides synchronization so the
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-301-                                                    // requester knows when the operation is finished by GSP.
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-302-    NvU32 opCode;                                   // Written by KernelRM; Read by GSP. Specifies the operation to be performed.
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-303-    NvU32 status;                                   // Read by KernelRM; Written by GSP. Specifies the status of the operation.
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-304-                                                    // Becomes valid for the current operation after seqNum is incremented.
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-305-    NvU32 argc;                                     // Written by KernelRM; Read by GSP. Specifies the number of arguments.
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-306-    NvU32 args[GSP_NOTIFY_OP_MAX_ARGUMENT_COUNT];   // Written by KernelRM; Read by GSP. Contains a list of NvU32 args used
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-307-                                                    // by the operation.
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h:308:} NotifyOpSharedSurface;
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-309-
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-310-/*!
/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_gsp_nvoc.h-311- * Index into libosLogDecode array.
53:#define NV_EP_PCFG_GPU_DEVICE_CAPABILITIES                                                                     0x00000064           /* R--4R */
73:#define NV_EP_PCFG_GPU_LINK_CAPABILITIES                                                                       0x0000006C           /* R--4R */

codex
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Medium · bare metal | `for_host` always emits a valid ACPI cache with absent-method results. The five specified values match this guest exactly. On hosts with working `_DOD`, `_DSM`, or MUX methods, stock also sends their results and data. | [gsp_sysinfo_595.rs:197](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:197), [gsp_sysinfo_595.rs:349](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:349), [stock acpi_common.c:1131](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/acpi_common.c:1131) | Populate the cache from host ACPI before enabling bare-metal use. |
| Medium · bare metal | `clPdbProperties` bits 17 and 32 match the guest. The bare-metal branch assumes bits 0 and 32 and leaves chipset IDs, upstream ASPM flags and the requester atomics mask zero. Stock derives these from the platform. `upstreamAddressValid=1` itself is consistent with both stock port-discovery branches, including the missing-port fallback. | [gsp_sysinfo_595.rs:319](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:319), [stock chipset.c:738](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:738), [stock chipset_pcie.c:1223](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1223), [stock kernel_gsp.c:4466](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4466) | Derive the property mask, bridge data and requester capabilities from the actual host. |
| Low · PCI scope | The fixed config reads are correct for a GB202 physical function on bare metal and in this guest. The guest dump independently gives link cap `0x457905`, DEVCAP2 `0x70993` → completer mask `0x3f`, and FLR bit 28 set. Its capability chain skips `0x60`. The only production caller is on the gated R595 path. Reuse on other chips would be unsafe: GB100, for example, has DEVCAP2 at `0x64`. | [pci_adapter.c:646](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:646), [guest config:444](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-serial.log:444), [family gate:2337](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2337), [stock GB100 register:226](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/inc/swref/published/blackwell/gb100/dev_pcfg_pf0.h:226) | Keep the helper GB20x-specific or dispatch by chip before adding callers. |
| Info · GB202 defaults | The `0x92000/0x1000` mirror, zero `pf0DeviceControl2Reg` and HDMI FRL default of 1 agree with stock GB202. Window-channel mapping also defaults to 1 when `KernelDisplay` exists. Stock leaves that byte zero when the object is absent. | [stock mirror binding:1036](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_bif_nvoc.c:1036), [stock DEVCTL2 binding:479](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_bif_nvoc.c:479), [stock GPU default:376](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_gpu_nvoc.c:376), [stock display check:4527](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4527) | Keep the captured defaults for this card. Make the window flag conditional when supporting display-less configurations. |
| Low · test coverage | Both named tests passed, and both fixtures match the serial capture. **Sysinfo independently compares 927 of 944 bytes** using supplied host facts. It copies the notifier address, timer offset and clock-boost byte from stock. **WPR compares 240 of 256 bytes** using a synthetic ELF, stock DMA addresses and stock bootloader size. It also serializes fields by hand. I checked the guest firmware separately: the two excluded sizes match stock (`0x4575000`, `0x1000`). | [sysinfo test:284](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs:284), [copied bytes:311](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs:311), [WPR setup:1962](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_transport.rs:1962), [WPR exclusions:2033](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_transport.rs:2033), [production serializer call:2740](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2740) | Use `write_le_bytes` and the real firmware for the WPR comparison. Check runtime-derived fields against their producers. |
| Info · remaining boot inputs | I found no further mismatch in the captured guest policy or registry. Reconstructing the production registry layout matched all **1,454 bytes**. `PreserveVideoMemoryAllocations=2` (AUTO) and sysinfo byte `0x38c=0` are the stock pair here. `oracle_diff.py` skips host-derived values and only prints WPR. The capture contains no LibOS/RMARGS or FMC parameter pages, so their live contents and DMA targets remain unverified. Attempt 2 reached GSP-RM and received `INIT_DONE=0x40`; the cause of that status remains open. | [registry encoder:130](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_registry_595.rs:130), [boot values:2415](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2415), [oracle diff:265](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:265), [capture filter:51](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:51), [attempt 2:22](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-analysis.md:22) | Keep the guest registry values. If `0x40` recurs, compare the staged LibOS/RMARGS and FMC pages with DMA addresses normalized. |

**GO for preparing the gate-on attempt 3 build for the same GB202 guest.**
tokens used
125,569
| Severity | Finding | Evidence (file:line) | Fix |
|---|---|---|---|
| Medium · bare metal | `for_host` always emits a valid ACPI cache with absent-method results. The five specified values match this guest exactly. On hosts with working `_DOD`, `_DSM`, or MUX methods, stock also sends their results and data. | [gsp_sysinfo_595.rs:197](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:197), [gsp_sysinfo_595.rs:349](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:349), [stock acpi_common.c:1131](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/acpi_common.c:1131) | Populate the cache from host ACPI before enabling bare-metal use. |
| Medium · bare metal | `clPdbProperties` bits 17 and 32 match the guest. The bare-metal branch assumes bits 0 and 32 and leaves chipset IDs, upstream ASPM flags and the requester atomics mask zero. Stock derives these from the platform. `upstreamAddressValid=1` itself is consistent with both stock port-discovery branches, including the missing-port fallback. | [gsp_sysinfo_595.rs:319](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595.rs:319), [stock chipset.c:738](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset.c:738), [stock chipset_pcie.c:1223](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/platform/chipset/chipset_pcie.c:1223), [stock kernel_gsp.c:4466](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4466) | Derive the property mask, bridge data and requester capabilities from the actual host. |
| Low · PCI scope | The fixed config reads are correct for a GB202 physical function on bare metal and in this guest. The guest dump independently gives link cap `0x457905`, DEVCAP2 `0x70993` → completer mask `0x3f`, and FLR bit 28 set. Its capability chain skips `0x60`. The only production caller is on the gated R595 path. Reuse on other chips would be unsafe: GB100, for example, has DEVCAP2 at `0x64`. | [pci_adapter.c:646](/mnt/6tb/nvdriver/kernel-open/nvidia/pci_adapter.c:646), [guest config:444](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-serial.log:444), [family gate:2337](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2337), [stock GB100 register:226](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/common/inc/swref/published/blackwell/gb100/dev_pcfg_pf0.h:226) | Keep the helper GB20x-specific or dispatch by chip before adding callers. |
| Info · GB202 defaults | The `0x92000/0x1000` mirror, zero `pf0DeviceControl2Reg` and HDMI FRL default of 1 agree with stock GB202. Window-channel mapping also defaults to 1 when `KernelDisplay` exists. Stock leaves that byte zero when the object is absent. | [stock mirror binding:1036](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_bif_nvoc.c:1036), [stock DEVCTL2 binding:479](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_kernel_bif_nvoc.c:479), [stock GPU default:376](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/generated/g_gpu_nvoc.c:376), [stock display check:4527](/home/darask/src/open-gpu-kernel-modules-595.99.02/src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c:4527) | Keep the captured defaults for this card. Make the window flag conditional when supporting display-less configurations. |
| Low · test coverage | Both named tests passed, and both fixtures match the serial capture. **Sysinfo independently compares 927 of 944 bytes** using supplied host facts. It copies the notifier address, timer offset and clock-boost byte from stock. **WPR compares 240 of 256 bytes** using a synthetic ELF, stock DMA addresses and stock bootloader size. It also serializes fields by hand. I checked the guest firmware separately: the two excluded sizes match stock (`0x4575000`, `0x1000`). | [sysinfo test:284](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs:284), [copied bytes:311](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_sysinfo_595/tests.rs:311), [WPR setup:1962](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_transport.rs:1962), [WPR exclusions:2033](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_transport.rs:2033), [production serializer call:2740](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2740) | Use `write_le_bytes` and the real firmware for the WPR comparison. Check runtime-derived fields against their producers. |
| Info · remaining boot inputs | I found no further mismatch in the captured guest policy or registry. Reconstructing the production registry layout matched all **1,454 bytes**. `PreserveVideoMemoryAllocations=2` (AUTO) and sysinfo byte `0x38c=0` are the stock pair here. `oracle_diff.py` skips host-derived values and only prints WPR. The capture contains no LibOS/RMARGS or FMC parameter pages, so their live contents and DMA targets remain unverified. Attempt 2 reached GSP-RM and received `INIT_DONE=0x40`; the cause of that status remains open. | [registry encoder:130](/mnt/6tb/nvdriver/src/nvidia/src/gpu/gsp_registry_595.rs:130), [boot values:2415](/mnt/6tb/nvdriver/src/nvidia/kernel/gsp_bringup.rs:2415), [oracle diff:265](/mnt/6tb/nvdriver/tools/blackwell/oracle_diff.py:265), [capture filter:51](/mnt/6tb/nvdriver/reports/blackwell-gb202-oracle-patch.diff:51), [attempt 2:22](/mnt/6tb/nvdriver/reports/blackwell-gb202-r595-attempt-2-analysis.md:22) | Keep the guest registry values. If `0x40` recurs, compare the staged LibOS/RMARGS and FMC pages with DMA addresses normalized. |

**GO for preparing the gate-on attempt 3 build for the same GB202 guest.**
