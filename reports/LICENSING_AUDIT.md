# UNIFIED OS — Licensing Audit

- **Status:** Phase 0 preliminary audit based on Debian package copyright metadata and upstream project information; reconciled with owner decisions of 2026-12-26. **Not legal advice.** Owner approved **GPL-3.0-or-later** for original first-party source, with third-party licenses preserved and `THIRD_PARTY_NOTICES` maintained; **non-free firmware is excluded from the first minimal Phase 1 ISO**.
- **Audit date:** 2026-12-26.
- **Scope:** License families and distribution obligations for the approved stack, firmware, compatibility layers, fonts/icons, and project branding. This is a risk audit, not a legal opinion or a complete per-file license scan.
- **Rule:** Qualified legal review is required before public distribution of an ISO or shipped product, especially for firmware, Waydroid/Android images, branding, and source-offer mechanics.

## 1. Executive summary

1. The approved stack is a mix of permissive, weak-copyleft, and strong-copyleft licenses. Most desktop components are permissively licensed (MIT/Expat, BSD, Apache-2.0) or LGPL; **labwc, greetd, live-build, Waydroid, Linux kernel components, and some utilities are GPL-licensed (GPL-2, GPL-3, or GPL-2+)**. Distributing an ISO with these binaries triggers source-availability and notice obligations.
2. **Project license — owner-approved: GPL-3.0-or-later** for original first-party source code (subject to qualified legal review before public release). **Third-party licenses are unchanged**, all notices are preserved, and a `THIRD_PARTY_NOTICES` file is created in P1-01 and maintained from the actual installed package set. GPL-3.0-or-later is compatible with linking/integrating the GPL-3 greetd IPC crate and matches the GPL-3-or-later license of live-build/Waydroid tooling.
3. **non-free-firmware is excluded from the first minimal Phase 1 ISO by owner decision.** Packages such as `firmware-iwlwifi`, `firmware-realtek`, `firmware-amd-graphics`, `firmware-intel-graphics`, Intel/AMD microcode are not open source and may be redistributable under their own terms requiring individual license review, unmodified redistribution where required, and license texts. They become a future **optional profile/package set only after per-package license audit**; the Phase 1 ISO is built from `main` + `contrib` only. Do not describe any later ISO as "100% free/open-source" unless verified for its actual contents.
4. **Waydroid adds the most licensing uncertainty:** the Waydroid tool is GPL-3+, but its Android 13/LineageOS-based system images and any GApps/vendor blobs are separate works with their own terms. Default plan: do not bundle Waydroid images in the ISO; download/install only on explicit user action in an installed system. Any bundling requires a separate review.
5. **Wine/winetricks do not grant rights to Microsoft software.** Wine is LGPL-2.1+; Microsoft redistributables, fonts, runtimes and Windows assets must not be bundled. `winetricks` downloads, if any, must be user-initiated and license-compliant. No Windows VM is shipped.
6. **Branding needs work:** Debian, Linux, Rust, GNOME/GTK, Waydroid, Wine, Android and Windows names/logos are not free for unrestricted use. Use factual "based on Debian 13" statements, avoid logos/endorsement claims, and clear the product name/domain before release.
7. **Fonts/icons carry attribution and copyleft/share-alike obligations.** Prefer original or permissively licensed assets; include notices; do not modify OFL fonts with Reserved Font Names improperly; do not assume "system package" means "no notice required."

## 2. Method and evidence

- **Package copyright files:** Debian source package `copyright` files under `https://metadata.ftp-master.debian.org/changelogs/` for the exact versions in trixie/trixie-backports at audit time. These files list upstream copyright and license stanzas; this report summarizes the main license families and does not replace a full machine-readable scan.
- **Kernel configs:** `sources.debian.org` Debian 6.12.117-1 arch configs, used for binder/module context only.
- **Upstream docs:** Debian Live manual; labwc config docs; Waydroid README/docs; Wine 10.0 release notes.
- **Package contents:** inspected the `waydroid` `.deb` systemd unit and helper files to understand what starts and what is downloaded versus bundled.
- **Not done:** no complete `REUSE`/SPDX scan, no source archive verification, no legal review, no Android image license audit, no trademark search.

