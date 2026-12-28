# UNIFIED OS — User Guide (Desktop Edition 1.0 Evaluation, amd64)

UNIFIED OS is a Debian 13 ("trixie") based operating system with a custom Wayland desktop: the **horizon** desktop suite (labwc compositor, greetd sign-in, GTK4 layer-shell shell) and first-party applications written in Rust + GTK4. This evaluation release is a live installable amd64 ISO.

- **Live image credentials:** username `user`, password `live` (unprivileged user in the `sudo` group).
- **Installed system:** you choose your own account in the installer; `root` is locked and the new user is in the `sudo` group.
- "UNIFIED OS" and the `horizon-*` names are provisional working names.
- Release status of every feature and test: `reports/FINAL_TEST_REPORT.md`, `reports/DEVELOPMENT_STATUS.md`.

## 1. Signing in

At boot the image starts greetd on VT 1, which runs the UNIFIED OS greeter (a GTK4 sign-in window hosted in a minimal cage compositor as the unprivileged `greeter` account). Enter your username, press Enter, enter your password, press Enter. On success greetd starts `/usr/bin/horizon-session` as your user, which launches the labwc Wayland compositor and the desktop.

- The greeter has an on-screen hint on the live image: `user` / `live`.
- Authentication errors are shown inline; the password is handled by PAM through greetd and is never visible to the greeter process.
- A text console is enabled on serial port `ttyS0` (115200 8N1) and on the local VTs for recovery/troubleshooting (`docs/TROUBLESHOOTING.md`).

## 2. The desktop at a glance

| Element | What it does |
|---|---|
| **Top panel** | Launcher button, quick actions, notification button, control center button, performance-mode indicator and clock. |
| **Dock** | Pinned first-party launchers: Files, Terminal, Text Editor, Image Viewer, Archive Manager, Browser, Application Center and others from the catalog. |
| **Background / desktop** | Gradient background with optional decorative effect in heavier performance modes; right-click opens the desktop context menu (change background/effects, open apps, settings). |
| **Launcher** (`Super+Space`, `Ctrl+Alt+Space`) | Full-screen application launcher with live search over all installed first-party apps. `Esc` closes it. |
| **Overview** (`Ctrl+Alt+O`) | All applications plus the keyboard-shortcut reference. |
| **Notifications** (`Ctrl+Alt+N`) | Notification history from the `dunst` notification daemon; supports clearing and Do Not Disturb (from the control center). |
| **Control center** (`Ctrl+Alt+C`) | Performance mode, Do Not Disturb, and power actions (log out, reboot, shut down). |
| **Window management** | labwc: next/previous window, snap and move to edges, maximize, minimize, close, fullscreen. Window decorations are drawn by labwc (server-side). |

The shell is a single instance: shortcut invocations of `horizon-shell --toggle-launcher`, `--toggle-overview`, `--control-center`, `--notifications`, `--context-menu`, `--close-overlays`, `--logout`, `--reboot`, `--poweroff` are forwarded over `$XDG_RUNTIME_DIR/unifiedos-shell.sock` to the running shell.

### Keyboard shortcuts (`/etc/xdg/labwc/rc.xml`)

| Shortcut | Action |
|---|---|
| `Alt+Tab` / `Super+Tab` | Next window |
| `Alt+Shift+Tab` / `Super+Shift+Tab` | Previous window |
| `Super+Left/Right/Up/Down` | Snap window to the edge |
| `Alt+Left/Right/Up/Down` | Move window to the edge |
| `Super+A` | Toggle maximize |
| `Super+X` / `Alt+F4` | Close window |
| `Super+M` | Minimize (iconify) |
| `Super+F` | Toggle fullscreen |
| `Super+Space` or `Ctrl+Alt+Space` | Toggle launcher |
| `Ctrl+Alt+O` | Toggle overview |
| `Ctrl+Alt+N` | Notifications |
| `Ctrl+Alt+C` | Control center |
| `Ctrl+Alt+M` | Desktop context menu |
| `Ctrl+Alt+K` | Close all shell overlays |
| `Super+Return` | Open Terminal |
| `Super+E` | Open Files |
| `Super+I` | Open Settings |
| `Alt+Space` / `Super+R` | Open **Gleam Spotlight** (apps, files, calculator) |
| `Super+V` | Open **Clipboard History** |
| `Super+B` | Open **Flex & Health** card (memory, swap, tier, Auto-Repair) |
| `Super+G` | Toggle **Game Boost** (Ultra Lite mode) |
| `Super+Shift+S` | **Smart Screenshot** (region) to `~/Pictures/Screenshots` + clipboard |
| `Ctrl+Shift+Esc` | Open **Task Manager** |

## 3. Built-in applications

All first-party applications are installed as `/usr/bin/horizon-*` with desktop entries `org.unifiedos.*.desktop`.

