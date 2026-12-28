# UNIFIED OS — Final Licensing Audit (Desktop Evaluation 1.0, amd64)

- **Audit date:** 2026-12-26
- **Supersedes:** `reports/LICENSING_AUDIT.md` (Phase 0 planning audit) for the Desktop Evaluation 1.0 release.
- **Scope:** first-party source, bundled third-party components in the default image package list, optional compatibility components, fonts/icons, Rust crates, build/test tooling, trademarks.
- **Nature:** engineering license review, **not legal advice**. The authoritative per-release inventory is the generated `THIRD_PARTY_NOTICES.txt` built from the actual installed package set; it does not exist yet because no build has run (**NOT TESTED** for the built image).

## 1. Executive summary

| Item | Status |
|---|---|
| First-party source license | **GPL-3.0-or-later** (`LICENSE`), owner-approved |
| Default image archive areas | `main contrib` only — **no non-free, no non-free-firmware, no firmware packages** |
| Default image package list | 109 packages; all names verified present in the cached Debian trixie snapshot `Packages` during authoring; **actual installed versions NOT TESTED until build** |
| Installer | Custom first-party Horizon Installer (GPL-3.0-or-later); **Calamares is not used or included** |
| Optional components | Wine (LGPL-2.1-or-later) and Waydroid (GPL-3.0-or-later) are **not installed** in the default image; no Microsoft or Android/GApps assets bundled |
| Third-party notices | `THIRD_PARTY_NOTICES` index updated; generated inventory produced at build time by `scripts/generate-license-inventory.sh` |
| Blocking licensing issue found | **None** in static review |

## 2. First-party components

| Component | Location | License |
|---|---|---|
| Desktop suite (`horizon-*`, 16 binaries + shared lib) | `desktop/` | GPL-3.0-or-later |
| Session/greeter scripts, installer engine, markers, autoinstall, perf probe | `config/live-build/config/includes.chroot/usr/{bin,libexec}/` | GPL-3.0-or-later |
| live-build configuration, chroot hook, systemd units, labwc/greetd configs, desktop entries, branding | `config/live-build/` | GPL-3.0-or-later |
| Build/test scripts, CI workflows | `scripts/`, `.github/workflows/` | GPL-3.0-or-later |
| Documentation and reports | `docs/`, `reports/` | GPL-3.0-or-later |

`LICENSE` contains the GNU GPL v3 text; source is provided in this repository. No first-party code is copied from third-party projects without attribution.

Adapted third-party material in the default image (updated 2026-12-28): a keyboard hwdb record, Surface Go phantom-keyboard release, sleep-mode preference, zram/map-count/nmi-watchdog/schedstats tuning and opt-in TCP BBR tuning values were adapted from the LineageOS for PC device tree (Apache-2.0, Copyright 2026 Mateus Seiboth). The full Apache-2.0 text is kept in `LICENSES/Apache-2.0.txt`, the attribution is in `THIRD_PARTY_NOTICES`, and the scope/exclusions are in `docs/ANDROID_LINEAGE_PC_INTEGRATION.md`. The Comfortaa variable font is bundled unmodified from the same tree under the SIL Open Font License 1.1 (Copyright 2011 The Comfortaa Project Authors, Reserved Font Name "Comfortaa"); the full OFL text is kept in `LICENSES/Comfortaa-OFL.txt` and on the image at `/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt`, and the font is installed at `/usr/share/fonts/truetype/comfortaa/` but is not the default UI font. No Android APKs, AOSP build files, kernel patches, HAL code or non-free firmware were imported.

## 3. Third-party components in the default image

All packages come from Debian 13 (trixie) `main` and `contrib` via a pinned snapshot. Each package keeps its copyright and license text on the image under `/usr/share/doc/<package>/copyright`. Key components:

| Component | Debian package(s) | Upstream license (summary) | Obligations / notes |
|---|---|---|---|
| Linux kernel | `linux-image-amd64` | GPL-2.0 | Source available from Debian; kernel modules retain their licenses |
| systemd | `systemd`, `systemd-sysv`, `systemd-resolved`, `systemd-timesyncd`, `libpam-systemd` | LGPL-2.1-or-later | Dynamic linking; license text on image |
| Wayland / wlroots / labwc | `labwc` (+ deps) | MIT / permissive | Notices on image |
| greetd | `greetd` | GPL-3.0-or-later | Separate program; source from Debian |
| cage | `cage` | MIT | Notices on image |
| GTK 4 / GLib / GIO / GDK | `libgtk-4-1` (+ deps) | LGPL-2.1-or-later | Dynamically linked; license text on image |
| gtk4-layer-shell | `libgtk4-layer-shell0` | MIT | Notices on image |
| Mesa | `libgl1-mesa-dri`, `mesa-vulkan-drivers`, `libegl1`, `libgles2` | MIT and other permissive | Notices on image |
| Polkit / pkexec / lxpolkit | `polkitd`, `pkexec`, `lxpolkit` | LGPL-2.1-or-later / GPL | Notices on image |
| dunst | `dunst` | MIT | Notices on image |
| NetworkManager / iwd / wpasupplicant / BlueZ / UPower / udisks2 | listed packages | GPL-2.0-or-later / LGPL-2.1-or-later | Notices on image |
| PipeWire / WirePlumber / ALSA utilities | `pipewire`, `pipewire-pulse`, `wireplumber`, `alsa-utils` | MIT / GPL / LGPL | Notices on image |
| Firefox ESR | `firefox-esr` | MPL-2.0 and others | Mozilla/Firefox trademarks; source available from Debian; license on image |
| GRUB / shim / mokutil / efibootmgr | `grub-common`, `grub-efi-amd64`, `grub-efi-amd64-bin`, `grub-efi-amd64-signed`, `shim-signed`, `grub-pc-bin`, `efibootmgr`, `mokutil` | GPL-3.0-or-later / GPL-2.0 / BSD-ish | Bootloader components; Secure Boot not claimed |
| Archive/filesystem tools | `zip`, `unzip`, `7zip`, `tar`, `gzip`, `bzip2`, `xz-utils`, `squashfs-tools`, `e2fsprogs`, `dosfstools`, `exfatprogs`, `ntfs-3g`, `fuse3`, `parted`, `gdisk` | GPL/LGPL/BSD as per package | Notices on image |
| Fonts | `fonts-inter`, `fonts-jetbrains-mono`, `fonts-dejavu-core`, `fonts-noto-color-emoji`, `fonts-liberation2` | SIL OFL / permissive | Font license files on image |
| Comfortaa variable font (not a Debian package) | bundled from LineageOS PC tree at `/usr/share/fonts/truetype/comfortaa/Comfortaa-VariableFont_wght.ttf` | SIL OFL-1.1 (Reserved Font Name "Comfortaa") | Unmodified copy; OFL text at `/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt`; not the default UI font; manifest generator includes attribution |
| Icons / themes | `adwaita-icon-theme`, `hicolor-icon-theme`, `librsvg2-common` | LGPL / CC-BY-SA as per package | Notices on image |
| Live system | `live-boot`, `live-config`, `live-config-systemd` | GPL-3.0-or-later | Removed from installed system by installer |

## 4. Rust crates linked into first-party binaries

Built offline against Debian-packaged crates (`/usr/share/cargo/registry`). Direct dependencies in `desktop/Cargo.toml`:

| Crate | Version req. | Debian package (verified available in trixie) | Upstream license |
|---|---|---|---|
| `gtk4` | 0.9 | `librust-gtk4-dev 0.9.6-2` | MIT |
| `gtk4-layer-shell` | 0.4 | `librust-gtk4-layer-shell-dev 0.4.0-2` | MIT |
| `serde` | 1.0 | `librust-serde-dev 1.0.217-1` | MIT OR Apache-2.0 |
| `serde_json` | 1.0 | `librust-serde-json-dev 1.0.139-1` | MIT OR Apache-2.0 |
| `libc` | 0.2 | `librust-libc-dev` | MIT OR Apache-2.0 |

