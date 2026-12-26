# UNIFIED OS — Security Audit (Desktop Evaluation 1.0, amd64)

- **Audit date:** 2026-12-26
- **Scope:** repository source, build/test scripts, CI workflows, live image configuration, installer engine, desktop applications, test triggers.
- **Audit type:** **static source and configuration review only.** No dynamic security test (penetration test, runtime privilege check, fuzzing, network scan) has been executed because no ISO has been built. Dynamic verification is **NOT TESTED**.
- **Overall verdict:** no unresolved high-severity finding identified in static review; one defense-in-depth hardening applied during the audit (package-name validation in Application Center). Runtime verification remains open until CI and manual testing run.

Status labels: **PASSED** (verified statically in this audit), **FAILED**, **SKIPPED**, **NOT TESTED**.

## 1. Controls reviewed

| # | Control | Evidence | Static result | Dynamic result |
|---|---|---|---|---|
| 1 | Desktop session runs as unprivileged user | Live user `user` (live-config default, `sudo` group); installed system creates a non-root user; greetd greeter runs as dedicated `greeter` account; root locked by engine (`passwd -l root` in chroot) | PASSED | NOT TESTED |
| 2 | Privileged operations via Polkit only | `pkexec` used by `horizon-installer`, `horizon-appcenter`, `horizon-compat`, `horizon-perf-set`; `lxpolkit` agent in labwc autostart; no setuid first-party helper, no generic root shell helper | PASSED | NOT TESTED |
| 3 | Installer password handling | Password read from stdin (`IFS= read -r PASSWORD`), piped to `chpasswd` inside chroot, `unset PASSWORD` afterwards; never on argv, never logged; UI clears password fields after handoff; static check asserts wrapper never echoes it | PASSED | NOT TESTED |
| 4 | Installer input validation | Whitelisted locales/keyboards; hostname/username/fullname validation; reserved usernames rejected; password 8–128 chars, not all digits/letters, no `:`, not containing username; `--log` refuses symlinks | PASSED | NOT TESTED |
| 5 | Installer target safety | Refuses loop/ram/zram/sr/fd/dm/md/nbd devices, partitions, read-only, <8 GiB, mounted targets, live-medium backing disk, active swap, dm/crypt holders; requires explicit confirmation in GUI | PASSED | NOT TESTED |
| 6 | Installer removes live/test artifacts | Purges `live-boot`, `live-boot-initramfs-tools`, `live-config`, `live-config-systemd`; removes `/etc/live`, `/var/lib/live`, `/lib/live`, live user/home, autoinstall unit and script; asserts removal | PASSED | NOT TESTED |
| 7 | Application Center APT hardening | Only `/usr/bin/apt-get`, `apt-cache`, `dpkg-query` invoked via `pkexec`; no `--allow-unauthenticated`, no repository editing, no shell interpolation (argv vector); `DEBIAN_FRONTEND=noninteractive`; **package names validated** (`valid_pkg_name`: must start alphanumeric, only `[a-z0-9+.-]`, ≤128 chars) before install/purge | PASSED (hardening added during audit) | NOT TESTED |
| 8 | Compatibility Center honesty | Wine install uses hardcoded package names (`wine64`, `wine`) via `pkexec apt-get`; Waydroid only reported when binder devices exist and never auto-started; no fake Android; no macOS claim | PASSED | NOT TESTED |
| 9 | Browser URL validation | `normalize_url` accepts only `http://`/`https://` (or bare host → `https://`), rejects spaces, `javascript:`, `data:`, `file:`, `localhost`, shell metacharacters; unit tests present | PASSED (unit tests NOT TESTED until CI) | NOT TESTED |
| 10 | Diagnostics redaction and no auto-upload | `diag.rs` redacts sensitive key/value lines, home paths, IPv4, MAC, email tokens; bundle export is user-reviewed; no network upload code | PASSED | NOT TESTED |
| 11 | Terminal app not a root shell | Built-in non-interactive command console running `/bin/sh` as the session user; no setuid; no PTY | PASSED | NOT TESTED |
| 12 | No network listeners by default | No SSH server, no remote desktop, no VNC; only local Unix sockets (shell IPC in `$XDG_RUNTIME_DIR`, QEMU monitor only in tests) | PASSED | NOT TESTED |
| 13 | Serial getty | `serial-getty@ttyS0` enabled for test markers and recovery; requires normal login credentials; no autologin | PASSED | NOT TESTED |
| 14 | Test-only triggers | `UNIFIEDAUTO` runs unattended install then powers off; `UNIFIEDPERF` runs read-only memory probe; both require attaching a disk with the specific label; documented in `SECURITY.md` | PASSED | NOT TESTED |
| 15 | Package policy | `main contrib` only; no non-free/non-free-firmware; no firmware packages; manifest generator fails build if forbidden firmware package present | PASSED | NOT TESTED |
| 16 | Signed package metadata | APT uses Debian signed repositories; snapshot pinned; no unsigned repo added; Secure Boot not claimed | PASSED | NOT TESTED |
| 17 | CI least privilege | Both workflows `permissions: contents: read`; `persist-credentials: false`; no `secrets.` usage; no write token | PASSED | NOT TESTED |
| 18 | CI trusted events only | `build-iso.yml` triggers only on `push` to `main` and `workflow_dispatch`; no `pull_request_target`; `ci.yml` runs unprivileged on PRs | PASSED | NOT TESTED |
| 19 | Third-party Actions pinned by SHA | `actions/checkout`, `actions/upload-artifact`, `actions/download-artifact` pinned to full commit SHAs; preflight rejects unpinned `uses:` | PASSED | NOT TESTED |
| 20 | Build container pinned | `debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c`; APT snapshot `20261121T225354Z` | PASSED | NOT TESTED |
| 21 | No secrets in repository | Preflight scans tracked text files for token/private-key patterns; manual grep of working tree found only the preflight pattern itself; no credentials requested or stored | PASSED | NOT TESTED |
| 22 | Generated images not tracked | `.gitignore` excludes `dist/*`, `*.iso`, `*.img`, `*.qcow2`, `*.vdi`, `artifacts/`, `target/`; preflight rejects tracked images | PASSED | NOT TESTED |
| 23 | Installer tests use disposable disks only | `scripts/test-installer.sh` creates QCOW2 files under `artifacts/installer-work/`; never touches host disks; engine refuses mounted/live disks | PASSED (static) | NOT TESTED |
| 24 | Privileged container scope | `docker run --privileged` only in `build-iso.yml` `build` job on trusted events; preflight job unprivileged; container digest-pinned | PASSED | NOT TESTED |

