#!/usr/bin/env bash
# UNIFIED OS automated installer test.
#
# Boots the live evaluation ISO in QEMU with:
#   * a disposable QCOW2 target disk (never a host disk),
#   * a small FAT disk labelled UNIFIEDAUTO containing autoinstall.conf,
# and lets the image's own unattended trigger run horizon-install-engine.
# The live VM powers itself off after installing. The installed QCOW2 disk is
# then booted (BIOS and UEFI) to verify: boot marker, serial login prompt, the
# graphical greeter, signing in through the real greeter (QEMU sendkey), and the
# desktop session marker.
#
# Outputs:
#   artifacts/installer-test-results.json
#   reports/INSTALLER_TEST_REPORT.md
#   artifacts/logs/installer-install-<mode>.log, installer-installed-<mode>.log
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
ISO="${ISO:-$ROOT/dist/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso}"
LOGS="$ROOT/artifacts/logs"
WORK="$ROOT/artifacts/installer-work"
OUT_JSON="$ROOT/artifacts/installer-test-results.json"
OUT_MD="$ROOT/reports/INSTALLER_TEST_REPORT.md"
mkdir -p "$LOGS" "$ROOT/artifacts" "$ROOT/reports"
rm -rf "$WORK"
mkdir -p "$WORK"
RESULTS_TSV="$WORK/results.tsv"
: > "$RESULTS_TSV"

# shellcheck source=scripts/lib-qemu.sh
source "$ROOT/scripts/lib-qemu.sh"

MODES="${INSTALLER_MODES:-bios uefi}"
QEMU_BIN="${QEMU_BIN:-qemu-system-x86_64}"
DISK_GB="${INSTALLER_DISK_GB:-16}"
TEST_USER="tester"
TEST_PASS="Testpass123"
TEST_HOST="unified-test"
qemu_detect_accel
if [ "$ACCEL" = "kvm" ]; then
    INSTALL_TIMEOUT="${INSTALL_TIMEOUT:-1500}"
    BOOT_TIMEOUT="${BOOT_TIMEOUT:-600}"
    SESSION_TIMEOUT="${SESSION_TIMEOUT:-180}"
else
    INSTALL_TIMEOUT="${INSTALL_TIMEOUT:-3000}"
    BOOT_TIMEOUT="${BOOT_TIMEOUT:-1500}"
    SESSION_TIMEOUT="${SESSION_TIMEOUT:-300}"
fi
SIGNIN_SETTLE="${SIGNIN_SETTLE:-$([ "$ACCEL" = kvm ] && echo 5 || echo 20)}"
GENERATED_UTC="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

write_not_tested() {
    local reason="$1"
    python3 - "$OUT_JSON" "$OUT_MD" "$GENERATED_UTC" "$reason" "$ACCEL" "$ACCEL_NOTE" <<'PY'
import json, sys
out_json, out_md, gen, reason, accel, note = sys.argv[1:7]
data = {"generated_utc": gen, "result": "NOT TESTED", "reason": reason, "accel": accel, "accel_note": note, "modes": {}}
with open(out_json, "w") as f:
    json.dump(data, f, indent=2)
with open(out_md, "w") as f:
    f.write("# UNIFIED OS Installer Test Report\n\n")
    f.write(f"Generated: {gen}\n\n")
    f.write(f"**Result: NOT TESTED** — {reason}\n\n")
    f.write(f"Acceleration: {accel} ({note})\n\n")
    f.write("No installer run was executed, so no installer or installed-system test is marked passed.\n")
PY
}

if [ ! -s "$ISO" ]; then
    write_not_tested "ISO not found: $ISO"
    echo "[test-installer] ERROR: ISO not found: $ISO" >&2
    exit 1
fi
if ! command -v "$QEMU_BIN" >/dev/null 2>&1 || ! command -v qemu-img >/dev/null 2>&1; then
    write_not_tested "qemu-system-x86_64 / qemu-img not installed"
    echo "[test-installer] ERROR: QEMU is not installed" >&2
    exit 1
