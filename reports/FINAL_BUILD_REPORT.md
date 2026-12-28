# UNIFIED OS — Final Build Report (Desktop Evaluation 1.0, amd64)

- **Report date:** 2026-12-28
- **Deliverable:** `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso`
- **Build status:** **PASSED** — built and fully tested by the GitHub Actions workflow `.github/workflows/build-iso.yml`, run #31 (`52333649654`), commit `c2f80d68d8e0d1ed6d26179f78846ac947367840`, on the repository `https://github.com/kawsarbutexfe41-blip/unified-os`.
- **Evidence source:** the uploaded owner artifact `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` from run #31 (bundle assembled by `scripts/collect-evidence.sh`). `ci-status.txt` in the bundle reads `BUILD=PASSED`, `qemu_smoke=PASSED`, `desktop_tests=PASSED`, `installer_tests=PASSED`, `performance_tests=PASSED`, `TESTS=PASSED`.

This report separates **what was built and measured in CI run #31** from **what was not exercised**. All statuses use PASSED / FAILED / SKIPPED / NOT TESTED.

## 1. Implementation and verification status

| Area | Implementation | Verification from run #31 |
|---|---|---|
| Desktop suite (`desktop/`) | Single Cargo package `horizon-desktop`, 22 staged executables (16 original binaries plus later additions such as `horizon-spotlight`, `horizon-clipboard`, `horizon-health`, `horizon-webapps`, `horizon-wallpaper`, `horizon-welcome`), 24 Rust unit-test binaries, shared lib modules `branding`, `catalog`, `theme`, `ui`, `sys`, `settings`, `perf`, `diag` | Compiled offline with `rustc 1.85.1` / `cargo 1.85.1` against Debian-packaged crates (71 crates locked by Cargo at build time); `cargo test --release --offline` passed 61 tests, 0 failed, 0 ignored; 22 staged binaries executable |
| Live image config (`config/live-build/`) | `auto/config` (trixie amd64, iso-hybrid, syslinux + grub-efi, `uefi-secure-boot disable`, `main contrib`, snapshot mirrors, zstd squashfs, xz ISO, serial console bootappend); **115-package list**; includes for session, greeter, greetd, labwc, systemd units, markers, autoinstall trigger, perf probe, desktop entries, branding; chroot hook for greeter account, permissions, unit enablement, locale, hwdb/font cache and sanity checks | `lb build` PASSED; `verify-live-image.sh` PASSED (genuine live-build hybrid image; squashfs contains kernel, first-party binaries/scripts with correct executable bits, configs, desktop entries; required chroot packages present); 570 installed packages in the dpkg manifest; no non-free firmware packages |
| Installer | Custom Horizon Installer: GTK4 wizard (`horizon-installer`) + privileged bash engine (`horizon-install-engine`): input validation, target safety refusals, GPT layout, rsync copy, live-package purge, account creation, GRUB BIOS+UEFI, fstab/UUID, initramfs, logging markers | Built into the image; static checks PASSED; unattended install + installed boot + greeter sign-in PASSED under QEMU BIOS and UEFI on 16 GiB disposable QCOW2 disks (65 s / 60 s install; 12 s / 15 s installed boot; 3 s / 3 s sign-in session). Manual GUI wizard click-through NOT TESTED |
| Unattended test path | `UNIFIEDAUTO`-labelled trigger disk → `unified-autoinstall.service` → engine `--unattended` → poweroff; removed from the installed system by the engine | Executed in both installer tests: `AUTO\|DONE`, `AUTO\|STEP\|100\|`, no `AUTO\|ERROR\|`; live packages purged and `tester` created before poweroff; installed disk then booted and signed in |
| Diagnostics Center | System/boot/hardware/resource/error views; redacted, user-reviewed diagnostic bundle export; no upload | Unit tests for redaction PASSED (part of the 61 tests); Diagnostics app launched in the per-app probe (`status=ok`); interactive export flow NOT TESTED |
| Automated tests | `qemu-smoke.sh` (live BIOS/UEFI), `test-desktop.sh` (Rust unit tests + static checks), `test-installer.sh` (unattended install + installed boot + greeter sign-in on disposable QCOW2, BIOS/UEFI), `test-performance.sh` (2 GB and 4 GB live VMs, in-guest PSS/RSS/kernel/cache/available/used + per-app probe), `collect-evidence.sh` | All stages PASSED under KVM on GitHub-hosted runner (`runner-resources.txt`: 4 vCPU, 15,983 MiB RAM, 85 GB free disk, `/dev/kvm` present). See `reports/FINAL_TEST_REPORT.md` |
| CI | `.github/workflows/ci.yml` (unprivileged preflight), `.github/workflows/build-iso.yml` (preflight + privileged digest-pinned Debian container build/tests + owner artifact + raw logs + final gate); SHA-pinned actions; least privilege; trusted events only | Preflight PASSED; build and all test stages PASSED; final workflow conclusion: success. Run #30 failed only at evidence collection because `verify-live-image.sh` wrote its output relative to `config/live-build`; forward-fixed in commit `c2f80d6` and run #31 passed collection completely |

