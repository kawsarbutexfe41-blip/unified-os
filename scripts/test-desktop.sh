#!/usr/bin/env bash
# UNIFIED OS desktop test suite:
#   1. Rust unit tests (cargo test --release --offline) for all first-party crates.
#   2. Static verification of staged binaries, session scripts, compositor and
#      greeter configuration, systemd units, desktop entries, installer engine
#      syntax and the package list.
# Writes artifacts/desktop-test-results.json and reports/desktop-test-results.md.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
LOGS="$ROOT/artifacts/logs"
OUT_JSON="$ROOT/artifacts/desktop-test-results.json"
OUT_MD="$ROOT/reports/desktop-test-results.md"
WORK="$ROOT/artifacts/desktop-test-work"
mkdir -p "$LOGS" "$ROOT/artifacts" "$ROOT/reports"
rm -rf "$WORK"; mkdir -p "$WORK"
TSV="$WORK/checks.tsv"; : > "$TSV"
GENERATED_UTC="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

record() { # name status detail
    local detail
    detail="$(printf '%s' "${3:-}" | tr '|\t\r\n' '    ' | cut -c1-400)"
    printf '%s|%s|%s\n' "$1" "$2" "$detail" >> "$TSV"
}

# ---------------------------------------------------------------------------
# 1. Rust unit tests
# ---------------------------------------------------------------------------
export CARGO_HOME="${CARGO_HOME:-/tmp/unified-cargo-home}"
mkdir -p "$CARGO_HOME"
if [ -d /usr/share/cargo/registry ]; then
    cat > "$CARGO_HOME/config.toml" <<'EOF'
[source.crates-io]
replace-with = "debian"

[source.debian]
directory = "/usr/share/cargo/registry"
EOF
fi
echo "[test-desktop] running cargo test --release --offline"
if [ -f "$ROOT/desktop/Cargo.lock" ]; then
    ( cd "$ROOT/desktop" && cargo test --release --offline --locked ) 2>&1 | tee "$LOGS/test-desktop.log"
else
    ( cd "$ROOT/desktop" && cargo test --release --offline ) 2>&1 | tee "$LOGS/test-desktop.log"
fi
cargo_rc=${PIPESTATUS[0]}
read -r c_passed c_failed c_ignored c_rc <<<"$(python3 - "$LOGS/test-desktop.log" <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
p = f = i = 0
rows = 0
for m in re.finditer(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;", text):
    p += int(m.group(1)); f += int(m.group(2)); i += int(m.group(3)); rows += 1
print(p, f, i, rows)
PY
)"
if [ "$cargo_rc" -eq 0 ] && [ "$c_failed" -eq 0 ] && [ "$c_passed" -gt 0 ]; then
    record "cargo_unit_tests" "PASSED" "passed=$c_passed failed=$c_failed ignored=$c_ignored test_binaries=$c_rc"
else
    record "cargo_unit_tests" "FAILED" "cargo_exit=$cargo_rc passed=$c_passed failed=$c_failed ignored=$c_ignored test_binaries=$c_rc (see artifacts/logs/test-desktop.log)"
fi

# ---------------------------------------------------------------------------
# 2. Static checks (python)
# ---------------------------------------------------------------------------
python3 - "$ROOT" "$TSV" <<'PY'
import configparser, glob, os, re, shutil, stat, subprocess, sys
import xml.etree.ElementTree as ET

root, tsv = sys.argv[1], sys.argv[2]
INC = os.path.join(root, "config", "live-build", "config", "includes.chroot")
LB = os.path.join(root, "config", "live-build")

def record(name, status, detail=""):
    detail = re.sub(r"[|\t\r\n]+", " ", str(detail))[:400]
    with open(tsv, "a", encoding="utf-8") as f:
        f.write(f"{name}|{status}|{detail}\n")

def check(name, fn):
    try:
        detail = fn()
        record(name, "PASSED", detail or "")
    except AssertionError as e:
        record(name, "FAILED", str(e) or "assertion failed")
    except Exception as e:
        record(name, "FAILED", f"{type(e).__name__}: {e}")

def is_exec(path):
    return os.path.isfile(path) and bool(os.stat(path).st_mode & stat.S_IXUSR)

