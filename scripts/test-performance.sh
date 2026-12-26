#!/usr/bin/env bash
# UNIFIED OS memory performance test.
#
# Boots the live evaluation ISO in QEMU with 2048 MiB and 4096 MiB RAM, signs in
# at the real greeter as the live user (user / live) via QEMU sendkey, and lets
# the in-guest probe (unified-perf-probe.sh, triggered by a FAT disk labelled
# UNIFIEDPERF) measure:
#   * idle desktop memory split into PSS / RSS / kernel / cache / available / used
#   * each first-party application's PSS/RSS launched one at a time
# All measurements are written to the serial console and parsed by
# scripts/perf_report.py into artifacts/performance-results.json and
# reports/PERFORMANCE_REPORT.md.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
ISO="${ISO:-$ROOT/dist/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso}"
LOGS="$ROOT/artifacts/logs"
WORK="$ROOT/artifacts/performance-work"
TSV="$WORK/results.tsv"
OUT_JSON="$ROOT/artifacts/performance-results.json"
OUT_MD="$ROOT/reports/PERFORMANCE_REPORT.md"
mkdir -p "$LOGS" "$WORK" "$ROOT/artifacts" "$ROOT/reports"
: > "$TSV"

# shellcheck source=scripts/lib-qemu.sh
source "$ROOT/scripts/lib-qemu.sh"
qemu_detect_accel
GENERATED_UTC="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
QEMU_BIN="${QEMU_BIN:-qemu-system-x86_64}"
# Wait after the greeter process appears so its window is mapped and focused
# before the QEMU sendkey sign-in (GTK start-up is slower under TCG).
SIGNIN_SETTLE="${SIGNIN_SETTLE:-$([ "$ACCEL" = kvm ] && echo 5 || echo 20)}"

finish() {
    local rc
    python3 "$ROOT/scripts/perf_report.py" --tsv "$TSV" --out-json "$OUT_JSON" --out-md "$OUT_MD" \
        --generated "$GENERATED_UTC" --accel "$ACCEL" --accel-note "$ACCEL_NOTE"
    rc=$?
    if [ "$rc" -eq 0 ]; then
        echo "[test-performance] PASSED"
    else
        echo "[test-performance] FAILED (see $OUT_MD)"
    fi
    exit "$rc"
}

if [ ! -s "$ISO" ]; then
    echo "[test-performance] ERROR: ISO not found: $ISO" >&2
    finish
fi
if ! command -v "$QEMU_BIN" >/dev/null 2>&1 || ! command -v qemu-img >/dev/null 2>&1; then
    echo "[test-performance] ERROR: QEMU is not installed" >&2
    finish
fi
for tool in mkfs.vfat mcopy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "[test-performance] ERROR: required tool missing: $tool" >&2
        finish
    fi
done

VMS="${PERF_VMS:-2048 4096}"
if [ "$ACCEL" = "kvm" ]; then
    BOOT_TIMEOUT="${PERF_BOOT_TIMEOUT:-600}"
    SESSION_TIMEOUT="${PERF_SESSION_TIMEOUT:-180}"
    PROBE_TIMEOUT="${PERF_PROBE_TIMEOUT:-480}"
else
    BOOT_TIMEOUT="${PERF_BOOT_TIMEOUT:-1800}"
    SESSION_TIMEOUT="${PERF_SESSION_TIMEOUT:-300}"
    PROBE_TIMEOUT="${PERF_PROBE_TIMEOUT:-1800}"
fi

sanitize_note() {
    printf '%s' "$1" | tr '|\t\r\n' '    ' | cut -c1-300
}

run_vm() {
    local mem="$1" dir="$WORK/$mem"
    rm -rf "$dir"; mkdir -p "$dir"
    local log="$LOGS/perf-$mem.log"; : > "$log"
    local img="$dir/perf.img"
    qemu_make_fat_image "$img" 4 UNIFIEDPERF
    printf 'unified-perf-probe\n' > "$dir/perfprobe"
    qemu_copy_into_fat "$img" "$dir/perfprobe" perfprobe

    local FW_ARGS=()
    qemu_fw_args bios "$dir" FW_ARGS
    local boot_ok=0 session_ok=0 probe_end=0 note=""

    echo "[test-performance] VM ${mem} MiB accel=$ACCEL: booting live ISO (boot timeout ${BOOT_TIMEOUT}s)"
    "$QEMU_BIN" -name "unified-perf-$mem" -accel "$ACCEL" -cpu "$CPU" -m "$mem" -smp 2 \
        -display none -monitor "unix:$dir/mon.sock,server=on,wait=off" \
        -serial "file:$log" -no-reboot \
        "${FW_ARGS[@]}" -boot d \
        -drive "file=$ISO,media=cdrom,readonly=on,format=raw" \
        -drive "file=$img,if=virtio,format=raw" \
        >"$dir/qemu.out" 2>&1 &
    local qpid=$!
    local t0; t0="$(date +%s)"

    if qemu_wait_log "$log" 'UNIFIED_OS_DESKTOP_OK' "$BOOT_TIMEOUT" "$qpid"; then
        boot_ok=1
        echo "[test-performance] VM ${mem} MiB: greeter ready, signing in as user"
        sleep "$SIGNIN_SETTLE"
        qemu_type "$dir/mon.sock" "user"$'\n' 170 || note="${note:+$note; }sendkey-username-failed"
        sleep 2
        qemu_type "$dir/mon.sock" "live"$'\n' 170 || note="${note:+$note; }sendkey-password-failed"
        if qemu_wait_log "$log" 'UNIFIED_OS_SESSION_OK' "$SESSION_TIMEOUT" "$qpid"; then
            session_ok=1
            echo "[test-performance] VM ${mem} MiB: desktop session running, waiting for in-guest probe (timeout ${PROBE_TIMEOUT}s)"
            if qemu_wait_log "$log" 'UNIFIED_PERF_END' "$PROBE_TIMEOUT" "$qpid"; then
                probe_end=1
            else
                note="${note:+$note; }probe did not finish within ${PROBE_TIMEOUT}s"
            fi
        else
            note="${note:+$note; }desktop session did not start within ${SESSION_TIMEOUT}s"
        fi
    else
        local why
        why="$(grep -m1 -E 'UNIFIED_OS_BOOT_FAILED|UNIFIED_OS_DESKTOP_FAILED|Kernel panic' "$log" 2>/dev/null || true)"
        note="greeter not ready within ${BOOT_TIMEOUT}s${why:+: $why}"
    fi
    local elapsed=$(( $(date +%s) - t0 ))
    echo "[test-performance] VM ${mem} MiB: boot_ok=$boot_ok session_ok=$session_ok probe_end=$probe_end elapsed=${elapsed}s"
    qemu_stop "$qpid" 5
    printf '%s|%s|%s|%s|%s|%s|%s\n' "$mem" "$boot_ok" "$session_ok" "$probe_end" "$elapsed" "$log" "$(sanitize_note "$note")" >> "$TSV"
}

for mem in $VMS; do
    run_vm "$mem"
done
finish
