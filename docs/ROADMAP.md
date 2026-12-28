# UNIFIED OS — Development Roadmap

- **Status (historical):** Phase 0 documentation complete; **Phase 1 approved by the owner on 2026-12-26** (scope P1-01..P1-06 only). **Current status (2026-12-28):** Desktop Edition evaluation release built and automated tests passed in CI run #31 — see `reports/DEVELOPMENT_STATUS.md`; the phase text below is the original planning baseline.
- **Audit date:** 2026-12-26.
- **Companion documents:** `reports/PHASE0_FEASIBILITY.md`, `reports/TECHNOLOGY_AUDIT.md`, `reports/HARDWARE_SUPPORT.md`, `reports/LICENSING_AUDIT.md`, `docs/ARCHITECTURE.md`, `docs/RAM_BUDGET.md`.
- **Naming:** "UNIFIED OS" is the owner-approved provisional project name; component names remain placeholders. Final branding/trademark clearance is deferred.

> **Owner directive update (2026-12-26, later):** The owner expanded the request to the **complete Desktop Edition evaluation release** — one consolidated installable ISO `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` with custom desktop, built-in applications, Application Center, Diagnostics Center, Compatibility Center, installer, automated tests, and final docs/reports — and removed repeated per-milestone owner approvals for Desktop Edition implementation. This supersedes the earlier Phase 1-only / no-Phase-2 gate for the Desktop Edition effort only; Mobile Edition ARM64 hardware work remains out of scope and no phone compatibility is claimed. **Later status (2026-12-28):** execution is no longer blocked — the Desktop Edition evaluation ISO was built and passed all automated CI tests in GitHub Actions run #31 (`52333649654`, commit `c2f80d6`): 728,760,320 bytes, SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`. See `reports/DEVELOPMENT_STATUS.md` and `reports/FINAL_TEST_REPORT.md`. VirtualBox manual testing and Mobile Edition hardware remain NOT TESTED / not started; the sections below retain the historical phased planning baseline.

## 1. Rules of the road

1. **Evidence before claims.** A phase is complete only when its acceptance evidence exists. RAM, ISO, hardware and compatibility claims must match measured/observed results.
2. **No destructive host operations.** No formatting, partitioning, flashing or installing on the development host without explicit owner authorization. Test disk operations only on disposable VM images.
3. **No credentials in repository or images.** CI uses scoped tokens; signing keys live only in protected release environments when introduced.
4. **Test status is explicit.** Every phase report lists **passed**, **failed**, **skipped**, and **not tested** separately. TCG QEMU runs are not KVM benchmarks; QEMU graphics are not hardware validation.
5. **Security review gate.** Any code touching auth, networking, storage, updates or user input includes a security review/check (as required by the global rule) before merge/release.
6. **Keep changes narrow.** Do not add a service, daemon, or GTK process without an explicit memory/architecture owner and evidence.
7. **Owner gates.** Phase transitions require owner approval of the phase report and any open decisions.

## 2. Phase overview

