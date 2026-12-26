# UNIFIED OS — Phase 1 Manual Test Guide: Oracle VirtualBox

- **Status:** Documented procedure only. **The manual VirtualBox test has NOT been executed yet**; it must be recorded as **not tested** until the owner runs it and supplies evidence.
- **Applies to:** Phase 1 minimal amd64 live ISO only (Debian 13.8 "trixie" base, no non-free firmware).
- **Phase 1 boot target:** the genuine bootable live image boots to a **multi-user login prompt**. **No graphical desktop is expected or required in Phase 1.**
- **Relationship to CI:** VirtualBox is a supplementary, owner-run manual check on the Windows laptop. It does not replace the QEMU BIOS/UEFI smoke tests and is not a KVM/physical-hardware benchmark.
- **Related:** `docs/ROADMAP.md` (Phase 1), `docs/RAM_BUDGET.md`, `reports/PHASE1_TEST_RESULTS.md` (to be created in P1-06).

## 1. Before you start

1. Use the owner's Windows 11 laptop (~4 GB total RAM). Close memory-heavy applications and do not run another VM at the same time; the guest is allocated 1024 MB, leaving roughly 1–1.5 GB for Windows to run VirtualBox comfortably.
2. Install Oracle VirtualBox 7.x for Windows (amd64) if not already installed. Record the exact VirtualBox version in the result. Extension Pack is **not** required.
3. Free disk space: at least ~2–3 GB for the downloaded artifact zip, extracted files, logs, and screenshots. The VM needs **no virtual hard disk** for this live-boot test.
4. No host OS feature changes are required or authorized by this guide. If VirtualBox reports a virtualization (VT-x/AMD-V) error, stop and record the message; do not disable Windows security features without an explicit owner decision.

## 2. Download and verify the GitHub Actions artifact