fi
for tool in mkfs.vfat mcopy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        write_not_tested "required tool missing: $tool (dosfstools/mtools)"
        echo "[test-installer] ERROR: missing $tool" >&2
        exit 1
    fi
done

make_trigger() {
    local dir="$1" img="$1/trigger.img" conf="$1/autoinstall.conf"
    qemu_make_fat_image "$img" 4 UNIFIEDAUTO
    cat > "$conf" <<EOF
TARGET=/dev/vda
HOSTNAME=$TEST_HOST
USERNAME=$TEST_USER
FULLNAME=UNIFIED OS Tester
PASSWORD=$TEST_PASS
LOCALE=en_US.UTF-8
TIMEZONE=UTC
KEYBOARD=us
EOF
    qemu_copy_into_fat "$img" "$conf" autoinstall.conf
}

sanitize_note() {
    printf '%s' "$1" | tr '|\t\r\n' '    ' | cut -c1-300
}

run_mode() {
    local mode="$1"
    local dir="$WORK/$mode"
    mkdir -p "$dir"
    local install_log="$LOGS/installer-install-$mode.log"
    local boot_log="$LOGS/installer-installed-$mode.log"
    : > "$install_log"; : > "$boot_log"
    local disk="$dir/disk.qcow2" trigger="$dir/trigger.img"
    local FW_ARGS=()
    local note="" install_status="NOT TESTED" install_passed=0 install_secs=0
    local boot_status="NOT TESTED" boot_passed=0 login_prompt=0 greeter_ok=0 session_passed=0 boot_secs=0 session_secs=0

    echo "[test-installer] mode=$mode accel=$ACCEL: preparing disposable QCOW2 disk (${DISK_GB} GiB)"
    qemu-img create -f qcow2 "$disk" "${DISK_GB}G" >/dev/null
    make_trigger "$dir"
    if ! qemu_fw_args "$mode" "$dir" FW_ARGS; then
        note="firmware files for $mode are unavailable"
        printf '%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s\n' "$mode" "$install_status" "$install_passed" "$install_secs" "$boot_status" "$boot_passed" "$login_prompt" "$greeter_ok" "$session_passed" "$boot_secs" "$session_secs" "$(sanitize_note "$note")" >> "$RESULTS_TSV"
        return 0
    fi

    # ---------------- Phase 1: unattended install from the live ISO ----------------
    echo "[test-installer] mode=$mode: booting live ISO and waiting for unattended install (timeout ${INSTALL_TIMEOUT}s)"
    "$QEMU_BIN" -name "unified-install-$mode" -accel "$ACCEL" -cpu "$CPU" -m 3072 -smp 4 \
        -display none -monitor "unix:$dir/mon.sock,server=on,wait=off" \
        -serial "file:$install_log" -no-reboot \
        "${FW_ARGS[@]}" -boot d \
        -drive "file=$ISO,media=cdrom,readonly=on,format=raw" \
        -drive "file=$disk,if=virtio,format=qcow2" \
        -drive "file=$trigger,if=virtio,format=raw" \
        >"$dir/install-qemu.out" 2>&1 &
    local qpid=$!
    local t0; t0="$(date +%s)"
    while kill -0 "$qpid" 2>/dev/null; do
        if grep -q 'UNIFIED_AUTOINSTALL_DONE' "$install_log" 2>/dev/null; then
            echo "[test-installer] mode=$mode: install reported DONE, waiting for guest poweroff"
            break
        fi
        if grep -q 'UNIFIED_AUTOINSTALL_FAILED' "$install_log" 2>/dev/null; then
            echo "[test-installer] mode=$mode: install reported FAILED"
            sleep 3
            break
        fi
        if [ $(( $(date +%s) - t0 )) -ge "$INSTALL_TIMEOUT" ]; then
            note="install timed out after ${INSTALL_TIMEOUT}s"
            echo "[test-installer] mode=$mode: $note"
            break
        fi
        sleep 5
    done
    # Give the guest up to 90s to power off cleanly after DONE/FAILED.
    local i
    for ((i = 0; i < 30; i++)); do
        kill -0 "$qpid" 2>/dev/null || break
        grep -qE 'UNIFIED_AUTOINSTALL_DONE|UNIFIED_AUTOINSTALL_FAILED' "$install_log" 2>/dev/null || break
        sleep 3
    done
    qemu_stop "$qpid" 10
    install_secs=$(( $(date +%s) - t0 ))

    # QEMU's serial file uses CRLF line endings; strip CR so end-anchored
    # marker checks match the engine's log lines.
    local install_norm="$dir/install.normalized.log"
    tr -d '\r' < "$install_log" > "$install_norm" 2>/dev/null || : > "$install_norm"

    if grep -q '^UNIFIED_AUTOINSTALL_DONE' "$install_norm" 2>/dev/null && \
       grep -qE '^AUTO\|DONE$' "$install_norm" 2>/dev/null && \
       grep -qE '^AUTO\|STEP\|100\|' "$install_norm" 2>/dev/null && \
       ! grep -qE '^AUTO\|ERROR\|' "$install_norm" 2>/dev/null; then
        install_status="PASSED"; install_passed=1
        echo "[test-installer] mode=$mode: install PASSED in ${install_secs}s"
    else
        install_status="FAILED"; install_passed=0
        local reason
        reason="$(grep -m1 -E 'UNIFIED_AUTOINSTALL_FAILED|^AUTO\|ERROR\||^ERROR\|' "$install_log" 2>/dev/null || true)"
        [ -n "$reason" ] || reason="timeout-or-missing-DONE-marker"
        note="install: $reason"
        echo "[test-installer] mode=$mode: install FAILED ($reason)"
        printf '%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s\n' "$mode" "$install_status" "$install_passed" "$install_secs" "$boot_status" "$boot_passed" "$login_prompt" "$greeter_ok" "$session_passed" "$boot_secs" "$session_secs" "$(sanitize_note "$note")" >> "$RESULTS_TSV"
        return 0
    fi

    # ---------------- Phase 2: boot the installed disk ----------------
    echo "[test-installer] mode=$mode: booting installed disk (timeout ${BOOT_TIMEOUT}s)"
    rm -f "$dir/boot-mon.sock"
    if ! qemu_fw_args "$mode" "$dir" FW_ARGS; then
        note="install passed; firmware unavailable for installed boot"
        printf '%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s\n' "$mode" "$install_status" "$install_passed" "$install_secs" "$boot_status" "$boot_passed" "$login_prompt" "$greeter_ok" "$session_passed" "$boot_secs" "$session_secs" "$(sanitize_note "$note")" >> "$RESULTS_TSV"
        return 0
    fi
    "$QEMU_BIN" -name "unified-installed-$mode" -accel "$ACCEL" -cpu "$CPU" -m 2048 -smp 2 \
        -display none -monitor "unix:$dir/boot-mon.sock,server=on,wait=off" \
        -serial "file:$boot_log" -no-reboot \
        "${FW_ARGS[@]}" \
        -drive "file=$disk,if=virtio,format=qcow2" \
        >"$dir/boot-qemu.out" 2>&1 &
    local bpid=$!
    local bt0; bt0="$(date +%s)"
    while kill -0 "$bpid" 2>/dev/null; do
        if grep -q 'UNIFIED_OS_DESKTOP_OK' "$boot_log" 2>/dev/null && \
           grep -q 'UNIFIED_OS_BOOT_OK' "$boot_log" 2>/dev/null; then
            break
        fi
        if grep -qE 'UNIFIED_OS_BOOT_FAILED|UNIFIED_OS_DESKTOP_FAILED' "$boot_log" 2>/dev/null; then
            break
        fi
        if [ $(( $(date +%s) - bt0 )) -ge "$BOOT_TIMEOUT" ]; then
            note="${note:+$note; }installed boot timed out after ${BOOT_TIMEOUT}s"
            break
        fi
        sleep 3
    done
    boot_secs=$(( $(date +%s) - bt0 ))
    grep -q 'UNIFIED_OS_BOOT_OK' "$boot_log" 2>/dev/null && boot_set=1 || boot_set=0
    grep -q "$TEST_HOST login:" "$boot_log" 2>/dev/null && login_prompt=1 || login_prompt=0
    grep -q 'UNIFIED_OS_DESKTOP_OK' "$boot_log" 2>/dev/null && greeter_ok=1 || greeter_ok=0
    if [ "$boot_set" -eq 1 ] && [ "$login_prompt" -eq 1 ] && [ "$greeter_ok" -eq 1 ]; then
        boot_passed=1; boot_status="PASSED"
    else
        boot_status="FAILED"
        grep -m1 -E 'UNIFIED_OS_BOOT_FAILED|UNIFIED_OS_DESKTOP_FAILED' "$boot_log" 2>/dev/null >/dev/null && note="${note:+$note; }$(grep -m1 -E 'UNIFIED_OS_BOOT_FAILED|UNIFIED_OS_DESKTOP_FAILED' "$boot_log" 2>/dev/null)"
    fi
    echo "[test-installer] mode=$mode: installed boot=$boot_status boot_ok=$boot_set login_prompt=$login_prompt greeter=$greeter_ok (${boot_secs}s)"

    # ---------------- Phase 3: sign in through the real greeter ----------------
    if [ "$boot_passed" -eq 1 ] && kill -0 "$bpid" 2>/dev/null; then
        echo "[test-installer] mode=$mode: signing in through the greeter via QEMU sendkey as $TEST_USER"
        # Give the greeter window time to appear and take keyboard focus (slower under TCG).
        sleep "$SIGNIN_SETTLE"
        qemu_type "$dir/boot-mon.sock" "${TEST_USER}"$'\n' 170 || note="${note:+$note; }sendkey-username-failed"
        sleep 2
        qemu_type "$dir/boot-mon.sock" "${TEST_PASS}"$'\n' 170 || note="${note:+$note; }sendkey-password-failed"
        local st0; st0="$(date +%s)"
        if qemu_wait_log "$boot_log" 'UNIFIED_OS_SESSION_OK' "$SESSION_TIMEOUT" "$bpid"; then
            session_passed=1
        else
            note="${note:+$note; }session did not start within ${SESSION_TIMEOUT}s"
        fi
        session_secs=$(( $(date +%s) - st0 ))
        echo "[test-installer] mode=$mode: installed desktop session=$session_passed (${session_secs}s)"
    else
        note="${note:+$note; }session test skipped because installed boot failed"
    fi
    qemu_stop "$bpid" 5

    printf '%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s\n' "$mode" "$install_status" "$install_passed" "$install_secs" "$boot_status" "$boot_passed" "$login_prompt" "$greeter_ok" "$session_passed" "$boot_secs" "$session_secs" "$(sanitize_note "$note")" >> "$RESULTS_TSV"
}