## 2. Findings and dispositions

| ID | Severity | Finding | Disposition |
|---|---|---|---|
| F-01 | Low (defense in depth) | Application Center passed package names from `apt-cache`/`dpkg-query` output directly to `apt-get`; a name beginning with `-` could be parsed as an option. Names are not attacker-controlled in normal use (they come from APT output), but validation was missing. | **Fixed** during audit: `valid_pkg_name` added and enforced for install and purge; `DEBIAN_FRONTEND=noninteractive` set. |
| F-02 | Low | `THIRD_PARTY_NOTICES` still described Calamares as the installer backend and listed "ALSA/CoreAudio". | **Fixed** during audit: notices updated to the custom Horizon Installer and PipeWire/ALSA. |
| F-03 | Informational | `unified-autoinstall.service` runs on any boot where a disk labelled `UNIFIEDAUTO` is attached, including an installed system if such a disk is attached later. | Accepted for evaluation release; documented in `SECURITY.md`; the service is removed from installed systems by the engine; trigger requires physical/VM disk attachment. |
| F-04 | Informational | Serial getty enabled on `ttyS0` by default. | Accepted: needed for automated markers and recovery; requires login; no autologin. |
| F-05 | Informational | `docker run --privileged` is required for live-build mount/chroot operations. | Accepted: restricted to trusted `main` pushes and manual dispatch; container digest-pinned; no PR path. |
| F-06 | Open (not verified) | Runtime behavior of greetd/cage/labwc, polkit prompts, installer engine, and file permissions inside the built image. | **NOT TESTED** — requires CI build and QEMU runs; tracked in `reports/FINAL_TEST_REPORT.md`. |
| F-07 | Open (not verified) | No dynamic vulnerability scan, package CVE scan, or penetration test has been run. | **NOT TESTED** — out of scope for static authoring; recommend `debsecan`/`trivy` on the built manifest in a follow-up. |

No high or critical severity finding was identified in static review. This is not a guarantee of security; it is a record of what was checked and what was not.

## 3. Security-relevant limitations (by design, documented)

- No Secure Boot verification; no disk encryption; no firewall UI; no automatic security updates daemon beyond `unattended-upgrades` if present (not included in the package list).
- No non-free firmware; no sandboxing (Flatpak/bubblewrap) for first-party apps; apps run with full user privileges.
- Terminal app is not a PTY; it runs commands as the session user only.
- Diagnostics redaction is best-effort pattern matching, not a guarantee; the user reviews the bundle before sharing.
- Test account password in `scripts/test-installer.sh` is a fixed throwaway value for disposable VMs only.

## 4. Verification required before release

1. CI preflight (`scripts/ci-preflight.sh`) passes on the committed tree (includes secret-pattern, `pull_request_target`, SHA-pin and image-tracking checks).
2. CI build runs inside the digest-pinned container on a trusted event only.
3. QEMU and installer tests confirm the runtime claims above (unprivileged session, polkit prompts, installer refusals, installed-system cleanup).
4. Re-run this audit against the built `PACKAGE-MANIFEST.txt` (package versions, CVEs) and record results in `reports/FINAL_TEST_REPORT.md`.
