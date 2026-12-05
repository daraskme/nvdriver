#!/bin/bash
# PCIe link guard for the RTX PRO 6000 (0000:01:00.0) behind root port 00:01.0.
#
# The link is meant to run at Gen5 (32 GT/s) under traffic and drops to Gen1 at idle
# (normal power saving). On this machine it has twice stayed at Gen1 even under load: once
# after POST (2026-12-02) and once after the 2026-12-04 VFIO resets (2026-12-05). That caps
# model loads at ~3.5 GB/s instead of 30-38 GB/s.
#
# Usage:
#   bash tools/blackwell/link_guard.sh            # check: 5 s of H2D traffic, report the speed
#   sudo bash tools/blackwell/link_guard.sh --fix # check; if capped and the GPU runs no compute
#                                                 # job, ask the kernel's bandwidth controller
#                                                 # for Gen5 (cooling_device cur_state 0), recheck
# --fix is a live retrain of the display GPU: run it only in an idle window. The kernel's
# pcie_set_target_speed() is not exported to modules, so a driver cannot do this itself;
# the bwctrl cooling device is the supported route.
# Exit: 0 = Gen5 under load, 1 = capped (not fixed), 2 = usage/environment error.
set -u
cd "$(dirname "$0")/../.." || exit 2
GPU=0000:01:00.0
RP=$(basename "$(dirname "$(readlink -f /sys/bus/pci/devices/$GPU)")")
fix=0
[ "${1:-}" = "--fix" ] && fix=1

speed_under_load() {
    [ -x target/blackwell/h2d_sweep ] || { echo "missing target/blackwell/h2d_sweep (tools/blackwell/build.sh)" >&2; exit 2; }
    timeout 60 target/blackwell/h2d_sweep sustain 5 > /dev/null 2>&1 &
    local pid=$! best=0 s
    for _ in $(seq 1 16); do
        sleep 0.3
        s=$(sed 's/ GT.*//' /sys/bus/pci/devices/$GPU/current_link_speed)
        best=$(echo "$s $best" | awk '{print ($1 > $2) ? $1 : $2}')
    done
    wait "$pid"
    echo "$best"
}

cdev=""
for d in /sys/class/thermal/cooling_device*; do
    [ "$(cat "$d/type")" = "PCIe_Port_Link_Speed_$RP" ] && cdev=$d
done

best=$(speed_under_load)
echo "link_guard: max speed under H2D load = $best GT/s (root port $RP, cooling device ${cdev:-none})"
if awk "BEGIN{exit !($best >= 32)}"; then echo "link_guard: OK (Gen5)"; exit 0; fi
echo "link_guard: CAPPED below Gen5"
[ "$fix" = 1 ] || { echo "link_guard: run with --fix as root in an idle window to retrain"; exit 1; }
[ "$(id -u)" = 0 ] || { echo "link_guard: --fix needs root" >&2; exit 2; }
[ -n "$cdev" ] || { echo "link_guard: no bwctrl cooling device for $RP" >&2; exit 2; }
apps=$(nvidia-smi --query-compute-apps=pid --format=csv,noheader | grep -c .)
[ "$apps" = 0 ] || { echo "link_guard: $apps compute process(es) on the GPU; not retraining" >&2; exit 1; }
echo 0 > "$cdev/cur_state" || { echo "link_guard: retrain request failed" >&2; exit 1; }
sleep 1
best=$(speed_under_load)
echo "link_guard: after retrain, max speed under load = $best GT/s"
awk "BEGIN{exit !($best >= 32)}"
