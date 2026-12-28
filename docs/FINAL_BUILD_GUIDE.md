# UNIFIED OS — Final Build Guide (Desktop Edition 1.0 Evaluation, amd64)

- **Deliverable:** `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` (+ `.sha256`, `PACKAGE-MANIFEST.txt`, `THIRD_PARTY_NOTICES.txt`)
- **Build environment:** GitHub-hosted Actions runner (`ubuntu-24.04`) running a **digest-pinned Debian 13 (trixie) container**
- **Status (2026-12-28):** **BUILT AND ALL AUTOMATED TESTS PASSED** — GitHub Actions run #31 (`52333649654`), commit `c2f80d68d8e0d1ed6d26179f78846ac947367840`, built `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` (**728,760,320 bytes**, SHA-256 `3827131ce1c310dfa1fa1106bf31c5cf4752e3695548edb27bcc377d422d063f`) and passed live-image verification, QEMU BIOS/UEFI live smoke (KVM: 24 s / 22 s), desktop Rust unit + static tests (61 tests, 11 checks), BIOS/UEFI installer + installed boot + greeter sign-in tests (KVM), and 2 GB/4 GB performance probes (KVM). See `reports/FINAL_BUILD_REPORT.md` and `reports/FINAL_TEST_REPORT.md`.

Results in this repository come from CI runs; features not exercised by run #31 remain marked NOT TESTED in the reports.

## 1. What is built

| Component | Source | Notes |
|---|---|---|
| First-party desktop suite | `desktop/` (single Cargo package `horizon-desktop`, 22 staged executables, 24 test binaries) | Rust 2021 + GTK4 0.9 + gtk4-layer-shell 0.4, built offline against Debian's `/usr/share/cargo/registry` (rustc/cargo 1.85.1, 71 crates locked at build time) |
| Live image | `config/live-build/` (live-build `auto/config`, 115-package list, includes, chroot hook) | Debian 13 trixie, amd64, `iso-hybrid`, syslinux + GRUB-EFI, `main contrib` only; 570 installed packages in the built image |
| Installer | `desktop/src/bin/horizon-installer.rs` (UI) + `config/live-build/config/includes.chroot/usr/bin/horizon-install-engine` (privileged bash engine) | Custom Horizon Installer; BIOS + UEFI |
| Session / greeter | `horizon-session`, `horizon-greeter-session`, `/etc/greetd/config.toml`, `/etc/xdg/labwc/rc.xml`, `autostart` | greetd → cage (greeter, unprivileged) → horizon-greeter → labwc (user session) |
| Test and evidence harness | `scripts/`, `.github/workflows/` | QEMU BIOS/UEFI smoke, desktop static + Rust unit tests, unattended installer test, 2 GB/4 GB memory measurements |

### Pinned build inputs

| Input | Value |
|---|---|
| Container image | `debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c` |
| APT snapshot (`debian`, `trixie-updates`, `debian-security`) | `20261218T000000Z` |
| Archive areas | `main contrib` only (no non-free, no non-free-firmware, no firmware packages) |
| GitHub Actions (full commit SHA pins) | `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1), `actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9` (v7.0.2), `actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333` (v8.0.2) |

These pins are mirrored in `scripts/ci-run.sh`, `.github/workflows/build-iso.yml` and `config/live-build/auto/config` (snapshot defaults). Updating any pin is a reviewed change, not an automatic floating update.

## 2. CI build (supported path)

1. Repository `https://github.com/kawsarbutexfe41-blip/unified-os` with Actions enabled; build is triggered by pushing to `main` or manual dispatch.
2. A push to `main` or a manual dispatch starts `.github/workflows/build-iso.yml` (`build-desktop-evaluation-iso`):
   - **Job `preflight`** (unprivileged, `permissions: contents: read`): runs `scripts/ci-preflight.sh` — shell syntax for every script/hook, XML and desktop-entry validation, forbidden CI patterns (`pull_request_target`), generated-image/secret checks, JSON validation.
   - **Job `build`** (needs preflight, `timeout-minutes: 420`): runs privileged steps only inside the digest-pinned container via `scripts/ci-run.sh`.
