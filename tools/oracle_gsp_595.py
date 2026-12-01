#!/usr/bin/env python3
"""Compiler-exact GSP layout oracle: 580.178.04 vs 595.99.02.

Measures every top-level member offset and the size of the GSP structures that cross the
CPU-RM/GSP-RM boundary at boot, using two checkouts of NVIDIA/open-gpu-kernel-modules:

    GspSystemInfo                 GSP_SET_SYSTEM_INFO payload
    GspStaticConfigInfo           GET_GSP_STATIC_INFO reply
    MESSAGE_QUEUE_INIT_ARGUMENTS  libos init args (inside GSP_ARGUMENTS_CACHED)
    GSP_ARGUMENTS_CACHED          libos init args

    OPEN_GPU_580=/path/ogkm-580.178.04 OPEN_GPU_595=/path/ogkm-595.99.02 \
        python3 tools/oracle_gsp_595.py [--json out.json] [--golden-manifest]
            [--golden-write F | --golden-check F]

Each checkout is a shallow clone of the matching tag, e.g.
    git clone --depth 1 --branch 595.99.02 https://github.com/NVIDIA/open-gpu-kernel-modules

Member lists come from the preprocessed header (so `#if` blocks and comments are already
resolved), and any declaration the parser cannot classify is an error, not a silent skip.

Invariants checked (exit status 0 only if all hold):
  1. each checkout's version.mk reports the version it is labelled with;
  2. both probes compile and every parsed member is accepted by offsetof();
  3. 580 sizeof(GspSystemInfo), offsetof(acpiMethodData) and sizeof(ACPI_METHOD_DATA) equal
     GSP_SET_SYSTEM_INFO_BYTES / GSP_SYSTEM_INFO_ACPI_OFFSET / GSP_SYSTEM_INFO_ACPI_BYTES in
     src/nvidia/src/gpu/gsp_rpc.rs;
  4. the golden images have GOLDEN_IMAGES x sizeof(GspSystemInfo) bytes and every scalar-leaf
     byte (acpiMethodData excluded) has a unique pattern tuple across the pattern images;
  5. with --golden-check F: F equals the golden images rebuilt from the 580 header (the fixture
     behind gsp_rpc.rs's byte-exact encoder test; see GOLDEN_* below).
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
    "ACPI_METHOD_DATA",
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


def rust_const(name):
    src = open(RUST_GSP_RPC, encoding="utf-8").read()
    m = re.search(r"pub const " + name + r":\s*usize\s*=\s*(0x[0-9a-fA-F_]+|\d+)\s*;", src)
    if not m:
        sys.exit(f"{name} not found in {RUST_GSP_RPC}")
    return int(m.group(1).replace("_", ""), 0)


def checkout_version(checkout):
    text = open(os.path.join(checkout, "version.mk"), encoding="utf-8").read()
    m = re.search(r"^NVIDIA_VERSION\s*=\s*(\S+)", text, re.M)
    return m.group(1) if m else None


def top_level_members(pp, name):
    """Member names of the struct whose typedef ends in `} name;` in preprocessed text."""
    return [n for _, n, _ in top_level_decls(pp, name)]


def top_level_decls(pp, name):
    """(type, member, is_array) for each top-level member of typedef `name`."""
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
        base_type = head[: hm.start()].strip()
        decls = [hm.group(1)] + parts[1:]
        for d in decls:
            dm = DECLARATOR.match(d.strip())
            if not dm:
                raise ValueError(f"{name}: cannot parse declarator {d!r} in {decl!r}")
            if dm.group(1) in [n for _, n, _ in members]:
                raise ValueError(f"{name}: duplicate member {dm.group(1)!r}")
            is_ptr = d.strip().startswith("*")
            members.append((base_type + (" *" if is_ptr else ""), dm.group(1), dm.group(2) is not None))
    return members


# ---------------------------------------------------------------------------------------------
# Golden byte images of GspSystemInfo (580.178.04) for gsp_rpc.rs's GspSetSystemInfo encoder.
#
# Leaves are the scalar members in declaration order, with BUSINFO / GSP_VF_INFO /
# GSP_PCIE_CONFIG_REG flattened in place. ACPI_METHOD_DATA is not a leaf; the encoder passes it
# through as raw bytes. Leaf j gets, in pattern p (0..GOLDEN_PATTERNS-1):
#   NvBool : (j >> p) & 1                          (0 < j < 2**GOLDEN_PATTERNS)
#   other  : byte k = golden_byte(j, k, p)         (always >= 2)
# golden_byte gives p=0 -> 2+j and p=1 -> 2+k, so every data byte has a unique tuple across the
# images. Bool tuples hold only 0/1 and are unique by construction. Padding stays zero.
# `check_golden_tuples` verifies both properties on the generated images.
#
# A final ACPI image follows the GOLDEN_PATTERNS images: scalar leaves as in pattern 0, and
# acpiMethodData filled with acpi byte i = 1 (bValid) for i = 0, else ((i*7 + 3) % 251) + 1.
#
# The golden file is the GOLDEN_PATTERNS + 1 images concatenated. The Rust test
# (gsp_rpc.rs `gsp_set_system_info_matches_580_header_golden`) rebuilds the same values.
GOLDEN_PATTERNS = 7
GOLDEN_IMAGES = GOLDEN_PATTERNS + 1
GOLDEN_STRUCT = "GspSystemInfo"
GOLDEN_FLATTEN = ("BUSINFO", "GSP_VF_INFO", "GSP_PCIE_CONFIG_REG")
GOLDEN_RAW = "ACPI_METHOD_DATA"
GOLDEN_SCALARS = ("NvBool", "NvU8", "NvU16", "NvU32", "NvU64")


def golden_leaves(pp):
    leaves = []

    def walk(struct, prefix):
        for ty, name, is_array in top_level_decls(pp, struct):
            path = prefix + name
            if ty == GOLDEN_RAW:
                continue
            if is_array:
                raise ValueError(f"golden: array member {path} not supported")
            if ty in GOLDEN_FLATTEN:
                walk(ty, path + ".")
            elif ty in GOLDEN_SCALARS:
                leaves.append((path, ty == "NvBool"))
            else:
                raise ValueError(f"golden: unhandled member type {ty!r} for {path}")

    walk(GOLDEN_STRUCT, "")
    if len(leaves) >= 250:
        raise ValueError("golden: too many leaves for golden_byte's 2+j encoding")
    for j, (path, is_bool) in enumerate(leaves):
        if is_bool and not 0 < j < 2**GOLDEN_PATTERNS:
            raise ValueError(f"golden: bool leaf {path} index {j} has no unique non-zero pattern")
    return leaves


def golden_source(head, leaves, raw_member):
    byte = "(p == 0 ? 2 + {j} : p == 1 ? 2 + k : 2 + (({j} * 13 + k * 5 + p * 29) % 250))"
    lines = head + ["int main(void) {", f"static {GOLDEN_STRUCT} s;", "int p, q, k;",
                    f"for (q = 0; q < {GOLDEN_IMAGES}; q++) {{",
                    f"p = q < {GOLDEN_PATTERNS} ? q : 0;",
                    "__builtin_memset(&s, 0, sizeof s);"]
    for j, (path, is_bool) in enumerate(leaves):
        if is_bool:
            lines.append(f"s.{path} = ({j} >> p) & 1;")
        else:
            lines.append(f"{{ unsigned char b[sizeof(s.{path})]; for (k = 0; k < (int)sizeof b; k++) "
                         f"b[k] = (unsigned char){byte.format(j=j)}; "
                         f"__builtin_memcpy(&s.{path}, b, sizeof b); }}")
    lines += [f"if (q == {GOLDEN_PATTERNS}) {{",
              f"unsigned char b[sizeof(s.{raw_member})];",
              "for (k = 0; k < (int)sizeof b; k++) b[k] = (unsigned char)(k == 0 ? 1 : ((k * 7 + 3) % 251) + 1);",
              f"__builtin_memcpy(&s.{raw_member}, b, sizeof b);",
              "}",
              "fwrite(&s, 1, sizeof s, stdout);", "}", "return 0; }"]
    return "\n".join(lines) + "\n"


def check_golden_tuples(golden, size):
    """Every non-zero byte offset of the scalar-leaf images (the first GOLDEN_PATTERNS images,
    where acpiMethodData is zero) has a distinct tuple across those images."""
    seen = {}
    for off in range(size):
        t = tuple(golden[p * size + off] for p in range(GOLDEN_PATTERNS))
        if not any(t):
            continue
        if t in seen:
            return f"offsets {seen[t]:#x} and {off:#x} share the pattern tuple {t}"
        seen[t] = off
    return None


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
    if tag != "580.178.04":
        return out, None, None

    try:
        leaves = golden_leaves(pp.stdout)
    except ValueError as e:
        sys.exit(f"{tag}: {e}")
    g_path = os.path.join(workdir, "golden.c")
    g_exe = os.path.join(workdir, "golden")
    raw_member = next(n for t, n, _ in top_level_decls(pp.stdout, GOLDEN_STRUCT) if t == GOLDEN_RAW)
    with open(g_path, "w") as f:
        f.write(golden_source(head, leaves, raw_member))
    r = subprocess.run(["gcc", *cflags, "-o", g_exe, g_path], capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"golden build failed:\n{r.stderr[-4000:]}")
    golden = subprocess.run([g_exe], capture_output=True, check=True).stdout
    return out, golden, leaves


def main():
    roots = {"580.178.04": os.environ.get("OPEN_GPU_580"), "595.99.02": os.environ.get("OPEN_GPU_595")}
    missing = [k for k, v in roots.items() if not v or not os.path.isdir(v)]
    if missing:
        sys.exit("set OPEN_GPU_580 and OPEN_GPU_595 to open-gpu-kernel-modules checkouts (missing: %s)" % ", ".join(missing))

    if "--golden-write" in sys.argv and "--golden-check" in sys.argv:
        sys.exit("--golden-write and --golden-check are mutually exclusive")
    outs = [os.path.realpath(sys.argv[sys.argv.index(f) + 1])
            for f in ("--json", "--golden-write", "--golden-check") if f in sys.argv]
    if len(outs) != len(set(outs)):
        sys.exit("--json must not name the same file as the golden")
    checks = {}
    for tag, path in roots.items():
        found = checkout_version(path)
        checks[f"version.mk of OPEN_GPU_{tag.split('.')[0]} is {tag} (found {found})"] = found == tag
    if not all(checks.values()):
        for k, v in checks.items():
            print("PASS" if v else "FAIL", k)
        return 1

    with tempfile.TemporaryDirectory() as wd:
        res, golden, leaves = {}, None, None
        for tag, path in roots.items():
            res[tag], g, lv = run_probe(path, wd, tag)
            if g is not None:
                golden, leaves = g, lv
    checks["both probes compiled; every parsed member accepted by offsetof()"] = True
    size = res["580.178.04"]["sizeof.GspSystemInfo"]
    checks[f"golden is {GOLDEN_IMAGES} x sizeof(GspSystemInfo)"] = len(golden) == GOLDEN_IMAGES * size
    clash = check_golden_tuples(golden, size)
    checks["golden: every scalar-leaf byte (acpiMethodData excluded) has a unique pattern tuple" + (f" ({clash})" if clash else "")] = clash is None

    a, b = res["580.178.04"], res["595.99.02"]
    keys = list(a) + [k for k in b if k not in a]
    print(f"{'member':62} {'580.178.04':>11} {'595.99.02':>11}")
    for k in keys:
        va = f"{a[k]:#x}" if k in a else "--"
        vb = f"{b[k]:#x}" if k in b else "--"
        print(f"{k:62} {va:>11} {vb:>11}{'' if va == vb else '  *'}")

    for label, rust_name, c_val in (
        ("sizeof(GspSystemInfo)", "GSP_SET_SYSTEM_INFO_BYTES", a["sizeof.GspSystemInfo"]),
        ("offsetof(GspSystemInfo, acpiMethodData)", "GSP_SYSTEM_INFO_ACPI_OFFSET", a["GspSystemInfo.acpiMethodData"]),
        ("sizeof(ACPI_METHOD_DATA)", "GSP_SYSTEM_INFO_ACPI_BYTES", a["sizeof.ACPI_METHOD_DATA"]),
    ):
        rust = rust_const(rust_name)
        checks[f"580 {label}={c_val:#x} == gsp_rpc.rs {rust_name}={rust:#x}"] = c_val == rust

    if "--golden-manifest" in sys.argv:
        print("\nleaf  member  (NvBool marked *)")
        for j, (path, is_bool) in enumerate(leaves):
            print(f"{j:4}  {path}{' *' if is_bool else ''}")
    if "--golden-write" in sys.argv:
        with open(sys.argv[sys.argv.index("--golden-write") + 1], "wb") as f:
            f.write(golden)
    if "--golden-check" in sys.argv:
        path = sys.argv[sys.argv.index("--golden-check") + 1]
        with open(path, "rb") as f:
            committed = f.read()
        checks[f"committed golden {os.path.basename(path)} matches the 580 header"] = committed == golden
    if "--json" in sys.argv:
        with open(sys.argv[sys.argv.index("--json") + 1], "w") as f:
            json.dump(res, f, indent=1)
    print()
    for k, v in checks.items():
        print("PASS" if v else "FAIL", k)
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
