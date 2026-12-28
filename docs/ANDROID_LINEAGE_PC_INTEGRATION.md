# Android / LineageOS PC Device-Tree Integration Review

- **Review date:** 2026-12-28
- **Source tree inspected (read-only):** `G:\horizon-main\android_device_pc_x86_64-lineage-24.0` (separate checkout, not part of this repository)
- **Source project:** LineageOS 24.0 (Android 17) PC device tree (`lineage_pc_x86_64`)
- **Source license:** Apache-2.0, Copyright 2026 Mateus Seiboth, with third-party components under their own licenses; full Apache-2.0 text preserved in [`LICENSES/Apache-2.0.txt`](../LICENSES/Apache-2.0.txt)
- **UNIFIED OS license:** GPL-3.0-or-later for original source; adapted material retains its Apache-2.0 attribution in [`THIRD_PARTY_NOTICES`](../THIRD_PARTY_NOTICES)

This document records what exists in the Android device tree, what is suitable for UNIFIED OS Desktop Edition, what was adopted in the first portable batch, and what is deliberately deferred or excluded by licensing and `main contrib` / no-non-free-firmware policy. Nothing was removed or replaced in the existing UNIFIED OS source or documentation.

## 1. What exists in the source tree

The tree contains source, configuration, documentation and tests only (no built ISO, system image, APK or firmware blob). Top-level areas:

| Area | Approx. contents | Role in LineageOS PC |
|---|---|---|
| `BoardConfig.mk`, `device.mk`, product makefiles, `config.fs`, `local_manifest*.xml` | Board/product/manifest definitions | Android build graph, partitions, HAL packages, AOSP project sync list |
| `sepolicy/` | 28 files | Android SELinux policy |
| `rootdir/` | 40 files / ~168 KB | Android `init` actions, fstab/zram, HAL glue, firmware/power/GPU helpers, hardware quirk scripts |
| `kernel/` | 138 files / ~891 KB | Fedora-derived 7.x PC kernel config and fragments (`config.d/`: anon-vma-name, bbr, bore, gmux, hyperv, netshares, wakeup-reasons, zram), 100+ patches, microcode/firmware helpers |
| `initrd/` | 3 files / ~162 KB | `pc-init` initrd (live ISO, install-folder boot, persistence, upgrades) |
| `iso/` | 9 files / ~94 KB | Custom ISO build/remaster/update scripts, GRUB theme, test-disk/VM helpers, Python tests |
| `secureboot/` | 6 files / ~26 KB | Shim/MOK/SBAT signing assets and QEMU Secure Boot tests |
| `waydroid_x86_64/` | 11 files / ~21 KB | Optional Waydroid Android-container target (unbuilt/unpublished upstream) |
| `keyboard/` | 9 files / ~177 KB | systemd `60-keyboard.hwdb` snapshot (LGPL-2.1), custom `61-pc-keyboard.hwdb` additions, Android keymap/IDC files |
| `fonts/` | 2 files / ~204 KB | Comfortaa variable font + SIL OFL 1.1 license |
| `patches/` | 33 files / ~182 KB | AOSP/framework/kernel patches for non-forked projects, Waydroid patch notes |
| `bootlog/` | 39 files / ~2.1 MB | Android boot-log terminal/rendering engine, fonts/assets, tests, screenshots |
| `docs/` | `UPDATES.md` + 6 PNG screenshots | Update/patch package format (signed tar with manifest, rollback/start check) and LineageOS UI screenshots |
| `editions/` | 37 files / ~44 KB | microG/Google editions overlays, preferred-apps app, TalkBack/BackTalk overlays |
| `a11y/`, `addons/`, `browser/`, `terminal/`, `ndk-translation-fixes/`, `ish/`, `usbmodeswitch/`, `xzcat/`, `seccomp_policy/` | Small helper/source directories | Accessibility and add-on fetch scripts, Chromium/BackTalk/eSpeak fetch, Linux container hypervisor glue, ARM translation fixes, Intel ISH placeholder, mode-switch helpers |
| HAL/stack directories: `a11y/`, `audio/`, `bluetooth/`, `camera/`, `codec2/`, `gamepad/`, `gbm_mesa_wrapper/`, `gles/`, `health/`, `lights/`, `modem/`, `power/`, `sensors/`, `touch/`, `vaapi/`, `vulkan/`, `wifi/` | Several hundred files | AOSP/AIDL HAL implementations, Android property/init glue, device-specific quirks, Codec2/VA-API/Vulkan/WWAN/input/camera/sensor configuration |

