//! Öğeleri cairo ile çizer.

use crate::cizim::{Alan, Nokta, Oge, Renk, Sekil};
use gtk::{cairo, gdk, glib, pango};
use pango::FontDescription;
use std::f64::consts::PI;

pub const YAZI_TIPI: &str = "Sans";
pub const NOT_PAYI: f64 = 14.0;
const NOT_KOSESI: f64 = 8.0;
const FOSFORLU_SAYDAMLIK: f64 = 0.42;

pub fn not_eni(yazi_boyu: f64) -> f64 {
    (yazi_boyu * 11.0).round()
}

/// Not kâğıdı, seçilen rengin açık tonudur.
pub fn kagit(r: Renk) -> Renk {
    let ac = |k: f64| k + (1.0 - k) * 0.62;
    Renk(ac(r.0), ac(r.1), ac(r.2))
}

pub fn not_yazisi() -> Renk {
    Renk(0.11, 0.11, 0.13)
}

/// Rengin üstünde okunan siyah veya beyaz.
pub fn karsit(r: Renk) -> Renk {
    if 0.299 * r.0 + 0.587 * r.1 + 0.114 * r.2 > 0.6 {
        Renk(0.1, 0.1, 0.12)
    } else {
        Renk(1.0, 1.0, 1.0)
    }
}

pub fn renk_ver(cr: &cairo::Context, r: Renk) {
    cr.set_source_rgb(r.0, r.1, r.2);
}

fn duzen(cr: &cairo::Context, metin: &str, boy: f64, en: Option<f64>) -> pango::Layout {
    let duzen = pangocairo::functions::create_layout(cr);
    let mut tip = FontDescription::from_string(YAZI_TIPI);
    tip.set_weight(pango::Weight::Semibold);
    tip.set_absolute_size(boy * f64::from(pango::SCALE));
    duzen.set_font_description(Some(&tip));
    if let Some(en) = en {
        duzen.set_width((en * f64::from(pango::SCALE)) as i32);
        duzen.set_wrap(pango::WrapMode::WordChar);
    }
    duzen.set_text(metin);
    duzen
}

/// Yazının veya notun kaplayacağı en ve boy.
pub fn yazi_olc(metin: &str, boy: f64, not: bool) -> Result<(f64, f64), cairo::Error> {
    let yuzey = cairo::ImageSurface::create(cairo::Format::ARgb32, 1, 1)?;
    let cr = cairo::Context::new(&yuzey)?;
    if not {
        let en = not_eni(boy);
        let d = duzen(&cr, metin, boy, Some(en - 2.0 * NOT_PAYI));
        Ok((en, f64::from(d.pixel_size().1) + 2.0 * NOT_PAYI))
    } else {
        let (en, yuk) = duzen(&cr, metin, boy, None).pixel_size();
        Ok((en.into(), yuk.into()))
    }
}

fn yuvarlak_kose(cr: &cairo::Context, a: Alan, r: f64) {
    cr.new_sub_path();
    cr.arc(a.x + a.en - r, a.y + r, r, -PI / 2.0, 0.0);
    cr.arc(a.x + a.en - r, a.y + a.boy - r, r, 0.0, PI / 2.0);
    cr.arc(a.x + r, a.y + a.boy - r, r, PI / 2.0, PI);
    cr.arc(a.x + r, a.y + r, r, PI, 1.5 * PI);
    cr.close_path();
}

