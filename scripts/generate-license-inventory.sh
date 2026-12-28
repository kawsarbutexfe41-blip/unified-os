#!/usr/bin/env bash
# Generate a dependency license inventory from the built chroot's package copyright
# metadata. Full license texts remain on the image under /usr/share/doc/<pkg>/copyright.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CHROOT_DIR="${CHROOT_DIR:-$ROOT/config/live-build/chroot}"
OUT_DIR="$ROOT/artifacts"
mkdir -p "$OUT_DIR"

STATUS="$CHROOT_DIR/var/lib/dpkg/status"
if [ ! -f "$STATUS" ]; then
  echo "[license-inventory] ERROR: dpkg status not found under $CHROOT_DIR" >&2
  exit 1
fi

OUT="$OUT_DIR/THIRD_PARTY_NOTICES.txt"
{
  echo "UNIFIED OS Desktop Evaluation 1.0 AMD64 — Third-Party License Inventory"
  echo "Generated UTC: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "Source: installed dpkg packages and /usr/share/doc/<package>/copyright metadata"
  echo
  echo "UNIFIED OS first-party source is GPL-3.0-or-later (see LICENSE). Every third-party"
  echo "package retains its own license; full texts are installed on the image under"
  echo "/usr/share/doc/<package>/copyright. This inventory is generated from the image's"
  echo "actual package set and is not legal advice."
  echo
  echo "Format: package<TAB>version<TAB>license-summary<TAB>copyright-file-on-image"
  echo
  dpkg-query --admindir="$CHROOT_DIR/var/lib/dpkg" -W \
    -f='${Package}\t${Version}\t${Architecture}\t${Status}\n' 2>/dev/null \
    | awk -F'\t' '$4 ~ /install ok installed/ {print $1"\t"$2}' | sort | while IFS=$'\t' read -r pkg ver; do
        cp_file="$CHROOT_DIR/usr/share/doc/$pkg/copyright"
        lic="unknown"
        if [ -f "$cp_file" ]; then
          # Prefer the first machine-readable "License:" field.
          first="$(grep -m1 -E '^License:[[:space:]]*' "$cp_file" 2>/dev/null | sed -E 's/^License:[[:space:]]*//' || true)"
          if [ -n "$first" ]; then
            lic="$first"
          else
            lic="see copyright file"
          fi
          have="yes"
        else
          have="missing"
        fi
        lic="$(printf '%s' "$lic" | tr '\t' ' ' | cut -c1-120)"
        printf '%s\t%s\t%s\t%s\n' "$pkg" "$ver" "$lic" "$have"
      done
  echo
  echo "## Adapted third-party material (not a Debian package)"
  echo "LineageOS for PC device tree (Apache-2.0, Copyright 2026 Mateus Seiboth):"
  echo "keyboard hwdb record, Surface Go phantom-keyboard release, sleep-mode preference"
  echo "and zram/map-count tuning values adapted into UNIFIED OS. Full license text:"
  echo "LICENSES/Apache-2.0.txt (source repository) and"
  echo "/usr/share/doc/unified-os/LICENSES/Apache-2.0.txt (installed image)."
  echo "Scope and exclusions: docs/ANDROID_LINEAGE_PC_INTEGRATION.md in the source repository."
  echo
  echo "Bundled third-party font:"
  echo "Comfortaa variable font (SIL Open Font License 1.1, Copyright 2011 The Comfortaa Project Authors,"
  echo "Reserved Font Name \"Comfortaa\"), installed at"
  echo "/usr/share/fonts/truetype/comfortaa/Comfortaa-VariableFont_wght.ttf. Full license text:"
  echo "LICENSES/Comfortaa-OFL.txt (source repository) and"
  echo "/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt (installed image)."
} > "$OUT"
cp -f "$OUT" "$ROOT/dist/THIRD_PARTY_NOTICES.txt"
echo "[license-inventory] wrote $OUT ($(grep -vc '^#' "$OUT") packages)"
