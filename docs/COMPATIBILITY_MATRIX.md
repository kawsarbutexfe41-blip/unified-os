# UNIFIED OS — Compatibility Matrix (Desktop Evaluation 1.0, amd64)

Status labels: **PASSED** / **FAILED** / **SKIPPED** / **NOT TESTED**. Runtime results below are from GitHub Actions run #31 (`52333649654`, commit `c2f80d68d8e0d1ed6d26179f78846ac947367840`) on `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` (728,760,320 bytes, SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`), which built the image and ran all automated tests. Rows not exercised by that run remain **NOT TESTED** or **NOT SUPPORTED** exactly as labelled. Full results: `reports/FINAL_TEST_REPORT.md` and the evidence bundle.

## 1. Virtualization platforms and firmware

| Platform / firmware | Expected support | Automated evidence | Manual evidence | Status |
|---|---|---|---|---|
| QEMU — BIOS (SeaBIOS, `-machine pc -vga std`) | Live boot → greeter; install → boot → greeter sign-in → desktop | `scripts/qemu-smoke.sh` PASSED in 24 s (KVM); `scripts/test-installer.sh` BIOS install PASSED 65 s, installed boot 12 s, greeter sign-in session PASSED 3 s; 2048/4096 MiB performance VMs PASSED | — | **PASSED** |
| QEMU — UEFI (OVMF, `-machine q35 -vga std`) | Live boot → greeter; install (UEFI GRUB fallback path) → boot → greeter sign-in → desktop | `scripts/qemu-smoke.sh` PASSED in 22 s (KVM); `scripts/test-installer.sh` UEFI install PASSED 60 s, installed boot 15 s, greeter sign-in session PASSED 3 s | — | **PASSED** |
| Oracle VirtualBox 7.x — BIOS (VMSVGA, 1536 MB, 1 vCPU, 64 MB video, NAT, ≥ 25 GB VDI) | Suggested manual evaluation configuration | — | `docs/VIRTUALBOX_INSTALLATION_GUIDE.md` | **NOT TESTED** |
| Oracle VirtualBox 7.x — UEFI (EFI enabled) | Optional manual evaluation | — | `docs/VIRTUALBOX_INSTALLATION_GUIDE.md` | **NOT TESTED** |
| VMware / Hyper-V / KVM with virt-manager | Not specifically tested; standard Debian amd64 UEFI/BIOS images usually work | — | — | **NOT TESTED** |
| Physical x86_64 hardware | Not tested; no non-free firmware means many WiFi/GPU devices are unsupported | — | — | **NOT TESTED** |
| Secure Boot | **Not supported/claimed** — image built with UEFI Secure Boot disabled; shim/GRUB signed packages are present but no Secure Boot verification is claimed | — | — | **NOT SUPPORTED (by design)** |
| ARM64 / phones / Mobile Edition | Out of scope for this ISO; device-gated future work, no generic ARM64 phone claim | — | — | **NOT APPLICABLE** |

## 2. Memory and performance modes

| RAM | Desktop Evaluation target | Automated probe | Status |
|---|---|---|---|
| 2 GB VM (2048 MiB) | Important target; Desktop Lite default | `scripts/test-performance.sh` (live ISO, greeter sign-in, in-guest probe) — boot_ok, session_ok, probe_complete, 19/19 apps launched; idle MemAvailable 1,481,284 KiB, user-space PSS 342,445 KiB | **PASSED** |
| 4 GB VM (4096 MiB) | Secondary measurement point | `scripts/test-performance.sh` — boot_ok, session_ok, probe_complete, 19/19 apps launched; idle MemAvailable 3,390,552 KiB, user-space PSS 341,745 KiB | **PASSED** |
| 1536 MB VirtualBox VM (4 GB host) | Suggested manual evaluation value | — | **NOT TESTED** |
| < 2 GB (e.g. 1024 MB) | Not a target; may boot live but installation needs disk space and RAM headroom | — | **NOT TESTED** |

Performance modes available in Settings/Control Center: **Ultra Lite**, **Desktop Lite (default)**, **Desktop Standard**, **Compatibility Mode**. Measurements above cover the default Desktop Lite mode only; other modes are **NOT TESTED** in this release. The 200 MiB idle user-space PSS is a stretch target, not a release blocker; the measured 334.4 MiB (2 GB) / 333.7 MiB (4 GB) does **not** meet that stretch target and is recorded as not a blocker.

## 3. Hardware support expectations

