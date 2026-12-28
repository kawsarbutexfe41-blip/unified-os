# UNIFIED OS — Troubleshooting and Recovery

This guide covers the evaluation release `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso`. Recovery steps marked **(not tested)** have not been executed end-to-end; they are documented from the implementation and standard Debian practice.

Never include passwords, tokens or personal data in bug reports or logs. The installer engine never logs the account password; do not add it to a report manually.

## 1. First: capture evidence

| Where | What you get |
|---|---|
| VM serial port `ttyS0` (115200 8N1) or the VirtualBox/QEMU serial file | Kernel messages, `UNIFIED_OS_BOOT_OK` / `UNIFIED_OS_BOOT_FAILED reason=...`, `UNIFIED_OS_DESKTOP_OK` / `UNIFIED_OS_DESKTOP_FAILED`, `UNIFIED_OS_SESSION_OK` / `UNIFIED_OS_SESSION_TIMEOUT`, installer `AUTO|STEP|...` lines |
| Screen (VGA) | ISOLINUX/GRUB menu, kernel messages, greeter or desktop |
| `/tmp/horizon-installer-<pid>.log` (live session) and `/var/log/horizon-install.log` (installed system) | Installer engine log with `STEP|percent|message`, `ERROR|message`, `DONE` |
| Diagnostics Center | Redacted, user-reviewed diagnostic bundle; never auto-uploaded |
| Installed system `journalctl -b` (terminal VT) | System services (greetd, labwc session, markers) |

## 2. Live ISO does not boot / black screen

1. **Check the SHA-256** of the ISO against `.sha256` (see `docs/VIRTUALBOX_INSTALLATION_GUIDE.md`). Do not debug a corrupt download.
2. **Firmware:** the image supports BIOS and UEFI. For UEFI, enable EFI in the VM and use the `GRUB` menu entry. For BIOS, use the default ISOLINUX entry. Do not mix a BIOS VM with a UEFI-only boot entry.
3. **Boot menu:** choose the default live entry, not a submenu entry.
4. **Graphics fallback:** if the kernel boots (serial output present) but the screen stays black after the greeter should appear:
   - Wait 2–3 minutes on slow hosts (TCG/QEMU without KVM, VirtualBox on a 4 GB host).
   - Make sure the display controller is VMSVGA with 64 MB video and 3D Acceleration unchecked (VirtualBox), or `-vga std` (QEMU).
   - The session and greeter force software rendering when no `/dev/dri/renderD*` exists (`WLR_RENDERER=pixman`, `LIBGL_ALWAYS_SOFTWARE=1`). No GPU driver or non-free firmware is shipped.
   - Switch VTs with `Ctrl+Alt+F2`/`F3`: a text login prompt for the live user (`user` / `live`) lets you inspect `journalctl -b`, `pgrep -a labwc`, `pgrep -a horizon-greeter` from the console.
   - If the greeter process crashes, greetd logs are in `journalctl -u greetd -b`. You can start the session manually from a text console after login with `/usr/bin/horizon-session` **(not tested in this form)**.
5. **Safe graphics / no GRUB menu:** hold `Shift` (BIOS) or press `Esc` (UEFI) during boot to reach the GRUB menu; the serial console kernel arguments (`console=tty0 console=ttyS0,115200n8`) are already in the image.
6. **No network:** WiFi/Bluetooth need firmware that is excluded by policy (no non-free firmware). Ethernet NICs with free drivers work through NAT. The desktop itself does not require network access; Application Center and Wine installation do.

## 3. Boot markers explained

| Marker | Meaning |
|---|---|
| `UNIFIED_OS_BOOT_OK kernel=... system=...` | Early boot reached multi-user; systemd, D-Bus, labwc, cage, horizon binaries/configs, greetd config and greetd enablement all validated. |
| `UNIFIED_OS_BOOT_FAILED reason=...` | One of the boot prerequisites above is missing or misconfigured; the reason names it. |
| `UNIFIED_OS_DESKTOP_OK greeter=running` | The GTK4 greeter process is running under the greetd/cage session. |
| `UNIFIED_OS_DESKTOP_FAILED reason=greeter-not-running-after-...` | greetd/cage/horizon-greeter did not start within the timeout; inspect `journalctl -u greetd -b`. |
| `UNIFIED_OS_SESSION_OK shell=running` | A user signed in through the greeter and the labwc session plus `horizon-shell` are running. |
| `UNIFIED_OS_SESSION_TIMEOUT` | Nobody signed in within the session timeout (live image default: 6 hours). |

## 4. Sign-in problems

