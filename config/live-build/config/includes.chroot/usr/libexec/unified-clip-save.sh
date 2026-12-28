#!/bin/bash
# Clipboard history saver. Invoked by `wl-paste --watch`, so it only runs when
# the clipboard changes and keeps the last 50 entries in a single small file.
set -u

HOME_DIR="${HOME:-/tmp}"
DIR="$HOME_DIR/.cache/unifiedos"
mkdir -p "$DIR" 2>/dev/null || exit 0
FILE="$DIR/clipboard.log"

entry="$(cat 2>/dev/null | tr '\r\n' ' ' | sed 's/[[:space:]]\{1,\}/ /g; s/^ //; s/ $//' | cut -c1-2000)"
[ -n "$entry" ] || exit 0
if [ -f "$FILE" ] && [ "$(head -n1 "$FILE" 2>/dev/null)" = "$entry" ]; then
    exit 0
fi

tmp="$(mktemp 2>/dev/null)" || exit 0
{
    printf '%s\n' "$entry"
    head -n 49 "$FILE" 2>/dev/null
} > "$tmp" && mv -f "$tmp" "$FILE" 2>/dev/null || rm -f "$tmp"
exit 0