| Phase | Name | Goal | Entry gate | Exit gate | Status |
|---|---|---|---|---|---|
| **0** | Feasibility & design | Validate stack and environment; research hardware/licensing; define architecture/roadmap. | Owner request / spec. | Six Phase 0 documents delivered; owner review. | **Complete; owner approved 2026-12-26.** |
| **1** | Build & boot foundation | CI produces a genuine bootable minimal Debian 13.8 amd64 live ISO (no non-free firmware) and boots to multi-user/login under QEMU BIOS + UEFI; ISO and evidence downloadable as a GitHub Actions artifact; VirtualBox manual test instructions documented. | Owner approved Phase 1 (2026-12-26); repository `unified-os` (private) URL/access provided. | One downloadable GitHub Actions artifact bundle containing the ISO, SHA-256, package manifest, build logs, QEMU BIOS log, QEMU UEFI log; VirtualBox manual test guide + recorded owner result (or `not tested`); Phase 1 report. | **Approved; P1-01 blocked on repository creation/access.** |
| **2** | Desktop session MVP | greetd + custom GTK4 greeter + labwc + single-process `horizon-shell` login/logout in QEMU; Standard baseline session. | Phase 1 passed. | Login/logout QEMU evidence, one GTK shell process, no XWayland/PipeWire/Waydroid at idle, screenshot/recording, Phase 2 report. | Not started. |
| **3** | Memory measurement & optimization | Measure Standard/Lean; activate regression gates; decide 200 MiB stretch viability. | Phase 2 passed; KVM/physical test environment available. | `reports/PHASE3_MEMORY_RESULTS.md` with protocol-compliant numbers, Lean profile, thresholds; owner decision on 200 MiB. | Not started. |
| **4** | Installed system, updates, recovery & hardening | Persistent install path, signed updates, Secure Boot test, recovery, security profiles. | Phase 2/3 results; owner approves installer approach and disk test plan. | Installed QEMU system boots, updates, recovers; Secure Boot result; security review; Phase 4 report. | Not started. |
| **5** | Compatibility layers | On-demand Wine and Waydroid on installed system; resource lifecycle and security; no live-Waydroid promise. | Phase 4 installed-system test image; license review; KVM or hardware test resources. | Compatibility evidence with start/stop/cleanup/memory, Polkit/AppArmor checks, honest limitations; Phase 5 report. | Not started. |
| **6** | Mobile Edition | Device-specific arm64 bring-up with touch session/OSK on selected reference hardware. | Owner selects/provides device and approves phone feature scope; Phase 3 shared-core baseline. | Booted reference device with documented hardware pass/fail matrix; no generic-phone claims. | Blocked (no device). |
| **7** | Release readiness | Public artifacts, notices/SBOM, source offer, docs, signing, regression tests. | Phases 1–6 scope complete or explicitly deferred. | Release candidate with evidence, notices/SBOM, source offer, checksums, approved branding and license. | Not started. |

Phases may overlap in planning only; exit gates are sequential. Mobile work may begin earlier in an isolated branch only if a device is provided and the owner explicitly authorizes it; it must not delay Desktop gates.

## 3. Phase 0 - Feasibility & design (complete; owner approved 2026-12-26)

Delivered:

- `reports/PHASE0_FEASIBILITY.md`
- `reports/TECHNOLOGY_AUDIT.md`
- `reports/HARDWARE_SUPPORT.md`
- `reports/LICENSING_AUDIT.md`
- `docs/ARCHITECTURE.md`
- `docs/ROADMAP.md`
- `docs/RAM_BUDGET.md` (supporting living estimate)

Phase 0 checks and non-claims are recorded in `reports/PHASE0_FEASIBILITY.md` Section 5. No build or runtime tests were executed. No repository directories other than `reports/` and `docs/` were created.

**Owner review decisions:** recorded in Section 13 (2026-12-26). Phase 1 is approved; Phase 2+ is not.

## 4. Phase 1 — Build & boot foundation (approved; start at P1-01 when repository is available)

**Goal:** prove that a reproducible CI pipeline can build a genuine bootable minimal Debian 13.8 amd64 live ISO and boot it under QEMU in BIOS and UEFI modes. No desktop, shell, greeter, installer, compatibility layer or mobile work in Phase 1. The first minimal ISO **excludes non-free firmware** (future optional profile/package set, after per-package license audit). Phase 1 ends with a complete test report and owner review; **do not start Phase 2 automatically**.

**Additional owner requirements for Phase 1 (2026-12-26):**

1. The successful build must upload the ISO as a **downloadable GitHub Actions artifact directly from the workflow run**, bundled with the SHA-256 checksum, package manifest, build logs, QEMU BIOS boot log, and QEMU UEFI boot log (see Section 4.2). The artifact must be downloadable without any separate server or manual re-upload.
2. The ISO must be a **genuine bootable live image** (produced by live-build with live-boot/squashfs), **not a mockup and not an installer-only image**. The Phase 1 boot target is a successful boot to a **login prompt**; no graphical desktop is expected or required.
3. Provide **exact Oracle VirtualBox settings and manual testing instructions** for the owner's Windows laptop (4 GB RAM): `docs/VIRTUALBOX_TESTING.md`. The manual VirtualBox test is owner-run and recorded separately as passed/failed/skipped/not-tested in `reports/PHASE1_TEST_RESULTS.md`; it is not a substitute for CI QEMU evidence.

### 4.1 Exact Phase 1 tasks

#### P1-01 — Repository and baseline

