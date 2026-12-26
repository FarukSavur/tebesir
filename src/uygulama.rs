//! Komut satırı ve uygulama ömrü.

use crate::dil::Metin;
use crate::pencere::Pencere;
use gtk::{gio, glib, prelude::*};
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

pub const UYGULAMA_KIMLIGI: &str = "io.tebesir.Tebesir";

const KULLANIM: Metin = Metin(
    "Kullanım: tebesir [--kapat]
  (seçeneksiz)  çizimi açar veya kapatır
  --kapat       uygulamadan çıkar",
    "Usage: tebesir [--kapat]
  (no option)  opens or closes the drawing
  --kapat      quits the app",
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Komut {
    AcKapat,
    Kapat,
}

/// Program adı hariç argümanları çözer.
pub fn komut_coz(argumanlar: &[String]) -> Option<Komut> {
    let argumanlar: Vec<&str> = argumanlar.iter().map(String::as_str).collect();
    match argumanlar[..] {
        [] => Some(Komut::AcKapat),
        ["--kapat"] => Some(Komut::Kapat),
        _ => None,
    }
}

pub fn calistir() -> glib::ExitCode {
    let argumanlar: Vec<String> = std::env::args().skip(1).collect();
    if komut_coz(&argumanlar).is_none() {
        eprintln!("{}", KULLANIM.oku());
        return glib::ExitCode::from(2);
    }

    let app = gtk::Application::new(
        Some(UYGULAMA_KIMLIGI),
        gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    // Çizimler ve hızlı açılış için pencere gizliyken de çalışır. Yalnızca asıl
    // örnekte tutulur, yoksa komutu ileten ikinci süreç hiç kapanmaz.
    let tutucu = RefCell::new(None);
    app.connect_startup(move |app| {
        tutucu.replace(Some(app.hold()));
        gtk::Window::set_default_icon_name(UYGULAMA_KIMLIGI);
    });

    let pencere: OnceCell<Rc<Pencere>> = OnceCell::new();
    app.connect_command_line(move |app, satir| {
        let argumanlar: Vec<String> = satir
            .arguments()
            .iter()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        match komut_coz(&argumanlar) {
            Some(Komut::AcKapat) => pencere.get_or_init(|| Pencere::yeni(app)).ac_kapat(),
            Some(Komut::Kapat) => {
                // Önce komutu gönderen sürece yanıt gider, sonra çıkılır.
                let app = app.clone();
                glib::idle_add_local_once(move || app.quit());
            }
            None => return glib::ExitCode::from(2),
        }
        glib::ExitCode::SUCCESS
    });
    app.run()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn komutlar_cozulur() {
        let c = |a: &[&str]| komut_coz(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(c(&[]), Some(Komut::AcKapat));
        assert_eq!(c(&["--kapat"]), Some(Komut::Kapat));
        assert_eq!(c(&["--yok"]), None);
    }
}
