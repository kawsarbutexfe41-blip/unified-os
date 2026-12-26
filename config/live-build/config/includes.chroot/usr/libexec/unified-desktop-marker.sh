#!/bin/bash
# Report on the serial console when the graphical sign-in greeter is running
# (UNIFIED_OS_DESKTOP_OK) and when a signed-in user's desktop shell is running
# (UNIFIED_OS_SESSION_OK). Used by qemu-smoke.sh and installed-system tests.
set -u

TTY="${UNIFIED_MARKER_TTY:-/dev/ttyS0}"
GREETER_TIMEOUT="${UNIFIED_GREETER_TIMEOUT:-300}"
SESSION_TIMEOUT="${UNIFIED_SESSION_TIMEOUT:-21600}"

emit() {
    printf '%s\n' "$*" > "$TTY" 2>/dev/null || true
    /usr/bin/logger -t unified-desktop-marker "$*" 2>/dev/null || true
}

running() {
    # comm is limited to 15 characters; "horizon-greeter" is exactly 15.
    pgrep -x "$1" >/dev/null 2>&1
}

deadline=$(( $(date +%s) + GREETER_TIMEOUT ))
while [ "$(date +%s)" -lt "$deadline" ]; do
    if running horizon-greeter; then
        break
    fi
    sleep 2
done

if running horizon-greeter; then
    emit "UNIFIED_OS_DESKTOP_OK greeter=running"
else
    emit "UNIFIED_OS_DESKTOP_FAILED reason=greeter-not-running-after-${GREETER_TIMEOUT}s"
    exit 1
fi

deadline=$(( $(date +%s) + SESSION_TIMEOUT ))
while [ "$(date +%s)" -lt "$deadline" ]; do
    if running horizon-shell; then
        emit "UNIFIED_OS_SESSION_OK shell=running"
        # Test VMs that attach a disk labelled UNIFIEDPERF get in-guest memory
        # measurements written to the serial console (see unified-perf-probe.sh).
        if [ -b /dev/disk/by-label/UNIFIEDPERF ] && [ -x /usr/libexec/unified-perf-probe.sh ]; then
            /usr/libexec/unified-perf-probe.sh || emit "UNIFIED_PERF_PROBE_FAILED"
        fi
        exit 0
    fi
    sleep 3
done

emit "UNIFIED_OS_SESSION_TIMEOUT reason=no-session-within-${SESSION_TIMEOUT}s"
exit 0
