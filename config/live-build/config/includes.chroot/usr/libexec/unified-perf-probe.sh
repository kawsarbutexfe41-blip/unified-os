#!/bin/bash
# UNIFIED OS in-guest performance probe (runs as root inside the live QEMU VM).
# Started by unified-desktop-marker.sh after a signed-in desktop shell is running,
# ONLY when a disk labelled UNIFIEDPERF is attached (test VMs only).
#
# Reports memory in separate, clearly labelled components to the serial console:
#   PSS (proportional set size) per process and summed for user-space / session
#   RSS, /proc/meminfo totals (MemTotal, MemAvailable, Used = MemTotal-Available,
#   Buffers/Cached/SReclaimable/Shmem), kernel (Slab/KernelStack/PageTables) and
#   swap. Then launches each first-party application once, waits for it to
#   settle, records its PSS/RSS, closes it, and repeats.
#
# Lines are prefixed UNIFIED_PERF_ and end with UNIFIED_PERF_END.
set -u

TTY="${UNIFIED_MARKER_TTY:-/dev/ttyS0}"
SETTLE="${UNIFIED_PERF_SETTLE:-20}"
APP_SETTLE="${UNIFIED_PERF_APP_SETTLE:-10}"
LIVE_USER="${UNIFIED_PERF_USER:-user}"

OUT() { printf '%s\n' "$*" > "$TTY" 2>/dev/null || true; }

mem_kb() { awk -v k="$1" '$1==k":" {print $2; exit}' /proc/meminfo; }
pss_of() { awk '/^Pss:/ {print $2; exit}' "/proc/$1/smaps_rollup" 2>/dev/null || echo 0; }
rss_of() { awk '/^Rss:/ {print $2; exit}' "/proc/$1/smaps_rollup" 2>/dev/null || echo 0; }

collect() {
    local tag="$1" mt mf ma buff cached sre shmem slab kstack pt swt swf
    mt="$(mem_kb MemTotal)"; mf="$(mem_kb MemFree)"; ma="$(mem_kb MemAvailable)"
    buff="$(mem_kb Buffers)"; cached="$(mem_kb Cached)"; sre="$(mem_kb SReclaimable)"; shmem="$(mem_kb Shmem)"
    slab="$(mem_kb Slab)"; kstack="$(mem_kb KernelStack)"; pt="$(mem_kb PageTables)"
    swt="$(mem_kb SwapTotal)"; swf="$(mem_kb SwapFree)"
    OUT "UNIFIED_PERF_${tag}_MEMTOTAL_KB=$mt"
    OUT "UNIFIED_PERF_${tag}_MEMFREE_KB=$mf"
    OUT "UNIFIED_PERF_${tag}_MEMAVAILABLE_KB=$ma"
    OUT "UNIFIED_PERF_${tag}_USED_KB=$((mt - ma))"
    OUT "UNIFIED_PERF_${tag}_BUFFERS_KB=$buff"
    OUT "UNIFIED_PERF_${tag}_CACHED_KB=$cached"
    OUT "UNIFIED_PERF_${tag}_SRECLAIMABLE_KB=$sre"
    OUT "UNIFIED_PERF_${tag}_SHMEM_KB=$shmem"
    OUT "UNIFIED_PERF_${tag}_KERNEL_SLAB_KB=$slab"
    OUT "UNIFIED_PERF_${tag}_KERNELSTACK_KB=$kstack"
    OUT "UNIFIED_PERF_${tag}_PAGETABLES_KB=$pt"
    OUT "UNIFIED_PERF_${tag}_SWAPTOTAL_KB=$swt"
    OUT "UNIFIED_PERF_${tag}_SWAPFREE_KB=$swf"
    OUT "UNIFIED_PERF_${tag}_KERNEL_CACHE_KB=$((buff + cached + sre))"

    local total_pss=0 user_pss=0 user_rss=0 session_pss=0 count=0
    local rows="" d pid uid comm pss rss cg
    for d in /proc/[0-9]*; do
        pid="${d#/proc/}"
        [ -r "$d/smaps_rollup" ] || continue
        pss="$(awk '/^Pss:/ {print $2; exit}' "$d/smaps_rollup" 2>/dev/null || true)"
        [ -n "$pss" ] || continue
        rss="$(awk '/^Rss:/ {print $2; exit}' "$d/smaps_rollup" 2>/dev/null || true)"
        [ -n "$rss" ] || rss=0
        uid="$(awk '/^Uid:/ {print $2; exit}' "$d/status" 2>/dev/null || echo 0)"
        comm="$(awk '/^Name:/ {print $2; exit}' "$d/status" 2>/dev/null || echo unknown)"
        total_pss=$((total_pss + pss))
        count=$((count + 1))
        if [ "${uid:-0}" != "0" ]; then
            user_pss=$((user_pss + pss))
            user_rss=$((user_rss + rss))
        fi
        cg="$(cat "$d/cgroup" 2>/dev/null || true)"
        case "$cg" in
            *"/user.slice/"*) session_pss=$((session_pss + pss)) ;;
        esac
        rows="${rows}${pss} ${rss} ${pid} ${uid:-0} ${comm}"$'\n'
    done
    OUT "UNIFIED_PERF_${tag}_PROC_COUNT=$count"
    OUT "UNIFIED_PERF_${tag}_TOTAL_PSS_KB=$total_pss"
    OUT "UNIFIED_PERF_${tag}_USERSPACE_PSS_KB=$user_pss"
    OUT "UNIFIED_PERF_${tag}_USERSPACE_RSS_KB=$user_rss"
    OUT "UNIFIED_PERF_${tag}_SESSION_CGROUP_PSS_KB=$session_pss"

    local n=0
    while read -r pss rss pid uid comm; do
        [ -n "${pss:-}" ] || continue
        OUT "UNIFIED_PERF_${tag}_PROC $pid $uid $pss $rss $comm"
        n=$((n + 1))
        [ "$n" -ge 20 ] && break
    done < <(printf '%s' "$rows" | sort -rn -k1,1)
}

