# UNIFIED OS — Technology Audit

- **Status:** Phase 0 research complete; document reconciled with owner decisions of 2026-12-26. **Phase 1 approved for P1-01..P1-06 only**; no packages built or installed for the product, no runtime tests executed. Owner decisions affecting this audit: GPL-3.0-or-later first-party license; **no non-free firmware in the first minimal Phase 1 ISO**; digest-pinned container + controlled APT snapshot + exact package versions; one downloadable GitHub Actions evidence artifact bundle; owner manual VirtualBox test to a login prompt (no desktop expected) documented in `docs/VIRTUALBOX_TESTING.md`.
- **Audit date:** 2026-12-26.
- **Primary evidence:** Debian 13 ("trixie") 13.8 archive metadata (`deb.debian.org`), `trixie-backports` metadata, `qa.debian.org/madison.php`, Debian source package copyright files, `sources.debian.org` kernel config, and upstream project documentation.
- **Scope:** Validate the approved stack against Debian 13.8, identify integration constraints, and record choices. Licensing details are in `reports/LICENSING_AUDIT.md`; hardware details are in `reports/HARDWARE_SUPPORT.md`.

## 1. Final technology choices

| Layer | Choice | Version at audit time | Decision notes |
|---|---|---|---|
| Base OS | Debian 13.8 "trixie" | 13.8, released 2026-11-21 | Stable base. **Phase 1 minimal ISO uses `main` + `contrib` only; `non-free-firmware` is excluded by owner decision.** Firmware becomes a future optional profile/package set only after per-package license audit. No blanket use of backports. |
| Kernel | Debian Linux 6.12 series | `linux-image-amd64 6.12.117-1` (trixie); `6.12.122-1` in trixie-security | Use Debian's signed kernel and security updates. Do not enable the 7.3 backports kernel for Phase 1. |
| Image build | `live-build` + `debootstrap` + shell scripts | `live-build 1:20250505+deb13u1`, `debootstrap 1.0.141` | Approved stack. Runs in a digest-pinned, privileged `debian:trixie` container in CI on trusted branches only, against a controlled APT snapshot, recording exact package versions. Produces a genuine hybrid live ISO (`unified-os-phase1-amd64.iso`), not an installer-only image. |
| CI | GitHub Actions + QEMU smoke tests + downloadable evidence artifact | Plan only; QEMU `1:10.0.13+ds-0+deb13u1` available | x64 Ubuntu runner; KVM if usable, TCG labeled clearly; least-privilege tokens, SHA-pinned Actions. Successful run uploads one combined artifact: ISO, SHA-256, package manifest, build log, QEMU BIOS log, QEMU UEFI log. Not yet executed. |
| Phase 1 manual test | Oracle VirtualBox on owner's Windows 11 laptop (~4 GB RAM) | VirtualBox 7.x (owner-installed; version recorded) | Supplementary owner-run check per `docs/VIRTUALBOX_TESTING.md`: 1024 MB guest RAM, 2 vCPU, no virtual disk, ISO on optical drive, BIOS primary (optional EFI). Pass = genuine live ISO boots to a **login prompt**; no graphical desktop expected. Not a hardware claim; `not tested` until owner runs it. |
| Display server | Wayland | `wayland 1.23.1-3` | Native Wayland only. XWayland is lazy/on-demand for X11 clients such as Wine. |
| Compositor | labwc (wlroots 0.18) | `labwc 0.8.3-1`, `libwlroots-0.18 0.18.2-3` | Lightweight stacking compositor; set `xwaylandPersistence=no` explicitly. |
| Display manager | greetd | `greetd 0.10.3-4` (trixie); `0.10.3-7~bpo13+1` (backports, not selected) | Use trixie version; backports only if a documented bug requires it. |
| Greeter | Custom `horizon-greeter`: Rust + GTK4 + `gtk4-layer-shell`, hosted in `cage` | `cage 0.2.0-2`; GTK4 `4.18.6+ds-2`; `gtk4-layer-shell 1.0.4-2` | Final design is a GTK4 greeter. Phase 1 boot test does not include a greeter; Phase 2 builds it. `tuigreet 0.9.1-5` may be used only as a temporary test fixture if needed. |
| UI toolkit | GTK4 + custom GTK CSS | `libgtk-4-1 4.18.6+ds-2`, `libgtk-4-dev 4.18.6+ds-2` | No libadwaita Rust bindings assumed (`librust-adw-dev` absent in trixie main). Custom CSS and shell-owned widgets. |
| Shell language / bindings | Rust + Debian-packaged GTK4 crates | `rustc/cargo 1.85.1+dfsg1-1+deb13u1`; `librust-gtk4-dev 0.9.6-2`; `librust-gdk4-dev 0.9.6-2`; `librust-gtk4-layer-shell-dev 0.4.0-2`; `librust-gtk4-layer-shell-sys-dev 0.3.0-2` | Build with `Cargo.lock`; prefer Debian `librust-*` packages where practical for offline/reproducible builds. System Rust 1.85.1 is adequate for these packaged crates. |
| Shell process model | One GTK4 process (`horizon-shell`) plus small non-GTK user service (`horizon-core`) | Design | Panels, launcher, notifications, settings views all live in the one shell process. No separate bar/notification/launcher GTK daemons. |
| Session management | systemd, `systemd-logind`, PAM via greetd | `systemd/udev 257.13-1~deb13u1` | Standard Debian service management; explicit user/system unit ownership in `docs/ARCHITECTURE.md`. |
| System bus | D-Bus | `dbus 1.16.2-2`, `dbus-user-session 1.16.2-2`; `dbus-broker 37-2` available | Use Debian default for Phase 1. Evaluate `dbus-broker` only if measurement justifies it; do not make it a Phase 1 dependency. |
| Privilege policy | Polkit | `polkitd 126-2`, `pkexec 126-2` | Explicit narrow actions for privileged compatibility helper; no root shell commands constructed from user input. |
| Device management | udev, `libinput` via wlroots, `libseat`/logind | systemd/udev 257.13; `libwlroots-0.18` | No standalone `seatd` required when logind is available; verify in Phase 2. |
| Graphics | Mesa (i915/amdgpu; software fallback llvmpipe in QEMU) | `libgl1-mesa-dri 25.0.7-2+deb13u1`, `mesa-utils 9.0.0-2+b2`, `mesa-vulkan-drivers 25.0.7-2+deb13u1` | Intel/AMD open-source graphics are the target. NVIDIA proprietary is not a Phase 1 target. |
| Audio | ALSA baseline; PipeWire optional/on-demand | `alsa-ucm-conf 1.2.14-1`, `alsa-utils 1.2.14-1`; `pipewire 1.4.2-1`, `wireplumber 0.5.8-2`, `pipewire-pulse 1.4.2-1` | No audio daemon required at idle in Lean profile. PipeWire installed/activated when a user feature or Waydroid needs it. |
| Networking | Standard: NetworkManager + iwd; Lean: `systemd-networkd` + iwd | `network-manager 1.52.1-1`, `iwd 3.8-2` | Both are available. Choice is per memory profile; no NetworkManager applet GTK daemon. |
| Bluetooth / power | BlueZ; UPower; PPD or TLP | `bluez 5.82-1.1`, `blueman 2.4.4-1` optional; `upower 1.90.9-1`; `power-profiles-daemon 0.30-1.1`; `tlp 1.8.0-1` | Bluetooth UI is optional/on-demand. Choose one power policy tool in Phase 2/3; do not run PPD and TLP together. |
| Storage / portals | udisks2; xdg-desktop-portal (D-Bus activated) | `udisks2 2.10.1-12.1+deb13u2`; portals `1.20.3+ds-1`, `-gtk 1.15.3-1`, `-wlr 0.7.1-2` | Portals are activated on demand; the portal backend must match labwc (wlr for screencast, gtk for file chooser/other). |
| Keyring | GNOME Keyring via PAM / D-Bus activation | `gnome-keyring 48.0-1`, `libpam-gnome-keyring 48.0-1` | Optional; D-Bus activation, not a steady-state requirement unless unlocked. |
| Windows compatibility | Wine 10 (optional, on demand; no full Windows VM) | `wine 10.0~repack-6`, `wine64`, `wine32` only on i386/armhf, `winetricks 20250102-1` in contrib | 64-bit default; 32-bit apps require i386 multiarch. Wine uses XWayland in the common case; XWayland stays lazy. |
| Android app compatibility | Waydroid (optional, on demand; no Android emulator) | `waydroid 1.6.3+ds-3~bpo13+1`, `python3-gbinder 1.3.1+ds-2~bpo13+1` in trixie-backports | Installed-system feature, not guaranteed on live ISO. Disable container auto-start; start via Polkit-gated helper. Upstream images are Android 13 / LineageOS-based. |
| Fonts / icons | System font stack; license-cleared theme assets | `fonts-inter 4.1+ds-1`, `fonts-noto-core 20201225-2`, `fonts-cantarell 0.303.1-4`, `adwaita-icon-theme 48.1-1`, `hicolor-icon-theme 0.18-2` | UI fonts and icon set must satisfy attribution/license obligations. Custom CSS; no downloaded unbranded assets. |
| Packaging of our code | Debian `.deb` packages built with `dpkg-buildpackage`/`dh-cargo` | Tooling available (`dpkg-dev 1.22.22`, `debhelper 13.24.2`, `dh-cargo 32`) | Avoids mixing cargo installs into the image. Exact packaging layout is Phase 2 work. |

