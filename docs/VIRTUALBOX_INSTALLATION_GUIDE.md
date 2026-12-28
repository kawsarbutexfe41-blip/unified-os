# UNIFIED OS — VirtualBox Installation Guide (Desktop Evaluation 1.0, amd64)

- **Status of VirtualBox testing:** **NOT TESTED.** The automated BIOS/UEFI checks run in QEMU KVM under GitHub Actions — run #31 (`52333649654`, commit `c2f80d68d8e0d1ed6d26179f78846ac947367840`) PASSED live BIOS/UEFI boot to greeter, BIOS/UEFI unattended install, installed-disk boot, greeter sign-in, and 2 GB/4 GB performance probes. VirtualBox is an optional, owner-run manual evaluation on the 4 GB Windows laptop; nothing in VirtualBox is claimed as passed until the owner records a result (Section 5).
- **Subject:** `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` — 728,760,320 bytes (695.0 MiB), SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`
- **Artifact download:** GitHub Actions run #31 artifact `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` (`https://github.com/kawsarbutexfe41-blip/unified-os/actions/runs/52333649654`) or mirror `https://nightly.link/kawsarbutexfe41-blip/unified-os/actions/runs/52333649654/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.zip`
- **Related:** `docs/USER_GUIDE.md`, `docs/TROUBLESHOOTING.md`, `docs/COMPATIBILITY_MATRIX.md`, `docs/FINAL_BUILD_GUIDE.md`

## 1. What you need

