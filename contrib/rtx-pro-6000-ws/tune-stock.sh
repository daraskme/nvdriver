#!/bin/sh
# RTX PRO 6000 Blackwell Workstation Edition (GB202GL, 900-5G144-2500-000)
# tuning helper for the STOCK NVIDIA driver (written against 595.99.02).
#
# Uses only documented nvidia-smi controls. Nothing persists across reboots unless you run
# `install`, which writes a per-GPU systemd unit that re-applies the same settings at boot.
#
#   sh tune-stock.sh status                   # read-only report (no root needed)
#   sudo sh tune-stock.sh apply [WATTS] [--lock-mem]
#   sudo sh tune-stock.sh install [WATTS] [--lock-mem]
#   sudo sh tune-stock.sh revert
#
# Target GPU: the single RTX PRO 6000 Blackwell Workstation Edition in the system. With more
# than one, set GPU=<UUID or PCI bus id>. Units and saved state are keyed by GPU UUID, so
# `revert` with GPU=<UUID> also works when that GPU is no longer visible (it then removes
# the unit and keeps the saved state for a later revert).
#
# WATTS: within the board's power-limit range (150..600 W on this SKU). Omitted = unchanged.
# --lock-mem: pin the memory clock to the board maximum so compute jobs do not sit in the
#             lower P1 memory step. nvidia-smi cannot report an existing memory-clock lock,
#             so `revert` can only clear the lock (-rmc); it cannot restore a lock that some
#             other tool set before `apply`.
#
# `revert` undoes only what `apply` changed (persistence mode, power limit, memory lock),
# back to the value each one had right before tune-stock first changed it.
set -eu

EXPECT="RTX PRO 6000 Blackwell Workstation Edition"
UNIT_DIR=${TUNE_UNIT_DIR:-/etc/systemd/system}
STATE_ROOT=${TUNE_STATE_ROOT:-/var/lib/rtx-pro-6000-tune}
SELF_DST=${TUNE_SELF_DST:-/usr/local/sbin/rtx-pro-6000-tune.sh}
SMI_TIMEOUT=15

die() { echo "tune-stock: $*" >&2; exit 1; }

need_root() { [ "$(id -u)" -eq 0 ] || die "run with sudo"; }

# smi ARGS... : run nvidia-smi with a timeout; fail loudly if it fails.
smi() { timeout "$SMI_TIMEOUT" nvidia-smi "$@" || die "nvidia-smi $* failed"; }

unit_name() { echo "rtx-pro-6000-tune-$1.service"; }

is_uuid() { case "$1" in GPU-*[!0-9a-f-]*) return 1 ;; GPU-?*) return 0 ;; *) return 1 ;; esac; }

# Resolve the target to exactly one UUID; sets $UUID and $STATE.
resolve_gpu() {
    if [ -n "${GPU:-}" ]; then
        out=$(timeout "$SMI_TIMEOUT" nvidia-smi -i "$GPU" --query-gpu=uuid,name --format=csv,noheader) ||
            die "GPU '$GPU' not found"
    else
        out=$(timeout "$SMI_TIMEOUT" nvidia-smi --query-gpu=uuid,name --format=csv,noheader) ||
            die "nvidia-smi query failed"
        out=$(printf '%s\n' "$out" | grep -F "$EXPECT" || true)
    fi
    n=$(printf '%s\n' "$out" | grep -c . || true)
    [ "$n" -eq 1 ] || die "expected exactly one $EXPECT, found $n; set GPU=<UUID or bus id>"
    case "$out" in
        *"$EXPECT"*) ;;
        *) die "GPU '${GPU:-}' is not a $EXPECT: $out" ;;
    esac
    UUID=${out%%,*}
    is_uuid "$UUID" || die "unexpected UUID '$UUID'"
    STATE="$STATE_ROOT/$UUID"
}

# q FIELD : one field for $UUID, whitespace stripped, failure is fatal.
q() {
    v=$(smi -i "$UUID" --query-gpu="$1" --format=csv,noheader,nounits)
    printf '%s' "$v" | tr -d ' '
}

# Decimal number: digits, optionally one dot followed by digits.
is_number() {
    case "$1" in
        ''|.*|*.|*[!0-9.]*|*.*.*) return 1 ;;
        *) return 0 ;;
    esac
}

