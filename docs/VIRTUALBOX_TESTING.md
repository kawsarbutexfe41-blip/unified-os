# UNIFIED OS — VirtualBox Testing (superseded)

> **Superseded.** This file previously described the Phase 1 minimal live image (text login prompt only, 1024 MB RAM, 16 MB video, no virtual disk). That scope is obsolete. The current procedure for the Desktop Edition evaluation release is **`docs/VIRTUALBOX_INSTALLATION_GUIDE.md`**.

## Current status

- **VirtualBox manual testing: NOT TESTED.** No VirtualBox run has been executed by the project. Automated evidence is QEMU BIOS/UEFI only (see `reports/FINAL_TEST_REPORT.md`).
- The evaluation release is the full Desktop Edition ISO `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` (live desktop + installer), not a text-only minimal image.

## Current suggested configuration (summary — full details in the guide)

| Setting | Value |
|---|---|
| Type / Version | Linux / Debian (64-bit) |
| Base Memory | 1536 MB (4 GB host; lower-memory test optional; never above 2048 MB on the 4 GB host) |
| Processors | 1 initially |
| Firmware | BIOS VM (EFI unchecked) and optional UEFI VM (EFI checked); Secure Boot disabled |
| Display | VMSVGA, 64 MB video, 3D Acceleration unchecked; software-rendering fallback (`WLR_RENDERER=pixman`, `LIBGL_ALWAYS_SOFTWARE=1`) |
| Storage | ISO on optical drive + new dynamically allocated VDI ≥ 25 GB |
| Network | NAT |
| GPU passthrough / Guest Additions / Shared folders | None / not required / none |
| Serial port | Optional COM1 Raw File to capture `UNIFIED_OS_*` markers |

## What changed from the Phase 1 guide

| Phase 1 (obsolete) | Desktop Evaluation 1.0 |
|---|---|
| 1024 MB RAM, 16 MB video | 1536 MB RAM, 64 MB video (VMSVGA) |
| No virtual disk; live boot only | Virtual disk ≥ 25 GB; live boot → installer → installed boot |
| Text login prompt expected | Graphical greetd greeter → desktop; live credentials `user` / `live` |
| Artifact `unified-os-phase1-amd64.iso` | Artifact `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64` containing `UNIFIED-OS-DESKTOP-EVALUATION-1.0-AMD64.iso` |
| `reports/PHASE1_TEST_RESULTS.md` | `reports/FINAL_TEST_REPORT.md`, `reports/INSTALLER_TEST_REPORT.md`, `reports/PERFORMANCE_REPORT.md` |

The Phase 1 result file `reports/PHASE1_TEST_RESULTS.md` was never created because Phase 1 was folded into the Desktop Edition delivery; no Phase 1 test result is claimed.
