# UNIFIED OS — Hardware Support Audit

- **Status:** Phase 0 desktop/mobile hardware assessment; **no hardware or virtual-machine boot has been tested**. Reconciled with owner decisions of 2026-12-26: **Phase 1 approved for P1-01..P1-06 only**; the first minimal Phase 1 ISO **excludes non-free firmware**; a supplementary owner-run Oracle VirtualBox manual test (boot to a login prompt; no graphical desktop expected) is documented in `docs/VIRTUALBOX_TESTING.md`. Mobile reference-device selection is deferred to Phase 6 preparation.
- **Audit date:** 2026-12-26.
- **Scope:** Identify intended x86_64 targets, boot/firmware requirements, graphics/network/audio support status, QEMU validation plan, and ARM64/mobile candidates/blockers.
- **Rule:** Package availability or a mainline device tree is not a compatibility claim. A device is "supported" only after its named model and feature set have passed documented tests on that device.

## 1. Summary of findings

1. **x86_64 UEFI desktop/laptop is the first target.** Debian 13.8 amd64 packages, signed shim/GRUB, 6.12 kernel, Mesa 25.0.7, firmware packages, and QEMU/OVMF tooling are available. **No x86_64 machine has been booted or tested yet.** The first minimal Phase 1 ISO is built from `main` + `contrib` only (**no non-free firmware**) and targets a boot to a **login prompt**; no graphical desktop is part of Phase 1.
2. **Secure Boot path exists in packaging but is unverified.** `shim-signed`, `grub-efi-amd64-signed`, and signed Debian kernels are available. Debian has historically used a Microsoft-signed shim; certificate authority transitions and firmware behavior must be tested on real UEFI hardware before claiming Secure Boot support. Phase 1 QEMU/VirtualBox boot tests do not enable Secure Boot key enrollment and make no Secure Boot claim.
3. **Intel (i915) and AMD (amdgpu) open-source graphics are the intended target.** Mesa packages exist; GPU firmware packages exist in `non-free-firmware` but are **excluded from the first minimal Phase 1 ISO**. NVIDIA proprietary graphics is not a Phase 1 target. QEMU uses software rendering (llvmpipe) or virtio-gpu depending on test configuration; it is not proof of physical GPU compatibility. Phase 1 does not test graphics at all (login prompt only).
4. **The observed ASUS X455LAB (Broadwell / HD Graphics 5500) is a plausible future smoke-test laptop, not a tested device.** Its exact Wi-Fi/Bluetooth chipset was not captured; firmware needs must be checked with `lspci -nnk` once a bootable image exists. The first minimal ISO excludes non-free firmware, so Wi-Fi/GPU acceleration on this laptop is not expected to be fully functional in Phase 1. No compatibility claim is made.
5. **ARM64 is built and tested in QEMU first (future phase).** Physical ARM64 desktops/servers are not the initial product target. The generic ARM64 kernel/image does not provide phone support. No ARM64 build is part of Phase 1.
6. **Mobile Edition is blocked on a reference device.** Candidate devices exist (PinePhone, PinePhone Pro, Librem 5, OnePlus 6/6T), but none is selected, owned, or tested. **Device selection is deferred to Phase 6 preparation**; no generic ARM64 smartphone compatibility is claimed. Touch, on-screen keyboard, suspend, camera, telephony and firmware support are unverified for our stack.
7. **Phase 1 manual validation includes Oracle VirtualBox (supplementary).** Exact settings/procedure for the owner's 4 GB Windows 11 laptop are in `docs/VIRTUALBOX_TESTING.md`: 1024 MB guest RAM, 2 vCPU, no virtual disk, ISO on the optical drive, BIOS primary (optional EFI), boot to a login prompt. Manual VirtualBox results are recorded separately and are `not tested` until the owner runs them; VirtualBox emulation is not physical hardware evidence.

## 2. Target support tiers