## 2. What was added to UNIFIED OS (first portable batch)

Only small, portable, license-clean configuration/knowledge was adapted. No Android build files, APKs, kernel patches, firmware or HAL code were imported.

| Added file / change | Origin in Android tree | Why it is safe | Verification |
|---|---|---|---|
| `config/live-build/config/includes.chroot/etc/udev/hwdb.d/61-unified-keyboard.hwdb` | `keyboard/61-pc-keyboard.hwdb` | Single hardware-specific hwdb record for Dell Latitude 7410 Chromebook brightness keys; matches only `GOOGLE`/`Drallion*` DMI strings; Apache-2.0 attributed | Staged and syntax-checked statically; runtime on that laptop **NOT TESTED** |
| Chroot hook compiles hwdb with `systemd-hwdb update` | — (Debian integration) | Ensures staged `/etc/udev/hwdb.d` record is present in `/etc/udev/hwdb.bin` at first boot | Static hook check; compiled at image build |
| `unified-tune.sh`: `vm.page-cluster=0` | `rootdir/init.pc.tuning.rc` | zram has no seek time; reduces read-ahead memory use; guarded by writable sysctl | Static check; runtime effect **NOT TESTED** |
| `unified-tune.sh`: raise `vm.max_map_count` to 1048576 only when lower | `rootdir/init.pc.tuning.rc` | Prevents map-count failures for software with many mappings; only raises, never lowers an existing higher value | Static check; runtime effect **NOT TESTED** |
| `unified-tune.sh`: prefer `deep` (S3) when `/sys/power/mem_sleep` lists it; override with kernel argument `unified.mem_sleep=s2idle` or `=deep` | `rootdir/pc-wakeup.sh` | Avoids s2idle battery drain when firmware offers S3; guarded by writable interface and reversible from boot loader | Static check; suspend/resume on physical hardware **NOT TESTED** |
| `unified-tune.sh`: Surface Go (1/2/3) phantom PS/2 keyboard release | `rootdir/pc-tablet.sh` | Only acts for exact DMI vendor `Microsoft Corporation` and product names `Surface Go`, `Surface Go 2`, `Surface Go 3`; releases the phantom `i8042 KBD port` and leaves it in manual bind mode | Static check; physical Surface Go **NOT TESTED** |
| `config/live-build/config/includes.chroot/usr/share/fonts/truetype/comfortaa/Comfortaa-VariableFont_wght.ttf` + `LICENSES/Comfortaa-OFL.txt` (also `/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt`) | `fonts/` | Unmodified Comfortaa variable font under SIL OFL 1.1; license text and Reserved Font Name notice shipped with it; not set as the default UI font; chroot hook refreshes fontconfig cache | Required in squashfs/static checks; rendering **NOT TESTED** |
| Chroot hook runs `fc-cache -f` when the bundled font exists | — (Debian integration) | Makes the staged font available to fontconfig on first boot | Static hook check |
| `unified-tune.sh`: `kernel.nmi_watchdog=0` and `kernel.sched_schedstats=0` when writable | `rootdir/init.pc.tuning.rc` | Avoids idle wakeups/statistics collection not used by the desktop; guarded writes, never fails boot | Static check; runtime effect **NOT TESTED** |
| `unified-tune.sh`: opt-in TCP BBR via kernel argument `unified.tcp_bbr=1` | `rootdir/init.pc.tuning.rc` | Default congestion control untouched; only applies when requested and `bbr` is available | Static check; runtime effect **NOT TESTED** |
| `docs/ANDROID_LINEAGE_PC_INTEGRATION.md`, `LICENSES/Apache-2.0.txt`, attribution in `THIRD_PARTY_NOTICES` | `LICENSE`, tree inspection | Preserves Apache-2.0 copyright/license notice and records scope, decisions and exclusions | Static preflight checks |
| `docs/COMPATIBILITY_MATRIX.md` section 7 and `docs/TROUBLESHOOTING.md` section 11 | `rootdir/pc-wakeup.sh`, `rootdir/pc-tablet.sh`, `keyboard/61-pc-keyboard.hwdb` | Documents staged quirks and override/recovery paths without claiming hardware support | Documentation only |