# 2a. Shell syntax for first-party scripts that are not *.sh.
def check_shell_syntax():
    files = [
        "usr/bin/horizon-session", "usr/bin/horizon-greeter-session",
        "etc/xdg/labwc/autostart",
        "usr/libexec/unified-boot-marker.sh", "usr/libexec/unified-desktop-marker.sh",
        "usr/libexec/unified-autoinstall.sh", "usr/libexec/unified-perf-probe.sh",
    ]
    probs = []
    for rel in files:
        p = os.path.join(INC, rel)
        if not os.path.isfile(p):
            probs.append(f"missing {rel}"); continue
        interp = "sh" if rel in ("usr/bin/horizon-session", "usr/bin/horizon-greeter-session", "etc/xdg/labwc/autostart") else "bash"
        r = subprocess.run([interp, "-n", p], capture_output=True, text=True)
        if r.returncode != 0:
            probs.append(f"{rel}: {r.stderr.strip()[:120]}")
    for rel in ["config/includes.chroot/usr/bin/horizon-install-engine"]:
        p = os.path.join(LB, rel)
        r = subprocess.run(["bash", "-n", p], capture_output=True, text=True)
        if not os.path.isfile(p) or r.returncode != 0:
            probs.append(f"{rel}: {r.stderr.strip()[:120]}")
    hook = os.path.join(LB, "config", "hooks", "normal", "0100-unified-config.hook.chroot")
    if not os.path.isfile(hook):
        probs.append("missing chroot hook")
    else:
        r = subprocess.run(["bash", "-n", hook], capture_output=True, text=True)
        if r.returncode != 0:
            probs.append("hook: " + r.stderr.strip()[:120])
    assert not probs, "; ".join(probs)
    return f"{len(files) + 2} scripts parsed"
check("shell_script_syntax", check_shell_syntax)

# 2b. All Cargo binaries staged and executable.
def check_binaries():
    toml = open(os.path.join(root, "desktop", "Cargo.toml"), encoding="utf-8").read()
    bins = re.findall(r'\[\[bin\]\]\s*name\s*=\s*"([^"]+)"', toml)
    assert len(bins) >= 16, f"expected >=16 binaries in Cargo.toml, found {len(bins)}"
    missing = [b for b in bins if not is_exec(os.path.join(INC, "usr", "bin", b))]
    assert not missing, "missing/non-executable staged binaries: " + ", ".join(missing)
    return f"{len(bins)} staged executable binaries"
check("staged_desktop_binaries", check_binaries)

# 2c. First-party scripts staged and executable.
def check_scripts():
    needed = [
        "usr/bin/horizon-session", "usr/bin/horizon-greeter-session", "usr/bin/horizon-install-engine",
        "usr/libexec/unified-boot-marker.sh", "usr/libexec/unified-desktop-marker.sh",
        "usr/libexec/unified-autoinstall.sh", "usr/libexec/unified-perf-probe.sh",
        "etc/xdg/labwc/autostart",
    ]
    missing = [n for n in needed if not is_exec(os.path.join(INC, n))]
    assert not missing, "missing/non-executable: " + ", ".join(missing)
    session = open(os.path.join(INC, "usr/bin/horizon-session"), encoding="utf-8").read()
    assert "exec /usr/bin/labwc" in session, "horizon-session does not exec labwc"
    assert "WLR_RENDERER" in session, "horizon-session lacks software-rendering fallback"
    auto = open(os.path.join(INC, "usr/libexec/unified-autoinstall.sh"), encoding="utf-8").read()
    assert "--log" in auto and "UNIFIED_AUTOINSTALL_DONE" in auto, "autoinstall wrapper incomplete"
    return f"{len(needed)} executable scripts"
check("first_party_scripts", check_scripts)