## 2. Base OS and build tooling

### 2.1 Debian archive state

- `dists/trixie/Release`: Debian **13.8**, codename **trixie**, date **Sat 21 Nov 2026**; components: `main`, `contrib`, `non-free-firmware`, `non-free`; architectures include `amd64` and `arm64`.
- **Owner decision:** the first minimal Phase 1 ISO enables only `main` and `contrib`; `non-free-firmware` is **not** enabled and no non-free firmware package is installed. Firmware enablement is deferred to a future optional profile/package set after per-package license audit. Phase 1 does not claim Wi-Fi/GPU/Bluetooth support on hardware requiring non-free firmware.
- `trixie-backports` is a separate suite and is not enabled globally. It is used only where a package is explicitly justified (currently only Waydroid and its `python3-gbinder` dependency are candidates in Phase 5).
- `trixie-security` carries kernel updates newer than the base trixie kernel (for example `6.12.122-1` at audit time). The build must include the security suite; pinning only `6.12.117-1` from main would omit fixes.
- **Build pinning:** the build container image is pinned by immutable digest; the APT archive is consumed through a controlled snapshot (pinned snapshot timestamp/URL) and exact package versions are recorded in the manifest. Byte-identical ISO is not required; ISO hash differences are reported separately from package manifest consistency.

