# UNIFIED OS — System Architecture

- **Version:** 0.1 (Phase 0 baseline; not implemented).
- **Audit date:** 2026-12-26; current-status note added 2026-12-28.
- **Status:** This Phase 0 design remains the baseline, but the shipped scope expanded to the **Desktop Edition evaluation release**, which was built and passed all automated CI tests in run #31 (`52333649654`, commit `c2f80d6`): custom desktop session, 22 staged `horizon-*` executables, custom Horizon Installer, live ISO 728,760,320 bytes (SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`), QEMU BIOS/UEFI live + installer + installed-session tests and 2 GB/4 GB probes PASSED, with VirtualBox manual testing and physical hardware **NOT TESTED**. See `reports/DEVELOPMENT_STATUS.md`, `reports/FINAL_BUILD_REPORT.md`, `reports/FINAL_TEST_REPORT.md`. Project license **GPL-3.0-or-later** approved for first-party source (third-party licenses preserved; `THIRD_PARTY_NOTICES` maintained). Non-free firmware remains **excluded**.
- **Naming note:** "UNIFIED OS", `horizon-*` binary names, and `org.unifiedos.*` D-Bus names are working placeholders. Final product name, domain, and D-Bus namespace require owner/trademark decisions before public release.

## 1. Scope and constraints

UNIFIED OS is a Debian 13-based desktop and mobile operating system design. Phase 0 defines the architecture; implementation starts only after owner approval. Approved technology constraints include Debian packages, Linux, live-build/debootstrap, shell-based reproducible scripts, GitHub Actions, QEMU, Wayland, labwc, greetd, Rust, GTK4, `gtk4-layer-shell`, custom GTK CSS, systemd, udev, D-Bus, Polkit, Mesa, ALSA, optional PipeWire, and optional/on-demand Wine and Waydroid. There is no full Windows VM or Android emulator.

Architecture drivers, in priority order:

1. **Correctness and honesty:** bootable artifacts and measured results come before performance claims.
2. **Low idle memory:** one GTK4 shell process; no unnecessary always-on daemons; compatibility layers on demand.
3. **Wayland-native security and simplicity:** native Wayland first; XWayland is lazy; no X11 session default.
4. **Reproducible, reviewable builds:** Debian packages, pinned inputs, CI-generated artifacts and evidence.
5. **Least privilege:** root only in narrow system services; explicit Polkit-gated compatibility actions; no hardcoded credentials.
6. **Clear edition boundaries:** Desktop and Mobile Edition share code where sensible, but mobile hardware support is separate and device-gated.

Non-goals for Phases 1–5: full Windows VM, Android emulator, multi-user remote desktop, SSH server by default, telemetry, NVIDIA proprietary graphics as Tier 1, and generic phone compatibility.

## 2. Editions and profiles

### 2.1 Editions

| Edition | Architecture | Session target | Status |
|---|---|---|---|
| **Desktop Edition** | amd64 (x86_64) | UEFI/BIOS boot; greetd + GTK4 greeter + labwc + single-process GTK4 shell | Phase 1–5; primary focus |
| **Mobile Edition** | arm64 | Device-specific kernel/firmware + touch-oriented session and on-screen keyboard | Phase 6; blocked on reference device |

Both editions share the Debian base policy, `horizon-core` service contracts, GTK4/Toml configuration conventions, asset/licensing rules, and CI/build patterns. Mobile is not a desktop ISO with a phone theme; device boot, touch, OSK, suspend, modem and camera scope are separate gates (`docs/ROADMAP.md`, Phase 6).

### 2.2 Desktop memory profiles

