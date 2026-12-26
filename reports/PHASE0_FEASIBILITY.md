# UNIFIED OS — Phase 0 Feasibility Report

- **Status:** Phase 0 documentation complete; **Phase 1 approved by owner on 2026-12-26** for P1-01..P1-06 only, with additional requirements: a downloadable GitHub Actions evidence artifact bundle (ISO, SHA-256, package manifest, build logs, QEMU BIOS/UEFI logs) and a documented owner-run Oracle VirtualBox manual test to a login prompt (no desktop expected). **P1-01 is blocked pending the private `unified-os` repository URL and authorized access.** Document reconciled with owner decisions; Phase 2+ not authorized.
- **Audit date:** 2026-12-26.
- **Scope:** Read-only repository/environment inspection, Debian package and upstream documentation research, architecture and roadmap planning. No build, kernel compilation, AOSP build, flash, installer, disk formatting/partitioning, or host modification was performed.
- **Workspace:** `G:\horizon-main\os build` — empty at the start of Phase 0, not a Git repository. Only `reports/` and `docs/` are created in Phase 0.
- **Working name:** "UNIFIED OS" is a placeholder. Product name, domain, and D-Bus namespace require owner decision and trademark review.

## Evidence legend

| Label | Meaning |
|---|---|
| **Verified** | Directly checked against Debian metadata, upstream documentation/source, or inspected host output on the audit date. |
| **Estimated** | Planning number, not measured. Must be replaced with benchmark evidence later. |
| **Planned** | Proposed action or design, not executed or proven. |
| **Not tested** | No test has been executed. |

## 1. Executive verdict

**Verdict: Conditional GO for Phase 1 (build and boot foundation only).**

The approved stack is available in Debian 13.8 "trixie" at the package versions checked in Phase 0. The desktop design is feasible as a Wayland-native, single-GTK-process shell on top of labwc, greetd, GTK4 and `gtk4-layer-shell`, with lazy XWayland and lazy/optional compatibility layers. The main Phase 1 risk is not package availability; it is building and booting an image in the available environment. This host cannot build a Debian live image locally today, so Phase 1 must be CI-first. That CI plan is **Planned, not proven**.

Conditions and blockers:

1. **CI/repository access is required.** No Git repository exists, and `gh` CLI and a GitHub token are not available in the environment. The owner will create the private `unified-os` repository and provide the URL/authorized access separately (no credentials in project files or reports); Phase 1 CI cannot run until then.
2. **The 200 MiB idle desktop user-space PSS stretch target is unproven and high risk (owner-confirmed stretch only, not a release blocker).** No process has been measured. Estimated user-space PSS is roughly 100–205 MiB for Desktop Lean and 115–225 MiB for Desktop Standard; kernel memory, cache, and system-wide working set are separate metrics and are not combined into the 200 MiB target (`docs/RAM_BUDGET.md`). The 2 GB device target remains important and is evaluated on system working set. It may be reachable only in a deliberately reduced "Lean" profile, and only measurement in Phase 3 can confirm it. It must not be advertised yet.
3. **Waydroid must be on-demand and is not promised on the live image.** The Debian package is in `trixie-backports`; its container service must be disabled by default and started through a narrow privileged helper after explicit user action. Live-mode behavior is unverified and upstream documentation indicates live mode is problematic. It must be validated on an installed persistent system in Phase 5.
4. **Wine is optional and incomplete without 32-bit multiarch.** `wine64` is available on amd64; 32-bit Windows applications need `wine32`, which requires enabling i386 multiarch. Wine will use XWayland in the common case; XWayland must remain lazy and absent at idle.
5. **Mobile support is a Phase 6 claim with no device yet.** ARM64 packages exist, but a generic ARM64 build is not phone compatibility. No reference phone is selected, owned, or tested.
6. **Licensing and branding status.** The owner approved **GPL-3.0-or-later** for first-party source (third-party licenses preserved; `THIRD_PARTY_NOTICES` maintained), and "UNIFIED OS" is approved as a **provisional** name only. Non-free firmware is **excluded from the first minimal Phase 1 ISO**; future firmware inclusion requires a per-package license audit as an optional profile. Source-offer mechanics, Waydroid image licensing, icon/font attribution, and Debian/Linux/Android/Wine/Final-name trademark review remain for the relevant later phases and qualified legal review before public release.
7. **Phase 1 must produce downloadable evidence and a genuine live image.** The successful workflow run must upload a single downloadable GitHub Actions artifact containing the ISO, SHA-256 checksum, package manifest, build logs, QEMU BIOS log, and QEMU UEFI log. The ISO must be a genuine live-build live image (not a mockup or installer-only image) that boots to a login prompt (no graphical desktop expected in Phase 1). Exact Oracle VirtualBox settings and manual test steps for the owner's 4 GB Windows laptop are documented in `docs/VIRTUALBOX_TESTING.md`; the manual result is recorded separately and is `not tested` until the owner runs it.

