#!/usr/bin/env bash
# Produce PACKAGE-MANIFEST.txt from the built live chroot's dpkg database.
# Fails if the chroot package set contains excluded non-free firmware packages.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CHROOT_DIR="${CHROOT_DIR:-$ROOT/config/live-build/chroot}"
OUT_DIR="$ROOT/artifacts"
mkdir -p "$OUT_DIR"

if [ ! -f "$CHROOT_DIR/var/lib/dpkg/status" ]; then
  echo "[package-manifest] ERROR: dpkg status not found under $CHROOT_DIR" >&2
  exit 1
fi

MANIFEST="$OUT_DIR/PACKAGE-MANIFEST.txt"
{
  echo "# UNIFIED OS Desktop Evaluation 1.0 AMD64 package manifest"
  echo "# Generated UTC: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "# Source: dpkg database of the live-build chroot"
  echo "# Format: package<TAB>version<TAB>architecture<TAB>status"
  dpkg-query --admindir="$CHROOT_DIR/var/lib/dpkg" -W \
    -f='${Package}\t${Version}\t${Architecture}\t${Status}\n' 2>/dev/null \
    | sort
} > "$MANIFEST"
cp -f "$MANIFEST" "$ROOT/dist/PACKAGE-MANIFEST.txt"

# Fail the build if any non-free firmware package slipped in. The archive areas are
# main+contrib only, so this is a defence-in-depth assertion.
FORBIDDEN_RE='^(firmware-.*|intel-microcode|amd64-microcode|.*-firmware)$'
BAD="$(awk -F'\t' '!/^#/ && $4 ~ /install ok installed/ {print $1}' "$MANIFEST" | grep -E "$FORBIDDEN_RE" || true)"
if [ -n "$BAD" ]; then
  echo "[package-manifest] ERROR: forbidden non-free firmware packages installed:" >&2
  echo "$BAD" >&2
  exit 1
fi
if ! awk -F'\t' '!/^#/ && $1=="live-boot" && $4 ~ /install ok installed/ {found=1} END{exit(found?0:1)}' "$MANIFEST"; then
  echo "[package-manifest] ERROR: live-boot is not installed in the image" >&2
  exit 1
fi
if ! awk -F'\t' '!/^#/ && $1=="live-config" && $4 ~ /install ok installed/ {found=1} END{exit(found?0:1)}' "$MANIFEST"; then
  echo "[package-manifest] ERROR: live-config is not installed in the image" >&2
  exit 1
fi
echo "[package-manifest] wrote $MANIFEST ($(grep -vc '^#' "$MANIFEST") packages); no non-free firmware packages found"