| Application | What it does | Honest limits |
|---|---|---|
| **Files** | Places sidebar (Home, Documents, Downloads, Pictures, Music, Videos, filesystem), list view sorted folders-first, new folder (with name validation), move to trash, open with default application. | Not a dual-pane power-user file manager; no built-in archive browsing (use Archive Manager). |
| **Terminal** | Built-in **command console**: each entered line runs `/bin/sh` in the current working directory and shows combined output. | **Not a PTY terminal.** Interactive full-screen programs (`top`, `vim`, `less`, `nano` in full-screen mode) are not supported inside it. Use a VT/serial console for interactive work. |
| **Text Editor** | Open, edit and save plain-text and source files. | Plain text only; no syntax highlighting plugin system. |
| **Image Viewer** | Open PNG, JPEG, WebP and SVG images; fit-to-window or 1:1. | Viewing only; no editing. |
| **Archive Manager** | List, extract and create `zip`, `tar` (`gz`/`xz`/`bz2`) and `7z` archives using system `tar`, `unzip`, `7z`. | Not a full archive suite; password-protected archives depend on the underlying tools. |
| **Browser** | UNIFIED OS start page and address launcher; validates and normalises `http(s)` URLs and rejects dangerous schemes (`javascript:`, `data:`, `file:`, ...). Web pages render in **Firefox ESR** (system web engine). | The Browser app itself is a start page/launcher, not a separate rendering engine. |
| **Application Center** | APT-backed package management: browse installed packages, search, install, remove, refresh package lists, upgrade; live progress and error output. Only `apt-get`, `apt-cache` and `dpkg-query` are invoked through `pkexec`/polkit; repositories are never added or edited; signature checks are never disabled. | Requires network access through APT and an authenticated polkit prompt (your account password). No ratings/reviews. |
| **Compatibility Center** | Reports real support status: Wine (optional, 64-bit first) for Windows apps; Waydroid for Android apps **only when the kernel exposes binder devices**, never auto-started; an explicitly labelled "mobile-style preview" that is only a desktop simulation; and an honest "not supported" statement for native macOS software. | No fake Android: in VMs and without binder the Android option is reported unavailable. Wine is not preinstalled. No macOS support. |
| **Task Manager** | Process list with **PSS** (proportional set size), **RSS**, and CPU usage; automatic refresh can be disabled in Ultra Lite. | Reads `/proc`; not a full `htop` replacement. |
| **System Information** | Read-only overview of OS, kernel, CPU, memory, storage and display/session information. | No hardware benchmark. |
| **Diagnostics Center** | Views for system, boot, hardware, resources and errors; exports a **redacted, user-reviewed diagnostic bundle**. Nothing is uploaded automatically. | Review the bundle contents before sharing it; redaction is best-effort, do not add secrets manually. |
| **Settings** | Appearance (background/effects), **Performance Mode** (via `pkexec` helper `horizon-perf-set`), system actions and About. | Changing performance mode asks for authorization through polkit. |
| **Gleam Spotlight** (`horizon-spotlight`) | On-demand application, file and `a+b*c` calculator search; runs only while open. | On-demand only; file search covers Desktop/Documents/Downloads. |
| **Clipboard History** (`horizon-clipboard`) | `Win+V` history of the last 50 clipboard entries, copy back with `wl-copy`. | The background watcher (`wl-paste --watch`) only wakes on clipboard changes. |
| **Flex & Health** (`horizon-health`) | Memory, swap, uptime, load, hardware tier, ZRAM, Copy Flex Stats and Auto-Repair (`horizon-doctor --fix`). | Local readings only; no benchmark score claims. |
| **Web Apps** (`horizon-webapps`) | Turn any `http(s)` URL into a standalone launcher using its own Firefox ESR profile. | Needs Firefox ESR; network required when launched. No Electron. |
| **Wallpaper Studio** (`horizon-wallpaper`) | Gradient palettes and bundled/custom static images (4K). | Static images only; no live video wallpaper or video daemon on 2 GB systems. |
| **Welcome** (`horizon-welcome`) | Short first-boot guide, quick links, optional Starter Packs via APT. | Starter Packs need network and an authenticated polkit prompt. |
| **Open With UNIFIED OS** (`horizon-file-handler`) | Dispatches files by extension (archives, images, text, AppImage, web, docs) and MIME associations in `~/.config/mimeapps.list`. | `.exe/.msi` need Wine installed; `.apk/.dmg` open Compatibility Center. |
| **Install UNIFIED OS** (`horizon-installer`) | Guided installer: welcome, locale/timezone/keyboard, target disk with explicit erase confirmation, user account/password validation, summary with typed confirmation, progress, reboot. | Erases the selected whole disk. Never run against a real host disk in tests. |

## 4. Performance modes

Choose in **Settings** or the **Control Center**; stored system-wide in `/etc/unifiedos/performance-mode`, changed through the privileged helper `horizon-perf-set` (pkexec). Default is **Desktop Lite**.

| Mode | Intent | Visible behaviour |
|---|---|---|
| **Ultra Lite** | Minimum memory/CPU; 2 GB VMs and emergency use | No background decoration, slowest clock refresh (30 s), no shadows, Task Manager live sampling off. |
| **Desktop Lite** (default) | Lightweight desktop for 2 GB systems | Static background, reduced animation, 10 s clock refresh. |
| **Desktop Standard** | Full visual experience | Decorative background orbs, live CPU/memory sampling, 1 s clock refresh. |
| **Compatibility Mode** | Keep the desktop responsive while reserving headroom for Wine and other compatibility layers | No extra compatibility service starts automatically. |