## 3. License inventory (key components)

License strings below are as observed in Debian copyright metadata at audit time; "or later"/"only" details must be confirmed from the full copyright file for any release distribution.

| Component (package/version) | Observed license family | Key distribution implications |
|---|---|---|
| Debian base (`trixie`) | Mixed DFSG licenses across packages; Debian archive includes `main` (DFSG-free), `contrib`, `non-free-firmware`, `non-free` | Each package retains its own license. Include copyright notices; provide source for GPL/LGPL components. |
| Linux kernel (`linux 6.12.117-1` Debian source) | Predominantly GPL-2 (plus BSD-2-clause, LGPL-2.1, permissive variants) | Kernel binaries are GPL-2; distribute source or compliant offer; preserve notices; kernel module signing and loaded firmware may have separate terms. |
| `live-build 1:20250505+deb13u1` | GPL-3+ | Build tool; not necessarily shipped in the runtime ISO. Modifications to live-build scripts carry GPL-3+ obligations if redistributed. |
| `debootstrap 1.0.141` | Expat (MIT) | Permissive; build tool. |
| `labwc 0.8.3-1` | Debian copyright lists Expat, GPL-2, and MIT-like licenses across files | Shipping the compositor triggers GPL source/notice obligations; rely on the full Debian copyright file and include the corresponding source reference. |
| `wlroots 0.18.2-3` (`libwlroots-0.18`) | Expat/MIT, GPL-2+ (LGPL-2.1+ also listed) | Per-file licenses apply; include notices and source references. |
| `wayland 1.23.1-3` | X11/MIT-style permissive | Include license text/notices. |
| `greetd 0.10.3-4` / `librust-greetd-ipc-dev 0.10.3-1` | GPL-3 (per Debian copyright) | Linking the IPC crate into our greeter requires GPL-3-compatible licensing; GPL-3.0-or-later recommended. |
| `gtk4 4.18.6+ds-2` | LGPL-2+, LGPL-2.1+, plus permissive components; some GPL-3+ test/demo/components listed | Dynamic linking is intended. Provide LGPL notices and library source; allow relinking; do not statically link proprietary code. |
| `gtk4-layer-shell 1.0.4-2` | Expat/MIT | Include notices; permissive and GPL-compatible. |
| GTK4 Rust bindings/crates (e.g., `gtk4 0.9.6`, `gtk4-layer-shell 0.4.0`, `zbus 5.3.0`, `tokio 1.43.1`, `serde 1.0.217`, `clap 4.5.23`) | Crates commonly MIT/Apache-2.0; Debian copyright files must be checked per crate | Generate a Rust third-party notice/SBOM in Phase 1/2; Apache-2.0 NOTICE obligations may apply; verify GPL compatibility. |
| `systemd 257.13-1~deb13u1` | LGPL-2.1+ (plus GPL-2+ and permissive components) | Include notices/source references; LGPL compliance for libraries. |
| `NetworkManager 1.52.1-1` | GPL-2+, LGPL-2.1+, GFDL documentation | GPL/LGPL obligations; docs under GFDL if redistributed. |
| `iwd 3.8-2` | Expat/BSD-2-clause plus GPL-2+/LGPL-2.1+ components listed | Include notices; confirm per-file terms if modified. |
| `pipewire 1.4.2-1` / `wireplumber 0.5.8-2` | PipeWire: Expat/MIT plus LGPL/GPL components; WirePlumber: MIT | Include notices/source references where GPL/LGPL applies. |
| `bluez 5.82-1.1` | GPL-2+, LGPL-2.1+, Apache-2.0/BSD components | Include notices/source references. |
| Polkit (`pkexec`/`polkitd 126-2`, Debian source `policykit-1`) | Expat and LGPL-2.0+ (per Debian copyright) | Include notices/source references for LGPL components. |
| `upower 1.90.9-1` | GPL-2+ (GFDL docs) | Include notices/source. |
| `power-profiles-daemon 0.30-1.1` | GPL-2+/GPL-3 (per Debian copyright) | Include notices/source. |
| `tlp 1.8.0-1` | GPL-2+ / MIT | Include notices/source. |
| `udisks2 2.10.1-12.1+deb13u2` | GPL-2+ / LGPL-2+ | Include notices/source. |
| `accountsservice 23.13.9-7` | GPL-2+/GPL-3+ | Include notices/source. |
| `gnome-keyring 48.0-1` | LGPL/BSD/GPL/MPL/custom combinations | Include notices; custom license needs review if shipped. |
| `mesa 25.0.7-2+deb13u1` | MIT/BSD/Apache-2.0 plus other permissive licenses (varies by component) | Include notices; some components may carry differing terms. |
| `wine 10.0~repack-6` | LGPL-2.1+ (plus Expat, Unicode, FSFAP, public-domain components) | Dynamic linking/notices/source for LGPL; no Microsoft assets; wine prefixes are user data. |
| `winetricks 20250102-1` (contrib) | Not individually confirmed in Phase 0; winetricks is generally GPL-2+ — verify package copyright | GPL obligations if shipped; downloaded third-party installers have separate Microsoft/other terms. |
| `waydroid 1.6.3+ds-3~bpo13+1` | GPL-3+ (CC0-1.0 components) | Source/notice obligations; integration helper is separate. Images are separate and not covered by this Debian copyright. |
| `python3-gbinder 1.3.1+ds-2~bpo13+1` | Not individually confirmed in Phase 0; verify package copyright | Include notices in waydroid profile. |
| `qemu 1:10.0.13+ds-0+deb13u1` / OVMF / `qemu-efi-aarch64` | QEMU: GPL-2+ (not shipped as product component in Phase 1); edk2/OVMF: BSD-2-Clause-Patent and other permissive terms per file | Build/test only; do not redistribute as part of ISO. |
| `shim-signed 1.51~1+deb13u1+16.1-2~deb13u1` | BSD-2-Clause (signed shim binary) | Required for Secure Boot path; redistributable under its license; verify signed binary redistribution terms and notices. |
| `grub-efi-amd64-signed 1+2.12+9+deb13u4` | GPL-2/GPL-2+ (signature wrapper/source notices) | Include notices/source; signed binary is distributed with GRUB source obligations. |
| `fonts-inter 4.1+ds-1` | OFL-1.1 (plus Apache-2.0/GPL-2+ for some Debian source components) | OFL notice; Reserved Font Names may restrict modified versions; include license. |
| `fonts-noto-core 20201225-2` | OFL-1.1 (plus GPL-3+ for some tooling) | Include notices; verify per-font metadata for reserved names. |
| `fonts-cantarell 0.303.1-4` | OFL-1.1 (CC0-1.0 components) | Include notices; OFL terms. |
| `fonts-jetbrains-mono 2.304+ds-5` | Debian copyright lists Apache-2.0 and GPL-3+; verify upstream font license (often OFL-1.1) | Treat as "verify before shipping"; include actual license texts, do not relicense. |
| `adwaita-icon-theme 48.1-1` | CC-BY-SA-3.0/4.0 and LGPL-3/GFDL/GPL combinations (per-file) | Attribution and share-alike for CC-BY-SA icons; LGPL notice for LGPL parts. Prefer unmodified theme with notices, or original icons. |
| `hicolor-icon-theme 0.18-2` | GPL-2+ | Include notices/source reference. |
| `README`/brand names | Debian, Linux, Rust, GNOME/GTK, Waydroid, Wine, Android, Windows | Trademark/identity rules apply; no endorsement; logos require care. |