| Tier | Platform | Intended support | Phase 0 status |
|---|---|---|---|
| **Tier 1** | x86_64 UEFI desktop/laptop | Live and installed system target; Intel/AMD open-source graphics; wired/Wi-Fi networking; ALSA audio; UEFI boot; Secure Boot best-effort until tested. | Package feasibility verified; no runtime test. |
| **Tier 1 (live)** | x86_64 legacy BIOS | Hybrid live ISO boot (SeaBIOS) for compatibility; installed-system BIOS support optional/best-effort. | Tooling available; no runtime test. |
| **Tier 2** | ARM64 UEFI virtual platform (QEMU/AAVMF) | Build/boot smoke validation of arm64 userland and session; not hardware support. | Tooling available; no runtime test. |
| **Tier 3 (future)** | ARM64 Mobile Edition | Only named reference device(s) after Phase 6 hardware validation. | **Not tested; device not selected.** |
| **Not targeted** | NVIDIA proprietary-only systems, 32-bit-only x86 hardware, generic phones/tablets, Apple hardware, other architectures | No support claim. | Out of scope unless approved later. |

## 3. x86_64 hardware requirements and support

### 3.1 Baseline

- **Architecture:** Debian 13 amd64 userland and Debian 6.12 kernel. Ensure target CPU meets Debian 13 amd64 port requirements; verify CPU flags on older hardware during hardware tests.
- **Boot:** UEFI x86_64 with removable-media path (`/EFI/BOOT/BOOTX64.EFI`) on the live ISO; legacy BIOS hybrid boot as a secondary live path. Installed-system boot layout is a Phase 4 decision.
- **Firmware (Phase 1 exclusion):** **the first minimal Phase 1 ISO excludes `non-free-firmware` and installs no non-free firmware packages** (owner decision 2026-12-26; archive areas `main contrib` only). Packages verified as available in trixie `non-free-firmware` include `firmware-iwlwifi`, `firmware-realtek`, `firmware-amd-graphics`, `firmware-intel-graphics`, `intel-microcode`, `amd64-microcode`, but none is included in Phase 1. A future optional firmware profile/package set requires a per-package license audit and notices before redistribution; do not assume every package is redistributable or needed. Phase 1 makes no Wi-Fi/GPU/Bluetooth hardware support claim beyond the QEMU/VirtualBox login-prompt boot test.
- **Graphics:** Mesa 25.0.7 (`libgl1-mesa-dri`), `mesa-vulkan-drivers`, and VA-API stacks are available. Labwc/wlroots requires EGL/GLES2-capable Mesa; software llvmpipe is the fallback. Old Intel Broadwell (Gen8) uses i915 and is expected to be in Mesa's supported range, but must be tested. AMD amdgpu needs matching `firmware-amd-graphics` (not in Phase 1 ISO) and kernel support. NVIDIA proprietary is excluded from Phase 1; nouveau is not a support target. Phase 1 does not test any desktop rendering (login prompt only).
- **Input:** Standard PS/2, USB HID, and libinput touchpads/keyboards via wlroots. Special function keys, touchpad gestures, fingerprint readers, and tablet/touchscreen input are not claimed until tested.
- **Audio:** ALSA is the baseline; `alsa-ucm-conf`/`alsa-utils` 1.2.14 are available. Internal speakers, headphone jack detection, microphone, HDMI/DisplayPort audio, and suspend/resume audio routing are untested.
- **Networking:** Intel/Realtek Wi-Fi and Ethernet are the primary target classes. `network-manager` 1.52.1, `iwd` 3.8, and firmware packages are available. Bluetooth via BlueZ 5.82 is available but optional UI; hardware-specific firmware/suspend behavior is untested.
- **Power/thermal:** `upower 1.90.9`, `power-profiles-daemon 0.30-1.1`, `tlp 1.8.0`, `brightnessctl 0.5.1-3.1`, and `zram-tools 0.3.7-1` are available. Suspend, hibernate, lid close, brightness keys, fan control and battery reporting are untested.
- **Storage:** SATA/NVMe/USB expected. Live media is read-only/overlay based. Installation and disk partitioning are out of Phase 0/1; any destructive disk operation requires explicit owner/user authorization.
- **Zram:** Shared Debian 6.12 config has `CONFIG_ZRAM=m` with lz4/lz4hc/zstd backends; `zram-tools` available. Whether zram is enabled by default is a Phase 3 memory/performance decision, not a Phase 0 claim.

