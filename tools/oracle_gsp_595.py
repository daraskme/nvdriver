#!/usr/bin/env python3
"""Compiler-exact GSP layout oracle: 580.178.04 vs 595.99.02.

Measures every top-level member offset and the size of the GSP structures that cross the
CPU-RM/GSP-RM boundary at boot, using two checkouts of NVIDIA/open-gpu-kernel-modules:

    GspSystemInfo                 GSP_SET_SYSTEM_INFO payload
    GspStaticConfigInfo           GET_GSP_STATIC_INFO reply
    MESSAGE_QUEUE_INIT_ARGUMENTS  libos init args (inside GSP_ARGUMENTS_CACHED)
    GSP_ARGUMENTS_CACHED          libos init args
    GSP_MSG_QUEUE_ELEMENT         legacy (580/595) message-queue element header
    ACPI_METHOD_DATA              raw blob inside GspSystemInfo
    NVOS46_PARAMETERS             NV_ESC_RM_MAP_MEMORY_DMA ioctl argument
    NVOS46_PARAMETERS_v03_00/_v2C_05  MAP_MEMORY_DMA RPC payload (580 / 595)

    OPEN_GPU_580=/path/ogkm-580.178.04 OPEN_GPU_595=/path/ogkm-595.99.02 \
        python3 tools/oracle_gsp_595.py [--json out.json] [--golden-manifest]
            [--golden-write DIR | --golden-check DIR]

Each checkout is a shallow clone of the matching tag, e.g.
    git clone --depth 1 --branch 595.99.02 https://github.com/NVIDIA/open-gpu-kernel-modules

Member lists come from the preprocessed header (so `#if` blocks and comments are already
resolved), and any declaration the parser cannot classify is an error, not a silent skip.

Invariants checked (exit status 0 only if all hold):
  1. each checkout's version.mk reports the version it is labelled with;
  2. both probes compile and every parsed member is accepted by offsetof();
  3. every layout constant in src/nvidia/src/gpu/gsp_rpc.rs listed in RUST_LAYOUT_CHECKS equals
     the value measured from the matching header;
  4. every golden has the expected number of images and every scalar-leaf byte has a unique
     pattern tuple across the pattern images;
  5. with --golden-check DIR: each fixture in DIR equals the golden rebuilt from the header
     (the fixtures behind gsp_rpc.rs's byte-exact encoder tests; see GOLDEN_* below).
"""
import json
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
RUST_GPU_DIR = os.path.join(HERE, "..", "src", "nvidia", "src", "gpu")
RUST_GSP_RPC = os.path.join(RUST_GPU_DIR, "gsp_rpc.rs")
# Files whose `pub const NAME: usize = ...;` constants RUST_LAYOUT_CHECKS may name.
RUST_CONST_FILES = ("gsp_rpc.rs", "gsp_msgq.rs", "gsp_libos.rs")

TAGS = ("580.178.04", "595.99.02")

STRUCTS = (
    "ACPI_METHOD_DATA",
    "GspSystemInfo",
    "GspStaticConfigInfo",
    "MESSAGE_QUEUE_INIT_ARGUMENTS",
    "GSP_ARGUMENTS_CACHED",
    "GSP_MSG_QUEUE_ELEMENT",
    "NVOS46_PARAMETERS",
    "NVOS46_PARAMETERS_v03_00",
    "NVOS46_PARAMETERS_v2C_05",
    "LibosMemoryRegionInitArgument",
    "msgqTxHeader",
    "msgqRxHeader",
    "rpc_set_guest_system_info_v03_00",
    "rpc_set_guest_system_info_ext_v25_1B",
)
# Structures that exist only in some releases (skipped, not an error, where absent).
OPTIONAL_STRUCTS = ("NVOS46_PARAMETERS_v2C_05",)
# Include prelude for the probes; the RPC header part mirrors message_queue_cpu.c.
INCLUDE_LINES = (
    '#include "gpu/gsp/gsp_static_config.h"',
    '#include "gpu/gsp/gsp_init_args.h"',
    '#include "vgpu/rpc_headers.h"',
    "#define RPC_STRUCTURES",
    "#define RPC_GENERIC_UNION",
    '#include "g_rpc-structures.h"',
    "#undef RPC_STRUCTURES",
    "#undef RPC_GENERIC_UNION",
    "#define RPC_MESSAGE_STRUCTURES",
    "#define RPC_MESSAGE_GENERIC_UNION",
    '#include "g_rpc-message-header.h"',
    "#undef RPC_MESSAGE_STRUCTURES",
    "#undef RPC_MESSAGE_GENERIC_UNION",
    '#include "gpu/gsp/message_queue.h"',
    '#include "gpu/gsp/message_queue_priv.h"',
    '#include "msgq/msgq_priv.h"',
    '#include "libos_init_args.h"',
)

