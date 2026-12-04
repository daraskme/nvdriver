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
