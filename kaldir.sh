#!/usr/bin/env bash
# Tebeşir'i kaldırır.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

# İletileri sistem dilinde yazar: ileti "Türkçe" "English"
ileti() {
    case "${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
    tr | tr_* | tr:*) echo "$1" ;;
    *) echo "$2" ;;
    esac
}

veri="${XDG_DATA_HOME:-$HOME/.local/share}"
program="$HOME/.local/bin/tebesir"

if [ -x "$program" ] && pgrep -u "$UID" -x tebesir >/dev/null; then
    timeout 10 "$program" --kapat || true
fi
python3 betik/kisayol.py kaldir 2>/dev/null || true
rm -f "$program" "$veri/applications/io.tebesir.Tebesir.desktop" \
    "$veri/icons/hicolor/scalable/apps/io.tebesir.Tebesir.svg"

ileti "Kaldırıldı." "Removed."
