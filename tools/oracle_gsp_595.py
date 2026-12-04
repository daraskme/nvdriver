#!/usr/bin/env python3
"""Compiler-exact parity oracle: nvdriver's R595 GSP-RM constants vs the public
NVIDIA open-gpu-kernel-modules 595.99.02 headers.

Unlike oracle_gsp_620.py, the Rust side is not copied by hand: every
`pub const NAME: u32 = VALUE;` in `gsp_rpc.rs`'s `func` / `event` modules is read
from the source and compared with `NV_VGPU_MSG_FUNCTION_NAME` / `NV_VGPU_MSG_EVENT_NAME`
as gcc sees them in 595.99.02. Names that 595 does not define (R620-only IDs) are
reported as `absent_in_595`, and must all be newer than 595's NUM_* bounds.

Also checked byte-for-byte: nvdriver's `gsp_queues.rs` (queue layout, command-queue
`msgqTxHeader`, `RMARGS` / `GSP_ARGUMENTS_CACHED`) against 595's own
`_getMsgQueueParams` (cut from message_queue_cpu.c), `msgq.c` compiled as is, and the
595 `GSP_ARGUMENTS_CACHED` struct filled the way `kgspPopulateGspRmInitArgs_IMPL` does.

Also checked: NUM_FUNCTIONS_595 / NUM_EVENTS_595, queue element header size
(`offsetof(GSP_MSG_QUEUE_ELEMENT, rpc)`), RPC header size, `GspFwWprMeta` size and
magic/revision, and the 595 `MESSAGE_QUEUE_INIT_ARGUMENTS` / `GSP_ARGUMENTS_CACHED`
layout (recorded for the boot-argument work; no Rust counterpart yet).

OPEN_GPU_ROOT defaults to ~/src/open-gpu-kernel-modules-595.99.02.
"""
import json
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OPEN_GPU_ROOT = os.environ.get(
    "OPEN_GPU_ROOT", os.path.expanduser("~/src/open-gpu-kernel-modules-595.99.02"))
RPC_RS = os.path.join(ROOT, "src/nvidia/src/gpu/gsp_rpc.rs")
BOOT_RS = os.path.join(ROOT, "src/nvidia/src/gpu/gsp_boot.rs")
ENUMS_H = os.path.join(OPEN_GPU_ROOT, "src/nvidia/inc/kernel/vgpu/rpc_global_enums.h")

PRELUDE = r"""
#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include "nvtypes.h"
#include "nvmisc.h"
typedef NvU32 NV_STATUS;
#define ct_assert(x) _Static_assert(x, #x)
#define RM_PAGE_SIZE_128K (128 * 1024)
#define GPU_MEM_MGR_RM_PAGE_SIZE_H
#include "gsp/gsp_fw_wpr_meta.h"
#include "gpu/gsp/gsp_init_args.h"
#define DEFINING_X_IN_RPC_GLOBAL_ENUMS_H
#include "vgpu/rpc_global_enums.h"
"""


def rust_consts(path, module):
    """`pub const NAME: u32 = VALUE;` pairs inside `pub mod <module> { ... }`."""
    src = open(path, encoding="utf-8").read()
    m = re.search(r"^pub mod %s \{\n(.*?)^\}" % module, src, re.S | re.M)
    if not m:
        raise SystemExit(f"pub mod {module} not found in {path}")
    return {n: int(v.replace("_", ""), 0)
            for n, v in re.findall(r"pub const (\w+): u32 = (0x[0-9a-fA-F_]+|\d+);", m.group(1))}


def rust_usize(path, name):
    m = re.search(r"pub const %s: usize = (0x[0-9a-fA-F_]+|\d+);" % name, open(path).read())
    return int(m.group(1).replace("_", ""), 0)


def rust_u64(path, name):
    m = re.search(r"pub const %s: u64 = (0x[0-9a-fA-F_]+|\d+);" % name, open(path).read())
    return int(m.group(1).replace("_", ""), 0)


def main() -> int:
    if not os.path.isfile(ENUMS_H):
        print(json.dumps({"passed": False, "error": f"missing {ENUMS_H}"}))
        return 1
    enums_text = open(ENUMS_H, encoding="utf-8").read()
    funcs = rust_consts(RPC_RS, "func")
    events = rust_consts(RPC_RS, "event")

    probes = []  # (key, C expression)
    absent = []
    for kind, table, prefix, macro in (("func", funcs, "NV_VGPU_MSG_FUNCTION_", r"X\((?:RM|GSP),\s*"),
                                       ("event", events, "NV_VGPU_MSG_EVENT_", r"E\(")):
        for name in table:
            c_name = {"NUM_FUNCTIONS_595": "NUM_FUNCTIONS", "NUM_EVENTS_595": "NUM_EVENTS"}.get(name, name)
            if name.endswith(("_620", "_580")) or (name in ("NUM_FUNCTIONS", "NUM_EVENTS")):
                continue  # other releases' bounds; 595's are the *_595 constants
            if not re.search(r"%s%s\s*," % (macro, c_name), enums_text):
                absent.append(f"{kind}::{name}")
                continue
            probes.append((f"{kind}::{name}", prefix + c_name))
    sizes = [
        ("MSG_ELEM_HEADER_BYTES", "offsetof(GSP_MSG_QUEUE_ELEMENT_PROBE, rpc)", rust_usize(RPC_RS, "MSG_ELEM_HEADER_BYTES")),
        ("RPC_HEADER_BYTES", "sizeof(RPC_HDR_PROBE)", rust_usize(RPC_RS, "RPC_HEADER_BYTES")),
        ("sizeof(GspFwWprMeta)", "sizeof(GspFwWprMeta)", 256),
        ("GSP_FW_WPR_META_MAGIC", "GSP_FW_WPR_META_MAGIC", rust_u64(BOOT_RS, "GSP_FW_WPR_META_MAGIC")),
        ("GSP_FW_WPR_META_REVISION", "GSP_FW_WPR_META_REVISION", rust_u64(BOOT_RS, "GSP_FW_WPR_META_REVISION")),
    ]
    layout = [
        "sizeof(MESSAGE_QUEUE_INIT_ARGUMENTS)",
        "offsetof(MESSAGE_QUEUE_INIT_ARGUMENTS, queueElementHdrSize)",
        "offsetof(MESSAGE_QUEUE_INIT_ARGUMENTS, queueElementAlign)",
        "sizeof(GSP_SR_INIT_ARGUMENTS)",
        "sizeof(GSP_ARGUMENTS_CACHED)",
        "offsetof(GSP_ARGUMENTS_CACHED, srInitArguments)",
        "offsetof(GSP_ARGUMENTS_CACHED, gpuInstance)",
        "offsetof(GSP_ARGUMENTS_CACHED, profilerArgs)",
        "offsetof(GSP_ARGUMENTS_CACHED, sysmemHeapArgs)",
        "offsetof(GSP_ARGUMENTS_CACHED, rmStateMonitorBufferArgs)",
    ]

    # message_queue_priv.h drags in many RM headers, so its element struct is copied
    # verbatim; the RPC header comes from the generated header itself.
    mq = open(os.path.join(OPEN_GPU_ROOT, "src/nvidia/inc/kernel/gpu/gsp/message_queue_priv.h")).read()
    elem = re.search(r"typedef struct GSP_MSG_QUEUE_ELEMENT\s*\{(.*?)\}\s*GSP_MSG_QUEUE_ELEMENT;", mq, re.S).group(1)

    body = [PRELUDE,
            "typedef union { NvU64 align; } rpc_generic_union;\n"
            "#define RPC_MESSAGE_STRUCTURES\n#include \"g_rpc-message-header.h\"\n"
            "typedef rpc_message_header_v RPC_HDR_PROBE;\n",
            "typedef struct {%s} GSP_MSG_QUEUE_ELEMENT_PROBE;\n" % elem,
            "int main(void){\n"]
    for key, expr in probes:
        body.append('printf("%%s\\t%%llu\\n", "%s", (unsigned long long)(%s));\n' % (key, expr))
    for key, expr, _ in sizes:
        body.append('printf("%%s\\t%%llu\\n", "%s", (unsigned long long)(%s));\n' % (key, expr))
    for expr in layout:
        body.append('printf("%%s\\t%%llu\\n", "%s", (unsigned long long)(%s));\n' % (expr, expr))
    body.append("return 0;}\n")

    with tempfile.TemporaryDirectory() as td:
        src, exe = os.path.join(td, "probe.c"), os.path.join(td, "probe")
        open(src, "w").write("".join(body))
        cmd = ["gcc", "-O0", "-w",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/arch/nvalloc/common/inc",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/inc/kernel",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/interface",
               f"-I{OPEN_GPU_ROOT}/src/common/sdk/nvidia/inc",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/generated",
               src, "-o", exe]
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
        if res.returncode:
            print(json.dumps({"passed": False, "gcc_stderr": res.stderr[-4000:]}, indent=2))
            return 1
        c = dict(line.split("\t") for line in subprocess.check_output([exe], text=True, timeout=120).splitlines())
        c = {k: int(v) for k, v in c.items()}

    rust = {f"func::{n}": v for n, v in funcs.items()}
    rust.update({f"event::{n}": v for n, v in events.items()})
    diffs = [{"field": k, "rust": rust[k], "c_595": c[k]} for k, _ in probes if rust[k] != c[k]]
    diffs += [{"field": k, "rust": want, "c_595": c[k]} for k, _, want in sizes if want != c[k]]
    # Anything Rust names that 595 lacks must lie beyond 595's bounds (i.e. be newer).
    bound_f, bound_e = c["func::NUM_FUNCTIONS_595"], c["event::NUM_EVENTS_595"]
    for a in absent:
        kind, name = a.split("::")
        v = (funcs if kind == "func" else events)[name]
        if v < (bound_f if kind == "func" else bound_e):
            diffs.append({"field": a, "rust": v, "c_595": "absent but inside 595's range"})
    qdiffs, qinfo = queue_oracle()
    diffs += qdiffs
    ldiffs, linfo = libos_args_oracle()
    diffs += ldiffs
    mdiffs, minfo = msgq_oracle()
    diffs += mdiffs
    fdiffs, finfo = fsp_oracle()
    diffs += fdiffs
    sdiffs, sinfo = sysinfo_oracle()
    diffs += sdiffs
    # Booleans: all 1, all 0, and each one alone set (a swapped or shifted Boolean offset
    # cannot pass all of these).
    tdiffs, tinfo = static_info_oracle(1)
    diffs += tdiffs
    for only in (None, "bIsMigSupported", "bVbiosValid", "bSelfHostedMode", "bSystemRebootRequired"):
        d0, _ = static_info_oracle(0, only)
        diffs += [dict(d, field=d["field"] + f"[bools=0,only={only}]") for d in d0]
    qinfo = dict(qinfo, libos_init_args=linfo, msgq_exchange=minfo, fsp=finfo, system_info=sinfo,
                 static_info=tinfo)
    result = {
        "name": "gsp_595_99_02_c_header_parity",
        "open_gpu_root": OPEN_GPU_ROOT,
        "passed": not diffs,
        "checked_fields": len(probes) + len(sizes),
        "absent_in_595": absent,
        "diffs": diffs,
        "layout_595": {k: c[k] for k in layout},
        "shared_queue_595": qinfo,
    }
    print(json.dumps(result, indent=2))
    return 0 if not diffs else 1