**Note:** Debian copyright files often list every license found in a source package, including test data or optional components not installed. The final notice file must be generated from the actual installed package set, not this summary table.

## 4. Distribution obligations and implementation plan

### 4.1 Source code and notices (GPL/LGPL)

For any distributed ISO or installed image:

- Maintain **`THIRD_PARTY_NOTICES`** in the repository (owner requirement) generated from the actual installed package set: each installed package's name/version, license family, `/usr/share/doc/<package>/copyright` reference, and required license texts/attribution. Debian already places the copyright files on the image; the notices file adds a clear index and records dependency/firmware license status. Update it whenever the package set changes; do not claim it replaces a full legal review.
- Provide **corresponding source** for GPL/LGPL binaries and any modifications, or a GPL-compliant written offer/network source location. GPLv3 components (greetd, live-build if shipped, Waydroid, etc.) have additional requirements; do not rely on "Debian hosts source somewhere" without a documented source-offer mechanism.
- Record **exact source versions** and build recipes/patches. Debian source packages can be mirrored; our original packages need source published (for example in the same GitHub repo plus source `.deb`/source tarball).
- For LGPL libraries (GTK, systemd libraries, Wine libraries), use dynamic linking and do not prevent replacement/relinking; provide the license text and library source.
- Do not strip copyright/license files from `/usr/share/doc`; do not add "all rights reserved" claims over third-party components.
- Build an **SBOM** (SPDX or CycloneDX) and a source manifest per image. Phase 1 can start with a package manifest; full SBOM/license automation is a Phase 3/4 hardening task.