# in_range V LO HI : exact decimal comparison.
in_range() { awk -v v="$1" -v lo="$2" -v hi="$3" 'BEGIN { exit !(v + 0 >= lo + 0 && v + 0 <= hi + 0) }'; }

# Serialize apply/install/revert across processes.
lock_state() {
    mkdir -p "$STATE_ROOT"
    exec 9>"$STATE_ROOT/.lock"
    flock -w 30 9 || die "another tune-stock run holds $STATE_ROOT/.lock"
}

# atomic_write FILE CONTENT
atomic_write() {
    printf '%s' "$2" > "$1.tmp" || die "cannot write $1.tmp"
    mv "$1.tmp" "$1" || die "cannot replace $1"
}

# begin_change ITEM ORIGINAL : persist ITEM's original value (first time only) and mark it
# changed BEFORE touching the GPU, so an interrupted run is still revertible.
begin_change() {
    mkdir -p "$STATE"
    [ -f "$STATE/orig_$1" ] || atomic_write "$STATE/orig_$1" "$2"
    if ! grep -qx "$1" "$STATE/changed" 2>/dev/null; then
        { cat "$STATE/changed" 2>/dev/null || true; echo "$1"; } > "$STATE/changed.tmp" ||
            die "cannot write $STATE/changed.tmp"
        mv "$STATE/changed.tmp" "$STATE/changed" || die "cannot replace $STATE/changed"
    fi
}

# forget ITEM : drop ITEM from the changed list (keeps the old list on any error).
forget() {
    rc=0
    grep -vx "$1" "$STATE/changed" > "$STATE/changed.tmp" || rc=$?
    [ "$rc" -le 1 ] || die "cannot update $STATE/changed"
    mv "$STATE/changed.tmp" "$STATE/changed" || die "cannot replace $STATE/changed"
    rm -f "$STATE/orig_$1"
}

status() {
    resolve_gpu
    out=$(smi -i "$UUID" --query-gpu=name,uuid,driver_version,persistence_mode,pstate,power.draw,power.limit,power.default_limit,power.max_limit,clocks.sm,clocks.max.sm,clocks.mem,clocks.max.mem,temperature.gpu,fan.speed,pcie.link.gen.current,pcie.link.width.current,clocks_event_reasons.active --format=csv)
    printf '%s\n' "$out"
    out=$(smi -i "$UUID" -q -d PERFORMANCE)
    printf '%s\n' "$out" | sed -n '/Clocks Event Reasons$/,/Clocks Event Reasons Counters/p'
    if [ -s "$STATE/changed" ]; then
        echo "changed by tune-stock (revert restores these):"
        sed 's/^/  /' "$STATE/changed"
    fi
    if [ -f "$UNIT_DIR/$(unit_name "$UUID")" ]; then
        echo "boot unit: $UNIT_DIR/$(unit_name "$UUID")"
    fi
}

apply() {
    need_root
    watts=""
    lock_mem=0
    for a in "$@"; do
        case "$a" in
            --lock-mem)
                [ "$lock_mem" -eq 0 ] || die "--lock-mem given twice"
                lock_mem=1 ;;
            *[!0-9]*|"") die "bad argument: $a" ;;
            *)
                [ -z "$watts" ] || die "more than one power limit given"
                watts="$a" ;;
        esac
    done
    resolve_gpu
    lock_state

    # Validate everything before the first change.
    pm=$(q persistence_mode)
    pl=$(q power.limit)
    min=$(q power.min_limit)
    max=$(q power.max_limit)
    memmax=$(q clocks.max.mem)
    case "$pm" in Enabled|Disabled) ;; *) die "unexpected persistence mode '$pm'" ;; esac
    for v in "$pl" "$min" "$max" "$memmax"; do
        is_number "$v" || die "non-numeric query result '$v'"
    done
    if [ -n "$watts" ]; then
        in_range "$watts" "$min" "$max" || die "power limit $watts W outside board range $min..$max W"
    fi

    if [ "$pm" != Enabled ]; then
        begin_change pm "$pm"
        smi -i "$UUID" -pm 1
    fi
    if [ -n "$watts" ] && ! in_range "$watts" "$pl" "$pl"; then
        begin_change pl "$pl"
        smi -i "$UUID" -pl "$watts"
    fi
    if [ "$lock_mem" -eq 1 ]; then
        begin_change lmc none
        smi -i "$UUID" -lmc "${memmax%.*},${memmax%.*}"
    fi
    status
}

