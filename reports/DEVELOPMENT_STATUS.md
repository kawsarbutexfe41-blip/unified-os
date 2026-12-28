# UNIFIED OS — Development Status

- **Updated:** 2026-12-28
- **Overall status:** **DESKTOP EVALUATION 1.0 ISO BUILT AND AUTOMATED TESTS PASSED** — GitHub Actions run #31 (`52333649654`, commit `c2f80d68d8e0d1ed6d26179f78846ac947367840`) built `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` and passed live-image verification, QEMU BIOS/UEFI smoke, desktop unit/static tests, BIOS/UEFI installer + installed boot + greeter sign-in tests, and 2 GB/4 GB performance probes under KVM.
- **Artifact:** `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` — **728,760,320 bytes** (695.0 MiB), SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`, available from the run #31 `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` artifact (or `https://nightly.link/kawsarbutexfe41-blip/unified-os/actions/runs/52333649654/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.zip`).
- **Repository:** `https://github.com/kawsarbutexfe41-blip/unified-os` — `main` branch, HEAD `c2f80d6` for the tested build (docs refresh committed separately with `[skip ci]`).
- **Owner request:** Complete Desktop Edition evaluation release as one consolidated installable amd64 ISO with custom desktop, built-in applications, Application Center, Compatibility Center, Diagnostics Center, installer, automated tests, and final docs/reports — **satisfied for the automated scope below**.

## 1. Exact current state

| Item | State |
|---|---|
| Workspace | `G:\horizon-main\os build` — Git repo on `main`, tested build commit `c2f80d68d8e0d1ed6d26179f78846ac947367840`; docs/reports refreshed 2026-12-28 |
| Remote / CI | `origin` = `https://github.com/kawsarbutexfe41-blip/unified-os.git` (public). Workflows: `ci.yml` (unprivileged preflight), `build-iso.yml` (`build-desktop-evaluation-iso`). Run #31 green (`BUILD=PASSED`, `TESTS=PASSED`) |
| Source code | `desktop/` single Cargo package `horizon-desktop` (22 staged executables, 24 test binaries, 8 lib modules), `config/live-build/` (auto/config, 115-package list, includes, chroot hook), `scripts/` (build/test/evidence), `installer/` (`horizon-install-engine`), `.github/workflows/` |
| Preflight / static checks | **PASSED** in CI run #31 and locally (`bash -n`, `python -m py_compile`, `scripts/ci-preflight.sh`) |
| Rust compilation / unit tests | **PASSED** — `cargo build --release --offline` with rustc/cargo 1.85.1, 71 locked crates; 61 tests passed, 0 failed, 0 ignored |
| Desktop static checks | **PASSED** 11/11 (`desktop-test-results.md`) |
| ISO artifact | **PASSED** — built by `lb build` in run #31; genuine live-image verification PASSED (`live-image-check.txt`); 570 installed packages; no non-free firmware |
| QEMU BIOS / UEFI live smoke | **PASSED** — BIOS 24 s, UEFI 22 s (KVM); markers `UNIFIED_OS_BOOT_OK`, `unified-os login:`, `UNIFIED_OS_DESKTOP_OK greeter=running` |
| Installer tests (BIOS + UEFI, disposable QCOW2) | **PASSED** — BIOS install 65 s, installed boot 12 s, session 3 s; UEFI install 60 s, installed boot 15 s, session 3 s; `UNIFIED_OS_SESSION_OK shell=running` |
| Desktop runtime / app launch tests | **PASSED (launch + memory probe)** — 19/19 catalog apps `status=ok` in 2048 MiB and 4096 MiB VMs; interactive GUI click-through **NOT TESTED** |
| Performance measurements (2 GB / 4 GB) | **MEASURED** — 2 GB idle MemAvailable 1,481,284 KiB, user-space PSS 342,445 KiB; 4 GB idle MemAvailable 3,390,552 KiB, user-space PSS 341,745 KiB; 19/19 apps ok; 200 MiB stretch PSS target **NOT MET** (not a blocker) |
| VirtualBox manual test | **NOT TESTED** (owner-run, optional; see `docs/VIRTUALBOX_INSTALLATION_GUIDE.md`) |
| Physical hardware / audio / WiFi / Secure Boot / Wine / Waydroid / guest APT transactions | **NOT TESTED** or **NOT SUPPORTED by design** — see `reports/FINAL_TEST_REPORT.md` and `docs/COMPATIBILITY_MATRIX.md` |
| Android / LineageOS PC tree | Read-only integration of portable pieces completed earlier (`61c6df8`, `e97fead`); **owner cancelled further tree work** ("nah thak kichu kora lagbena") — tree untouched |
| Final docs/reports | Refreshed 2026-12-28 from run #31 evidence: `docs/FINAL_BUILD_GUIDE.md`, `docs/VIRTUALBOX_INSTALLATION_GUIDE.md`, `docs/USER_GUIDE.md`, `docs/TROUBLESHOOTING.md`, `docs/COMPATIBILITY_MATRIX.md`, `reports/FINAL_BUILD_REPORT.md`, `reports/FINAL_TEST_REPORT.md`, `reports/INSTALLER_TEST_REPORT.md`, `reports/PERFORMANCE_REPORT.md`, `reports/SECURITY_AUDIT.md`, `reports/LICENSING_AUDIT_FINAL.md` |