/// Noktaların arasını eğriyle yumuşatır.
fn egri(cr: &cairo::Context, noktalar: &[Nokta]) {
    let orta = |a: Nokta, b: Nokta| Nokta::yeni((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let (Some(&ilk), Some(&son)) = (noktalar.first(), noktalar.last()) else {
        return;
    };
    cr.move_to(ilk.x, ilk.y);
    let mut bas = ilk;
    for p in noktalar.windows(2) {
        let (k, s) = (p[0], orta(p[0], p[1]));
        cr.curve_to(
            bas.x + (k.x - bas.x) * 2.0 / 3.0,
            bas.y + (k.y - bas.y) * 2.0 / 3.0,
            s.x + (k.x - s.x) * 2.0 / 3.0,
            s.y + (k.y - s.y) * 2.0 / 3.0,
            s.x,
            s.y,
        );
        bas = s;
    }
    cr.line_to(son.x, son.y);
}

pub fn ciz(cr: &cairo::Context, oge: &Oge) -> Result<(), cairo::Error> {
    renk_ver(cr, oge.renk);
    cr.set_line_width(oge.cizgi_eni());
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    match &oge.sekil {
        Sekil::Serbest { noktalar, fosforlu } => {
            if *fosforlu {
                let Renk(r, g, b) = oge.renk;
                cr.set_source_rgba(r, g, b, FOSFORLU_SAYDAMLIK);
            }
            egri(cr, noktalar);
            cr.stroke()
        }
        Sekil::Cizgi { a, b } => {
            cr.move_to(a.x, a.y);
            cr.line_to(b.x, b.y);
            cr.stroke()
        }
        Sekil::Ok { a, b } => ok_ciz(cr, *a, *b, oge.ok_ucu()),
        Sekil::Dikdortgen { a, b, dolu } => {
            let k = Alan::koseler(*a, *b);
            cr.rectangle(k.x, k.y, k.en, k.boy);
            if *dolu {
                cr.fill_preserve()?;
            }
            cr.stroke()
        }
        Sekil::Elips { a, b, dolu } => {
            let k = Alan::koseler(*a, *b);
            cr.save()?;
            cr.translate(k.x + k.en / 2.0, k.y + k.boy / 2.0);
            // Sıfır ölçek cairo'yu hata durumuna sokar.
            cr.scale((k.en / 2.0).max(0.01), (k.boy / 2.0).max(0.01));
            cr.new_sub_path();
            cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI);
            cr.restore()?;
            if *dolu {
                cr.fill_preserve()?;
            }
            cr.stroke()
        }
        Sekil::Yazi { konum, metin, .. } => {
            let d = duzen(cr, metin, oge.yazi_boyu(), None);
            cr.move_to(konum.x, konum.y);
            pangocairo::functions::show_layout(cr, &d);
            Ok(())
        }
        Sekil::Not {
            konum,
            metin,
            boyut,
        } => {
            let k = Alan {
                x: konum.x,
                y: konum.y,
                en: boyut.0,
                boy: boyut.1,
            };
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.22);
            yuvarlak_kose(cr, Alan { y: k.y + 3.0, ..k }, NOT_KOSESI);
            cr.fill()?;
            renk_ver(cr, kagit(oge.renk));
            yuvarlak_kose(cr, k, NOT_KOSESI);
            cr.fill()?;
            renk_ver(cr, not_yazisi());
            let d = duzen(cr, metin, oge.yazi_boyu(), Some(k.en - 2.0 * NOT_PAYI));
            cr.move_to(k.x + NOT_PAYI, k.y + NOT_PAYI);
            pangocairo::functions::show_layout(cr, &d);
            Ok(())
        }
        Sekil::Numara { konum, no } => {
            let r = oge.numara_yaricapi();
            cr.new_sub_path();
            cr.arc(konum.x, konum.y, r, 0.0, 2.0 * PI);
            cr.fill_preserve()?;
            let kenar = karsit(oge.renk);
            renk_ver(cr, kenar);
            cr.set_line_width(2.0);
            cr.stroke()?;
            let metin = no.to_string();
            let boy = if metin.len() > 2 { r * 0.8 } else { r * 1.1 };
            let d = duzen(cr, &metin, boy, None);
            let (en, yuk) = d.pixel_size();
            cr.move_to(
                konum.x - f64::from(en) / 2.0,
                konum.y - f64::from(yuk) / 2.0,
            );
            pangocairo::functions::show_layout(cr, &d);
            Ok(())
        }
    }
}

/// Çizgiyi ucun içinde bitirir ki kalın çizgi okun sivri ucunu kapatmasın.
pub fn ok_ciz(cr: &cairo::Context, a: Nokta, b: Nokta, uc: f64) -> Result<(), cairo::Error> {
    let boy = a.uzaklik(b);
    if boy == 0.0 {
        return Ok(());
    }
    let uc = uc.min(boy);
    let (yx, yy) = ((b.x - a.x) / boy, (b.y - a.y) / boy);
    let taban = Nokta::yeni(b.x - yx * uc, b.y - yy * uc);
    cr.move_to(a.x, a.y);
    cr.line_to(taban.x + yx * uc * 0.3, taban.y + yy * uc * 0.3);
    cr.stroke()?;
    let yari = uc * 0.52;
    cr.move_to(b.x, b.y);
    cr.line_to(taban.x - yy * yari, taban.y + yx * yari);
    cr.line_to(taban.x + yy * yari, taban.y - yx * yari);
    cr.close_path();
    cr.fill()
}