### 2.2 Build packages checked

| Package | Version at audit time | Use |
|---|---|---|
| `live-build` | `1:20250505+deb13u1` | ISO generation |
| `debootstrap` | `1.0.141` | Base bootstrap; used by live-build |
| `mmdebstrap` | `1.5.7-1+deb13u1` | Available alternative; not selected |
| `xorriso` | `1.5.6-1.2+b1` | ISO creation |
| `squashfs-tools` | `1:4.6.1-1` | Live root filesystem |
| `dosfstools` | `4.2-1.2` | EFI system partition utilities |
| `gdisk` | `1.0.10-2` | Partition handling in build/media tooling |
| `parted` | `3.6-5+deb13u1` | Partition verification/tooling |
| `grub-efi-amd64` | `2.12-9+deb13u4` | UEFI boot files |
| `grub-efi-amd64-signed` | `1+2.12+9+deb13u4` | Secure Boot signed GRUB |
| `shim-signed` | `1.51~1+deb13u1+16.1-2~deb13u1` | Secure Boot shim |
| `qemu-system-x86` | `1:10.0.13+ds-0+deb13u1` | QEMU x86 test system |
| `qemu-system-arm` | source package `qemu` (arm binaries) | Available for ARM test tooling; not required for Phase 1 |
| `qemu-efi-aarch64` | `2025.02-8+deb13u1` | ARM64 UEFI test firmware |
| `ovmf` | `2025.02-8+deb13u1` | x86 UEFI test firmware |
| `linux-config-6.12` | `6.12.117-1` | Debian kernel config reference |