| Aspect | Desktop Standard | Desktop Lean (stretch-oriented) |
|---|---|---|
| Target devices | 2 GB and 4 GB systems, general use (2 GB device target remains important) | 2 GB systems and the idle desktop user-space PSS stretch investigation |
| Session | greetd + greeter (pre-login) -> labwc + horizon-shell | Same |
| Network | NetworkManager + iwd; shell talks to NM D-Bus | `systemd-networkd` + iwd; shell talks to iwd/networkd status |
| Audio | ALSA default; PipeWire installed and socket/D-Bus activated when needed | ALSA only at idle; PipeWire omitted unless a feature requires it |
| Portals/keyring | D-Bus activated; not idle baseline | D-Bus activated; dormant unless a user app requests them |
| XWayland | Installed, lazy (`xwaylandPersistence=no`) | Same; absent until an X11 client starts |
| Compatibility | Wine/Waydroid optional if installed; never auto-start | Wine optional; Waydroid not recommended on 2 GB; never auto-start |
| Goal | Typically ≤512 MiB idle **system working set** (`MemTotal - MemAvailable`) on 2 GB-class devices (proposed gate after measurement); report user-space PSS, kernel, and cache separately | Stretch: ≤200 MiB idle desktop **user-space PSS** only (**not a release blocker**); kernel, cache, and system working set reported separately; 2 GB target via system working set; **unmeasured, high risk** |

Profiles are selected at build time (separate package lists/image variants) rather than by a runtime toggle that silently uninstalls services. A settings view may show the active profile; switching profiles requires a supported package-set transition and reboot (Phase 3+). Exact package lists belong to Phase 2/3.

## 3. Layered architecture

```text
+--------------------------------------------------------------------------------+
| Applications                                                                    |
|  Native GTK4/Wayland apps | Debian CLI/GUI apps | Optional Wine | Optional      |
|  (launched on demand)                            (XWayland lazy)   Waydroid     |
|                                                                   (LXC, opt-in) |
+--------------------------------------------------------------------------------+
| Session layer (per logged-in user)                                              |
|  greetd (pre-login) -> horizon-greeter (GTK4 layer-shell in cage)              |
|  horizon-session -> labwc (wlroots 0.18) -> horizon-shell (single GTK4 process) |
|                                          \-> horizon-core (small Rust user svc) |
|                                          \-> XWayland only while X11 clients exist|
+--------------------------------------------------------------------------------+
| Platform services (system D-Bus / systemd)                                      |
|  systemd/logind | udev | NetworkManager or networkd+iwd | ALSA / optional PipeWire|
|  Polkit | UPower | udisks2 | portals (D-Bus activated) | BlueZ (optional)       |
|  horizon-compat-helper (Polkit-gated system helper for Waydroid container)      |
+--------------------------------------------------------------------------------+
| Debian 13 base                                                                  |
|  Linux 6.12 (signed Debian kernel) | initramfs | systemd | D-Bus | Mesa | APT     |
|  Firmware: none in first minimal Phase 1 ISO; optional audited profile later    |
+--------------------------------------------------------------------------------+
| Hardware / virtual platform                                                     |
|  x86_64 UEFI/BIOS (Intel i915, AMD amdgpu, virtual GPUs); ARM64 QEMU/board later |
+--------------------------------------------------------------------------------+
```

Boot chain (x86_64 live): firmware -> shim/GRUB (UEFI) or SeaBIOS/extlinux/syslinux (BIOS, exact live-build bootloader configuration validated in Phase 1) -> Linux kernel + initramfs -> live-boot overlay -> systemd -> greetd -> session. Installed-system boot and Secure Boot hardening are Phase 4.

## 4. Components and module boundaries