### 4.2 Firmware and microcode (excluded from first minimal Phase 1 ISO)

- **Owner decision (2026-12-26):** the first minimal Phase 1 ISO must **not** enable `non-free-firmware` and must not install non-free firmware packages. Phase 1 uses `main` + `contrib` only; record the actual package list/manifest and confirm no firmware package is present.
- Phase 1 does not claim hardware support for devices that require non-free firmware (Wi-Fi, some GPUs/Bluetooth, etc.).
- Future firmware inclusion is an **optional profile/package set** requiring per-package audit before redistribution: enable `non-free-firmware` only for named packages, verify each package's `copyright`, keep firmware unmodified where required, include all license texts/notices, and do not represent firmware as open source or DFSG-free.
- `intel-microcode` and `amd64-microcode` have vendor-specific terms and updating conditions; if ever included, provide notices, only for matching CPUs, and record the audit.
- Any future firmware profile keeps firmware optional and documented; do not silently add firmware to the minimal image or claim hardware support without the audit and evidence.
- Wi-Fi regulatory information: some firmware/drivers rely on regulatory databases (`wireless-regdb` component/terms to verify before any future inclusion).

### 4.3 Waydroid and Android images

- **Waydroid tool** is GPL-3+; if we bundle or modify the package, provide source and notices.
- **System images**: upstream Waydroid uses an Android 13 / LineageOS-based image. These images contain many Apache-2.0, BSD, GPL and other components, possibly vendor/proprietary pieces depending on image variant. GPL obligations attach to Linux kernel and other GPL components inside the image. Do not download or redistribute images without an image-level license review.
- **Default product plan:** do not bundle images. On an installed system, the user explicitly triggers image installation; show the source/terms; no silent background download. A network download to the user's machine is not "distribution" by us in the same way as bundling, but the helper must still be transparent and comply with upstream terms.
- **GApps/GMS:** never bundle Google Mobile Services or Play Store. If users install GApps themselves, that is outside the product; document that GMS is not provided and may be subject to Google terms.
- **Trademarks:** "Android" is a Google trademark. Describe factually: "Waydroid compatibility (Android 13-based image)" without Google branding or logos; do not imply Google certification or endorsement.

### 4.4 Wine, winetricks, and Microsoft assets

- Wine is LGPL-2.1+; include notices/source for Wine binaries and any modifications. Wine prefixes created by users are user data.
- Do not bundle Microsoft Windows fonts, .NET Framework installers, Visual C++ redistributables, DirectX redistributables or any Windows ISO/assets. `winetricks` may offer to download third-party installers; it must be explicit user action, with upstream license/terms shown or linked. Prefer avoiding automatic winetricks execution in product flows.
- 32-bit Wine requires i386 multiarch packages; their licenses are a mix (Wine LGPL plus i386 libs GPL/LGPL). Include notices for all installed packages.
- Marketing: state "runs some Windows applications via Wine" factually; do not use Microsoft/Windows logos or imply Microsoft support.

