#!/usr/bin/env bash
# Build the UNIFIED OS Desktop Evaluation ISO with Debian live-build and collect build
# metadata. Must run on Debian 13 (trixie) as root inside the pinned build container.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LB_DIR="$ROOT/config/live-build"
DIST_DIR="$ROOT/dist"
LOG_DIR="$ROOT/artifacts/logs"
mkdir -p "$DIST_DIR" "$LOG_DIR"

ISO_NAME="UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso"
DOWNSTREAM_ISO="$DIST_DIR/$ISO_NAME"

SNAPSHOT_DEBIAN="${SNAPSHOT_DEBIAN:-20261218T000000Z}"
CONTAINER_IMAGE="${CONTAINER_IMAGE:-debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c}"
GIT_COMMIT="${GIT_COMMIT:-$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)}"
BUILD_UTC="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

{
  echo "Unified OS Desktop Evaluation ISO build metadata"
  echo "build_utc=$BUILD_UTC"
  echo "git_commit=$GIT_COMMIT"
  echo "container_image=$CONTAINER_IMAGE"
  echo "debian_snapshot=$SNAPSHOT_DEBIAN"
  echo "hostname=$(hostname)"
  echo "uname=$(uname -a)"
  echo "live_build_version=$(dpkg-query -W -f='${Version}' live-build 2>/dev/null || echo unknown)"
  echo "debootstrap_version=$(dpkg-query -W -f='${Version}' debootstrap 2>/dev/null || echo unknown)"
  echo "rustc_version=$(rustc --version 2>/dev/null || echo unknown)"
  echo "cargo_version=$(cargo --version 2>/dev/null || echo unknown)"
  echo "xorriso_version=$(dpkg-query -W -f='${Version}' xorriso 2>/dev/null || echo unknown)"
  echo "squashfs_tools_version=$(dpkg-query -W -f='${Version}' squashfs-tools 2>/dev/null || echo unknown)"
  echo "qemu_version=$(dpkg-query -W -f='${Version}' qemu-system-x86 2>/dev/null || echo unknown)"
} > "$ROOT/artifacts/build-metadata.txt"

cd "$LB_DIR"
echo "[build-iso] cleaning previous live-build state"
lb clean --purge >/dev/null 2>&1 || true

echo "[build-iso] running lb config"
lb config 2>&1 | tee "$LOG_DIR/lb-config.log"

echo "[build-iso] running lb build"
lb build 2>&1 | tee "$LOG_DIR/lb-build.log"

# live-build writes live-image-amd64.hybrid.iso; locate it explicitly.
BUILT_ISO=""
for candidate in live-image-amd64.hybrid.iso binary/live-image-amd64.hybrid.iso binary/live.iso; do
  if [ -f "$LB_DIR/$candidate" ]; then
    BUILT_ISO="$LB_DIR/$candidate"
    break
  fi
done
if [ -z "$BUILT_ISO" ]; then
  BUILT_ISO="$(find "$LB_DIR" -maxdepth 2 -name '*.iso' -type f | head -n 1 || true)"
fi
if [ -z "$BUILT_ISO" ] || [ ! -s "$BUILT_ISO" ]; then
  echo "[build-iso] ERROR: no ISO produced by live-build" >&2
  exit 1
fi

cp -f "$BUILT_ISO" "$DOWNSTREAM_ISO"
chmod 0644 "$DOWNSTREAM_ISO"
(cd "$DIST_DIR" && sha256sum "$ISO_NAME" > "$ISO_NAME.sha256")
ISO_SIZE="$(stat -c '%s' "$DOWNSTREAM_ISO")"
ISO_SHA256="$(sha256sum "$DOWNSTREAM_ISO" | awk '{print $1}')"
{
  echo "iso_source=$BUILT_ISO"
  echo "iso_name=$ISO_NAME"
  echo "iso_size_bytes=$ISO_SIZE"
  echo "iso_sha256=$ISO_SHA256"
  echo "iso_generated_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
} >> "$ROOT/artifacts/build-metadata.txt"

# Package manifest + license inventory + "no non-free firmware" check.
bash "$ROOT/scripts/generate-package-manifest.sh"
bash "$ROOT/scripts/generate-license-inventory.sh"
OUT="$ROOT/artifacts/live-image-check.txt" bash "$ROOT/scripts/verify-live-image.sh" "$DOWNSTREAM_ISO" "$LB_DIR/chroot"

echo "[build-iso] built $DOWNSTREAM_ISO ($ISO_SIZE bytes) sha256=$ISO_SHA256"