# (gsp_rpc.rs constant, release tag, measured key). Tags are matched by prefix: "580"/"595".
RUST_LAYOUT_CHECKS = (
    ("GSP_SET_SYSTEM_INFO_BYTES", "580", "sizeof.GspSystemInfo"),
    ("GSP_SET_SYSTEM_INFO_BYTES_595", "595", "sizeof.GspSystemInfo"),
    ("GSP_SYSTEM_INFO_ACPI_OFFSET", "580", "GspSystemInfo.acpiMethodData"),
    ("GSP_SYSTEM_INFO_ACPI_OFFSET", "595", "GspSystemInfo.acpiMethodData"),
    ("GSP_SYSTEM_INFO_ACPI_BYTES", "580", "sizeof.ACPI_METHOD_DATA"),
    ("GSP_SYSTEM_INFO_ACPI_BYTES", "595", "sizeof.ACPI_METHOD_DATA"),
    ("MSG_ELEM_HEADER_BYTES", "580", "GSP_MSG_QUEUE_ELEMENT.rpc"),
    ("MSG_ELEM_HEADER_BYTES", "595", "GSP_MSG_QUEUE_ELEMENT.rpc"),
    ("GSP_ARGUMENTS_CACHED_BYTES_580", "580", "sizeof.GSP_ARGUMENTS_CACHED"),
    ("GSP_ARGUMENTS_CACHED_BYTES_595", "595", "sizeof.GSP_ARGUMENTS_CACHED"),
    ("GSP_STATIC_INFO_BYTES_580", "580", "sizeof.GspStaticConfigInfo"),
    ("GSP_STATIC_INFO_BYTES_595", "595", "sizeof.GspStaticConfigInfo"),
    ("GSP_STATIC_INFO_H_INTERNAL_CLIENT_580", "580", "GspStaticConfigInfo.hInternalClient"),
    ("GSP_STATIC_INFO_H_INTERNAL_CLIENT_595", "595", "GspStaticConfigInfo.hInternalClient"),
    ("GSP_STATIC_INFO_H_INTERNAL_DEVICE_580", "580", "GspStaticConfigInfo.hInternalDevice"),
    ("GSP_STATIC_INFO_H_INTERNAL_DEVICE_595", "595", "GspStaticConfigInfo.hInternalDevice"),
    ("GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_580", "580", "GspStaticConfigInfo.hInternalSubdevice"),
    ("GSP_STATIC_INFO_H_INTERNAL_SUBDEVICE_595", "595", "GspStaticConfigInfo.hInternalSubdevice"),
    ("MAP_MEMORY_DMA_PAYLOAD_BYTES", "580", "sizeof.NVOS46_PARAMETERS_v03_00"),
    ("MAP_MEMORY_DMA_PAYLOAD_BYTES", "595", "sizeof.NVOS46_PARAMETERS_v2C_05"),
    ("MAP_MEMORY_DMA_V2C_05_KIND_OVERRIDE", "595", "NVOS46_PARAMETERS_v2C_05.kindOverride"),
    ("NVOS46_BYTES", "580", "sizeof.NVOS46_PARAMETERS"),
    ("NVOS46_BYTES", "595", "sizeof.NVOS46_PARAMETERS"),
    ("NVOS46_FLAGS2", "580", "NVOS46_PARAMETERS.flags2"),
    ("NVOS46_FLAGS2", "595", "NVOS46_PARAMETERS.flags2"),
    ("NVOS46_KIND_OVERRIDE", "580", "NVOS46_PARAMETERS.kindOverride"),
    ("NVOS46_KIND_OVERRIDE", "595", "NVOS46_PARAMETERS.kindOverride"),
    ("NVOS46_DMA_OFFSET", "580", "NVOS46_PARAMETERS.dmaOffset"),
    ("NVOS46_DMA_OFFSET", "595", "NVOS46_PARAMETERS.dmaOffset"),
    ("NVOS46_STATUS", "580", "NVOS46_PARAMETERS.status"),
    ("NVOS46_STATUS", "595", "NVOS46_PARAMETERS.status"),
    ("LIBOS_INIT_ARG_BYTES", "580", "sizeof.LibosMemoryRegionInitArgument"),
    ("LIBOS_INIT_ARG_BYTES", "595", "sizeof.LibosMemoryRegionInitArgument"),
    ("LIBOS_INIT_ARG_KIND", "595", "LibosMemoryRegionInitArgument.kind"),
    ("LIBOS_INIT_ARG_LOC", "595", "LibosMemoryRegionInitArgument.loc"),
    ("MSGQ_TX_HEADER_BYTES", "580", "sizeof.msgqTxHeader"),
    ("MSGQ_TX_HEADER_BYTES", "595", "sizeof.msgqTxHeader"),
    ("MSGQ_TX_WRITE_PTR_OFFSET", "595", "msgqTxHeader.writePtr"),
    ("MSGQ_RX_HEADER_BYTES", "595", "sizeof.msgqRxHeader"),
    ("SET_GUEST_SYSTEM_INFO_BYTES", "580", "sizeof.rpc_set_guest_system_info_v03_00"),
    ("SET_GUEST_SYSTEM_INFO_BYTES", "595", "sizeof.rpc_set_guest_system_info_v03_00"),
    ("SET_GUEST_SYSTEM_INFO_EXT_BYTES", "580", "sizeof.rpc_set_guest_system_info_ext_v25_1B"),
    ("SET_GUEST_SYSTEM_INFO_EXT_BYTES", "595", "sizeof.rpc_set_guest_system_info_ext_v25_1B"),
)