- **Owner:** create the private GitHub repository `unified-os`, enable Actions, and grant push/workflow permission; provide the repository URL and authorized access separately (never request or store passwords/tokens in project files or reports). Decisions already recorded: license **GPL-3.0-or-later** for first-party source; provisional name **UNIFIED OS**; third-party licenses preserved; `THIRD_PARTY_NOTICES` maintained.
- **Implementer:** once repository/access is available, initialize Git in `G:\horizon-main\os build`; add `.gitignore`, `README.md`, `LICENSE` (GPL-3.0-or-later), `THIRD_PARTY_NOTICES`, and commit Phase 0 `reports/` + `docs/`. Create only the minimum Phase 1 directories: `scripts/`, `config/live-build/`, `.github/workflows/`.
- **Acceptance:** remote push works; Actions enabled; no secrets; Phase 0 docs preserved (with owner-decision reconciliation); `LICENSE` and `THIRD_PARTY_NOTICES` present; repository layout matches `reports/PHASE0_FEASIBILITY.md` Section 6.
- **Status:** **blocked** — awaiting owner to create private `unified-os` repository and provide URL/authorized access.

#### P1-02 — Pinned build container and CI workflow

- Add `.github/workflows/build-iso.yml`:
  - trigger: `workflow_dispatch` and pushes to the trusted main branch only (**no `pull_request_target`; never run privileged workflows for untrusted pull requests or forks**);
  - top-level `permissions: contents: read` (least-privilege tokens; escalate only a job-level `actions: write`/artifact need if actually required, with justification);
  - job runs in a pinned `debian:trixie` image **by immutable digest** matching Debian 13.8 (record digest + tag plainly; do not use a floating `:trixie` tag), with privileged container only for the live-build/QEMU job;
  - use a **controlled APT snapshot** (for example a pinned `snapshot.debian.org` timestamp) and record exact versions of build tools, kernel, and installed packages;
  - install minimal build/test packages: `live-build`, `debootstrap`, `xorriso`, `squashfs-tools`, `dosfstools`, `gdisk`, `parted`, `grub-efi-amd64`, `grub-efi-amd64-signed`, `shim-signed`, `mtools`, `qemu-system-x86`, `ovmf` (plus packages required by the chosen live-build bootloader config, verified empirically);
  - pin any third-party GitHub Action by full commit SHA; avoid unnecessary Actions. Prefer GitHub-owned actions only when needed; record their pinned SHAs.
- **Acceptance:** workflow starts in GitHub Actions, reaches and completes package setup; package log, container digest, snapshot identifier, and exact build-tool versions captured as artifacts.
- **Risk:** hosted runner may block privileged containers or mounts; stop and document the failure rather than weakening sandboxing or moving to an untrusted workaround.

#### P1-03 — Minimal live ISO build

- Add `config/live-build/auto/config` and package lists:
  - amd64, trixie, `iso-hybrid`, archive areas **`main contrib` only — `non-free-firmware` is excluded from the first minimal Phase 1 ISO** (and no non-free firmware package is installed; non-free-firmware becomes a future optional profile/package set only after per-package license audit);
  - enable Secure Boot `auto` only if supported by validated flags; Phase 1 test boot does not require a Secure Boot-enabled environment;
  - minimal packages: `linux-image-amd64`, `live-boot`, `live-config`, `systemd`, `systemd-resolved`, `dbus`, `ca-certificates`, `sudo`; no SSH server, desktop, Wine, Waydroid, or browser; no non-free firmware packages. Record the actual package list and exact versions.
  - enable serial-console output for the smoke test via live-build kernel parameters/console configuration; exact flags validated in-run.
- Add `scripts/build-iso.sh` (shell, `set -euo pipefail`): runs `lb config`, `lb build` against the controlled APT snapshot; captures `dpkg-query` package manifest (name, version, architecture), `sha256sum` of ISO, container digest, snapshot identifier, build-tool versions, and build log; copies the ISO to a stable artifact name `unified-os-phase1-amd64.iso` plus manifest/log/metadata to the artifact directory; no other build outputs committed.
- **Genuine live image check:** verify the generated image is a live-build hybrid live ISO containing the live root filesystem (squashfs) and live-boot/live-config packages — not an installer-only or placeholder image. Record the verification in the build log/Phase 1 report.
- **Acceptance:** CI produces a genuine bootable live ISO file with recorded checksum and package manifest (exact versions); ISO and build evidence are uploaded as workflow artifacts (bundled in Section 4.2). **No ISO is claimed until this job passes.**

