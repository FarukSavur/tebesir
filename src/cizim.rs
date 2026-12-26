//! Çizim modeli: öğeler, geri alma ve isabet hesabı. Arayüzden bağımsızdır.

use std::f64::consts::PI;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nokta {
    pub x: f64,
    pub y: f64,
}

impl Nokta {
    pub fn yeni(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn uzaklik(self, o: Self) -> f64 {
        (self.x - o.x).hypot(self.y - o.y)
    }

    fn kaydir(self, dx: f64, dy: f64) -> Self {
        Self::yeni(self.x + dx, self.y + dy)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Renk(pub f64, pub f64, pub f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alan {
    pub x: f64,
    pub y: f64,
    pub en: f64,
    pub boy: f64,
}

impl Alan {
    pub fn koseler(a: Nokta, b: Nokta) -> Self {
        Self {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
            en: (a.x - b.x).abs(),
            boy: (a.y - b.y).abs(),
        }
    }

    pub fn genislet(self, pay: f64) -> Self {
        Self {
            x: self.x - pay,
            y: self.y - pay,
            en: self.en + 2.0 * pay,
            boy: self.boy + 2.0 * pay,
        }
    }

    pub fn icerir(self, n: Nokta) -> bool {
        n.x >= self.x && n.x <= self.x + self.en && n.y >= self.y && n.y <= self.y + self.boy
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arac {
    /// Çizimler durur, tıklamalar alttaki pencerelere geçer.
    Fare,
    Sec,
    Kalem,
    Fosforlu,
    Cizgi,
    Ok,
    Dikdortgen,
    Elips,
    Yazi,
    Not,
    Numara,
    Silgi,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Sekil {
    Serbest {
        noktalar: Vec<Nokta>,
        fosforlu: bool,
    },
    Cizgi {
        a: Nokta,
        b: Nokta,
    },
    Ok {
        a: Nokta,
        b: Nokta,
    },
    Dikdortgen {
        a: Nokta,
        b: Nokta,
        dolu: bool,
    },
    Elips {
        a: Nokta,
        b: Nokta,
        dolu: bool,
    },
    /// `boyut`, yazının ölçülen eni ve boyudur.
    Yazi {
        konum: Nokta,
        metin: String,
        boyut: (f64, f64),
    },
    /// `boyut`, kenar boşlukları dahil kâğıdın eni ve boyudur.
    Not {
        konum: Nokta,
        metin: String,
        boyut: (f64, f64),
    },
    Numara {
        konum: Nokta,
        no: u32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Oge {
    /// Görünüş değişince kimlik de değişir. Çizim önbelleği buna dayanır.
    pub id: u64,
    pub sekil: Sekil,
    pub renk: Renk,
    pub kalinlik: f64,
}

/// Fosforlu kalem, aynı ayarda normal kalemden kalındır.
pub const FOSFORLU_KATI: f64 = 4.0;

impl Oge {
    pub fn cizgi_eni(&self) -> f64 {
        match self.sekil {
            Sekil::Serbest { fosforlu: true, .. } => self.kalinlik * FOSFORLU_KATI,
            _ => self.kalinlik,
        }
    }

    pub fn ok_ucu(&self) -> f64 {
        10.0 + self.kalinlik * 2.6
    }

    pub fn numara_yaricapi(&self) -> f64 {
        12.0 + self.kalinlik * 1.4
    }

    pub fn yazi_boyu(&self) -> f64 {
        yazi_boyu(self.kalinlik)
    }

    /// Çizimin kapladığı alan, çizgi kalınlığı dahil.
    pub fn sinir(&self) -> Alan {
        let yari = self.cizgi_eni() / 2.0 + 2.0;
        match &self.sekil {
            Sekil::Serbest { noktalar, .. } => {
                let ilk = noktalar.first().copied().unwrap_or(Nokta::yeni(0.0, 0.0));
                let (mut k, mut b) = (ilk, ilk);
                for n in noktalar {
                    k = Nokta::yeni(k.x.min(n.x), k.y.min(n.y));
                    b = Nokta::yeni(b.x.max(n.x), b.y.max(n.y));
                }
                Alan::koseler(k, b).genislet(yari)
            }
            Sekil::Ok { a, b } => Alan::koseler(*a, *b).genislet(yari + self.ok_ucu()),
            Sekil::Cizgi { a, b } | Sekil::Dikdortgen { a, b, .. } | Sekil::Elips { a, b, .. } => {
                Alan::koseler(*a, *b).genislet(yari)
            }
            Sekil::Yazi { konum, boyut, .. } | Sekil::Not { konum, boyut, .. } => Alan {
                x: konum.x,
                y: konum.y,
                en: boyut.0,
                boy: boyut.1,
            }
            .genislet(8.0),
            Sekil::Numara { konum, .. } => {
                Alan::koseler(*konum, *konum).genislet(self.numara_yaricapi() + 3.0)
            }
        }
    }

    /// Nokta öğenin üstünde mi? `pay`, çizgiye eklenen tıklama payıdır.
    pub fn isabet(&self, n: Nokta, pay: f64) -> bool {
        let sinir = self.cizgi_eni() / 2.0 + pay;
        match &self.sekil {
            Sekil::Serbest { noktalar, .. } => match noktalar.as_slice() {
                [tek] => tek.uzaklik(n) <= sinir,
                cok => cok
                    .windows(2)
                    .any(|p| parcaya_uzaklik(n, p[0], p[1]) <= sinir),
            },
            Sekil::Cizgi { a, b } | Sekil::Ok { a, b } => parcaya_uzaklik(n, *a, *b) <= sinir,
            Sekil::Dikdortgen { a, b, dolu } => {
                let alan = Alan::koseler(*a, *b);
                let ic = alan.genislet(-sinir);
                let icte = ic.en > 0.0 && ic.boy > 0.0 && ic.icerir(n);
                alan.genislet(sinir).icerir(n) && (*dolu || !icte)
            }
            Sekil::Elips { a, b, dolu } => {
                let alan = Alan::koseler(*a, *b);
                let (ry, rd) = (alan.en / 2.0, alan.boy / 2.0);
                let (dx, dy) = (n.x - alan.x - ry, n.y - alan.y - rd);
                let icinde = |p: f64| {
                    let (e, b) = (ry + p, rd + p);
                    e > 0.0 && b > 0.0 && (dx / e).powi(2) + (dy / b).powi(2) <= 1.0
                };
                icinde(sinir) && (*dolu || !icinde(-sinir))
            }
            Sekil::Numara { konum, .. } => konum.uzaklik(n) <= self.numara_yaricapi() + pay,
            Sekil::Yazi { .. } | Sekil::Not { .. } => self.sinir().icerir(n),
        }
    }

    fn kaydir(&mut self, dx: f64, dy: f64) {
        match &mut self.sekil {
            Sekil::Serbest { noktalar, .. } => {
                for n in noktalar {
                    *n = n.kaydir(dx, dy);
                }
            }
            Sekil::Cizgi { a, b }
            | Sekil::Ok { a, b }
            | Sekil::Dikdortgen { a, b, .. }
            | Sekil::Elips { a, b, .. } => {
                *a = a.kaydir(dx, dy);
                *b = b.kaydir(dx, dy);
            }
            Sekil::Yazi { konum, .. } | Sekil::Not { konum, .. } | Sekil::Numara { konum, .. } => {
                *konum = konum.kaydir(dx, dy);
            }
        }
    }
}

pub fn yazi_boyu(kalinlik: f64) -> f64 {
    (14.0 + kalinlik * 2.4).round()
}

fn parcaya_uzaklik(n: Nokta, a: Nokta, b: Nokta) -> f64 {
    let (vx, vy) = (b.x - a.x, b.y - a.y);
    let kare = vx * vx + vy * vy;
    if kare == 0.0 {
        return n.uzaklik(a);
    }
    let t = (((n.x - a.x) * vx + (n.y - a.y) * vy) / kare).clamp(0.0, 1.0);
    n.uzaklik(a.kaydir(t * vx, t * vy))
}

/// Shift basılıyken çizginin açısını 45 derecenin katına oturtur.
pub fn aciya_oturt(a: Nokta, b: Nokta) -> Nokta {
    let adim = PI / 4.0;
    let aci = ((b.y - a.y).atan2(b.x - a.x) / adim).round() * adim;
    let boy = a.uzaklik(b);
    a.kaydir(boy * aci.cos(), boy * aci.sin())
}

/// Shift basılıyken şekli kareye tamamlar.
pub fn kareye_oturt(a: Nokta, b: Nokta) -> Nokta {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let kenar = dx.abs().max(dy.abs());
    a.kaydir(kenar.copysign(dx), kenar.copysign(dy))
}

type Ogeler = Vec<Rc<Oge>>;

/// Ekrandaki bütün öğeler ve değişiklik geçmişi. Her açık değişiklik işlevi
/// tek geri alma adımıdır.
#[derive(Default)]
pub struct Belge {
    ogeler: Ogeler,
    geri: Vec<Ogeler>,
    ileri: Vec<Ogeler>,
    son_id: u64,
}

impl Belge {
    pub fn ogeler(&self) -> &[Rc<Oge>] {
        &self.ogeler
    }

    pub fn al(&self, id: u64) -> Option<&Rc<Oge>> {
        self.ogeler.iter().find(|o| o.id == id)
    }

    pub fn geri_alinir(&self) -> bool {
        !self.geri.is_empty()
    }

    pub fn yinelenir(&self) -> bool {
        !self.ileri.is_empty()
    }

    fn adim(&mut self) {
        self.geri.push(self.ogeler.clone());
        self.ileri.clear();
    }

    fn yeni_id(&mut self) -> u64 {
        self.son_id += 1;
        self.son_id
    }

    pub fn ekle(&mut self, mut oge: Oge) -> u64 {
        self.adim();
        oge.id = self.yeni_id();
        self.ogeler.push(Rc::new(oge));
        self.son_id
    }

    /// Öğeyi sırasını koruyarak değiştirir ve yeni kimliğini döndürür.
    pub fn degistir(&mut self, id: u64, islev: impl FnOnce(&mut Oge)) -> Option<u64> {
        let sira = self.ogeler.iter().position(|o| o.id == id)?;
        let mut yeni = (*self.ogeler[sira]).clone();
        islev(&mut yeni);
        if yeni == *self.ogeler[sira] {
            return Some(id);
        }
        self.adim();
        yeni.id = self.yeni_id();
        self.ogeler[sira] = Rc::new(yeni);
        Some(self.son_id)
    }

    pub fn tasi(&mut self, id: u64, dx: f64, dy: f64) -> Option<u64> {
        self.degistir(id, |o| o.kaydir(dx, dy))
    }

    /// Verilen kimlikleri tek adımda siler.
    pub fn sil(&mut self, idler: &[u64]) {
        if self.ogeler.iter().any(|o| idler.contains(&o.id)) {
            self.adim();
            self.ogeler.retain(|o| !idler.contains(&o.id));
        }
    }

    pub fn temizle(&mut self) {
        if !self.ogeler.is_empty() {
            self.adim();
            self.ogeler.clear();
        }
    }

    pub fn geri_al(&mut self) {
        if let Some(onceki) = self.geri.pop() {
            self.ileri.push(std::mem::replace(&mut self.ogeler, onceki));
        }
    }

    pub fn yinele(&mut self) {
        if let Some(sonraki) = self.ileri.pop() {
            self.geri.push(std::mem::replace(&mut self.ogeler, sonraki));
        }
    }

    /// Noktadaki en üst öğe.
    pub fn bul(&self, n: Nokta, pay: f64) -> Option<&Rc<Oge>> {
        self.ogeler.iter().rev().find(|o| o.isabet(n, pay))
    }

    pub fn sonraki_numara(&self) -> u32 {
        let en_buyuk = self.ogeler.iter().filter_map(|o| match o.sekil {
            Sekil::Numara { no, .. } => Some(no),
            _ => None,
        });
        en_buyuk.max().unwrap_or(0) + 1
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn n(x: f64, y: f64) -> Nokta {
        Nokta::yeni(x, y)
    }

    fn oge(sekil: Sekil) -> Oge {
        Oge {
            id: 0,
            sekil,
            renk: Renk(1.0, 0.0, 0.0),
            kalinlik: 4.0,
        }
    }

    fn cizgi() -> Oge {
        oge(Sekil::Cizgi {
            a: n(0.0, 0.0),
            b: n(100.0, 0.0),
        })
    }

    #[test]
    fn geri_al_ve_yinele() {
        let mut b = Belge::default();
        b.ekle(cizgi());
        b.ekle(cizgi());
        b.temizle();
        assert!(b.ogeler().is_empty());
        b.geri_al();
        assert_eq!(b.ogeler().len(), 2);
        b.geri_al();
        assert_eq!(b.ogeler().len(), 1);
        b.yinele();
        assert_eq!(b.ogeler().len(), 2);
        // Yeni çizim, yinelenecekleri siler.
        b.ekle(cizgi());
        assert!(!b.yinelenir());
    }

    #[test]
    fn bos_degisiklik_adim_sayilmaz() {
        let mut b = Belge::default();
        b.temizle();
        b.sil(&[7]);
        assert!(!b.geri_alinir());
        let id = b.ekle(cizgi());
        assert_eq!(b.tasi(id, 0.0, 0.0), Some(id));
        b.geri_al();
        assert!(!b.geri_alinir());
    }

    #[test]
    fn tasinan_oge_yeni_kimlik_alir_ve_sirasini_korur() {
        let mut b = Belge::default();
        let ilk = b.ekle(cizgi());
        b.ekle(cizgi());
        let yeni = b.tasi(ilk, 10.0, 5.0).unwrap();
        assert_ne!(ilk, yeni);
        assert_eq!(b.ogeler()[0].id, yeni);
        assert_eq!(
            b.ogeler()[0].sekil,
            Sekil::Cizgi {
                a: n(10.0, 5.0),
                b: n(110.0, 5.0)
            }
        );
    }

    #[test]
    fn toplu_silme_tek_adimdir() {
        let mut b = Belge::default();
        let (x, y) = (b.ekle(cizgi()), b.ekle(cizgi()));
        b.sil(&[x, y]);
        b.geri_al();
        assert_eq!(b.ogeler().len(), 2);
    }

    #[test]
    fn cizgi_isabeti() {
        assert!(cizgi().isabet(n(50.0, 5.0), 4.0));
        assert!(!cizgi().isabet(n(50.0, 9.0), 4.0));
        assert!(!cizgi().isabet(n(120.0, 0.0), 4.0));
    }

    #[test]
    fn bos_sekilin_ici_isabet_sayilmaz() {
        let (a, b) = (n(100.0, 100.0), n(0.0, 0.0));
        for dolu in [false, true] {
            let d = oge(Sekil::Dikdortgen { a, b, dolu });
            let e = oge(Sekil::Elips { a, b, dolu });
            assert_eq!(d.isabet(n(50.0, 50.0), 4.0), dolu);
            assert_eq!(e.isabet(n(50.0, 50.0), 4.0), dolu);
            assert!(d.isabet(n(0.0, 50.0), 4.0));
            assert!(e.isabet(n(0.0, 50.0), 4.0));
            assert!(!e.isabet(n(2.0, 2.0), 4.0));
        }
    }

    #[test]
    fn ustteki_oge_bulunur() {
        let mut b = Belge::default();
        b.ekle(cizgi());
        let ust = b.ekle(cizgi());
        assert_eq!(b.bul(n(10.0, 0.0), 4.0).unwrap().id, ust);
        assert!(b.bul(n(10.0, 90.0), 4.0).is_none());
    }

    #[test]
    fn tek_nokta_kalem_isabeti() {
        let o = oge(Sekil::Serbest {
            noktalar: vec![n(5.0, 5.0)],
            fosforlu: false,
        });
        assert!(o.isabet(n(6.0, 6.0), 0.0));
        assert!(o.sinir().icerir(n(5.0, 5.0)));
    }

    #[test]
    fn numara_en_buyukten_surer() {
        let mut b = Belge::default();
        assert_eq!(b.sonraki_numara(), 1);
        for _ in 0..3 {
            let no = b.sonraki_numara();
            b.ekle(oge(Sekil::Numara {
                konum: n(0.0, 0.0),
                no,
            }));
        }
        let ilk = b.ogeler()[0].id;
        b.sil(&[ilk]);
        assert_eq!(b.sonraki_numara(), 4);
    }

    #[test]
    fn shift_oturtmalari() {
        let c = aciya_oturt(n(0.0, 0.0), n(100.0, 8.0));
        assert!(c.y.abs() < 1e-9 && c.x > 100.0);
        assert_eq!(kareye_oturt(n(0.0, 0.0), n(-30.0, 50.0)), n(-50.0, 50.0));
    }
}