## 2. Requirements-to-findings matrix

| Requirement / area | Phase 0 finding | Status | Evidence / document |
|---|---|---|---|
| Debian 13 base | Debian 13.8, codename trixie, release date 2026-11-21, suites main/contrib/non-free-firmware/non-free, amd64 and arm64. | Verified (metadata) | `reports/TECHNOLOGY_AUDIT.md` |
| Debian packages + Linux kernel | `linux-image-amd64` 6.12.117-1 in trixie; 6.12.122-1 in trixie-security; 7.3.8-1~bpo13+1 in backports. Debian 6.12 amd64/arm64 config overrides `CONFIG_ANDROID_BINDER_IPC=m`. | Verified (metadata/config) | `reports/TECHNOLOGY_AUDIT.md` |
| live-build + debootstrap | `live-build 1:20250505+deb13u1`, `debootstrap 1.0.141`, `xorriso`, `squashfs-tools`, `dosfstools`, `gdisk`, `parted`, `grub-efi-amd64`, signed `shim`/GRUB packages are available. | Verified (metadata); build not run | `reports/TECHNOLOGY_AUDIT.md` |
| Reproducible shell scripts + GitHub Actions | CI-first workflow is the recommended Phase 1 path. A privileged, digest-pinned `debian:trixie` container on an `ubuntu-*` x64 runner with a controlled APT snapshot is a community-proven pattern, not tested here. Successful run must upload a single downloadable artifact bundle (ISO, SHA-256, package manifest, build log, QEMU BIOS + UEFI logs). | Planned; not tested | `docs/ROADMAP.md` |
| QEMU validation | `qemu-system-x86 1:10.0.13+ds-0+deb13u1`, `qemu-system-arm`, `qemu-efi-aarch64`, `ovmf` available. GitHub-hosted KVM availability is not guaranteed; TCG must be the fallback. Supplements: owner-run Oracle VirtualBox manual test on the 4 GB Windows laptop, boot to login prompt only (no desktop expected). | Verified (packages); boot not tested | `docs/ROADMAP.md`, `docs/VIRTUALBOX_TESTING.md` |
| Wayland + labwc | `labwc 0.8.3-1`, `libwlroots-0.18 0.18.2-3`, `wayland 1.23.1-3`. Labwc config supports `xwaylandPersistence=no`; with wlroots >= 0.18.2 the default is lazy/off. | Verified (metadata/docs); runtime not tested | `reports/TECHNOLOGY_AUDIT.md` |
| greetd + GTK4 + layer shell | `greetd 0.10.3-4`, `cage 0.2.0-2`, GTK4 `4.18.6+ds-2`, `gtk4-layer-shell 1.0.4-2`, Debian Rust bindings `gtk4 0.9.6-2` and `gtk4-layer-shell 0.4.0-2`, `rustc/cargo 1.85.1`. | Verified (metadata) | `reports/TECHNOLOGY_AUDIT.md` |
| Rust shell | Rust 1.85.1 and matching Debian Rust crates are available. `librust-adw-dev` is absent in trixie main; libadwaita Rust bindings are not assumed. Custom GTK CSS is the design choice. | Verified (metadata) | `reports/TECHNOLOGY_AUDIT.md` |
| systemd, udev, D-Bus, Polkit | `systemd/udev 257.13-1~deb13u1`, `dbus 1.16.2-2`, `polkitd/pkexec 126-2`; `dbus-broker 37-2` available as a later option. | Verified (metadata) | `reports/TECHNOLOGY_AUDIT.md` |
| Mesa | `libgl1-mesa-dri 25.0.7-2+deb13u1`, `mesa-utils 9.0.0-2+b2`, `mesa-vulkan-drivers 25.0.7-2+deb13u1`. Intel i915 and AMD amdgpu are intended targets; NVIDIA proprietary is not a Phase 1 target. | Verified (packages); runtime not tested | `reports/HARDWARE_SUPPORT.md` |
| ALSA; optional PipeWire | `alsa-ucm-conf/alsa-utils 1.2.14-1`; `pipewire 1.4.2-1`, `wireplumber 0.5.8-2`, `pipewire-pulse 1.4.2-1` available. ALSA is the baseline; PipeWire is optional/on-demand. | Verified (metadata) | `reports/TECHNOLOGY_AUDIT.md` |
| Wine optional | `wine 10.0~repack-6`, `wine64` amd64, `wine32` only on i386/armhf, `winetricks 20250102-1` in contrib. No Windows VM. | Verified (metadata); not tested | `reports/TECHNOLOGY_AUDIT.md` |
| Waydroid optional | `waydroid 1.6.3+ds-3~bpo13+1` and `python3-gbinder 1.3.1+ds-2~bpo13+1` in trixie-backports; depends on LXC, pkexec/polkit, nftables and PipeWire-Pulse or PulseAudio. No Android emulator. | Verified (metadata); not tested | `reports/TECHNOLOGY_AUDIT.md` |
| Mobile Edition | ARM64 packages and Phosh/Phoc/Squeekboard etc. are available, but no phone reference device exists and no phone has been tested. Separate phase and device gate. | Not tested / blocked | `reports/HARDWARE_SUPPORT.md` |
| 200 MiB stretch target | Idle desktop **user-space PSS** stretch target only (owner-confirmed; **not a release blocker**); kernel memory, cache, and system working set are reported separately. Not measured; high risk on a systemd Debian desktop; Lean profile is a design response, not proof. 2 GB device target remains important. | Estimated / unverified | `docs/RAM_BUDGET.md` |
| No hardcoded credentials; explicit disk authorization | Accepted as a hard project rule. No credentials are present in Phase 0 outputs. No disk operations are part of Phase 1. | Policy | `docs/ARCHITECTURE.md` |
| Separate pass/fail/skip/not-tested reporting | Accepted. Phase 0 has no build/test passes to report; all runtime checks are not tested. | Policy | Section 5; `docs/ROADMAP.md` |