#### P1-04 — QEMU BIOS and UEFI smoke tests

- Add `scripts/qemu-smoke.sh` and workflow job:
  - boot the artifact diskless with QEMU: BIOS case (SeaBIOS) and UEFI case (`ovmf`, no Secure Boot key enrollment for baseline);
  - 2 vCPU, 1.5–2 GiB RAM, serial console via `-nographic`/`-serial`, bounded timeout (for example 15–30 min under TCG; adjust from observed logs);
  - probe `/dev/kvm` safely; use KVM only if probe succeeds; otherwise run TCG and label the test **TCG**;
  - capture full serial logs, exit status, timeout reason, and QEMU command line;
  - assert on log evidence: Debian 13/systemd boot progress and a usable multi-user/login prompt. If serial output is absent, record failure and adjust the image console config; do not claim boot from process exit alone.
- Save full QEMU serial logs with stable artifact names `qemu-bios.log` and `qemu-uefi.log` (non-empty logs even on failure/timeout); include exact QEMU command lines, acceleration (KVM/TCG), and exit/timeout status in machine-readable results.
- **Acceptance:** each boot mode is recorded as **passed**, **failed**, or **skipped** with a reason and log. KVM vs TCG is explicit. A TCG pass is functional boot evidence only, not a performance benchmark.
- **Manual VirtualBox guide (owner requirement):** maintain `docs/VIRTUALBOX_TESTING.md` with exact VirtualBox settings for a 4 GB Windows laptop (BIOS primary, optional EFI), artifact download/checksum verification, boot-to-login-prompt procedure, evidence to capture, and pass/fail criteria. The owner runs the manual test; until then it is recorded as **not tested** in the Phase 1 report. No graphical desktop is expected in Phase 1.

#### P1-05 — Reproducibility baseline

- Reproducibility baseline: **immutable container image digest + controlled APT snapshot + exact package versions**. Record the Debian snapshot timestamp/URL, container digest, and exact versions of live-build/debootstrap/build-tool/package inputs; do not let the build silently resolve against a moving mirror.
- After the first successful build, run one second clean build and compare package manifests.
- **Acceptance:** package manifests match across the two runs; **ISO hash comparison is reported separately from package manifest consistency** — ISO SHA-256 is expected to differ and must be reported as such, not treated as a manifest failure. Byte-identical ISO is a later goal, not Phase 1.

#### P1-06 — Phase 1 report and owner gate

- Add `reports/PHASE1_TEST_RESULTS.md` with separate **passed/failed/skipped/not tested** tables, CI run URLs, downloadable artifact name/URL, artifact hashes, QEMU logs, package manifest, VirtualBox manual test result (owner-supplied or `not tested`), and deviations.
- Update `docs/RAM_BUDGET.md` status only to reflect "not yet measured"; no RAM targets claimed.
- **Acceptance:** owner can inspect the boot evidence and download the artifact directly from the GitHub Actions run; Phase 2 is not started until owner approves Phase 1.

### 4.2 Required GitHub Actions artifact bundle

The workflow run must produce a **single downloadable evidence artifact** (planned name `unified-os-phase1-evidence`, retention at least 30 days) containing all of the following:

| File | Contents |
|---|---|
| `unified-os-phase1-amd64.iso` | The genuine bootable live ISO built by live-build. |
| `unified-os-phase1-amd64.iso.sha256` | SHA-256 checksum file for the ISO. |
| `package-manifest.txt` | Installed package names, exact versions, architectures from the image. |
| `build.log` | Full build log (live-build/CI output, snapshot and container digest notes). |
| `qemu-bios.log` | Full QEMU BIOS (SeaBIOS) serial boot log. |
| `qemu-uefi.log` | Full QEMU UEFI (OVMF) serial boot log. |
| `build-metadata.txt` | Container image digest, APT snapshot identifier/timestamp, build-tool versions, commit SHA, build timestamp, QEMU command lines/acceleration. |
| `qemu-smoke-results.md` (and/or `.json`) | Per-mode **passed/failed/skipped** status with reasons, exit codes, and timeouts. |

Implementation requirements:

- Use `actions/upload-artifact` (and `actions/download-artifact` if jobs are split) **pinned by full commit SHA**. Build and QEMU jobs may upload intermediate artifacts; an unprivileged final job on a hosted Ubuntu runner downloads them and uploads the single combined bundle. Only the live-build/QEMU jobs use the pinned privileged container; never expose them to untrusted PRs/forks.
- Keep least-privilege `permissions` (top-level `contents: read`; grant only the narrow extra scope actually needed for artifact handling, if any, at job level).
- Collect logs even on failure/timeout (`if: always()` for log upload steps); the artifact must still be downloadable for debugging. Set `if-no-files-found` so a missing required file fails loudly.
- The artifact is downloadable directly from the workflow run page (**Actions → run → Artifacts**) and via the GitHub REST/`gh run download` API. GitHub delivers artifacts as `.zip` archives; the ISO inside the unzipped bundle is the bootable file and its SHA-256 must match the `.sha256` file.
- Record the workflow run URL, artifact name, and artifact ID in `reports/PHASE1_TEST_RESULTS.md`.

### 4.3 Phase 1 explicit non-goals

- No GTK shell, greeter, greetd/labwc session, graphical login or screenshot requirement.
- No non-free firmware packages or `non-free-firmware` archive area in the first minimal Phase 1 ISO.
- No installer, persistent disk layout, disk encryption or Secure Boot enabled-boot claim.
- No Wine/Waydroid installation or tests.
- No physical laptop/phone compatibility claims (including the ASUS X455LAB).
- No ARM64/mobile build.
- No memory benchmark claims; no 200 MiB claim.

### 4.4 Phase 1 risks / stop conditions

| Condition | Action |
|---|---|
| GitHub Actions unavailable/owner cannot authorize repo | Phase 1 stays blocked; do not modify host OS to work around without owner approval. |
| Privileged live-build container fails on hosted runner | Capture logs, try pinned image/flag adjustments that preserve privilege safety; if unresolved, report blocker and propose alternatives for owner decision. |
| No serial console output from live ISO | Debug kernel/live-build console configuration; failure recorded; no boot claim. |
| KVM unavailable in CI | Use TCG for functional boot only; label clearly; schedule memory/timing benchmarks for Phase 3 on KVM/physical hardware. |
| Debian mirror/snapshot slow or unavailable | Record failure/retry with pinned snapshot mirror; do not silently use unpinned state. |
| Artifact upload fails or exceeds limits | Record failure; check artifact size/retention settings and job permissions; do not claim downloadable artifact until upload succeeds. |
| ISO does not reach login prompt in VirtualBox | Record exact failure/screenshot/log as **failed**; CI QEMU evidence remains separate; fix only with owner-approved changes. VirtualBox test not run by owner is recorded **not tested**, not passed. |

## 5. Phase 2 — Desktop session MVP (not authorized until owner reviews Phase 1)

**Goal:** boot to a custom greeter, log in to a labwc session with the single-process GTK4 `horizon-shell`, and log out cleanly in QEMU. Standard desktop baseline only; compatibility layers remain out.

Planned work:

1. Package and install `horizon-greeter` (Rust/GTK4/layer-shell) and `horizon-shell` skeleton (panel, launcher, notifications name, settings shell, custom CSS) as Debian packages; use `Cargo.lock` and Debian `librust-*` crates where practical.
2. Configure greetd + cage + greeter; implement `horizon-session` and labwc config with `xwaylandPersistence=no`; supervise shell with bounded restart.
3. Implement `horizon-core` minimal app catalog/launch/settings/status via user D-Bus; use TOML configs; no dconf daemon.
4. Configure ALSA baseline, Standard networking (NetworkManager + iwd), Polkit, portals D-Bus activation; keep PipeWire/Waydroid/XWayland off at idle.
5. QEMU graphical test: boot ISO, capture greeter/login/shell screenshots (using an in-guest tool such as `grim` or QEMU/QMP screenshot if configured), verify login/logout, verify one GTK shell process and absence of XWayland/PipeWire/Waydroid at idle. Record functional checks separately from RAM numbers.
6. Add asset provenance document for any new artwork/fonts/icons; include third-party notices/license files for first-party packages.

**Exit gate evidence:**

- CI artifact booting to greeter in QEMU UEFI (and BIOS if still applicable);
- successful login/logout cycle with screenshots/logs;
- process audit showing one first-party GTK process and no XWayland/PipeWire/Waydroid at idle;
- no secrets; security review for any new network/auth/storage-touching code;
- `reports/PHASE2_TEST_RESULTS.md` with passed/failed/skipped/not-tested tables.

