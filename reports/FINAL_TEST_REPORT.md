# UNIFIED OS — Final Test Report (Desktop Evaluation 1.0, amd64)

- **Report date:** 2026-12-26
- **Artifact under test:** `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` — **does not exist yet** (see `reports/FINAL_BUILD_REPORT.md`)
- **Overall runtime test status:** **NOT TESTED** — no build, QEMU run, installer run or performance measurement has been executed.

Status vocabulary used throughout: **PASSED** (executed and verified), **FAILED** (executed and did not meet criteria), **SKIPPED** (not applicable or deliberately not run, reason given), **NOT TESTED** (not executed). Nothing in this report is marked PASSED unless it was actually executed.

## 1. Automated runtime tests (CI) — all NOT TESTED

| Test | Command (CI) | Pass criteria | Evidence file | Status |
|---|---|---|---|---|
| Live image genuine-build verification | `scripts/verify-live-image.sh` (called by `build-iso.sh`) | ISO contains live kernel/initrd/squashfs, GRUB/ISOLINUX/UEFI artifacts; squashfs contains first-party binaries, session/greeter scripts, greetd/labwc configs, systemd units, desktop entries, kernel; executable bits correct; required packages installed in chroot | `artifacts/live-image-check.txt` | **NOT TESTED** |
| Package manifest / no firmware | `scripts/generate-package-manifest.sh` | Manifest generated from dpkg database; no forbidden non-free/firmware packages; `live-boot` and `live-config` installed | `artifacts/PACKAGE-MANIFEST.txt`, `dist/PACKAGE-MANIFEST.txt` | **NOT TESTED** |
| QEMU live smoke — BIOS | `scripts/qemu-smoke.sh` | `UNIFIED_OS_BOOT_OK`, `unified-os login:` on serial, `UNIFIED_OS_DESKTOP_OK` within timeout | `artifacts/qemu-smoke-results.{json,md}`, `artifacts/logs/qemu-bios.log` | **NOT TESTED** |
| QEMU live smoke — UEFI (OVMF) | `scripts/qemu-smoke.sh` | Same markers under UEFI | `artifacts/logs/qemu-uefi.log` | **NOT TESTED** |
| Desktop Rust unit tests + static checks | `scripts/test-desktop.sh` | All Cargo unit tests pass (16 test binaries); static checks pass (scripts syntax, staged binaries, labwc config, desktop entries vs catalog, greetd/units/hook, installer engine static safety, package policy, live branding) | `artifacts/desktop-test-results.json`, `reports/desktop-test-results.md`, `artifacts/logs/test-desktop.log` | **NOT TESTED** |
| Installer — BIOS | `scripts/test-installer.sh` (mode `bios`) | Unattended install via `UNIFIEDAUTO` trigger on disposable QCOW2 completes (`AUTO|DONE`, `AUTO|STEP|100|`, no `AUTO|ERROR|`); installed disk boots with `UNIFIED_OS_BOOT_OK`, serial login prompt, `UNIFIED_OS_DESKTOP_OK`; QEMU `sendkey` sign-in through real greeter reaches `UNIFIED_OS_SESSION_OK` | `artifacts/installer-test-results.json`, `reports/INSTALLER_TEST_REPORT.md`, logs `installer-install-bios.log`, `installer-installed-bios.log` | **NOT TESTED** |
| Installer — UEFI | `scripts/test-installer.sh` (mode `uefi`) | Same under OVMF; BIOS and UEFI both must pass | same JSON/report; logs `installer-*-uefi.log` | **NOT TESTED** |
| Performance — 2 GB VM (2048 MiB) | `scripts/test-performance.sh` | Live ISO boots to greeter, sign-in as `user`, probe emits `UNIFIED_PERF_BEGIN` … `UNIFIED_PERF_END` with idle and per-app PSS/RSS | `artifacts/performance-results.json`, `reports/PERFORMANCE_REPORT.md`, `artifacts/logs/perf-2048.log` | **NOT TESTED** |
| Performance — 4 GB VM (4096 MiB) | `scripts/test-performance.sh` | Same in 4096 MiB VM | same report; `artifacts/logs/perf-4096.log` | **NOT TESTED** |
| Evidence assembly | `scripts/collect-evidence.sh` + workflow final gate | Bundle contains required files; workflow green | `artifacts/bundle/`, `SHA256SUMS.txt`, `ci-status.txt` | **NOT TESTED** |

