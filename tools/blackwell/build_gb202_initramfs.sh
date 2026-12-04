#!/bin/sh
# Builds the disposable-guest initramfs for ONE R595 GSP boot attempt on GB202
# (tools/blackwell/vfio_gb202_plan.py). Offline: touches no GPU, binds nothing.
#
#   build_gb202_initramfs.sh <gate-enabled nvidia_rs.ko> [bringup level 1..8]
#
# The guest loads the module for the single 10de:2bb1 function it sees, opens its node
# exactly once, prints every 4753xxxx bring-up note and one verdict line, and powers off:
#   GB202_R595_ATTEMPT_PASS   only for note 47530001 00000003 (INIT_DONE, unload, HALTED)
#   GB202_R595_ATTEMPT_FAIL   anything else (module, node, open, timeout or missing note)
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
KO=${1:?usage: $0 <gate-enabled nvidia_rs.ko> [level]}
LEVEL=${2:-1}
case "$LEVEL" in [1-8]) ;; *) echo "ERROR: level must be 1..8" >&2; exit 1 ;; esac
OUT="$ROOT/target/vm-gb202"
FS="$OUT/root"
FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
KREL=$(uname -r)
[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
# The binary itself must carry the enabled gate (marker in gsp_bringup.rs). Only for testing
# this builder, NV_GB202_ALLOW_GATE_OFF=1 accepts a gate-off module; preflight rejects it.
GATE=$(strings "$KO" | grep -ao "NV_RS_R595_GB20X_GATE=[01]" | head -1 | cut -d= -f2)
if [ "$GATE" != 1 ] && [ "${NV_GB202_ALLOW_GATE_OFF:-0}" != 1 ]; then
    echo "ERROR: $KO is not a gate-enabled build (NV_RS_R595_GB20X_GATE=${GATE:-missing})" >&2
    exit 1
fi
rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
cp /usr/bin/busybox "$FS/bin/busybox"
cp "$KO" "$FS/nvidia_rs.ko"
cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
cat > "$FS/init" <<INIT
#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
# Kernel messages stay off the console: they interleaved with marker lines in attempt 4.
# The bring-up notes still reach the log through the dmesg replay below.
dmesg -n 1
echo GB202_R595_ATTEMPT_START level=$LEVEL
# Run binding: the digest of the module this guest loads (checked by --score).
echo GB202_R595_PROTOCOL=4
echo GB202_R595_MODULE_SHA256=\$(sha256sum /nvidia_rs.ko | cut -d' ' -f1)
# Freshness boundary for the scorer, written into the kernel log itself so it is ordered
# with the bring-up notes: only records after it belong to this attempt.
echo nvrs-attempt-boundary > /dev/kmsg
verdict=FAIL
bdf=""
for d in /sys/bus/pci/devices/*; do
    [ "\$(cat \$d/vendor):\$(cat \$d/device)" = "0x10de:0x2bb1" ] && bdf=\$(basename \$d) && break
done
if [ -z "\$bdf" ]; then
    echo GB202_R595_NO_GPU
elif insmod /nvidia_rs.ko pci_target=\$bdf gsp_abi=595 runtime_engines=0 bringup=$LEVEL; then
    node=/dev/nvidia-rs-\$bdf
    i=0; while [ ! -e \$node ] && [ \$i -lt 50 ]; do sleep 0.1; i=\$((i+1)); done
    if [ -c \$node ]; then
        # The single first-open; its result is reported, never retried.
        timeout 120 sh -c "exec 3<\$node; exec 3<&-"; rc=\$?; echo GB202_R595_OPEN_RC=\$rc
        # Effective config space after the open (PCIe Device Control / LTR as left by us).
        echo GB202_R595_CONFIG_BEGIN
        if cat /sys/bus/pci/devices/\$bdf/config > /tmp/config && hexdump -Cv /tmp/config; then :
        else echo GB202_R595_CONFIG_READ_FAIL; fi
        echo GB202_R595_CONFIG_END
        # One kernel-log snapshot, read successfully, for both the replay and the verdict.
        if dmesg > /tmp/kmsg; then
            echo GB202_R595_REPLAY_BEGIN
            grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" /tmp/kmsg || true
            echo GB202_R595_REPLAY_END
            # PASS needs a clean open AND the exact stage-3 note for this BDF (literal -F:
            # the BDF's dots are not wildcards), and no driver-reported teardown failure or
            # post-init error in the same snapshot.
            if [ \$rc -eq 0 ] && grep -qF "\$bdf: bringup note 47530001 00000003" /tmp/kmsg &&
               ! grep -qE "bringup note (47530005 dead|47530022 )" /tmp/kmsg; then
                verdict=PASS
            fi
        else
            echo GB202_R595_DMESG_READ_FAIL
        fi
    else
        echo GB202_R595_NO_NODE
        echo GB202_R595_REPLAY_BEGIN
        dmesg | grep -E "nvrs-attempt-boundary|bringup note 4753|Oops|BUG:|Kernel panic|Call Trace" || true
        echo GB202_R595_REPLAY_END
    fi
else
    echo GB202_R595_INSMOD_FAIL
fi
echo GB202_R595_ATTEMPT_\$verdict
# From here on the console shows everything again, through power-down; then anything the
# kernel reported up to now (the console only showed emergencies before).
dmesg -n 7 || echo GB202_R595_CONSOLE_RESTORE_FAIL
echo GB202_R595_FINAL_BEGIN
if dmesg > /tmp/final; then grep -E "Oops|BUG:|Kernel panic|Call Trace" /tmp/final || true
else echo GB202_R595_FINAL_READ_FAIL; fi
echo GB202_R595_FINAL_END
# FINAL_OK only if the console came back, the snapshot was read and it holds no fault.
if dmesg -n 7 && dmesg > /tmp/final2; then
    grep -qE "Oops|BUG:|Kernel panic|Call Trace" /tmp/final2; scan=\$?
    # grep: 0 = a fault matched, 1 = scanned and none, anything else = the scan failed.
    [ \$scan -eq 1 ] && echo GB202_R595_FINAL_OK
fi
sync
poweroff -f
INIT
chmod +x "$FS/init"
(cd "$FS" && fakeroot sh -c 'set -e; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || { echo "ERROR: archive unreadable" >&2; exit 1; }
grep -Eq '^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || { echo "ERROR: no /dev/console" >&2; exit 1; }
gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz.tmp"
gzip -t "$OUT/initramfs.cpio.gz.tmp"
mv "$OUT/initramfs.cpio.gz.tmp" "$OUT/initramfs.cpio.gz"
sha256sum "$KO" | cut -d' ' -f1 > "$OUT/module.sha256"
sha256sum "$FW" | cut -d' ' -f1 > "$OUT/firmware.sha256"
echo "${GATE:-0}" > "$OUT/gate"
echo "$LEVEL" > "$OUT/level"
# Production audit of this exact object (tools/check_kernel_module.py audits kernel-open/).
# Keep the auditor's full report: it records `module_sha256` of the audited object. The
# tracked copy in reports/ is restored afterwards (the gate owns that file).
rm -f "$OUT/audit.json" "$OUT/audit.txt" "$OUT/audit-report.json"
if [ "$(readlink -f "$KO")" = "$(readlink -f "$ROOT/kernel-open/nvidia_rs.ko")" ]; then
    # The auditor writes reports/kernel-module-codegen-validation.json; keep whatever was
    # there (committed or locally edited) and put it back afterwards.
    REPORT="$ROOT/reports/kernel-module-codegen-validation.json"
    SAVED="$OUT/report.saved"
    [ -e "$REPORT" ] && cp -p "$REPORT" "$SAVED"
    if python3 "$ROOT/tools/check_kernel_module.py" > "$OUT/audit.txt" 2>&1; then
        tail -1 "$OUT/audit.txt" > "$OUT/audit.json"
        cp "$REPORT" "$OUT/audit-report.json"
    fi
    if [ -e "$SAVED" ]; then mv "$SAVED" "$REPORT"; fi
fi
rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
echo "built $OUT/initramfs.cpio.gz (module $(cat "$OUT/module.sha256"), level $LEVEL)"