## 2. Build inputs and measured toolchain (from `build-metadata.txt` / `toolchain-versions.txt`)

| Input | Value | Evidence |
|---|---|---|
| Git commit | `c2f80d68d8e0d1ed6d26179f78846ac947367840` | `build-metadata.txt` |
| Container image | `debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c` | `build-metadata.txt`, `toolchain-versions.txt` |
| APT snapshot (`debian`, `trixie-updates`, `debian-security`) | `20261218T000000Z` | `build-metadata.txt`, `auto/config`, `lb-config.log` |
| Archive areas | `main contrib` only | `auto/config`; `--firmware-chroot false --firmware-binary false`; manifest assertion `no non-free firmware packages found` |
| Package list | 115 unique packages; 0 forbidden firmware/non-free names | `package_list_policy` check PASSED; 570 installed packages in `PACKAGE-MANIFEST.txt` |
| First-party crate dependencies | `gtk4` 0.9.6, `gtk4-layer-shell` 0.4.0, `serde` 1.0.217, `serde_json` 1.0.139, `libc` 0.2.169; 71 crates locked offline from Debian `/usr/share/cargo/registry` | `desktop-build.log`, `test-desktop.log` |
| Build tools | live-build `1:20250505+deb13u1`, debootstrap `1.0.141`, xorriso `1.5.6-1.2+b1`, squashfs-tools `1:4.6.1-1`, dosfstools `4.2-1.2`, gdisk `1.0.10-2`, parted `3.6-5+deb13u1`, mtools `4.0.48-1`, grub-efi-amd64 `2.12-9+deb13u4`, grub-pc-bin `2.12-9+deb13u4`, ovmf `2025.02-8+deb13u1`, qemu-system-x86 `1:10.0.13+ds-0+deb13u1`, rustc/cargo `1.85.1+dfsg1-1+deb13u1`, libgtk-4-dev `4.18.6+ds-2`, libgtk4-layer-shell-dev `1.0.4-2`, librust-gtk4-dev `0.9.6-2`, librust-gtk4-layer-shell-dev `0.4.0-2` | `toolchain-versions.txt` |
| Runner | GitHub-hosted Ubuntu 24.04 (`Linux 7.0.0-1020-azure x86_64`), 4 vCPU, 15,983 MiB RAM, 145 GB disk (85 GB available), KVM device present, Docker 28.0.4 | `runner-resources.txt`, `build-metadata.txt` |

## 3. ISO information