### 3.2 Boot and Secure Boot

- **BIOS/legacy live boot:** SeaBIOS in QEMU is the Phase 1 baseline alongside UEFI.
- **UEFI live boot:** OVMF (`ovmf 2025.02-8+deb13u1`) in QEMU for Phase 1. Physical UEFI firmware behavior varies; test on hardware before claiming.
- **Secure Boot:** `shim-signed 1.51~1+deb13u1+16.1-2~deb13u1`, `grub-efi-amd64-signed`, and `grub-efi-amd64` are available; `lb_config(1)` supports `--uefi-secure-boot auto|enable|disable`. Risks: third-party CA/shim trust changes, firmware-specific key databases, signed kernel/module handling, and whether non-free firmware loading interacts with lockdown. Phase 1 builds with `auto` and tests ordinary UEFI boot; a dedicated Secure Boot-enabled test is deferred to Phase 4 (installed system/hardening) unless the owner elevates it. **Do not claim Secure Boot support before an enabled-firmware test passes.**
- **Kernel modules / binder:** Binder IPC is configured as a module (`=m`) in Debian's amd64/arm64 config. Module signing/load under Secure Boot and module availability in the installed kernel image must be verified in Phase 5 when Waydroid is tested. Do not ship out-of-tree binder modules by default.

### 3.3 Hardware enablement matrix (planned)

| Component | Planned baseline | Verification step | Status |
|---|---|---|---|
| CPU/platform | Debian 13 amd64, Linux 6.12 | Boot `uname -a`, CPU flags, microcode package check | Not tested |
| Firmware/boot | UEFI + CSM/BIOS live; signed shim/GRUB available | QEMU OVMF/SeaBIOS; later real UEFI | Not tested |
| Graphics | Mesa i915/amdgpu; llvmpipe fallback | `eglinfo`/Mesa logs, labwc start, DRM device; physical GPU test | Not tested |
| Display/backlight | wlroots output management, brightnessctl | Brightness keys, external display, DPMS | Not tested |
| Wi-Fi/Ethernet | NetworkManager or systemd-networkd+iwd, firmware | Scan/associate/DHCP/DNS; suspend/resume reconnect | Not tested |
| Bluetooth | BlueZ, optional on-demand UI | Adapter power, pairing; not in idle baseline | Not tested |
| Audio | ALSA; PipeWire optional | Speaker/headphone/mic test; no daemon in Lean idle | Not tested |
| Touchpad/keyboard | libinput via wlroots | Tap-to-click, scrolling, media keys | Not tested |
| Power | UPower + one of PPD/TLP; zram optional | Battery, lid, suspend, wake, thermal | Not tested |
| Storage | Debian kernel SATA/NVMe/USB; udisks2 for removable media | Live boot from USB; no host disk operations | Not tested |
| Waydroid binder | Debian 6.12 `binder_linux` module | `modprobe binder_linux`, binderfs mount, Waydroid start on installed test system | Not tested |

### 3.4 Observed host as a candidate smoke-test laptop

