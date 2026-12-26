# Tebeşir

Zorin OS için ekrana çizim aracı. Açık pencerelerin üstüne çizer, ok ve şekil
ekler, klavyeyle yazı ve not yazar. Rust ve GTK4 ile yazıldı.

## Kurulum

`libgtk-4-dev` ve Rust gerekir.

    ./kur.sh      # derler, kurar, Super+C kısayolunu ekler
    ./kaldir.sh   # kaldırır

## Kullanım

**Super+C** açar ve kapatır. Kapatınca çizimler silinmez, yeniden açınca durur.
`tebesir --kapat` uygulamadan çıkar ve çizimleri siler.

| Tuş | Araç |
| --- | --- |
| M | Fare: çizimler dururken alttaki pencereleri kullan. Super+C çizime döndürür |
| V | Seç, taşı; çift tıklama yazıyı düzenler |
| K / F | Kalem / fosforlu kalem |
| C / O | Çizgi / ok |
| D / E | Dikdörtgen / elips |
| Y / N | Yazı / not |
| S | Sıralı numara |
| X | Silgi |

| Tuş | İşlem |
| --- | --- |
| 1–8 | Renk |
| Fare tekerleği | Kalınlık ve yazı boyu |
| B | Şekillerin içini doldur |
| Shift | Düz çizgi, kare, daire |
| Ctrl+Z / Ctrl+Shift+Z | Geri al / yinele |
| Delete | Seçileni sil |
| Ctrl+Delete | Hepsini temizle |
| Esc | Yazıyı bitir, sonra kapat |

X11 oturumu içindir. Wayland'de yalnızca tek monitörü kaplar ve denenmemiştir.