for mode in $MODES; do
    run_mode "$mode"
done

python3 - "$RESULTS_TSV" "$OUT_JSON" "$OUT_MD" "$GENERATED_UTC" "$ACCEL" "$ACCEL_NOTE" "$ISO" "$DISK_GB" <<'PY'
import json, os, sys
tsv, out_json, out_md, gen, accel, note, iso, disk_gb = sys.argv[1:9]
modes = {}
for line in open(tsv, encoding="utf-8"):
    line = line.rstrip("\n")
    if not line:
        continue
    p = line.split("|")
    while len(p) < 12:
        p.append("")
    mode = p[0]
    modes[mode] = {
        "install_status": p[1], "install_passed": bool(int(p[2] or 0)), "install_seconds": int(p[3] or 0),
        "installed_boot_status": p[4], "installed_boot_passed": bool(int(p[5] or 0)),
        "login_prompt_ok": bool(int(p[6] or 0)), "greeter_ok": bool(int(p[7] or 0)),
        "session_passed": bool(int(p[8] or 0)), "boot_seconds": int(p[9] or 0),
        "session_seconds": int(p[10] or 0), "note": p[11],
    }
all_passed = bool(modes) and all(
    m["install_passed"] and m["installed_boot_passed"] and m["session_passed"] for m in modes.values())