| Field | Value |
|---|---|
| Filename | `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` |
| Size | **728,760,320 bytes** (695.0 MiB) |
| SHA-256 | `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f` |
| Local re-verification | Downloaded the run #31 artifact ZIP (721,301,769 bytes / 687.89 MiB) and recomputed SHA-256 of the extracted ISO: `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f` — matches the bundle's `.iso.sha256`, `SHA256SUMS.txt` and `build-metadata.txt` |
| Build time (UTC) | Build metadata written `2026-12-28T16:15:16Z`; ISO generated `2026-12-28T16:19:52Z` (live-build stage ~4 min 36 s; desktop `cargo build --release` ~3 min 20 s; test stages ran until ~16:38 UTC) |
| Build stage result | `BUILD=PASSED` |
| Evidence bundle | `artifacts/bundle/` in the runner workspace; uploaded as GitHub Actions artifact `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` on run #31 |
| Workflow run URL | `https://github.com/kawsarbutexfe41-blip/unified-os/actions/runs/52333649654` |
| Direct artifact download mirror | `https://nightly.link/kawsarbutexfe41-blip/unified-os/actions/runs/52333649654/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.zip` |
| Bundle contents (checked) | ISO + `.iso.sha256`, `package-manifest.txt`/`PACKAGE-MANIFEST.txt` (570 packages), `THIRD_PARTY_NOTICES.txt` (570 package entries with `copyright-file-on-image=yes`, 0 missing, plus Apache-2.0 and Comfortaa OFL attribution), `build-metadata.txt`, `build.log`, `live-image-check.txt`, `toolchain-versions.txt`, `runner-resources.txt`, `qemu-*`, `tests/*`, `logs/*`, `ci-status.txt`, `SHA256SUMS.txt` |
| Build log / metadata | `logs/lb-build.log` (= `build.log`), `build-metadata.txt` |

Generated images are never committed to Git (`dist/` and `*.iso` are ignored; preflight rejects tracked images). The `.iso.sha256` proves the bytes downloaded equal the bytes CI built; it is not a bit-for-bit reproducible-build claim.

## 4. Requirement coverage vs. evidence

