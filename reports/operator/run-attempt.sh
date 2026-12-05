#!/bin/sh
# Retired (Codex round 44): this direct QEMU launch bypassed preflight, -no-reboot and the run
# manifest. Use the command a READY `python3 tools/blackwell/vfio_gb202_plan.py --level N`
# prints, which is:
#   sudo sh tools/blackwell/run_gb202_attempt.sh <archive-sha256> <level>
# The previous contents are kept in target/run-attempt.sh.before-round44.
echo "run-attempt.sh is retired: run the preflight and use the runner command it prints." >&2
exit 2
