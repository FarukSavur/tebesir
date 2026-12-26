//! Araç çubuğu.

use crate::boya::ok_ciz;
use crate::cizim::{Arac, Nokta, Renk};
use crate::dil::Metin;
use gtk::{cairo, prelude::*};
use std::f64::consts::PI;
use std::rc::Rc;

/// Adı, kısayolu ve kısayol tuşu.
pub const ARACLAR: [(Arac, Metin, char); 12] = [
    (
        Arac::Fare,
        Metin(
            "Fare: çizimler dururken alttaki pencereleri kullan",
            "Mouse: use the windows below while the drawings stay",
        ),
        'm',
    ),
    (Arac::Sec, Metin("Seç ve taşı", "Select and move"), 'v'),
    (Arac::Kalem, Metin("Kalem", "Pen"), 'k'),
    (Arac::Fosforlu, Metin("Fosforlu kalem", "Highlighter"), 'f'),
    (Arac::Cizgi, Metin("Çizgi", "Line"), 'c'),
    (Arac::Ok, Metin("Ok", "Arrow"), 'o'),
    (Arac::Dikdortgen, Metin("Dikdörtgen", "Rectangle"), 'd'),
    (Arac::Elips, Metin("Elips", "Ellipse"), 'e'),
    (Arac::Yazi, Metin("Yazı", "Text"), 'y'),
    (Arac::Not, Metin("Not", "Note"), 'n'),
    (Arac::Numara, Metin("Numara", "Number"), 's'),
    (Arac::Silgi, Metin("Silgi", "Eraser"), 'x'),
];

pub const RENKLER: [(Metin, Renk); 8] = [
    (Metin("Kırmızı", "Red"), Renk(0.93, 0.20, 0.23)),
    (Metin("Turuncu", "Orange"), Renk(1.0, 0.55, 0.10)),
    (Metin("Sarı", "Yellow"), Renk(1.0, 0.83, 0.12)),
    (Metin("Yeşil", "Green"), Renk(0.18, 0.76, 0.38)),
    (Metin("Mavi", "Blue"), Renk(0.16, 0.52, 0.96)),
    (Metin("Mor", "Purple"), Renk(0.64, 0.32, 0.90)),
    (Metin("Beyaz", "White"), Renk(1.0, 1.0, 1.0)),
    (Metin("Siyah", "Black"), Renk(0.08, 0.08, 0.10)),
];