**Live-build notes validated from documentation:** live-build runs as root/privileged and requires mounts and chroot operations; Secure Boot is controlled by `lb_config(1)` `--uefi-secure-boot auto|enable|disable` when using GRUB EFI; `--binary-images iso-hybrid` and `--archive-areas` are supported options. Exact flag combinations must be validated in Phase 1; no live-build command has been run here.

### 2.3 GitHub Actions and QEMU

- A privileged `debian:trixie` container on an Ubuntu x64 runner is a commonly used pattern for live-build. This is **community evidence/planning**, not a guarantee for this repository.
- GitHub-hosted runners expose `/dev/kvm` on some x64 Linux runners, but nested virtualization/KVM is not an officially guaranteed capability. The workflow must probe KVM, use it when available, and otherwise fall back to TCG while labeling the result.
- TCG is suitable for functional boot smoke tests but is slow and not suitable for boot-time or RAM-performance comparisons without noting the environment.
- `-nographic`/serial-console boot is the Phase 1 assertion mechanism. The exact live-build kernel command line needed to expose a serial getty must be validated in Phase 1.
- **Evidence artifact (owner requirement):** the successful workflow run uploads a single downloadable GitHub Actions artifact (`unified-os-phase1-evidence`, retention at least 30 days) containing at least `unified-os-phase1-amd64.iso`, `unified-os-phase1-amd64.iso.sha256`, `package-manifest.txt`, `build.log`, `qemu-bios.log`, and `qemu-uefi.log`, plus build metadata and QEMU per-mode status. Artifact upload/download Actions are pinned by full commit SHA; build/QEMU jobs are privileged only on trusted branches and the final bundling job is unprivileged. Logs are collected even on failure/timeout.
- **Manual VirtualBox test (owner requirement):** `docs/VIRTUALBOX_TESTING.md` documents exact VirtualBox settings for the 4 GB Windows laptop and the manual boot-to-login-prompt procedure; the ISO must be a genuine live image (not a mockup or installer-only image); no graphical desktop is expected in Phase 1. The owner runs it; its result is recorded separately in `reports/PHASE1_TEST_RESULTS.md` (`not tested` until executed).

## 3. Desktop stack audit

### 3.1 labwc / wlroots / Wayland

- Debian packages: `labwc 0.8.3-1` depends on `libwlroots-0.18` (`0.18.2-3`) and `xwayland`. `labwc` is in Debian's `x11` section as a Wayland compositor.
- `wayland 1.23.1-3` and `libwayland-dev` are available; `trixie-backports` has newer Wayland 1.26.0, not selected.
- Labwc 0.8.3 documents `<core><xwaylandPersistence>no</xwaylandPersistence>`: when built with wlroots 0.18.2 or later, the default is `no`, meaning XWayland launches on demand and exits when no X11 clients remain. Debian's wlroots is 0.18.2-3, so the required behavior should be available if the package's build options match; set the option explicitly in our config. **Runtime behavior must be checked in Phase 2** (`pgrep -a Xwayland` with no X11 clients).
- XWayland itself (`2:24.1.6-1`) is installed as a dependency/optional component; its presence at idle is the issue, not the package.
- Labwc config files (`rc.xml`, `autostart`, `environment`, `menu.xml`, `shutdown`, `xinitrc`) can be supplied from `/etc/xdg/labwc` or a config directory. Exact config precedence and environment handling will be tested in Phase 2.
- Labwc does not provide a full desktop shell; our Rust/GTK4 shell supplies panels, launcher, notifications, session UI, and settings views.