| Component | Implemented in | Runs as | Responsibility | Boundary / interfaces | Phase |
|---|---|---|---|---|---|
| `horizon-greeter` | Rust + GTK4 + `gtk4-layer-shell` | `greeter` user inside `cage` | Login UI, user selection, password prompt, session selection; talks to greetd IPC; clean handoff. | greetd Unix IPC; PAM handled by greetd; no direct system D-Bus writes. | 2 |
| `horizon-shell` | Rust + GTK4 + custom CSS | User | Single GTK4 process: top bar/dock, launcher, quick settings, notifications (`org.freedesktop.Notifications`), settings views, lock/idle UI, status for network/audio/power. | Wayland client of labwc; user D-Bus (`org.unifiedos.Shell1`); reads config; calls `horizon-core`/system services via D-Bus. | 2 |
| `horizon-core` | Rust (no GTK) | User (D-Bus service/daemon) | Application catalog (XDG `.desktop` scan), settings persistence/validation, launch planning, status aggregation, compat orchestration on the user side. | User D-Bus (`org.unifiedos.Core1`); D-Bus calls to NetworkManager/iwd, logind, UPower, portals; launches apps without a shell. | 2 |
| `horizon-supervisor` (name placeholder; may be a mode of `horizon-core`) | Rust or tiny shell wrapper | User | Supervise `horizon-shell` (and optionally `horizon-core`) with capped crash restart; wait for Wayland socket; clean stop on labwc exit. | Child-process supervision only; no privileged operations. Kept non-GTK and tiny. | 2 |
| `horizon-compat-helper` | Rust (zbus) | root system D-Bus service | Polkit-checked start/stop/status of the Waydroid systemd container unit (`waydroid-container.service`); fixed commands only. | System D-Bus `org.unifiedos.Compat1`; Polkit; systemd D-Bus/unit; no arbitrary argv, paths, or shell interpolation. | 5 |
| `horizon-session` | Shell script + systemd/user config + labwc config | User | Set session environment, import variables into systemd/D-Bus, start labwc and supervised session units, ensure clean teardown. | greetd command; systemd user manager; labwc config/autostart. | 2 |
| `waydroid` | Third-party package (Debian backports) | System container + user UI process | Android app container when explicitly enabled. | LXC/namespaces; `waydroid-container.service`; `waydroid session start` / `show-full-ui`; GTK3 UI process separate from our shell. | 5 |
| Wine | Third-party Debian packages | User | Run Windows applications in a Wine prefix when launched. | XWayland/X11 (or Wine Wayland driver if tested); no system privilege; prefixes under user data. | 5 |
| `labwc` | Debian package | User | Wayland compositor/window management, output/input handling, lazy XWayland, layer-shell host. | Wayland protocols; config in `/etc/xdg/labwc` and/or `/etc/unifiedos/labwc`; starts autostart helpers. | 1 package validation, 2 session |
| `greetd` + `cage` | Debian packages | System greetd; greeter compositor under greeter user | Authentication and greeter isolation; greetd launches the session command after PAM success. | greetd config; PAM; logind session. | 2 |

Key invariants:

- **Only one first-party GTK process runs in the desktop session:** `horizon-shell`. `horizon-greeter` is a separate GTK process only before login and is terminated before the user session starts. `horizon-core` and the supervisor must not use GTK.
- Third-party GTK apps (file manager, browser, Waydroid UI) are launched only on demand; they are not session services.
- No component carries root privileges except `horizon-compat-helper` and established system services (NetworkManager/iwd, udisks2, upower, polkitd, systemd).
- No shell command strings are built from user input in privileged paths. Use argument-vector APIs or fixed systemd unit operations.

## 5. Session lifecycle

### 5.1 Boot to greeter

1. Firmware boots the live/installed image; kernel and initramfs load; systemd reaches `graphical.target` (or a dedicated target that starts `greetd.service`).
2. `greetd` starts the greeter command in a minimal compositor (`cage`) as the unprivileged `greeter` user. The exact cage invocation and VT/DRM permissions are validated in Phase 2.
3. `cage` hosts `horizon-greeter` (GTK4 + `gtk4-layer-shell`), which presents login UI. No user session services exist yet.
4. On successful PAM authentication, greetd tears down the greeter compositor/process and starts the selected session command as the authenticated user. Greeter cleanup must finish before the user session acquires the display.

### 5.2 User session startup

