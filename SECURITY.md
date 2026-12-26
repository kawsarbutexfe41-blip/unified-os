# Security Policy

## Reporting a vulnerability

This is a private evaluation project. Report security issues privately to the repository owner through GitHub's private vulnerability reporting / Security Advisories. Do not open a public issue for a vulnerability. Do not include passwords, tokens, or personal data in reports.

## Security model (summary)

- The desktop session runs as an unprivileged user (`user` on the live image, the account created by the installer on an installed system). Root is used only by established system services (systemd, polkitd, NetworkManager/iwd, udisks2, UPower, APT) and narrow first-party helpers.
- The greeter runs as a dedicated unprivileged `greeter` account inside a minimal `cage` compositor; PAM authentication is performed by `greetd`, and the greeter process never sees the password.
- Privileged operations from the desktop use Polkit (`pkexec`) with explicit, scoped actions; no generic root shell helper is installed.
- No SSH server, remote desktop service, or network listener is enabled by default. A serial getty (`ttyS0`) is enabled for automated test markers and local recovery; it requires normal login credentials.
- Package installation uses APT with signed Debian repository metadata; unsigned packages are not installed by default. The Application Center only invokes `apt-get`, `apt-cache` and `dpkg-query` through `pkexec`; it never adds or edits repositories and never disables signature verification.
- Files downloaded from the network are never executed automatically; diagnostics export is redacted, user-reviewed and never uploaded automatically.

## Installer engine guarantees (`horizon-install-engine`)

- Runs only through `pkexec` (or as root in the unattended test path). The account password is read from standard input and passed to `chpasswd` inside the target chroot; it is never placed on a command line, written to the log, or echoed.
- Inputs are validated against whitelists (locales, keyboards, hostname, username, full name, password rules: 8–128 characters, not all digits or all letters, no `:`, not containing the username; reserved names such as `root`, `greeter`, `user` rejected).
- The target must be a whole disk (not a partition, loop, ram, zram, sr, fd, dm, md or nbd device), at least 8 GiB, not read-only, not mounted, not backing the live medium, not in active swap, and without active device-mapper/crypt holders. The engine refuses otherwise.
- Partitioning is automatic GPT only: 2 MiB BIOS boot partition, 512 MiB FAT32 EFI System Partition, ext4 root. Everything on the selected disk is erased only after explicit confirmation (GUI) or the explicit `UNIFIEDAUTO` test trigger.
- The engine log is written to a non-symlinked log path (`--log` refuses symlinks) and copied to `/var/log/horizon-install.log` in the installed system. The live user and live-only packages are removed; root is locked; the new user is created in the `sudo` group.
- The unattended test path (`unified-autoinstall.service`) runs only when a disk labelled `UNIFIEDAUTO` with `autoinstall.conf` is attached. The engine removes the autoinstall unit and script from the installed system.

## Test-only triggers

- `UNIFIEDAUTO` (FAT disk label): triggers an unattended installation to the disk named in `autoinstall.conf` and then powers off. Used only with disposable QEMU QCOW2 disks in CI. Never attach such a disk to a machine with real data.
- `UNIFIEDPERF` (FAT disk label): causes `unified-desktop-marker.service` to run the read-only memory probe `/usr/libexec/unified-perf-probe.sh` after a successful sign-in and print `UNIFIED_PERF_*` lines to the serial console. It does not modify the system.
- Automated installer tests operate only on disposable QEMU QCOW2 virtual disks. The real host disks are never partitioned or formatted by project scripts.

## Secrets and CI

- Never commit tokens, passwords, API keys, private keys, or credentials. Use GitHub Actions' scoped `GITHUB_TOKEN` with least privilege (`permissions: contents: read` by default).
- Never use `pull_request_target` or run privileged build/test jobs for untrusted pull requests/forks. Privileged builds run only on trusted branches (`main`) and manual dispatches.
- Third-party GitHub Actions are pinned by full commit SHA; the build container image is pinned by digest; APT snapshots and package versions are pinned.
- Logs and artifacts must not contain secrets. Report generation redacts sensitive fields. The installer test account password is a fixed throwaway value used only inside disposable VMs and is never a real credential.

If a secret is accidentally committed, revoke it immediately, remove it from history, and notify the owner.

## Hardening roadmap

See `docs/ARCHITECTURE.md` (Section 9) and `reports/SECURITY_AUDIT.md` for controls, open items, and audit results. No security control is claimed verified until it is tested and recorded.
