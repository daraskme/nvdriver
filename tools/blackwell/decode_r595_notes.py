#!/usr/bin/env python3
"""Decode the R595 bring-up notes (`bringup note 4753xxxx vvvvvvvv`) of a GB202 attempt log.

    decode_r595_notes.py reports/blackwell-gb202-r595-attempt-serial.log

Read-only. Each note appears twice in an attempt log (console + the guest's dmesg grep);
the first occurrence of each id is used. Layout: src/nvidia/kernel/gsp_bringup.rs
(NOTE_*), `gsp_boot_r595::r595_failure_snapshot`, `gsp_fsp::last_response_fields`,
`gsp_boot_r595::diag`.
"""
from __future__ import annotations

import re
import sys

STEPS = {1: "start (FSP/COT)", 2: "send GSP_SET_SYSTEM_INFO", 3: "send SET_REGISTRY",
         4: "confirm running (lockdown/FMC/mailbox/CPUCTL)", 5: "link status queue",
         6: "wait INIT_DONE", 7: "done"}
SNAPSHOT = ["step", "status", "MAILBOX0", "MAILBOX1", "RISCV_CPUCTL", "HWCFG2",
            "GSP_FMC_ERROR", "FSP_BOOT_SCRATCH", "elem.seqNum", "elem.elemCount",
            "rpc.header_version", "rpc.length", "rpc.function", "rpc.rpc_result",
            "last_rx_reject", "statq.read_ptr", "statq.write_ptr", "cmdq.write_ptr",
            "cmdq.read_ptr(GSP)", "rx_records", "rx_hist[-4]", "rx_hist[-3]", "rx_hist[-2]",
            "rx_hist[-1]", "load_exec", "fsp.nvdm_type", "fsp.taskId", "fsp.commandNvdmType",
            "fsp.errorCode"]
REJECT = {1: "element count", 2: "incomplete record", 3: "checksum", 4: "sequence",
          5: "RPC length", 6: "consume"}
FUNCS = {0x1001: "GSP_INIT_DONE", 0x1002: "GSP_RUN_CPU_SEQUENCER", 0x1006: "OS_ERROR_LOG",
         0x100c: "UCODE_LIBOS_PRINT", 0x101c: "GSP_LOCKDOWN_NOTICE",
         0x1020: "GSP_POST_NOCAT_RECORD", 0x1025: "FORCED_DRIVER_SHUTDOWN",
         0x1026: "GSP_LOAD_EXEC_GENERIC_BOOTLOADER", 0x1027: "GSP_LOAD_EXEC_HS_BINARY",
         0x1029: "PMU_HALTED", 0x101a: "PFM_REQ_HNDLR_STATE_SYNC_CALLBACK", 0x41: "GET_GSP_STATIC_INFO", 0x48: "GSP_SET_SYSTEM_INFO",
         0x49: "SET_REGISTRY", 0x47: "CONTINUATION_RECORD"}


