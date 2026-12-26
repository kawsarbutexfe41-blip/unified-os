#!/bin/bash
# Emit an unambiguous boot verification marker on the serial console and the
# kernel log once the early boot has reached multi-user. Used by qemu-smoke.sh
# and the installed-system boot tests. On the live image it also records the
# boot result in /run/unifiedos/boot-result.
set -u

TTY="${UNIFIED_MARKER_TTY:-/dev/ttyS0}"
mkdir -p /run/unifiedos 2>/dev/null || true

emit() {
    printf '%s\n' "$*" > "$TTY" 2>/dev/null || true
    /usr/bin/logger -t unified-boot-marker "$*" 2>/dev/null || true
}

fail() {
    printf 'UNIFIED_OS_BOOT_FAILED reason=%s\n' "$*" > /run/unifiedos/boot-result 2>/dev/null || true
    emit "UNIFIED_OS_BOOT_FAILED reason=$*"
    exit 1
}

[ -d /run/systemd/system ] || fail "systemd-not-running"
[ -x /usr/lib/systemd/systemd ] || [ -x /lib/systemd/systemd ] || fail "systemd-missing"
[ -d /usr/lib/systemd ] || fail "systemd-units-missing"
[ -d /run/dbus ] || [ -S /run/dbus/system_bus_socket ] || fail "dbus-missing"

for bin in /usr/bin/horizon-shell /usr/bin/horizon-greeter /usr/bin/horizon-session \
           /usr/bin/horizon-greeter-session /usr/bin/labwc /usr/bin/cage; do
    [ -x "$bin" ] || fail "missing-binary:$(basename "$bin")"
done

for f in /etc/greetd/config.toml /etc/xdg/labwc/rc.xml /etc/xdg/labwc/autostart \
         /etc/os-release /etc/pam.d/greetd; do
    [ -s "$f" ] || fail "missing-config:$f"
done

grep -q 'UNIFIED OS' /etc/os-release || fail "os-release-not-unified"
grep -q 'horizon-greeter-session' /etc/greetd/config.toml || fail "greetd-config-invalid"

if systemctl is-enabled greetd.service >/dev/null 2>&1 || \
   systemctl is-active greetd.service >/dev/null 2>&1; then
    :
else
    fail "greetd-not-enabled"
fi

echo "ok" > /run/unifiedos/boot-result 2>/dev/null || true
emit "UNIFIED_OS_BOOT_OK kernel=$(uname -r) system=$(grep -m1 '^PRETTY_NAME=' /etc/os-release | cut -d= -f2- | tr -d '"')"
exit 0
