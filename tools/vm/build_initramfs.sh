#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
OUT="$ROOT/target/vm"
FS="$OUT/root"
mkdir -p "$FS/bin" "$FS/dev" "$FS/proc" "$FS/sys" "$FS/tmp"
cp /usr/bin/busybox "$FS/bin/busybox"
cp "$ROOT/target/vm-module/nv_rs_edu_test.ko" "$FS/test.ko"
cp "$ROOT/target/vm-module/rmapi_user_test" "$FS/rmapi_test"
# Guest kernel = host kernel (the test module is built against it). /boot/vmlinuz-* is
# root-only on Ubuntu: NV_VM_KERNEL, an existing target/vm/vmlinuz, or `sudo -n cat`.
KREL=$(uname -r)
if [ -n "${NV_VM_KERNEL:-}" ]; then
    [ -r "$NV_VM_KERNEL" ] || { echo "ERROR: NV_VM_KERNEL=$NV_VM_KERNEL is not readable" >&2; exit 1; }
    cp "$NV_VM_KERNEL" "$OUT/vmlinuz"
elif [ -r "/boot/vmlinuz-$KREL" ]; then
    cp "/boot/vmlinuz-$KREL" "$OUT/vmlinuz"
elif sudo -n true 2>/dev/null; then
    sudo -n cat "/boot/vmlinuz-$KREL" > "$OUT/vmlinuz"
elif [ ! -s "$OUT/vmlinuz" ]; then
    echo "ERROR: cannot read /boot/vmlinuz-$KREL; copy it to $OUT/vmlinuz or set NV_VM_KERNEL" >&2
    exit 1
fi
# The guest must run the kernel the test module was built for.
if ! file -b "$OUT/vmlinuz" | grep -q "version $KREL "; then
    echo "ERROR: $OUT/vmlinuz is not the $KREL kernel" >&2
    exit 1
fi
cat > "$FS/init" <<'INIT'
#!/bin/busybox sh
/bin/busybox --install -s /bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
echo NV_RS_VM_START
for irq_mode in 2 4; do
    if [ "$irq_mode" -eq 2 ]; then
        set -- NVreg_EnableMSI=0 NVreg_RegistryDwords=EnableMSI=1
    else
        set -- NVreg_EnableMSI=1 'NVreg_RegistryDwordsPerDevice=pci=0000:00:01.0;EnableMSI=0'
    fi
    if insmod /test.ko irq_allowed=$irq_mode "$@"; then
        echo NV_RS_VM_MODULE_LOADED_$irq_mode
        # RM API control and device nodes from userspace (tests/vm/rmapi_user_test.c).
        /rmapi_test || echo NV_RS_VM_RMAPI_FAIL exit $?
        if rmmod nv_rs_edu_test; then echo NV_RS_VM_CLEAN_UNLOAD_$irq_mode; else echo NV_RS_VM_UNLOAD_FAIL_$irq_mode; fi
    else
        echo NV_RS_VM_MODULE_FAIL_$irq_mode
    fi
done
sync
poweroff -f
INIT
chmod +x "$FS/init"
# /dev/console must exist before init runs; fakeroot records the device node in the
# archive without root (falls back to sudo -n mknod where fakeroot is missing).
# Every stage is checked separately (no pipeline can hide a failed mknod or cpio).
rm -f "$OUT/initramfs.cpio" "$OUT/initramfs.cpio.gz"
if command -v fakeroot >/dev/null 2>&1; then
    (cd "$FS" && fakeroot sh -c 'set -e; rm -f dev/console; mknod dev/console c 5 1; find . -print0 > ../files.list; cpio --null -o -H newc < ../files.list > ../initramfs.cpio')
else
    if [ ! -e "$FS/dev/console" ]; then sudo -n mknod "$FS/dev/console" c 5 1; fi
    (cd "$FS" && find . -print0 > ../files.list && cpio --null -o -H newc < ../files.list > ../initramfs.cpio)
fi
# List to a file first: a truncated archive makes cpio fail even after printing entries.
cpio -itv < "$OUT/initramfs.cpio" > "$OUT/initramfs.list" 2>/dev/null || {
    echo "ERROR: initramfs archive is unreadable" >&2
    exit 1
}
grep -Eq '^c.* 5, +1 .* \./dev/console$|^c.* 5, +1 .* dev/console$' "$OUT/initramfs.list" || {
    echo "ERROR: initramfs has no /dev/console character device 5:1" >&2
    exit 1
}
gzip -n -1 -c "$OUT/initramfs.cpio" > "$OUT/initramfs.cpio.gz"
rm -f "$OUT/initramfs.cpio" "$OUT/files.list" "$OUT/initramfs.list"