- Use the on-screen hint: live image `user` / `live`; installed system: the account you created. Keyboard layout at the greeter is the kernel default `us`; avoid layout-dependent characters in passwords if you configured a non-US layout during install.
- "Authentication failed" means PAM rejected the credentials (wrong username/password). The greeter does not reveal whether the account exists.
- If the greeter accepts the password but the screen returns to the greeter or stays black, the session failed to start; log in on a VT and check `journalctl -b -u greetd`, `journalctl -b --user-unit` or `~/.local/share/labwc`/session logs.
- If you are locked out of the installed system, boot the live ISO, open the Terminal app (or a VT), mount the installed root and use `chroot` to reset the password (`passwd <user>`). Commands such as `lsblk`, `mount`, `chroot` are available in the live image **(recovery not tested)**; be careful to identify the installed partition (the largest ext4 partition of the target disk).

## 5. Installer problems

The installer UI shows the engine's last `ERROR|...` line. The full log is at `/tmp/horizon-installer-<pid>.log` (the path is printed in the error dialog) and is copied to `/var/log/horizon-install.log` when installation succeeds.

| Message / symptom | Cause and action |
|---|---|
| Installer does not open automatically | Only the live image auto-opens it after sign-in. Open it from the dock, Application Center, or `Super+Space` launcher ("Install UNIFIED OS"). |
| `pkexec` dialog or authentication fails | `lxpolkit` is the polkit agent in the session. Ensure you are in the live `user` account and enter `live` (live) or your installed account password. If the polkit prompt never appears, run `horizon-installer` from a terminal VT after signing in and check `journalctl -b`. |
| Target disk missing from the list | Only whole disks ≥ 8 GiB that are not the live medium, not mounted, not part of active swap, and without active device-mapper/LVM/crypt holders are listed. In VirtualBox make sure the virtual disk (≥ 25 GB recommended) is attached. |
| "Refusing to erase mounted or live disks" / active swap / holders | Something on the target is in use. Reboot the live image and select only the VM's empty disk. |
| Disk too small | The engine requires at least 8 GiB; use a ≥ 25 GB virtual disk. |
| Install fails during copy | Disk full or I/O error. Check the serial log/VirtualBox disk; retry on a fresh virtual disk. |
| GRUB/UEFI step fails | The target must be partitioned as GPT by the installer; the UEFI fallback loader is installed at `/boot/efi/EFI/BOOT/BOOTX64.EFI`. Reboot the live ISO and retry; capture `/tmp/horizon-installer-*.log`. |
| Installed VM does not boot (BIOS) | Ensure the ISO was removed from the optical drive and the virtual disk is first in boot order; the BIOS bootloader is GRUB `i386-pc`. |
| Installed VM does not boot (UEFI, OVMF/EDK2) | Keep the same firmware (OVMF) and let the disk's `EFI/BOOT/BOOTX64.EFI` load. Secure Boot is not claimed: use non-Secure-Boot firmware. |
| "Installation finished" but reboot shows the greeter in live mode | The ISO is still attached or booted first; remove it and reboot from the hard disk. |

### Recovery of a failed installation **(not tested)**

1. Boot the live ISO. Your virtual disk is untouched until you press Install; the engine only erases the disk after all validations and the explicit confirmation.
2. From the live Terminal or a VT you can inspect the disk with `lsblk`, and save a copy of `/tmp/horizon-installer-*.log` before shutting down.
3. If an installation was interrupted mid-copy, the disk is in an undefined state: rerun the installer on a fresh virtual disk. There is no automatic resume.

## 6. Desktop problems

| Symptom | Action |
|---|---|
| Desktop feels slow | Settings → Performance Mode → **Ultra Lite**; close unused apps; in a VM do not enable 3D acceleration or assign more video memory than the host can spare. Under QEMU without KVM/TCG expect slow startup. |
| A shortcut does nothing | Window-manager shortcuts are handled by labwc (`/etc/xdg/labwc/rc.xml`); shell shortcuts forward to the running shell over `$XDG_RUNTIME_DIR/unifiedos-shell.sock`. Check that `horizon-shell` is running (`pgrep -a horizon-shell` from a VT). |
| Launcher/overview/notifications stuck open | Press `Ctrl+Alt+K` (close all overlays) or `Esc`. |
| Notifications not shown | The daemon is `dunst` (started by labwc autostart). Check `pgrep -a dunst`; Do Not Disturb is toggled in the Control Center. |
| Terminal app cannot run an interactive program | By design the Terminal is a built-in non-interactive command console, not a PTY. Use a VT or serial console for interactive tools. |
| Browser app shows its start page, not a web page | The Browser app is a start page/launcher; pages open in Firefox ESR. Ensure `firefox-esr` is installed in the image and check the error shown by the app. |
| No sound | Audio runs through PipeWire/WirePlumber and ALSA; audio output is not verified in VMs. Check `wpctl status` from a console. |
| Time or keyboard layout wrong | Re-run the installer settings or adjust `/etc/default/keyboard`, `/etc/localtime`, `/etc/locale.gen` on the installed system; the installer sets these at install time. |

