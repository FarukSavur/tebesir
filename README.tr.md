<div align="center">

<img src="simge/io.tebesir.Tebesir.svg" width="112" alt="Tebeşir ikonu">

# Tebeşir

**Açık pencerelerin üstüne çiz. Zorin OS ve X11 üzerinde GNOME için.**

Ok, şekil, yazı ve not tek kısayol uzağında. Rust ve GTK4 ile yazıldı.

[English](README.md) | Türkçe

<img src="docs/ekran.png" width="800" alt="Örnek bir raporun üstünde Tebeşir'in çubuğu ve çizimleri: ok, dikdörtgen, fosforlu kalem, not ve numaralar">

</div>

## Özellikler

- `Super+C` ile açılır, ekrandaki her şeyin üstünde ve bütün monitörlerde çizer.
- **Kalem, fosforlu kalem, çizgi, ok, dikdörtgen, elips, yazı, not, sıralı numara
  ve silgi.**
- Tam ekranın veya seçtiğin alanın **ekran görüntüsünü** çizimlerle birlikte alır.
- Kapatınca **çizimler silinmez**, yeniden açınca durur.
- **Fare kipinde** çizimler görünürken alttaki pencereleri kullanırsın.
- Öğeleri taşırsın, yazıyı çift tıklamayla düzenlersin, geri alır ve yinelersin.
- **Türkçe ve İngilizce** arayüz. Sistem dilini izler: Türkçe sistemde Türkçe,
  diğerlerinde İngilizce.

## Gerekenler

| | |
|---|---|
| Masaüstü | **X11** oturumunda GNOME |
| Kitaplıklar | GTK 4.14 veya yenisi |
| Derleme araçları | Rust 1.92 veya yenisi, C derleyicisi, Python 3 |

Wayland'de yalnızca tek monitörü kaplar ve denenmemiştir.

## Kurulum

**Kolay yol:** [Farika](https://github.com/FarukSavur/farika)'yı kur, Tebeşir kartındaki *Kur* düğmesine
tıkla. Güncellemeleri de o yapar, derleme gerekmez.

### Kaynaktan derleme

1. Derleme paketlerini kur:

   ```bash
   sudo apt install git build-essential pkg-config libgtk-4-dev
   ```

2. Rust yoksa [rustup.rs](https://rustup.rs) üzerinden kur.

3. Tebeşir'i derle ve kur. Burada `sudo` kullanma, yalnızca senin kullanıcın için kurulur:

   ```bash
   git clone https://github.com/FarukSavur/tebesir.git
   cd tebesir
   ./kur.sh
   ```

Kurulum, GNOME'a `Super+C` kısayolunu da ekler. Çizmek için bu kısayola bas.

### Güncelleme

```bash
git pull
./kur.sh
```

Güncelleme, çalışan Tebeşir'i kapatır ve ekrandaki çizimleri siler.

### Kaldırma

```bash
./kaldir.sh
```

## Kullanım

`Super+C` çizimi açar ve kapatır. Uygulamadan çıkmak ve çizimleri silmek için:

```bash
tebesir --kapat
```

Çizimler yalnızca uygulama çalışırken durur, diske kaydedilmez.

Çizimlerini saklamak için ekran görüntüsü al. `T` imlecin bulunduğu monitörü çeker. `A`
sürükleyerek alan seçtirir: alanı taşı, tutamaklardan boyutlandır, sonra *Ekran görüntüsü
al* düğmesine veya `Enter`'a bas. Araç çubuğu görüntüye girmez. Görüntüler, Resimler
klasöründeki `Ekran Görüntüleri` klasörüne kaydedilir ve panoya kopyalanır. X11 oturumu
gerekir.

| Tuş | Araç |
|---|---|
| `M` | Fare: çizimler dururken alttaki pencereleri kullan. `Super+C` çizime döndürür |
| `V` | Seç, taşı. Çift tıklama yazıyı düzenler |
| `K` / `F` | Kalem / fosforlu kalem |
| `C` / `O` | Çizgi / ok |
| `D` / `E` | Dikdörtgen / elips |
| `Y` / `N` | Yazı / not |
| `S` | Sıralı numara |
| `X` | Silgi |

| Tuş | İşlem |
|---|---|
| `1`–`8` | Renk |
| Fare tekerleği | Kalınlık ve yazı boyu |
| `B` | Şekillerin içini doldur |
| `Shift` | Düz çizgi, kare, daire |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Geri al / yinele |
| `Delete` | Seçileni sil |
| `Ctrl+Delete` | Hepsini temizle |
| `T` | Tam ekranın görüntüsünü al |
| `A` | Seçilen alanın görüntüsünü al. `Esc` vazgeçer |
| `Esc` | Yazıyı bitir, sonra kapat |

## Geliştirme

```bash
cargo test
python3 -m unittest discover -s betik
```

Arayüz metinleri kodda `Metin("Türkçe", "İngilizce")` çiftleri olarak durur. Hata
bildirimleri ve katkılar için
[issue sayfasını](https://github.com/FarukSavur/tebesir/issues) kullanabilirsin.

## Lisans

[MIT](LICENSE)