## 3. Development environment requirements

### 3.1 Observed host (not a build host)

| Item | Observation |
|---|---|
| OS | Windows 11 Pro 10.0.26200.5074, 64-bit, administrative shell |
| CPU | Intel Core i3-5010U, 2 cores / 4 threads |
| RAM | ~4 GB (4,190,142,464 bytes); about 1.3 GB free at inspection time |
| GPU | Intel HD Graphics 5500 (Broadwell, i915/Mesa target class) |
| Machine | ASUS X455LAB laptop |
| Disk | 119.2 GB SSD + 465.8 GB HDD; `G:` 98.3 GB with 83.7 GB free |
| Virtualization | Firmware virtualization enabled; `HypervisorPresent: False`. WSL optional features present but not enabled; `wsl --version` empty. |
| Installed tools | git 2.56.0, rustc/cargo 1.100.1, Python 3.11.9, Node v24.16.0 |
| Missing tools | WSL distro, Docker, QEMU, make, gcc, clang, xorriso, `lb`, debootstrap, `gh`, 7z (stub only), vagrant, VirtualBox |
| Network | Debian mirrors, packages.debian.org, GitHub API/raw content, Waydroid docs reachable; large downloads from deb.debian.org were slow |

**Conclusion:** This laptop is not a practical Debian image build host in its current state. It has 4 GB RAM, no Linux environment, no QEMU, and no Docker. Enabling WSL2/Hyper-V or installing build tools would modify the host and is outside Phase 0; it would also remain memory-constrained.

### 3.2 Required Phase 1 environment (Planned)

| Environment | Minimum for Phase 1 | Recommended | Notes |
|---|---|---|---|
| **Primary: GitHub Actions** | GitHub-hosted x64 Ubuntu runner (standard hosted runner) | Same, with job timeout of at least 60 min for first live-build + QEMU run | Owner must create the private `unified-os` repository, enable Actions, and provide push/workflow access (URL/access separately; no secrets in files). Build runs in a digest-pinned `debian:trixie` (13.8) container, **privileged only for the live-build/QEMU jobs on trusted branches**, against a controlled APT snapshot. QEMU boot uses KVM if `/dev/kvm` is usable, otherwise TCG fallback. The successful run must upload one downloadable artifact bundle: ISO, SHA-256, package manifest, build log, QEMU BIOS log, QEMU UEFI log. Least-privilege tokens; third-party Actions pinned by SHA; no privileged workflows for untrusted PRs. No production secrets are required. |
| **Local fallback: Linux/WSL2** | x86_64 Linux, 8 GB RAM, 20 GB free disk, KVM or TCG | 16 GB RAM, 30–40 GB free disk, nested virtualization/KVM | Install `live-build`, `debootstrap`, `qemu-system-x86`, `ovmf`, `xorriso`, `squashfs-tools`, `dosfstools`, `gdisk`, `parted` and signed boot packages inside the Linux environment. This host does not meet the requirements without host changes; not a substitute for the required GitHub Actions artifacts. |
| **Owner manual VirtualBox test (Phase 1, supplementary)** | Windows 11 host (~4 GB RAM) with Oracle VirtualBox 7.x | Same, with at least ~1.5 GB free host RAM while the VM runs | Download the GitHub Actions artifact, verify SHA-256, create VM per `docs/VIRTUALBOX_TESTING.md` (BIOS primary; 1024 MB guest RAM, 2 vCPU, no virtual disk, ISO on optical drive, VMSVGA, serial port raw file). Pass = genuine live ISO boots to **login prompt**; **no graphical desktop expected**. Owner-run; recorded separately (not tested until executed). Not a hardware/GPU/network compatibility claim. |
| **Graphical hardware smoke test (later)** | Target x86_64 laptop/PC with UEFI | Test device with known Wi-Fi/GPU/audio | Needed before claims about the ASUS X455LAB or any specific laptop. Not part of Phase 1 CI. First Phase 1 ISO excludes non-free firmware, so hardware requiring it is not expected to work. |
| **Mobile hardware test (Phase 6)** | Supported arm64 reference phone | Owner-provided device with recovery path | Must be a named device; no generic ARM64 claim; selection deferred to Phase 6 preparation. |