install_unit() {
    need_root
    apply "$@"
    unit="$UNIT_DIR/$(unit_name "$UUID")"
    install -m 0755 "$0" "$SELF_DST"
    cat > "$unit.tmp" <<EOF
[Unit]
Description=RTX PRO 6000 WS stock-driver tuning ($UUID)
Wants=nvidia-persistenced.service
After=nvidia-persistenced.service systemd-modules-load.service

[Service]
Type=oneshot
Environment=GPU=$UUID
TimeoutStartSec=180
# Wait (bounded) until the driver reports exactly this GPU, instead of silently skipping.
ExecStartPre=/bin/sh -c 'i=0; while [ \$i -lt 120 ]; do [ "\$(timeout 5 nvidia-smi -i $UUID --query-gpu=uuid --format=csv,noheader 2>/dev/null)" = "$UUID" ] && exit 0; i=\$((i+1)); sleep 1; done; exit 1'
ExecStart=$SELF_DST apply $*
RemainAfterExit=yes

[Install]
WantedBy=multi-user.target
EOF
    mv "$unit.tmp" "$unit"
    systemctl daemon-reload
    systemctl enable "$(unit_name "$UUID")"
    echo "installed $unit"
}

remove_unit() {
    unit="$UNIT_DIR/$(unit_name "$1")"
    [ -f "$unit" ] || return 0
    systemctl disable "$(unit_name "$1")" || true
    rm -f "$unit"
    systemctl daemon-reload
    echo "removed $unit"
    # The shared helper goes only when no other GPU's unit still uses it.
    if ! ls "$UNIT_DIR"/rtx-pro-6000-tune-GPU-*.service >/dev/null 2>&1; then
        rm -f "$SELF_DST"
    fi
}

revert() {
    need_root
    if ! (resolve_gpu) >/dev/null 2>&1; then
        # GPU not visible: with an explicit UUID, still remove its unit; keep hardware state.
        if [ -n "${GPU:-}" ] && is_uuid "$GPU"; then
            lock_state
            remove_unit "$GPU"
            [ -d "$STATE_ROOT/$GPU" ] && echo "GPU $GPU not visible; saved state kept in $STATE_ROOT/$GPU"
            return 0
        fi
        resolve_gpu # repeat to print the reason
    fi
    resolve_gpu
    lock_state
    remove_unit "$UUID"
    if [ ! -s "$STATE/changed" ]; then
        rm -rf "$STATE"
        echo "nothing recorded for $UUID; no hardware settings touched"
        return 0
    fi
    failed=0
    for item in lmc pl pm; do
        grep -qx "$item" "$STATE/changed" || continue
        orig=$(cat "$STATE/orig_$item")
        ok=1
        case "$item" in
            lmc) timeout "$SMI_TIMEOUT" nvidia-smi -i "$UUID" -rmc || ok=0 ;;
            pl) timeout "$SMI_TIMEOUT" nvidia-smi -i "$UUID" -pl "$orig" || ok=0 ;;
            pm)
                [ "$orig" = Disabled ] && v=0 || v=1
                timeout "$SMI_TIMEOUT" nvidia-smi -i "$UUID" -pm "$v" || ok=0 ;;
        esac
        if [ "$ok" -eq 1 ]; then
            forget "$item"
        else
            echo "tune-stock: failed to restore $item; kept in $STATE/changed" >&2
            failed=1
        fi
    done
    if [ "$failed" -eq 0 ]; then
        rm -rf "$STATE"
    fi
    status
    return "$failed"
}

cmd="${1:-status}"
if [ $# -gt 0 ]; then shift; fi
case "$cmd" in
    status) status ;;
    apply) apply "$@" ;;
    install) install_unit "$@" ;;
    revert) revert ;;
    *) die "usage: $0 {status|apply|install|revert} [WATTS] [--lock-mem]" ;;
esac