Transitive crates (glib/gio/gdk/cairo/pango/graphene bindings and their dependencies) are resolved from the same Debian registry and retain their upstream licenses. **Exact resolved versions and the complete transitive set are NOT TESTED until the first CI build**; `Cargo.lock` is generated at build time and should be committed after the first successful build so the dependency set is pinned and reviewable. `THIRD_PARTY_NOTICES.txt` generated from the chroot package set covers the Debian packages that ship these crates.

## 5. Components deliberately excluded from the default image

| Component | Reason | Condition for inclusion |
|---|---|---|
| Non-free firmware (`firmware-*`, `non-free-firmware`) | Owner decision: default image excludes non-free firmware | Future optional profile only after per-package license audit and updated notices |
| Wine / winetricks | Optional; not installed by default; no Microsoft assets bundled | User installs via Application Center/APT; LGPL-2.1-or-later |
| Waydroid / Android images / GApps | Optional; requires binder-capable kernel; not installed by default; Android images/GApps never bundled | User installs explicitly; Android images are not redistributed by the project |
| Calamares | Not used — custom Horizon Installer replaces it | — |
| Proprietary codecs / drivers / fonts | Not included | — |
| macOS software / emulation | Not supported, not bundled | — |

## 6. Distribution obligations checklist

| Obligation | Implementation | Status |
|---|---|---|
| Provide GPL-3.0-or-later source for first-party binaries | Source in repository; `LICENSE` included | **PASSED (static)** |
| Include license texts for installed packages | Debian packages install `/usr/share/doc/<pkg>/copyright` on the image | **NOT TESTED** in built image (expected by Debian packaging) |
| Provide generated third-party inventory | `scripts/generate-license-inventory.sh` → `artifacts/THIRD_PARTY_NOTICES.txt` + `dist/THIRD_PARTY_NOTICES.txt` | **NOT TESTED** (runs at build) |
| Provide exact package manifest | `scripts/generate-package-manifest.sh` → `PACKAGE-MANIFEST.txt` | **NOT TESTED** (runs at build) |
| No non-free firmware in default image | Package policy + manifest assertion | **PASSED (static)**; build assertion **NOT TESTED** |
| Trademark caution | "UNIFIED OS" provisional, no registered trademark claim; third-party marks acknowledged in `THIRD_PARTY_NOTICES` | **PASSED (static)** |
| Preserve third-party notices | `THIRD_PARTY_NOTICES` index updated (Calamares removed, Horizon Installer noted) | **PASSED (static)** |
| Source offer for GPL/LGPL binaries | Repository source + Debian source availability; for distribution outside the owner's evaluation, publish corresponding source for the exact build | **OPEN for public redistribution** |

## 7. Open items before any public redistribution

1. Run the build and generate `PACKAGE-MANIFEST.txt` and `THIRD_PARTY_NOTICES.txt`; review the generated inventory for any package with missing copyright metadata.
2. Commit the generated `desktop/Cargo.lock` and audit the resolved transitive crate licenses.
3. Publish corresponding source for the exact release commit alongside any public binary distribution (GPL/LGPL obligation).
4. Review Firefox ESR trademark/redistribution terms if distributing publicly.
5. If a firmware-inclusive profile is ever added, perform a per-package license audit first.

## 8. Conclusion

Static review found **no blocking licensing issue** for the owner's private evaluation use of the Desktop Evaluation 1.0 image. The default package set is DFSG-free `main`/`contrib` only, first-party code is GPL-3.0-or-later, optional compatibility components are not bundled, and the generated per-release inventory is wired into the build. Public redistribution requires the open items in Section 7 to be completed first.