Estimated disk needs for CI artifacts and workspace are **20–40 GB** (estimate; ISO size not yet known). No ISO has been generated.

## 4. RAM budget summary (estimates only)

Full assumptions, methodology, and thresholds are in `docs/RAM_BUDGET.md`. **No RAM target is measured or claimed as met.** Owner-confirmed metric rules: **200 MiB = idle desktop user-space PSS only** (stretch target; **not a release blocker**); user-space PSS, kernel memory, cache, and system-wide working set are **measured and reported separately**; the **2 GB device class remains important** and is evaluated on system working set.

| Profile | Estimated idle **user-space PSS** (the only metric compared to 200 MiB) | Separate planning estimate — kernel/driver (NOT in PSS) | Planned target | Status |
|---|---|---|---|---|
| **Desktop Lean** (stretch-oriented: ALSA, systemd-networkd + iwd, portals/keyring dormant, no PipeWire at idle, no XWayland at idle, no compatibility services) | **~100–205 MiB** | 45–80 MiB (combined planning only ~145–285 MiB; **not** the 200 MiB metric) | Aspire to ≤200 MiB **user-space PSS** stretch; validate in Phase 3 | **Estimated; unverified; high risk; not a release blocker** |
| **Desktop Standard** (NetworkManager, ALSA default, optional PipeWire installed but not active at idle, portals D-Bus-activated) | **~115–225 MiB** | 45–80 MiB (combined planning only ~160–305 MiB; not the 200 MiB metric) | 2 GB/4 GB device headroom via **system working set** (`MemTotal - MemAvailable`); proposed idle ceiling ≤512 MiB on 2 GB class after measurement; report PSS/kernel/cache separately; add ~20–40 MiB PSS when PipeWire/WirePlumber are active | **Estimated; unverified** |
| **Desktop + compatibility** | Additional: PipeWire when used, XWayland/Wine, or Waydroid container | Additional kernel/driver as applicable | On-demand only; unload/return near baseline when stopped | **Not measured; not claimed on 2 GB** |

Cache/buffers and reclaimable slab are not predicted here; they are measured and reported as separate fields (`docs/RAM_BUDGET.md` Section 2.4).

Why the stretch target is at risk:

- A single GTK4 shell process is the largest avoidable steady-state cost within user-space PSS. Multiple GTK processes (bar, notification daemon, launcher, settings) would make the 200 MiB user-space PSS stretch unrealistic.
- systemd, udev, journald, D-Bus, Polkit, labwc/wlroots and input/DRM support are still present in Lean.
- NetworkManager and PipeWire add measurable memory. Lean therefore uses `systemd-networkd` + `iwd` and ALSA by default; PipeWire remains installed only if required and socket-activated.
- QEMU software rendering (llvmpipe) uses system RAM for graphics and can overstate or understate physical-device use; results must be recorded per environment.
- Waydroid is a full Android container and must not start at login on memory-constrained devices. Wine and XWayland start only for a user-launched app.

## 5. Phase 0 checks: passed / failed / skipped / not tested

This table records only Phase 0 evidence checks. It is not a build or product acceptance result.

| Check | Result | Evidence / note |
|---|---|---|
| Workspace inventory | **Passed** | `G:\horizon-main\os build` empty; no `.git`; unrelated adjacent `horizon-main` not used. |
| Host environment inventory | **Passed** | Section 3.1; read-only Windows commands. |
| Debian 13.8 Release metadata | **Passed** | `deb.debian.org/debian/dists/trixie/Release`; codename trixie, date 2026-11-21. |
| Package availability/version checks | **Passed** | Debian trixie main/backports `Packages` metadata and `qa.debian.org/madison.php` queries; key results in `reports/TECHNOLOGY_AUDIT.md`. |
| Kernel config spot-check | **Passed (config only)** | `sources.debian.org` Debian 6.12.117-1 config: amd64/arm64 arch overrides set `CONFIG_ANDROID_BINDER_IPC=m`; merged module availability still to test. |
| Upstream docs review | **Passed** | Labwc config docs; Waydroid README/install/FAQ; Debian copyright files; live-build manual and manpage. |
| Local build prerequisites | **Failed** | No WSL distro, Hyper-V active, Docker, QEMU, `live-build`, `debootstrap`, `xorriso`, or `gh`. Host has 4 GB RAM. |
| Git repository / GitHub authentication | **Failed (for now)** | Workspace is not a Git repo; `gh` missing; no token in environment. Owner action required. |
| live-build ISO generation | **Not tested** | No ISO exists. |
| QEMU BIOS/UEFI boot | **Not tested** | QEMU not installed locally; CI workflow not written yet. |
| Desktop session, greeter, shell | **Not tested** | Not implemented. |
| RAM measurements | **Not tested** | No benchmark executed. |
| Wine/Waydroid runtime | **Not tested** | Packages researched only. |
| Mobile/phone hardware | **Not tested** | No device selected. |
| Hardware compatibility on ASUS X455LAB | **Not tested** | No bootable image exists; Wi-Fi chipset exact ID not captured. |

