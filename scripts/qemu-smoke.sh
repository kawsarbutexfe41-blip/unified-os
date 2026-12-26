#!/usr/bin/env bash
# Boot the built ISO in QEMU (BIOS and UEFI) and capture serial logs + status.
# Uses KVM when /dev/kvm is usable, otherwise TCG (clearly recorded). Never claims a
# TCG result is a KVM/performance benchmark.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ISO="${1:-$ROOT/dist/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso}"
OUT_DIR="${2:-$ROOT/artifacts}"
LOG_DIR="$OUT_DIR/logs"
mkdir -p "$LOG_DIR"

if [ ! -s "$ISO" ]; then
  echo "[qemu-smoke] ERROR: ISO not found: $ISO" >&2
  exit 1
fi

# Decide acceleration. Allow forcing TCG for reproducible CI debugging.
if [ "${FORCE_TCG:-0}" = "1" ]; then
  ACCEL="tcg"; CPU="max"
elif [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
  ACCEL="kvm"; CPU="host"
else
  ACCEL="tcg"; CPU="max"
fi
if [ "$ACCEL" = "kvm" ]; then
  BOOT_TIMEOUT="${BOOT_TIMEOUT:-600}"
else
  BOOT_TIMEOUT="${BOOT_TIMEOUT:-1500}"
fi

QEMU_BIN="${QEMU_BIN:-qemu-system-x86_64}"
command -v "$QEMU_BIN" >/dev/null || { echo "[qemu-smoke] ERROR: $QEMU_BIN not installed" >&2; exit 1; }

run_mode() {
  local mode="$1" log="$2" extra_opts=()
  local tmpdir; tmpdir="$(mktemp -d)"
  : > "$log"
  local cmd=("$QEMU_BIN" -name "unified-$mode" -accel "$ACCEL" -cpu "$CPU" -m 2048 -smp 2
    -display none -monitor none -no-reboot -serial "file:$log")

  if [ "$mode" = "bios" ]; then
    cmd+=(-machine pc -vga std -boot d)
  else
    cmd+=(-machine q35 -vga std)
    local code="" vars=""
    for c in /usr/share/OVMF/OVMF_CODE_4M.fd /usr/share/OVMF/OVMF_CODE.fd /usr/share/ovmf/OVMF.fd; do
      [ -f "$c" ] && code="$c" && break
    done
    for v in /usr/share/OVMF/OVMF_VARS_4M.fd /usr/share/OVMF/OVMF_VARS.fd; do
      [ -f "$v" ] && vars="$v" && break
    done
    if [ -z "$code" ] || [ -z "$vars" ]; then
      echo "[qemu-smoke] ERROR: OVMF firmware files not found (install ovmf)" >&2
      return 2
    fi
    cp "$vars" "$tmpdir/OVMF_VARS.fd"
    cmd+=(-drive "if=pflash,format=raw,readonly=on,file=$code"
          -drive "if=pflash,format=raw,file=$tmpdir/OVMF_VARS.fd")
  fi
  cmd+=(-drive "file=$ISO,media=cdrom,readonly=on")

  echo "[qemu-smoke] mode=$mode accel=$ACCEL cpu=$CPU timeout=${BOOT_TIMEOUT}s" >&2
  printf '[qemu-smoke] command:' >&2; printf ' %q' "${cmd[@]}" >&2; echo >&2
  "${cmd[@]}" >"$tmpdir/qemu-stdout.log" 2>&1 &
  local qpid=$!
  local waited=0 status="timeout" marker_ok=0 login_ok=0 greeter_ok=0
  while kill -0 "$qpid" 2>/dev/null; do
    if grep -q 'UNIFIED_OS_DESKTOP_OK' "$log" 2>/dev/null && grep -q 'unified-os login:' "$log" 2>/dev/null; then
      marker_ok=1; greeter_ok=1; login_ok=1; status="passed"; break
    fi
    if grep -q 'UNIFIED_OS_BOOT_FAILED' "$log" 2>/dev/null; then
      # Give the failure marker a moment to flush, then stop.
      sleep 2; status="failed"; break
    fi
    sleep 2; waited=$((waited + 2))
    if [ "$waited" -ge "$BOOT_TIMEOUT" ]; then break; fi
  done
  if kill -0 "$qpid" 2>/dev/null; then
    kill "$qpid" 2>/dev/null || true
    sleep 2
    kill -9 "$qpid" 2>/dev/null || true
  fi
  wait "$qpid" 2>/dev/null || true

  grep -q 'UNIFIED_OS_BOOT_OK' "$log" 2>/dev/null && marker_ok=1 || true
  grep -q 'unified-os login:' "$log" 2>/dev/null && login_ok=1 || true
  grep -q 'UNIFIED_OS_DESKTOP_OK' "$log" 2>/dev/null && greeter_ok=1 || true
  if [ "$marker_ok" -eq 1 ] && [ "$login_ok" -eq 1 ] && [ "$greeter_ok" -eq 1 ]; then status="passed"; else
    if [ "$status" = "passed" ]; then status="failed"; fi
  fi
  # Append QEMU host stderr/stdout for diagnosis.
  { echo; echo "===== qemu stderr/stdout ====="; cat "$tmpdir/qemu-stdout.log" 2>/dev/null || true; } >> "$log"
  rm -rf "$tmpdir"

  echo "$mode|$status|$waited|$marker_ok|$login_ok|$greeter_ok|$ACCEL|$BOOT_TIMEOUT"
}

BIOS_RESULT="$(run_mode bios "$LOG_DIR/qemu-bios.log" || true)"
UEFI_RESULT="$(run_mode uefi "$LOG_DIR/qemu-uefi.log" || true)"
[ -s "$LOG_DIR/qemu-bios.log" ] || echo "no serial output captured" > "$LOG_DIR/qemu-bios.log"
[ -s "$LOG_DIR/qemu-uefi.log" ] || echo "no serial output captured" > "$LOG_DIR/qemu-uefi.log"
echo "$BIOS_RESULT" > "$OUT_DIR/.qemu-bios-result"
echo "$UEFI_RESULT" > "$OUT_DIR/.qemu-uefi-result"

python3 - "$BIOS_RESULT" "$UEFI_RESULT" "$OUT_DIR" <<'PY'
import json, sys, os, datetime
bios, uefi, out = sys.argv[1], sys.argv[2], sys.argv[3]
def parse(line):
    parts = line.strip().split("|")
    if len(parts) < 8:
        return {"mode": parts[0] if parts else "unknown", "status": "failed", "seconds": 0,
                "marker_ok": 0, "login_prompt_ok": 0, "greeter_ok": 0, "accel": "unknown", "timeout_s": 0}
    return {"mode": parts[0], "status": parts[1], "seconds": int(parts[2]), "marker_ok": bool(int(parts[3])),
            "login_prompt_ok": bool(int(parts[4])), "greeter_ok": bool(int(parts[5])),
            "accel": parts[6], "timeout_s": int(parts[7])}
res = {"generated_utc": datetime.datetime.utcnow().strftime("%Y-%m-%dT%H:%M:%SZ"),
       "tests": [parse(bios), parse(uefi)]}
# kvm vs tcg honest labeling
for t in res["tests"]:
    t["result_kind"] = "KVM" if t["accel"] == "kvm" else "TCG (software emulation; not a performance benchmark)"
with open(os.path.join(out, "qemu-smoke-results.json"), "w") as f:
    json.dump(res, f, indent=2)
with open(os.path.join(out, "qemu-smoke-results.md"), "w") as f:
    f.write("# QEMU BIOS/UEFI smoke test results\n\n")
    f.write(f"Generated: {res['generated_utc']}\n\n")
    f.write("Boot marker checks: `UNIFIED_OS_BOOT_OK`, serial login prompt (`unified-os login:`), and `UNIFIED_OS_DESKTOP_OK` (greeter process running).\n\n")
    f.write("| Mode | Result | Acceleration | Boot time (s) | Boot marker | Serial login prompt | Greeter running | Timeout (s) |\n")
    f.write("|---|---|---|---|---|---|---|---|\n")
    for t in res["tests"]:
        f.write(f"| {t['mode'].upper()} | {t['status'].upper()} | {t['result_kind']} | {t['seconds']} | {t['marker_ok']} | {t['login_prompt_ok']} | {t['greeter_ok']} | {t['timeout_s']} |\n")
    f.write("\nLogs: `logs/qemu-bios.log`, `logs/qemu-uefi.log`.\n")
PY

cat "$OUT_DIR/qemu-smoke-results.md"
if [ "$(echo "$BIOS_RESULT" | cut -d'|' -f2)" = "passed" ] && [ "$(echo "$UEFI_RESULT" | cut -d'|' -f2)" = "passed" ]; then
  exit 0
fi
exit 1
