//! Arayüz dili. Sistem dili Türkçeyse Türkçe, değilse İngilizcedir.

use gtk::glib;
use std::sync::OnceLock;

/// Bir metnin Türkçesi ve İngilizcesi.
#[derive(Debug, Clone, Copy)]
pub struct Metin(pub &'static str, pub &'static str);

impl Metin {
    pub fn oku(self) -> &'static str {
        static TURKCE: OnceLock<bool> = OnceLock::new();
        if *TURKCE.get_or_init(|| turkce_mi(glib::language_names())) {
            self.0
        } else {
            self.1
        }
    }
}

/// Tercih sırasındaki ilk desteklenen dil Türkçe mi?
fn turkce_mi(diller: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
    diller
        .into_iter()
        .find_map(|d| match d.as_ref().split(['_', '.', '@']).next() {
            Some("tr") => Some(true),
            Some("en") => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn dil_secimi() {
        assert!(turkce_mi(["tr_TR.UTF-8", "tr", "C"]));
        assert!(!turkce_mi(["en_US.UTF-8", "tr", "C"]));
        // Desteklenmeyen dilde sıradaki tercih, o da yoksa İngilizce.
        assert!(turkce_mi(["de_DE", "tr", "C"]));
        assert!(!turkce_mi(["de_DE", "C"]));
        assert!(!turkce_mi(["trw_PK", "C"]));
        assert!(!turkce_mi(Vec::<String>::new()));
    }
}
