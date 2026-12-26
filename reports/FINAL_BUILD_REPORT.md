# UNIFIED OS — Final Build Report (Desktop Evaluation 1.0, amd64)

- **Report date:** 2026-12-26
- **Deliverable:** `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso`
- **Build status:** **NOT TESTED — no build has been executed in this workspace and no ISO exists yet.**
- **Reason:** the CI build runs only on a trusted GitHub Actions runner of the private `unified-os` repository (or an equivalent authorized Linux x86_64 host). No repository remote or GitHub Actions access is configured in this workspace, and the owner's 4 GB Windows laptop cannot run live-build/QEMU. See `reports/DEVELOPMENT_STATUS.md`.

This report separates **what is implemented and statically checked** from **what has been built or measured**. Nothing below is claimed as built, tested, or measured until the CI evidence bundle exists.

## 1. Implementation status (source complete, not compiled)

| Area | Implementation | Verification so far |
|---|---|---|
| Desktop suite (`desktop/`) | Single Cargo package `horizon-desktop`, 16 binaries: `horizon-shell`, `horizon-greeter`, `horizon-files`, `horizon-settings`, `horizon-taskman`, `horizon-terminal`, `horizon-editor`, `horizon-viewer`, `horizon-browser`, `horizon-archive`, `horizon-sysinfo`, `horizon-appcenter`, `horizon-compat`, `horizon-diagnostics`, `horizon-installer`, `horizon-perf-set`; shared lib modules `branding`, `catalog`, `theme`, `ui`, `sys`, `settings`, `perf`, `diag` | Source passes `rustfmt` syntax parse locally (25 files). **Not compiled** (Windows host has no GTK4 development libraries or Debian crate registry); type-checking, linking and unit tests happen in CI. |
| Live image config (`config/live-build/`) | `auto/config` (trixie amd64, iso-hybrid, syslinux+grub-efi, uefi-secure-boot disabled, `main contrib`, snapshot mirrors, zstd squashfs, xz ISO, serial console bootappend); 109-package list (all names verified present in the cached snapshot `Packages`); includes for session, greeter, greetd, labwc, systemd units, markers, autoinstall trigger, perf probe, desktop entries, branding; chroot hook for greeter account, permissions, unit enablement, locale and sanity checks | `bash -n` passed for hook and all scripts locally; static policy checks passed locally (see `FINAL_TEST_REPORT.md`). **`lb build` not executed.** |
| Installer | Custom Horizon Installer: GTK4 wizard (`horizon-installer`) + privileged bash engine (`horizon-install-engine`): input validation, target safety refusals, GPT layout, rsync copy, live-package purge, account creation, GRUB BIOS+UEFI, fstab/UUID, initramfs, logging markers | Engine syntax checked; static safety checks passed locally. **Not built, not run.** No Calamares packages are included. |
| Unattended test path | `UNIFIEDAUTO`-labelled trigger disk → `unified-autoinstall.service` → engine `--unattended` → poweroff; removed from the installed system by the engine | Static checks only. **Not run.** |
| Diagnostics Center | System/boot/hardware/resource/error views; redacted, user-reviewed diagnostic bundle export; no upload | Source syntax only. **Not run.** |
| Automated tests | `qemu-smoke.sh` (live BIOS/UEFI), `test-desktop.sh` (Rust unit tests + static checks), `test-installer.sh` (unattended install + installed boot + greeter sign-in on disposable QCOW2, BIOS/UEFI), `test-performance.sh` (2 GB and 4 GB live VMs, in-guest PSS/RSS/kernel/cache/available/used + per-app probe), `collect-evidence.sh` | Scripts syntax-checked and static logic reviewed locally. **None executed.** |
| CI | `.github/workflows/ci.yml` (unprivileged preflight), `.github/workflows/build-iso.yml` (preflight + privileged digest-pinned Debian container build/tests + owner artifact + raw logs + final gate); SHA-pinned actions; least privilege; trusted events only | Workflow YAML reviewed. **Not executed.** |

## 2. Build inputs (recorded in every CI run)