## 6. Repository implementation plan (Phase 1 structure; create in P1-01 once private `unified-os` access is provided)

No repository structure has been created beyond `reports/` and `docs/`. The Phase 1 structure is planned as follows:

```text
/
├── .gitignore
├── LICENSE                    # GPL-3.0-or-later (owner-approved; P1-01)
├── THIRD_PARTY_NOTICES        # dependency/firmware license notices, maintained (P1-01)
├── README.md
├── .github/workflows/
│   ├── ci.yml                 # syntax/secret-pattern checks, docs checks (unprivileged)
│   └── build-iso.yml          # digest-pinned debian:trixie container; live-build; QEMU smoke; downloadable evidence artifact bundle
├── docs/
│   ├── ARCHITECTURE.md        # this phase
│   ├── ROADMAP.md             # this phase
│   ├── RAM_BUDGET.md          # this phase (living document)
│   └── VIRTUALBOX_TESTING.md  # Phase 1 manual VirtualBox test guide (owner-run)
├── reports/
│   ├── PHASE0_FEASIBILITY.md  # this phase
│   ├── PHASE1_TEST_RESULTS.md # created in Phase 1
│   └── ...                    # later phase reports
├── config/
│   ├── live-build/            # auto/config, package lists, includes.chroot
│   ├── session/               # labwc, greetd, xdg, environment defaults
│   ├── systemd/               # system and user units, sleep/idle policy
│   ├── dbus/                  # D-Bus policy and service activation files
│   ├── polkit/                # actions and rules
│   └── branding/              # only original or license-cleared assets
├── packages/
│   ├── horizon-shell/         # Rust GTK4 shell (single GTK process)
│   ├── horizon-greeter/       # Rust GTK4 layer-shell greeter (Phase 2)
│   ├── horizon-core/          # Rust user service / D-Bus API
│   └── horizon-compat/        # Rust system helper for on-demand Waydroid (Phase 5)
├── scripts/
│   ├── build-iso.sh           # reproducible wrapper around live-build
│   ├── qemu-smoke.sh          # BIOS/UEFI boot assertions, KVM/TCG selection
│   ├── measure-ram.sh         # /proc smaps_rollup + smem benchmark harness
│   └── check-no-secrets.sh    # lightweight baseline check; no credentials stored
└── tests/
    ├── boot/                  # serial-log assertions, timeouts
    ├── session/               # QEMU/QMP or nested scripted session checks (later)
    └── fixtures/              # minimal test inputs, no private data
```

Repository rules for Phase 1:

- **Do not commit build outputs** (ISO, squashfs, chroot, container layers, QEMU disks, screenshots unless explicitly part of evidence and license-cleared).
- **Pin** the container base by immutable digest, GitHub Actions by full commit SHA, the Debian archive via a controlled APT snapshot, and record exact package versions. Byte-identical ISO reproducibility is not promised; package-manifest equality is the Phase 1 baseline, and ISO hash comparison is reported separately from manifest consistency. Use `Cargo.lock`/vendored Debian crates later for Rust dependencies.
- **Privilege boundary:** only the live-build/QEMU jobs on trusted branches use the privileged container. Do not use `pull_request_target` and do not run arbitrary pull-request/fork code in a privileged job; restrict workflows to trusted branches and review changes to workflow files. Top-level `permissions: contents: read`; grant only a narrow job-level scope if artifact handling truly requires it.
- **Secrets:** no credentials in the repo, image, logs, or reports. Default `GITHUB_TOKEN` is read-only; no personal tokens/passwords requested or stored.
- **Downloadable evidence artifact:** the successful workflow run uploads one artifact bundle containing the genuine live ISO, SHA-256 checksum, package manifest, build log, QEMU BIOS log, and QEMU UEFI log (plus metadata/status), downloadable from the run's Artifacts section. Collect logs on failure too; use pinned `actions/upload-artifact`/`download-artifact` SHAs.
- **Owner manual test:** the ISO must boot to a login prompt in Oracle VirtualBox per `docs/VIRTUALBOX_TESTING.md`; it must be a genuine live image, not a mockup or installer-only image. No desktop expected in Phase 1. The owner runs the test; until then its status is `not tested`.
- **Documentation gates:** each phase records separate passed, failed, skipped, and not-tested results in `reports/`.

