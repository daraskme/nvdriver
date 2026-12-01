#!/usr/bin/env python3
"""Compiler-exact GSP layout oracle: 580.178.04 vs 595.99.02.

Measures every top-level member offset and the size of the GSP structures that cross the
CPU-RM/GSP-RM boundary at boot, using two checkouts of NVIDIA/open-gpu-kernel-modules:

    GspSystemInfo                 GSP_SET_SYSTEM_INFO payload
    GspStaticConfigInfo           GET_GSP_STATIC_INFO reply
    MESSAGE_QUEUE_INIT_ARGUMENTS  libos init args (inside GSP_ARGUMENTS_CACHED)
    GSP_ARGUMENTS_CACHED          libos init args

    OPEN_GPU_580=/path/ogkm-580.178.04 OPEN_GPU_595=/path/ogkm-595.99.02 \
        python3 tools/oracle_gsp_595.py [--json out.json]

Each checkout is a shallow clone of the matching tag, e.g.
    git clone --depth 1 --branch 595.99.02 https://github.com/NVIDIA/open-gpu-kernel-modules

Member lists come from the preprocessed header (so `#if` blocks and comments are already
resolved), and any declaration the parser cannot classify is an error, not a silent skip.

Invariants checked (exit status 0 only if all hold):
  1. each checkout's version.mk reports the version it is labelled with;
  2. both probes compile and every parsed member is accepted by offsetof();
  3. 580 sizeof(GspSystemInfo) equals GSP_SET_SYSTEM_INFO_BYTES in src/nvidia/src/gpu/gsp_rpc.rs.
"""
import json
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
RUST_GSP_RPC = os.path.join(HERE, "..", "src", "nvidia", "src", "gpu", "gsp_rpc.rs")

STRUCTS = (
    "GspSystemInfo",
    "GspStaticConfigInfo",
    "MESSAGE_QUEUE_INIT_ARGUMENTS",
    "GSP_ARGUMENTS_CACHED",
)
INCLUDES = ("gpu/gsp/gsp_static_config.h", "gpu/gsp/gsp_init_args.h")

SHIM = """
#define PORT_MODULE_core 1
#define PORT_MODULE_example 0
#define PORT_MODULE_atomic 1
#define PORT_MODULE_debug 1
#define PORT_MODULE_util 1
#define PORT_MODULE_memory 1
#define PORT_MODULE_sync 1
#define PORT_MODULE_safe 1
#define PORT_MODULE_mmio 0
#define PORT_MODULE_thread 1
#define PORT_MODULE_time 0
#define PORT_MODULE_crypto 0
#define PORT_MODULE_string 1
#define PORT_MODULE_cpu 0
#define PORT_IS_KERNEL_BUILD 1
#define PORT_IS_CHECKED_BUILD 0
#define PORT_BREAKPOINT_CHECKED()
#define PORT_COVERAGE_PUSH_OFF()
#define PORT_COVERAGE_POP()
#define PORT_BREAKPOINT()
"""

DECLARATOR = re.compile(r"^\**\s*([A-Za-z_]\w*)\s*(\[[^\]]*\]\s*)*$")


def rust_set_system_info_bytes():
    src = open(RUST_GSP_RPC, encoding="utf-8").read()
    m = re.search(r"pub const GSP_SET_SYSTEM_INFO_BYTES:\s*usize\s*=\s*(0x[0-9a-fA-F_]+|\d+)\s*;", src)
    if not m:
        sys.exit(f"GSP_SET_SYSTEM_INFO_BYTES not found in {RUST_GSP_RPC}")
    return int(m.group(1).replace("_", ""), 0)


def checkout_version(checkout):
    text = open(os.path.join(checkout, "version.mk"), encoding="utf-8").read()
    m = re.search(r"^NVIDIA_VERSION\s*=\s*(\S+)", text, re.M)
    return m.group(1) if m else None


def top_level_members(pp, name):
    """Member names of the struct whose typedef ends in `} name;` in preprocessed text."""
    m = re.search(r"\}\s*" + re.escape(name) + r"\s*;", pp)
    if not m:
        raise ValueError(f"{name}: typedef not found")
    end, depth, i = m.start(), 0, m.start()
    while i >= 0:
        c = pp[i]
        if c == "}":
            depth += 1
        elif c == "{":
            depth -= 1
            if depth == 0:
                break
        i -= 1
    body = pp[i + 1 : end]
    flat, depth = [], 0
    for ch in body:
        if ch == "{":
            depth += 1
            flat.append(" ")
        elif ch == "}":
            depth -= 1
        elif depth == 0:
            flat.append(ch)
    members = []
    for decl in "".join(flat).split(";"):
        decl = " ".join(decl.split())
        if not decl:
            continue
        if ":" in decl:
            raise ValueError(f"{name}: bitfield not supported: {decl!r}")
        if re.search(r"\(\s*\*", decl):
            raise ValueError(f"{name}: function-pointer member not supported: {decl!r}")
        parts = [p.strip() for p in decl.split(",")]
        # First part is "<type> <declarator>", later parts are bare declarators.
        head = parts[0]
        hm = re.search(r"(\**\s*[A-Za-z_]\w*\s*(\[[^\]]*\]\s*)*)$", head)
        if not hm or hm.start() == 0:
            raise ValueError(f"{name}: cannot parse declaration {decl!r}")
        decls = [hm.group(1)] + parts[1:]
        for d in decls:
            dm = DECLARATOR.match(d.strip())
            if not dm:
                raise ValueError(f"{name}: cannot parse declarator {d!r} in {decl!r}")
            if dm.group(1) in members:
                raise ValueError(f"{name}: duplicate member {dm.group(1)!r}")
            members.append(dm.group(1))
    return members