### 3.2 greetd, greeter and layer shell

- `greetd 0.10.3-4` is in trixie; `greetd-ipc` Rust dev package is `0.10.3-1`. `greetd` is GPL-3 per Debian copyright; `librust-greetd-ipc-dev` carries the same project license. Linking it into our greeter has licensing implications (see `reports/LICENSING_AUDIT.md`).
- Greeters available: `tuigreet 0.9.1-5` (TUI, GPL-3+), `gtkgreet 0.8-1+b1` (GTK3/layer-shell), `wlgreet 0.5.0-3`; `regreet` is not in trixie main. These are **not** the product greeter.
- `cage 0.2.0-2` is a wlroots-based kiosk compositor and is the planned host for our GTK4 layer-shell greeter before the user session starts. `gtk4-layer-shell` requires a compositor implementing the layer-shell protocol; labwc/wlroots support layer-shell, and cage is intended as the isolated greeter host. The exact cage command line, user, PAM/session handoff, and VT switching must be validated in Phase 2.
- `gtk4-layer-shell 1.0.4-2` with Rust bindings `0.4.0-2` and sys crate `0.3.0-2` are available. Layer-shell surfaces are not regular application windows; they work for panels, backgrounds, lock/greeter surfaces, and overlays. Normal app windows remain managed by labwc's xdg-shell handling.
- GTK4 runtime is 4.18.6; GTK3 (`libgtk-3-0t64 3.24.49-3`) is present only because optional third-party packages such as Waydroid's GUI depend on it. **Our desktop shell, greeter, and first-party apps are GTK4 only.**
- Rust GTK bindings are `gtk4`/`gdk4` 0.9.6 with `glib`/`gio` 0.20.9. No `librust-adw-dev` package exists in trixie main; do not design around libadwaita Rust crates. Other useful crates available: `zbus 5.3.0-2`, `tokio 1.43.1-1`, `serde 1.0.217-1`, `toml 0.8.19-1`, `clap 4.5.23-1`, `anyhow 1.0.95-1`, `thiserror 2.0.11-1`, `log 0.4.26-1`, `env_logger 0.11.6-1`, `regex 1.11.1-2`. Exact dependency set will be locked in `Cargo.lock`.

### 3.3 Single-process shell design implications

- GTK4 applications carry a non-trivial shared-library/process footprint. The shell must combine top bar/dock, launcher, notification server (`org.freedesktop.Notifications`), quick settings, and settings views in one GTK process.
- Do not ship `waybar`, `mako-notifier`, `dunst`, `swaync`, or a separate launcher as default session daemons; they are separate processes and would double panel/GTK overhead. `fuzzel`/`foot` are available if a fallback is needed for debugging, not for the default shell.
- Use custom GTK CSS and a small set of static assets. Avoid loading a full theme engine/daemon at idle.
- Keep `horizon-core` (if separated) as a small non-GTK Rust process or merge initial features into the shell until a process boundary is justified. Every extra process must earn its memory cost.

### 3.4 Audio, network, power and portals

- ALSA (`alsa-ucm-conf`, `alsa-utils` 1.2.14) is the baseline for Lean. PipeWire + WirePlumber + `pipewire-pulse` are available at 1.4.2/0.5.8; they are optional and must not be required at idle in Lean.
- Waydroid's Debian package depends on `pipewire-pulse | pulseaudio`. Installing Waydroid therefore installs one of these, but it does not by itself require the service to run at login; unit/socket activation must be configured and measured. Audio playback overhead belongs to the compatibility profile, not idle baseline.
- NetworkManager 1.52.1 and iwd 3.8 are available. Standard uses NetworkManager + iwd; Lean uses `systemd-networkd` + iwd. A custom network UI in the shell talks to the chosen backend (NM D-Bus or iwd D-Bus); no nm-applet/GTK applet daemon is included.
- UPower 1.90.9, `power-profiles-daemon 0.30-1.1`, and TLP 1.8.0 are available. Select a single power policy approach in Phase 2/3; do not run PPD and TLP concurrently.
- Portals: `xdg-desktop-portal 1.20.3+ds-1`, `-gtk 1.15.3-1`, `-wlr 0.7.1-2` are available. Use D-Bus activation and the labwc-compatible wlr backend for screencast; portal backend requirements for each app must be tested in Phase 2. Portals are not part of the idle Lean baseline.
- Keyring: `gnome-keyring 48.0-1` and PAM integration are available; enable on demand/D-Bus activation. Do not unlock a keyring automatically at greeter login in Lean.

