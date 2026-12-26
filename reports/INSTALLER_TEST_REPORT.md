# UNIFIED OS Installer Test Report

- **Report date:** 2026-12-26
- **Overall result: NOT TESTED** — no ISO exists yet and no installer run has been executed.
- **Note:** this file is a placeholder. `scripts/test-installer.sh` regenerates it from the real run (and writes `artifacts/installer-test-results.json`). The generated report is authoritative once CI has run.

## 1. Method (implemented, not yet executed)

- **Target:** a disposable QCOW2 virtual disk (`INSTALLER_DISK_GB`, default 16 GiB) created under `artifacts/installer-work/`. No host disk is ever used.
- **Trigger:** the live ISO is booted with an extra 4 MB FAT disk labelled `UNIFIEDAUTO` containing `autoinstall.conf`:
  `TARGET=/dev/vda`, `HOSTNAME=unified-test`, `USERNAME=tester`, `FULLNAME=UNIFIED OS Tester`, `PASSWORD=<throwaway test value>`, `LOCALE=en_US.UTF-8`, `TIMEZONE=UTC`, `KEYBOARD=us`.
- **Install:** `unified-autoinstall.service` runs `/usr/bin/horizon-install-engine --unattended` with the password on standard input, logs engine lines prefixed `AUTO|` to the serial console, then powers off.
- **Installed boot:** the same QEMU firmware mode (BIOS SeaBIOS or UEFI OVMF) boots the installed disk. Required markers: `UNIFIED_OS_BOOT_OK`, `<hostname> login:` on ttyS0, `UNIFIED_OS_DESKTOP_OK`.
- **Sign-in:** after `SIGNIN_SETTLE` (5 s KVM / 20 s TCG), QEMU monitor `sendkey` types `tester`, Enter, the password, Enter into the real greetd greeter. Success requires `UNIFIED_OS_SESSION_OK` (PAM auth through greetd → `horizon-session` → labwc → `horizon-shell`).

## 2. Results

| Firmware | Install | Install time | Installed boot | Boot marker | Serial login prompt | Greeter | Greeter sign-in → desktop session | Session time | Notes |
|---|---|---|---|---|---|---|---|---|---|
| BIOS | NOT TESTED | — | NOT TESTED | — | — | — | NOT TESTED | — | not executed |
| UEFI | NOT TESTED | — | NOT TESTED | — | — | — | NOT TESTED | — | not executed |

## 3. Pass criteria (enforced by `scripts/test-installer.sh`)

- Install pass: `^UNIFIED_AUTOINSTALL_DONE`, `^AUTO\|DONE$`, `^AUTO\|STEP\|100\|` present and no `^AUTO\|ERROR\|` in the install serial log.
- Installed boot pass: `UNIFIED_OS_BOOT_OK`, `<hostname> login:`, `UNIFIED_OS_DESKTOP_OK`.
- Session pass: `UNIFIED_OS_SESSION_OK` after typing the credentials through the real greeter.
- Both BIOS and UEFI must pass for the overall result to be `PASSED`.

## 4. Evidence logs (produced by CI)

- `artifacts/logs/installer-install-bios.log`, `artifacts/logs/installer-installed-bios.log`
- `artifacts/logs/installer-install-uefi.log`, `artifacts/logs/installer-installed-uefi.log`
- `artifacts/installer-test-results.json`

## 5. Not covered by this automated test

- Manual GUI click-through of the installer wizard (same engine, invoked via `pkexec`).
- Installation on physical hardware, dual-boot, LUKS, custom partitioning, Secure Boot.
- Recovery from interrupted installs.
- VirtualBox manual installation (see `docs/VIRTUALBOX_INSTALLATION_GUIDE.md`, **NOT TESTED**).

Under TCG software emulation all timings are slow and are not performance measurements; pass/fail outcomes and memory counters are unaffected.