| Attribute | Observation | Implication |
|---|---|---|
| Model | ASUS X455LAB | Specific model support not tested. |
| CPU/RAM | Intel Core i3-5010U (Broadwell), ~4 GB RAM | Likely usable for a light desktop; memory target (2–4 GB class) applies. CPU/GPU support must be verified on real hardware. |
| GPU | Intel HD Graphics 5500 | i915/Mesa expected support; not tested. |
| Storage | 119 GB SSD + 465 GB HDD; `G:` has ~83.7 GB free | Enough disk if used as a build/test host; not a reason to modify disk layout. |
| Virtualization | Firmware enabled; Hypervisor not active; WSL optional features not enabled | Cannot run KVM/QEMU efficiently unless WSL2/Hyper-V is enabled by the owner. Host changes are outside Phase 0. |
| Wi-Fi/Bluetooth | Exact chipset not captured | Need `lspci -nnk` and firmware check before selecting packages; cannot claim Wi-Fi/Bluetooth support. |

The laptop could later serve as a physical smoke-test machine after a working ISO exists, owner approval, and a backup/recovery plan. It is not used for destructive installer tests without explicit authorization.

## 4. QEMU validation matrix (Planned)

| Case | QEMU machine/firmware | Acceleration | Purpose | Phase |
|---|---|---|---|---|
| x86_64 BIOS boot | q35/i440fx + SeaBIOS | KVM if usable, else TCG | Minimal live ISO boot to systemd multi-user/login | Phase 1 |
| x86_64 UEFI boot | q35 + OVMF (no Secure Boot keys) | KVM if usable, else TCG | Verify EFI boot path | Phase 1 |
| x86_64 graphical session | q35 + OVMF/BIOS + virtio-gpu or std VGA; Mesa llvmpipe | KVM preferred; TCG functional only | labwc + GTK4 shell/greeter, screenshot and session checks | Phase 2 |
| x86_64 Secure Boot | q35 + OVMF with Secure Boot key database | KVM preferred | Signed shim/GRUB/kernel chain; expected to be sensitive to firmware | Phase 4 |
| x86_64 persistent installed system | q35 + OVMF + disk image (test-only) | KVM preferred | Installer, updates, recovery, Waydroid/Wine | Phase 4–5 |
| Owner manual VirtualBox boot (supplementary) | Oracle VirtualBox on Windows 11 host (~4 GB RAM): 1024 MB guest RAM, 2 vCPU, VMSVGA 16 MB, no virtual disk, ISO on optical drive, serial COM1 raw-file log; BIOS primary, optional EFI | VirtualBox (VT-x/AMD-V) | Verify the downloaded GitHub Actions ISO artifact is a genuine live image and boots to a **login prompt** (no desktop expected); settings/procedure in `docs/VIRTUALBOX_TESTING.md` | Phase 1 (owner-run manual; recorded separately, `not tested` until executed) |
| ARM64 boot | `qemu-system-aarch64` + `qemu-efi-aarch64` (AAVMF) | TCG only in CI | Verify arm64 image builds/boots; no phone claim | Phase 6 entry |
| Waydroid in QEMU | virtio-gpu with 3D if available; otherwise SwiftShader settings | KVM preferred; TCG may be unusably slow | On-demand Waydroid lifecycle and memory; document limitations | Phase 5 |

QEMU parameters, display backend, screenshot mechanism, and serial-console options will be recorded with each test result. QEMU virtual hardware is not a substitute for physical hardware validation.

## 5. ARM64 and Mobile Edition

### 5.1 What exists in Debian 13

- `arm64` is an official Debian architecture; `linux-image-arm64` is available in the arm64 archive (not in the amd64 package list).
- Mobile-oriented packages are available, including `phosh 0.46.0-3+deb13u1`, `phoc 0.46.0-1`, `squeekboard 1.43.1-1`, `maliit-keyboard 2.3.1-6`, `feedbackd`, `callaudiod`, `megapixels`, `phosh-osk-stub`, and `xdg-desktop-portal-phosh` (versions from Debian metadata where captured). These are **reference components**, not a commitment to ship Phosh as the product UI.
- Debian's arm64 kernel includes `CONFIG_ANDROID_BINDER_IPC=m` in the arch config override (subject to runtime verification for Waydroid).
- `qemu-system-arm` / `qemu-efi-aarch64` can boot an ARM64 UEFI environment under TCG.

