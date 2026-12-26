#!/usr/bin/env bash
# Assemble the owner-facing evidence artifact directory (artifacts/bundle/) from the
# build and test outputs. Missing required files are reported; the workflow uploads
# whatever evidence exists even on test failure.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
BUNDLE="$ROOT/artifacts/bundle"
mkdir -p "$BUNDLE/logs" "$BUNDLE/reports" "$BUNDLE/tests"

ISO_NAME="UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso"
require() {
  if [ -s "$1" ]; then
    note_name="$(basename "$1")"
    echo "[collect] OK $note_name"
  else
    echo "[collect] MISSING required evidence: $1"
    return 1
  fi
}
missing=0

copy_if() { [ -f "$1" ] && cp -f "$1" "$2" || true; }

copy_if "dist/$ISO_NAME" "$BUNDLE/$ISO_NAME"
copy_if "dist/$ISO_NAME.sha256" "$BUNDLE/$ISO_NAME.sha256"
copy_if "dist/PACKAGE-MANIFEST.txt" "$BUNDLE/PACKAGE-MANIFEST.txt"
copy_if "dist/THIRD_PARTY_NOTICES.txt" "$BUNDLE/THIRD_PARTY_NOTICES.txt"
copy_if "artifacts/PACKAGE-MANIFEST.txt" "$BUNDLE/package-manifest.txt"
copy_if "artifacts/build-metadata.txt" "$BUNDLE/build-metadata.txt"
copy_if "artifacts/live-image-check.txt" "$BUNDLE/live-image-check.txt"
copy_if "artifacts/toolchain-versions.txt" "$BUNDLE/toolchain-versions.txt"
copy_if "artifacts/ci-status.env" "$BUNDLE/ci-status.txt"
copy_if "artifacts/qemu-smoke-results.md" "$BUNDLE/qemu-smoke-results.md"
copy_if "artifacts/qemu-smoke-results.json" "$BUNDLE/qemu-smoke-results.json"
for f in logs/lb-config.log logs/lb-build.log logs/desktop-build.log logs/apt-setup.log \
         logs/qemu-bios.log logs/qemu-uefi.log logs/test-desktop.log logs/test-installer.log \
         logs/test-performance.log logs/installer-install-bios.log logs/installer-installed-bios.log \
         logs/installer-install-uefi.log logs/installer-installed-uefi.log \
         logs/perf-2048.log logs/perf-4096.log; do
  [ -f "artifacts/$f" ] && cp -f "artifacts/$f" "$BUNDLE/logs/$(basename "$f")" || true
done
for f in artifacts/desktop-test-results.json reports/desktop-test-results.md \
         artifacts/installer-test-results.json reports/INSTALLER_TEST_REPORT.md \
         artifacts/performance-results.json reports/PERFORMANCE_REPORT.md; do
  [ -f "$f" ] && cp -f "$f" "$BUNDLE/tests/$(basename "$f")" || true
done

# Primary required files for the owner-facing artifact (only enforced if build succeeded).
if [ -s "dist/$ISO_NAME" ]; then
  cp -f "artifacts/logs/lb-build.log" "$BUNDLE/build.log" 2>/dev/null || : > "$BUNDLE/build.log"
  [ -s "$BUNDLE/build.log" ] || cp -f "artifacts/logs/build-iso-driver.log" "$BUNDLE/build.log" 2>/dev/null || true
  # Top-level names are the documented artifact contract; logs/ keeps all build logs too.
  copy_if "artifacts/logs/qemu-bios.log" "$BUNDLE/qemu-bios.log"
  copy_if "artifacts/logs/qemu-uefi.log" "$BUNDLE/qemu-uefi.log"
  for f in "$BUNDLE/$ISO_NAME" "$BUNDLE/$ISO_NAME.sha256" "$BUNDLE/package-manifest.txt" \
           "$BUNDLE/build.log" "$BUNDLE/qemu-bios.log" "$BUNDLE/qemu-uefi.log" \
           "$BUNDLE/live-image-check.txt"; do
    require "$f" || missing=$((missing + 1))
  done
fi

# Human-readable listing with hashes.
(cd "$BUNDLE" && find . -maxdepth 2 -type f -not -name SHA256SUMS.txt -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS.txt 2>/dev/null || true)
echo "[collect] bundle directory: $BUNDLE"
ls -la "$BUNDLE" "$BUNDLE/logs" 2>/dev/null || true
if [ "$missing" -gt 0 ]; then
  echo "[collect] WARNING: $missing required evidence file(s) missing"
  exit 1
fi
exit 0