1. `horizon-session` sets and exports:
   - `XDG_SESSION_TYPE=wayland`
   - `XDG_CURRENT_DESKTOP=UNIFIED` (value finalised with product naming; must be consistent for portals)
   - `XDG_SESSION_DESKTOP=unified`
   - `XDG_RUNTIME_DIR`, `XDG_CONFIG_DIRS`, `XDG_DATA_DIRS` as provided by logind/PAM/distro.
2. Environment is imported into systemd user manager and D-Bus activation environment (`dbus-update-activation-environment --systemd ...` / `systemctl --user import-environment`). Avoid importing unrelated secrets.
3. `labwc` starts with our config: `xwaylandPersistence=no`, no autostart of Wine/Waydroid/PipeWire, standard input/output setup, minimal keybindings.
4. Labwc autostart (or `horizon-session` orchestration) starts the non-GTK supervisor/user units:
   - `horizon-core` becomes available on the user bus.
   - `horizon-supervisor` waits until the Wayland socket is ready, then launches `horizon-shell` with `WAYLAND_DISPLAY` and the user bus environment. On shell exit, it restarts with bounded backoff (for example 1s, 2s, 5s, then stop after repeated failures) and logs the failure.
5. `horizon-shell` creates layer-shell surfaces for panels/background/overlay as needed and claims `org.freedesktop.Notifications`. It does not start `mako`, a notification daemon, or separate panel processes.
6. XWayland is not started by session startup. It launches only when the first X11 client connects and exits after the last X11 client disconnects under the lazy policy.

**Phase 2 validation required:** exact systemd user unit vs supervisor topology, startup ordering, `WAYLAND_DISPLAY` timing, PAM/logind session integration, and crash-loop behavior. This document fixes the invariants, not untested unit files.

### 5.3 Application launch path

1. User activates an app in the shell or launcher; shell sends a validated app ID to `horizon-core` (`LaunchApp(id)`), or calls a shared launch module.
2. `horizon-core` resolves the ID against its XDG desktop-entry index; rejects unknown IDs and entries marked `NoDisplay`/invalid; resolves `Exec` with GLib `GDesktopAppInfo`/argument-vector semantics, not a root shell.
3. The app starts in the user session with the session environment. For memory/resource attribution, the launch may use a systemd user scope per app (Phase 3 decision) so apps can be tracked and terminated cleanly on logout; this must not add a GTK daemon.
4. If the entry is X11/Wine, XWayland starts lazily. If it is Waydroid, the explicit compatibility flow in Section 6 applies.
5. On logout/shutdown, the session ends; apps in the user session's cgroup are signalled per systemd/logind policy. User data is flushed normally; linger is not enabled for the desktop user.

### 5.4 Logout/shutdown

- `horizon-shell` requests logout/power actions through systemd-logind D-Bus; no custom root helper for power operations. Polkit/logind rules govern active local sessions.
- Logout ends labwc, stops user units and session apps; greetd restarts the greeter.
- If Waydroid was started for this session, the stop flow is requested before/at session end (Section 6). A residual container must be detected and reported at next login.

## 6. Compatibility layer architecture

### 6.1 Wine (optional, unprivileged, on demand)

- No always-on service. Shell shows Wine/compat entries only when Wine is installed; launching an entry starts the app directly in the user session.
- No root helper. Wine prefixes live under the user's home; user can remove them. No Microsoft redistributables bundled; `winetricks` downloads are explicit and user-initiated.
- 64-bit apps use `wine64`; 32-bit apps require i386 multiarch + `wine32`. Lean/2 GB images should not enable i386 multiarch by default unless the owner requires 32-bit compatibility.
- XWayland is lazy and shared by X11 apps. When the last Wine/X11 client exits, XWayland should exit; this must be verified with `pgrep`/process monitoring in Phase 5. Wine 10's Wayland driver may be tested, but native-Wayland-only behavior is not assumed.
- No background Wine server should remain after last app exits unless Wine itself keeps a process; measure and document in Phase 5.

### 6.2 Waydroid (optional, installed-system, Polkit-gated, on demand)

**Lifecycle:**