3. Only trusted events trigger privileged work: pushes to `main` and `workflow_dispatch`. There is no `pull_request_target`, and pull requests never receive privileged tokens. `actions/checkout` uses `persist-credentials: false`.
4. `ci-run.sh` stages, in order:
   1. apt snapshot configuration and build/test dependency installation (`artifacts/logs/apt-setup.log`, `artifacts/toolchain-versions.txt`);
   2. `scripts/build-desktop.sh` — `cargo build --release --offline`, stages all `horizon-*` binaries into `config/live-build/config/includes.chroot/usr/bin/`;
   3. `scripts/build-iso.sh` — `lb config`, `lb build`, copies the ISO to `dist/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso`, writes `.sha256` and `artifacts/build-metadata.txt`, then runs `generate-package-manifest.sh`, `generate-license-inventory.sh` and `verify-live-image.sh`;
   4. test stages (`run_stage`): `scripts/qemu-smoke.sh`, `scripts/test-desktop.sh`, `scripts/test-installer.sh`, `scripts/test-performance.sh`;
   5. `scripts/collect-evidence.sh` — assembles `artifacts/bundle/` and enforces the evidence contract;
   6. `artifacts/ci-status.env` records `BUILD=PASSED|FAILED` and per-stage `PASSED|FAILED|NOT_TESTED`.
5. The workflow uploads, even on failure:
   - the owner-facing artifact **`UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64`** (`artifacts/bundle/`), and
   - raw build/test logs `raw-logs-<run_id>-<attempt>` (`artifacts/logs/`, results JSON, `ci-status.env`, `driver.log`).
6. The final gate step fails the workflow whenever the container step did not succeed. A failed run's artifact is diagnostic evidence, not a release.

### Runner resource and time limits (honest declaration)

- GitHub-hosted `ubuntu-24.04` standard runners provide 4 vCPU / 16 GB RAM / ~14 GB SSD workspace. Workflow records actual CPU/RAM/disk in `runner-resources.txt`.
- Scripts detect KVM and otherwise use **TCG software emulation**, clearly labelled in every report. Memory counters come from the guest kernel and do not depend on CPU emulation speed; boot/install timings under TCG are slow and are *not* performance measurements. Run #31 ran with KVM present (`accel=kvm` in all JSON results; `runner-resources.txt`: 4 vCPU, 15,983 MiB RAM, 85 GB free disk, `/dev/kvm` present).
- Job timeout is **420 minutes**. Default timeouts: live smoke 600 s (KVM) / 1500 s (TCG) per firmware mode; installer install 1500 s / 3000 s; installed boot 600 s / 1500 s; greeter sign-in session 180 s / 300 s; performance boot 600 s / 1800 s, probe 480 s / 1800 s per VM. If a real run hits these limits, the failure is recorded as FAILED/NOT TESTED, never as passed, and the timeouts are adjusted from measurements in a follow-up change.
- Disk: the build tree (live-build chroot + binary + ISO + QEMU QCOW2 test disks + sparse 25 GB-class targets) is large; installer test disks are sparse QCOW2 files and are deleted with the runner. The free-space check is part of `runner-resources.txt`.
- **Measured in run #31:** ISO 728,760,320 bytes (695.0 MiB); build metadata written `2026-12-28T16:15:16Z`, ISO generated `2026-12-28T16:19:52Z` (live-build ~4 min 36 s; desktop `cargo build --release` ~3 min 20 s); tests ran until ~16:38 UTC; owner artifact bundle ZIP 721,301,769 bytes including the ISO.

## 3. Reproducing the build outside GitHub Actions

Any authorized Linux x86_64 host (8 GB+ RAM recommended, 30–40 GB free disk, root or `--privileged` container) can run the same entry point:

```bash
docker run --privileged --rm \
  -e CONTAINER_IMAGE="debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c" \
  -e SNAPSHOT_DEBIAN=20261218T000000Z -e SNAPSHOT_SECURITY=20261218T000000Z \
  -e GIT_COMMIT="$(git rev-parse HEAD)" \
  -v "$PWD:/workspace" -w /workspace \
  "debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c" \
  bash scripts/ci-run.sh
```

Partial runs for debugging (inside the same container after deps are installed):

```bash
bash scripts/build-desktop.sh
bash scripts/build-iso.sh
ISO=dist/UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso
FORCE_TCG=1 INSTALLER_MODES=bios PERF_VMS=2048 bash scripts/test-installer.sh
FORCE_TCG=1 PERF_VMS=2048 bash scripts/test-performance.sh
```

### Why the owner's 4 GB Windows laptop does not build the OS