1. Open the successful Phase 1 workflow run on GitHub → **Actions** → the run → **Artifacts** section.
2. Download the combined evidence artifact (planned name: `unified-os-phase1-evidence`). GitHub delivers artifacts as a `.zip`; extract it to a local folder, for example:
   `C:\Users\<you>\Downloads\unified-os-phase1-evidence\`
3. Expected contents (the ISO and logs are the evidence the owner should inspect):

   | File (planned stable name) | Purpose |
   |---|---|
   | `unified-os-phase1-amd64.iso` | The genuine bootable live ISO built by live-build. |
   | `unified-os-phase1-amd64.iso.sha256` | SHA-256 checksum of the ISO. |
   | `package-manifest.txt` | Exact installed package names, versions, architectures. |
   | `build.log` | Full live-build log. |
   | `qemu-bios.log` | Full QEMU BIOS (SeaBIOS) serial boot log. |
   | `qemu-uefi.log` | Full QEMU UEFI (OVMF) serial boot log. |
   | `build-metadata.txt` | Container image digest, APT snapshot identifier, build-tool versions, commit SHA, build timestamp, QEMU acceleration used. |
   | `qemu-smoke-results.md` / `.json` | Per-mode pass/fail/skipped status with QEMU command lines. |

   If the CI run failed or was partially skipped, the expected files may be missing or contain failure logs; do not proceed with a missing or failed ISO build.
4. Verify the checksum in PowerShell before booting:

   ```powershell
   Set-Location "$HOME\Downloads\unified-os-phase1-evidence"
   Get-FileHash .\unified-os-phase1-amd64.iso -Algorithm SHA256 | Format-List
   Get-Content .\unified-os-phase1-amd64.iso.sha256
   ```

   The computed hash must match the value in the `.sha256` file (case-insensitive). **Do not boot an ISO whose hash does not match**; report the mismatch.

   Note: GitHub artifacts are zips and are subject to repository artifact retention; download promptly. Workflow logs are also available on the run page.

## 3. VirtualBox settings — BIOS test (recommended first, primary manual test)

Create a new VM in VirtualBox Manager with **exactly these settings** unless a deviation is recorded:

| VirtualBox setting | Value | Why / notes |
|---|---|---|
| Name | `UNIFIED-OS-Phase1-BIOS` | Any name is fine; record it. |
| Type / Version | Linux / **Debian (64-bit)**; if unavailable use **Other Linux (64-bit)** | amd64 guest. Do not choose a 32-bit version. |
| Base Memory | **1024 MB** | Safe with a 4 GB host. Do not exceed **1536 MB**. 1024 MB is enough for a text login prompt with no desktop. |
| Processors | **2** | Matches CI; 1 also works but is slower. |
| Enable EFI | **Unchecked** | BIOS/legacy boot (SeaBIOS-like path). See Section 4 for the optional EFI VM. |
| Chipset | PIIX3 (default) | |
| TPM | Disabled | Not needed. |
| Secure Boot | N/A / disabled | Phase 1 makes no Secure Boot claim. |
| Display controller | **VMSVGA** | Default for Linux guests. |
| Video memory | **16 MB** (or the lowest offered, e.g. 16 MB) | Text console only; no 3D. |
| Enable 3D Acceleration | **Unchecked** | No GPU/desktop test. |
| Storage — optical drive | **Choose the extracted `unified-os-phase1-amd64.iso`** | Attach to the IDE or SATA optical drive; ensure "Live CD/DVD" is checked. |
| Storage — hard disk | **None** | Live image runs from the ISO/overlay in RAM. Add no disk; a virtual disk is not required and must not be used as the boot source. |
| Boot order | **Optical first**, Hard Disk second | Use the VM's System → Boot Order settings (or press F12 at start and choose Optical). |
| Audio | Disabled (or default; not tested) | No sound claim. |
| Network | **NAT** (default adapter), or **Not attached** | Login prompt does not require networking. Do not configure bridged mode or port forwarding. No SSH server is included. |
| USB | Disabled | Not needed for the ISO on an optical drive. |
| Shared folders | **None** | Do not share host folders into the guest. |
| Clipboard / Drag-and-drop | Disabled | Not needed. |
| Serial ports → Port 1 | **Enable Serial Port: checked**; Port Number **COM1**; IRQ **4**; I/O Base **0x3F8**; Port Mode **Raw File**; path e.g. `C:\Users\<you>\Downloads\unified-os-phase1-evidence\virtualbox-serial-bios.log`; **Connect to port: checked** | Captures kernel serial-console output if the ISO boots with `console=ttyS0`. Leave the file path outside the extracted artifact folder if you prefer to keep original artifacts untouched. |

Click **OK** to save, then **Start** the VM.

### 3.1 What to expect / what to do

1. If a "Press any key to boot from CD or DVD..." prompt appears, press Enter/Space.
2. At the boot menu (BIOS/ISOLINUX/syslinux menu from live-build), choose the **default live boot entry**. Do not choose an installer, rescue, or troubleshooting entry.
3. Expect kernel and systemd boot messages on the virtual VGA console (and in the serial log file if configured). Because no desktop is installed, the screen stays in text mode.
4. Wait for a **login prompt** on `tty1` (for example `debian login:`; record the exact prompt text and hostname actually shown) and on the serial console. A serial getty may also be started on `ttyS0`.
5. Log in with the image's documented Debian Live default account. For standard Debian live-config images the default is user **`user`** with password **`live`** (this is a public Debian live-image default, not a personal credential; verify the actual values in the build config/manifest and record them). If the build configures autologin instead, record that a shell prompt appeared without login. Do not change the image; note any difference.
6. Sanity-check that this is a genuine live system, for example:

   ```sh
   cat /etc/os-release          # expect Debian 13 (trixie)
   uname -r                     # expect 6.12.x Debian kernel
   findmnt -no SOURCE,FSTYPE /  # expect overlay / live filesystem, not an installer mode
   systemctl is-system-running  # record actual result (running, degraded, etc.)
   ```

   Do not install anything, do not run an installer, and do not attach/modify host disks.
7. Save a screenshot of the login prompt (VirtualBox: View → Take Screenshot, or Windows Snipping Tool) into your local evidence folder.
8. Shut down the VM (`sudo poweroff` or ACPI shutdown from VirtualBox). Save the serial log file.

## 4. Optional VirtualBox UEFI check

The owner's required manual test is a successful boot to a login prompt; BIOS mode above is sufficient for that. If you also want to check UEFI in VirtualBox:

- Create a second VM `UNIFIED-OS-Phase1-UEFI` with the same settings as Section 3 **except**:
  - **Enable EFI: checked**
  - Secure Boot: no key enrollment / disabled (Phase 1 does not claim Secure Boot)
  - Serial Port 1 raw file: `virtualbox-serial-uefi.log`
- Attach the same verified ISO to the optical drive, boot, and expect the GRUB UEFI menu/entry to load the live system and reach a login prompt.
- Record the result separately as **passed**, **failed**, or **skipped** with reason. A VirtualBox EFI failure does not erase a BIOS pass, but it must be reported; CI QEMU UEFI logs are the primary UEFI evidence in Phase 1.

## 5. Pass / fail criteria (record each separately)

| Criterion | Pass condition |
|---|---|
| Artifact integrity | ISO SHA-256 matches `unified-os-phase1-amd64.iso.sha256`. |
| Genuine live boot | VM boots from the attached ISO (no virtual hard disk as boot source) with no kernel panic loop and no "No bootable medium" error. |
| Login prompt | Text multi-user **login prompt** appears within a reasonable time (record actual time; host-dependent, typically 1–5 minutes under VirtualBox on this laptop). No graphical desktop is expected. |
| Login | Documented live credentials work (or autologin shell appears); `/etc/os-release` identifies Debian 13 trixie. |
| Evidence captured | Screenshot of the login prompt, non-empty serial log (if serial configured), exact prompt text, VM version/settings. |

If any criterion fails, record **failed** with the exact error text/screenshot/log and the step where it failed. If the owner does not run the test, record **not tested** — unexecuted tests are never reported as passed.

## 6. Results to report (for `reports/PHASE1_TEST_RESULTS.md`)

Provide the following so the owner-gate report can record the manual test accurately:

- Date/time and owner initials (no personal credentials).
- Host: Windows version, ~4 GB RAM; VirtualBox version (and whether Extension Pack is present).
- ISO filename and SHA-256 (computed locally) and artifact/workflow run URL.
- VM settings actually used, noting any deviation from Section 3.
- Boot mode: BIOS and/or UEFI.
- Time to login prompt, exact prompt text, login result, `/etc/os-release` line, `uname -r`, filesystem line.
- Screenshot path and serial-log path (or where they are stored).
- Status: **passed / failed / skipped (reason) / not tested**.
- Failure details, if any.

## 7. Troubleshooting

| Symptom | Likely cause / action |
|---|---|
| "FATAL: No bootable medium found!" | ISO not attached, "Live CD/DVD" unchecked, boot order not optical-first, or the boot menu was missed. Re-check Storage and System → Boot Order; press F12 and choose Optical. |
| Kernel panic / immediate reboot loop | Verify ISO checksum; download the artifact again; try the optional EFI VM or a SATA optical controller; capture the log/screenshot and report as failed. |
| Black or blank VGA screen after the boot menu | Wait a few minutes; check the serial log file (if configured). In VM Settings → Display, confirm VMSVGA and 3D unchecked; if the ISO displays on serial only, that is a finding to report (CI serial logs should still show boot). |
| Host is very slow / out of memory | Close other apps; keep guest at 1024 MB and 2 CPUs; do not run QEMU or another VM at the same time. |
| VirtualBox reports VT-x/AMD-V unavailable or a Hyper-V conflict | Record the exact message. The Phase 0 host had firmware virtualization enabled and Hyper-V inactive; enabling/disabling Windows features is a host change that requires explicit owner action. |
| Login prompt rejects `user` / `live` | The build may override the live-config account; check the build config/`package-manifest.txt` and record the actual behavior. Try an empty password only if documented for the built image; do not guess repeatedly. Report as failed if no documented login works. |
| No serial log file content | The ISO may not be passing `console=ttyS0` to the kernel, or the VirtualBox serial raw-file path is not writable/connected. Check the ISO kernel command line and VirtualBox serial settings; report as an artifact/configuration issue. |

## 8. Limitations

- VirtualBox uses emulated hardware and is **not** evidence of physical laptop compatibility, GPU support, Wi-Fi/Bluetooth, audio, suspend, or Secure Boot.
- The first minimal Phase 1 ISO excludes non-free firmware; network devices needing non-free firmware may not work. The login-prompt test does not require networking.
- No VDI hard-disk installation test is part of Phase 1; the ISO must boot as a live image without a hard disk.
- Automated CI cannot run VirtualBox here; this is an owner-run supplementary check with results kept separate from QEMU CI results.