1. Waydroid is absent from the Lean idle baseline and does not start at boot. The Debian package's `waydroid-container.service` (`WantedBy=multi-user.target`) is masked or disabled by the image configuration.
2. User opens the compatibility section in the shell and selects "Start Waydroid". `horizon-core` calls `org.unifiedos.Compat1.Start()` on the system bus.
3. `horizon-compat-helper` (root D-Bus service) checks the caller's session is local and active via Polkit (`org.unifiedos.compat.waydroid.manage`, default `auth_admin_keep` for first use per session), then starts the fixed `waydroid-container.service` via systemd. It accepts no command/path arguments.
4. After the container is active, the user-side flow starts the Waydroid session with fixed binaries and launches the UI (`waydroid show-full-ui`) in the user session. The Waydroid UI is a third-party GTK3 process; it is not embedded in `horizon-shell`.
5. On explicit stop, logout, or last-session exit, the session calls the stop flow: terminate Waydroid UI/session processes, then call `Compat1.Stop()` to stop the system unit. The default policy is **do not leave Waydroid running with no active session**. Status is visible in the shell.
6. If a session crashes, `horizon-core`/logind cleanup should still trigger stop; a system-side idle safety net (for example a short idle timeout after no active Waydroid session/user) may be added in Phase 5 if testing shows orphan containers. Any timer must be measured and documented.

**Isolation and data:**

- Waydroid runs as an LXC container with namespaces and host hardware access; treat it as high risk. Enable Debian's AppArmor and Waydroid's shipped profiles (including LXC profile), keep nftables available, and do not expose ADB or debug ports to the network by default.
- Do not mount the user's entire home directory into Android. Keep Android user data in Waydroid's own data directory; file sharing is explicit via documented mechanisms (for example a dedicated shared folder) after security review.
- Do not bundle Android images or GApps. First-use image download requires network, explicit consent, and displays upstream source/terms. No Play Store/GMS.
- Live ISO behavior is **not promised**. Waydroid is tested only on an installed persistent system in Phase 5; if a later live test fails, it remains unsupported in live mode.
- Debian 6.12 `binder_linux` module/binderfs availability and AppArmor/mount behavior must be verified at runtime; if kernel support is missing or broken, Waydroid stays unavailable and the failure is documented rather than worked around with unverified out-of-tree modules.

**Helper API (provisional):**

```text
org.unifiedos.Compat1
  Start() -> (status)
  Stop() -> (status)
  GetStatus() -> (state: stopped|starting|running|stopping|error, last_error)
Properties/state changes emit StatusChanged.
```

The helper runs as a dedicated system user where feasible, with a systemd unit, restrictive D-Bus policy (only name ownership and method calls from local user sessions), and no general-purpose command execution method.

## 7. IPC, D-Bus, and Polkit model

D-Bus names are placeholders until the product domain is chosen. Proposed ownership:

| Bus | Name | Owner | Purpose |
|---|---|---|---|
| User | `org.unifiedos.Core1` | `horizon-core` | App catalog/launch, settings, status aggregation, compat user-side orchestration. |
| User | `org.unifiedos.Shell1` | `horizon-shell` | Shell UI state, open settings, lock/idle requests, internal control; not for privileged actions. |
| User | `org.freedesktop.Notifications` | `horizon-shell` | Standard desktop notifications; avoids a separate daemon. |
| System | `org.unifiedos.Compat1` | `horizon-compat-helper` | Waydroid container start/stop/status only. |
| System | `org.freedesktop.PolicyKit1`, `org.freedesktop.login1`, `org.freedesktop.NetworkManager`, `net.connman.iwd`, `org.freedesktop.UPower`, `org.freedesktop.UDisks2`, `org.freedesktop.PackageKit` | Standard services | Platform integration; use existing Polkit actions and D-Bus APIs rather than duplicating them. |

Planned Polkit action:

| Action ID (placeholder) | Subject | Default | Notes |
|---|---|---|---|
| `org.unifiedos.compat.waydroid.manage` | Active local user in an active session | `auth_admin_keep` (proposed) | First Waydroid start per session requires admin auth; stop does not require a second password if already authorized. No remote/inactive sessions allowed. |