### 3.5 Virtualization / GPU in QEMU

- QEMU test cases use emulated graphics and Mesa's software rasterizer (llvmpipe) unless KVM and a working virtio-gpu setup are available. This is sufficient for functional Wayland/labwc smoke tests but not a performance or GPU-compatibility claim.
- Waydroid upstream notes that VMs/unsupported GPUs may require SwiftShader settings (`ro.hardware.gralloc=default`, `ro.hardware.egl=swiftshader`) and that QEMU needs virtio-gpu with 3D acceleration for its normal path. Phase 5 must document which QEMU configuration was actually tested and its limitations.
- No GPU passthrough or nested virtualization assumption is made for CI.

## 4. Compatibility layer audit

### 4.1 Wine

- Debian trixie: `wine 10.0~repack-6` (metapackage), `wine64 10.0~repack-6` on amd64, `wine32 10.0~repack-6` only on i386/armhf, `libwine 10.0~repack-6`, `winetricks 20250102-1` in contrib.
- 32-bit Windows applications require enabling i386 multiarch and installing `wine32`; this increases package count and attack surface. Approved design: optional, not installed by default in Lean, explicitly documented.
- Wine 10.0 enables its Wayland driver by default, but upstream release notes state the X11 driver still takes precedence when both are available. Under labwc/XWayland, `DISPLAY` is present when XWayland runs, so many Wine applications will still use XWayland. Do not claim a native-Wayland-only Wine experience. Forcing Wayland/Wine driver selection must be tested in Phase 5.
- Labwc's lazy XWayland policy means XWayland is absent at idle and appears only when an X11 client (Wine) starts. Verify process teardown after all Wine clients exit.
- Wine prefixes live under the user's home, run unprivileged, and require no root helper. Do not bundle Microsoft redistributables or Windows assets; `winetricks` downloads only with explicit user action and must respect upstream licenses. A full Windows VM is explicitly out of scope.

### 4.2 Waydroid

- Debian trixie-backports: `waydroid 1.6.3+ds-3~bpo13+1`; depends on `python3`, `lxc`, `python3-gbinder`, `python3-gi`, `gir1.2-gtk-3.0`, `python3-dbus`, `dbus`, `pkexec`, `polkitd`, `pipewire-pulse | pulseaudio`, and `nftables`. `python3-gbinder 1.3.1+ds-2~bpo13+1` is also in backports.
- Waydroid runs an Android 13 LineageOS-based image in an LXC/container environment using Linux namespaces. Upstream README confirms Android 13 image base, ARM/ARM64/x86/x86_64 support, and host hardware access.
- Debian kernel config: the checked trixie 6.12.117-1 `debian/config/amd64/config` and `debian/config/arm64/config` overrides set `CONFIG_ANDROID_BINDER_IPC=m`. The shared pre-merge config had it unset, so the merged config and actual `binder_linux` module/binderfs availability must be verified at runtime in Phase 5. Waydroid's packaged `drivers.py` checks for binderfs and attempts `modprobe binder_linux` (and optionally `ashmem_linux`). Do not claim binder support is working until tested.
- Debian's `waydroid-container.service` has `ExecStart=/usr/bin/waydroid container start`, `BusName=id.waydro.Container`, and `WantedBy=multi-user.target`. The product must disable/mask its automatic start and launch it only through a narrow, Polkit-gated helper. The helper should use a fixed command path, no arbitrary user arguments, and start/stop the systemd unit rather than exec'ing a shell with user input.
- Live-mode support: upstream/archived documentation states Waydroid does not work in live mode because of LXC/kernel-module constraints; live images also complicate persistence, overlay mounts, and image storage. This is treated as **unverified but expected unsupported** until proven. Product behavior: Waydroid is offered only on installed persistent systems in Phase 5, after a live-mode test is explicitly recorded as passed or failed/not-supported.
- Upstream images are downloaded by Waydroid tooling; they are not bundled in the ISO by default. Licensing of images, GMS/GApps, vendor blobs, and network downloads requires review before any redistribution. No Google Play/GMS is bundled.
- `waydroid show-full-ui` uses GTK3 (`gir1.2-gtk-3.0` dependency), which is a separate process/product surface; our shell should launch the container/session via the helper and integrate status, not link GTK3 into the shell.
- AppArmor profiles and LXC security: Debian ships AppArmor and Waydroid's package contains AppArmor/LXC profile files. Enable and test profiles; known upstream issues include DNS/dnsmasq pid handling and dual-GPU quirks. Treat Waydroid as a high-risk, opt-in compatibility sandbox.

