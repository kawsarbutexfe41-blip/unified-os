# Security Policy

## Reporting a vulnerability

This is a private evaluation project. Report security issues privately to the repository owner through GitHub's private vulnerability reporting / Security Advisories. Do not open a public issue for a vulnerability. Do not include passwords, tokens, or personal data in reports.

## Security model (summary)

- The desktop session runs as an unprivileged user. Root is used only by established system services (systemd, polkitd, NetworkManager/iwd, udisks2, UPower, APT/packagekit) and narrow first-party helpers.
- Privileged operations from the desktop use Polkit (`pkexec`/D-Bus) with explicit, scoped actions; no generic root shell helper is installed.
- No SSH server, remote desktop service, or network listener is enabled by default.
- Package installation uses APT with signed Debian repository metadata; unsigned packages are not installed by default.
- Automated installer tests operate only on disposable QEMU QCOW2 virtual disks. The real host disks are never partitioned or formatted by project scripts.
- Files downloaded from the network are never executed automatically; diagnostics export is user-reviewed and never uploaded automatically.

## Secrets and CI

- Never commit tokens, passwords, API keys, private keys, or credentials. Use GitHub Actions' scoped `GITHUB_TOKEN` with least privilege (`permissions: contents: read` by default).
- Never use `pull_request_target` or run privileged build/test jobs for untrusted pull requests/forks. Privileged builds run only on trusted branches and manual dispatches.
- Third-party GitHub Actions are pinned by full commit SHA.
- Logs and artifacts must not contain secrets. Report generation redacts sensitive fields.

If a secret is accidentally committed, revoke it immediately, remove it from history, and notify the owner.

## Hardening roadmap

See `docs/ARCHITECTURE.md` (Section 9) and `reports/SECURITY_AUDIT.md` for controls, open items, and audit results. No security control is claimed verified until it is tested and recorded.