**Open Phase 2 decisions:** exact greeter/cage launch flags and session unit topology; whether `horizon-core` is always-on or D-Bus activated; lock/idle implementation; portal backend config.

## 6. Phase 3 — Memory measurement and optimization

**Goal:** replace estimates with measured data and decide whether the 200 MiB idle desktop **user-space PSS** stretch target is achievable. Owner-confirmed: user-space PSS, kernel memory, cache, and system-wide working set are measured and reported **separately**; 200 MiB is a stretch target only and **not a release blocker**; the 2 GB device class remains important.

Planned work:

1. Build the Lean profile: `systemd-networkd` + iwd, ALSA baseline, no PipeWire unless needed, portals/keyring D-Bus-activated, minimal services; keep Single GTK shell.
2. Implement `scripts/measure-ram.sh` per `docs/RAM_BUDGET.md` (`user_pss_mib` via smaps PSS, separate kernel fields, cache fields, and `system_working_set_mib` = `MemTotal - MemAvailable`, per-process/cgroup breakdown, process-presence assertions, JSON output).
3. Run Standard and Lean on a KVM/physical reference environment (2 GB and 4 GB classes; defined resolution/renderer), with and without zram; 30-minute idle protocol, three runs.
4. Measure boot-to-greeter and login-to-usable times on KVM/physical only; do not use TCG for acceptance.
5. Compare against estimates and proposed thresholds; tune if possible (merge small services, D-Bus activation, remove unused background components) without compromising security/function. Do not change metric definitions after results are known.
6. Publish `reports/PHASE3_MEMORY_RESULTS.md`; decide 200 MiB user-space PSS stretch status: met, not met, or requires owner scope tradeoff. Activate regression thresholds in CI/local benchmark checklist.

**Exit gate evidence:** reproducible measurements with raw data, environment/version/checksum, pass/fail/skip/not-tested; separate user-space PSS / kernel / cache / system working-set reporting; owner accepts 200 MiB disposition and thresholds.

**Note:** If no KVM-capable environment is available, Phase 3 acceptance measurement is blocked or must run on owner-provided physical hardware; QEMU TCG numbers are not accepted as the final memory/timing gate.

## 7. Phase 4 — Installed system, updates, recovery and hardening

**Entry gate:** Phase 2/3 results; owner approves installer approach and disposable QEMU disk test plan. No host disk operations.

Planned work (scope confirmed at phase entry):

1. Select and validate an installed-system path (candidate approaches: Debian Installer integration or a custom installer; **not yet chosen**). Test only on disposable QEMU disk images with explicit approval; document partitioning, bootloader, encryption and backup/recovery. No automatic destructive disk operations.
2. Installed boot: x86_64 UEFI; Secure Boot-enabled OVMF test with signed shim/GRUB/kernel; record any firmware/lockdown failures. Test legacy BIOS only if in scope.
3. Updates: signed APT sources (`trixie`, `trixie-updates`, `trixie-security`, pinned backports exception if still required); shell update UI via PackageKit D-Bus or approved helper; security-update flow verified. Source-offer/SBOM/notices process.
4. Security hardening: enable/verify AppArmor, no listening services, no default credentials, live/installed user policy, password/sudo design, firewall/nftables decision, Polkit policy review, secret scan.
5. Recovery: recovery/live boot path, rescue TTY, documented recovery procedure, failed-update rollback evaluation. Test on disposable VM.
6. Publish `reports/PHASE4_TEST_RESULTS.md` with hardware/QEMU evidence and remaining limitations.

**Exit gate:** persistent QEMU install boots and updates; recovery path tested; Secure Boot result recorded (pass or known limitation); security review completed; owner approves.

## 8. Phase 5 — Optional compatibility layers

**Entry gate:** working installed-system image (Phase 4); licensing review of Waydroid images and Windows download flows; sufficient test resources (prefer KVM or physical x86_64).

### Wine track

- Add optional Debian package set/metapackage for Wine (not Lean default). 64-bit baseline; 32-bit requires explicit i386 multiarch opt-in.
- Shell entries and explicit launch; no root, no bundled Microsoft assets; winetricks only user-initiated downloads.
- Test XWayland lazy start/teardown, Wine 64-bit app, optional 32-bit app if multiarch enabled, memory before/while/after; test Wine Wayland driver only as an experiment, not a claim.
- Security review of app launch and file associations.