### 4.5 Fonts, icons, wallpapers, sounds

- Keep OFL fonts unmodified or comply with Reserved Font Name rules; include the OFL text and copyright notices. Do not rename/modify a font while retaining a reserved name.
- For `adwaita-icon-theme`, either ship it unmodified with its notices or create original icons; modifications to CC-BY-SA icons may require share-alike licensing of the derivative icons. Mixing CC-BY-SA icons into a proprietary asset bundle requires review.
- Use original artwork or assets with documented provenance and a license suitable for redistribution. Record source URL, author, license and retrieval date in `docs/ASSET_PROVENANCE.md` (to be created in Phase 2 when assets are added). Do not ship random internet images.
- Sound themes/notification sounds: original or CC0/license-cleared; include provenance.

### 4.6 Trademarks and naming

| Mark | Owner/project (generally) | Practical rule |
|---|---|---|
| Debian | Debian Project / Software in the Public Interest | Do not name the product "Debian"; do not use Debian logos without permission; "based on Debian 13 (trixie)" is factual. Follow Debian trademark policy: `https://www.debian.org/trademark` (verify current policy before release). |
| Linux | Linus Torvalds | "Linux kernel" / "based on Linux 6.12" factually; do not make "Linux" the leading product name; no penguin/logo use without care. |
| GTK / GNOME | GNOME Foundation | GTK is a toolkit; GNOME is a project/community. Do not imply GNOME endorsement for a custom shell; avoid GNOME logos. |
| Rust | Rust Foundation | Rust is a programming language; avoid using the Rust logo without permission; factual "written in Rust" is fine. |
| Waydroid | Waydroid project | Factual compatibility/credits; do not present as official Waydroid product or use logos without permission. |
| Wine | WineHQ / Wine project | Factual compatibility references; no Wine logo without permission. |
| Android | Google LLC | Factual "Android app compatibility via Waydroid"; no Android robot/logo or Google Play badges; no implication of Google certification. |
| Windows | Microsoft Corporation | Factual "Wine compatibility for some Windows applications"; no Windows logos or Microsoft endorsement claims. |
| "UNIFIED OS" / "Horizon" | Not cleared | Perform trademark/company-name/domain search before public branding; choose unique product name and reverse-DNS D-Bus namespace. |

### 4.7 Build/test tools and CI

- QEMU, OVMF, live-build, debootstrap, xorriso, squashfs-tools are build/test tools generally not shipped in the ISO; their licenses (GPL-2+ etc.) still apply to any redistribution of those tool binaries or modifications. GitHub Actions marketplace actions must be pinned to full SHAs and their licenses reviewed if we redistribute workflows.
- GitHub-hosted runner images and third-party Actions are not part of the product image; do not copy their files into the product.

## 5. Project license (owner-approved)

**Owner-approved (2026-12-26):** license original UNIFIED OS first-party source code (shell, greeter, core, helpers, build scripts, configs, first-party docs) under **GPL-3.0-or-later**. Preserve all third-party licenses unchanged; create and maintain `THIRD_PARTY_NOTICES` with dependency and firmware license information. "UNIFIED OS" is a provisional name only. Qualified legal review is still required before public release; copyright holder/CLA/DCO policy, any separate documentation/asset licensing, and source-offer publication mechanics remain to be decided.

Rationale:

- The custom greeter is expected to link `librust-greetd-ipc-dev` (GPL-3 per Debian copyright); GPL-3.0-or-later is compatible.
- `live-build` integration scripts and Waydroid-related tooling interact with GPL-3+ components; one project license reduces compliance complexity.
- GPL-3.0-or-later is compatible with the permissive and LGPL components (GTK4, Wayland, wlroots, MIT/Apache crates) when dynamically linked/used as separate works, and with Apache-2.0 code.
- Original documentation/artwork may be licensed separately (for example CC-BY-SA-4.0 for docs or original artwork) if the owner decides; record per-directory licenses if so. The owner-approved baseline applies GPL-3.0-or-later to first-party source code.
- **Remaining owner/legal items:** copyright holder/CLA/DCO policy, whether documentation/assets use a separate license, how source offers are published, and trademark clearance for the final product name/domain/D-Bus namespace.

