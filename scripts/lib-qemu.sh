#!/usr/bin/env bash
# Shared QEMU helpers for UNIFIED OS automated tests. Source this file from
# test-installer.sh / test-performance.sh. Never touches host disks: every test
# disk is a disposable file under artifacts/.

# Decide acceleration. KVM is used when /dev/kvm is usable; otherwise TCG with
# honest labelling. FORCE_TCG=1 forces software emulation.
qemu_detect_accel() {
    if [ "${FORCE_TCG:-0}" = "1" ]; then
        ACCEL="tcg"; CPU="max"
    elif [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
        ACCEL="kvm"; CPU="host"
    else
        ACCEL="tcg"; CPU="max"
    fi
    export ACCEL CPU
    if [ "$ACCEL" = "kvm" ]; then
        ACCEL_NOTE="KVM hardware virtualization"
    else
        ACCEL_NOTE="TCG software emulation (not a performance benchmark; memory figures are unaffected by CPU emulation)"
    fi
    export ACCEL_NOTE
}

# Find OVMF firmware files. Prints "code|vars" on success.
qemu_ovmf_pair() {
    local code="" vars="" c v
    for c in /usr/share/OVMF/OVMF_CODE_4M.fd /usr/share/OVMF/OVMF_CODE.fd /usr/share/ovmf/OVMF.fd; do
        [ -f "$c" ] && code="$c" && break
    done
    for v in /usr/share/OVMF/OVMF_VARS_4M.fd /usr/share/OVMF/OVMF_VARS.fd /usr/share/ovmf/OVMF_VARS.fd; do
        [ -f "$v" ] && vars="$v" && break
    done
    [ -n "$code" ] && [ -n "$vars" ] || return 1
    printf '%s|%s\n' "$code" "$vars"
}

# Create an empty FAT filesystem image with a volume label.
# usage: qemu_make_fat_image <image> <size_mb> <label>
qemu_make_fat_image() {
    local img="$1" size_mb="$2" label="$3"
    rm -f "$img"
    truncate -s "${size_mb}M" "$img"
    mkfs.vfat -n "$label" "$img" >/dev/null
}

# Copy a host file into a FAT image.
# usage: qemu_copy_into_fat <image> <host_file> <fat_name>
qemu_copy_into_fat() {
    mcopy -o -i "$1" "$2" "::/$3"
}

# Wait until a PID exits, a log matches a pattern, or a timeout expires.
# usage: qemu_wait_log <logfile> <extended-regex> <timeout_s> [pid]
# Returns 0 when the pattern matched, 1 on timeout or early exit without match.
qemu_wait_log() {
    local log="$1" pattern="$2" timeout="$3" pid="${4:-}" start now
    start="$(date +%s)"
    while :; do
        if [ -f "$log" ] && grep -qE "$pattern" "$log" 2>/dev/null; then
            return 0
        fi
        if [ -n "$pid" ] && ! kill -0 "$pid" 2>/dev/null; then
            [ -f "$log" ] && grep -qE "$pattern" "$log" 2>/dev/null && return 0
            return 1
        fi
        now="$(date +%s)"
        [ $((now - start)) -ge "$timeout" ] && return 1
        sleep 3
    done
}

# Stop a QEMU process: wait a little for a clean exit, then terminate/kill.
# usage: qemu_stop <pid> [grace_seconds]
qemu_stop() {
    local pid="$1" grace="${2:-15}" i
    if ! kill -0 "$pid" 2>/dev/null; then
        wait "$pid" 2>/dev/null || true
        return 0
    fi
    for ((i = 0; i < grace; i += 3)); do
        kill -0 "$pid" 2>/dev/null || break
        sleep 1
    done
    if kill -0 "$pid" 2>/dev/null; then
        kill "$pid" 2>/dev/null || true
        sleep 2
        kill -9 "$pid" 2>/dev/null || true
    fi
    wait "$pid" 2>/dev/null || true
}

# Type text into the guest through the QEMU monitor (PS/2 keyboard).
# usage: qemu_type <monitor_sock> <text> [delay_ms]
qemu_type() {
    local sock="$1" text="$2" delay="${3:-140}"
    python3 "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/qemu-sendkey.py" \
        "$sock" --delay-ms "$delay" --text "$text"
}

# Boot the installed/live VM with a given firmware mode.
# usage: qemu_fw_args <bios|uefi> <dir> <array_name>
# Fills the named array with firmware-specific QEMU arguments. For UEFI a private
# copy of OVMF_VARS is created at <dir>/OVMF_VARS_<tag>.fd so NVRAM is never shared.
qemu_fw_args() {
    local mode="$1" dir="$2" pair code vars
    eval "$3=()"
    case "$mode" in
        bios)
            eval "$3=(-machine pc -vga std)"
            ;;
        uefi)
            if ! pair="$(qemu_ovmf_pair)"; then
                echo "[lib-qemu] OVMF firmware files not found (install ovmf)" >&2
                return 1
            fi
            code="${pair%%|*}"
            vars="${pair#*|}"
            rm -f "$dir/OVMF_VARS.fd"
            cp "$vars" "$dir/OVMF_VARS.fd"
            eval "$3=(-machine q35 -vga std -drive if=pflash,format=raw,readonly=on,file=$code -drive if=pflash,format=raw,file=$dir/OVMF_VARS.fd)"
            ;;
        *)
            echo "[lib-qemu] unknown firmware mode: $mode" >&2
            return 1
            ;;
    esac
}
