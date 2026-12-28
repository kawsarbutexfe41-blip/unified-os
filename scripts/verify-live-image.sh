#!/usr/bin/env bash
# Verify that the built ISO is a genuine live image (not a mock-up or installer-only
# image) and record the check as evidence.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ISO="${1:?usage: verify-live-image.sh <iso> [chroot-dir]}"
CHROOT_DIR="${2:-$ROOT/config/live-build/chroot}"
OUT="${OUT:-artifacts/live-image-check.txt}"
# Resolve relative paths against the repository root, not the caller's cwd
# (build-iso.sh runs this from inside config/live-build).
case "$OUT" in
  /*) ;;
  *) OUT="$ROOT/$OUT" ;;
esac
mkdir -p "$(dirname "$OUT")"

fail=0
{
  echo "UNIFIED OS genuine live image verification"
  echo "UTC: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "ISO: $ISO"
  echo "ISO bytes: $(stat -c '%s' "$ISO")"
  echo
  echo "== ISO files (live boot + squashfs) =="
  listing="$(xorriso -indev "$ISO" -find / -type f 2>/dev/null | sort)"
  # xorriso wraps ISO paths in single quotes; strip them for stable matching.
  listing="${listing//\'/}"
  printf '%s\n' "$listing" | grep -E '^/(live/(vmlinuz|initrd|filesystem\.squashfs)|boot/grub/|isolinux/|EFI/|\.disk/)' | head -n 80 || true

  echo
  for need in '/live/filesystem.squashfs' '/boot/grub/grub.cfg' '/isolinux/isolinux.cfg' '/EFI/boot/'; do
    if printf '%s\n' "$listing" | grep -q "$need"; then
      echo "CHECK OK: ISO contains $need"
    else
      # EFI boot images may be inside /boot/grub/efi.img rather than an EFI/ tree.
      if [ "$need" = "/EFI/boot/" ] && printf '%s\n' "$listing" | grep -qE '/efi\.img$|/boot/grub/x86_64-efi/'; then
        echo "CHECK OK: ISO contains UEFI boot artifacts (efi.img / x86_64-efi)"
      else
        echo "CHECK MISSING: ISO contains $need"
        fail=1
      fi
    fi
  done

  echo
  echo "== Squashfs live root checks =="
  SQUASH_TMP="$(mktemp -d)"
  trap 'rm -rf "$SQUASH_TMP"' EXIT
  # xorriso can extract a single file from the ISO.
  xorriso -osirrox on -indev "$ISO" -extract /live/filesystem.squashfs "$SQUASH_TMP/filesystem.squashfs" >/dev/null 2>&1
  if [ -s "$SQUASH_TMP/filesystem.squashfs" ]; then
    echo "CHECK OK: extracted live/filesystem.squashfs ($(stat -c '%s' "$SQUASH_TMP/filesystem.squashfs") bytes)"
    unsquashfs -ll "$SQUASH_TMP/filesystem.squashfs" > "$SQUASH_TMP/listing.txt" 2>/dev/null || true
    for path in 'etc/os-release' 'usr/bin/horizon-shell' 'usr/bin/horizon-greeter' 'usr/bin/horizon-session' \
                'usr/bin/horizon-greeter-session' 'usr/bin/horizon-installer' 'usr/bin/horizon-install-engine' \
                'usr/bin/horizon-files' 'usr/bin/horizon-settings' 'usr/bin/horizon-appcenter' \
                'usr/bin/horizon-compat' 'usr/bin/horizon-diagnostics' \
                'usr/bin/horizon-spotlight' 'usr/bin/horizon-health' 'usr/bin/horizon-clipboard' \
                'usr/bin/horizon-webapps' 'usr/bin/horizon-wallpaper' 'usr/bin/horizon-welcome' \
                'usr/bin/horizon-file-handler' 'usr/bin/unified' 'usr/libexec/unified-tune.sh' \
                'usr/libexec/unified-boot-marker.sh' 'usr/libexec/unified-desktop-marker.sh' \
                'usr/libexec/unified-autoinstall.sh' \
                'etc/greetd/config.toml' 'etc/xdg/labwc/rc.xml' 'etc/xdg/labwc/autostart' \
                'etc/udev/hwdb.d/61-unified-keyboard.hwdb' \
                'usr/share/fonts/truetype/comfortaa/Comfortaa-VariableFont_wght.ttf' \
                'usr/share/doc/unified-os/LICENSES/Apache-2.0.txt' \
                'usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt' \
                'usr/share/doc/unified-os/copyright' \
                'etc/systemd/system/unified-boot-marker.service' \
                'etc/systemd/system/unified-desktop-marker.service' \
                'etc/systemd/system/unified-autoinstall.service' \
                'usr/share/applications/org.unifiedos.Files.desktop' \
                'usr/share/applications/org.unifiedos.Installer.desktop' \
                'usr/lib/systemd/systemd' 'usr/lib/systemd/system/greetd.service'; do
      if grep -qE "squashfs-root/$path$" "$SQUASH_TMP/listing.txt"; then
        echo "CHECK OK: squashfs contains /$path"
      else
        echo "CHECK MISSING: squashfs lacks /$path"
        fail=1
      fi
    done
    # Executable bits for the first-party scripts and binaries.
    for exe in 'usr/bin/horizon-shell' 'usr/bin/horizon-greeter' 'usr/bin/horizon-session' \
               'usr/bin/horizon-greeter-session' 'usr/bin/horizon-install-engine' \
               'usr/bin/horizon-installer' 'usr/bin/horizon-doctor' 'usr/bin/horizon-shot' \
               'usr/bin/horizon-boost' 'usr/bin/horizon-file-handler' 'usr/bin/unified' \
               'usr/libexec/unified-tune.sh' 'usr/libexec/unified-boot-marker.sh' \
               'usr/libexec/unified-autoinstall.sh' 'etc/xdg/labwc/autostart'; do
      if grep -qE "^-rwx.*squashfs-root/$exe$" "$SQUASH_TMP/listing.txt"; then
        echo "CHECK OK: executable: /$exe"
      else
        echo "CHECK MISSING: not executable: /$exe"
        fail=1
      fi
    done
    # The live kernel must be part of the image.
    if grep -qE 'squashfs-root/boot/vmlinuz-' "$SQUASH_TMP/listing.txt"; then
      echo "CHECK OK: squashfs contains a live kernel (/boot/vmlinuz-*)"
    else
      echo "CHECK MISSING: squashfs lacks /boot/vmlinuz-*"
      fail=1
    fi
  else
    echo "CHECK FAILED: could not extract /live/filesystem.squashfs"
    fail=1
  fi

  echo
  echo "== chroot dpkg assertions =="
  if [ -f "$CHROOT_DIR/var/lib/dpkg/status" ]; then
    for pkg in live-boot live-config live-config-systemd systemd labwc greetd cage \
               libgtk-4-1 libgtk4-layer-shell0 linux-image-amd64 linux-image-6.12.122+deb13-amd64 \
               dunst libpam-systemd lxpolkit firefox-esr grub-pc-bin grub-efi-amd64-bin; do
      if dpkg-query --admindir="$CHROOT_DIR/var/lib/dpkg" -W -f='${Status}' "$pkg" 2>/dev/null | grep -q 'install ok installed'; then
        echo "CHECK OK: package installed: $pkg"
      else
        echo "CHECK MISSING: package not installed: $pkg"
        fail=1
      fi
    done
  else
    echo "NOTE: chroot dpkg database unavailable; package checks skipped here (manifest checks still run)"
  fi
  echo
  if [ "$fail" -eq 0 ]; then
    echo "RESULT: PASSED — ISO is a genuine Debian live-build hybrid live image"
  else
    echo "RESULT: FAILED — live image verification failed"
  fi
  exit "$fail"
} 2>&1 | tee "$OUT"