### 5.2 Mobile feasibility risks

- **No hardware selected or owned.** Without a phone, no device-specific kernel, firmware, partition layout, bootloader unlock, or touch/display testing can be done.
- **Device support is not generic.** ARM64 phones need device trees, bootloader/kernel packaging, firmware, display/touch/regulator/audio/camera/modem integration, and often a community port. A generic `linux-image-arm64` ISO will not boot on most phones and is not phone support.
- **Compositor/shell fit is unproven.** Labwc/wlroots touch behavior exists, but a phone-style gesture UI, virtual keyboard, rotation, proximity, call UI, and suspend/resume flow have not been designed or tested. `phoc`/`phosh` is a possible reference/fallback session for bring-up, but using it would add separate processes/memory and a different UX stack; any use must be an explicit ADR decision.
- **Memory:** Mobile devices in the candidate set range from 2 GB to 8 GB. Waydroid and desktop apps may be unsuitable on 2 GB; memory budgets per device are unverified.
- **Feature scope unknown:** Telephony (calls/SMS), mobile data/IMEI, camera, GPS, and emergency calling were not defined in the approved stack. These must be specified before Phase 6; they are not claimed.

### 5.3 Candidate reference devices (not selected; selection deferred to Phase 6 preparation; re-verify then)

| Candidate | SoC / RAM classes | Why consider | Key risks | Suggested role |
|---|---|---|---|---|
| **PinePhone (original)** | Allwinner A64; 2 GB or 3 GB | Long-running mainline Linux phone community; relatively open hardware; inexpensive; good serial/recovery access. | Slow CPU/GPU; 2 GB models stress memory; camera/modem maturity varies by software stack. | Bring-up / low-end reference candidate |
| **PinePhone Pro** | Rockchip RK3399S; 4 GB | Faster than original PinePhone; more RAM; open-ish hardware. | Mainline/community support historically less complete in some areas (camera, suspend, modem); verify current status. | Mid-range candidate |
| **Librem 5** | NXP i.MX8M Quad; 3 GB | Strong mainline focus; privacy kill switches; mature Linux phone enablement. | Expensive; heavier; lower production availability; still needs feature verification for our stack. | Daily-driver reference candidate |
| **OnePlus 6 / 6T** | Snapdragon 845; 6/8 GB | High performance for the price on the used market; active mainline/community porting (for example postmarketOS ecosystem). | Requires bootloader unlock/flashing; vendor firmware/partition assumptions; community-maintained support; not an "open" phone; telephony/emergency reliability must be validated. | Performance/community candidate |

**Phase 6 entry gate:** owner names and provides a device (and, if needed, a second test unit/recovery path), approves the scope (what phone features count as support), and accepts that hardware testing is required before any compatibility statement. Until then, Mobile Edition remains planned/not tested.

### 5.4 Mobile bring-up outline (Planned)

1. Select device and confirm recovery/unlock procedure and legal/warranty implications.
2. Build an arm64 image with device-specific kernel/device tree/firmware and a serial/debug console where available.
3. Boot to initramfs/userspace; validate display, touch, storage, battery/charging reporting, USB networking and Wi-Fi.
4. Evaluate the session stack (labwc mobile profile vs Phoc/Phosh reference) and on-screen keyboard; record RAM/process count.
5. Validate suspend/resume, rotation, audio, modem/telephony scope as approved; document unsupported features exactly.
6. Only then publish a hardware support entry for that exact model/revision.

## 6. Hardware support claims policy

A hardware model may be listed as supported only when:

- The exact model/revision was tested from a released image artifact on that hardware.
- Boot, display/input, storage, power, audio, and at least one network path (as applicable) have written pass evidence.
- Known failures/limitations are listed (for example suspend, Wi-Fi band, microphone, fingerprint, modem).
- Firmware and licensing obligations for that device's required blobs are reviewed.

Until then, all hardware entries in this document are **targets, candidates, or not tested**.