# VGX (vGPU/RPC) version each release negotiates (`vgpu_version.h`); it selects the RPC
# encoder versions in generated `g_rpc_private.h` via IsIPVersionInRange().
VGX_VERSION = {"580.178.04": 0x2B130000, "595.99.02": 0x2D030000}
# RPC HAL slots whose selected version differs between 580 and 595. Only MAP/UNMAP_MEMORY_DMA
# matter to a GSP client here: rpcRmApiControl/AllocObject/GetStaticData/CtrlGetNvlinkStatus
# are vGPU-guest paths (GSP clients use rpcRmApiControl_GSP / rpcRmApiAlloc_GSP).
EXPECTED_RPC_VERSION_DELTAS = {
    "rpcAllocObject": ("rpcAllocObject_v2B_04", "rpcAllocObject_v2C_01"),
    "rpcCtrlGetNvlinkStatus": ("rpcCtrlGetNvlinkStatus_v2B_11", "rpcCtrlGetNvlinkStatus_v2D_01"),
    "rpcGetStaticData": ("rpcGetStaticData_v27_01", "rpcGetStaticData_v2D_00"),
    "rpcMapMemoryDma": ("rpcMapMemoryDma_v03_00", "rpcMapMemoryDma_v2C_05"),
    "rpcRmApiControl": ("rpcRmApiControl_v2A_08", "rpcRmApiControl_v2C_06"),
    "rpcUnmapMemoryDma": ("rpcUnmapMemoryDma_v03_00", "rpcUnmapMemoryDma_v2C_05"),
}


def rpc_hal_selection(checkout, tag):
    """{HAL slot: selected function} for the release's own VGX version."""
    src = open(os.path.join(checkout, "src/nvidia/generated/g_rpc_private.h"), encoding="utf-8").read()
    ver, out = VGX_VERSION[tag], {}
    for lo, hi, slot, fn in re.findall(
        r"IsIPVersionInRange\(pRpc,\s*(0x[0-9A-Fa-f]+),\s*(0x[0-9A-Fa-f]+)\)\)\s*\n\s*pRpcHal->(\w+)\s*=\s*(\w+);", src
    ):
        if int(lo, 16) <= ver <= int(hi, 16):
            out[slot] = fn
    return out