### Waydroid track

- Verify Debian 6.12 `binder_linux` module/binderfs/ashmem behavior at runtime; test AppArmor/LXC profiles; confirm live-mode limitation and test installed persistent image only.
- Implement `horizon-compat-helper` (system D-Bus + Polkit `auth_admin_keep` proposal + fixed systemd unit operations), user-side session/UI orchestration, status, explicit image download consent, no bundled images/GApps.
- Disable `waydroid-container.service` auto-start; verify start/stop on demand, logout cleanup, resource return; verify no network-exposed ADB by default; test in QEMU with documented GPU/SwiftShader settings or physical hardware.
- Measure memory/CPU; do not recommend on 2 GB without evidence.
- Document limitations explicitly (performance, GPU/VM, live mode, Android version, app compatibility).

**Exit gate:** written compatibility test report with passed/failed/skipped/not-tested, security review, license review, measured cleanup/memory, and owner-approved scope wording. No claim of "full Android/Windows compatibility."

## 9. Phase 6 — Mobile Edition (device-gated)

**Entry gate (all required):**

- Owner names and provides at least one supported reference device (and recovery path if needed).
- Owner approves phone feature scope (for example boot/display/touch/Wi-Fi/battery/audio/suspend; telephony/SMS/data, camera, GPS and emergency calling are explicitly in or out).
- Hardware testing time/access is available; device unlock/flash implications accepted.
- A shared-core/desktop baseline (at least Phase 3) exists.

Planned work:

1. Select device from candidates (PinePhone, PinePhone Pro, Librem 5, OnePlus 6/6T; re-verify mainline/kernel/community support at selection time). Log why chosen.
2. Build arm64 image with device-specific mainline/community kernel, device tree, firmware, bootloader and storage layout; keep desktop image unaffected.
3. Validate boot, display, touch, storage, charging/battery, USB networking, Wi-Fi; bring-up serial/debug console where available.
4. Decide touch session stack with an ADR: labwc mobile profile + adaptive GTK4 shell + OSK vs Phoc/Phosh reference; measure functionality and memory. Do not claim a mobile shell until login/home/app switching/OSK/virtual keyboard work on device.
5. Validate suspend/resume, rotation, audio, and approved telephony/camera scope; record unsupported features honestly.
6. Publish device-specific hardware support entry and `reports/PHASE6_TEST_RESULTS.md`; owner accepts scope.

**Exit gate:** reference device boots from a reproducible arm64 artifact and passes the approved hardware matrix; known failures listed; no generic ARM64 phone compatibility claim.

## 10. Phase 7 — Release readiness

- Freeze release scope and supported hardware/compatibility matrix.
- Ensure third-party notices, SBOM/source manifest, source offer, project LICENSE, asset provenance, and trademark/branding review are complete.
- Reproducible CI build of final artifact; signed release artifacts/checksums; protected signing environment; security scan; address findings.
- Verify upgrade path from prior release where applicable; document recovery and known issues.
- Publish release notes and evidence; no unverified marketing claims.

## 11. Critical path and current blockers

Resolved by owner decisions on 2026-12-26 (no longer blockers): project license (GPL-3.0-or-later + `THIRD_PARTY_NOTICES`), provisional name ("UNIFIED OS"), 200 MiB user-space PSS stretch disposition (not a release blocker), CI-first approach, non-free firmware exclusion from the first minimal Phase 1 ISO, immutable container digest + controlled APT snapshot + exact versions, and least-privilege/SHA-pinned Actions.