# 2d. labwc rc.xml is well-formed and has the required bindings.
def check_labwc_xml():
    p = os.path.join(INC, "etc/xdg/labwc/rc.xml")
    tree = ET.parse(p)
    rootel = tree.getroot()
    assert rootel.tag == "labwc_config", "root element is not labwc_config"
    keys = {}
    actions = set()
    commands = []
    for kb in rootel.findall("./keyboard/keybind"):
        key = kb.get("key", "")
        acts = kb.findall("action")
        assert acts, f"keybind {key} has no action"
        names = []
        for a in acts:
            actions.add(a.get("name", ""))
            names.append(a.get("name", ""))
            if a.get("name") == "Execute":
                commands.append(a.get("command", ""))
        keys[key] = names
    for need in ["A-Tab", "W-Tab", "W-Left", "W-Right", "W-Up", "W-Down", "W-a", "W-x", "W-m",
                 "W-space", "W-Return", "W-e", "W-i"]:
        assert need in keys, f"missing keybind {need}"
    for act in ["Close", "Iconify", "ToggleMaximize", "SnapToEdge", "NextWindow", "Execute"]:
        assert act in actions, f"missing window action {act}"
    for flag in ["--toggle-launcher", "--toggle-overview", "--control-center", "--notifications",
                 "--context-menu", "--close-overlays"]:
        assert any(flag in c for c in commands), f"no keybind runs horizon-shell {flag}"
    autostart = open(os.path.join(INC, "etc/xdg/labwc/autostart"), encoding="utf-8").read()
    for token in ["horizon-shell", "lxpolkit", "dunst"]:
        assert token in autostart, f"autostart does not launch {token}"
    return f"{len(keys)} keybinds, {len(actions)} distinct actions"
check("labwc_configuration", check_labwc_xml)

# 2e. Desktop entries match the catalog (single source of truth).
def check_desktop_entries():
    cat = open(os.path.join(root, "desktop", "src", "catalog.rs"), encoding="utf-8").read()
    entries = []
    for m in re.finditer(r"AppEntry\s*\{(.*?)\},", cat, re.S):
        block = m.group(1)
        def g(k):
            mm = re.search(k + r':\s*"([^"]*)"', block)
            return mm.group(1) if mm else ""
        entries.append({"id": g("id"), "name": g("name"), "command": g("command"), "desktop_id": g("desktop_id")})
    assert len(entries) == 20, f"expected 20 catalog apps, found {len(entries)}"
    appdir = os.path.join(INC, "usr/share/applications")
    probs = []
    for e in entries:
        p = os.path.join(appdir, e["desktop_id"])
        if not os.path.isfile(p):
            probs.append("missing " + e["desktop_id"]); continue
        cp = configparser.ConfigParser(interpolation=None, strict=False)
        cp.read(p, encoding="utf-8")
        if "Desktop Entry" not in cp:
            probs.append(e["desktop_id"] + ": no [Desktop Entry]"); continue
        d = cp["Desktop Entry"]
        if d.get("Exec") != e["command"]:
            probs.append(f"{e['desktop_id']}: Exec {d.get('Exec')} != {e['command']}")
        if d.get("Name") != e["name"]:
            probs.append(f"{e['desktop_id']}: Name mismatch")
        if d.get("Type") != "Application":
            probs.append(f"{e['desktop_id']}: Type not Application")
    files_on_disk = sorted(os.path.basename(x) for x in glob.glob(os.path.join(appdir, "*.desktop")))
    extra = [f for f in files_on_disk if f not in [e["desktop_id"] for e in entries]]
    assert not probs and not extra, "; ".join(probs + ["unexpected: " + x for x in extra])
    return f"{len(entries)} desktop entries match catalog"
check("desktop_entries_match_catalog", check_desktop_entries)