| Hardware | Expectation | Notes |
|---|---|---|
| CPU | x86_64 with SSE2; amd64 kernel | QEMU KVM amd64 boot/install/session **PASSED**; 1+ vCPU; 2 vCPU used in tests |
| RAM | 2 GB target; runs in 4 GB VM | 2048 MiB and 4096 MiB both **PASSED**; figures in `reports/PERFORMANCE_REPORT.md` |
| Disk | ≥ 8 GiB minimum enforced by installer; ≥ 25 GB recommended | Installer **PASSED** on a 16 GiB disposable QCOW2 under QEMU BIOS and UEFI; GPT: 2 MiB BIOS boot + 512 MiB FAT32 ESP + ext4 root; ≥ 25 GB VirtualBox VDI **NOT TESTED** |
| Display / GPU | Any VGA/VMware/VMSVGA/QEMU std VGA via software rendering (`pixman`, `LIBGL_ALWAYS_SOFTWARE=1`); DRM render nodes allow the default renderer path | QEMU `-vga std` software rendering **PASSED** (greeter, desktop session); no GPU acceleration or non-free GPU firmware; hardware 3D **NOT TESTED** |
| Input | PS/2, USB HID keyboards/mice handled by labwc/libinput | QEMU monitor `sendkey` typing through the real greeter **PASSED** (BIOS and UEFI installed systems, live performance VMs); physical keyboards/mice and touch/multi-touch **NOT TESTED** |
| Storage controllers | virtio-blk (QEMU), IDE/SATA (VirtualBox/QEMU), NVMe via kernel | Installer on QEMU virtio-blk (`/dev/vda`) **PASSED** (BIOS + UEFI); installer refuses device-mapper/LVM/crypt holders and active-swap targets (static checks only — **NOT TESTED** at runtime); encrypted disks **NOT SUPPORTED** by installer |
| Filesystems (data volumes) | ext4 root created by installer; exFAT/NTFS/FAT32 tools present in image (`exfatprogs`, `ntfs-3g`, `dosfstools`) | Data-volume mounting/read-write **NOT TESTED** |
| Audio | PipeWire + WirePlumber + ALSA present | Output/input in VMs **NOT TESTED** |
| Wired network | DHCP via NetworkManager/NAT | Guest network/APT transaction **NOT TESTED** (the build container downloaded from the pinned snapshot during the build, not the guest) |
| WiFi / Bluetooth | BlueZ, iwd, wpasupplicant included, **but no non-free firmware** | Most WiFi/Bluetooth hardware **NOT SUPPORTED** |
| Printers, scanners, cameras, fingerprint | Not included/configured | **NOT SUPPORTED** |
| Power management (battery, suspend, brightness) | UPower + brightnessctl included | VM suspend/battery **NOT TESTED** |

## 4. Software compatibility

| Category | Status | Details |
|---|---|---|
| Native UNIFIED OS / Debian amd64 packages (`.deb`, APT) | Supported via Application Center / APT with signed repositories | Application Center app launches **PASSED** in the per-app probe; actual package install/remove/upgrade over the guest network **NOT TESTED** |
| First-party apps (19 catalog apps probed) | Installed in image; `/usr/bin/horizon-*` 22 staged binaries | Per-app launch and memory probe **PASSED** 19/19 in both 2048 MiB and 4096 MiB VMs; interactive GUI control click-through **NOT TESTED** |
| Firefox ESR web browsing | Included (`firefox-esr`); Browser app launches/validates URLs | Browser app launch **PASSED**; Firefox ESR rendering/network browsing **NOT TESTED** at runtime |
| Flatpak / Snap | Not included | **NOT SUPPORTED** |
| AppImage | Not integrated | **NOT TESTED / not promised** |
| Windows applications via Wine | Optional, **not preinstalled**, 64-bit first; 32-bit depends on i386 multiarch (not promised) | Compatibility Center app launch **PASSED**; Wine install and running a Windows program **NOT TESTED** |
| Android apps via Waydroid | Only if kernel exposes binder devices (never in provided VM configs); never auto-started | **NOT SUPPORTED in provided VMs** (honestly reported by Compatibility Center per static review) |
| "Mobile-style preview" | Desktop simulation only, labelled as such; not Android, not Mobile Edition | App launches **PASSED** in probe; simulation behaviour **NOT TESTED** |
| Native macOS software | No support; no emulation claim | **NOT SUPPORTED** |
| EXE/MSI installers | Only through optional Wine; no Windows integration promised | **NOT TESTED** |
| ZIP, TAR (gz/xz/bz2), 7z archives | Archive Manager uses `zip`/`unzip`/`tar`/`7z` | App launch **PASSED**; archive operations **NOT TESTED** at runtime |
| PNG, JPEG, WebP, SVG images | Image Viewer | App launch **PASSED**; rendering/editing **NOT TESTED** at runtime |