| Blocker / dependency | Needed by | Owner / action |
|---|---|---|
| **GitHub repository + Actions access** | **Phase 1 start (P1-01)** | **Blocking:** owner creates the private `unified-os` repository, enables Actions, and provides the URL/authorized access separately (no credentials in project files or reports). |
| Owner manual VirtualBox test result | Phase 1 report / owner review | Owner downloads the Actions artifact and runs `docs/VIRTUALBOX_TESTING.md` on the 4 GB Windows laptop; recorded separately (`not tested` until run); not a CI blocker. |
| Future non-free firmware profile (if ever proposed) | Future optional profile (not Phase 1) | Excluded from first minimal Phase 1 ISO; requires per-package license audit and notices before redistribution. |
| KVM-capable or physical x86_64 test environment | Phase 3 memory/timing acceptance | Owner provides hardware or enables virtualization on a suitable host (host modifications require owner action). |
| Installer approach approval | Phase 4 entry | Owner decision after Phase 2/3. |
| Waydroid image/Wine download license review | Phase 5 entry | Owner/legal + implementer evidence. |
| Mobile reference device + feature scope | Phase 6 entry | Selection deferred to Phase 6 preparation; owner provides device and scope there, otherwise Mobile remains blocked. No generic ARM64 phone compatibility claim. |

## 12. Immediate next actions

1. Owner creates the private `unified-os` GitHub repository, enables Actions, and provides the repository URL and authorized access (no secrets in project files).
2. Implement P1-01 through P1-06 only, incorporating the additional artifact-bundle and manual VirtualBox requirements: the successful run must upload a single downloadable artifact containing the ISO, SHA-256, package manifest, build logs, and QEMU BIOS/UEFI logs; `docs/VIRTUALBOX_TESTING.md` documents exact VirtualBox settings and manual test steps (boot to a login prompt; no desktop expected).
3. Owner may download the ISO artifact and run the manual VirtualBox test on the 4 GB Windows laptop; record its result separately.
4. Stop after the Phase 1 evidence report and obtain owner approval before Phase 2. Do not start Phase 2 automatically.

## 13. Owner decision register (recorded 2026-12-26)

| Decision | Options / recommendation | Owner choice | Date |
|---|---|---|---|
| Phase 0 approval | Approve / revise | **Approved** (with decisions below) | 2026-12-26 |
| Phase 1 start | Conditional GO for build & boot foundation | **Approved** — execute P1-01..P1-06 only; stop for owner review before Phase 2 | 2026-12-26 |
| Repository/org + access method | GitHub repo details; token/SSH path (no secrets in repo) | **`unified-os`, initially private**; owner creates and provides URL/authorized access separately (still pending) | 2026-12-26 |
| Project license | Recommend GPL-3.0-or-later pending legal review | **GPL-3.0-or-later approved for first-party source**; preserve third-party licenses; maintain `THIRD_PARTY_NOTICES` | 2026-12-26 |
| Product/repo name | Placeholder "UNIFIED OS"; trademark/domain search needed | **"UNIFIED OS" approved as provisional name only**; final branding/trademark deferred | 2026-12-26 |
| 200 MiB target | Stretch goal; decide after Phase 3 measurement | **Idle desktop user-space PSS stretch target only; not a release blocker**; 2 GB device target remains important; metrics kept separate (`docs/RAM_BUDGET.md`) | 2026-12-26 |
| Non-free firmware in ISO | Recommended yes for named hardware packages with notices | **Excluded from first minimal Phase 1 ISO**; future optional profile/package set only after per-package license audit | 2026-12-26 |
| Reproducibility baseline | Container digest, archive pinning, exact versions | **Immutable container digest + controlled APT snapshot + exact package versions**; ISO hash comparison reported separately from package manifest consistency | 2026-12-26 |
| CI security | Least privilege, privileged builds only on trusted branches | **Least-privilege Actions tokens; no privileged workflows for untrusted PRs; SHA-pin third-party Actions where practical** | 2026-12-26 |
| Waydroid images/GApps | Recommended: never bundle; explicit download on installed systems only | Pending (not yet explicitly decided; recommendation stands) | |
| Mobile reference device & feature scope | Required before Phase 6; candidate selection deferred | **Device selection deferred to Phase 6 preparation**; no generic ARM64 phone compatibility claim; feature scope still pending | 2026-12-26 |
| Secure Boot / disk encryption / installer scope | Confirm Phase 4 requirements | Pending | |
| Phase 1 GitHub Actions artifact bundle | Required: single downloadable artifact with ISO, SHA-256, package manifest, build logs, QEMU BIOS + UEFI logs | **Required by owner** | 2026-12-26 |
| Phase 1 manual VirtualBox test | ISO must be genuine bootable live image; exact settings/instructions in `docs/VIRTUALBOX_TESTING.md`; boot to login prompt only (no desktop expected) | **Required by owner**; manual test result recorded separately (not tested until owner runs it) | 2026-12-26 |