def vgx_version(checkout):
    text = open(os.path.join(checkout, "src/nvidia/inc/kernel/vgpu/vgpu_version.h"), encoding="utf-8").read()
    major = int(re.search(r"#define VGX_MAJOR_VERSION_NUMBER\s+(0x[0-9A-Fa-f]+)", text).group(1), 16)
    minor = int(re.search(r"#define VGX_MINOR_VERSION_NUMBER\s+(0x[0-9A-Fa-f]+)", text).group(1), 16)
    return (major << 24) | (minor << 16)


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
ATTRIBUTE = re.compile(r"__attribute__\s*\(\((?:[^()]|\([^()]*\))*\)\)")


def rust_const(name):
    for f in RUST_CONST_FILES:
        src = open(os.path.join(RUST_GPU_DIR, f), encoding="utf-8").read()
        m = re.search(r"pub const " + name + r":\s*usize\s*=\s*(0x[0-9a-fA-F_]+|\d+)\s*;", src)
        if m:
            return int(m.group(1).replace("_", ""), 0)
    sys.exit(f"{name} not found in {', '.join(RUST_CONST_FILES)}")


def checkout_version(checkout):
    text = open(os.path.join(checkout, "version.mk"), encoding="utf-8").read()
    m = re.search(r"^NVIDIA_VERSION\s*=\s*(\S+)", text, re.M)
    return m.group(1) if m else None


def struct_body(pp, name):
    """Body text of the struct whose typedef ends in `} name;` in preprocessed text."""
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
    return pp[i + 1 : end]


def parse_members(body, name):
    """(type, member, is_array, inner_body) for each top-level member of a struct body.

    `inner_body` is the text of a struct defined inline (`struct { ... } member;`), else None.
    """
    body = ATTRIBUTE.sub(" ", body)
    flat, inner, depth, cur = [], [], 0, []
    for ch in body:
        if ch == "{":
            depth += 1
            if depth == 1:
                cur = []
                continue
        elif ch == "}":
            depth -= 1
            if depth == 0:
                inner.append("".join(cur))
                flat.append(f" @INNER{len(inner) - 1}@ ")
                continue
        if depth == 0:
            flat.append(ch)
        else:
            cur.append(ch)
    members = []
    for decl in "".join(flat).split(";"):
        decl = " ".join(decl.split())
        if not decl:
            continue
        inner_body = None
        im = re.search(r"@INNER(\d+)@", decl)
        if im:
            inner_body = inner[int(im.group(1))]
            decl = " ".join(decl.replace(im.group(0), " ").split())
        if ":" in decl:
            raise ValueError(f"{name}: bitfield not supported: {decl!r}")
        if re.search(r"\(\s*\*", decl) or "(" in re.sub(r"\[[^\]]*\]", "", decl):
            raise ValueError(f"{name}: function-pointer or unparsed member: {decl!r}")
        parts = [p.strip() for p in decl.split(",")]
        # First part is "<type> <declarator>", later parts are bare declarators.
        head = parts[0]
        hm = re.search(r"(\**\s*[A-Za-z_]\w*\s*(\[[^\]]*\]\s*)*)$", head)
        if not hm or hm.start() == 0:
            raise ValueError(f"{name}: cannot parse declaration {decl!r}")
        base_type = head[: hm.start()].strip()
        for d in [hm.group(1)] + parts[1:]:
            dm = DECLARATOR.match(d.strip())
            if not dm:
                raise ValueError(f"{name}: cannot parse declarator {d!r} in {decl!r}")
            if dm.group(1) in [n for _, n, _, _ in members]:
                raise ValueError(f"{name}: duplicate member {dm.group(1)!r}")
            is_ptr = d.strip().startswith("*")
            members.append((base_type + (" *" if is_ptr else ""), dm.group(1),
                            dm.group(2) is not None, inner_body))
    return members


def top_level_decls(pp, name):
    return parse_members(struct_body(pp, name), name)


def top_level_members(pp, name):
    return [n for _, n, _, _ in top_level_decls(pp, name)]


