#!/bin/bash
# Samples the GPU's PCIe link while `h2d_sweep sustain` streams H2D.
# Usage: bash tools/blackwell/link_watch.sh [secs] > out.log
#   lines "BW {...}"   : per-second H2D throughput from h2d_sweep
#   lines "LINK ..."   : t, sysfs speed/width at GPU and root port, nvidia-smi gen (host view, GPU view, host max)/width
set -u
cd "$(dirname "$0")/../.." || exit 2
secs=${1:-15}
gpu=/sys/bus/pci/devices/0000:01:00.0
rp=/sys/bus/pci/devices/$(basename "$(dirname "$(readlink -f $gpu)")")
t0=$(date +%s.%N)
# A timed-out nvidia-smi is a stop signal (AGENTS.md): never open the driver again.
sample() {
    local smi
    if ! smi=$(timeout 5 nvidia-smi --query-gpu=pcie.link.gen.current,pcie.link.gen.gpucurrent,pcie.link.gen.hostmax,pcie.link.width.current \
            --format=csv,noheader 2>/dev/null); then
        echo "STOP nvidia-smi failed or timed out; not opening the driver again" >&2
        if [ -n "${bwpid:-}" ]; then kill "$bwpid" 2>/dev/null; fi  # never `kill 0`
        exit 3
    fi
    printf 'LINK t=%.2f gpu=%s x%s rootport=%s x%s smi=%s\n' \
        "$(echo "$(date +%s.%N) - $t0" | bc)" \
        "$(cat $gpu/current_link_speed)" "$(cat $gpu/current_link_width)" \
        "$(cat $rp/current_link_speed)" "$(cat $rp/current_link_width)" \
        "$(echo "$smi" | tr -d ' ')"
}
# AGENTS.md preflight, before the first open: no new oops/taint bit, no task stuck in D
# state inside the driver. Either one means every further open can hang for good.
tainted=$(cat /proc/sys/kernel/tainted)
if [ $((tainted & ~4096 & ~12288)) -ne 0 ]; then
    echo "STOP kernel tainted=$tainted beyond OOT/unsigned bits" >&2; exit 4
fi
if ps -eo stat,comm | grep -qE '^D.*(nv_open_q|nvidia)'; then
    echo "STOP an nvidia task is in D state" >&2; exit 4
fi
sample; sample                                    # idle, before traffic
# The bandwidth program writes to a FIFO-free temp file so its own exit status is kept.
bwlog=$(mktemp)
timeout $((secs + 30)) target/blackwell/h2d_sweep sustain "$secs" > "$bwlog" &
bwpid=$!
end=$(echo "$(date +%s.%N) + $secs + 2" | bc)
while [ "$(echo "$(date +%s.%N) < $end" | bc)" = 1 ]; do sample; sleep 0.25; done
wait $bwpid
bwrc=$?
sed 's/^/BW /' "$bwlog"
rm -f "$bwlog"
echo "BW_EXIT $bwrc"
if [ "$bwrc" -ne 0 ]; then
    # 124 = the workload hit its timeout: treat as a stop signal, no further opens.
    echo "STOP bandwidth workload failed (rc=$bwrc); not sampling again" >&2
    exit 5
fi
sample                                            # after traffic