pub const KALINLIKLAR: [(Metin, f64); 3] = [
    (Metin("İnce", "Thin"), 3.0),
    (Metin("Orta", "Medium"), 6.0),
    (Metin("Kalın", "Thick"), 12.0),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Istek {
    Arac(Arac),
    Renk(Renk),
    Kalinlik(f64),
    Dolgu,
    GeriAl,
    Yinele,
    Temizle,
    EkranGoruntusu,
    AlanGoruntusu,
    Kapat,
}

/// Çubukta gösterilen durum.
pub struct Gorunum {
    pub arac: Arac,
    pub renk: Renk,
    pub kalinlik: f64,
    pub dolu: bool,
    pub geri_alinir: bool,
    pub yinelenir: bool,
    pub bos: bool,
}

pub struct Cubuk {
    pub kutu: gtk::Box,
    pub tutamak: gtk::DrawingArea,
    dugmeler: Vec<(Istek, gtk::Button)>,
}

/// 24 birimlik karede çizilen simge.
fn simge(
    islev: impl Fn(&cairo::Context) -> Result<(), cairo::Error> + 'static,
) -> gtk::DrawingArea {
    let alan = gtk::DrawingArea::builder()
        .content_width(24)
        .content_height(24)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();
    alan.set_draw_func(move |alan, cr, en, boy| {
        let r = alan.color();
        cr.scale(f64::from(en) / 24.0, f64::from(boy) / 24.0);
        cr.set_source_rgba(
            r.red().into(),
            r.green().into(),
            r.blue().into(),
            r.alpha().into(),
        );
        cr.set_line_width(1.9);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_line_join(cairo::LineJoin::Round);
        if let Err(hata) = islev(cr) {
            eprintln!(
                "tebesir: {}: {hata}",
                Metin("simge çizilemedi", "couldn't draw an icon").oku()
            );
        }
    });
    alan
}

fn yol(cr: &cairo::Context, noktalar: &[(f64, f64)]) {
    for (i, (x, y)) in noktalar.iter().enumerate() {
        if i == 0 {
            cr.move_to(*x, *y);
        } else {
            cr.line_to(*x, *y);
        }
    }
}

fn arac_simgesi(cr: &cairo::Context, arac: Arac) -> Result<(), cairo::Error> {
    match arac {
        Arac::Fare => {
            yol(
                cr,
                &[
                    (6.0, 3.5),
                    (6.0, 18.0),
                    (9.8, 14.6),
                    (12.3, 20.2),
                    (14.8, 19.1),
                    (12.4, 13.7),
                    (17.4, 13.3),
                ],
            );
            cr.close_path();
            cr.fill()
        }
        Arac::Sec => {
            cr.set_dash(&[2.2, 3.6], 0.0);
            cr.rectangle(4.0, 4.0, 16.0, 16.0);
            cr.stroke()?;
            cr.set_dash(&[], 0.0);
            yol(cr, &[(12.0, 8.5), (12.0, 15.5)]);
            yol(cr, &[(8.5, 12.0), (15.5, 12.0)]);
            cr.stroke()
        }
        Arac::Kalem => {
            yol(
                cr,
                &[
                    (4.0, 20.0),
                    (5.2, 15.2),
                    (16.2, 4.2),
                    (19.8, 7.8),
                    (8.8, 18.8),
                ],
            );
            cr.close_path();
            yol(cr, &[(13.6, 6.8), (17.2, 10.4)]);
            cr.stroke()
        }
        Arac::Fosforlu => {
            yol(cr, &[(8.0, 11.5), (15.0, 3.8), (20.2, 9.0), (12.5, 16.0)]);
            cr.close_path();
            yol(cr, &[(8.0, 11.5), (7.0, 15.2), (8.8, 17.0), (12.5, 16.0)]);
            cr.stroke()?;
            cr.set_line_width(3.0);
            yol(cr, &[(4.0, 20.8), (20.0, 20.8)]);
            cr.stroke()
        }
        Arac::Cizgi => {
            yol(cr, &[(4.5, 19.5), (19.5, 4.5)]);
            cr.stroke()
        }
        Arac::Ok => ok_ciz(cr, Nokta::yeni(4.5, 19.5), Nokta::yeni(20.5, 3.5), 10.0),
        Arac::Dikdortgen => {
            cr.rectangle(3.5, 5.5, 17.0, 13.0);
            cr.stroke()
        }
        Arac::Elips => {
            cr.arc(12.0, 12.0, 8.5, 0.0, 2.0 * PI);
            cr.stroke()
        }
        Arac::Yazi => {
            cr.set_line_width(2.3);
            yol(cr, &[(5.0, 7.5), (5.0, 5.0), (19.0, 5.0), (19.0, 7.5)]);
            yol(cr, &[(12.0, 5.0), (12.0, 19.5)]);
            yol(cr, &[(9.0, 19.5), (15.0, 19.5)]);
            cr.stroke()
        }
        Arac::Not => {
            yol(
                cr,
                &[
                    (4.0, 4.0),
                    (20.0, 4.0),
                    (20.0, 14.0),
                    (14.0, 20.0),
                    (4.0, 20.0),
                ],
            );
            cr.close_path();
            yol(cr, &[(20.0, 14.0), (14.0, 14.0), (14.0, 20.0)]);
            yol(cr, &[(8.0, 8.8), (16.0, 8.8)]);
            cr.stroke()
        }
        Arac::Numara => {
            cr.arc(12.0, 12.0, 8.7, 0.0, 2.0 * PI);
            cr.stroke()?;
            yol(cr, &[(10.0, 9.8), (12.4, 8.0), (12.4, 16.2)]);
            cr.stroke()
        }
        Arac::Silgi => {
            yol(
                cr,
                &[
                    (3.8, 14.2),
                    (13.2, 4.8),
                    (19.6, 11.2),
                    (11.8, 19.0),
                    (8.6, 19.0),
                ],
            );
            cr.close_path();
            yol(cr, &[(8.4, 9.6), (14.8, 16.0)]);
            yol(cr, &[(11.8, 19.5), (20.0, 19.5)]);
            cr.stroke()
        }
    }
}

fn geri_oku(cr: &cairo::Context) -> Result<(), cairo::Error> {
    yol(cr, &[(8.5, 4.5), (4.0, 9.0), (8.5, 13.5)]);
    cr.move_to(4.0, 9.0);
    cr.line_to(14.5, 9.0);
    cr.arc(14.5, 14.2, 5.2, -PI / 2.0, PI / 2.0);
    cr.line_to(9.0, 19.4);
    cr.stroke()
}

fn istek_simgesi(cr: &cairo::Context, istek: Istek) -> Result<(), cairo::Error> {
    match istek {
        Istek::Arac(a) => arac_simgesi(cr, a),
        Istek::Renk(r) => {
            cr.arc(12.0, 12.0, 8.5, 0.0, 2.0 * PI);
            cr.set_source_rgb(r.0, r.1, r.2);
            cr.fill_preserve()?;
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.55);
            cr.set_line_width(1.2);
            cr.stroke()
        }
        Istek::Kalinlik(k) => {
            cr.arc(12.0, 12.0, 1.6 + k * 0.55, 0.0, 2.0 * PI);
            cr.fill()
        }
        Istek::Dolgu => {
            cr.rectangle(4.0, 4.0, 16.0, 16.0);
            cr.stroke()?;
            yol(cr, &[(20.0, 4.0), (20.0, 20.0), (4.0, 20.0)]);
            cr.close_path();
            cr.fill()
        }
        Istek::GeriAl => geri_oku(cr),
        Istek::Yinele => {
            cr.translate(24.0, 0.0);
            cr.scale(-1.0, 1.0);
            geri_oku(cr)
        }
        Istek::Temizle => {
            yol(cr, &[(4.0, 6.5), (20.0, 6.5)]);
            yol(cr, &[(9.0, 6.5), (9.0, 3.8), (15.0, 3.8), (15.0, 6.5)]);
            yol(cr, &[(6.0, 6.5), (7.0, 20.2), (17.0, 20.2), (18.0, 6.5)]);
            yol(cr, &[(10.2, 10.5), (10.2, 16.5)]);
            yol(cr, &[(13.8, 10.5), (13.8, 16.5)]);
            cr.stroke()
        }
        Istek::EkranGoruntusu => {
            // Fotoğraf makinesi
            yol(
                cr,
                &[
                    (3.5, 7.5),
                    (7.5, 7.5),
                    (9.2, 4.8),
                    (14.8, 4.8),
                    (16.5, 7.5),
                    (20.5, 7.5),
                    (20.5, 19.0),
                    (3.5, 19.0),
                ],
            );
            cr.close_path();
            cr.stroke()?;
            cr.arc(12.0, 13.0, 3.3, 0.0, 2.0 * PI);
            cr.stroke()
        }
        Istek::AlanGoruntusu => {
            // Dört köşe ve ortada mercek
            for (x, y) in [(3.5, 3.5), (20.5, 3.5), (3.5, 20.5), (20.5, 20.5)] {
                let ic = |k: f64| if k < 12.0 { k + 4.5 } else { k - 4.5 };
                yol(cr, &[(ic(x), y), (x, y), (x, ic(y))]);
            }
            cr.stroke()?;
            cr.arc(12.0, 12.0, 3.6, 0.0, 2.0 * PI);
            cr.stroke()
        }
        Istek::Kapat => {
            yol(cr, &[(6.0, 6.0), (18.0, 18.0)]);
            yol(cr, &[(18.0, 6.0), (6.0, 18.0)]);
            cr.stroke()
        }
    }
}