1. The evaluation artifact `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` downloaded from the successful GitHub Actions run and extracted to a folder, for example `C:\Users\<you>\Downloads\unified-os-eval\`.
   - `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso`
   - `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso.sha256`
   - `PACKAGE-MANIFEST.txt`, `THIRD_PARTY_NOTICES.txt`
   - Reports: `tests/INSTALLER_TEST_REPORT.md`, `tests/PERFORMANCE_REPORT.md`, `tests/desktop-test-results.md`, `qemu-smoke-results.md`
2. Oracle VirtualBox 7.x for Windows (amd64). Extension Pack is **not** required. No host OS feature change (Hyper-V/WSL/Docker) is requested or required by this guide.
3. ~3 GB free disk for the artifact/ISO, plus space for the virtual disk. The virtual disk is **dynamically allocated**: it starts small and grows only as data is written (a fresh install uses roughly 4–8 GB; the disk is sized ≥ 25 GB).
4. Owner's laptop has ~4 GB RAM. The guest is configured for **1536 MB**, leaving ~1.5–2 GB for Windows and VirtualBox. Close other applications before starting the VM. Do not run another VM at the same time.

### Verify the ISO before booting (PowerShell)

```powershell
Set-Location "$HOME\Downloads\unified-os-eval"
Get-FileHash .\UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso -Algorithm SHA256 | Format-List
Get-Content .\UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso.sha256
```

The computed hash must equal **`3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`** (also in the `.sha256` file; size 728,760,320 bytes), case-insensitive. **Do not boot an ISO whose hash does not match.**

## 2. Suggested VirtualBox configuration

Create **two** VMs if you want to check both firmware modes, or start with the BIOS VM only:
`UNIFIED-OS-BIOS` (recommended first) and optionally `UNIFIED-OS-UEFI`.

| VirtualBox setting | Value | Notes |
|---|---|---|
| Name | `UNIFIED-OS-BIOS` / `UNIFIED-OS-UEFI` | Any name is fine. |
| Type / Version | Linux / **Debian (64-bit)** (fallback: Other Linux 64-bit) | amd64 guest. |
| Base Memory | **1536 MB** | Chosen for the 4 GB host; 2 GB is the important design target and is tested by CI. You may try a lower-memory run (e.g. 1024 MB) and report it, but 1536 MB is the recommended manual evaluation value. Never exceed 2048 MB on the 4 GB host. |
| Processors | **1** initially | Fewer vCPUs leaves more host CPU; 2 is optional if the host is otherwise idle. |
| Enable EFI | **Unchecked** for the BIOS VM; **Checked** for the optional UEFI VM | BIOS (legacy) and UEFI are both supported by the installer. |
| Chipset | PIIX3 (default) for BIOS; PIIX3 or ICH9 for UEFI | Default. |
| TPM / Secure Boot | Disabled | No Secure Boot or TPM claim is made by this evaluation. |
| Display controller | **VMSVGA** | Default for Linux guests. |
| Video memory | **64 MB** | Needed for a 1024×768-or-larger Wayland desktop. |
| Enable 3D Acceleration | **Unchecked** | No GPU passthrough, no 3D claim. The desktop has a software-rendering fallback (Section 4). |
| Storage — optical drive | Attach the extracted ISO; ensure **Live CD/DVD** is checked | IDE or SATA port. |
| Storage — hard disk | **New virtual disk, VDI, dynamically allocated, ≥ 25 GB** | Required for the installer. The installer refuses disks smaller than 8 GiB; 25 GB gives working room. |
| Boot order | Optical first, Hard Disk second | After the first boot, remove the ISO so the installed disk boots. |
| Audio | Default or disabled | No audio claim. |
| Network | **NAT** (default adapter) | Internet access for updates/package downloads through the host. No port forwarding, no bridged mode needed. No SSH server is included. |
| USB | Disabled | Not required. |
| Shared folders / clipboard / drag-and-drop | None / Disabled | Do not share host folders into the guest. |
| Serial port COM1 | Optional: Port Mode **Raw File**, e.g. `C:\Users\<you>\Downloads\unified-os-eval\vbox-serial.log` | Captures the same serial markers and logs that CI reads (`UNIFIED_OS_BOOT_OK`, `UNIFIED_OS_DESKTOP_OK`, `UNIFIED_OS_SESSION_OK`). Useful if the screen stays black or you need to attach a log to a report. |

No GPU passthrough, no host-only adapter, and no guest additions are required. Generic VMSVGA graphics are expected to work through the desktop's software-rendering path; this is the path that is **unverified in VirtualBox** until a manual run.

## 3. Live boot and installation

1. **Start the VM.** If "Press any key to boot from CD or DVD..." appears, press Enter quickly.
2. At the live-build boot menu (ISOLINUX on BIOS / GRUB on UEFI), choose the **default live entry** (`Live system (amd64)`).
3. Wait for kernel + systemd boot. The live image boots to the **graphical greeter** (greetd with the UNIFIED OS GTK4 greeter) on the virtual screen. On a slow host/VMSVGA this can take 1–3 minutes; the first boot also creates the live session environment.
4. **Sign in to the live desktop:**
   - Username: `user`
   - Password: `live`
   - The live account is an unprivileged user in the `sudo` group. The live session never logs in as root.
5. After sign-in the desktop appears (top panel, dock, background). On the live image the **Install UNIFIED OS** window opens automatically; you can close it and reopen it from the dock, Application Center, or the launcher (`Super+Space`).
6. **Installer steps:**
   1. Welcome — continue.
   2. Language / locale / timezone / keyboard layout — choose from the supported lists (Section 6).
   3. Target disk — select the VirtualBox virtual disk. **Do not select any disk that is not the VM's VDI.** The installer shows the chosen disk and requires an explicit erase confirmation.
   4. Account — full name, username, and password (minimum 8 characters, upper+lower or mixed characters, no `:`, must not contain the username). The password is passed to the privileged engine on standard input and is never written to logs or placed on a command line.
   5. Summary — typed confirmation, then **Install**.
   6. Progress — the wizard shows step/percentage from the privileged engine. At the end it reports completion and offers to reboot.
7. **Remove the ISO from the VM's optical drive** (or press the host key and unmount) and reboot the VM. The installed system boots from the virtual disk with GRUB (BIOS or UEFI), reaches the greeter, and signs in with the account you created.
8. First login to the installed system starts the same desktop. `sudo` works for the new account; root is locked. The live-only packages and the live user are removed by the installer.

## 4. Software rendering and graphics compatibility

The desktop session (`horizon-session`) and the greeter wrapper export `WLR_RENDERER_ALLOW_SOFTWARE=1`, set `LIBGL_ALWAYS_SOFTWARE=1` by default, and force `WLR_RENDERER=pixman` when no DRM render node (`/dev/dri/renderD*`) exists. Under VirtualBox with VMSVGA and 3D Acceleration unchecked, expect the pixman software renderer and GTK's software GL path. Consequences:

- The desktop is expected to be functional but not fast. Window animations are minimal, especially in the default Desktop Lite mode.
- On a 4 GB host, switching Settings → Performance Mode to **Ultra Lite** reduces background decoration and refresh work.
- If the screen stays black after the greeter should appear, see `docs/TROUBLESHOOTING.md` (serial log, VT switch, VirtualBox graphics settings). Attach the serial log to any report.

## 5. VirtualBox manual test record (NOT TESTED until you fill it in)

Record each item separately. Use only **PASSED / FAILED / SKIPPED / NOT TESTED**.

| Item | BIOS VM | UEFI VM | Notes / evidence |
|---|---|---|---|
| ISO SHA-256 matches `.sha256` | NOT TESTED | NOT TESTED | |
| Boots to graphical greeter | NOT TESTED | NOT TESTED | |
| Live sign-in as `user` / `live` | NOT TESTED | NOT TESTED | |
| Desktop visible (panel, dock, background) | NOT TESTED | NOT TESTED | |
| Built-in apps launch (Files, Settings, Terminal, Task Manager, System Information, Diagnostics) | NOT TESTED | NOT TESTED | list any that fail |
| Installer completes and reboots | NOT TESTED | NOT TESTED | record installer log path if it fails |
| Installed system boots to greeter | NOT TESTED | NOT TESTED | |
| Installed account signs in to desktop | NOT TESTED | NOT TESTED | |
| Serial markers `UNIFIED_OS_BOOT_OK`, `UNIFIED_OS_DESKTOP_OK`, `UNIFIED_OS_SESSION_OK` (if serial file enabled) | NOT TESTED | NOT TESTED | |
| Installed system survives a second reboot | NOT TESTED | NOT TESTED | |

Record also: VirtualBox version, host RAM available, VM RAM, CPU count, video memory, exact date/time, screenshots, and any failure messages. **The manual VirtualBox test has NOT been executed by the project; the automated evidence is QEMU BIOS/UEFI only.**

## 6. Supported installer choices

- **Locales:** `en_US.UTF-8`, `en_GB.UTF-8`, `bn_BD.UTF-8`, `de_DE.UTF-8`, `es_ES.UTF-8`, `fr_FR.UTF-8`
- **Keyboards:** `us`, `gb`, `de`, `fr`, `es`, `bd`
- **Timezone:** any valid zone name accepted by the engine (the UI offers common zones with `UTC` default)
- **Partitioning (automatic):** GPT with a 2 MiB BIOS boot partition (`bios_grub`), a 512 MiB FAT32 EFI System Partition, and the remainder as ext4 root. One installed OS per disk; existing data on the selected disk is destroyed.
- **Bootloading:** GRUB is installed for BIOS (`i386-pc`) and UEFI (`x86_64-efi`, fallback path `EFI/BOOT/BOOTX64.EFI`). Secure Boot is disabled in the image; no Secure Boot verification is claimed.

## 7. Known VirtualBox limitations

- **NOT TESTED** in VirtualBox by CI. CI uses QEMU (`-vga std`, SeaBIOS and OVMF). VirtualBox uses VMSVGA; the software-rendering path is designed for it but not proven on this release.
- No 3D acceleration, no vendor GPU drivers, no non-free firmware (WiFi/GPU firmware is excluded by policy). Use NAT networking, which works through VirtualBox's emulated NIC and the guest's free drivers.
- Shared folders, clipboard sharing, seamless mode and guest additions are not supported and not needed.
- **Waydroid / Android apps:** not available inside VirtualBox. The kernel does not expose Android binder devices in this VM configuration; the Compatibility Center reports this honestly and never starts Android services automatically or simulates Android by deception.
- **Wine:** optional and not installed by default. Compatibility Center reports Wine's actual presence; installing it requires APT network access. 32-bit Windows apps depend on multiarch/i386 availability and are not promised; 64-bit first.
- **macOS software:** not supported natively and never claimed; no emulation is bundled.
- Mobile Edition ARM64 phone images are out of scope for this ISO.