Static tests added in `scripts/test-desktop.sh` (and required-file checks in `scripts/ci-preflight.sh`) verify the staged files, hook compilation call, tuning token names and attribution files.

## 3. Evaluated but not adopted in this batch

| Android tree asset | Decision | Reason |
|---|---|---|
| `keyboard/60-keyboard.hwdb` (systemd snapshot, LGPL-2.1) | Not copied | Debian's `systemd` package already ships its own maintained `60-keyboard.hwdb`; duplicating a differently versioned snapshot risks conflicts. Custom additions are layered as `61-unified-keyboard.hwdb`. |
| `keyboard/pc-keymap.c`, `pc-keymap-keys.h`, `Vendor_*.idc` | Not ported | Android `InputReader` keymap/IDC engine does not exist on Debian/Wayland; libinput/labwc handle input differently. Could inspire future per-device udev/libinput rules only after testing. |
| `fonts/Comfortaa-VariableFont_wght.ttf` + OFL | Bundled unmodified (second portable batch) | OFL-1.1 compliant and redistributable; installed as an available font with its license, but not enabled as the default UI font because adopting a new UI font needs design/theme and readability testing first. |
| `iso/` update/remaster/VM helpers | Not ported as-is | Tightly coupled to LineageOS install-folder layout (`system.img`, `pc-init`, signed update tar). UNIFIED OS uses live-build, whole-disk GPT install and APT updates. The update/rollback design is a future roadmap candidate, not a drop-in feature. |
| `rootdir/pc-wakeup.sh` full wakeup blacklist and PM trace | Only sleep-mode preference ported | Blanket disabling of I2C/IIO/USB/PCI wakeup and RTC `pm_trace` are Android-specific power/debug flows that need real hardware validation before enabling on a general Debian desktop. |
| `rootdir/init.pc.rc`, `init.pc.tuning.rc` remaining entries (TCP BBR opt-in, NMI watchdog, schedstats, autogroup) | Not ported | Linux sysctl/Android property semantics differ; optional/advanced tuning needs measured evidence and a user-facing control, not silent default changes. |
| `docs/UPDATES.md` update/patch protocol | Reference only | Useful design reference for future signed offline updates; not compatible with current APT Application Center. |
| `docs/screenshots/*.png` | Not bundled | Depict LineageOS UI, not UNIFIED OS; including them would misrepresent the product. |
| `bootlog/` | Concept already covered | UNIFIED OS uses serial boot/desktop/session markers plus Diagnostics Center (redacted bundle); Android boot-log renderer is not portable. |

## 4. Deferred / owner-gated work

These need an explicit design decision, new dependencies, and real test evidence before any code enters the default image:

| Area | Why deferred | Gate before adoption |
|---|---|---|
| Kernel patches/config (`kernel/`) | Android/Fedora kernel fork vs Debian `linux-image-amd64`; out-of-tree patches (BORE, Wakeup Reasons, Surface, etc.) change kernel support and rebuild policy; no kernel compilation on owner laptop | Dedicated kernel profile decision, Debian-compatible patch series, reproducible kernel build in CI, boot/hardware test matrix |
| Early microcode / firmware downloaders (`rootdir/pc-*-firmware.sh`) | Many fetch non-redistributable vendor blobs at runtime (Apple FaceTime HD, Broadcom, Intel ISH, touch firmware) and conflict with `main contrib` + no-non-free-firmware policy | Separate optional firmware profile with per-package license audit, user consent flow, pinned hashes and notices |
| Secure Boot shim/MOK/SBAT (`secureboot/`) | UNIFIED OS currently ships with Secure Boot disabled and makes no Secure Boot claim; MOK enrollment and signed kernel/module chain are untested | Dedicated Secure Boot design + signed-image test in QEMU/OVMF with keys and on physical UEFI |
| Waydroid (`waydroid_x86_64/`, `patches/waydroid/`) | Optional upstream target unbuilt/unpublished; requires binder-capable kernel, Android images not bundled; current Compatibility Center honestly reports unavailable | Binder module/support proof, explicit user-installed Waydroid flow, no bundled Android images/GApps, memory/lifecycle tests |
| Linux container terminal / Wayland app bridging (`terminal/`) | Android `pc-containerd`/`PcWayland` root service and Android shell integration do not exist in Debian/labwc; UNIFIED OS Terminal is intentionally a built-in non-PTY console | Only if owner wants a container app feature; needs security isolation, polkit/root service design and tests |
| Editions/add-ons/APKs (`editions/`, `a11y/`, `browser/`, `addons/`) | Android-only overlays and builder-fetched APKs (Chromium, BackTalk/eSpeak, Google/microG variants); not Debian packages and not verifiable in this tree | Avoid direct inclusion; if ever needed, use Debian-maintained equivalents via APT and explicit user action |
| ARM translation / ISH / HAL directories (`ndk-translation-fixes/`, `ish/`, `modem/`, `camera/`, `codec2/`, `audio/`, `power/`, etc.) | Android binder/AIDL HALs, proprietary/third-party translation libs (Houdini) and device firmware placeholders; no Debian equivalent | Out of scope for Desktop Edition evaluation; revisit only with a concrete Android-runtime product decision |

## 5. Policy-excluded material (do not import as-is)

- Google Play services / Google apps / Google-signed snapshots and microG edition packaging (Android-only, proprietary Google pieces cannot be redistributed).
- Chromium "Android Desktop" snapshot fetch/signing, BackTalk/eSpeak APK fetch flows, CapivaRDP signed APK.
- ARM translation: Intel Houdini and libndk_translation local vendor blobs.
- Non-redistributable firmware: Apple FaceTime HD camera files, Broadcom/other Wi-Fi/Bluetooth firmware, Intel ISH firmware, touch controller firmware, `non-free-firmware` packages.
- Android/AOSP build files, SELinux policy, HAL implementations and kernel patch series that cannot be exercised by the Debian live-build/CI pipeline.
- Any secret, signing key, MOK private key or owner-signed APK.

## 6. Attribution and licensing

The adapted keyboard record, tuning/quirk ideas and documentation are derived from the LineageOS for PC device tree, Copyright 2026 Mateus Seiboth, licensed under the Apache License, Version 2.0. The full license text is in [`LICENSES/Apache-2.0.txt`](../LICENSES/Apache-2.0.txt); the index entry is in [`THIRD_PARTY_NOTICES`](../THIRD_PARTY_NOTICES). Apache-2.0 is compatible with the project's GPL-3.0-or-later first-party license; the Apache-2.0 notice and attribution are retained.

The Comfortaa variable font is copied unmodified under the SIL Open Font License 1.1 (`Copyright 2011 The Comfortaa Project Authors`, Reserved Font Name "Comfortaa"). The full OFL text is in [`LICENSES/Comfortaa-OFL.txt`](../LICENSES/Comfortaa-OFL.txt) and on the image at `/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt`; the font is installed at `/usr/share/fonts/truetype/comfortaa/Comfortaa-VariableFont_wght.ttf` and is not used as the default UI font. The Android systemd hwdb snapshot (`60-keyboard.hwdb`, LGPL-2.1) and Android-only components were not copied in this batch.