## 7. Exact Phase 1 tasks (owner-approved 2026-12-26; P1-01..P1-06 only)

**Phase 1 goal:** prove a reproducible CI build pipeline that produces a Debian 13.8 amd64 live ISO and boots it to a systemd multi-user/login state under QEMU in both BIOS and UEFI modes. Phase 1 does **not** add the desktop shell, greetd/greeter, installer, compatibility layers, or mobile support.

### P1-01 — Create repository and baseline files

- **Owner:** Owner creates the private GitHub repository `unified-os`, enables Actions, and provides the repository URL plus authorized push/workflow access separately (never place passwords/tokens in project files or reports). Decisions recorded: license **GPL-3.0-or-later** for first-party source; "UNIFIED OS" provisional name; third-party licenses unchanged; `THIRD_PARTY_NOTICES` maintained.
- **Implementer:** once access is available, initialize Git; add `.gitignore`, `README.md`, `LICENSE` (GPL-3.0-or-later), `THIRD_PARTY_NOTICES`, commit Phase 0 `reports/` and `docs/` (including `docs/VIRTUALBOX_TESTING.md`); create only the Phase 1 directories needed for build/CI (`scripts/`, `config/live-build/`, `.github/workflows/`).
- **Acceptance:** remote push succeeds; Actions is enabled; repository contains no credentials; Phase 0 docs preserved with owner-decision reconciliation; `LICENSE` and `THIRD_PARTY_NOTICES` present.
- **Depends on:** owner GitHub action (repository creation + URL/access).

### P1-02 — Add pinned build container and CI workflow

- **Implementer:** add `.github/workflows/build-iso.yml` with top-level `permissions: contents: read`, triggered by `workflow_dispatch` and pushes to the trusted main branch only. Build and QEMU jobs run in a **digest-pinned `debian:trixie` image matching 13.8** (record the immutable digest; never rely on a floating tag), privileged only for the live-build/QEMU job on trusted branches. Use a **controlled APT snapshot** (pinned snapshot timestamp/URL) and record exact versions of build tools and installed packages. Install only required build packages in the container (`live-build`, `debootstrap`, `xorriso`, `squashfs-tools`, `dosfstools`, `gdisk`, `parted`, `grub-efi-amd64`, `grub-efi-amd64-signed`, `shim-signed`, `mtools`, `qemu-system-x86`, `ovmf`, plus `linux-image-amd64` as needed by live-build). Upload build outputs as an intermediate artifact for the QEMU/packaging jobs.
- **Security:** **no `pull_request_target`; never run privileged workflows for untrusted PRs/forks.** Least-privilege tokens; pin `actions/upload-artifact`, `actions/download-artifact`, and any other third-party actions by full commit SHA. Keep the final artifact-bundling job unprivileged.
- **Acceptance:** workflow starts on GitHub Actions and reaches the build step; package installation log, container digest, snapshot identifier, and exact package versions are saved as artifacts.
- **Depends on:** P1-01.

### P1-03 — Implement minimal live ISO build

- **Implementer:** add `config/live-build/auto/config` and package lists. Baseline: `--binary-images iso-hybrid`, `--architecture amd64`, `--distribution trixie`, `--archive-areas "main contrib"` (**no `non-free-firmware`; no non-free firmware packages in the first minimal ISO**; future inclusion requires per-package license audit as an optional profile), `--uefi-secure-boot auto`, `--bootloaders "syslinux,grub-efi"` only if verified with the selected live-build version; otherwise use the live-build default set and record what was built. Include minimal system packages (`linux-image-amd64`, `live-boot`, `live-config`, `systemd`, `systemd-resolved`, `dbus`, `ca-certificates`, `sudo`; add PolicyKit only if pulled as a dependency). Do not include SSH, desktop, Wine, Waydroid, browser, or firmware packages. Add serial-console kernel parameters (`console=ttyS0,115200n8` together with a VGA/tty0 console) for the QEMU and VirtualBox smoke tests.
- **Script:** `scripts/build-iso.sh` runs `lb config`, `lb build` against the controlled APT snapshot; captures `dpkg-query` package manifest (name, version, architecture), `sha256sum` of the ISO, build log, container digest, snapshot identifier, and tool versions; copies the ISO to the stable name `unified-os-phase1-amd64.iso` plus manifest/log/metadata to the artifact directory.
- **Genuine live image:** verify the output is a live-build hybrid live ISO containing the live root filesystem (squashfs) and `live-boot`/`live-config` — not a mockup, placeholder, or installer-only image. Record the check.
- **Acceptance:** CI produces `unified-os-phase1-amd64.iso` (copied from the exact live-build output name) and manifest; `sha256sum` recorded; ISO + evidence uploaded as the artifact bundle (Section 4.2 of `docs/ROADMAP.md`). **No ISO exists or is claimed until this passes.**
- **Depends on:** P1-02.