impl Cubuk {
    pub fn yeni(istek: impl Fn(Istek) + 'static) -> Self {
        let kutu = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(2)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Start)
            .css_classes(["cubuk"])
            .build();
        let tutamak = simge(|cr| {
            for x in [9.0, 15.0] {
                for y in [6.0, 12.0, 18.0] {
                    cr.arc(x, y, 1.5, 0.0, 2.0 * PI);
                    cr.fill()?;
                }
            }
            Ok(())
        });
        tutamak.set_tooltip_text(Some(Metin("Çubuğu taşı", "Move the toolbar").oku()));
        tutamak.set_cursor_from_name(Some("grab"));
        kutu.append(&tutamak);

        let gruplar: [Vec<(Istek, String)>; 5] = [
            ARACLAR
                .iter()
                .map(|(a, ad, tus)| {
                    let tus = tus.to_uppercase();
                    (Istek::Arac(*a), format!("{} ({tus})", ad.oku()))
                })
                .collect(),
            RENKLER
                .iter()
                .enumerate()
                .map(|(i, (ad, r))| (Istek::Renk(*r), format!("{} ({})", ad.oku(), i + 1)))
                .collect(),
            KALINLIKLAR
                .iter()
                .map(|(ad, k)| {
                    (
                        Istek::Kalinlik(*k),
                        format!(
                            "{} ({})",
                            ad.oku(),
                            Metin("fare tekerleği", "mouse wheel").oku()
                        ),
                    )
                })
                .chain([(
                    Istek::Dolgu,
                    Metin("Şekillerin içini doldur (B)", "Fill shapes (B)")
                        .oku()
                        .to_string(),
                )])
                .collect(),
            vec![
                (
                    Istek::GeriAl,
                    Metin("Geri al (Ctrl+Z)", "Undo (Ctrl+Z)").oku().to_string(),
                ),
                (
                    Istek::Yinele,
                    Metin("Yinele (Ctrl+Shift+Z)", "Redo (Ctrl+Shift+Z)")
                        .oku()
                        .to_string(),
                ),
                (
                    Istek::Temizle,
                    Metin("Hepsini temizle (Ctrl+Delete)", "Clear all (Ctrl+Delete)")
                        .oku()
                        .to_string(),
                ),
            ],
            vec![
                (
                    Istek::EkranGoruntusu,
                    Metin(
                        "Tam ekranın görüntüsünü al (T)",
                        "Take a full-screen screenshot (T)",
                    )
                    .oku()
                    .to_string(),
                ),
                (
                    Istek::AlanGoruntusu,
                    Metin(
                        "Seçtiğin alanın görüntüsünü al (A)",
                        "Take a screenshot of an area (A)",
                    )
                    .oku()
                    .to_string(),
                ),
                (
                    Istek::Kapat,
                    Metin("Kapat (Esc)", "Close (Esc)").oku().to_string(),
                ),
            ],
        ];