# ---------------------------------------------------------------------------------------------
# Golden byte images for gsp_rpc.rs's byte-exact encoder tests.
#
# For each GOLDEN_TARGETS struct and each release, leaves are the scalar members in declaration
# order, with GOLDEN_FLATTEN typedefs and inline anonymous structs flattened in place.
# ACPI_METHOD_DATA is not a leaf; the encoder passes it through as raw bytes. Leaf j gets, in
# pattern p (0..GOLDEN_PATTERNS-1):
#   NvBool : (j >> p) & 1                          (0 < j < 2**GOLDEN_PATTERNS)
#   other  : byte k = golden_byte(j, k, p)         (always >= 2)
# golden_byte gives p=0 -> 2+j and p=1 -> 2+k, so every data byte has a unique tuple across the
# images. Bool tuples hold only 0/1 and are unique by construction. Padding stays zero.
# `check_golden_tuples` verifies both properties on the generated images.
#
# A struct with a raw member gets one more image: scalar leaves as in pattern 0, and the raw
# member filled with byte i = 1 (bValid) for i = 0, else ((i*7 + 3) % 251) + 1.
#
# Each fixture is <stem>_<580|595>.golden: the images concatenated.
GOLDEN_PATTERNS = 7
GOLDEN_TARGETS = (
    ("GspSystemInfo", "gsp_system_info"),
    ("GSP_ARGUMENTS_CACHED", "gsp_arguments_cached"),
)
GOLDEN_FLATTEN = (
    "BUSINFO",
    "GSP_VF_INFO",
    "GSP_PCIE_CONFIG_REG",
    "MESSAGE_QUEUE_INIT_ARGUMENTS",
    "GSP_SR_INIT_ARGUMENTS",
)
GOLDEN_RAW = "ACPI_METHOD_DATA"
GOLDEN_SCALARS = ("NvBool", "NvU8", "NvU16", "NvU32", "NvU64", "NvLength")


def fixture_name(stem, tag):
    return f"{stem}_{tag.split('.')[0]}.golden"


def golden_leaves(pp, struct):
    leaves = []

    def walk(decls, prefix):
        for ty, name, is_array, inner in decls:
            path = prefix + name
            if ty == GOLDEN_RAW:
                continue
            if is_array:
                raise ValueError(f"golden: array member {path} not supported")
            if inner is not None:
                walk(parse_members(inner, path), path + ".")
            elif ty in GOLDEN_FLATTEN:
                walk(top_level_decls(pp, ty), path + ".")
            elif ty in GOLDEN_SCALARS:
                leaves.append((path, ty == "NvBool"))
            else:
                raise ValueError(f"golden: unhandled member type {ty!r} for {path}")

    walk(top_level_decls(pp, struct), "")
    if len(leaves) >= 250:
        raise ValueError("golden: too many leaves for golden_byte's 2+j encoding")
    for j, (path, is_bool) in enumerate(leaves):
        if is_bool and not 0 < j < 2**GOLDEN_PATTERNS:
            raise ValueError(f"golden: bool leaf {path} index {j} has no unique non-zero pattern")
    return leaves


def golden_source(head, struct, leaves, raw_member):
    images = GOLDEN_PATTERNS + (1 if raw_member else 0)
    byte = "(p == 0 ? 2 + {j} : p == 1 ? 2 + k : 2 + (({j} * 13 + k * 5 + p * 29) % 250))"
    lines = head + ["int main(void) {", f"static {struct} s;", "int p, q, k;",
                    f"for (q = 0; q < {images}; q++) {{",
                    f"p = q < {GOLDEN_PATTERNS} ? q : 0;",
                    "__builtin_memset(&s, 0, sizeof s);"]
    for j, (path, is_bool) in enumerate(leaves):
        if is_bool:
            lines.append(f"s.{path} = ({j} >> p) & 1;")
        else:
            lines.append(f"{{ unsigned char b[sizeof(s.{path})]; for (k = 0; k < (int)sizeof b; k++) "
                         f"b[k] = (unsigned char){byte.format(j=j)}; "
                         f"__builtin_memcpy(&s.{path}, b, sizeof b); }}")
    if raw_member:
        lines += [f"if (q == {GOLDEN_PATTERNS}) {{",
                  f"unsigned char b[sizeof(s.{raw_member})];",
                  "for (k = 0; k < (int)sizeof b; k++) b[k] = (unsigned char)(k == 0 ? 1 : ((k * 7 + 3) % 251) + 1);",
                  f"__builtin_memcpy(&s.{raw_member}, b, sizeof b);",
                  "}"]
    lines += ["fwrite(&s, 1, sizeof s, stdout);", "}", "return 0; }"]
    return "\n".join(lines) + "\n"


