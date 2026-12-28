# UNIFIED OS

UNIFIED OS is a lightweight, Debian 13 ("trixie") based operating system with two long-term editions:

- **Desktop Edition** — amd64/x86_64, Wayland desktop, installer, built-in applications (current deliverable).
- **Mobile Edition** — arm64 smartphone edition, device-gated (future work; no generic phone compatibility is claimed).

"UNIFIED OS" and the `horizon-*` component names are provisional working names.

## Current status

The **Desktop Edition evaluation release** is built and passed all automated CI tests (GitHub Actions run #31, `52333649654`, commit `c2f80d6`):

- Artifact: `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` — 728,760,320 bytes, SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f` (produced only by a real, recorded build; never committed to Git). Download from the run #31 `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` Actions artifact (`https://github.com/kawsarbutexfe41-blip/unified-os/actions/runs/52333649654`).
- Build path: GitHub-hosted Actions runners in a digest-pinned Debian 13 container against the controlled APT snapshot `20261218T000000Z`, with QEMU KVM BIOS/UEFI smoke, BIOS/UEFI unattended installer + installed boot + greeter sign-in tests on disposable QCOW2 disks, and 2 GB/4 GB performance probes.
- Passed in run #31: live-image verification, QEMU BIOS 24 s / UEFI 22 s live boot to greeter, 61 Rust unit tests + 11 desktop static checks, BIOS/UEFI installer and installed sessions, 2 GB/4 GB memory probes (19/19 apps launched). VirtualBox manual testing, physical hardware, audio/WiFi, Wine/Waydroid and GUI click-through remain **NOT TESTED** or **NOT SUPPORTED by design**.
- Live progress and open follow-ups: [`reports/DEVELOPMENT_STATUS.md`](reports/DEVELOPMENT_STATUS.md). Full results: [`reports/FINAL_TEST_REPORT.md`](reports/FINAL_TEST_REPORT.md), [`reports/FINAL_BUILD_REPORT.md`](reports/FINAL_BUILD_REPORT.md), [`reports/PERFORMANCE_REPORT.md`](reports/PERFORMANCE_REPORT.md), [`reports/INSTALLER_TEST_REPORT.md`](reports/INSTALLER_TEST_REPORT.md).
- Phase 0 research and decisions: [`docs/`](docs/) and [`reports/`](reports/).

Nothing in this repository claims a test passed unless the result is recorded from an actual run; features not exercised by run #31 are marked PASSED / FAILED / SKIPPED / NOT TESTED in the reports.

## Repository layout

```text
desktop/                  Rust/GTK4 workspace: shell, greeter, core, built-in apps
config/live-build/        Debian live-build configuration (package lists, hooks, includes)
config/unifiedos/         Distro defaults installed into the image (/etc/unifiedos, labwc, greetd)
scripts/                  Build, test, evidence, and QEMU/installer automation
installer/                Installer backend and Calamares configuration/branding
tests/                    Automated test drivers (QEMU BIOS/UEFI, desktop, installer)
.github/workflows/        CI build and test workflows
docs/                     Architecture, build guide, user guide, VirtualBox guide, etc.
reports/                  Feasibility/audits and recorded build/test/performance reports
dist/                     Local final artifact output (git-ignored)
```

## Android/LineageOS PC device-tree reuse

Selected portable, license-clean pieces from the separate LineageOS 24.0 PC device tree are adapted into UNIFIED OS with Apache-2.0 attribution: a per-machine keyboard hwdb record, Surface Go phantom-keyboard release, sleep-mode preference and memory-tuning values. Android-only APKs, AOSP build files, kernel patches, HAL code and non-free firmware are not imported. Full inventory, decisions and deferred items: [`docs/ANDROID_LINEAGE_PC_INTEGRATION.md`](docs/ANDROID_LINEAGE_PC_INTEGRATION.md).

## Build and test

- Full build/test instructions: [`docs/FINAL_BUILD_GUIDE.md`](docs/FINAL_BUILD_GUIDE.md).
- VirtualBox evaluation: [`docs/VIRTUALBOX_INSTALLATION_GUIDE.md`](docs/VIRTUALBOX_INSTALLATION_GUIDE.md).
- The build is CI-first; the owner's 4 GB Windows laptop is not required to compile the OS.
- Local full builds require a Linux x86_64 environment with live-build, debootstrap, QEMU/OVMF, and adequate RAM/disk (CI uses GitHub-hosted runners with TCG when KVM is unavailable).

## Security

- Least-privilege GitHub Actions tokens; no `pull_request_target`; privileged jobs only on trusted branches/events; third-party actions pinned by commit SHA.
- No credentials, tokens, or passwords in the repository, logs, or artifacts.
- No destructive disk operations on host disks; automated installer tests use disposable QEMU QCOW2 disks only.
- See [`SECURITY.md`](SECURITY.md) and [`reports/SECURITY_AUDIT.md`](reports/SECURITY_AUDIT.md).

## License

Original UNIFIED OS source code is licensed under **GPL-3.0-or-later** — see [`LICENSE`](LICENSE). Third-party components retain their own licenses; see [`THIRD_PARTY_NOTICES`](THIRD_PARTY_NOTICES) and the package-level copyright files inside the image.

## Firmware policy

The first minimal image and the default Desktop Edition package set exclude `non-free-firmware` packages. Non-free firmware may only be added later as an explicit optional profile after a per-package license audit. Hardware requiring non-free firmware may not work out of the box; see [`docs/COMPATIBILITY_MATRIX.md`](docs/COMPATIBILITY_MATRIX.md).
