# UNIFIED OS — Final Test Report (Desktop Evaluation 1.0, amd64)

- **Report date:** 2026-12-28
- **Artifact under test:** `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` — 728,760,320 bytes, SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`
- **CI run:** GitHub Actions run #31 (`52333649654`), commit `c2f80d68d8e0d1ed6d26179f78846ac947367840`, workflow `build-desktop-evaluation-iso`, conclusion success
- **Overall runtime test status:** **PASSED** — live-image verification, QEMU BIOS/UEFI smoke, desktop Rust unit tests + static checks, installer BIOS/UEFI (install → installed boot → greeter sign-in), and 2 GB/4 GB performance probes all executed and passed.

Status vocabulary used throughout: **PASSED** (executed and verified), **FAILED** (executed and did not meet criteria), **SKIPPED** (not applicable or deliberately not run, reason given), **NOT TESTED** (not executed). Nothing in this report is marked PASSED unless it was actually executed.

## 1. Automated runtime tests (CI run #31) — all PASSED

| Test | Command (CI) | Pass criteria | Evidence file | Status |
|---|---|---|---|---|
| Live image genuine-build verification | `scripts/verify-live-image.sh` (called by `build-iso.sh`) | ISO contains live kernel/initrd/squashfs, GRUB/ISOLINUX/UEFI artifacts; squashfs contains first-party binaries, session/greeter scripts, greetd/labwc configs, systemd units, desktop entries, kernel; executable bits correct; required packages installed in chroot | bundle `live-image-check.txt` (`RESULT: PASSED — ISO is a genuine Debian live-build hybrid live image`; 728,760,320 bytes) | **PASSED** |
| Package manifest / no firmware | `scripts/generate-package-manifest.sh` + `generate-license-inventory.sh` | Manifest generated from dpkg database; no forbidden non-free/firmware packages; `live-boot` and `live-config` installed | bundle `package-manifest.txt` / `PACKAGE-MANIFEST.txt` (570 packages), `THIRD_PARTY_NOTICES.txt` (570 package entries, all `copyright-file-on-image=yes`, 0 missing); log `no non-free firmware packages found` | **PASSED** |
| QEMU live smoke — BIOS | `scripts/qemu-smoke.sh` | `UNIFIED_OS_BOOT_OK`, `unified-os login:` on serial, `UNIFIED_OS_DESKTOP_OK` within timeout | bundle `qemu-smoke-results.json/.md`, `qemu-bios.log` — PASSED in 24 s, KVM, all markers true | **PASSED** |
| QEMU live smoke — UEFI (OVMF) | `scripts/qemu-smoke.sh` | Same markers under UEFI | bundle `qemu-smoke-results.json/.md`, `qemu-uefi.log` — PASSED in 22 s, KVM, all markers true | **PASSED** |
| Desktop Rust unit tests + static checks | `scripts/test-desktop.sh` | All Cargo unit tests pass; static checks pass (scripts syntax, staged binaries, labwc config, desktop entries vs catalog, greetd/units/hook, installer engine static safety, package policy, live branding, Android/LineageOS ports) | bundle `tests/desktop-test-results.json/.md`, `logs/test-desktop.log` — 61 passed, 0 failed, 0 ignored across 24 test binaries; all 11 checks PASSED | **PASSED** |
| Installer — BIOS | `scripts/test-installer.sh` (mode `bios`) | Unattended install via `UNIFIEDAUTO` trigger on disposable QCOW2 completes (`AUTO\|DONE`, `AUTO\|STEP\|100\|`, no `AUTO\|ERROR\|`); installed disk boots with `UNIFIED_OS_BOOT_OK`, serial login prompt, `UNIFIED_OS_DESKTOP_OK`; QEMU `sendkey` sign-in through real greeter reaches `UNIFIED_OS_SESSION_OK` | bundle `tests/installer-test-results.json`, `tests/INSTALLER_TEST_REPORT.md`, `logs/installer-install-bios.log`, `logs/installer-installed-bios.log` — install 65 s, installed boot 12 s, session 3 s, KVM | **PASSED** |
| Installer — UEFI | `scripts/test-installer.sh` (mode `uefi`) | Same under OVMF; BIOS and UEFI both must pass | same JSON/report; `logs/installer-install-uefi.log`, `logs/installer-installed-uefi.log` — install 60 s, installed boot 15 s, session 3 s, KVM | **PASSED** |
| Performance — 2 GB VM (2048 MiB) | `scripts/test-performance.sh` | Live ISO boots to greeter, sign-in as `user`, probe emits `UNIFIED_PERF_BEGIN` … `UNIFIED_PERF_END` with idle and per-app PSS/RSS | bundle `tests/performance-results.json`, `tests/PERFORMANCE_REPORT.md`, `logs/perf-2048.log` — boot_ok/session_ok/probe_complete, 312 s KVM, 19/19 apps ok, idle MemAvailable 1,481,284 KiB, user-space PSS 342,445 KiB | **PASSED** |
| Performance — 4 GB VM (4096 MiB) | `scripts/test-performance.sh` | Same in 4096 MiB VM | same report; `logs/perf-4096.log` — boot_ok/session_ok/probe_complete, 312 s KVM, 19/19 apps ok, idle MemAvailable 3,390,552 KiB, user-space PSS 341,745 KiB | **PASSED** |
| Evidence assembly | `scripts/collect-evidence.sh` + workflow final gate | Bundle contains required files; workflow green | bundle `ci-status.txt` (`BUILD=PASSED`, `qemu_smoke=PASSED`, `desktop_tests=PASSED`, `installer_tests=PASSED`, `performance_tests=PASSED`, `TESTS=PASSED`), `SHA256SUMS.txt`, complete required evidence | **PASSED** |

Run #30 failed only at evidence collection because `verify-live-image.sh` resolved its default `OUT` relative to `config/live-build`; commit `c2f80d6` fixed the path handling and run #31 passed collection. No test failed in run #31.

### Desktop static checks (11/11 PASSED in run #31)

`cargo_unit_tests` (61 passed/0 failed, 24 test binaries), `shell_script_syntax` (9 scripts), `staged_desktop_binaries` (22 staged executables), `first_party_scripts` (8 executable scripts), `labwc_configuration` (34 keybinds, 9 actions), `desktop_entries_match_catalog` (20 entries), `greetd_units_hook`, `installer_engine_static`, `package_list_policy` (115 packages, no firmware/non-free, main+contrib only), `live_identity_branding`, `android_lineage_ports` (keyboard hwdb, tuning quirks, Comfortaa OFL font and attribution staged).

## 2. Local verification after download

These are checks run in the Windows authoring workspace after downloading the run #31 artifact, not substitutes for CI:

| Check | Result | Notes |
|---|---|---|
| Artifact ZIP download | **PASSED** | 721,301,769 bytes (687.89 MiB) via nightly.link for run #31 |
| ISO SHA-256 recomputation (`Get-FileHash`) | **PASSED** | Computed `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f` equals `.iso.sha256`, `SHA256SUMS.txt` and `build-metadata.txt` |
| Bundle file presence / manifest / notices scan | **PASSED** | ISO, `.sha256`, manifests, notices, metadata, toolchain, runner resources, live-image check, qemu/desktop/installer/performance results and logs all present; 570 package rows; 0 forbidden firmware packages; 0 missing copyright files in notices |
| Shell syntax / preflight after doc updates | **PASSED** | `bash -n` + `scripts/ci-preflight.sh` run locally before the docs-only commit |

## 3. Feature-level results

| Feature | BIOS | UEFI | 2 GB VM | 4 GB VM |
|---|---|---|---|---|
| Live boot to greeter (`UNIFIED_OS_BOOT_OK`, `UNIFIED_OS_DESKTOP_OK`) | PASSED (24 s KVM) | PASSED (22 s KVM) | PASSED (in performance run) | PASSED (in performance run) |
| Live sign-in (`user` / `live`) to desktop shell (`UNIFIED_OS_SESSION_OK`) | PASSED (performance probe, KVM) | NOT TESTED (live UEFI smoke does not sign in; installed UEFI sign-in is tested separately) | PASSED (312 s incl. probe) | PASSED (312 s incl. probe) |
| Built-in applications launch (per-app probe: 19 catalog apps) | — | — | PASSED (19/19 `status=ok`) | PASSED (19/19 `status=ok`) |
| Installer installs to disk (`UNIFIEDAUTO`, disposable QCOW2) | PASSED (65 s KVM) | PASSED (60 s KVM) | — | — |
| Installed system boots to greeter (`UNIFIED_OS_BOOT_OK`, `UNIFIED_OS_DESKTOP_OK`) | PASSED (12 s KVM) | PASSED (15 s KVM) | — | — |
| Installed account signs in to desktop (`UNIFIED_OS_SESSION_OK` via real greeter sendkey) | PASSED (3 s KVM) | PASSED (3 s KVM) | — | — |
| Diagnostics/Center/apps interactive GUI behaviour (export, APT transactions, Wine, archive/image operations) | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED |

Installer results are mirrored in `reports/INSTALLER_TEST_REPORT.md`; performance measurements and the full 19-app table are in `reports/PERFORMANCE_REPORT.md`.

## 4. Not covered by automated tests in this release

- Clicking through every GUI control (no GUI input automation for apps other than the greeter sign-in through QEMU `sendkey`; the per-app probe launches each application and measures memory, it does not click through its UI).
- App Center package install/remove/upgrade against the network (the code path is implemented and parsing unit tests pass; no automated network package transaction is scripted for the guest).
- Compatibility Center with Wine actually installed and running a Windows program; Waydroid with binder (unavailable in the provided VMs by design).
- Diagnostics Center interactive bundle export.
- Non-default performance modes (Ultra Lite, Desktop Standard, Compatibility Mode) and VirtualBox manual test.
- Audio, WiFi/Bluetooth, suspend/resume, physical hardware, Secure Boot, accessibility features, printer/scanner/camera.
- Recovery procedures in `docs/TROUBLESHOOTING.md` marked "(not tested)".
- Dynamic security/CVE scan of the installed package set.

All of the above are **NOT TESTED** (or **SKIPPED** where not applicable), never implied to pass.

## 5. Evidence provenance rules

- Only results recorded by CI from the exact artifact bundle are authoritative. The bundle from run #31 contains `SHA256SUMS.txt`, `build-metadata.txt` (commit SHA, container digest, APT snapshot, ISO SHA-256), and per-stage logs.
- ISO hash comparison (bytes downloaded == bytes built) is confirmed for the artifact ZIP downloaded on 2026-12-28; package-manifest consistency is checked from the dpkg database. Neither is a bit-for-bit reproducibility claim.
- QEMU tests in run #31 ran with KVM hardware virtualization (`runner-resources.txt`: `kvm_device: present`; `accel=kvm` in all JSON results), so boot/install/session timings are real KVM timings, not TCG estimates. Memory counters come from the guest kernel.