def check_golden_tuples(golden, size):
    """Every non-zero byte offset of the scalar-leaf images (the first GOLDEN_PATTERNS images,
    where any raw member is zero) has a distinct tuple across those images."""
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
    first = [os.path.join(root, p) for p in
             ("nvidia/inc/libraries", "nvidia/inc/kernel", "nvidia/inc", "common/shared/msgq/inc",
              "common/uproc/os/common/include")]
    return first + sorted(dirs)


def run_probe(checkout, workdir, tag):
    """Returns (offsets, {stem: (golden_bytes, leaves, size, images)})."""
    root = os.path.join(checkout, "src")
    shim = os.path.join(workdir, "shim.h")
    with open(shim, "w") as f:
        f.write(SHIM)
    cflags = ["-w", "-std=gnu11", "-include", shim, "-DNVRM", "-DNVCPU_X86_64", "-DNV_UNIX", "-D_LANGUAGE_C"]
    cflags += ["-I" + d for d in include_dirs(root)]
    head = ['#include "nvport/nvport.h"', "#include <stdio.h>", "#include <stddef.h>"]
    head += list(INCLUDE_LINES)

    tu = os.path.join(workdir, f"pp_{tag}.c")
    with open(tu, "w") as f:
        f.write("\n".join(head) + "\n")
    pp = subprocess.run(["gcc", "-E", "-P", *cflags, tu], capture_output=True, text=True)
    if pp.returncode != 0:
        sys.exit(f"preprocess failed for {tag}:\n{pp.stderr[-4000:]}")

    def build_and_run(name, source, text=True):
        c_path = os.path.join(workdir, f"{name}_{tag}.c")
        exe = os.path.join(workdir, f"{name}_{tag}")
        with open(c_path, "w") as f:
            f.write(source)
        r = subprocess.run(["gcc", *cflags, "-o", exe, c_path], capture_output=True, text=True)
        if r.returncode != 0:
            sys.exit(f"{name} build failed for {tag}:\n{r.stderr[-4000:]}")
        return subprocess.run([exe], capture_output=True, text=text, check=True).stdout

    lines = head + ["int main(void) {", 'printf("{\\n");']
    for s in STRUCTS:
        try:
            members = top_level_members(pp.stdout, s)
        except ValueError as e:
            if s in OPTIONAL_STRUCTS and str(e) == f"{s}: typedef not found":
                continue
            sys.exit(f"{tag}: {e}")
        lines.append(f'printf(" \\"sizeof.{s}\\": %zu,\\n", sizeof({s}));')
        for m in members:
            lines.append(f'printf(" \\"{s}.{m}\\": %zu,\\n", offsetof({s}, {m}));')
    lines += ['printf(" \\"_end\\": 0\\n}\\n");', "return 0; }"]
    out = json.loads(build_and_run("probe", "\n".join(lines) + "\n"))
    out.pop("_end")

    goldens = {}
    for struct, stem in GOLDEN_TARGETS:
        try:
            leaves = golden_leaves(pp.stdout, struct)
        except ValueError as e:
            sys.exit(f"{tag}: {struct}: {e}")
        raw = next((n for t, n, _, _ in top_level_decls(pp.stdout, struct) if t == GOLDEN_RAW), None)
        data = build_and_run(f"golden_{stem}", golden_source(head, struct, leaves, raw), text=False)
        images = GOLDEN_PATTERNS + (1 if raw else 0)
        goldens[stem] = (data, leaves, out[f"sizeof.{struct}"], images)
    return out, goldens