## 6. Risks and required follow-up

| Risk | Severity | Follow-up |
|---|---|---|
| Missing source offer for GPL/GPLv3 components | High | Define source-offer/repository plan before first public ISO; include source manifest and license texts. |
| Firmware package terms not individually reviewed | High (deferred) | **Excluded from first minimal Phase 1 ISO.** If a future optional firmware profile is proposed, generate a per-package license inventory, include notices, and keep it a separate opt-in package set/profile. |
| Bundling Waydroid images/GApps | High | Default no bundling; separate legal/image review if ever considered. |
| Linking GPL-3 greetd IPC into project code | Medium/High | Adopt GPL-3.0-or-later or re-architect; confirm package copyright wording. |
| Icons/fonts attribution or share-alike violation | Medium | Ship unmodified or use original assets; generate notices; maintain asset provenance. |
| Windows/Microsoft assets via winetricks | Medium | No bundled Microsoft assets; user-initiated downloads only; document terms. |
| Debian/Rust/Android/Waydroid trademark misuse | Medium | Branding policy and review; no logos/endorsement claims. |
| Product name/domain conflict | Medium | Trademark/domain search before Phase 1 branding assets. |
| Incomplete SBOM/notices for Rust crates | Medium | Generate notices from `Cargo.lock`; add license check in CI by Phase 2/3. |
| Unpinned Actions or untrusted PR privileged build | Medium | Pin Actions by SHA; restrict privileged workflow triggers; review workflow changes. |

## 7. Phase 1 licensing actions

1. P1-01: add `LICENSE` (GPL-3.0-or-later full text) and `THIRD_PARTY_NOTICES` (initial notice covering Phase 0/Phase 1 build inputs and the rule that it is regenerated from the actual installed package set). Commit Phase 0 docs unchanged in substance (owner-decision reconciliation is allowed).
2. P1-03/P1-05: add a license/notice evidence step that records the installed package list with `/usr/share/doc/<package>/copyright` references from the built image and confirms **no non-free firmware packages** are installed; include the notices evidence in the Phase 1 artifact bundle. Full SPDX SBOM generation and Rust Cargo dependency notices mature in Phase 2+.
3. Do **not** enable `non-free-firmware` or install firmware packages in Phase 1; a future optional firmware profile requires the per-package audit and notice updates above before redistribution.
4. Keep Waydroid and Wine packages out of the Phase 1 image; their license work belongs to Phase 5. Do not bundle Waydroid images/GApps or Microsoft assets.
5. Add an asset provenance policy (`docs/ASSET_PROVENANCE.md`) before adding any logo/wallpaper/icon beyond existing system packages (Phase 2); do not import internet assets.
6. Before public release (Phase 7), document the corresponding-source/source-offer mechanism for GPL/LGPL components and complete qualified legal review; do not ship release artifacts with a known source-offer gap.

## 8. Sources

- Debian source package copyright files (audit date 2026-12-26): `https://metadata.ftp-master.debian.org/changelogs/` for the versions listed in Section 3.
- Debian Live Manual copyright/license notice: `https://live-team.pages.debian.net/live-manual/html/live-manual.en.html`.
- Debian trademark policy: `https://www.debian.org/trademark` (verify current text before release).
- Waydroid README/FAQ/docs: `https://github.com/waydroid/waydroid/blob/main/README.md`, `https://docs.waydro.id/`.
- Wine 10.0 release notes: `https://gitlab.winehq.org/wine/wine/-/releases/wine-10.0`.
- Debian archive component definitions: `https://deb.debian.org/debian/dists/trixie/Release` and Debian Policy/Social Contract documentation for DFSG components (verify current policy for release).
- OFL 1.1: `https://openfontlicense.org/` (for Reserved Font Name and attribution requirements).
