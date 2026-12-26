#!/usr/bin/env bash
# Build the UNIFIED OS first-party Rust/GTK4 desktop binaries and stage them for live-build.
# Must run on Debian 13 (trixie) with rustc/cargo and librust-* dev packages installed.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DESKTOP_DIR="$ROOT/desktop"
STAGE_DIR="$ROOT/config/live-build/config/includes.chroot/usr/bin"
LOG_DIR="${LOG_DIR:-$ROOT/artifacts/logs}"
mkdir -p "$LOG_DIR"

echo "[build-desktop] rustc: $(rustc --version)"
echo "[build-desktop] cargo: $(cargo --version)"

# Debian ships Rust crate sources in /usr/share/cargo/registry. Use them offline for a
# reproducible build that does not fetch arbitrary crates from the network.
export CARGO_HOME="${CARGO_HOME:-/tmp/unified-cargo-home}"
mkdir -p "$CARGO_HOME"
if [ -d /usr/share/cargo/registry ]; then
  cat > "$CARGO_HOME/config.toml" <<'EOF'
[source.crates-io]
replace-with = "debian"

[source.debian]
directory = "/usr/share/cargo/registry"
EOF
  echo "[build-desktop] using Debian vendored crates at /usr/share/cargo/registry"
else
  echo "[build-desktop] WARNING: /usr/share/cargo/registry not present; cargo may need network access"
fi

cd "$DESKTOP_DIR"
CARGO_ARGS=(build --release --offline)
if [ -f Cargo.lock ]; then
  CARGO_ARGS+=(--locked)
else
  echo "[build-desktop] note: Cargo.lock not committed yet; resolution will be recorded after build"
fi
cargo "${CARGO_ARGS[@]}" 2>&1 | tee "$LOG_DIR/desktop-build.log"

# Stage every first-party binary. Cargo binary names are horizon-*.
# NOTE: do not delete "$STAGE_DIR"/horizon-* here: the same directory also holds
# hand-written first-party files from the config tree (horizon-session,
# horizon-greeter-session, horizon-install-engine) that must never be removed.
mkdir -p "$STAGE_DIR"
count=0
for bin in target/release/horizon-*; do
  [ -f "$bin" ] || continue
  case "$bin" in
    *.d|*.rlib|*.rmeta) continue ;;
  esac
  if [ -x "$bin" ]; then
    install -m 0755 "$bin" "$STAGE_DIR/"
    count=$((count + 1))
    echo "[build-desktop] staged $(basename "$bin")"
  fi
done
if [ "$count" -eq 0 ]; then
  echo "[build-desktop] ERROR: no horizon-* binaries were produced" >&2
  exit 1
fi
echo "[build-desktop] staged $count binaries into config/live-build/config/includes.chroot/usr/bin"
