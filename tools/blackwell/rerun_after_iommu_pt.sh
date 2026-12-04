#!/bin/bash
# Re-runs the stock-595 baseline (llm_driver_bench + Hy-MT3) after the host was
# rebooted with iommu=pt, and compares against the 2026-12-02 baseline.
# Touches the GPU only through CUDA userspace; never loads modules, rebinds or reboots.
#
# Usage: bash tools/blackwell/rerun_after_iommu_pt.sh        (FORCE=1 skips the idle check)
set -u -o pipefail
cd "$(dirname "$0")/../.." || exit 2
export LC_ALL=C
R=reports
HY=/mnt/6tb/Hy-MT3
PORT=8791
TAG=iommu-pt
die() { echo "STOP: $*" >&2; exit 1; }

# --- preflight -----------------------------------------------------------------
grep -qw 'iommu=pt' /proc/cmdline || die "iommu=pt is not on the kernel command line: $(cat /proc/cmdline)"
gtype=$(cat /sys/bus/pci/devices/0000:01:00.0/iommu_group/type 2>/dev/null)
echo "iommu group type: ${gtype:-none}"
[ "$gtype" = "identity" ] || die "IOMMU group type is '$gtype', not 'identity': results would not be iommu=pt"
drv=$(sed -n 's/.*Kernel Module for x86_64  *\([0-9.]*\) .*/\1/p' /proc/driver/nvidia/version 2>/dev/null)
[ "$drv" = "595.99.02" ] || die "loaded NVIDIA driver is '${drv:-none}', not stock 595.99.02"
tainted=$(cat /proc/sys/kernel/tainted)
[ $((tainted & ~4096 & ~12288)) -eq 0 ] || die "kernel tainted=$tainted (beyond OOT/unsigned module bits)"
ps -eo stat,comm | grep -qE '^D.*(nv_open_q|nvidia)' && die "nvidia process in D state"
q=$(timeout 15 nvidia-smi --query-gpu=utilization.gpu,memory.used,pcie.link.gen.max,pcie.link.width.current \
    --format=csv,noheader,nounits) || die "nvidia-smi failed or timed out"
echo "gpu: util%,memMiB,gen,width = $q"
util=$(echo "$q" | cut -d, -f1 | tr -d ' '); mem=$(echo "$q" | cut -d, -f2 | tr -d ' ')
if [ "${FORCE:-0}" != 1 ] && { [ "$util" -gt 10 ] || [ "$mem" -gt 4096 ]; }; then
    die "GPU busy (util ${util}%, ${mem} MiB). Wait for the window or run with FORCE=1."
fi
timeout 2 curl -s "127.0.0.1:$PORT/health" >/dev/null && die "port $PORT already in use"

# --- build (target/ survives the reboot; rebuild only if missing) ---------------
if [ ! -x target/blackwell/llm_driver_bench ]; then
    CUDA_HOME=$HY/toolchain/nvidia/cu13 sh tools/blackwell/build.sh || die "build failed"
fi

# --- 1. llm_driver_bench ----------------------------------------------------------
# Same-config runs varied ~2x on host-DMA metrics before the reboot, so take 3 runs
# and compare their per-metric median. Host memory state is logged with each run.
for i in 1 2 3; do
    echo "[$(date -u +%T)] llm_driver_bench run $i; $(grep -E '^(MemFree|Cached):' /proc/meminfo | tr -s ' ' | tr '\n' ' ')"
    # Write to a temp file and move it into place only on success, so a failed or timed-out
    # run never replaces an earlier complete measurement.
    out="$R/blackwell-rtxpro6000-bench-stock595-$TAG-run$i.json"
    timeout 300 target/blackwell/llm_driver_bench target/blackwell/llm_kernels.ptx > "$out.tmp" \
        || { rm -f "$out.tmp"; die "llm_driver_bench run $i failed/timed out"; }
    mv "$out.tmp" "$out"
done
python3 -I tools/blackwell/compare.py --merge "$R/blackwell-rtxpro6000-bench-stock595-$TAG.json" \
    "$R"/blackwell-rtxpro6000-bench-stock595-$TAG-run[123].json || die "merge failed"

# --- 2. Hy-MT3 --------------------------------------------------------------------
# The baseline loaded weights from the page cache; warm it the same way so load time compares.
echo "[$(date -u +%T)] warming page cache for the 30 GB INT8 pack"
dd if=$HY/weights/hy-mt3-int8.pack of=/dev/null bs=16M status=none
log=$(mktemp)
t0=$(date +%s.%N)
# HY_WEIGHTS pinned: the baseline is the INT8 pack (the launcher switches to BF16 otherwise).
( cd $HY && HY_WEIGHTS=int8 HY_PORT=$PORT HY_CTX=16384 HY_SLOTS=1 exec ./run-server.sh ) >"$log" 2>&1 &
spid=$!
trap 'kill "$spid" 2>/dev/null; wait "$spid" 2>/dev/null' EXIT
ready=""
for _ in $(seq 1 600); do
    if timeout 2 curl -sf "127.0.0.1:$PORT/health" >/dev/null; then ready=$(echo "$(date +%s.%N) - $t0" | bc); break; fi
    kill -0 "$spid" 2>/dev/null || { cat "$log"; die "hy-server exited"; }
    sleep 0.5
done
[ -n "$ready" ] || die "hy-server not healthy after 300 s"
load_s=$(grep -oE 'in [0-9.]+s' "$log" | head -1 | tr -dc '0-9.')
echo "[$(date -u +%T)] hy-server ready in ${ready}s (load ${load_s}s)"
load_arg=()
[ -n "$load_s" ] && load_arg=(--load-s "$load_s")   # no `in Ns` line: report load as n/a
hyout="$R/blackwell-rtxpro6000-hymt3-stock595-$TAG.json"
python3 -I tools/blackwell/hymt3_bench.py --port $PORT "${load_arg[@]}" --ready-s "$ready" \
    --note "Hy-MT3 INT8, ctx 16384, 1 slot, stock 595.99.02, iommu=pt, $(date -u +%FT%TZ)" \
    > "$hyout.tmp" || { rm -f "$hyout.tmp"; die "hymt3_bench failed"; }
mv "$hyout.tmp" "$hyout"
kill "$spid"; wait "$spid" 2>/dev/null; trap - EXIT
rm -f "$log"
echo "[$(date -u +%T)] hy-server stopped"

# --- 3. compare -------------------------------------------------------------------
python3 -I tools/blackwell/compare.py \
    $R/blackwell-rtxpro6000-bench-stock595-baseline.json $R/blackwell-rtxpro6000-bench-stock595-$TAG.json \
    $R/blackwell-rtxpro6000-hymt3-stock595-baseline.json $R/blackwell-rtxpro6000-hymt3-stock595-$TAG.json \
    | tee "$R/blackwell-rtxpro6000-iommu-pt-comparison.md"
