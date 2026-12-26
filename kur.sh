#!/usr/bin/env bash
# Tebeşir'i derler ve yalnızca bu kullanıcı için kurar. Yeniden çalıştırmak güvenlidir.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

# İletileri sistem dilinde yazar: ileti "Türkçe" "English"
ileti() {
    case "${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
    tr | tr_* | tr:*) echo "$1" ;;
    *) echo "$2" ;;
    esac
}

program="$HOME/.local/bin/tebesir"
veri="${XDG_DATA_HOME:-$HOME/.local/share}"

ileti "Derleniyor…" "Building…"
cargo build --release --locked

# Çalışan eski sürüm varsa kapanır. Ekrandaki çizimler silinir.
if pgrep -u "$UID" -x tebesir >/dev/null; then
    timeout 10 target/release/tebesir --kapat || true
fi

install -D -m 755 target/release/tebesir "$program"
install -D -m 644 simge/io.tebesir.Tebesir.svg "$veri/icons/hicolor/scalable/apps/io.tebesir.Tebesir.svg"
# Masaüstü, klasörün tarihi değişince ikonları yeniden okur.
touch "$veri/icons/hicolor"

mkdir -p "$veri/applications"
cat >"$veri/applications/io.tebesir.Tebesir.desktop" <<MASAUSTU
[Desktop Entry]
Type=Application
Name=Tebeşir
Comment=Draw on the screen, add arrows, shapes and notes
Comment[tr]=Ekrana çizim yap, ok, şekil ve not ekle
Exec="$program"
Icon=io.tebesir.Tebesir
Categories=Utility;GTK;
Keywords=draw;annotate;pen;arrow;note;screen;
Keywords[tr]=çizim;kalem;ok;not;işaretle;ekran;
StartupNotify=false
MASAUSTU

python3 betik/kisayol.py ekle "$program"

ileti "Kuruldu. Super+C ile aç." "Installed. Press Super+C to open it."