| Input | Value | Status |
|---|---|---|
| Container image | `debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c` | Pinned in `ci-run.sh`, `build-iso.sh`, workflow |
| APT snapshot (`debian`, `trixie-updates`, `debian-security`) | `20261121T225354Z` | Pinned in `auto/config`, `ci-run.sh`, workflow |
| Archive areas | `main contrib` only | Pinned; no non-free firmware |
| Package list | 109 unique packages, 0 firmware/non-free package names | Verified against cached snapshot `Packages-amd64.xz` during authoring |
| First-party crate dependencies | `gtk4 0.9`, `gtk4-layer-shell 0.4`, `serde 1.0`, `serde_json 1.0`, `libc 0.2`, resolved offline from Debian `/usr/share/cargo/registry` | Debian trixie package availability verified during authoring; **offline resolution not yet exercised** |

## 3. ISO information

| Field | Value |
|---|---|
| Filename | `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` |
| Expected paths after CI | `dist/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` in the runner workspace; evidence bundle `artifacts/bundle/`; GitHub Actions artifact `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` |
| Size | **NOT MEASURED** (no ISO exists yet) |
| SHA-256 | **NOT MEASURED** (written to `.sha256` and `artifacts/build-metadata.txt` by `build-iso.sh` at build time) |
| Build time | **NOT MEASURED** |
| Build log / metadata | `artifacts/logs/lb-build.log`, `artifacts/build-metadata.txt` (generated at build time) |

Generated images are never committed to Git (`dist/` and `*.iso` are ignored; preflight rejects tracked images).

## 4. Requirement coverage vs. evidence

| Requirement | Implementation present | Build/Test evidence |
|---|---|---|
| One consolidated installable amd64 ISO | Yes (live-build config + workflow) | **NOT TESTED / no ISO yet** |
| Custom Wayland/GTK4/Rust shell, panel, dock, launcher, overview, notifications, control center, desktop | Yes (source) | **NOT TESTED** at runtime; Rust unit tests + config checks pending CI |
| Built-in apps: Files, Settings, Task Manager (PSS/RSS), Terminal, Text Editor, Image Viewer, Browser, Archive Manager, System Information | Yes (source + desktop entries) | **NOT TESTED** at runtime |
| Application Center (APT) | Yes (source) | **NOT TESTED** |
| Compatibility Center (Wine optional 64-bit first, Waydroid only with binder, never auto-start, no fake Android, no macOS) | Yes (source) | **NOT TESTED** |
| Real installer: live → GUI wizard → install → BIOS+UEFI bootloader → reboot | Yes (UI + engine) | **NOT TESTED** |
| Diagnostics Center + exportable redacted bundle | Yes (source) | **NOT TESTED** |
| Performance modes + 2 GB/4 GB measurements | Yes (modes + probe scripts) | **NOT TESTED / NOT MEASURED** |
| Security controls | Implemented; see `reports/SECURITY_AUDIT.md` | Static review only; dynamic verification **NOT TESTED** |
| Final docs and reports | This document and the other required docs/reports exist | Documentation only |

## 5. Measured vs estimated

- **MEASURED:** nothing about the ISO (no build). Local static checks executed during authoring are listed in `reports/FINAL_TEST_REPORT.md` and are clearly labelled as local pre-commit static checks, not runtime tests.
- **ESTIMATED / EXPECTED (not claimed):** no numeric estimates are given for ISO size, build duration, artifact size, RAM, or test duration in this report. Expected behavior is described in `docs/FINAL_BUILD_GUIDE.md` and `docs/RAM_BUDGET.md`; those are design targets, not measurements.

## 6. Known risks for the first CI run

Listed in `docs/FINAL_BUILD_GUIDE.md` §6: first compile of 16 GTK4 binaries against Debian-packaged crates offline; live-build in a privileged container from the snapshot; greetd→cage→labwc software-rendering handoff in QEMU; GRUB BIOS+UEFI installation in chroot; installed-disk boot under OVMF; greeter sign-in timing with `sendkey` under TCG; total duration of TCG-only tests within the 420-minute job timeout.

## 7. How this report is superseded

After the workflow succeeds, the authoritative evidence is the uploaded bundle (`UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64`): `build.log`, `build-metadata.txt`, `live-image-check.txt`, `PACKAGE-MANIFEST.txt`, `THIRD_PARTY_NOTICES.txt`, `qemu-*.log`, `qemu-smoke-results.md`, `tests/*` and `SHA256SUMS.txt`. At that point this report and `reports/FINAL_TEST_REPORT.md` must be updated from the bundle, with the real size, SHA-256, build time and PASSED/FAILED statuses.
