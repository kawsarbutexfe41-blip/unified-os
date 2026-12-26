#!/usr/bin/env bash
# Entry point executed as root inside the digest-pinned Debian trixie container on a
# GitHub-hosted runner. Installs build dependencies, builds the desktop + ISO, runs
# automated tests, and records all evidence under artifacts/.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
mkdir -p artifacts/logs dist

SNAPSHOT_DEBIAN="${SNAPSHOT_DEBIAN:-20261121T225354Z}"
SNAPSHOT_SECURITY="${SNAPSHOT_SECURITY:-$SNAPSHOT_DEBIAN}"
CONTAINER_IMAGE="${CONTAINER_IMAGE:-debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c}"
export CONTAINER_IMAGE

# snapshot.debian.org keeps the original signed InRelease files, whose Valid-Until
# window has usually elapsed by the time a pinned snapshot is built. Signature and
# package-hash verification stay enabled; only the age check is disabled for the
# immutable snapshot.
APT_SNAPSHOT_OPTS=(-o Acquire::Check-Valid-Until=false)

reset_apt_sources() {
  mkdir -p /etc/apt/sources.list.d
  rm -f /etc/apt/sources.list.d/*.list /etc/apt/sources.list.d/*.sources /etc/apt/sources.list
}

bootstrap_ca_certificates() {
  if [ -s /etc/ssl/certs/ca-certificates.crt ]; then
    return 0
  fi
  echo "[ci] ca-certificates missing; bootstrapping from pinned snapshot over HTTP (APT verifies signed metadata)"
  reset_apt_sources
  cat > /etc/apt/sources.list <<EOF
deb [signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] http://snapshot.debian.org/archive/debian/${SNAPSHOT_DEBIAN}/ trixie main
EOF
  apt-get "${APT_SNAPSHOT_OPTS[@]}" update || return 1
  DEBIAN_FRONTEND=noninteractive apt-get "${APT_SNAPSHOT_OPTS[@]}" install -y --no-install-recommends ca-certificates || return 1
  [ -s /etc/ssl/certs/ca-certificates.crt ] || return 1
}

configure_apt_snapshot() {
  echo "[ci] configuring controlled APT snapshot $SNAPSHOT_DEBIAN"
  reset_apt_sources
  cat > /etc/apt/sources.list <<EOF
deb [signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] https://snapshot.debian.org/archive/debian/${SNAPSHOT_DEBIAN}/ trixie main contrib
deb [signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] https://snapshot.debian.org/archive/debian/${SNAPSHOT_DEBIAN}/ trixie-updates main contrib
deb [signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] https://snapshot.debian.org/archive/debian-security/${SNAPSHOT_SECURITY}/ trixie-security main contrib
EOF
  apt-get "${APT_SNAPSHOT_OPTS[@]}" update || return 1
}

install_build_deps() {
  echo "[ci] installing build/test dependencies"
  DEBIAN_FRONTEND=noninteractive apt-get "${APT_SNAPSHOT_OPTS[@]}" install -y --no-install-recommends \
    ca-certificates git curl python3 xz-utils file \
    live-build debootstrap xorriso squashfs-tools dosfstools gdisk parted mtools \
    grub-efi-amd64 grub-efi-amd64-bin grub-efi-amd64-signed shim-signed grub-pc-bin grub-common \
    syslinux syslinux-common extlinux isolinux \
    ovmf qemu-system-x86 qemu-utils \
    build-essential pkg-config rustc cargo \
    libgtk-4-dev libgtk4-layer-shell-dev \
    librust-gtk4-dev librust-gtk4-layer-shell-dev librust-glib-dev librust-gio-dev librust-gdk4-dev \
    librust-serde-dev librust-serde-json-dev librust-libc-dev || return 1
  {
    echo "container_image=$CONTAINER_IMAGE"
    echo "debian_snapshot=$SNAPSHOT_DEBIAN"
    echo "debian_security_snapshot=$SNAPSHOT_SECURITY"
    echo "installed_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    for p in live-build debootstrap xorriso squashfs-tools dosfstools gdisk parted mtools \
             grub-efi-amd64 grub-efi-amd64-signed shim-signed grub-pc-bin ovmf qemu-system-x86 \
             rustc cargo libgtk-4-dev libgtk4-layer-shell-dev librust-gtk4-dev librust-gtk4-layer-shell-dev; do
      printf '%s\t%s\n' "$p" "$(dpkg-query -W -f='${Version}' "$p" 2>/dev/null || echo unknown)"
    done
  } > artifacts/toolchain-versions.txt
}

if ! bootstrap_ca_certificates 2>&1 | tee artifacts/logs/apt-bootstrap.log; then
  echo "BUILD=FAILED reason=ca-certificates-bootstrap" > artifacts/ci-status.env
  exit 1
fi
if ! configure_apt_snapshot 2>&1 | tee artifacts/logs/apt-setup.log; then
  echo "BUILD=FAILED reason=apt-update" > artifacts/ci-status.env
  exit 1
fi
if ! install_build_deps >> artifacts/logs/apt-setup.log 2>&1; then
  echo "BUILD=FAILED reason=apt-install" > artifacts/ci-status.env
  exit 1
fi

build_rc=0
bash scripts/build-desktop.sh 2>&1 | tee artifacts/logs/build-desktop-driver.log || build_rc=$?
if [ "$build_rc" -eq 0 ]; then
  bash scripts/build-iso.sh 2>&1 | tee artifacts/logs/build-iso-driver.log || build_rc=$?
fi
if [ "$build_rc" -ne 0 ]; then
  echo "BUILD=FAILED reason=build rc=$build_rc" > artifacts/ci-status.env
  echo "TESTS=NOT_TESTED reason=build-failed" >> artifacts/ci-status.env
  exit 1
fi
echo "BUILD=PASSED" > artifacts/ci-status.env

# Test stages. Each records PASSED/FAILED/SKIPPED/NOT TESTED evidence and logs even on failure.
overall_rc=0
run_stage() {
  local name="$1" script="$2"
  if [ ! -f "$script" ]; then
    echo "$name=NOT_TESTED reason=script-missing" >> artifacts/ci-status.env
    echo "[ci] $name script missing: $script"
    return 0
  fi
  local rc=0
  bash "$script" 2>&1 | tee "artifacts/logs/$name-driver.log" || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "$name=PASSED" >> artifacts/ci-status.env
  else
    echo "$name=FAILED exit=$rc" >> artifacts/ci-status.env
    overall_rc=1
  fi
}

run_stage qemu_smoke scripts/qemu-smoke.sh
run_stage desktop_tests scripts/test-desktop.sh
run_stage installer_tests scripts/test-installer.sh
run_stage performance_tests scripts/test-performance.sh

# Build the owner-facing ISO name/side files are already in dist/. Assemble evidence.
bash scripts/collect-evidence.sh 2>&1 | tee artifacts/logs/collect-evidence.log || overall_rc=1

if [ "$overall_rc" -ne 0 ]; then
  echo "TESTS=FAILED" >> artifacts/ci-status.env
  exit 1
fi
echo "TESTS=PASSED" >> artifacts/ci-status.env
exit 0