/// Öğenin çizildiği tam sayı kenarlı alan.
pub fn doku_alani(oge: &Oge) -> Alan {
    let s = oge.sinir();
    let (x, y) = (s.x.floor(), s.y.floor());
    Alan {
        x,
        y,
        en: (s.x + s.en).ceil() - x,
        boy: (s.y + s.boy).ceil() - y,
    }
}

/// Öğeyi bir kez çizip görüntüye çevirir. Görüntü ekran kartında kalır,
/// biten çizimler her karede yeniden çizilmez.
pub fn doku(oge: &Oge, olcek: i32) -> Result<gdk::MemoryTexture, cairo::Error> {
    let alan = doku_alani(oge);
    let (en, boy) = (alan.en as i32 * olcek, alan.boy as i32 * olcek);
    let mut yuzey = cairo::ImageSurface::create(cairo::Format::ARgb32, en, boy)?;
    {
        let cr = cairo::Context::new(&yuzey)?;
        cr.scale(olcek.into(), olcek.into());
        cr.translate(-alan.x, -alan.y);
        ciz(&cr, oge)?;
    }
    yuzey.flush();
    let adim = yuzey.stride() as usize;
    let veri = yuzey.data().map_err(|_| cairo::Error::SurfaceFinished)?;
    // Cairo'nun ARgb32 biçimi küçük uçlu işlemcide BGRA sıralıdır.
    Ok(gdk::MemoryTexture::new(
        en,
        boy,
        gdk::MemoryFormat::B8g8r8a8Premultiplied,
        &glib::Bytes::from(&veri[..]),
        adim,
    ))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yazi_olcusu_metinle_buyur() {
        let kisa = yazi_olc("Ağ", 24.0, false).unwrap();
        let uzun = yazi_olc("Ağ bağlantısı", 24.0, false).unwrap();
        let iki = yazi_olc("Ağ\nbağ", 24.0, false).unwrap();
        assert!(uzun.0 > kisa.0 && uzun.1 == kisa.1);
        assert!(iki.1 > kisa.1);
    }

    #[test]
    fn notun_eni_sabit_boyu_metne_gore() {
        let kisa = yazi_olc("a", 20.0, true).unwrap();
        let uzun = yazi_olc(&"uzun metin ".repeat(20), 20.0, true).unwrap();
        assert_eq!(kisa.0, uzun.0);
        assert!(uzun.1 > kisa.1 * 2.0);
    }

    #[test]
    fn butun_sekiller_sinirinin_icinde_kalir() {
        let (a, b) = (Nokta::yeni(60.0, 60.0), Nokta::yeni(140.0, 110.0));
        let metin = "Şğ".to_string();
        let olc = |not| yazi_olc("Şğ", crate::cizim::yazi_boyu(6.0), not).unwrap();
        let sekiller = [
            Sekil::Serbest {
                noktalar: vec![a, Nokta::yeni(90.0, 160.0), b],
                fosforlu: true,
            },
            Sekil::Cizgi { a, b },
            Sekil::Ok { a, b },
            Sekil::Dikdortgen { a, b, dolu: true },
            Sekil::Elips { a, b, dolu: false },
            Sekil::Yazi {
                konum: a,
                metin: metin.clone(),
                boyut: olc(false),
            },
            Sekil::Not {
                konum: a,
                metin,
                boyut: olc(true),
            },
            Sekil::Numara { konum: a, no: 12 },
        ];
        for sekil in sekiller {
            let oge = Oge {
                id: 1,
                sekil,
                renk: Renk(1.0, 0.0, 0.0),
                kalinlik: 6.0,
            };
            let mut y = cairo::ImageSurface::create(cairo::Format::ARgb32, 500, 400).unwrap();
            ciz(&cairo::Context::new(&y).unwrap(), &oge).unwrap();
            let adim = y.stride() as usize;
            let alan = doku_alani(&oge);
            let veri = y.data().unwrap();
            let mut boyali = 0;
            for (i, p) in veri.chunks(4).enumerate() {
                if p[3] > 0 {
                    boyali += 1;
                    let n = Nokta::yeni((i % (adim / 4)) as f64, (i / (adim / 4)) as f64);
                    assert!(alan.icerir(n), "{:?}: {n:?} {alan:?}", oge.sekil);
                }
            }
            assert!(boyali > 0, "{:?}", oge.sekil);
        }
    }
}