        let islev = Rc::new(istek);
        let mut dugmeler = Vec::new();
        for grup in gruplar {
            kutu.append(&gtk::Separator::new(gtk::Orientation::Vertical));
            for (istek, ipucu) in grup {
                let dugme = gtk::Button::builder()
                    .child(&simge(move |cr| istek_simgesi(cr, istek)))
                    .tooltip_text(&ipucu)
                    // Klavye çizimde kalır, tuşlar düğmeyi tetiklemez.
                    .focusable(false)
                    .focus_on_click(false)
                    .build();
                dugme.update_property(&[gtk::accessible::Property::Label(&ipucu)]);
                let islev = islev.clone();
                dugme.connect_clicked(move |_| islev(istek));
                kutu.append(&dugme);
                dugmeler.push((istek, dugme));
            }
        }
        Self {
            kutu,
            tutamak,
            dugmeler,
        }
    }

    pub fn guncelle(&self, g: &Gorunum) {
        for (istek, dugme) in &self.dugmeler {
            let secili = match *istek {
                Istek::Arac(a) => a == g.arac,
                Istek::Renk(r) => r == g.renk,
                Istek::Kalinlik(k) => k == g.kalinlik,
                Istek::Dolgu => g.dolu,
                _ => false,
            };
            if secili {
                dugme.add_css_class("secili");
            } else {
                dugme.remove_css_class("secili");
            }
            match istek {
                Istek::GeriAl => dugme.set_sensitive(g.geri_alinir),
                Istek::Yinele => dugme.set_sensitive(g.yinelenir),
                Istek::Temizle => dugme.set_sensitive(!g.bos),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ingilizce_adlarda_turkce_harf_yok() {
        let adlar = ARACLAR
            .iter()
            .map(|a| a.1)
            .chain(RENKLER.iter().map(|r| r.0))
            .chain(KALINLIKLAR.iter().map(|k| k.0));
        for Metin(tr, en) in adlar {
            assert!(!tr.is_empty() && !en.is_empty());
            assert!(!en.contains(['ı', 'ğ', 'ş', 'İ', 'ç', 'ö', 'ü']), "{en}");
        }
    }
}