## 7. Application Center problems

- Errors are shown verbatim in the output pane (for example network failure, GPG signature error, unmet dependencies). The Application Center never bypasses APT signature verification and never adds repositories.
- **Network errors:** check NAT networking and DNS (`ping`, `apt-get update` from the command console). WiFi firmware is not included.
- **Locked dpkg/apt:** wait for another package operation to finish, then retry.
- **Authentication:** package operations run through `pkexec`; enter your account password in the polkit prompt.
- A failed upgrade is never hidden: re-run Refresh then Upgrade after fixing the reported error.

## 8. Compatibility Center problems

- **Wine not listed as installed:** Wine is optional and not preinstalled. Install it with the Application Center if the repository provides it; 64-bit first. 32-bit apps require i386 multiarch and are not promised.
- **Waydroid/Android unavailable:** expected when the kernel does not expose binder devices — always the case in the provided VM configurations. Waydroid is never auto-started, and no Android compatibility is simulated.
- **Mobile-style preview:** this is a desktop simulation labelled as such; it is not Android or a phone image.
- **macOS applications:** not supported; there is no compatibility layer for them.

## 9. Diagnostics bundle

Use **Diagnostics Center → Export bundle**. Review the content list before sharing; the bundle is redacted and never uploaded automatically. If you need the serial log as well, attach it separately after checking it contains no personal data.

## 10. Known release limitations (do not file as surprises)

VirtualBox manual testing is **NOT TESTED** by the project; Secure Boot is disabled; no non-free firmware/drivers; audio, camera, Bluetooth and WiFi hardware are not verified; accessibility features are minimal; no PTY terminal; Waydroid/Android is unavailable in VMs; Wine is optional; no mobile ARM64 phone image is claimed.

- **Cosmetic: installed system console shows the live-image hint.** On the installed system, `/etc/issue` still prints `Live evaluation image - login user: user, password: live (no network services)` above the login prompt on VT/serial consoles, because the installer engine does not rewrite `/etc/issue`. The live `user` account is removed and only the account you created exists (root is locked); to tidy the banner on an installed system, edit `/etc/issue` as root/sudo. Recorded as a known cosmetic issue from CI run #31.
- **Installed-system `apt-get update`:** the image's APT is configured for the controlled snapshot `20261218T000000Z` and sets `Acquire::Check-Valid-Until=false`; guest-side `apt-get update`/install transactions were **NOT TESTED** in CI run #31. If `apt-get update` fails on your network, check `/etc/apt/sources.list.d/` and DNS/NAT first.

## 11. Hardware quirks carried over from the LineageOS PC tree

These quirks are staged in the image and are **NOT TESTED** on the named physical hardware; they are guarded so they do nothing on other machines.

- **Sleep mode:** at boot, `unified-tune.sh` prefers S3 (`deep`) when `/sys/power/mem_sleep` lists it. To override, add `unified.mem_sleep=s2idle` (or `unified.mem_sleep=deep`) to the kernel command line in the boot loader. Inspect the current choice with `cat /sys/power/mem_sleep` (the bracketed value is active).
- **Microsoft Surface Go / Go 2 / Go 3 phantom keyboard:** `unified-tune.sh` releases the firmware-reported `i8042 KBD port` so a detachable Type Cover works as expected. Only exact Surface Go DMI names are affected. Check `dmesg | grep i8042` or `/sys/devices/platform/i8042/serio*/description`.
- **Dell Latitude 7410 Chromebook Enterprise brightness keys:** `/etc/udev/hwdb.d/61-unified-keyboard.hwdb` maps the Wilco EC scan codes; the chroot hook compiles it with `systemd-hwdb update`. On the installed system, verify with `sudo systemd-hwdb query 'evdev:atkbd:dmi:bvn*:bvr*:bd*:svnGOOGLE:pnDrallion*:*'` (the command is diagnostic only).
- **Memory tuning:** `vm.page-cluster=0` avoids zram read-ahead waste and `vm.max_map_count` is raised to 1048576 only when lower. Check with `sysctl vm.page-cluster vm.max_map_count`.
- **Attribution and inventory:** `docs/ANDROID_LINEAGE_PC_INTEGRATION.md`, `LICENSES/Apache-2.0.txt` and `THIRD_PARTY_NOTICES`.