# 2f. greetd, systemd units, chroot hook.
def check_greetd_and_units():
    g = open(os.path.join(INC, "etc/greetd/config.toml"), encoding="utf-8").read()
    assert 'command = "/usr/bin/horizon-greeter-session"' in g, "greetd default_session does not use horizon-greeter-session"
    assert 'user = "greeter"' in g, "greetd default_session user is not greeter"
    assert os.path.isfile(os.path.join(INC, "etc/pam.d/greetd")), "missing /etc/pam.d/greetd"
    gs = open(os.path.join(INC, "usr/bin/horizon-greeter-session"), encoding="utf-8").read()
    assert "/usr/bin/cage -s -- /usr/bin/horizon-greeter" in gs, "greeter wrapper does not run cage + horizon-greeter"
    units = {
        "unified-boot-marker.service": ["ExecStart=/usr/libexec/unified-boot-marker.sh", "WantedBy=multi-user.target"],
        "unified-desktop-marker.service": ["ExecStart=/usr/libexec/unified-desktop-marker.sh", "WantedBy=graphical.target"],
        "unified-autoinstall.service": ["ConditionPathExists=/dev/disk/by-label/UNIFIEDAUTO", "ExecStart=/usr/libexec/unified-autoinstall.sh"],
    }
    for unit, tokens in units.items():
        p = os.path.join(INC, "etc/systemd/system", unit)
        assert os.path.isfile(p), f"missing unit {unit}"
        text = open(p, encoding="utf-8").read()
        for t in tokens:
            assert t in text, f"{unit} lacks {t}"
    hook = open(os.path.join(LB, "config/hooks/normal/0100-unified-config.hook.chroot"), encoding="utf-8").read()
    for token in ["useradd --system", "greeter", "enable_unit greetd.service", "serial-getty@ttyS0.service",
                  "enable_unit unified-autoinstall.service", "unified-boot-marker.service"]:
        assert token in hook, f"chroot hook lacks: {token}"
    marker = open(os.path.join(INC, "usr/libexec/unified-boot-marker.sh"), encoding="utf-8").read()
    assert "UNIFIED_OS_BOOT_OK" in marker and "UNIFIED_OS_BOOT_FAILED" in marker
    dmarker = open(os.path.join(INC, "usr/libexec/unified-desktop-marker.sh"), encoding="utf-8").read()
    assert "UNIFIED_OS_DESKTOP_OK" in dmarker and "UNIFIED_OS_SESSION_OK" in dmarker
    assert "UNIFIEDPERF" in dmarker and "unified-perf-probe.sh" in dmarker, "desktop marker does not trigger the perf probe"
    probe = open(os.path.join(INC, "usr/libexec/unified-perf-probe.sh"), encoding="utf-8").read()
    for token in ["UNIFIED_PERF_BEGIN", "UNIFIED_PERF_END", "smaps_rollup", "UNIFIED_PERF_APP", "MEMAVAILABLE_KB"]:
        assert token in probe, f"perf probe lacks: {token}"
    # The installer engine must be staged in the image and explicitly enable the
    # desktop marker on the installed system too.
    assert "unified-desktop-marker.service" in open(os.path.join(INC, "usr/bin/horizon-install-engine"), encoding="utf-8").read()
    assert "unified-perf-probe.sh" in hook, "chroot hook does not handle unified-perf-probe.sh"
    return "greetd, 3 units, markers, probe and chroot hook verified"
check("greetd_units_hook", check_greetd_and_units)

# 2g. Installer engine static checks.
def check_engine():
    p = os.path.join(INC, "usr/bin/horizon-install-engine")
    text = open(p, encoding="utf-8").read()
    for token in ["set -Eeuo pipefail", "MIN_DISK_BYTES=8589934592", "refuses to erase", "wipefs", "parted",
                  "--target=i386-pc", "--target=x86_64-efi", "--removable", "--no-nvram",
                  "purge -y live-boot", "ERROR|", "DONE", "chpasswd"]:
        assert token.lower() in text.lower(), f"engine lacks: {token}"
    for bad in ["--force-extra-removable", "PASSWORD=$PASSWORD"]:
        assert bad not in text, f"engine contains forbidden pattern: {bad}"
    # The engine must never log or echo the password variable.
    assert not re.search(r'echo[^\n]*\$\{?PASSWORD', text), "engine echoes PASSWORD"
    assert re.search(r'read -r PASSWORD', text), "engine does not read the password from stdin"
    auto = open(os.path.join(INC, "usr/libexec/unified-autoinstall.sh"), encoding="utf-8").read()
    for token in ["UNIFIEDAUTO", "UNIFIED_AUTOINSTALL_DONE", "UNIFIED_AUTOINSTALL_FAILED", "--target", "--unattended"]:
        assert token in auto, f"autoinstall wrapper lacks: {token}"
    # The only use of the password in the wrapper is piping it into the engine on stdin.
    assert not re.search(r'(say|echo|tee|logger)[^\n]*\$\{?CFG_PASSWORD', auto), "autoinstall wrapper prints the password"
    assert '"$CFG_PASSWORD" | "$ENGINE"' in auto and "printf '%s" in auto, "autoinstall wrapper does not pipe password to engine stdin"
    return "engine safety, partitioning, bootloader, autoinstall wrapper and logging markers present"
check("installer_engine_static", check_engine)

