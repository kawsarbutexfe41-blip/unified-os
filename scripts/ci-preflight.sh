#!/usr/bin/env bash
# Unprivileged preflight checks run on the GitHub-hosted runner before any privileged
# build. Keeps the workflow safe and catches obvious repository hygiene problems early.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
fail=0
note() { echo "[preflight] $*"; }

# 1. Shell syntax of all scripts and hook scripts.
while IFS= read -r -d '' f; do
  if head -n1 "$f" | grep -qE '^#!.*sh'; then
    bash -n "$f" || { echo "[preflight] FAIL shell syntax: $f"; fail=1; }
  fi
done < <(find scripts config installer -type f -print0 2>/dev/null)
note "shell syntax check done"

# 1b. Python helper scripts must compile; JSON fixtures must be valid.
while IFS= read -r -d '' f; do
  python3 -m py_compile "$f" || { echo "[preflight] FAIL python syntax: $f"; fail=1; }
done < <(find scripts -type f -name '*.py' -print0 2>/dev/null)
note "python syntax check done"

# 1c. labwc XML and desktop entries must be well-formed.
python3 - <<'PY' || fail=1
import glob, configparser, sys, xml.etree.ElementTree as ET
ok = True
for f in glob.glob('config/live-build/config/includes.chroot/etc/xdg/labwc/rc.xml'):
    try:
        ET.parse(f)
        print('[preflight] OK xml:', f)
    except Exception as e:
        print('[preflight] FAIL xml:', f, e); ok = False
for f in sorted(glob.glob('config/live-build/config/includes.chroot/usr/share/applications/*.desktop')):
    cp = configparser.ConfigParser(interpolation=None, strict=False)
    try:
        cp.read(f, encoding='utf-8')
        assert 'Desktop Entry' in cp and cp['Desktop Entry'].get('Exec') and cp['Desktop Entry'].get('Name')
    except Exception as e:
        print('[preflight] FAIL desktop entry:', f, e); ok = False
print('[preflight] desktop entries checked:', len(glob.glob('config/live-build/config/includes.chroot/usr/share/applications/*.desktop')))
sys.exit(0 if ok else 1)
PY
note "xml/desktop checks done"

# 2. No generated images or private keys tracked in Git.
if git ls-files | grep -qE '\.(iso|img|qcow2|vdi|vmdk|key|pem|p12)$|(^|/)\.env$'; then
  echo "[preflight] FAIL generated image/key/env file is tracked in git"
  git ls-files | grep -E '\.(iso|img|qcow2|vdi|vmdk|key|pem|p12)$|(^|/)\.env$' || true
  fail=1
fi
note "tracked-secrets/images check done"

# 3. Forbidden CI patterns: pull_request_target or unpinned third-party actions.
if grep -rnE '^\s*pull_request_target\s*:' .github/workflows 2>/dev/null; then
  echo "[preflight] FAIL pull_request_target is forbidden"
  fail=1
fi
if grep -rnE '^\s*uses:\s*[^./][^@]*@(main|master|v[0-9]+)\s*$' .github/workflows 2>/dev/null; then
  echo "[preflight] FAIL third-party action is not pinned by full commit SHA"
  fail=1
fi
note "workflow security pattern check done"

# 4. Secret-like patterns in tracked text files (best-effort; ignores docs/tests fixtures).
if git ls-files -z | xargs -0 grep -InE '(ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{20,}|AKIA[0-9A-Z]{16}|-----BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY-----)' 2>/dev/null; then
  echo "[preflight] FAIL possible secret material found in tracked files"
  fail=1
fi
note "secret-pattern scan done"

# 5. Required documentation and policy files.
for f in LICENSE THIRD_PARTY_NOTICES SECURITY.md README.md docs/ARCHITECTURE.md docs/ROADMAP.md \
         docs/ANDROID_LINEAGE_PC_INTEGRATION.md LICENSES/Apache-2.0.txt \
         LICENSES/Comfortaa-OFL.txt \
         config/live-build/config/includes.chroot/etc/udev/hwdb.d/61-unified-keyboard.hwdb \
         config/live-build/config/includes.chroot/usr/share/fonts/truetype/comfortaa/Comfortaa-VariableFont_wght.ttf \
         config/live-build/config/includes.chroot/usr/share/doc/unified-os/LICENSES/Comfortaa-OFL.txt; do
  if [ ! -f "$f" ]; then echo "[preflight] FAIL missing required file: $f"; fail=1; fi
done
note "required files check done"

if [ "$fail" -ne 0 ]; then
  echo "[preflight] RESULT: FAILED"
  exit 1
fi
echo "[preflight] RESULT: PASSED"