def main():
    roots = {tag: os.environ.get(f"OPEN_GPU_{tag.split('.')[0]}") for tag in TAGS}
    missing = [k for k, v in roots.items() if not v or not os.path.isdir(v)]
    if missing:
        sys.exit("set OPEN_GPU_580 and OPEN_GPU_595 to open-gpu-kernel-modules checkouts (missing: %s)" % ", ".join(missing))
    if "--golden-write" in sys.argv and "--golden-check" in sys.argv:
        sys.exit("--golden-write and --golden-check are mutually exclusive")
    golden_dir = None
    for flag in ("--golden-write", "--golden-check"):
        if flag in sys.argv:
            golden_dir = os.path.realpath(sys.argv[sys.argv.index(flag) + 1])
            if not os.path.isdir(golden_dir):
                sys.exit(f"{flag} needs an existing directory: {golden_dir}")
    if "--json" in sys.argv and golden_dir:
        jpath = os.path.realpath(sys.argv[sys.argv.index("--json") + 1])
        if os.path.dirname(jpath) == golden_dir and os.path.basename(jpath).endswith(".golden"):
            sys.exit("--json must not name a golden fixture")

    checks = {}
    for tag, path in roots.items():
        found = checkout_version(path)
        checks[f"version.mk of OPEN_GPU_{tag.split('.')[0]} is {tag} (found {found})"] = found == tag
    if not all(checks.values()):
        for k, v in checks.items():
            print("PASS" if v else "FAIL", k)
        return 1

    with tempfile.TemporaryDirectory() as wd:
        res, goldens = {}, {}
        for tag, path in roots.items():
            res[tag], goldens[tag] = run_probe(path, wd, tag)
    checks["both probes compiled; every parsed member accepted by offsetof()"] = True

    for tag in TAGS:
        for stem, (data, _, size, images) in goldens[tag].items():
            name = fixture_name(stem, tag)
            checks[f"{name}: {images} x sizeof = {images * size:#x} bytes"] = len(data) == images * size
            clash = check_golden_tuples(data, size)
            checks[f"{name}: every scalar-leaf byte has a unique pattern tuple" + (f" ({clash})" if clash else "")] = clash is None

    for tag, path in roots.items():
        found = vgx_version(path)
        checks[f"{tag} vgpu_version.h VGX version {found:#010x} == {VGX_VERSION[tag]:#010x}"] = found == VGX_VERSION[tag]
    sel = {tag: rpc_hal_selection(path, tag) for tag, path in roots.items()}
    sa, sb = sel[TAGS[0]], sel[TAGS[1]]
    deltas = {k: (sa.get(k), sb.get(k)) for k in sorted(set(sa) | set(sb)) if sa.get(k) != sb.get(k)}
    checks[f"RPC HAL selections differing 580->595 are exactly the {len(EXPECTED_RPC_VERSION_DELTAS)} expected"] = (
        deltas == EXPECTED_RPC_VERSION_DELTAS
    )

    a, b = res[TAGS[0]], res[TAGS[1]]
    keys = list(a) + [k for k in b if k not in a]
    print(f"{'member':62} {TAGS[0]:>11} {TAGS[1]:>11}")
    for k in keys:
        va = f"{a[k]:#x}" if k in a else "--"
        vb = f"{b[k]:#x}" if k in b else "--"
        print(f"{k:62} {va:>11} {vb:>11}{'' if va == vb else '  *'}")

    for const, short, key in RUST_LAYOUT_CHECKS:
        tag = next(t for t in TAGS if t.startswith(short))
        rust, c_val = rust_const(const), res[tag][key]
        checks[f"{tag} {key}={c_val:#x} == Rust {const}={rust:#x}"] = c_val == rust

    if "--golden-manifest" in sys.argv:
        for tag in TAGS:
            for stem, (_, leaves, _, _) in goldens[tag].items():
                print(f"\n{fixture_name(stem, tag)}: leaf  member  (NvBool marked *)")
                for j, (path, is_bool) in enumerate(leaves):
                    print(f"{j:4}  {path}{' *' if is_bool else ''}")
    if "--golden-write" in sys.argv:
        for tag in TAGS:
            for stem, (data, _, _, _) in goldens[tag].items():
                with open(os.path.join(golden_dir, fixture_name(stem, tag)), "wb") as f:
                    f.write(data)
    if "--golden-check" in sys.argv:
        for tag in TAGS:
            for stem, (data, _, _, _) in goldens[tag].items():
                name = fixture_name(stem, tag)
                try:
                    with open(os.path.join(golden_dir, name), "rb") as f:
                        committed = f.read()
                except FileNotFoundError:
                    committed = None
                checks[f"committed {name} matches the {tag} header"] = committed == data
    if "--json" in sys.argv:
        with open(sys.argv[sys.argv.index("--json") + 1], "w") as f:
            json.dump(res, f, indent=1)
    print()
    for k, v in checks.items():
        print("PASS" if v else "FAIL", k)
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