- No WSL/Linux distribution, no Docker, no QEMU, no `live-build`/`debootstrap`/`xorriso` are installed; installing WSL2/Hyper-V/Docker would modify the host OS and requires explicit authorization and a reboot.
- ~4 GB RAM is below the practical minimum for a live-build chroot plus QEMU BIOS/UEFI VMs plus an install to a virtual disk. The owner's laptop is for *download and VirtualBox manual evaluation* only (`docs/VIRTUALBOX_INSTALLATION_GUIDE.md`).
- No host OS modification is performed by any script in this repository.

## 4. Evidence bundle contract

The artifact `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` (`artifacts/bundle/`) contains:

| Path | Meaning |
|---|---|
| `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` | Release ISO (never committed to Git) |
| `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso.sha256` | SHA-256 of the ISO |
| `PACKAGE-MANIFEST.txt`, `package-manifest.txt` | Exact installed package → version → arch → status from the chroot dpkg database |
| `THIRD_PARTY_NOTICES.txt` | Per-package license summary generated from the image |
| `build.log`, `build-metadata.txt` | Full `lb build` log and build inputs (commit, container, snapshot, tool versions, ISO hash/size/time) |
| `toolchain-versions.txt`, `runner-resources.txt` | Build/test tool versions and runner resources |
| `live-image-check.txt` | ISO/squashfs content checks (genuine live image, binaries, configs, executables, packages) |
| `qemu-bios.log`, `qemu-uefi.log`, `qemu-smoke-results.{json,md}` | Live boot smoke serial logs and verdicts |
| `tests/desktop-test-results.json`, `tests/desktop-test-results.md` | Rust unit test counts + static checks |
| `tests/installer-test-results.json`, `tests/INSTALLER_TEST_REPORT.md` | Unattended install + installed boot + greeter sign-in results (BIOS/UEFI) |
| `tests/performance-results.json`, `tests/PERFORMANCE_REPORT.md` | Measured 2 GB / 4 GB idle and per-app memory |
| `ci-status.txt` | `BUILD=`/`TESTS=` and per-stage status |
| `logs/` | Individual stage driver and test logs |
| `SHA256SUMS.txt` | Hashes of all bundle files |

`scripts/collect-evidence.sh` returns non-zero if a required file is missing, so the workflow fails rather than silently shipping an incomplete bundle.

## 5. Release checks before handing the ISO to anyone

1. Workflow run for the exact commit is green: preflight, build, all four test stages, collect-evidence, final gate.
2. `artifacts/ci-status.env` shows `BUILD=PASSED` and every stage `PASSED` (or an explicitly reviewed `NOT_TESTED` that is documented in the reports — never silently treated as passed).
3. Recompute the ISO hash and compare with `.sha256` and `build-metadata.txt`.
4. Confirm `PACKAGE-MANIFEST.txt` contains no firmware/non-free packages and the expected versions.
5. Read `reports/FINAL_TEST_REPORT.md` generated from the bundle; only then copy the ISO, `.sha256`, manifest and notices to an owner-accessible location.

**ISO hash comparisons and package manifest consistency are reported separately.** The SHA-256 proves the bytes you downloaded are the bytes CI built; it says nothing about reproducibility. Package manifest consistency (the same package names/versions as the build inputs) is checked from the dpkg database. No bit-for-bit reproducible-ISO claim is made.

## 6. Known environment caveats for future builds

Run #31 exercised the full pipeline successfully (live-build inside the privileged digest-pinned container, debootstrap from snapshot `20261218T000000Z`, offline Cargo resolution against Debian's packaged crate registry, greetd → cage → labwc `WLR_RENDERER=pixman` handoff under QEMU `std` VGA, GRUB BIOS + UEFI installation inside the chroot, installed-disk boot on OVMF, greeter sign-in via QEMU `sendkey`). Future rebuild notes:

- The pinned snapshot `20261218T000000Z` metadata is past `Valid-Until`; the build config uses `Acquire::Check-Valid-Until=false` for this controlled snapshot. If APT starts failing on expired metadata, add a `Valid-Until` override or re-pin the snapshot as a reviewed change.
- Run #30 failed only at evidence collection because `verify-live-image.sh` wrote its output relative to `config/live-build`; fixed in commit `c2f80d6` (run #31 green). Keep `verify-live-image.sh` output paths repo-root-relative when editing.
- `desktop/Cargo.lock` is generated at build time (71 crates) but not committed; committing it is an open follow-up (`reports/LICENSING_AUDIT_FINAL.md` §7).
- Installed systems keep the live-image `/etc/issue` hint line (cosmetic; the installer engine does not rewrite `/etc/issue`).