## 5. Rejected or deferred options

| Option | Decision | Reason |
|---|---|---|
| Full GNOME/KDE desktop on top | Rejected as baseline | Heavy process count and memory, unnecessary for custom shell; conflicts with 200 MiB stretch and single-process design. |
| Waybar + mako/dunst + fuzzel as default session | Rejected | Multiple always-running GTK/Wayland processes; the shell implements panels/notifications natively. |
| GTK3 shell or gtkgreet as product UI | Rejected | Approved stack is GTK4 + `gtk4-layer-shell`; GTK3 remains only for third-party compatibility dependencies. |
| X11 session / Xorg default | Rejected | Wayland-native required; XWayland lazy for legacy apps only. |
| Electron/Chromium-based shell | Rejected | Memory footprint incompatible with target goals. |
| libadwaita Rust bindings | Deferred | `librust-adw-dev` is not in trixie main; custom GTK CSS avoids the dependency. |
| systemd-boot | Not selected | Signed GRUB/Shim packages verified; Secure Boot live ISO path uses GRUB. systemd-boot remains a possible installed-system alternative later. |
| mmdebstrap | Not selected | Approved stack uses debootstrap/live-build; available if needed for specialized experiments. |
| dbus-broker as immediate default | Deferred | Available, but default Debian D-Bus minimizes integration risk; evaluate only with measurement. |
| Flatpak as base package source | Deferred | Available (`flatpak 1.16.6-1~deb13u4`), but adds services/storage; native Debian packages are baseline. |
| NVIDIA proprietary driver | Out of Phase 1 scope | Packaging/compositor/XWayland complexity; Intel/AMD Mesa targets first. |
| Wayland `xwayland-satellite` | Not selected | Not packaged in trixie main (missing in package metadata); labwc/wlroots already manages XWayland lazily. |
| Snap / AppImage default | Rejected as baseline | Extra daemons/packaging layers; not needed for base system. |
| Full Windows VM or Android emulator | Rejected | Explicitly out of scope. Only Wine and Waydroid on demand. |

## 6. Integration risks and open validations

