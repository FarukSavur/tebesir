//! Ekran görüntüsünü resme çevirir ve kaydeder.

use crate::cizim::Alan;
use crate::dil::Metin;
use gtk::{gdk, glib, prelude::*};
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

const KLASOR: Metin = Metin("Ekran Görüntüleri", "Screenshots");

/// Ekranın piksel olarak bir bölümü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bolge {
    pub x: i16,
    pub y: i16,
    pub en: u16,
    pub boy: u16,
}

impl Bolge {
    /// Alanı tam piksellere genişletir ve ekranın içinde tutar.
    /// Görünür bir bölüm kalmazsa None döner.
    pub fn yeni(alan: Alan, (ekran_en, ekran_boy): (u32, u32)) -> Option<Self> {
        let sinir = |d: f64, en_cok: u32| d.clamp(0.0, f64::from(en_cok.min(i16::MAX as u32)));
        let (x, sag) = (
            sinir(alan.x.floor(), ekran_en),
            sinir((alan.x + alan.en).ceil(), ekran_en),
        );
        let (y, alt) = (
            sinir(alan.y.floor(), ekran_boy),
            sinir((alan.y + alan.boy).ceil(), ekran_boy),
        );
        (sag > x && alt > y).then_some(Self {
            x: x as i16,
            y: y as i16,
            en: (sag - x) as u16,
            boy: (alt - y) as u16,
        })
    }
}

/// X11'in mavi, yeşil, kırmızı, boş sıralı verisinden resim üretir.
pub fn resim(mut veri: Vec<u8>, b: Bolge) -> gdk::Texture {
    // Boş baytın değeri belirsizdir, resim saydam görünmesin.
    for piksel in veri.as_chunks_mut::<4>().0 {
        piksel[3] = 255;
    }
    gdk::MemoryTexture::new(
        b.en.into(),
        b.boy.into(),
        gdk::MemoryFormat::B8g8r8a8Premultiplied,
        &glib::Bytes::from_owned(veri),
        usize::from(b.en) * 4,
    )
    .upcast()
}

/// Resmi, Resimler klasöründeki ekran görüntülerinin yanına kaydeder.
pub fn kaydet(png: &[u8]) -> io::Result<PathBuf> {
    let resimler =
        glib::user_special_dir(glib::UserDirectory::Pictures).unwrap_or_else(glib::home_dir);
    let zaman = glib::DateTime::now_local()
        .and_then(|z| z.format("%Y-%m-%d %H-%M-%S"))
        .map_err(io::Error::other)?;
    yaz(
        &resimler.join(KLASOR.oku()),
        &format!("Tebeşir {zaman}"),
        png,
    )
}

/// Var olan dosyanın üstüne yazmaz, adın sonuna sayı ekler.
fn yaz(klasor: &Path, ad: &str, png: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(klasor)?;
    let mut no = 1;
    loop {
        let yol = klasor.join(match no {
            1 => format!("{ad}.png"),
            _ => format!("{ad} ({no}).png"),
        });
        match OpenOptions::new().write(true).create_new(true).open(&yol) {
            Ok(mut dosya) => {
                if let Err(hata) = dosya.write_all(png) {
                    let _ = fs::remove_file(&yol);
                    return Err(hata);
                }
                return Ok(yol);
            }
            Err(hata) if hata.kind() == ErrorKind::AlreadyExists => no += 1,
            Err(hata) => return Err(hata),
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn alan(x: f64, y: f64, en: f64, boy: f64) -> Alan {
        Alan { x, y, en, boy }
    }

    #[test]
    fn bolge_ekranda_kalir() {
        let ekran = (1920, 1080);
        let b = |a| Bolge::yeni(a, ekran).map(|b| (b.x, b.y, b.en, b.boy));
        assert_eq!(b(alan(10.4, 20.6, 30.0, 40.0)), Some((10, 20, 31, 41)));
        assert_eq!(b(alan(-5.0, -5.0, 20.0, 20.0)), Some((0, 0, 15, 15)));
        assert_eq!(
            b(alan(1900.0, 1070.0, 500.0, 500.0)),
            Some((1900, 1070, 20, 10))
        );
        assert_eq!(b(alan(3000.0, 0.0, 10.0, 10.0)), None);
        assert_eq!(b(alan(5.0, 5.0, 0.0, 0.0)), None);
    }

    #[test]
    fn ayni_adli_dosyanin_ustune_yazmaz() {
        let k = std::env::temp_dir().join(format!("tebesir-sinama-{}", std::process::id()));
        let _ = fs::remove_dir_all(&k);
        let ilk = yaz(&k, "a", b"1").unwrap();
        let ikinci = yaz(&k, "a", b"2").unwrap();
        assert_eq!(ilk, k.join("a.png"));
        assert_eq!(ikinci, k.join("a (2).png"));
        assert_eq!(fs::read(&ilk).unwrap(), b"1");
        fs::remove_dir_all(&k).unwrap();
    }
}
