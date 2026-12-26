//! Ekran görüntüsü için seçilen alanın fareyle değiştirilmesi.

use crate::cizim::{Alan, Nokta};

/// Kenarın bu kadar yakını onu tutar.
const TUTMA_PAYI: f64 = 9.0;

/// Sürüklemenin alanda neyi değiştirdiği.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tutus {
    /// Alanın dışından başlar, yeni alan çizer.
    Yeni,
    Tasi,
    /// Tutulan kenarlar: -1 sol veya üst, 1 sağ veya alt, 0 hiçbiri.
    Kenar(i8, i8),
}

/// Koordinatın yakın olduğu uç. Dar alanda en yakın uç seçilir.
fn uc(k: f64, bas: f64, son: f64) -> i8 {
    let (b, s) = ((k - bas).abs(), (k - son).abs());
    match b.min(s) <= TUTMA_PAYI {
        true if b < s => -1,
        true => 1,
        false => 0,
    }
}

impl Tutus {
    pub fn bul(a: Alan, n: Nokta) -> Self {
        if a.en <= 0.0 || a.boy <= 0.0 || !a.genislet(TUTMA_PAYI).icerir(n) {
            return Self::Yeni;
        }
        match (uc(n.x, a.x, a.x + a.en), uc(n.y, a.y, a.y + a.boy)) {
            (0, 0) => Self::Tasi,
            (x, y) => Self::Kenar(x, y),
        }
    }

    /// Fare `bas` noktasından `n` noktasına gelince alanın aldığı hal.
    /// Alan (0, 0) ile `sinir` arasında kalır.
    pub fn uygula(self, a: Alan, bas: Nokta, n: Nokta, sinir: (f64, f64)) -> Alan {
        let kirp = |n: Nokta| Nokta::yeni(n.x.clamp(0.0, sinir.0), n.y.clamp(0.0, sinir.1));
        let (dx, dy) = (n.x - bas.x, n.y - bas.y);
        match self {
            Self::Yeni => Alan::koseler(kirp(bas), kirp(n)),
            Self::Tasi => Alan {
                x: (a.x + dx).clamp(0.0, (sinir.0 - a.en).max(0.0)),
                y: (a.y + dy).clamp(0.0, (sinir.1 - a.boy).max(0.0)),
                ..a
            },
            Self::Kenar(x, y) => {
                let mut ust = Nokta::yeni(a.x, a.y);
                let mut alt = Nokta::yeni(a.x + a.en, a.y + a.boy);
                match x {
                    -1 => ust.x += dx,
                    1 => alt.x += dx,
                    _ => {}
                }
                match y {
                    -1 => ust.y += dy,
                    1 => alt.y += dy,
                    _ => {}
                }
                Alan::koseler(kirp(ust), kirp(alt))
            }
        }
    }

    pub fn imlec(self) -> &'static str {
        match self {
            Self::Yeni => "crosshair",
            Self::Tasi => "move",
            Self::Kenar(0, _) => "ns-resize",
            Self::Kenar(_, 0) => "ew-resize",
            Self::Kenar(x, y) if x == y => "nwse-resize",
            Self::Kenar(..) => "nesw-resize",
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    const A: Alan = Alan {
        x: 100.0,
        y: 100.0,
        en: 200.0,
        boy: 100.0,
    };
    const SINIR: (f64, f64) = (1000.0, 800.0);

    fn n(x: f64, y: f64) -> Nokta {
        Nokta::yeni(x, y)
    }

    fn sonuc(bas: Nokta, son: Nokta) -> (f64, f64, f64, f64) {
        let a = Tutus::bul(A, bas).uygula(A, bas, son, SINIR);
        (a.x, a.y, a.en, a.boy)
    }

    #[test]
    fn tutulan_yer() {
        assert_eq!(Tutus::bul(A, n(200.0, 150.0)), Tutus::Tasi);
        assert_eq!(Tutus::bul(A, n(97.0, 104.0)), Tutus::Kenar(-1, -1));
        assert_eq!(Tutus::bul(A, n(300.0, 150.0)), Tutus::Kenar(1, 0));
        assert_eq!(Tutus::bul(A, n(200.0, 205.0)), Tutus::Kenar(0, 1));
        assert_eq!(Tutus::bul(A, n(50.0, 150.0)), Tutus::Yeni);
        let bos = Alan {
            en: 0.0,
            boy: 0.0,
            ..A
        };
        assert_eq!(Tutus::bul(bos, n(100.0, 100.0)), Tutus::Yeni);
    }

    #[test]
    fn boyut_degisir() {
        let kose = sonuc(n(300.0, 200.0), n(350.0, 260.0));
        assert_eq!(kose, (100.0, 100.0, 250.0, 160.0));
        let sol = sonuc(n(100.0, 150.0), n(60.0, 400.0));
        assert_eq!(sol, (60.0, 100.0, 240.0, 100.0));
        // Karşı kenarı geçince alan ters döner.
        let ters = sonuc(n(300.0, 150.0), n(50.0, 150.0));
        assert_eq!(ters, (50.0, 100.0, 50.0, 100.0));
    }

    #[test]
    fn ekranda_kalir() {
        let tasi = sonuc(n(200.0, 150.0), n(2000.0, -500.0));
        assert_eq!(tasi, (800.0, 0.0, 200.0, 100.0));
        let kose = sonuc(n(300.0, 200.0), n(5000.0, 5000.0));
        assert_eq!(kose, (100.0, 100.0, 900.0, 700.0));
    }
}