Runtime test scripts were also **not executed** on the owner's laptop; VirtualBox manual testing is documented in `docs/VIRTUALBOX_INSTALLATION_GUIDE.md` and is **NOT TESTED**.

## 2. Local pre-commit static checks (these WERE executed on 2026-12-26)

These are static syntax/hygiene checks run in the Windows authoring workspace using Git for Windows' `bash`, Python 3.11 and `rustfmt`. They are **not** runtime tests, do not compile Rust, and are not a substitute for CI.

| Check | Tool | Result | Notes |
|---|---|---|---|
| Shell syntax of all scripts, chroot hook, session scripts, autostart, marker/autoinstall/probe scripts | `bash -n` | **PASSED** (21 files) | Syntax only; no execution |
| Rust source syntax (parse) of all 25 `.rs` files | `rustfmt --edition 2021 --emit stdout` | **PASSED** | Parse only; GTK4 crates unavailable locally so no type-check/compile |
| Python helper syntax (`perf_report.py`, `qemu-sendkey.py`) | `python -m py_compile` | **PASSED** | |
| labwc `rc.xml` well-formed + required keybinds/actions | static check inside `test-desktop.sh` | **PASSED** (27 keybinds, 9 actions) | Executed locally (a real bug — `--` inside an XML comment — was found and fixed) |
| Desktop entries match `catalog.rs` exactly (13 apps) | static check | **PASSED** | |
| greetd config, 3 marker/autoinstall units, probe, chroot hook tokens | static check | **PASSED** | |
| Installer engine + autoinstall wrapper static safety tokens | static check | **PASSED** | Checks password only piped to engine stdin, never echoed/logged |
| Package-list policy (109 packages, no firmware/non-free, main+contrib, firmware flags off, syslinux+grub-efi) | static check | **PASSED** | Package name availability against snapshot was checked during authoring |
| Live identity/branding files | static check | **PASSED** | |
| Staged desktop binaries present/executable | static check | **NOT TESTED locally** | Expected: binaries are produced by CI `build-desktop.sh`; run as gate inside CI `test-desktop.sh` |
| First-party scripts executable bits | static check / git index | **PASSED at commit time** (set in git index as mode 100755; Windows filesystem has no exec bit) | CI checks the real Linux modes; `verify-live-image.sh` and the chroot hook also chmod them |
| `cargo test` unit tests | CI | **NOT TESTED** | No GTK4 libraries/crates locally |

## 3. Feature-level results expected from the first CI run

When the workflow runs, each item below is filled from the evidence bundle; until then every row remains **NOT TESTED**:

| Feature | BIOS | UEFI | 2 GB | 4 GB |
|---|---|---|---|---|
| Live boot to greeter | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED |
| Live sign-in (`user` / `live`) to desktop shell | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED |
| Built-in applications launch (per-app probe) | — | — | NOT TESTED | NOT TESTED |
| Installer installs to disk | NOT TESTED | NOT TESTED | — | — |
| Installed system boots to greeter | NOT TESTED | NOT TESTED | — | — |
| Installed account signs in to desktop | NOT TESTED | NOT TESTED | — | — |
| Diagnostics/App Center/Compatibility Center runtime behaviour | NOT TESTED | NOT TESTED | — | — |

## 4. Not covered by automated tests in this release

- Clicking through every GUI control (no GUI input automation for apps other than the greeter sign-in through QEMU `sendkey`).
- App Center package install/remove/upgrade against the network (the code path is implemented but no automated network package transaction is scripted).
- Compatibility Center with Wine actually installed and running a Windows program; Waydroid with binder (unavailable in the provided VMs by design).
- Non-default performance modes (Ultra Lite, Desktop Standard, Compatibility Mode) and VirtualBox manual test.
- Audio, WiFi/Bluetooth, suspend/resume, physical hardware, Secure Boot, accessibility features, printer/scanner/camera.
- Recovery procedures in `docs/TROUBLESHOOTING.md` marked "(not tested)".

All of the above are **NOT TESTED** (or **SKIPPED** where not applicable), never implied to pass.

## 5. Evidence provenance rules

- Only results recorded by CI from the exact artifact bundle are authoritative. Each bundle contains `SHA256SUMS.txt`, `build-metadata.txt` (commit SHA, container digest, APT snapshot, ISO SHA-256), and per-stage logs.
- ISO hash comparison (bytes downloaded == bytes built) and package-manifest consistency are reported separately; neither is a bit-for-bit reproducibility claim.
- Under TCG software emulation, boot/install times are slow and are labelled as not being performance measurements; memory counters come from the guest kernel.