def main(path: str) -> int:
    notes: dict[int, int] = {}
    order: list[int] = []
    unload: list[int] = []
    seen: set[tuple[str, str, int, int]] = set()
    pat = r"\[\s*([0-9.]+)\] \S+ (\S+): bringup note (4753[0-9a-f]{4}) ([0-9a-f]{8})"
    for m in re.finditer(pat, open(path, errors="replace").read()):
        k, v = int(m.group(3), 16), int(m.group(4), 16)
        # The guest replays dmesg after the open: same timestamp, BDF, id and value.
        rec = (m.group(1), m.group(2), k, v)
        if rec in seen:
            continue
        seen.add(rec)
        if k == 0x47530001:  # stages repeat legitimately; keep them in order
            order.append(v)
        if k == 0x47530005:  # unload status, then teardown verdict (dead000x)
            unload.append(v)
        notes.setdefault(k, v)
    print("stages:", order)
    print("unload+halt status / teardown verdict notes (0x47530005, 0 = unload RPC ok AND halted):",
          " ".join(f"0x{v:08x}" for v in unload))
    for k, label in [(0x47530002, "fw family"), (0x47530003, "fw image byte count (or -errno)"),
                     (0x47530023, "guest-info version (major<<8|minor)"),
                     (0x47530020, "static info: FB MiB"),
                     (0x47530021, "static info: hInternalClient"),
                     (0x47530022, "POST-INIT FAILURE status (primary boot error)"),
                     (0x47530006, "unload state (b0 halted, b1 suspended)"),
                     (0x47530004, "other GSP events seen during the INIT_DONE wait (count)")]:
        if k in notes:
            print(f"{label}: 0x{notes[k]:08x}")
    if 0x47530007 in notes:
        v = notes[0x47530007]
        phases = {0: "entry (bootstrap/claim/recovery latch/firmware)", 1: "admission", 2: "prepare (alloc/staging)", 3: "pre-boot checks",
                  4: "bus master", 5: "boot (FSP/COT .. unload)", 6: "teardown"}
        print("boot exit (0x47530007):", "success" if v == 0 else
              f"phase {v >> 16} {phases.get(v >> 16, '?')}, errno -{v & 0xffff}")
    else:
        print("boot exit (0x47530007): missing (the boot never returned, or an older module)")
    fl = [notes.get(0x47530008 + i) for i in range(4)]
    if any(v is not None for v in fl):
        f = lambda v: "missing" if v is None else f"0x{v:08x}"
        print(f"FB hub sysmem flush: at admission LO {f(fl[0])} HI {f(fl[1])} (must be 0/0); "
              f"programmed readback LO {f(fl[2])} HI {f(fl[3])}")
    verdicts = {0xdead0001: "parked: COT sent, HALTED not seen", 0xdead0002: "clock-boost disable failed",
                0xdead0003: "buffer release failed (parked)", 0xdead0004: "bus-master clear failed",
                0xdead0005: "clock-boost disable skipped: register lock unavailable",
                0xdead0006: "sysmem-flush registers not restored (parked)",
                0xdead0007: "transactions still pending after bus-master clear (parked)"}
    for v in unload:
        if v in verdicts:
            print(f"  0x{v:08x}: {verdicts[v]}")
    snap = [notes.get(0x47530030 + i) for i in range(len(SNAPSHOT))]
    if snap[0] is not None:
        print("-- R595 failure snapshot --")
        for name, v in zip(SNAPSHOT, snap):
            if v is None:
                continue
            extra = ""
            if v == 0xfffffffe and name in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL"):
                extra = "not read (GSP target mask still held by FSP)"
            elif name == "step":
                extra = STEPS.get(v, "?")
            elif name in ("rpc.function",) or name.startswith("rx_hist"):
                extra = FUNCS.get(v, "")
            elif name == "last_rx_reject" and v:
                extra = f"{REJECT.get(v >> 24, '?')}, elemCount {(v >> 16) & 0xff}, seq {v & 0xffff}"
            elif name == "fsp.nvdm_type" and v == 0xff:
                extra = "response unavailable (none received, or unparsable)"
            elif name == "load_exec" and v:
                extra = f"{v >> 16} request(s), last {FUNCS.get(v & 0xffff, hex(v & 0xffff))}"
            print(f"  {name:22} 0x{v:08x} {extra}")
    ev = [notes.get(0x47530050 + i) for i in range(40)]
    if any(w is not None for w in ev):
        print("-- boot events --")
        fmt = lambda w: "missing" if w is None else str(w)
        print(f"  load_exec 0x{ev[0] or 0:08x}, OS_ERROR_LOG count {fmt(ev[1])}, "
              f"exceptType/Xid {fmt(ev[2])}, prev Xid {fmt(ev[3])}")
        text = b""
        complete = True
        for w in ev[4:20]:
            if w is None:
                complete = False
                break
            text += w.to_bytes(4, "little")
        text = text.split(b"\0")[0]
        tail = "" if complete else " [incomplete: words missing]"
        print(f"  first error text: {text.decode(errors='replace')!r}{tail}")
        hs = ev[20:40]
        if any(hs):
            names = ["imemPhysAddr.lo", "imemPhysAddr.hi", "dmemPhysAddr.lo", "dmemPhysAddr.hi",
                     "reserved64", "reserved64", "reserved64", "reserved64", "ucodeImemVA",
                     "ucodeImemPA", "ucodeImemSize", "ucodeDmemVA", "ucodeDmemPA",
                     "ucodeDmemSize", "hsSigDmemAddr", "engineIdMask", "ucodeId",
                     "reserved32", "reserved32", "reserved32"]
            print("  first GSP_LOAD_EXEC_HS_BINARY params:")
            for n, w in zip(names, hs):
                print(f"    {n:16} {'missing' if w is None else f'0x{w:08x}'}")
    diag = [notes.get(0x47530010 + i) for i in range(8)]
    if diag[0] is not None:
        names = ["stage", "status", "FSP_BOOT_SCRATCH", "GSP_FMC_ERROR", "MAILBOX0", "MAILBOX1",
                 "HWCFG2", "RISCV_CPUCTL"]
        print("-- GB20x FSP diag --")
        for n, d in zip(names, diag):
            if d is None:
                print(f"  {n:16} missing")
            elif d == 0xfffffffe and (n in ("MAILBOX0", "MAILBOX1", "RISCV_CPUCTL")
                                      or diag[0] == 1):  # SigningMaterial: nothing captured
                print(f"  {n:16} not read" + (" (GSP target mask still held by FSP)"
                                               if diag[0] != 1 else " (refused before GPU access)"))
            else:
                print(f"  {n:16} 0x{d:08x}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