all_not_tested = bool(modes) and all(m["install_status"] == "NOT TESTED" for m in modes.values())
result = "NOT TESTED" if all_not_tested else ("PASSED" if all_passed else "FAILED")
data = {
    "generated_utc": gen, "result": result, "accel": accel, "accel_note": note,
    "iso": iso, "disposable_disk_gb": disk_gb,
    "method": "Unattended install from live ISO to disposable QCOW2 disk via UNIFIEDAUTO trigger; installed disk then booted and signed in through the real greeter.",
    "modes": modes,
}
with open(out_json, "w") as f:
    json.dump(data, f, indent=2)
with open(out_md, "w") as f:
    f.write("# UNIFIED OS Installer Test Report\n\n")
    f.write(f"Generated: {gen}\n\n")
    f.write(f"**Overall result: {result}**\n\n")
    f.write(f"- ISO: `{os.path.basename(iso)}`\n- Acceleration: **{accel.upper()}** — {note}\n")
    f.write(f"- Target disk: disposable QCOW2 file ({disk_gb} GiB) created under `artifacts/installer-work/`; no host disk was used.\n")
    f.write("- Method: live ISO boots with a FAT disk labelled `UNIFIEDAUTO` holding `autoinstall.conf`; `unified-autoinstall.service` runs `/usr/bin/horizon-install-engine`, then powers off. The installed disk is booted in the same firmware mode, and the test signs in through the real greetd greeter using QEMU `sendkey`.\n\n")
    f.write("| Firmware | Install | Install time | Installed boot | Boot marker | Serial login prompt | Greeter | Greeter sign-in → desktop session | Session time | Notes |\n")
    f.write("|---|---|---|---|---|---|---|---|---|---|\n")
    for mode in ("bios", "uefi"):
        if mode not in modes:
            f.write(f"| {mode.upper()} | NOT TESTED | — | NOT TESTED | — | — | — | NOT TESTED | — | mode not selected |\n")
            continue
        m = modes[mode]
        f.write("| {} | {} | {}s | {} | {} | {} | {} | {} | {}s | {} |\n".format(
            mode.upper(), m["install_status"], m["install_seconds"], m["installed_boot_status"],
            m["installed_boot_passed"], m["login_prompt_ok"], m["greeter_ok"],
            "PASSED" if m["session_passed"] else "FAILED", m["session_seconds"], m["note"] or "—"))
    f.write("\n## Evidence logs\n\n")
    for mode in ("bios", "uefi"):
        if mode in modes:
            f.write(f"- `artifacts/logs/installer-install-{mode}.log` (live install serial console, including the engine log lines prefixed `AUTO|`)\n")
            f.write(f"- `artifacts/logs/installer-installed-{mode}.log` (installed-system serial console)\n")
    f.write("\n## Notes\n\n")
    f.write("- `Login prompt` checks the serial getty prompt `<hostname> login:` on ttyS0.\n")
    f.write("- `Greeter` checks `UNIFIED_OS_DESKTOP_OK` (the GTK4 greeter process is running under the greetd/cage session).\n")
    f.write("- The sign-in step types the test account name and password into the real greeter (US keyboard via QEMU monitor `sendkey`) and waits for `UNIFIED_OS_SESSION_OK` from `unified-desktop-marker.service`, which proves PAM authentication through greetd, `/usr/bin/horizon-session`, labwc, and `horizon-shell` started.\n")
    f.write("- Under TCG software emulation all timings are slow and are not performance measurements; memory and pass/fail outcomes are unaffected.\n")
    f.write("- Every other installer/desktop scenario not listed here is NOT TESTED by this script.\n")
print("RESULT=" + result)
sys.exit(0 if result == "PASSED" else 1)
PY
rc=$?
if [ "$rc" -eq 0 ]; then
    echo "[test-installer] PASSED"
else
    echo "[test-installer] FAILED (see $OUT_MD)"
fi
exit "$rc"