## 5. Installer compatibility

| Scenario | Result | Notes |
|---|---|---|
| Unattended install to disposable QCOW2 via `UNIFIEDAUTO` trigger, BIOS | **PASSED** | `scripts/test-installer.sh` BIOS mode, KVM, 65 s; no `AUTO\|ERROR\|`, `AUTO\|DONE` present |
| Unattended install to disposable QCOW2 via `UNIFIEDAUTO` trigger, UEFI | **PASSED** | `scripts/test-installer.sh` UEFI mode, KVM, 60 s; UEFI GRUB fallback loader |
| Installed system boot + greeter sign-in + desktop session (BIOS/UEFI) | **PASSED** | BIOS: boot 12 s, session 3 s; UEFI: boot 15 s, session 3 s; `UNIFIED_OS_BOOT_OK`, `UNIFIED_OS_DESKTOP_OK`, `UNIFIED_OS_SESSION_OK` all seen |
| Manual GUI installer | **NOT TESTED** | Uses same engine via pkexec; no separate automated GUI-click test |
| Dual boot / alongside another OS | **NOT SUPPORTED** — installer erases the selected whole disk (single OS) | |
| Full-disk encryption / LUKS | **NOT SUPPORTED** | |
| Custom manual partitioning | **NOT SUPPORTED** — automatic GPT layout only | |
| Secure Boot install | **NOT SUPPORTED / not claimed** | |
| Recovery shell / snapshots / rollback | **NOT PROVIDED**; reinstall on a clean disk is the recovery path | |

## 6. What "compatible" never means here

- No generic ARM64 smartphone compatibility is claimed.
- No native macOS compatibility is claimed.
- No fake Android: Waydroid is reported unavailable where binder is absent, and the mobile-style preview is a desktop simulation.
- No non-free firmware or driver support is included in this image profile; a future optional firmware profile would require a per-package license audit first.
- No Secure Boot, GPU acceleration, audio or WiFi hardware support is claimed until it is actually tested and recorded.

## 7. Portable hardware quirks staged from the LineageOS PC device tree

These portable configuration ports are staged in the image and statically checked only; runtime evidence on the named hardware is **NOT TESTED** in this release. Details and attribution: `docs/ANDROID_LINEAGE_PC_INTEGRATION.md`.

| Quirk | Applies to | Implementation | Status |
|---|---|---|---|
| Display brightness keys | Dell Latitude 7410 Chromebook Enterprise (`GOOGLE`/`Drallion*`) | `/etc/udev/hwdb.d/61-unified-keyboard.hwdb`, compiled by `systemd-hwdb update` in the chroot hook | **NOT TESTED** |
| Phantom PS/2 keyboard release | Microsoft Surface Go / Go 2 / Go 3 | `unified-tune.sh` releases the `i8042 KBD port` and sets manual bind mode only on exact DMI match | **NOT TESTED** |
| S3 sleep preference | PCs whose kernel lists `deep` in `/sys/power/mem_sleep` | `unified-tune.sh` selects `deep`; kernel argument `unified.mem_sleep=s2idle` or `unified.mem_sleep=deep` overrides | **NOT TESTED** |
| zram read-ahead and map limit | All systems | `unified-tune.sh` sets `vm.page-cluster=0` and raises `vm.max_map_count` to 1048576 only when lower | **NOT TESTED** |
| NMI watchdog and scheduler statistics | All systems exposing writable controls | `unified-tune.sh` writes `0` to `/proc/sys/kernel/nmi_watchdog` and `/proc/sys/kernel/sched_schedstats` when writable | **NOT TESTED** |
| Opt-in TCP BBR | Systems with `bbr` available | `unified-tune.sh` switches TCP congestion control to `bbr` only when `unified.tcp_bbr=1` is on the kernel command line | **NOT TESTED** |
| Comfortaa font availability | All systems | Unmodified OFL-1.1 font bundled at `/usr/share/fonts/truetype/comfortaa/` with license; not the default UI font; static check **PASSED** | **PASSED** (staged static check); rendering **NOT TESTED** |
