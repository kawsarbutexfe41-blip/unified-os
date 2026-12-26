#!/bin/bash
# UNIFIED OS unattended installer — ONLY for automated tests on disposable QEMU
# QCOW2 disks. It runs when a disk labelled UNIFIEDAUTO (containing
# autoinstall.conf) is attached to the live system. It never runs on a normal
# live boot (the systemd unit is conditional on the UNIFIEDAUTO label) and the
# unit is not present in installed systems.
set -u

TTY="${UNIFIED_MARKER_TTY:-/dev/ttyS0}"
TRIGGER_LABEL="UNIFIEDAUTO"
TRIGGER_MNT="/mnt/unified-autoinstall"
ENGINE="/usr/bin/horizon-install-engine"

say() {
    printf '%s\n' "$*" > "$TTY" 2>/dev/null || true
    /usr/bin/logger -t unified-autoinstall "$*" 2>/dev/null || true
}

finish_fail() {
    say "UNIFIED_AUTOINSTALL_FAILED reason=$*"
    umount "$TRIGGER_MNT" 2>/dev/null || true
    sync
    sleep 2
    systemctl --no-block poweroff 2>/dev/null || true
    exit 1
}

say "UNIFIED_AUTOINSTALL_BEGIN"
[ -x "$ENGINE" ] || finish_fail "engine-missing"
[ -b "/dev/disk/by-label/$TRIGGER_LABEL" ] || finish_fail "trigger-disk-missing"

mkdir -p "$TRIGGER_MNT"
mount -o ro "/dev/disk/by-label/$TRIGGER_LABEL" "$TRIGGER_MNT" 2>/dev/null || finish_fail "trigger-mount-failed"
CONF="$TRIGGER_MNT/autoinstall.conf"
[ -f "$CONF" ] || finish_fail "config-missing"

CFG_TARGET=""; CFG_HOSTNAME=""; CFG_USERNAME=""; CFG_FULLNAME=""
CFG_LOCALE="en_US.UTF-8"; CFG_TIMEZONE="UTC"; CFG_KEYBOARD="us"; CFG_PASSWORD=""
while IFS= read -r line || [ -n "$line" ]; do
    line="${line%$'\r'}"
    case "$line" in ''|'#'*) continue ;; esac
    key="${line%%=*}"
    value="${line#*=}"
    case "$key" in
        TARGET) CFG_TARGET="$value" ;;
        HOSTNAME) CFG_HOSTNAME="$value" ;;
        USERNAME) CFG_USERNAME="$value" ;;
        FULLNAME) CFG_FULLNAME="$value" ;;
        LOCALE) CFG_LOCALE="$value" ;;
        TIMEZONE) CFG_TIMEZONE="$value" ;;
        KEYBOARD) CFG_KEYBOARD="$value" ;;
        PASSWORD) CFG_PASSWORD="$value" ;;
        *) say "UNIFIED_AUTOINSTALL_NOTE ignoring unknown config key '$key'" ;;
    esac
done < "$CONF"

umount "$TRIGGER_MNT" 2>/dev/null || true

[ -n "$CFG_TARGET" ] || finish_fail "config-target-missing"
[ -n "$CFG_HOSTNAME" ] || finish_fail "config-hostname-missing"
[ -n "$CFG_USERNAME" ] || finish_fail "config-username-missing"
[ -n "$CFG_PASSWORD" ] || finish_fail "config-password-missing"
[ "$CFG_TARGET" != "/dev/disk/by-label/$TRIGGER_LABEL" ] || finish_fail "target-is-trigger"

say "UNIFIED_AUTOINSTALL_TARGET target=$CFG_TARGET hostname=$CFG_HOSTNAME username=$CFG_USERNAME"

ENGINE_LOG="/tmp/unified-autoinstall-engine.log"
rm -f "$ENGINE_LOG"
printf '%s\n' "$CFG_PASSWORD" | "$ENGINE" \
    --target "$CFG_TARGET" \
    --hostname "$CFG_HOSTNAME" \
    --username "$CFG_USERNAME" \
    --fullname "${CFG_FULLNAME:-UNIFIED OS Test User}" \
    --locale "$CFG_LOCALE" \
    --timezone "$CFG_TIMEZONE" \
    --keyboard "$CFG_KEYBOARD" \
    --log "$ENGINE_LOG" \
    --unattended
rc=$?
unset CFG_PASSWORD
if [ "$rc" -ne 0 ]; then
    reason="$(grep -m1 '^ERROR|' "$ENGINE_LOG" 2>/dev/null | cut -d'|' -f2- || true)"
    finish_fail "engine-exit-$rc${reason:+:$reason}"
fi
if ! grep -q '^DONE$' "$ENGINE_LOG" 2>/dev/null; then
    finish_fail "engine-no-done-marker"
fi

# Keep the engine log on the serial console for test evidence (no secrets: the
# engine never logs the password).
say "UNIFIED_AUTOINSTALL_ENGINE_LOG_BEGIN"
while IFS= read -r logline; do
    say "AUTO|$logline"
done < "$ENGINE_LOG"
say "UNIFIED_AUTOINSTALL_ENGINE_LOG_END"
say "UNIFIED_AUTOINSTALL_DONE target=$CFG_TARGET"
sync
sleep 2
systemctl --no-block poweroff 2>/dev/null || /sbin/poweroff -f 2>/dev/null || true
exit 0