| Risk / unknown | Why it matters | Validation in |
|---|---|---|
| Privileged live-build in GitHub Actions | Hosted runner policy/container privileges can change; first build may fail for packaging/mount reasons. | Phase 1 |
| KVM availability in CI | TCG boot is slow; boot-time numbers are meaningless under TCG. | Phase 1 |
| Serial console visibility from live ISO | Phase 1 boot assertions need a serial getty/kernel console; live-build parameters need empirical tuning. | Phase 1 |
| Custom GTK4 greeter in cage + greetd | PAM/session handoff, VT ownership, layer-shell timing, and clean logout are non-trivial. | Phase 2 |
| Single-process shell architecture | GTK4 layer-shell surfaces (multiple windows) in one process need careful surface/event handling; notifications/settings integration must not spawn helper GTK processes. | Phase 2 |
| labwc XWayland lazy behavior | Package build flags and runtime behavior must be verified; config must explicitly set `xwaylandPersistence=no`. | Phase 2 |
| 200 MiB stretch | Unmeasured; estimate ranges overlap/exceed target. Lean profile choices may be insufficient. | Phase 3 |
| Linux 6.12 binder module/binderfs | Waydroid needs binder support and module loading; live-mode limitation; LXC/AppArmor policies. | Phase 5 |
| Waydroid under QEMU llvmpipe/SwiftShader | Graphical/Android workload may be slow or fail; needs installed persistent test environment. | Phase 5 |
| Wine Wayland/XWayland behavior | Wine still prefers X11 when DISPLAY exists; 32-bit needs i386 multiarch; not native-Wayland guaranteed. | Phase 5 |
| DEB package/source offer and third-party notices | GPL/LGPL obligations; asset licenses. First minimal Phase 1 ISO excludes non-free firmware; maintain `THIRD_PARTY_NOTICES`; future firmware inclusion needs per-package license audit. | Phase 1/4 (notices/license present in P1-01) |
| ARM64/mobile | No reference device; touch/OSK/telephony/camera/suspend unverified. | Phase 6 |

## 7. Audit conclusion

The approved software stack is available in Debian 13.8 at checked versions and is internally coherent. The technology selection is **feasible for Phase 1** subject to CI access and a successful first boot. The main engineering decisions that follow from this audit are:

1. Build CI-first in a digest-pinned privileged container on trusted branches only, against a controlled APT snapshot; keep Phase 1 minimal and evidence-backed, with one downloadable GitHub Actions artifact bundle containing the ISO and all required logs/checksums/manifest.
2. Keep the desktop to one GTK4 process and small non-GTK helpers; make PipeWire, portals, XWayland, Wine, and Waydroid lazy/on-demand.
3. Use Debian trixie's labwc/wlroots/greetd/GTK4 packages; avoid libadwaita Rust bindings and GTK3 in first-party UI.
4. Treat Waydroid live mode and Wine Wayland as unverified product limitations, not features to advertise.
5. Measure before claiming the 200 MiB idle desktop **user-space PSS** stretch target (not a release blocker) or phone compatibility; report user-space PSS, kernel memory, cache, and system working set separately; keep the 2 GB device target important.
6. Exclude non-free firmware from the first minimal Phase 1 ISO; document VirtualBox manual boot-to-login-prompt testing per `docs/VIRTUALBOX_TESTING.md`.

## 8. Sources used

- Debian 13.8 archive metadata: `https://deb.debian.org/debian/dists/trixie/Release`; `dists/trixie-backports` package metadata; package version checks via `https://qa.debian.org/madison.php`.
- Debian package copyright files: `https://metadata.ftp-master.debian.org/changelogs/` (specific versions listed in each row).
- Debian kernel configs: `https://sources.debian.org/src/linux/6.12.117-1/debian/config/amd64/config` and `.../arm64/config`.
- Labwc 0.8.3 config docs: `https://raw.githubusercontent.com/labwc/labwc/0.8.3/docs/labwc-config.5.scd`.
- live-build manual and manpage: `https://live-team.pages.debian.net/live-manual/html/live-manual.en.html`, `https://manpages.debian.org/trixie/live-build/lb_config.1.en.html`.
- Waydroid README and docs: `https://github.com/waydroid/waydroid/blob/main/README.md`, `https://docs.waydro.id/usage/install-on-desktops`, `https://docs.waydro.id/faq/get-waydroid-to-work-through-a-vm`, `https://waydro.id/`.
- Waydroid package contents inspected from `waydroid_1.6.3+ds-3~bpo13+1_all.deb` (unit file and `drivers.py` references).
- Wine 10.0 release notes: `https://gitlab.winehq.org/wine/wine/-/releases/wine-10.0`.