OUT "UNIFIED_PERF_BEGIN"
OUT "UNIFIED_PERF_MEMTOTAL_KB=$(mem_kb MemTotal)"
OUT "UNIFIED_PERF_MODE=$(/usr/bin/horizon-perf-set --get 2>/dev/null || echo desktop-lite)"
OUT "UNIFIED_PERF_KERNEL=$(uname -r)"
OUT "UNIFIED_PERF_KERNEL_CMDLINE=$(tr '\n' ' ' < /proc/cmdline)"
if [ -x /usr/sbin/zramctl ] || command -v zramctl >/dev/null 2>&1; then
    OUT "UNIFIED_PERF_ZRAM=$(zramctl --noheadings --bytes 2>/dev/null | tr '\n' ';' || true)"
else
    OUT "UNIFIED_PERF_ZRAM=none(zramctl-absent)"
fi

UID_NUM="$(id -u "$LIVE_USER" 2>/dev/null || echo 1000)"
# On the live evaluation image the session autostart opens the installer window
# automatically for the live user. Close it before sampling so the "idle"
# measurement reflects the bare desktop; the installer is relaunched and measured
# below together with the other first-party applications.
pkill -u "$UID_NUM" -f '^/usr/bin/horizon-installer$' 2>/dev/null || true
sleep 2

sleep "$SETTLE"
collect "IDLE"

# --- per-application measurements ------------------------------------------------
SHELL_PID="$(pgrep -u "$UID_NUM" -x horizon-shell 2>/dev/null | head -n1 || true)"
if [ -z "$SHELL_PID" ] || [ ! -r "/proc/$SHELL_PID/environ" ]; then
    OUT "UNIFIED_PERF_APPS=SKIPPED reason=shell-environ-unavailable"
    collect "POST"
    OUT "UNIFIED_PERF_END"
    exit 0
fi

get_env() {
    tr '\0' '\n' < "/proc/$SHELL_PID/environ" 2>/dev/null | sed -n "s/^$1=//p" | head -n1
}
XDG_RUNTIME_DIR="$(get_env XDG_RUNTIME_DIR)"; [ -n "$XDG_RUNTIME_DIR" ] || XDG_RUNTIME_DIR="/run/user/$UID_NUM"
WAYLAND_DISPLAY="$(get_env WAYLAND_DISPLAY)"; [ -n "$WAYLAND_DISPLAY" ] || WAYLAND_DISPLAY="wayland-0"
DBUS_ADDR="$(get_env DBUS_SESSION_BUS_ADDRESS)"
HOMEDIR="$(get_env HOME)"; [ -n "$HOMEDIR" ] || HOMEDIR="/home/$LIVE_USER"
USER_LANG="$(get_env LANG)"; [ -n "$USER_LANG" ] || USER_LANG="C.UTF-8"
OUT "UNIFIED_PERF_APPS_BEGIN user=$LIVE_USER uid=$UID_NUM runtime=$XDG_RUNTIME_DIR display=$WAYLAND_DISPLAY"

APPS="files terminal editor viewer archive browser appcenter compat taskman sysinfo diagnostics settings installer spotlight clipboard health webapps wallpaper welcome"
for app in $APPS; do
    bin="/usr/bin/horizon-$app"
    if [ ! -x "$bin" ]; then
        OUT "UNIFIED_PERF_APP $app 0 0 failed-missing-binary"
        continue
    fi
    runuser -u "$LIVE_USER" -- env -i \
        HOME="$HOMEDIR" \
        USER="$LIVE_USER" LOGNAME="$LIVE_USER" \
        PATH=/usr/local/bin:/usr/bin:/bin \
        LANG="$USER_LANG" \
        XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
        WAYLAND_DISPLAY="$WAYLAND_DISPLAY" \
        DBUS_SESSION_BUS_ADDRESS="$DBUS_ADDR" \
        XDG_CURRENT_DESKTOP=UNIFIED-OS XDG_SESSION_TYPE=wayland \
        LIBGL_ALWAYS_SOFTWARE=1 \
        "$bin" </dev/null >/dev/null 2>&1 &
    sleep "$APP_SETTLE"
    apid="$(pgrep -u "$UID_NUM" -f "^/usr/bin/horizon-$app\$" 2>/dev/null | head -n1 || true)"
    if [ -z "$apid" ]; then
        OUT "UNIFIED_PERF_APP $app 0 0 failed-not-running"
        continue
    fi
    apss="$(pss_of "$apid")"; arss="$(rss_of "$apid")"
    OUT "UNIFIED_PERF_APP $app $apss $arss ok pid=$apid"
    kill "$apid" 2>/dev/null || true
    sleep 1
    pkill -KILL -u "$UID_NUM" -f "^/usr/bin/horizon-$app\$" 2>/dev/null || true
    sleep 2
done
OUT "UNIFIED_PERF_APPS_END"

sleep 5
collect "POST"
OUT "UNIFIED_PERF_END"
