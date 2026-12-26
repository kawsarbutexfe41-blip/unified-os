# UNIFIED OS — Development Status

- **Updated:** 2026-12-26
- **Overall status:** **SOURCE COMPLETE — BUILD AND RUNTIME TESTS NOT EXECUTED (blocked on GitHub repository access).** No ISO exists yet; no build, QEMU, installer or performance test has run.
- **Active owner request:** Complete Desktop Edition evaluation release as one consolidated installable amd64 ISO (`UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso`) with custom desktop, built-in applications, Application Center, Compatibility Center, Diagnostics Center, installer, automated tests, and final docs/reports.

## 1. Exact current state

| Item | State |
|---|---|
| Workspace | `G:\horizon-main\os build` — Git repo on `main`, baseline commit `b6b7cc6`; all implementation files are uncommitted in the working tree (ready to commit). |
| Remote / CI | **No remote configured; no GitHub token or `gh` CLI locally.** Owner must provide the private `unified-os` repository URL and Git auth. |
| Source code | **Complete (uncommitted):** `desktop/` Rust/GTK4 workspace (16 binaries + 8 lib modules), `config/live-build/` (auto/config, 109-package list, includes, chroot hook), `scripts/` (build, test, evidence), `.github/workflows/` (ci.yml, build-iso.yml). |
| Static checks | **PASSED locally:** `bash -n` on all shell scripts/hook/session scripts; `rustfmt` syntax parse on all `.rs` files; `python -m py_compile` on Python helpers; `test-desktop.sh` static checks (labwc XML/keybinds, desktop entries vs catalog, greetd/units/hook, installer engine static safety, package policy, live branding). |
| Rust compilation / unit tests | **NOT TESTED** — local Windows host has no GTK4 dev libraries or Debian crate registry. Runs in CI. |
| ISO artifact | **None.** `lb build` has not run. |
| QEMU BIOS / UEFI live smoke | **NOT TESTED.** |
| Installer tests (BIOS + UEFI, disposable QCOW2) | **NOT TESTED.** |
| Desktop runtime / app launch tests | **NOT TESTED.** |
| Performance measurements (2 GB / 4 GB) | **NOT TESTED / NOT MEASURED.** |
| VirtualBox manual test | **NOT TESTED** (owner-run, optional). |
| Final docs/reports | **Written** with honest NOT TESTED status: `docs/FINAL_BUILD_GUIDE.md`, `docs/VIRTUALBOX_INSTALLATION_GUIDE.md`, `docs/USER_GUIDE.md`, `docs/TROUBLESHOOTING.md`, `docs/COMPATIBILITY_MATRIX.md`, `reports/FINAL_BUILD_REPORT.md`, `reports/FINAL_TEST_REPORT.md`, `reports/INSTALLER_TEST_REPORT.md`, `reports/PERFORMANCE_REPORT.md`, `reports/SECURITY_AUDIT.md`, `reports/LICENSING_AUDIT_FINAL.md`. |

## 2. What was built (source)

- **Desktop suite** (`desktop/`, single Cargo package `horizon-desktop`): `horizon-shell` (panel, dock, launcher, overview, notifications, control center, desktop/background/context menu), `horizon-greeter`, `horizon-files`, `horizon-settings`, `horizon-taskman` (PSS/RSS), `horizon-terminal` (built-in command console, not a PTY), `horizon-editor`, `horizon-viewer`, `horizon-browser` (start page/launcher for Firefox ESR), `horizon-archive`, `horizon-sysinfo`, `horizon-appcenter` (APT via pkexec), `horizon-compat` (Wine optional 64-bit first; Waydroid only with binder, never auto-start; labelled mobile-style desktop simulation; no macOS claim), `horizon-diagnostics` (redacted, user-reviewed export, no upload), `horizon-installer` (GTK4 wizard), `horizon-perf-set` (performance mode helper).
- **Session**: greetd → `horizon-greeter-session` (cage, unprivileged `greeter`) → `horizon-greeter` → `horizon-session` (labwc, software-rendering fallback) → `horizon-shell` + `lxpolkit` + `dunst`; live image auto-opens installer.
- **Installer**: custom Horizon Installer — GTK4 UI + privileged bash engine (`horizon-install-engine`) via pkexec; GPT layout (2 MiB BIOS boot + 512 MiB FAT32 ESP + ext4 root); rsync copy; live package/user removal; account creation; GRUB BIOS + UEFI; fstab/UUID; initramfs; logging markers; strict target safety refusals.
- **Unattended test path**: `UNIFIEDAUTO` FAT trigger → `unified-autoinstall.service` → engine `--unattended` → poweroff.
- **Performance probe**: `UNIFIEDPERF` FAT trigger → `unified-perf-probe.sh` after sign-in → `UNIFIED_PERF_*` serial lines → `scripts/perf_report.py`.
- **Markers**: `unified-boot-marker.service` (`UNIFIED_OS_BOOT_OK/FAILED`), `unified-desktop-marker.service` (`UNIFIED_OS_DESKTOP_OK/FAILED`, `UNIFIED_OS_SESSION_OK/TIMEOUT`).
- **Tests**: `scripts/qemu-smoke.sh` (live BIOS/UEFI), `scripts/test-desktop.sh` (cargo test + static checks), `scripts/test-installer.sh` (BIOS+UEFI unattended install → installed boot → greeter sign-in via sendkey), `scripts/test-performance.sh` (2 GB/4 GB VMs), `scripts/collect-evidence.sh`, `scripts/ci-run.sh`, `scripts/ci-preflight.sh`.
- **CI**: `.github/workflows/ci.yml` (unprivileged preflight on push/PR), `.github/workflows/build-iso.yml` (preflight + privileged digest-pinned Debian trixie container build/tests + owner artifact + raw logs + final gate; trusted events only; SHA-pinned actions; `permissions: contents: read`).

## 3. Blockers

| Blocker | Owner action needed |
|---|---|
| Push to GitHub and run Actions | Provide private `unified-os` repository URL and configure Git auth on this machine (never paste tokens in chat). Then: `git remote add origin <url>`, push `main`, watch the `build-desktop-evaluation-iso` workflow. |
| First CI run will exercise unverified paths | Compile 16 GTK4 binaries offline against Debian crates; live-build in privileged container from snapshot; greetd→cage→labwc software rendering in QEMU; GRUB BIOS+UEFI in chroot; installed-disk OVMF boot; sendkey sign-in timing under TCG; 420-minute job timeout. Failures will be fixed forward from logs. |

## 4. Next steps

1. Commit working tree locally with executable bits set in the Git index for scripts/hook/session/engine/autostart files.
2. Owner provides repo URL + auth → add remote, push `main`, trigger workflow.
3. Iterate on CI failures until build + all four test stages pass; collect evidence bundle.
4. Update `reports/FINAL_BUILD_REPORT.md`, `reports/FINAL_TEST_REPORT.md`, `reports/INSTALLER_TEST_REPORT.md`, `reports/PERFORMANCE_REPORT.md`, `reports/DEVELOPMENT_STATUS.md` from the real evidence bundle (ISO size, SHA-256, PASSED/FAILED per stage, measured memory).
5. Deliver final response sections A–G with the ISO artifact link, hash, test results, feature status, known problems, VirtualBox guide and report locations.