| Requirement | Implementation | Build/test evidence (run #31) |
|---|---|---|
| One consolidated installable amd64 ISO | live-build config + workflow | **PASSED** — 728,760,320-byte hybrid ISO built; genuine live-image verification PASSED |
| Custom Wayland/GTK4/Rust shell, panel, dock, launcher, overview, notifications, control center, desktop | Source in `desktop/` | **PASSED** for build, live boot to greeter, greeter sign-in to desktop session and shell running (`UNIFIED_OS_BOOT_OK`, `UNIFIED_OS_DESKTOP_OK`, `UNIFIED_OS_SESSION_OK`); interactive click-through of every shell panel/widget **NOT TESTED** |
| Built-in apps: Files, Settings, Task Manager (PSS/RSS), Terminal, Text Editor, Image Viewer, Browser, Archive Manager, System Information, Application Center, Compatibility Center, Diagnostics Center, Installer, Spotlight, Clipboard, Health, Web Apps, Wallpaper, Welcome | Source + 20 desktop entries matching the catalog | Build **PASSED**; 19/19 probed catalog applications launched with `status=ok` in 2048 MiB and 4096 MiB VMs; interactive GUI control behaviour beyond launch **NOT TESTED** |
| Application Center (APT) | Source | App launch **PASSED**; unit tests (parsing) PASSED; actual APT install/remove/upgrade over guest network **NOT TESTED** |
| Compatibility Center (Wine optional 64-bit first, Waydroid only with binder, never auto-start, no fake Android, no macOS) | Source | App launch **PASSED**; Wine installation/program run and Waydroid flows **NOT TESTED** (Waydroid unsupported in provided VMs by design) |
| Real installer: live → GUI wizard → install → BIOS+UEFI bootloader → reboot | UI + engine | Unattended path **PASSED** BIOS + UEFI, including installed disk boot and greeter sign-in; manual GUI wizard click-through **NOT TESTED** |
| Diagnostics Center + exportable redacted bundle | Source + unit tests | Redaction unit tests **PASSED**; app launch **PASSED**; interactive bundle export **NOT TESTED** |
| Performance modes + 2 GB/4 GB measurements | Modes + probe scripts | 2048 MiB and 4096 MiB **PASSED** (boot/session/probe, 19/19 apps); 200 MiB idle user-space PSS stretch target **NOT MET** (measured 334.4 / 333.7 MiB; recorded as not a blocker); other modes **NOT TESTED** |
| Security controls | Implemented; see `reports/SECURITY_AUDIT.md` | Static review PASSED; core runtime paths (unprivileged session, serial getty login prompt, installer live-package purge, CI least privilege/pinning) verified in run #31; dynamic vulnerability/CVE scan, polkit GUI prompts, refusal-path runtime tests **NOT TESTED** |
| Final docs and reports | This document and the other required docs/reports | Updated 2026-12-28 from run #31 evidence |

## 5. Measured vs estimated

- **MEASURED (run #31):** ISO size and SHA-256; build metadata/timings; 570 installed packages and license inventory; 61 unit tests passed / 0 failed; 11 desktop static checks; QEMU live smoke BIOS 24 s / UEFI 22 s (KVM); installer installs 65 s / 60 s, installed boots 12 s / 15 s, sessions 3 s / 3 s (KVM); performance 312 s per VM under KVM; idle memory counters (2 GB: MemAvailable 1,481,284 KiB, user-space PSS 342,445 KiB; 4 GB: MemAvailable 3,390,552 KiB, user-space PSS 341,745 KiB); per-app PSS/RSS for 19 apps.
- **NOT MEASURED / NOT TESTED:** VirtualBox manual runs, physical hardware, audio/WiFi/Bluetooth/suspend, physical accelerator/GPU 3D, non-default performance modes, guest-network APT transactions, manual installer GUI, dynamic security scan, and every other row marked NOT TESTED in `reports/FINAL_TEST_REPORT.md` and `docs/COMPATIBILITY_MATRIX.md`.
- `docs/RAM_BUDGET.md` figures remain design targets, not measurements; only the values in `reports/PERFORMANCE_REPORT.md` are measured.

## 6. Known issues and limitations

See `docs/TROUBLESHOOTING.md` §10 and `reports/FINAL_TEST_REPORT.md` §4. In particular:

- The 200 MiB idle user-space PSS stretch target is not met (measured ~334 MiB); it is explicitly not a release blocker, and MemAvailable headroom is ~1.41 GiB in the 2 GB VM.
- On the installed system, `/etc/issue` still shows the live-image login hint line (`Live evaluation image - login user: user, password: live`) because the installer engine does not rewrite it; this is cosmetic, the installed account and locked-root policy are unaffected.
- VirtualBox manual evaluation is NOT TESTED (QEMU BIOS/UEFI automated evidence only).
- No non-free firmware is included by policy, so WiFi/Bluetooth/GPU hardware needing firmware is unsupported; Secure Boot is disabled; Waydroid cannot work in the provided VMs (no binder devices).
- `desktop/Cargo.lock` was generated during the build (71 locked crates) but is not committed to the repository; pinning it for future builds is an open follow-up (see `reports/LICENSING_AUDIT_FINAL.md` §7).
- Guest-side `apt-get update`/`apt-get install` transactions were not exercised by CI; the snapshot `20261218T000000Z` metadata is past `Valid-Until` and the image config uses `Acquire::Check-Valid-Until=false` for the controlled snapshot build.

## 7. Evidence provenance and supersession

The authoritative evidence is the uploaded bundle from run #31: `build-metadata.txt`, `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso.sha256`, `SHA256SUMS.txt`, `live-image-check.txt`, `package-manifest.txt` (570 packages), `THIRD_PARTY_NOTICES.txt` (570 package entries, 0 missing copyright files), `qemu-smoke-results.{json,md}`, `tests/desktop-test-results.{json,md}`, `tests/installer-test-results.json`, `tests/INSTALLER_TEST_REPORT.md`, `tests/performance-results.json`, `tests/PERFORMANCE_REPORT.md`, stage logs under `logs/`, and `ci-status.txt`. This repository report mirrors those results; if the two ever differ, the bundle wins.