Polkit policy file installation and D-Bus policy XML are Phase 5 deliverables. The helper must validate the Polkit result and caller credentials; D-Bus method arguments are not accepted for command execution. Logging must avoid secrets/passwords.

Security defaults for system services:

- `NoNewPrivileges=yes`, `PrivateTmp=yes`, `ProtectSystem=strict`, `ProtectHome=yes` (for the helper), restricted filesystem access, and only the ability to talk to systemd for the specific unit where feasible. If root systemd D-Bus access makes sandboxing the helper difficult, prefer a narrow privileged wrapper/systemd unit and document the actual privilege needed; do not grant broad D-Bus access casually.
- No network listener in our services. No SSH server in the default image. No default remote-access accounts.
- Use per-user D-Bus session buses; do not share system bus policy files with permissive wildcards.

## 8. Memory architecture

Full numbers and benchmark method are in `docs/RAM_BUDGET.md`. Owner-confirmed metric rules: **200 MiB is an idle desktop user-space PSS stretch target only and not a release blocker**; user-space PSS, kernel memory, cache, and system-wide memory/working set are measured and reported **separately**; the **2 GB device class remains important** and is evaluated on idle system working set. Architectural rules:

1. **One GTK4 shell process at idle.** All panels, launcher, notifications, settings views and status widgets are components of `horizon-shell`.
2. **Small non-GTK helpers only.** `horizon-core` and supervisor are allowed small resident footprints; do not add D-Bus services without a memory owner and measurement.
3. **Lazy compatibility.** XWayland, PipeWire, Wine, and Waydroid are not active at idle by default. PipeWire is socket/D-Bus activated; Waydroid has no auto-start; XWayland has lazy persistence disabled.
4. **No desktop daemons by default.** No notification daemon, bar, launcher daemon, file indexer, GNOME settings daemon, or software center. APIs are called directly or via existing platform services.
5. **D-Bus activation and systemd socket activation** are preferred for portals, keyring, PipeWire, and other services that support it.
6. **Profile-specific service sets.** Lean replaces NetworkManager with `systemd-networkd` + iwd, avoids PipeWire at idle, and uses ALSA directly. Standard keeps networking convenient for general users.
7. **Cgroups/systemd scopes** may be used to track app memory and terminate session apps; they are not an idle daemon. zram is configurable and measured in Phase 3.

## 9. Security and recovery model

### 9.1 Threat assumptions

- The local desktop user is trusted to run apps as themselves, but apps (especially Windows apps under Wine and Android apps under Waydroid) are untrusted code and must not gain root merely by running.
- The network is untrusted; no remote services are enabled by default.
- Compatibility layers are optional, explicit, and treated as higher-risk.
- Supply chain and build inputs are untrusted until pinned/verified; CI workflows are part of the attack surface.

### 9.2 Controls

