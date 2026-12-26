#!/usr/bin/env bash
# Tebeşir'i derler ve yalnızca bu kullanıcı için kurar. Yeniden çalıştırmak güvenlidir.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

program="$HOME/.local/bin/tebesir"
veri="${XDG_DATA_HOME:-$HOME/.local/share}"

echo "Derleniyor…"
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
Comment=Ekrana çizim yap, ok, şekil ve not ekle
Exec="$program"
Icon=io.tebesir.Tebesir
Categories=Utility;GTK;
Keywords=çizim;kalem;ok;not;işaretle;ekran;draw;annotate;
StartupNotify=false
MASAUSTU

python3 betik/kisayol.py ekle "$program"

echo "Kuruldu. Super+C ile aç."