# 2h. Package list: required packages, no non-free firmware packages.
def check_packages():
    p = os.path.join(LB, "config/package-lists/unified-os-desktop.list.chroot")
    pkgs = [l.strip() for l in open(p, encoding="utf-8") if l.strip() and not l.strip().startswith("#")]
    assert len(pkgs) == len(set(pkgs)), "duplicate packages in list"
    required = ["labwc", "greetd", "cage", "dunst", "libpam-systemd", "lxpolkit", "linux-image-amd64",
                "firefox-esr", "grub-pc-bin", "grub-efi-amd64-bin", "grub-efi-amd64-signed", "shim-signed",
                "os-prober", "parted", "rsync", "dbus-user-session", "polkitd", "pkexec", "xwayland",
                "libgtk-4-1", "libgtk4-layer-shell0", "live-boot", "live-config", "live-config-systemd"]
    missing = [x for x in required if x not in pkgs]
    assert not missing, "missing required packages: " + ", ".join(missing)
    forbidden = [x for x in pkgs if re.search(r"firmware|microcode|non-free|broadcom|b43", x)]
    assert not forbidden, "non-free/firmware packages present: " + ", ".join(forbidden)
    cfg = open(os.path.join(LB, "auto/config"), encoding="utf-8").read()
    assert '--archive-areas "main contrib"' in cfg, "archive areas are not main contrib"
    assert "--firmware-chroot false" in cfg and "--firmware-binary false" in cfg, "firmware flags not disabled"
    assert "--bootloaders \"syslinux grub-efi\"" in cfg, "bootloaders not syslinux+grub-efi"
    return f"{len(pkgs)} packages, no firmware/non-free packages, main+contrib only"
check("package_list_policy", check_packages)

# 2i. Live image user/branding files.
def check_live_identity():
    osrel = open(os.path.join(INC, "etc/os-release"), encoding="utf-8").read()
    assert 'PRETTY_NAME="UNIFIED OS 1.0 (Desktop Evaluation)"' in osrel
    live = open(os.path.join(INC, "etc/live/config.conf.d/10-unified.conf"), encoding="utf-8").read()
    assert "sudo" in live and "LIVE_USER_DEFAULT_GROUPS" in live
    brand = open(os.path.join(INC, "etc/unifiedos/branding.toml"), encoding="utf-8").read()
    assert 'live_username = "user"' in brand and 'license = "GPL-3.0-or-later"' in brand
    return "os-release, live user groups and branding present"
check("live_identity_branding", check_live_identity)

# 2j. Portable Android/LineageOS PC tree additions (config, quirks, attribution).
def check_android_lineage_ports():
    hwdb = os.path.join(INC, "etc/udev/hwdb.d/61-unified-keyboard.hwdb")
    assert os.path.isfile(hwdb), "missing keyboard hwdb additions"
    text = open(hwdb, encoding="utf-8").read()
    for token in ["svnGOOGLE:pnDrallion", "KEYBOARD_KEY_95=brightnessdown", "KEYBOARD_KEY_91=brightnessup",
                  "Apache-2.0"]:
        assert token in text, f"keyboard hwdb lacks: {token}"
    tune = open(os.path.join(INC, "usr/libexec/unified-tune.sh"), encoding="utf-8").read()
    for token in ["/proc/sys/vm/page-cluster", "/proc/sys/vm/max_map_count", "unified.mem_sleep",
                  "/sys/power/mem_sleep", "Surface Go", "i8042 KBD port", "/proc/sys/kernel/nmi_watchdog",
                  "/proc/sys/kernel/sched_schedstats", "unified.tcp_bbr=1",
                  "tcp_congestion_control", "Apache-2.0"]:
        assert token in tune, f"unified-tune.sh lacks Android port token: {token}"
    hook = open(os.path.join(LB, "config/hooks/normal/0100-unified-config.hook.chroot"), encoding="utf-8").read()
    assert "systemd-hwdb update" in hook and "61-unified-keyboard.hwdb" in hook, \
        "chroot hook does not compile or verify keyboard hwdb"
    assert "fc-cache" in hook and "Comfortaa-OFL.txt" in hook, \
        "chroot hook does not refresh font cache or verify Comfortaa OFL license"
    font = os.path.join(INC, "usr/share/fonts/truetype/comfortaa/Comfortaa-VariableFont_wght.ttf")
    assert os.path.isfile(font) and os.path.getsize(font) > 100000, "Comfortaa font missing/empty"
    for rel in ["LICENSES/Apache-2.0.txt", "LICENSES/Comfortaa-OFL.txt",
                "docs/ANDROID_LINEAGE_PC_INTEGRATION.md",
                "config/live-build/config/includes.chroot/usr/share/doc/unified-os/LICENSES/Apache-2.0.txt",
                "config/live-build/config/includes.chroot/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt",
                "config/live-build/config/includes.chroot/usr/share/doc/unified-os/copyright"]:
        assert os.path.isfile(os.path.join(root, rel)), f"missing {rel}"
    image_license = open(os.path.join(root, "config/live-build/config/includes.chroot/usr/share/doc/unified-os/LICENSES/Apache-2.0.txt"), encoding="utf-8").read()
    assert "Apache License" in image_license and "Version 2.0" in image_license, "image Apache-2.0 text incomplete"
    ofl = open(os.path.join(root, "config/live-build/config/includes.chroot/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt"), encoding="utf-8").read()
    assert "SIL OPEN FONT LICENSE" in ofl and "Reserved Font Name" in ofl, "Comfortaa OFL text incomplete"
    inv = open(os.path.join(root, "scripts/generate-license-inventory.sh"), encoding="utf-8").read()
    assert "Adapted third-party material" in inv and "Apache-2.0" in inv, \
        "generated THIRD_PARTY_NOTICES.txt lacks adapted-material attribution"
    assert "Comfortaa" in inv and "SIL Open Font License" in inv, \
        "generated THIRD_PARTY_NOTICES.txt lacks Comfortaa font attribution"
    notices = open(os.path.join(root, "THIRD_PARTY_NOTICES"), encoding="utf-8").read()
    assert "Comfortaa" in notices and "unified.tcp_bbr" in notices, "THIRD_PARTY_NOTICES lacks new port notices"
    return "keyboard hwdb, tuning quirks, Comfortaa OFL font and attribution staged"