QUEUE_PROBE = r"""
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <stdlib.h>
#include "nvtypes.h"
#include "nvmisc.h"
#include "msgq/msgq.h"
typedef NvU32 NV_STATUS;
#define ct_assert(x) _Static_assert(x, #x)
#define RM_PAGE_SIZE_128K (128 * 1024)
#define GPU_MEM_MGR_RM_PAGE_SIZE_H
#include "gpu/gsp/gsp_init_args.h"
/* Stubs for the parts of RM that _getMsgQueueParams touches; arithmetic is verbatim. */
typedef NvU64 RmPhysAddr;
typedef void OBJGPU;
#define NV_OK 0
#define RM_PAGE_SIZE 4096ULL
#define RM_PAGE_SHIFT 12
#define RM_PAGE_MASK (RM_PAGE_SIZE - 1)
#define RM_PAGE_ALIGN_UP(x) NV_ALIGN_UP((x), RM_PAGE_SIZE)
#define NV_ASSERT(x) do { if (!(x)) abort(); } while (0)
#define IS_SILICON(g) 1
#define NV_REG_STR_RM_GSP_STATUS_QUEUE_SIZE "RmGspStatusQueueSize"
#define osReadRegistryDword(g, k, v) (-1) /* no registry override */
#define RPC_TASK_RM_QUEUE_IDX 0
typedef struct { %(ELEM)s } GSP_MSG_QUEUE_ELEMENT;
typedef struct {
    NvLength queueElementHdrSize, queueElementSizeMin, queueElementSizeMax;
    NvU32 queueHeaderAlign, queueElementAlign;
    NvLength commandQueueSize, statusQueueSize;
    NvBool bErrorInjectionEnabled;
} MESSAGE_QUEUE_INFO;
typedef struct {
    MESSAGE_QUEUE_INFO rpcQueues[1];
    NvLength pageTableSize;
    NvU32 pageTableEntryCount;
} MESSAGE_QUEUE_COLLECTION;
%(GETPARAMS)s
static void hex(const char *k, const void *p, size_t n) {
    printf("%%s\t", k);
    for (size_t i = 0; i < n; i++) printf("%%02x", ((const unsigned char *)p)[i]);
    printf("\n");
}
int main(void) {
    MESSAGE_QUEUE_COLLECTION c; memset(&c, 0, sizeof c);
    _getMsgQueueParams(NULL, &c);
    MESSAGE_QUEUE_INFO *q = &c.rpcQueues[RPC_TASK_RM_QUEUE_IDX];
    printf("page_table_entry_count\t%%u\n", c.pageTableEntryCount);
    printf("page_table_size\t%%llu\n", (unsigned long long)c.pageTableSize);

    void *meta = aligned_alloc(4096, msgqGetMetaSize() + 4096);
    void *store = aligned_alloc(4096, q->commandQueueSize);
    memset(meta, 0, msgqGetMetaSize()); memset(store, 0xcc, q->commandQueueSize);
    msgqHandle h;
    if (msgqInit(&h, meta) < 0) return 2;
    if (msgqTxCreate(h, store, q->commandQueueSize, q->queueElementSizeMin,
                     q->queueHeaderAlign, q->queueElementAlign, MSGQ_FLAGS_SWAP_RX) < 0) return 3;
    hex("msgq_tx_header", store, 32);

    /* kgspPopulateGspRmInitArgs_IMPL(pGpu, pKernelGsp, NULL), discrete GPU, no profiler or
       state-monitor buffer, default stack placement; same inputs as the Rust dump. */
    GSP_ARGUMENTS_CACHED a; memset(&a, 0, sizeof a);
    MESSAGE_QUEUE_INIT_ARGUMENTS *m = &a.messageQueueInitArguments;
    m->sharedMemPhysAddr   = 0x0000001234567000ULL;
    m->pageTableEntryCount = c.pageTableEntryCount;
    m->cmdQueueOffset      = c.pageTableSize;
    m->statQueueOffset     = m->cmdQueueOffset + q->commandQueueSize;
    m->queueElementHdrSize = q->queueElementHdrSize;
    m->queueElementSizeMin = q->queueElementSizeMin;
    m->queueElementSizeMax = q->queueElementSizeMax;
    m->queueHeaderAlign    = q->queueHeaderAlign;
    m->queueElementAlign   = q->queueElementAlign;
    a.bDmemStack = NV_TRUE;
    a.srInitArguments.bInPMTransition = NV_FALSE;
    a.srInitArguments.oldLevel = 0;
    a.srInitArguments.flags = 0;
    a.gpuInstance = 3;
    hex("rmargs", &a, sizeof a);
    return 0;
}
"""