def include_dirs(root):
    dirs = set()
    for sub in (
        "common",
        "nvidia/inc",
        "nvidia/interface",
        "nvidia/generated",
        "nvidia/arch/nvalloc/common/inc",
        "nvidia/arch/nvalloc/unix/include",
    ):
        for d, _, files in os.walk(os.path.join(root, sub)):
            if any(f.endswith(".h") for f in files) and not re.search(r"/os/|tegra|uproc", d):
                dirs.add(d)
    first = [os.path.join(root, p) for p in ("nvidia/inc/libraries", "nvidia/inc/kernel", "nvidia/inc")]
    return first + sorted(dirs)


def run_probe(checkout, workdir, tag):
    root = os.path.join(checkout, "src")
    shim = os.path.join(workdir, "shim.h")
    with open(shim, "w") as f:
        f.write(SHIM)
    cflags = ["-w", "-std=gnu11", "-include", shim, "-DNVRM", "-DNVCPU_X86_64", "-DNV_UNIX", "-D_LANGUAGE_C"]
    cflags += ["-I" + d for d in include_dirs(root)]
    head = ['#include "nvport/nvport.h"', "#include <stdio.h>", "#include <stddef.h>"]
    head += [f'#include "{h}"' for h in INCLUDES]

    tu = os.path.join(workdir, f"pp_{tag}.c")
    with open(tu, "w") as f:
        f.write("\n".join(head) + "\n")
    pp = subprocess.run(["gcc", "-E", "-P", *cflags, tu], capture_output=True, text=True)
    if pp.returncode != 0:
        sys.exit(f"preprocess failed for {tag}:\n{pp.stderr[-4000:]}")

    lines = head + ["int main(void) {", 'printf("{\\n");']
    for s in STRUCTS:
        try:
            members = top_level_members(pp.stdout, s)
        except ValueError as e:
            sys.exit(f"{tag}: {e}")
        lines.append(f'printf(" \\"sizeof.{s}\\": %zu,\\n", sizeof({s}));')
        for m in members:
            lines.append(f'printf(" \\"{s}.{m}\\": %zu,\\n", offsetof({s}, {m}));')
    lines += ['printf(" \\"_end\\": 0\\n}\\n");', "return 0; }"]

    c_path = os.path.join(workdir, f"probe_{tag}.c")
    exe = os.path.join(workdir, f"probe_{tag}")
    with open(c_path, "w") as f:
        f.write("\n".join(lines) + "\n")
    r = subprocess.run(["gcc", *cflags, "-o", exe, c_path], capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"probe build failed for {tag}:\n{r.stderr[-4000:]}")
    out = json.loads(subprocess.run([exe], capture_output=True, text=True, check=True).stdout)
    out.pop("_end")
    return out


def main():
    roots = {"580.178.04": os.environ.get("OPEN_GPU_580"), "595.99.02": os.environ.get("OPEN_GPU_595")}
    missing = [k for k, v in roots.items() if not v or not os.path.isdir(v)]
    if missing:
        sys.exit("set OPEN_GPU_580 and OPEN_GPU_595 to open-gpu-kernel-modules checkouts (missing: %s)" % ", ".join(missing))

    checks = {}
    for tag, path in roots.items():
        found = checkout_version(path)
        checks[f"version.mk of OPEN_GPU_{tag.split('.')[0]} is {tag} (found {found})"] = found == tag
    if not all(checks.values()):
        for k, v in checks.items():
            print("PASS" if v else "FAIL", k)
        return 1

    with tempfile.TemporaryDirectory() as wd:
        res = {tag: run_probe(path, wd, tag) for tag, path in roots.items()}
    checks["both probes compiled; every parsed member accepted by offsetof()"] = True

    a, b = res["580.178.04"], res["595.99.02"]
    keys = list(a) + [k for k in b if k not in a]
    print(f"{'member':62} {'580.178.04':>11} {'595.99.02':>11}")
    for k in keys:
        va = f"{a[k]:#x}" if k in a else "--"
        vb = f"{b[k]:#x}" if k in b else "--"
        print(f"{k:62} {va:>11} {vb:>11}{'' if va == vb else '  *'}")

    rust = rust_set_system_info_bytes()
    checks[f"580 sizeof(GspSystemInfo)={a['sizeof.GspSystemInfo']:#x} == gsp_rpc.rs GSP_SET_SYSTEM_INFO_BYTES={rust:#x}"] = (
        a["sizeof.GspSystemInfo"] == rust
    )

    if "--json" in sys.argv:
        with open(sys.argv[sys.argv.index("--json") + 1], "w") as f:
            json.dump(res, f, indent=1)
    print()
    for k, v in checks.items():
        print("PASS" if v else "FAIL", k)
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