| Area | Control |
|---|---|
| Privilege separation | Unprivileged user session; root only in established system services and the fixed-function Waydroid helper. |
| Polkit | Explicit action for Waydroid start; allow only active local sessions; no generic root exec. |
| AppArmor | Enable Debian AppArmor and shipped Waydroid/LXC profiles; add profiles for first-party helpers where practical; audit denials in Phase 4/5. |
| Firewall | No listening services by default; nftables present for Waydroid dependency/optional firewall; no public ADB; verify listening sockets in tests. |
| Secrets | No hardcoded credentials or default root password in product; CI tokens restricted; signing keys only in protected release environment; no secrets in logs or artifacts. |
| Live image | Phase 1 minimal image is a build/boot smoke test only: no desktop, no SSH/remote services, **no non-free firmware packages**; public-release live-image account/sudo/autologin policy must be explicitly designed before release (Phase 2/4); do not ship a known default credential and call it secure. |
| Build and evidence artifacts | Phase 1 runs in a digest-pinned `debian:trixie` container against a controlled APT snapshot with exact package versions recorded; ISO hash comparison is separate from package manifest consistency. A successful run uploads one downloadable GitHub Actions evidence artifact (genuine live ISO, SHA-256, package manifest, build log, QEMU BIOS + UEFI serial logs). Owner manual VirtualBox test instructions live in `docs/VIRTUALBOX_TESTING.md`. |
| Updates | APT verifies signed Debian metadata; enable security updates; backports pinned and opt-in; no unsigned packages; record package manifest and snapshot for builds. |
| Disk operations | Only explicit user actions via udisks2/installer; no automatic format/partition; test disk operations only on disposable QEMU disk images with owner approval. |
| Compatibility downloads | Explicit user action and disclosure; no bundled Microsoft/Google assets; verify checksums/sources upstream where tooling allows. |
| Lock screen/idle | `swaylock` or shell lock surface (Phase 2/3 decision) with logind idle hints; no screen lock claim until tested. |
| Crash recovery | Supervisor restarts shell with backoff; if shell cannot start, session script logs and exits cleanly; recovery TTY/live ISO path documented in Phase 4. |

### 9.3 Update and recovery design (phases 4+)

- Use Debian APT repositories for base packages and our signed repository for first-party `.deb` packages. Shell update view uses PackageKit D-Bus (or a small approved helper if PackageKit is insufficient) rather than a heavyweight software center.
- Installed systems keep a recovery path: bootable live/recovery image with repair tools, documented backup steps, and a rescue TTY. A/B or snapshot rollback is an evaluation item, not a Phase 1 commitment.
- No automatic repartitioning or disk conversion. Installer design and bootloader layout require owner approval in Phase 4.
- Release artifacts include checksums, SBOM/package manifest, third-party notices, and source references.

## 10. Filesystem and configuration conventions

```text
/etc/unifiedos/                  # read-only distro defaults (TOML/schema-versioned)
/etc/xdg/labwc/                  # compositor defaults (or distro-specific config path)
/usr/share/unifiedos/            # themes, CSS, license-cleared assets, app metadata
/usr/libexec/unifiedos/          # helper binaries, supervisor launch wrapper
/usr/bin/horizon-shell           # shell binary (names provisional)
/usr/bin/horizon-core
/usr/bin/horizon-greeter
/usr/lib/systemd/system/         # horizon-compat-helper.service, etc.
/usr/lib/systemd/user/           # user units (Phase 2 layout)
/usr/share/dbus-1/system.d/      # restrictive D-Bus policy
/usr/share/polkit-1/actions/     # Polkit action XML
~/.config/unifiedos/             # user settings (atomic writes, schema version)
~/.cache/unifiedos/              # disposable cache
~/.local/share/unifiedos/        # user data (e.g., app metadata cache; not Android/Wine prefixes)
```

- Settings use TOML via serde with schema version and atomic write; avoid dconf/GSettings daemons in the idle baseline. If GSettings becomes necessary for third-party app integration, it must be D-Bus/dconf activated, not a new shell dependency.
- XDG Base Directory rules apply. No user data in `/etc`; no generated state in `/usr`.
- First-party app metadata is installed by Debian packages under `/usr/share/applications` using standard `.desktop` entries. Compatibility entries are generated only when the compat layer is installed and are visibly labeled.

## 11. Architecture decision records (summary)