def queue_oracle():
    """Rust gsp_queues bytes vs 595's own _getMsgQueueParams + msgq.c + GSP_ARGUMENTS_CACHED."""
    mq_c = open(os.path.join(OPEN_GPU_ROOT, "src/nvidia/src/kernel/gpu/gsp/message_queue_cpu.c")).read()
    getparams = re.search(r"static void\s*\n_getMsgQueueParams\s*\(.*?\n\}\n", mq_c, re.S).group(0)
    mq_h = open(os.path.join(OPEN_GPU_ROOT, "src/nvidia/inc/kernel/gpu/gsp/message_queue_priv.h")).read()
    elem = re.search(r"typedef struct GSP_MSG_QUEUE_ELEMENT\s*\{(.*?)\}\s*GSP_MSG_QUEUE_ELEMENT;", mq_h, re.S).group(1)
    with tempfile.TemporaryDirectory() as td:
        src, exe = os.path.join(td, "q.c"), os.path.join(td, "q")
        hdr = os.path.join(OPEN_GPU_ROOT, "src/nvidia/generated/g_rpc-message-header.h")
        pre = ("typedef union { NvU64 align; } rpc_generic_union;\n"
               "#define RPC_MESSAGE_STRUCTURES\n#include \"%s\"\n" % hdr)
        code = QUEUE_PROBE % {"ELEM": elem, "GETPARAMS": getparams}
        code = code.replace('#include "gpu/gsp/gsp_init_args.h"', '#include "gpu/gsp/gsp_init_args.h"\n' + pre)
        open(src, "w").write(code)
        cmd = ["gcc", "-O0", "-w",
               f"-I{OPEN_GPU_ROOT}/src/common/sdk/nvidia/inc",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/inc/libraries",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/inc/kernel",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/arch/nvalloc/common/inc",
               src, os.path.join(OPEN_GPU_ROOT, "src/nvidia/src/libraries/msgq/msgq.c"), "-o", exe]
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
        if res.returncode:
            return [{"field": "queue_probe_build", "rust": None, "c_595": res.stderr[-3000:]}], {}
        c = dict(l.split("\t") for l in subprocess.check_output([exe], text=True, timeout=120).splitlines())
    env = dict(os.environ, NV_RS_ORACLE_DUMP="1")
    out = subprocess.run(["cargo", "test", "-q", "-p", "nv-rs-core", "--lib", "--",
                          "gpu::gsp_queues::tests::dump_for_oracle", "--exact", "--nocapture"],
                         cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
    r = dict(l.split("\t")[1:] for l in out.stdout.splitlines() if l.startswith("ORACLE\t"))
    if not r:
        return [{"field": "rust_dump", "rust": out.stderr[-2000:], "c_595": None}], {}
    diffs = [{"field": f"queue::{k}", "rust": r.get(k), "c_595": v} for k, v in c.items() if r.get(k) != v]
    return diffs, {"checked": sorted(c), "c_595": c}


LIBOS_PROBE = r"""
#include <stdio.h>
#include <string.h>
#include "nvtypes.h"
#include "nvmisc.h"
#include "nvrm_registry.h"
#include "nv-firmware-chip-family-select.h"
#include "libos_init_args.h"
typedef int kgspLibosVersion;
enum { KGSP_LIBOS_VERSION_UNKNOWN, KGSP_LIBOS_VERSION_2, KGSP_LIBOS_VERSION_3 };
%(GENID)s
static void build(kgspLibosVersion ver, LibosMemoryRegionInitArgument *args) {
    /* registry reads fail -> release-build defaults, as in _kgspInitLibosLoggingStructures */
    NvU32 taskInitLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INIT_DEFAULT;
    NvU32 taskIntrLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_INTR_DEFAULT;
    NvU32 taskRmLogSize   = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_RM_DEFAULT;
    NvU32 taskMnocLogSize = NV_REG_STR_RM_GSP_LOG_BUFFER_SIZE_TASK_MNOC_DEFAULT;
    %(LOGTABLE)s
    NvU32 registeredIdx = 0;
    memset(args, 0, LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX);
    for (NvU32 idx = 0; idx < NV_ARRAY_ELEMENTS(logInitValues); idx++) {
        const nv_firmware_task_log_info_t *pInfo = nv_firmware_log_info_for_task(logInitValues[idx].taskId);
        if (!(pInfo->supported_os & NV_FIRMWARE_LIBOS2_SUPPORTED) && ver == KGSP_LIBOS_VERSION_2) continue;
        if (!(pInfo->supported_os & NV_FIRMWARE_LIBOS3_SUPPORTED) && ver == KGSP_LIBOS_VERSION_3) continue;
        /* _setupLogBufferBaremetal + kgspSetupLibosInitArgs_IMPL's log loop */
        args[registeredIdx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
        args[registeredIdx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
        args[registeredIdx].id8  = _kgspGenerateInitArgId(pInfo->memory_id);
        args[registeredIdx].pa   = 0x100000000ULL + (NvU64)registeredIdx * 0x100000ULL;
        args[registeredIdx].size = logInitValues[idx].size;
        registeredIdx++;
    }
    /* kgspHasLibosKernelLogging_HAL: true exactly on the LibOS 3 chips (e661f0 HAL);
       LOGKRNL, 0x10000, appended after the task logs. */
    if (ver == KGSP_LIBOS_VERSION_3) {
        args[registeredIdx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
        args[registeredIdx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
        args[registeredIdx].id8  = _kgspGenerateInitArgId(NV_FIRMWARE_KERNEL_LOG_MEMORY_ID);
        args[registeredIdx].pa   = 0x100000000ULL + (NvU64)registeredIdx * 0x100000ULL;
        args[registeredIdx].size = 0x10000;
        registeredIdx++;
    }
    args[registeredIdx].kind = LIBOS_MEMORY_REGION_CONTIGUOUS;
    args[registeredIdx].loc  = LIBOS_MEMORY_REGION_LOC_SYSMEM;
    args[registeredIdx].id8  = _kgspGenerateInitArgId("RMARGS");
    args[registeredIdx].pa   = 0x200000000ULL;
    args[registeredIdx].size = 0x1000; /* kgspAllocBootArgs_TU102 */
}
static void hex(const char *k, const void *p, size_t n) {
    printf("%%s\t", k);
    for (size_t i = 0; i < n; i++) printf("%%02x", ((const unsigned char *)p)[i]);
    printf("\n");
}
int main(void) {
    static unsigned char page[LIBOS_MEMORY_REGION_INIT_ARGUMENTS_MAX];
    _Static_assert(sizeof(LibosMemoryRegionInitArgument) == 32, "size");
    build(KGSP_LIBOS_VERSION_2, (LibosMemoryRegionInitArgument *)page);
    hex("libos_init_args_v2", page, sizeof page);
    build(KGSP_LIBOS_VERSION_3, (LibosMemoryRegionInitArgument *)page);
    hex("libos_init_args_v3", page, sizeof page);
    return 0;
}
"""


def libos_args_oracle():
    """Rust gsp_boot_args page vs 595's task-log table, logInitValues and id encoder."""
    kg = open(os.path.join(OPEN_GPU_ROOT, "src/nvidia/src/kernel/gpu/gsp/kernel_gsp.c")).read()
    genid = re.search(r"static NvU64\s*\n_kgspGenerateInitArgId\(const char \*name\)\s*\n\{.*?\n\}\n", kg, re.S)
    body = kg[kg.index("_kgspInitLibosLoggingStructures\n("):]
    table = re.search(r"const struct\s*\{[^}]*\}\s*logInitValues\[\]\s*=\s*\{.*?\};", body, re.S)
    if not genid or not table:
        return [{"field": "libos_probe_extract", "rust": None, "c_595": "source pattern not found"}], {}
    with tempfile.TemporaryDirectory() as td:
        src, exe = os.path.join(td, "l.c"), os.path.join(td, "l")
        open(src, "w").write(LIBOS_PROBE % {"GENID": genid.group(0), "LOGTABLE": table.group(0)})
        cmd = ["gcc", "-O0", "-w",
               f"-I{OPEN_GPU_ROOT}/src/common/sdk/nvidia/inc",
               f"-I{OPEN_GPU_ROOT}/src/common/inc",
               f"-I{OPEN_GPU_ROOT}/src/common/inc/swref",
               f"-I{OPEN_GPU_ROOT}/src/common/uproc/os/common/include",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/interface",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/arch/nvalloc/common/inc",
               src, "-o", exe]
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
        if res.returncode:
            return [{"field": "libos_probe_build", "rust": None, "c_595": res.stderr[-3000:]}], {}
        c = dict(l.split("\t") for l in subprocess.check_output([exe], text=True, timeout=120).splitlines())
    env = dict(os.environ, NV_RS_ORACLE_DUMP="1")
    out = subprocess.run(["cargo", "test", "-q", "-p", "nv-rs-core", "--lib", "--",
                          "gpu::gsp_boot_args::tests::dump_for_oracle", "--exact", "--nocapture"],
                         cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
    r = dict(l.split("\t")[1:] for l in out.stdout.splitlines() if l.startswith("ORACLE\t"))
    if not r:
        return [{"field": "rust_dump_libos", "rust": out.stderr[-2000:], "c_595": None}], {}
    diffs = [{"field": f"libos::{k}", "rust": r.get(k, "")[:256], "c_595": v[:256]}
             for k, v in c.items() if r.get(k) != v]
    entries = {k: sum(1 for i in range(0, len(v), 64) if v[i:i + 64] != "0" * 64) for k, v in c.items()}
    return diffs, {"checked": sorted(c), "entries_c_595": entries}


# Same script as src/nvidia/src/gpu/gsp_msgq/tests.rs (run_script). The two GSP queue
# functions are transcribed from message_queue_cpu.c (non-CC path, spin loop -> BUSY);
# everything below them is 595's msgq.c, compiled unmodified.
MSGQ_PROBE = r"""
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "nvtypes.h"
#include "nvmisc.h"
#include "msgq/msgq.h"
#define PAGE 0x1000u
#define HDR 0x30u
#define ELEM_MAX 0x10000u
#define QSIZE 0x40000u
#define CMDQ 0x1000u
#define STATQ 0x41000u
#define TOTAL 0x81000u
enum { OK = 0, BUSY = 3, INVALID_DATA = 0x25, INVALID_PARAM_STRUCT = 0x3a,
       INVALID_STATE = 0x40, NOT_READY = 0x55, GENERIC = 0xffff, NOTHING = -1 };
typedef struct { msgqHandle h; NvU32 txSeq, rxSeq; unsigned char *elem; } Q;
static unsigned char *mem;
static NvU64 chain = 0xcbf29ce484222325ULL, received = 0xcbf29ce484222325ULL;
static unsigned steps;
static void fnv(NvU64 *h, const unsigned char *p, size_t n) {
    for (size_t i = 0; i < n; i++) { *h ^= p[i]; *h *= 0x00000100000001b3ULL; }
}
static void step(void) {
    NvU64 h = 0xcbf29ce484222325ULL; fnv(&h, mem, TOTAL); fnv(&chain, (unsigned char *)&h, 8); steps++;
}
static NvU32 rd32(const unsigned char *p) { NvU32 v; memcpy(&v, p, 4); return v; }
static void wr32(unsigned char *p, NvU32 v) { memcpy(p, &v, 4); }
static NvU32 checkSum32(const void *pData, NvU32 uLen) {
    const NvU64 *p = pData, *pEnd = (const NvU64 *)((const unsigned char *)pData + uLen);
    NvU64 c = 0; while (p < pEnd) c ^= *p++; return (NvU32)(c >> 32) ^ (NvU32)c;
}
/* GspMsgQueueSendCommand, non-CC */
static int sendCmd(Q *q) {
    unsigned char *pSrc = q->elem;
    NvU32 msgLen = HDR + rd32(q->elem + HDR + 8);
    if (msgLen < HDR + 0x20 || msgLen > ELEM_MAX) return INVALID_PARAM_STRUCT;
    if ((msgLen & 7) != 0) memset(pSrc + msgLen, 0, 8 - (msgLen & 7));
    wr32(q->elem + 0x24, q->txSeq);
    NvU32 elemCount = (msgLen + PAGE - 1) / PAGE;
    wr32(q->elem + 0x28, elemCount);
    wr32(q->elem + 0x20, 0);
    wr32(q->elem + 0x20, checkSum32(pSrc, msgLen));
    for (NvU32 i = 0; i < elemCount; i++) {
        unsigned char *pNext = msgqTxGetWriteBuffer(q->h, i);
        if (pNext == NULL) return BUSY;
        memcpy(pNext, pSrc, PAGE); pSrc += PAGE;
    }
    if (msgqTxSubmitBuffers(q->h, elemCount) != 0) return INVALID_STATE;
    q->txSeq++;
    return OK;
}
/* GspMsgQueueReceiveStatus, non-CC; returns msgLen in *len */
static int recvStatus(Q *q, NvU32 *len) {
    NvU32 nRetries, nMaxRetries = 3, nElements = 1, seqMismatchDiff = 0xffffffffu, i;
    int st = OK;
    for (nRetries = 0; nRetries < nMaxRetries; nRetries++) {
        unsigned char *pTgt = q->elem; st = OK; nElements = 1;
        for (i = 0; i < nElements; i++) {
            const unsigned char *pNext = msgqRxGetReadBuffer(q->h, i);
            if (pNext == NULL) { if (i == 0) return NOTHING; st = NOT_READY; break; }
            memcpy(pTgt, pNext, PAGE); pTgt += PAGE;
            if (i == 0) nElements = rd32(q->elem + 0x28);
        }
        if (st != OK) continue;
        if (checkSum32(q->elem, HDR + rd32(q->elem + HDR + 8)) != 0) { st = INVALID_DATA; continue; }
        NvU32 seq = rd32(q->elem + 0x24);
        if (seq != q->rxSeq) {
            if (seq < q->rxSeq && (q->rxSeq - seq) < seqMismatchDiff) {
                seqMismatchDiff = q->rxSeq - seq;
                msgqRxMarkConsumed(q->h, nElements);
                nMaxRetries++;
            }
            st = INVALID_DATA; continue;
        }
        break;
    }
    if (nRetries > 0 && st != OK) goto out;
    *len = HDR + rd32(q->elem + HDR + 8);
    if (*len < HDR + 0x20 || *len > ELEM_MAX) st = INVALID_PARAM_STRUCT;
out:
    q->rxSeq++;
    if (msgqRxMarkConsumed(q->h, nElements) < 0) st = GENERIC;
    return st;
}
static void build_rpc(unsigned char *e, NvU32 function, NvU32 seq, NvU32 plen, unsigned char fill) {
    memset(e, 0, ELEM_MAX);
    NvU32 w[8] = {0x03000000u, 0x43505256u, 0x20 + plen, function, 0, 0, seq, 0};
    memcpy(e + HDR, w, sizeof w);
    for (NvU32 j = 0; j < plen; j++) e[HDR + 0x20 + j] = (unsigned char)(fill + j);
}
static Q cpu, gsp;
static unsigned char reply[ELEM_MAX], tmpbuf[ELEM_MAX];
static void drain(int gspSide) {
    Q *q = gspSide ? &gsp : &cpu;
    for (int n = 0;; n++) {
        if (n >= 64) { printf("drain_no_progress\n"); exit(8); }
        unsigned char *save = q->elem; q->elem = tmpbuf;
        NvU32 len = 0; int st = recvStatus(q, &len);
        q->elem = save;
        if (st == NOTHING) break;
        if (st != OK) { printf("recv_error\t%d\n", st); exit(4); }
        fnv(&received, tmpbuf, len); step();
        if (gspSide) {
            NvU32 rpcLen = rd32(tmpbuf + 0x38), seq = rd32(tmpbuf + 0x48);
            build_rpc(reply, 0x2000, seq, (rpcLen * 7) % 3000, 0x5a);
            gsp.elem = reply;
            if (sendCmd(&gsp) != OK) { printf("reply_error\n"); exit(5); }
            step();
            if (seq % 5 == 4) {
                NvU32 saved = gsp.txSeq;
                gsp.txSeq = saved - 1;
                gsp.elem = reply;
                if (sendCmd(&gsp) != OK) { printf("dup_error\n"); exit(5); }
                gsp.txSeq = saved;
                step();
            }
        }
    }
}
int main(int argc, char **argv) {
    /* argv: cpu flags, gsp flags (msgqTxCreate), default both MSGQ_FLAGS_SWAP_RX. */
    NvU32 cf = argc > 2 ? (NvU32)atoi(argv[1]) : MSGQ_FLAGS_SWAP_RX;
    NvU32 gf = argc > 2 ? (NvU32)atoi(argv[2]) : MSGQ_FLAGS_SWAP_RX;
    mem = aligned_alloc(4096, TOTAL); memset(mem, 0, TOTAL);
    static unsigned char meta1[8192], meta2[8192], elem[ELEM_MAX];
    if (msgqInit(&cpu.h, meta1) < 0 || msgqInit(&gsp.h, meta2) < 0) return 2;
    if (msgqTxCreate(cpu.h, mem + CMDQ, QSIZE, PAGE, 4, 12, cf)) return 3; step();
    if (msgqTxCreate(gsp.h, mem + STATQ, QSIZE, PAGE, 4, 12, gf)) return 3; step();
    if (msgqRxLink(gsp.h, mem + CMDQ, QSIZE, PAGE)) return 3; step();
    if (msgqRxLink(cpu.h, mem + STATQ, QSIZE, PAGE)) return 3; step();
    NvU32 x = 0x12345678u; unsigned sent = 0;
    for (NvU32 k = 0; k < 120; k++) {
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        NvU32 len = x % (3 * 4096 + 500);
        build_rpc(elem, 0x1000 + k % 50, k, len, (unsigned char)k);
        for (int attempt = 0;; attempt++) {
            if (attempt >= 4) { printf("send_no_progress\t%u\n", k); return 7; }
            cpu.elem = elem;
            int st = sendCmd(&cpu);
            if (st == OK) break;
            if (st == BUSY) { drain(1); drain(0); continue; }
            printf("send_error\t%d\n", st); return 6;
        }
        sent++; step();
        if ((k < 60 && k % 3 == 2) || (k >= 60 && k % 40 == 39)) { drain(1); drain(0); }
    }
    drain(1); drain(0);
    printf("msgq_chain\t%016llx\nmsgq_steps\t%u\nmsgq_received\t%016llx\nmsgq_sent\t%u\n",
           (unsigned long long)chain, steps, (unsigned long long)received, sent);
    return 0;
}
"""


def msgq_oracle():
    """Scripted exchange: 595 msgq.c + transcribed GSP send/receive vs gsp_msgq.rs."""
    with tempfile.TemporaryDirectory() as td:
        src, exe = os.path.join(td, "m.c"), os.path.join(td, "m")
        open(src, "w").write(MSGQ_PROBE)
        cmd = ["gcc", "-O1", "-w",
               f"-I{OPEN_GPU_ROOT}/src/common/sdk/nvidia/inc",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/inc/libraries",
               src, os.path.join(OPEN_GPU_ROOT, "src/nvidia/src/libraries/msgq/msgq.c"), "-o", exe]
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
        if res.returncode:
            return [{"field": "msgq_probe_build", "rust": None, "c_595": res.stderr[-3000:]}], {}
        c = {}
        # Both endpoints swap (the boot), neither, and each one alone.
        for cf, gf in ((1, 1), (0, 0), (1, 0), (0, 1)):
            run = subprocess.run([exe, str(cf), str(gf)], capture_output=True, text=True, timeout=120)
            if run.returncode:
                return [{"field": f"msgq_probe_run_{cf}{gf}", "rust": None,
                         "c_595": f"rc={run.returncode} {run.stdout}"}], {}
            sfx = "" if (cf, gf) == (1, 1) else f"_{cf}{gf}"
            c.update({k + sfx: v for k, v in (l.split("\t") for l in run.stdout.splitlines())})
    env = dict(os.environ, NV_RS_ORACLE_DUMP="1")
    out = subprocess.run(["cargo", "test", "-q", "-p", "nv-rs-core", "--lib", "--",
                          "gpu::gsp_msgq::tests::dump_for_oracle", "--exact", "--nocapture"],
                         cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
    r = dict(l.split("\t")[1:] for l in out.stdout.splitlines() if l.startswith("ORACLE\t"))
    if not r:
        return [{"field": "rust_dump_msgq", "rust": out.stderr[-2000:], "c_595": None}], {}
    diffs = [{"field": f"msgq::{k}", "rust": r.get(k), "c_595": v} for k, v in c.items() if r.get(k) != v]
    return diffs, {"c_595": c}


def cfunc(text, name):
    """One C function definition (return-type line .. closing brace) cut from source."""
    m = re.search(r"\n((?:static\s+)?(?:NV_INLINE\s+)?[A-Za-z_][A-Za-z0-9_ ]*\*?)\s*\n%s\s*\n\(" % re.escape(name), text)
    if not m:
        raise SystemExit(f"function {name} not found")
    start = m.start() + 1
    end = text.index("\n}\n", start) + 3
    return text[start:end]


FSP_PROBE = r"""
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "nvtypes.h"
#include "nvmisc.h"
#include "nvstatus.h"
#include "fsp/fsp_mctp_format.h"
#include "fsp/fsp_nvdm_format.h"
#include "fsp/fsp_emem_channels.h"
#include "fsp/nvdm_payload_cmd_response.h"
#include "gpu/fsp/kern_fsp_cot_payload.h"
#include "gpu/fsp/kern_fsp_mctp_pkt_state.h"
#include "gpu/fsp/kern_fsp_retval.h"
#include "published/hopper/gh100/dev_fsp_pri.h"
#include "gsp/gspifpub.h"
typedef struct OBJGPU OBJGPU;
typedef struct { NvBool bBusy; } KernelFsp;
#define DWORDS_PER_EMEM_BLOCK 64U
#define NV_PRINTF(...) do {} while (0)
#define LEVEL_ERROR 0
#define LEVEL_INFO 0
#define LEVEL_WARNING 0
#define NV_CHECK_OR_RETURN(lvl, c, r) do { if (!(c)) return (r); } while (0)
#define NV_ASSERT(c) do {} while (0)
#define NV_ASSERT_OR_RETURN(c, r) do { if (!(c)) return (r); } while (0)
#define NV_ASSERT_OK_OR_GOTO(st, e, l) do { st = (e); if (st != NV_OK) goto l; } while (0)
#define NV_CHECK_OK_OR_GOTO(st, lvl, e, l) do { st = (e); if (st != NV_OK) goto l; } while (0)
#define portMemAllocNonPaged(n) malloc(n)
#define portMemFree(p) free(p)
#define portMemSet(p, v, n) memset((p), (v), (n))
#define portMemCopy(d, dl, s, sl) memcpy((d), (s), (sl))
/* --- simulated FSP EMEM device: same model as gsp_fsp/tests.rs SimFsp --- */
static NvU32 emem[256], ememc, qhead, qtail, mhead, mtail, errorCode, packets;
static NvU8 nvdmType;
static char trace[1 << 20]; static size_t tlen; static unsigned tcount;
static void tr(char k, NvU32 a, NvU32 v) { tlen += sprintf(trace + tlen, "%c%x=%x;", k, a, v); tcount++; }
static unsigned off(void) { return ((ememc >> 2) & 0x3f) + ((ememc >> 8) & 0xff) * 64; }
static void set_off(unsigned o) { ememc = (ememc & ~0xfffcu) | ((o % 64) << 2) | ((o / 64) << 8); }
static void consume(void) {
    NvU32 h = emem[0];
    if (h >> 31 & 1) nvdmType = (NvU8)(emem[1] >> 24);
    packets++; qhead = qtail;
    if (h >> 30 & 1) {
        NvU32 r[5] = { 0xc0000000u, 0x0010de7eu | ((NvU32)NVDM_TYPE_FSP_RESPONSE << 24), 7, nvdmType, errorCode };
        memcpy(emem, r, sizeof r); mhead = 0; mtail = sizeof r - 4;
    }
}
static NvU32 sim_rd(NvU32 a) {
    NvU32 v = 0;
    if (a == NV_PFSP_EMEMC(0)) v = ememc;
    else if (a == NV_PFSP_EMEMD(0)) { unsigned o = off(); v = emem[o % 256]; if (ememc & (1u << 25)) set_off(o + 1); }
    else if (a == NV_PFSP_QUEUE_HEAD(0)) v = qhead; else if (a == NV_PFSP_QUEUE_TAIL(0)) v = qtail;
    else if (a == NV_PFSP_MSGQ_HEAD(0)) v = mhead; else if (a == NV_PFSP_MSGQ_TAIL(0)) v = mtail;
    tr('R', a, v); return v;
}
static void sim_wr(NvU32 a, NvU32 v) {
    tr('W', a, v);
    if (a == NV_PFSP_EMEMC(0)) ememc = v;
    else if (a == NV_PFSP_EMEMD(0)) { unsigned o = off(); emem[o % 256] = v; if (ememc & (1u << 24)) set_off(o + 1); }
    else if (a == NV_PFSP_QUEUE_TAIL(0)) qtail = v;
    else if (a == NV_PFSP_QUEUE_HEAD(0)) { qhead = v; if (qhead != qtail) consume(); }
    else if (a == NV_PFSP_MSGQ_TAIL(0)) mtail = v; else if (a == NV_PFSP_MSGQ_HEAD(0)) mhead = v;
}
#define GPU_REG_RD32(g, a) sim_rd(a)
#define GPU_REG_WR32(g, a, v) sim_wr((a), (v))
/* HAL bindings for GB202 (EMEM path; MNOC off by default) */
#define kfspGetMaxSendPacketSize_HAL kfspGetMaxSendPacketSize_GH100
#define kfspGetMaxRecvPacketSize(g, f) kfspGetMaxRecvPacketSize_GH100(g, f)
#define kfspNvdmToSeid_HAL kfspNvdmToSeid_GH100
#define kfspCreateMctpHeader_HAL kfspCreateMctpHeader_GH100
#define kfspCreateNvdmHeader_HAL kfspCreateNvdmHeader_GH100
#define kfspSendPacket_HAL kfspSendPacket_GH100
#define kfspReadPacket_HAL kfspReadPacket_GH100
#define kfspIsResponseAvailable_HAL kfspIsResponseAvailable_GH100
#define kfspGetPacketInfo_HAL kfspGetPacketInfo_GH100
#define kfspValidateMctpPayloadHeader_HAL kfspValidateMctpPayloadHeader_GH100
#define kfspProcessNvdmMessage_HAL kfspProcessNvdmMessage_GH100
#define kfspProcessCommandResponse_HAL kfspProcessCommandResponse_GH100
#define kfspErrorCode2NvStatusMap_HAL kfspErrorCode2NvStatusMap_GH100
#define kfspDumpDebugState_HAL(g, f) do {} while (0)
NvU32 kfspGetMaxSendPacketSize_GH100(OBJGPU *, KernelFsp *);
NvU32 kfspGetMaxRecvPacketSize_GH100(OBJGPU *, KernelFsp *);
NvBool kfspIsResponseAvailable_GH100(OBJGPU *, KernelFsp *);
NvBool kfspCanSendPacket_GH100(OBJGPU *, KernelFsp *);
NvU8 kfspNvdmToSeid_GH100(OBJGPU *, KernelFsp *, NvU8);
NvU32 kfspCreateMctpHeader_GH100(OBJGPU *, KernelFsp *, NvU8, NvU8, NvU8, NvU8);
NvU32 kfspCreateNvdmHeader_GH100(OBJGPU *, KernelFsp *, NvU32);
NV_STATUS kfspGetPacketInfo_GH100(OBJGPU *, KernelFsp *, NvU8 *, NvU32, MCTP_PACKET_STATE *, NvU8 *);
NV_STATUS kfspValidateMctpPayloadHeader_GH100(OBJGPU *, KernelFsp *, NvU8 *, NvU32);
NV_STATUS kfspProcessNvdmMessage_GH100(OBJGPU *, KernelFsp *, NvU8 *, NvU32);
NV_STATUS kfspProcessCommandResponse_GH100(OBJGPU *, KernelFsp *, NvU8 *, NvU32);
NV_STATUS kfspErrorCode2NvStatusMap_GH100(OBJGPU *, KernelFsp *, NvU32);
NV_STATUS kfspSendPacket_GH100(OBJGPU *, KernelFsp *, NvU8 *, NvU32);
NV_STATUS kfspReadPacket_GH100(OBJGPU *, KernelFsp *, NvU8 *, NvU32, NvU32 *);
static unsigned respPolls;
static void kfspSetResponseTimeout(OBJGPU *g, KernelFsp *f) { respPolls = 0; }
static NV_STATUS kfspCheckResponseTimeout(OBJGPU *g, KernelFsp *f) { return ++respPolls > 10 ? NV_ERR_TIMEOUT : NV_OK; }
#define osSpinLoop() do {} while (0)
NV_STATUS kfspPollForCanSend(OBJGPU *g, KernelFsp *f) {
    for (int i = 0; i < 10; i++) if (kfspCanSendPacket_GH100(g, f)) return NV_OK;
    return NV_ERR_TIMEOUT;
}
static NV_STATUS kfspWaitForResponse(OBJGPU *pGpu, KernelFsp *pKernelFsp);
NV_STATUS kfspPollForResponse(OBJGPU *g, KernelFsp *f) { kfspSetResponseTimeout(g, f); return kfspWaitForResponse(g, f); }
%(FUNCS)s
static void run(const char *name, NvU8 *payload, NvU32 size, NvU32 type) {
    memset(emem, 0, sizeof emem); ememc = qhead = qtail = mhead = mtail = 0; packets = 0; errorCode = 0;
    tlen = 0; tcount = 0; trace[0] = 0;
    KernelFsp fsp = { 0 };
    /* kfspSendAndReadMessage_IMPL with bBusy == NV_FALSE and no response buffer */
    NV_STATUS st = kfspSendMessage(NULL, &fsp, payload, size, type);
    if (st == NV_OK) st = kfspPollForResponse(NULL, &fsp);
    if (st == NV_OK) st = kfspReadMessage(NULL, &fsp, NULL, 0);
    NvU64 h = 0xcbf29ce484222325ULL;
    for (size_t i = 0; i < tlen; i++) { h ^= (unsigned char)trace[i]; h *= 0x100000001b3ULL; }
    printf("fsp_%s_trace\t%016llx:%u:%s\n", name, (unsigned long long)h, tcount, st == NV_OK ? "true" : "false");
}
static void hex(const char *k, const void *p, size_t n) {
    printf("%s\t", k); for (size_t i = 0; i < n; i++) printf("%02x", ((const NvU8 *)p)[i]); printf("\n");
}
int main(void) {
    NVDM_PAYLOAD_COT cot; memset(&cot, 0, sizeof cot);
    cot.version = 2; cot.size = sizeof(NVDM_PAYLOAD_COT);
    cot.gspFmcSysmemOffset = 0x1234567000ULL; cot.frtsSysmemOffset = 0x2345678000ULL; cot.frtsSysmemSize = 0x100000;
    cot.frtsVidmemOffset = 0x08800000ULL; cot.frtsVidmemSize = 0x100000;
    for (int i = 0; i < 48; i++) ((NvU8 *)cot.hash384)[i] = (NvU8)i;
    for (int i = 0; i < 97; i++) ((NvU8 *)cot.publicKey)[i] = (NvU8)(i * 3);
    for (int i = 0; i < 96; i++) ((NvU8 *)cot.signature)[i] = (NvU8)(i * 5 + 1);
    cot.gspBootArgsSysmemOffset = 0x3456789000ULL;
    hex("cot_payload", &cot, sizeof cot);
    run("cot", (NvU8 *)&cot, sizeof cot, NVDM_TYPE_COT);
    static NvU8 big[2500]; for (int i = 0; i < 2500; i++) big[i] = (NvU8)i;
    run("big", big, sizeof big, NVDM_TYPE_HULK);
    GSP_FMC_BOOT_PARAMS p; memset(&p, 0, sizeof p);
    /* kgspSetupGspFmcArgs_GH100, normal boot, no CC/NVLink/SPDM */
    p.initParams.regkeys = 0;
    p.bootGspRmParams.gspRmDescOffset = 0x1122334000ULL;
    p.bootGspRmParams.gspRmDescSize = 256;
    p.bootGspRmParams.target = GSP_DMA_TARGET_COHERENT_SYSTEM;
    p.bootGspRmParams.bIsGspRmBoot = NV_TRUE;
    p.gspRmParams.bootArgsOffset = 0x5566778000ULL;
    p.gspRmParams.target = GSP_DMA_TARGET_COHERENT_SYSTEM;
    hex("fmc_boot_params", &p, sizeof p);
    return 0;
}
"""


def fsp_oracle():
    """595's kfspSendMessage/kfspReadMessage + GH100 EMEM HAL, cut from source, against
    the shared FSP device model; plus NVDM_PAYLOAD_COT and GSP_FMC_BOOT_PARAMS bytes."""
    base = os.path.join(OPEN_GPU_ROOT, "src/nvidia/src/kernel/gpu/fsp")
    core = open(os.path.join(base, "kern_fsp.c")).read()
    gh = open(os.path.join(base, "arch/hopper/kern_fsp_gh100.c")).read()
    funcs = [cfunc(gh, n) for n in [
        "_kfspUpdateQueueHeadTail_GH100", "_kfspGetQueueHeadTail_GH100",
        "_kfspUpdateMsgQueueHeadTail_GH100", "_kfspGetMsgQueueHeadTail_GH100",
        "kfspGetMaxSendPacketSize_GH100", "kfspGetMaxRecvPacketSize_GH100",
        "kfspIsResponseAvailable_GH100", "kfspCanSendPacket_GH100", "kfspNvdmToSeid_GH100",
        "kfspCreateMctpHeader_GH100", "kfspCreateNvdmHeader_GH100", "kfspGetPacketInfo_GH100",
        "kfspValidateMctpPayloadHeader_GH100", "kfspProcessNvdmMessage_GH100",
        "kfspProcessCommandResponse_GH100", "kfspErrorCode2NvStatusMap_GH100",
        "_kfspConfigEmemc_GH100", "_kfspWriteToEmem_GH100", "kfspSendPacket_GH100",
        "kfspReadPacket_GH100"]]
    funcs += [cfunc(core, n) for n in ["kfspWaitForResponse", "kfspSendMessage", "kfspReadMessage"]]
    # kern_fsp.c's private HEADER_DWORD_* constants, taken verbatim.
    funcs.insert(0, "\n".join(re.findall(r"^#define HEADER_DWORD_\w+.*$", core, re.M)))
    code = FSP_PROBE.replace("%(FUNCS)s", "\n".join(funcs))
    with tempfile.TemporaryDirectory() as td:
        src, exe = os.path.join(td, "f.c"), os.path.join(td, "f")
        open(src, "w").write(code)
        cmd = ["gcc", "-O0", "-w",
               f"-I{OPEN_GPU_ROOT}/src/common/sdk/nvidia/inc",
               f"-I{OPEN_GPU_ROOT}/src/common/inc",
               f"-I{OPEN_GPU_ROOT}/src/common/inc/swref",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/arch/nvalloc/common/inc",
               f"-I{OPEN_GPU_ROOT}/src/nvidia/inc/kernel",
               src, "-o", exe]
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=300)
        if res.returncode:
            return [{"field": "fsp_probe_build", "rust": None, "c_595": res.stderr[-3000:]}], {}
        run = subprocess.run([exe], capture_output=True, text=True, timeout=120)
        if run.returncode:
            return [{"field": "fsp_probe_run", "rust": None, "c_595": run.stdout[-500:]}], {}
        c = dict(l.split("\t") for l in run.stdout.splitlines())
    env = dict(os.environ, NV_RS_ORACLE_DUMP="1")
    out = subprocess.run(["cargo", "test", "-q", "-p", "nv-rs-core", "--lib", "--",
                          "gpu::gsp_fsp::tests::dump_for_oracle", "--exact", "--nocapture"],
                         cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
    r = dict(l.split("\t")[1:] for l in out.stdout.splitlines() if l.startswith("ORACLE\t"))
    if not r:
        return [{"field": "rust_dump_fsp", "rust": out.stderr[-2000:], "c_595": None}], {}
    diffs = [{"field": f"fsp::{k}", "rust": (r.get(k) or "")[:200], "c_595": v[:200]}
             for k, v in c.items() if r.get(k) != v]
    return diffs, {"checked": sorted(c), "traces": {k: v for k, v in c.items() if k.endswith("_trace")}}


def _c_struct(path, name):
    text = open(path, encoding="utf-8").read()
    m = re.search(r"typedef struct(?: \w+)?\s*\{(?:[^{}]|\{[^{}]*\})*\}\s*%s\s*;" % name, text, re.S)
    if not m:
        raise SystemExit(f"{path}: struct {name} not found")
    return m.group(0)


def sysinfo_oracle():
    """GspSystemInfo (595 gsp_static_config.h): the Rust encoder's bytes must equal a C
    GspSystemInfo filled with the same member values, and the Rust side must name every
    member stock fills (acpiMethodData is deliberately left zero)."""
    inc = f"{OPEN_GPU_ROOT}/src/nvidia/inc/kernel/gpu"
    acpi = f"{inc}/gpu_acpi_data.h"
    gsc = f"{inc}/gsp/gsp_static_config.h"
    env = dict(os.environ, NV_RS_ORACLE_DUMP="1")
    out = subprocess.run(["cargo", "test", "-q", "-p", "nv-rs-core", "--lib", "--",
                          "gpu::gsp_sysinfo_595::tests::dump_for_oracle", "--exact", "--nocapture"],
                         cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
    fields, rust_hex = [], None
    for line in out.stdout.splitlines():
        parts = line.split("\t")
        if parts[:2] == ["ORACLE", "field"]:
            fields.append((parts[2], parts[3]))
        elif parts[:2] == ["ORACLE", "bytes"]:
            rust_hex = parts[2]
    if not fields or rust_hex is None:
        return [{"field": "rust_dump_sysinfo", "rust": out.stderr[-2000:], "c_595": None}], {}
    gsi = _c_struct(gsc, "GspSystemInfo")
    members = re.findall(r"^\s*\w+\s+(\w+)\s*;", gsi.split("{", 1)[1], re.M)
    covered = {k.split(".")[0] for k, _ in fields}
    missing = [m for m in members if m not in covered and m != "acpiMethodData"]
    parts = ["#include <stdio.h>", "#include <string.h>", '#include "nvtypes.h"',
             "typedef NvU32 NV_STATUS;", '#include "ctrl/ctrl0073/ctrl0073system.h"',
             _c_struct(f"{OPEN_GPU_ROOT}/src/nvidia/generated/g_chipset_nvoc.h", "BUSINFO")]
    parts += [_c_struct(acpi, n) for n in ("DOD_METHOD_DATA", "JT_METHOD_DATA", "MUX_METHOD_DATA_ELEMENT",
                                           "MUX_METHOD_DATA", "CAPS_METHOD_DATA", "ACPI_METHOD_DATA")]
    parts += [_c_struct(gsc, n) for n in ("GSP_VF_INFO", "GSP_PCIE_CONFIG_REG")] + [gsi]
    body = "\n".join(f"  g.{k} = {v}ULL;" for k, v in fields)
    parts.append("int main(void){ static GspSystemInfo g; memset(&g, 0, sizeof g);\n" + body +
                 '\n  printf("%zu\\n", sizeof g);'
                 '\n  for (size_t i = 0; i < sizeof g; i++) printf("%02x", ((unsigned char *)&g)[i]);'
                 '\n  printf("\\n"); return 0; }')
    with tempfile.TemporaryDirectory() as td:
        src, exe = os.path.join(td, "s.c"), os.path.join(td, "s")
        open(src, "w").write("\n".join(parts) + "\n")
        res = subprocess.run(["gcc", "-O0", "-w", f"-I{OPEN_GPU_ROOT}/src/common/sdk/nvidia/inc", src, "-o", exe],
                             capture_output=True, text=True, timeout=300)
        if res.returncode:
            return [{"field": "sysinfo_probe_build", "rust": None, "c_595": res.stderr[-3000:]}], {}
        run = subprocess.run([exe], capture_output=True, text=True, timeout=60)
        size, c_hex = run.stdout.split()
    diffs = []
    if c_hex != rust_hex:
        first = next(i for i in range(0, min(len(c_hex), len(rust_hex)), 2)
                     if c_hex[i:i + 2] != rust_hex[i:i + 2]) if len(c_hex) == len(rust_hex) else -2
        diffs.append({"field": "sysinfo::bytes", "rust": f"len {len(rust_hex)//2}, first diff @0x{first//2:x}",
                      "c_595": f"len {len(c_hex)//2}"})
    if missing:
        diffs.append({"field": "sysinfo::uncovered_members", "rust": None, "c_595": missing})
    return diffs, {"sizeof": int(size), "members_checked": len(fields), "acpiMethodData": "zero (not evaluated)"}


def static_info_oracle(bool_value: int = 1, only: str | None = None):
    """GspStaticConfigInfo (595 gsp_static_config.h): C fills distinct values, Rust decodes the
    same bytes; every field the driver uses must come back equal, and sizeof must match."""
    gsc = open(f"{OPEN_GPU_ROOT}/src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h").read()
    sci = re.search(r"typedef struct GspStaticConfigInfo_t\s*\{.*?\}\s*GspStaticConfigInfo\s*;", gsc, re.S).group(0)
    helpers = [_c_struct(f"{OPEN_GPU_ROOT}/src/nvidia/inc/kernel/gpu/gsp/gsp_static_config.h", n)
               for n in ("EcidManufacturingInfo", "FW_WPR_LAYOUT_OFFSET")]
    ebits = open(f"{OPEN_GPU_ROOT}/src/nvidia/inc/kernel/gpu/gpu_engine_type.h").read()
    last = re.search(r"RM_ENGINE_TYPE_LAST\s*=\s*\((0x[0-9a-fA-F]+)\)", ebits).group(1)
    nb = open(f"{OPEN_GPU_ROOT}/src/nvidia/inc/kernel/gpu/nvbitmask.h").read()
    nbdefs = "\n".join(l for l in nb.splitlines() if re.match(r"#define NVGPU_ENGINE_CAPS_MASK_(BITS|ARRAY_MAX)\b", l))
    vals = {
        "fb_length": "0x1800000000ULL", "bar1PdeBase": "0x123456000ULL", "bar2PdeBase": "0x6543210000ULL",
        "bIsMigSupported": str(bool_value), "bVbiosValid": str(bool_value), "vbiosSubVendor": "0x10de", "vbiosSubDevice": "0x204b",
        "hInternalClient": "0xc1d00001", "hInternalDevice": "0x5c000001", "hInternalSubdevice": "0x5c000002",
        "bSelfHostedMode": str(bool_value), "fwWprLayoutOffset.nonWprHeapOffset": "0x17fe000000ULL",
        "fwWprLayoutOffset.frtsOffset": "0x17ff600000ULL", "bSystemRebootRequired": str(bool_value),
    }
    if only is not None:
        vals[only] = "1"
    body = "\n".join(f"  g.{k} = {v};" for k, v in vals.items())
    src = ("#include <stdio.h>\n#include <string.h>\n#include \"nvtypes.h\"\n"
           f"#define RM_ENGINE_TYPE_LAST {last}\n"
           "#include \"ctrl/ctrl0080/ctrl0080gpu.h\"\n#include \"ctrl/ctrl2080/ctrl2080bios.h\"\n"
           "#include \"ctrl/ctrl2080/ctrl2080fb.h\"\n#include \"ctrl/ctrl2080/ctrl2080gpu.h\"\n"
           + nbdefs + "\n" + "\n".join(helpers) + "\n" + sci +
           "\nint main(void){ static GspStaticConfigInfo g; memset(&g, 0xa5, sizeof g);\n" + body +
           '\n  strcpy((char*)g.gpuNameString, "NVIDIA RTX PRO 6000 Blackwell");'
           '\n  strcpy((char*)g.gpuShortNameString, "GB202");'
           '\n  printf("SIZE %zu\\n", sizeof g);'
           '\n  for (size_t i = 0; i < sizeof g; i++) printf("%02x", ((unsigned char*)&g)[i]);'
           '\n  printf("\\n"); return 0; }\n')
    with tempfile.TemporaryDirectory() as td:
        c, exe, hexf = os.path.join(td, "s.c"), os.path.join(td, "s"), os.path.join(td, "s.hex")
        open(c, "w").write(src)
        res = subprocess.run(["gcc", "-O0", "-w", f"-I{OPEN_GPU_ROOT}/src/common/sdk/nvidia/inc", c, "-o", exe],
                             capture_output=True, text=True, timeout=300)
        if res.returncode:
            return [{"field": "static_info_build", "rust": None, "c_595": res.stderr[-3000:]}], {}
        out = subprocess.run([exe], capture_output=True, text=True, timeout=60).stdout.split("\n")
        size = int(out[0].split()[1])
        open(hexf, "w").write(out[1])
        env = dict(os.environ, NV_RS_STATIC_INFO_HEX=hexf)
        r = subprocess.run(["cargo", "test", "-q", "-p", "nv-rs-core", "--lib", "--",
                            "gpu::gsp_boot_r595::tests::dump_static_info_for_oracle", "--exact", "--nocapture"],
                           cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
    got = dict(l.split("\t")[1:] for l in r.stdout.splitlines() if l.startswith("ORACLE\t"))
    if not got:
        return [{"field": "rust_dump_static_info", "rust": r.stderr[-2000:], "c_595": None}], {}
    want = {k: (hex(int(v.rstrip("ULL"), 0)) if v.startswith("0x") else v) for k, v in vals.items()}
    want.update(gpuNameString="NVIDIA RTX PRO 6000 Blackwell", gpuShortNameString="GB202", sizeof=hex(size))
    diffs = [{"field": f"static_info::{k}", "rust": got.get(k), "c_595": v} for k, v in want.items() if got.get(k) != v]
    return diffs, {"sizeof": size, "fields_checked": len(want) - 1, "size_checks": 1}


if __name__ == "__main__":
    sys.exit(main())
