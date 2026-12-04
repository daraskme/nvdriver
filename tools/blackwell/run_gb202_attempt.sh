#!/bin/sh
# One GB202 VFIO guest run with its evidence bound together (Codex rounds 40-44). Run as root
# by the operator, with the exact command the READY preflight printed:
#
#   sudo sh tools/blackwell/run_gb202_attempt.sh <archive-sha256> <level>
#
# It boots an immutable copy of the archive, and only if that copy's digest and level equal
# both the arguments and the last READY stamp (target/vm-gb202/preflight.sha256). After
# QEMU exits it writes <rc>.manifest (log digest, exit status, level, module digest) for
# `vfio_gb202_plan.py --score`, and exits with QEMU's status. -no-reboot keeps a guest panic
# from rebooting into a second hardware attempt.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$ROOT" || exit 2
WANT_SHA=${1:?usage: $0 <archive-sha256> <level>}
WANT_LEVEL=${2:?usage: $0 <archive-sha256> <level>}
ARCHIVE=target/vm-gb202/initramfs.cpio.gz
LOG=reports/blackwell-gb202-r595-attempt-serial.log
RC=target/vm-gb202/qemu.rc
# Invalidate the previous result first, so a refused launch can never be scored as a pass.
rm -f "$RC" "$RC.manifest" || exit 2
: > "$LOG" || exit 2
STAMP=target/vm-gb202/preflight.sha256
case "$(cat "$STAMP" 2>/dev/null)" in
    "$WANT_SHA level=$WANT_LEVEL") ;;
    *) echo "ERROR: no READY preflight for archive $WANT_SHA at level $WANT_LEVEL" >&2; exit 2 ;;
esac
# The immutable snapshot QEMU will boot: verified after copying, never reopened by path.
SNAP=$(mktemp /tmp/gb202-attempt.XXXXXX) || exit 2
trap 'rm -f "$SNAP"' EXIT
cp "$ARCHIVE" "$SNAP" || exit 2
[ "$(sha256sum "$SNAP" | cut -d' ' -f1)" = "$WANT_SHA" ] || {
    echo "ERROR: the archive changed after preflight" >&2; exit 2; }
INIT=$(gzip -dc "$SNAP" | cpio -i --quiet --to-stdout init 2>/dev/null)
echo "$INIT" | grep -q "^echo GB202_R595_PROTOCOL=4$" || {
    echo "ERROR: archive is not guest protocol 4" >&2; exit 2; }
echo "$INIT" | grep -qE "bringup=$WANT_LEVEL( |;|\$)" || {
    echo "ERROR: archive is not built for level $WANT_LEVEL" >&2; exit 2; }
MODULE=$(gzip -dc "$SNAP" | cpio -i --quiet --to-stdout nvidia_rs.ko 2>/dev/null | sha256sum | cut -d' ' -f1)
timeout -k 30 900 qemu-system-x86_64 -machine q35,accel=kvm -cpu host -m 8G -smp 4 \
    -global q35-pcihost.pci-hole64-size=512G \
    -device vfio-pci,host=0000:01:00.0 -device vfio-pci,host=0000:01:00.1 \
    -kernel target/vm/vmlinuz -initrd "$SNAP" -append "console=ttyS0 panic=-1" \
    -display none -monitor none -no-reboot -serial "file:$LOG"
status=$?
echo "$status" > "$RC" || exit 2
printf 'log_sha256=%s\nrc=%s\nlevel=%s\nmodule_sha256=%s\n' \
    "$(sha256sum "$LOG" | cut -d' ' -f1)" "$status" "$WANT_LEVEL" "$MODULE" > "$RC.manifest" || exit 2
echo "qemu exit $status; log $LOG; manifest $RC.manifest"
exit "$status"