Memory figures for idle and per-application use in 2 GB and 4 GB VMs are measured by the automated probe and reported in `reports/PERFORMANCE_REPORT.md` (PSS, RSS, kernel, cache, available and used are reported separately). Measured in CI run #31 (live ISO, Desktop Lite default, KVM): 2 GB VM idle MemAvailable 1,481,284 KiB (1446.6 MiB), user-space PSS 342,445 KiB (334.4 MiB); 4 GB VM idle MemAvailable 3,390,552 KiB (3311.1 MiB), user-space PSS 341,745 KiB (333.7 MiB); all 19 probed built-in apps launched successfully in both VMs. The 200 MiB idle user-space PSS is a stretch target only and not a release blocker (measured ~334 MiB does not meet it).

## 5. Installing UNIFIED OS

The live image opens the installer after sign-in. Steps:

1. **Welcome** — continue.
2. **Language & region** — locale (`en_US.UTF-8`, `en_GB.UTF-8`, `bn_BD.UTF-8`, `de_DE.UTF-8`, `es_ES.UTF-8`, `fr_FR.UTF-8`), timezone (IANA name such as `UTC`, `Europe/Berlin`, `Asia/Dhaka`), keyboard (`us`, `gb`, `de`, `fr`, `es`, `bd`).
3. **Target disk** — whole disks only (≥ 8 GiB, not the live medium, not mounted, no active swap or device-mapper holders). Everything on the selected disk is erased. An explicit confirmation is required.
4. **Account** — full name, username, password. Username rules reject reserved names (`root`, `greeter`, `user`, system accounts). Passwords must be 8–128 characters, not all digits or all letters, must not contain `:`, and must not contain the username.
5. **Summary** — review and type the confirmation.
6. **Install** — the GUI runs the privileged engine through `pkexec` (you will be asked for your password via the polkit agent). The engine partitions GPT (2 MiB BIOS boot + 512 MiB FAT32 ESP + ext4 root), copies the live filesystem, writes hostname/locale/timezone/keyboard/fstab/machine-id, removes live-only packages and the live user, creates your account, locks root, installs GRUB for BIOS and UEFI, regenerates initramfs and GRUB config, and unmounts cleanly.
7. **Reboot** — remove the installation medium. The installed system boots to the greeter and signs in with your account.

The installer log is kept at `/tmp/horizon-installer-<pid>.log` during the run and copied to `/var/log/horizon-install.log` in the installed system. Recovery and failure guidance: `docs/TROUBLESHOOTING.md`.

## 6. Application Center and updates

- Open **Application Center** from the dock or launcher.
- **Search** queries APT package names/descriptions. **Install** runs the install through `pkexec` (`apt-get install`). **Remove** uninstalls. **Refresh** updates package lists; **Upgrade** applies available upgrades.
- The output pane shows live progress and errors; a failed operation shows the actual APT error text, never a fabricated success.
- APT uses signed Debian repositories configured in the image. No non-free firmware is present by default. Adding third-party repositories is not supported by the Application Center.
- First-party applications are part of the base image and are not installed through APT.

## 7. Compatibility Center

- **Windows software:** Wine is optional and not installed by default. When you install it, 64-bit applications are preferred; 32-bit support depends on i386 multiarch availability and is not promised. The Compatibility Center reports whether `wine` is actually present.
- **Android software (Waydroid):** available only when the running kernel exposes Android binder devices. It is never started automatically. In a VM without binder support the Center says so instead of pretending Android works.
- **Mobile-style preview:** clearly labelled **desktop simulation only** — it is not Android and not the UNIFIED OS Mobile Edition.
- **macOS software:** not supported; no emulation or compatibility claim.

## 8. Diagnostics and reporting problems

- **Diagnostics Center** shows system, boot, hardware, resource and error information and can export a diagnostic bundle as an archive in your home directory. The bundle is **redacted and shown to you for review before saving/sharing**; it is **never uploaded automatically**.
- To report a problem: include what you did, what happened, the exact error text, the ISO SHA-256, whether you used BIOS or UEFI, and the diagnostic bundle only if you have reviewed it. Never include passwords or personal data.
- See `docs/TROUBLESHOOTING.md` for recovery steps (serial console, logs, installer failure, boot failure).

## 9. Accessibility and display notes

- The desktop uses the GTK4 Adwaita icon theme and Inter/DejaVu/JetBrains Mono/Liberation fonts bundled in the image. UI scale follows GTK defaults; no dedicated accessibility panel exists in this evaluation release (recorded as a known limitation).
- No GPU acceleration is required: the session and greeter fall back to software rendering (`WLR_RENDERER=pixman`, `LIBGL_ALWAYS_SOFTWARE=1`) when no DRM render node is available.
- There is no built-in on-screen keyboard, screen reader configuration UI, or Bluetooth/WiFi settings GUI in this evaluation release; NetworkManager, `iwd`/`wpasupplicant`, BlueZ and UPower run as system services and can be controlled from the command console.