check("android_lineage_ports", check_android_lineage_ports)
PY

# ---------------------------------------------------------------------------
# 3. Report
# ---------------------------------------------------------------------------
python3 - "$TSV" "$OUT_JSON" "$OUT_MD" "$GENERATED_UTC" "$c_passed" "$c_failed" "$c_ignored" <<'PY'
import json, os, sys
tsv, out_json, out_md, gen, cp, cf, ci = sys.argv[1:8]
checks = []
for line in open(tsv, encoding="utf-8"):
    line = line.rstrip("\n")
    if not line:
        continue
    p = line.split("|")
    while len(p) < 3:
        p.append("")
    checks.append({"name": p[0], "result": p[1], "detail": p[2]})
overall = "PASSED" if checks and all(c["result"] == "PASSED" for c in checks) else "FAILED"
data = {
    "generated_utc": gen, "result": overall,
    "cargo_tests": {"passed": int(cp), "failed": int(cf), "ignored": int(ci),
                    "result": next((c["result"] for c in checks if c["name"] == "cargo_unit_tests"), "NOT TESTED")},
    "checks": checks,
}
with open(out_json, "w", encoding="utf-8") as f:
    json.dump(data, f, indent=2)
with open(out_md, "w", encoding="utf-8") as f:
    f.write("# UNIFIED OS Desktop Test Results\n\n")
    f.write(f"Generated: {gen}\n\n**Overall result: {overall}**\n\n")
    f.write(f"Rust unit tests: passed={cp}, failed={cf}, ignored={ci} (log: `artifacts/logs/test-desktop.log`)\n\n")
    f.write("| Check | Result | Detail |\n|---|---|---|\n")
    for c in checks:
        f.write(f"| `{c['name']}` | {c['result']} | {c['detail'].replace('|', '/')} |\n")
    f.write("\n## Scope and limitations\n\n")
    f.write("- The Rust unit tests cover pure logic (parsing, validation, redaction, URL normalisation, installer markers/args, greeter IPC framing, settings/theme/catalog helpers). They do not instantiate GTK widgets.\n")
    f.write("- Runtime GUI behaviour is exercised end-to-end in the live ISO boot (qemu-smoke), installed-system boot and greeter sign-in (test-installer), and per-application launch (test-performance); anything not covered there is NOT TESTED here.\n")
    f.write("- Static checks verify files/config consistency only and are labelled as such.\n")
print("RESULT=" + overall)
sys.exit(0 if overall == "PASSED" else 1)
PY
rc=$?
if [ "$rc" -eq 0 ]; then
    echo "[test-desktop] PASSED"
else
    echo "[test-desktop] FAILED (see $OUT_MD)"
    tail -n 40 "$OUT_MD" 2>/dev/null || true
fi
exit "$rc"