## 2. What was built

- **Desktop suite** (`desktop/`, single Cargo package `horizon-desktop`): `horizon-shell` (panel, dock, launcher, overview, notifications, control center, desktop/background/context menu), `horizon-greeter`, `horizon-files`, `horizon-settings`, `horizon-taskman` (PSS/RSS), `horizon-terminal` (built-in command console, not a PTY), `horizon-editor`, `horizon-viewer`, `horizon-browser` (validated start page/launcher for Firefox ESR), `horizon-archive`, `horizon-sysinfo`, `horizon-appcenter` (APT via pkexec, validated package names), `horizon-compat` (Wine optional 64-bit first; Waydroid only with binder, never auto-start; labelled mobile-style desktop simulation; no macOS claim), `horizon-diagnostics` (redacted, user-reviewed export, no upload), `horizon-installer` (GTK4 wizard), `horizon-perf-set`, plus `horizon-spotlight`, `horizon-clipboard`, `horizon-health`, `horizon-webapps`, `horizon-wallpaper`, `horizon-welcome` and helper binaries (22 staged executables).
- **Session**: greetd → `horizon-greeter-session` (cage, unprivileged `greeter`) → `horizon-greeter` → `horizon-session` (labwc, software-rendering fallback) → `horizon-shell` + `lxpolkit` + `dunst`; live image auto-opens installer.
- **Installer**: custom Horizon Installer — GTK4 UI + privileged bash engine (`horizon-install-engine`) via pkexec; GPT layout (2 MiB BIOS boot + 512 MiB FAT32 ESP + ext4 root); rsync copy; live package/user removal; account creation; root lock; GRUB BIOS + UEFI; fstab/UUID; initramfs; logging markers; strict target safety refusals.
- **Unattended test path**: `UNIFIEDAUTO` FAT trigger → `unified-autoinstall.service` → engine `--unattended` → poweroff.
- **Performance probe**: `UNIFIEDPERF` FAT trigger → `unified-perf-probe.sh` after sign-in → `UNIFIED_PERF_*` serial lines → `scripts/perf_report.py`.
- **Markers**: `unified-boot-marker.service`, `unified-desktop-marker.service` (`UNIFIED_OS_BOOT_OK/FAILED`, `UNIFIED_OS_DESKTOP_OK/FAILED`, `UNIFIED_OS_SESSION_OK/TIMEOUT`).
- **Tests**: `scripts/qemu-smoke.sh`, `scripts/test-desktop.sh`, `scripts/test-installer.sh`, `scripts/test-performance.sh`, `scripts/collect-evidence.sh`, `scripts/verify-live-image.sh`, `scripts/ci-run.sh`, `scripts/ci-preflight.sh`.
- **CI**: `.github/workflows/ci.yml` and `.github/workflows/build-iso.yml` (preflight + digest-pinned Debian trixie container on trusted main push/dispatch + owner artifact + raw logs + final gate; SHA-pinned actions; `permissions: contents: read`).

## 3. Remaining open items (non-blocking for evaluation)

| Item | State |
|---|---|
| VirtualBox manual evaluation | **NOT TESTED** — owner-run using `docs/VIRTUALBOX_INSTALLATION_GUIDE.md` |
| Cosmetic `/etc/issue` hint on installed system | Known issue (recorded in `reports/SECURITY_AUDIT.md` F-08 / `reports/INSTALLER_TEST_REPORT.md` §6); not fixed to keep the tested ISO hash stable |
| Guest `apt-get update` / package transactions | **NOT TESTED** in CI; snapshot `20261218T000000Z` metadata is past `Valid-Until` (image sets `Check-Valid-Until=false` for the controlled snapshot) |
| `desktop/Cargo.lock` committed | Open follow-up (generated at build time, 71 crates, currently uncommitted) |
| Dynamic CVE scan of package set | **NOT TESTED** (recommended follow-up) |
| Public redistribution obligations | Open items in `reports/LICENSING_AUDIT_FINAL.md` §7 (source offer, Firefox trademark review, Cargo.lock) |

## 4. Next steps for the owner

1. Download the artifact bundle from run #31 and verify the ISO SHA-256 (`3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`, 728,760,320 bytes).
2. Optionally run the VirtualBox manual evaluation (1536 MB guest on the 4 GB laptop; BIOS VM first) and record results in `docs/VIRTUALBOX_INSTALLATION_GUIDE.md` §5.
3. Any further UI/feature fixes should be done as a fresh change and a new CI run, updating reports from that run's evidence.