### P1-04 — Implement QEMU BIOS/UEFI smoke tests

- **Implementer:** add `scripts/qemu-smoke.sh` and a workflow job that boots the built ISO with QEMU. Two cases: BIOS (SeaBIOS) and UEFI (`ovmf` firmware, no Secure Boot injection for Phase 1 baseline). Use `-nographic`/serial console, 1.5–2 GiB RAM, 2 vCPU, diskless live boot, and a bounded timeout. Select KVM only if `/dev/kvm` is readable/writable and a quick probe succeeds; otherwise use TCG and label the run **TCG**. Assert on serial log for Debian 13/systemd progress and a usable multi-user/login prompt; keep full logs and machine-readable test status.
- **Logs:** save full serial logs as `qemu-bios.log` and `qemu-uefi.log` (non-empty even on failure/timeout), with exact QEMU command lines, acceleration used, exit codes, and timeout status in `qemu-smoke-results.md`/`.json`.
- **Acceptance:** both boot modes produce either **passed** with log evidence or **failed** with log; skipped cases (for example KVM unavailable) are labeled **skipped** and TCG result is recorded separately. Never report a TCG boot as a KVM benchmark.
- **VirtualBox manual guide:** keep `docs/VIRTUALBOX_TESTING.md` aligned with the actual ISO (artifact filenames, hostname, login prompt, default live credentials or autologin) with exact VirtualBox settings for the 4 GB Windows laptop and manual pass/fail criteria. The owner runs the test separately; record its result in P1-06 as passed/failed/skipped/not-tested. Phase 1 requires boot to a **login prompt** only; no graphical desktop is expected.
- **Depends on:** P1-03.

### P1-05 — Establish package manifest and reproducibility baseline

- **Implementer:** record exact package versions from the built image; pin the Debian archive with a **controlled APT snapshot** (for example a fixed `snapshot.debian.org` timestamp/URL) and keep the container image pinned by **immutable digest**. Run a second clean build once CI is stable and compare package manifests.
- **Acceptance:** package manifests are identical between the two runs. **ISO hash comparison is reported separately from package manifest consistency**: ISO SHA-256 may differ due to timestamps/build metadata and must be reported as such (not as a manifest failure). Record build timestamps, snapshot identifier, container digest, and live-build version. Byte-identical ISO output is a later goal, not a Phase 1 gate.
- **Depends on:** P1-03.

### P1-06 — Record Phase 1 evidence and stop for review

- **Implementer:** write `reports/PHASE1_TEST_RESULTS.md` with separate passed/failed/skipped/not-tested tables, workflow run URL, downloadable artifact name/ID, artifact hashes, QEMU logs, package manifest, build log, build metadata, VirtualBox manual test result (owner-supplied or **not tested**), and known deviations. Update `docs/RAM_BUDGET.md` only to mark "not yet measured"; do not claim RAM targets.
- **Acceptance:** owner can download the evidence artifact directly from the GitHub Actions run (ISO, SHA-256, package manifest, build log, QEMU BIOS log, QEMU UEFI log) and inspect logs; VirtualBox guide matches the actual artifact; Phase 1 exit gate met only after owner approval. No desktop/session/mobile claims are made. Phase 2 is not started automatically.
- **Depends on:** P1-03 through P1-05.

### GitHub Actions artifact bundle (owner requirement)

The successful workflow run must upload **one combined artifact** (planned name `unified-os-phase1-evidence`, retention at least 30 days), directly downloadable from the run's **Artifacts** section (GitHub delivers a `.zip`; also downloadable via REST/`gh run download`), containing:

- `unified-os-phase1-amd64.iso` — the genuine bootable live ISO;
- `unified-os-phase1-amd64.iso.sha256` — SHA-256 checksum;
- `package-manifest.txt` — installed packages with exact versions/architectures;
- `build.log` — full build log;
- `qemu-bios.log` — full QEMU BIOS serial boot log;
- `qemu-uefi.log` — full QEMU UEFI serial boot log;
- `build-metadata.txt` and `qemu-smoke-results.md`/`.json` — digests, snapshot, versions, QEMU command lines/acceleration, per-mode statuses.

Collect logs even on failure/timeout; a missing required file must fail the upload step loudly (`if-no-files-found`). The final bundling job runs unprivileged on a hosted runner; only the live-build/QEMU jobs use the pinned privileged container, and only on trusted branches. Artifact actions are pinned by SHA.

### Phase 1 explicit non-goals

- No desktop shell/greeter binaries, no greetd/labwc session, no GUI or graphical desktop requirement in the boot test (login prompt only).
- No installer or disk partitioning/formatting; the ISO must not be installer-only.
- No non-free firmware packages or `non-free-firmware` archive area in the first minimal Phase 1 ISO.
- No Wine/Waydroid installation or runtime.
- No physical hardware compatibility claims (including the ASUS X455LAB); the VirtualBox manual test is supplementary and not a hardware claim.
- No ARM64/mobile image build or flash.
- No 200 MiB memory claim.

