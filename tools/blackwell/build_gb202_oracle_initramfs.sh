#!/bin/sh
# Builds the disposable-guest initramfs for the GB202 *oracle* run: the stock open
# 595.99.02 nvidia.ko, built from target/ext/ogkm-oracle with NVORACLE dumps (the init-RPC
# command-queue elements as sent, and GspFwWprMeta), in the same VFIO guest as the R595
# attempts. Offline: touches no GPU, binds nothing.
#
#   build_gb202_oracle_initramfs.sh [path/to/oracle/nvidia.ko]
#
# The guest loads nvidia.ko, opens /dev/nvidia0 once (stock RmInitAdapter: FSP/COT boot,
# GSP-RM init, INIT_DONE), closes it (stock teardown unloads GSP-RM), prints the NVORACLE
# and NVRM lines and one verdict line, and powers off:
#   GB202_ORACLE_STAGE=open_ok       the stock open succeeded (GSP-RM initialised here)
#   GB202_ORACLE_STAGE=open_fail|open_timeout|node|probe|insmod|no_gpu   where it stopped;
#   "NVORACLE initdone result" says what GSP-RM answered stock. RMMOD_OK/FAIL is the
#   teardown evidence; it does not prove GSP halted, so keep the group on vfio-pci until
#   the operator's reset procedure has run.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
KO=${1:-$ROOT/target/ext/ogkm-oracle/kernel-open/nvidia.ko}
OUT="$ROOT/target/vm-gb202-oracle"
FS="$OUT/root"
FW=/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin
KREL=$(uname -r)
[ -r "$KO" ] || { echo "ERROR: $KO not readable" >&2; exit 1; }
modinfo -F vermagic "$KO" | grep -q "^$KREL " || { echo "ERROR: $KO is not built for $KREL" >&2; exit 1; }
[ "$(modinfo -F version "$KO")" = 595.99.02 ] || { echo "ERROR: $KO is not 595.99.02" >&2; exit 1; }
strings "$KO" | grep -q "NVORACLE wpr" || { echo "ERROR: $KO has no NVORACLE dumps" >&2; exit 1; }
[ -z "$(modinfo -F depends "$KO")" ] || { echo "ERROR: $KO has module dependencies" >&2; exit 1; }
[ -r "$FW" ] || { echo "ERROR: $FW missing" >&2; exit 1; }
rm -rf "$FS" "$OUT/initramfs.cpio.gz.tmp"
mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp" "$FS/lib/firmware/nvidia/595.99.02"
cp /usr/bin/busybox "$FS/bin/busybox"
cp "$KO" "$FS/nvidia.ko"
cp "$FW" "$FS/lib/firmware/nvidia/595.99.02/gsp_ga10x.bin"
cat > "$FS/init" <<'INIT'
#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
echo GB202_ORACLE_START
stage=none
bdf=""
for d in /sys/bus/pci/devices/*; do
    [ "$(cat $d/vendor):$(cat $d/device)" = "0x10de:0x2bb1" ] && bdf=$(basename $d) && break
done
if [ -z "$bdf" ]; then
    stage=no_gpu
else
    # The device as this guest presents it: config space (capability chain), resources.
    echo GB202_ORACLE_CONFIG_BEGIN $bdf
    # BusyBox hexdump returns 0 on a read error: copy with a checked cat first.
    if cat /sys/bus/pci/devices/$bdf/config > /tmp/config; then hexdump -C /tmp/config
    else echo GB202_ORACLE_CONFIG_READ_FAIL; fi
    cat /sys/bus/pci/devices/$bdf/resource || echo GB202_ORACLE_RESOURCE_READ_FAIL
    echo GB202_ORACLE_CONFIG_END
    if ! insmod /nvidia.ko; then
        stage=insmod
    else
        drv=$(basename "$(readlink /sys/bus/pci/devices/$bdf/driver)" 2>/dev/null)
        # The stock minor of this BDF: "Device Minor: \t 0" (nv-procfs.c); last field.
        minor=$(awk -F: '/^Device Minor/ {gsub(/[ \t]/, "", $2); print $2}' \
                /proc/driver/nvidia/gpus/$bdf/information 2>/dev/null)
        echo "GB202_ORACLE_BOUND driver=$drv minor=$minor"
        case "$minor" in ''|*[!0-9]*) minor="" ;; esac
        if [ "$drv" != nvidia ] || [ -z "$minor" ]; then
            stage=probe
        else
            node="/dev/nvidia$minor"
            if ! { [ -e /dev/nvidiactl ] || mknod /dev/nvidiactl c 195 255; } ||
               ! { [ -e "$node" ] || mknod "$node" c 195 "$minor"; } || [ ! -c "$node" ]; then
                stage=node
            else
                # One open: stock RmInitAdapter boots GSP-RM; the close lets stock tear down.
                timeout 180 sh -c "exec 3<\"$node\"; exec 3<&-"; rc=$?
                echo GB202_ORACLE_OPEN_RC=$rc
                # Effective config space after stock's open (PCIe Device Control / LTR).
                echo GB202_ORACLE_CONFIG_AFTER_BEGIN
                if cat /sys/bus/pci/devices/$bdf/config > /tmp/config2; then hexdump -C /tmp/config2
                else echo GB202_ORACLE_CONFIG_READ_FAIL; fi
                echo GB202_ORACLE_CONFIG_AFTER_END
                if [ $rc -eq 0 ]; then stage=open_ok; elif [ $rc -eq 143 ]; then stage=open_timeout; else stage=open_fail; fi
                sleep 2
            fi
        fi
        # Teardown evidence on every path after a successful insmod.
        if rmmod nvidia; then echo GB202_ORACLE_RMMOD_OK; else echo GB202_ORACLE_RMMOD_FAIL; fi
    fi
fi
echo GB202_ORACLE_DMESG_BEGIN
dmesg
echo GB202_ORACLE_DMESG_END
echo GB202_ORACLE_STAGE=$stage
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
rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
echo "built $OUT/initramfs.cpio.gz (oracle module $(cat "$OUT/module.sha256"))"