| ADR | Decision | Status | Consequence / validation |
|---|---|---|---|
| ADR-001 | Debian 13.8 trixie base, Debian packages, 6.12 kernel; no backports kernel for Phase 1. | Accepted (Phase 0) | Predictable security updates; Waydroid package requires a pinned backports exception. |
| ADR-002 | Wayland + labwc 0.8.3/wlroots 0.18.2; lazy XWayland via `xwaylandPersistence=no`. | Accepted | No X11 session; runtime XWayland check in Phase 2. |
| ADR-003 | Single GTK4 shell process with custom CSS; no libadwaita Rust dependency; no bar/notification daemons. | Accepted | Memory control; GTK4 complexity; validate shell performance in Phase 2. |
| ADR-004 | Custom Rust/GTK4 layer-shell greeter hosted by cage; greetd manages authentication/session. | Accepted (design) | GPL-3 IPC compatibility; session/PAM/VT handling validated in Phase 2. |
| ADR-005 | ALSA baseline; PipeWire optional, socket-activated; Lean avoids PipeWire at idle. | Accepted | Trade-offs in Bluetooth/streaming features; Waydroid may require PipeWire-Pulse installed. |
| ADR-006 | On-demand Waydroid on installed systems only, through fixed Polkit-gated helper; images not bundled. | Accepted (design) | Phase 5 must prove kernel binder/module, AppArmor, QEMU/GPU path, and shutdown cleanup. |
| ADR-007 | Wine optional; 64-bit default; i386 multiarch only when opted in; XWayland lazy; no Microsoft assets. | Accepted (design) | 32-bit apps not out-of-box; Phase 5 tests. |
| ADR-008 | CI-first build in a digest-pinned, privileged `debian:trixie` container (trusted branches only; least-privilege tokens; SHA-pinned Actions), controlled APT snapshot, exact package versions; QEMU with KVM-if-available/TCG fallback; one downloadable GitHub Actions evidence artifact bundle; ISO hash comparison separate from package manifest consistency. | Accepted (owner-approved Phase 1 plan) | Requires private `unified-os` repo/access; runtime not yet proven. |
| ADR-009 | **No non-free firmware in the first minimal Phase 1 ISO** (`main contrib` only); firmware becomes a future optional profile/package set only after per-package license audit and notices. | Accepted (owner decision 2026-12-26) | First ISO may lack Wi-Fi/GPU/Bluetooth on hardware needing firmware; no non-free redistribution in Phase 1. |
| ADR-010 | Desktop Standard vs Lean build profiles. | Accepted (design) | Duplicate package lists/variants; 200 MiB user-space PSS still unproven/stretch only. |
| ADR-011 | Project license **GPL-3.0-or-later** for original first-party source; third-party licenses preserved; maintain `THIRD_PARTY_NOTICES`; provisional name "UNIFIED OS". | **Accepted (owner decision 2026-12-26)**; final branding/trademark deferred | LICENSE + THIRD_PARTY_NOTICES in P1-01; public-release legal review still required. |
| ADR-012 | Mobile Edition separate arm64 image, shared core, device-gated; compositor/OSK decision deferred to Phase 6; device selection deferred to Phase 6 preparation. | Pending | No phone support claim until named hardware is validated. |
| ADR-013 | Phase 1 owner manual test in Oracle VirtualBox on the 4 GB Windows laptop: genuine live image boots to a **login prompt** only (no graphical desktop expected); exact settings/instructions in `docs/VIRTUALBOX_TESTING.md`; owner-run result recorded separately and not a substitute for QEMU CI evidence. | Accepted (owner requirement 2026-12-26) | Manual test remains `not tested` until executed; no hardware/GPU/Secure Boot claim. |

## 12. Open architecture questions

1. Exact installed-system installer and boot/rollback layout (Phase 4).
2. Whether the greeter can reuse labwc/virtual-terminal setup more simply than cage, and how fast greeter teardown/session takeover is (Phase 2).
3. Final user/session service topology: systemd user units vs small supervisor with respect to logind and crash restart (Phase 2).
4. Which portal backends and keyring modes are required for first-party apps (Phase 2/3).
5. Whether `systemd-networkd` + iwd is feature-complete for Wi-Fi enterprise/VPN needs in Lean; fallback to NetworkManager if not.
6. Whether PPD or TLP is the single power policy tool; suspend/brightness behavior (Phase 3/4).
7. Mobile compositor/OSK strategy and device-specific scope (Phase 6).
8. Legal/trademark-approved product and D-Bus namespace names before first public ISO.