## 8. Owner decisions (recorded 2026-12-26)

| Topic | Owner decision |
|---|---|
| Phase 0 / Phase 1 | Phase 0 approved; **Phase 1 approved** for P1-01..P1-06 only. Start with P1-01; **stop for owner review after Phase 1**; no Phase 2 until approved. |
| Repository | `unified-os`, initially private; owner creates it and provides URL/authorized access separately (no credentials requested or stored). |
| Project name / license | "UNIFIED OS" approved as **provisional** name only; **GPL-3.0-or-later** approved for first-party source; preserve third-party licenses; maintain `THIRD_PARTY_NOTICES`. |
| RAM target | 200 MiB = idle desktop **user-space PSS** stretch target only, **not a release blocker**; user-space PSS, kernel memory, cache, and system-wide memory measured/reported separately; **2 GB device target remains important**. `docs/RAM_BUDGET.md` corrected before implementation. |
| Non-free firmware | **Excluded from the first minimal Phase 1 ISO**; future optional profile/package set only after per-package license audit. |
| Reproducibility | Immutable container digest + controlled APT snapshot + exact package versions; ISO hash comparison reported separately from package manifest consistency. |
| CI security | Least-privilege Actions tokens; trusted-branch-only privileged builds; SHA-pinned third-party Actions where practical. |
| Mobile reference device | Selection deferred to Phase 6 preparation; no generic ARM64 smartphone compatibility claim. |
| Phase 1 artifact deliverable | Upload the ISO as a **downloadable GitHub Actions artifact** including ISO, SHA-256 checksum, package manifest, build logs, QEMU BIOS boot logs, and QEMU UEFI boot logs. |
| Phase 1 manual testing | ISO must be a **genuine bootable live image** (not mockup/installer-only); document exact Oracle VirtualBox settings and manual testing instructions for the owner's 4 GB Windows laptop; Phase 1 only needs a successful boot to a **login prompt** (no graphical desktop expected). |
| Still open | Secure Boot / disk encryption / installer scope (Phase 4); Waydroid images/GApps handling (Phase 5 entry); mobile feature scope and device (Phase 6); final branding/trademark and public-release legal review. |

## 9. Source references (checked on 2026-12-26)

- Debian archive metadata: `https://deb.debian.org/debian/dists/trixie/Release`; trixie main/backports package lists; `https://qa.debian.org/madison.php`; Debian source package copyright files via `https://metadata.ftp-master.debian.org/changelogs/`.
- Debian kernel config: `https://sources.debian.org/src/linux/6.12.117-1/debian/config/amd64/config` and `.../arm64/config`.
- Debian Live Manual: `https://live-team.pages.debian.net/live-manual/html/live-manual.en.html`; `lb_config(1)` trixie manpage: `https://manpages.debian.org/trixie/live-build/lb_config.1.en.html`.
- Labwc 0.8.3 docs: `https://raw.githubusercontent.com/labwc/labwc/0.8.3/docs/labwc-config.5.scd` and `.../docs/labwc.1.scd`.
- Waydroid: `https://github.com/waydroid/waydroid/blob/main/README.md`; `https://docs.waydro.id/usage/install-on-desktops`; `https://docs.waydro.id/faq/get-waydroid-to-work-through-a-vm`; `https://waydro.id/`.
- Wine 10.0 release notes: `https://gitlab.winehq.org/wine/wine/-/releases/wine-10.0`.
- Ubuntu/GitHub-hosted runner KVM caveat: GitHub Actions hosted runner documentation and community reports (not a guarantee; verify in the Phase 1 workflow).
- Mobile candidate information: postmarketOS device wiki and project docs were consulted at a high level; automated access was blocked by anti-bot protection, so device status must be re-verified before Phase 6 selection.

## 10. Final Phase 0 recommendation

Phase 1 is **owner-approved (2026-12-26)** for P1-01 through P1-06 only. Once the owner provides the private `unified-os` repository URL and authorized access, start with P1-01 and the CI build/boot foundation. Keep Phase 1 intentionally narrow: genuine bootable live ISO, QEMU BIOS/UEFI boot to a login prompt, and one downloadable GitHub Actions artifact bundle containing the ISO, SHA-256, package manifest, build log, and QEMU BIOS/UEFI logs; document the owner-run Oracle VirtualBox test per `docs/VIRTUALBOX_TESTING.md` (boot to a login prompt; no desktop expected). Do not start desktop, compatibility, installer, or mobile work until the pipeline produces a booting, logged ISO and the owner reviews the complete Phase 1 report. Treat all RAM, hardware, Waydroid, Wine, and mobile statements as unverified until their phase gates produce measured or hardware evidence.
