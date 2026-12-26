//! Ekranı kaplayan pencere: fare, klavye ve yazı düzenleme.

use crate::boya;
use crate::cizim::{Alan, Arac, Nokta, Oge, Renk, Sekil, aciya_oturt, kareye_oturt, yazi_boyu};
use crate::cubuk::{ARACLAR, Cubuk, Gorunum, Istek, RENKLER};
use crate::dil::Metin;
use crate::goruntu::{self, Bolge};
use crate::secim::Tutus;
use crate::tuval::Tuval;
use crate::x11_pencere::{Sonuc, X11};
use gtk::{cairo, gdk, gio, glib, prelude::*};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Tıklamanın çizgiye uzaklığında hoş görülen pay.
const TIKLAMA_PAYI: f64 = 7.0;
/// Bundan kısa sürüklemede şekil oluşmaz.
const EN_KISA_SEKIL: f64 = 4.0;
const KALINLIK_SINIRI: (f64, f64) = (1.0, 40.0);
/// Sonuç iletisinin ekranda kalma süresi.
const BILGI_SURESI: Duration = Duration::from_millis(2600);

/// Klavyeyle yazılmakta olan yazı veya not.
struct Duzenleyici {
    gorunum: gtk::TextView,
    konum: Nokta,
    not: bool,
    /// Var olan bir öğe düzenleniyorsa kimliği.
    eski: Option<u64>,
}

impl Duzenleyici {
    /// GTK yazı alanını metne göre genişletmez, eni ölçülüp verilir.
    fn boyutla(&self, boy: f64) {
        let tampon = self.gorunum.buffer();
        let metin = tampon.text(&tampon.start_iter(), &tampon.end_iter(), false);
        match boya::yazi_olc(&metin, boy, self.not) {
            // Sondaki pay imlece yer bırakır.
            Ok((en, _)) => self
                .gorunum
                .set_width_request(en as i32 + if self.not { 0 } else { 12 }),
            Err(hata) => bildir(&hata),
        }
    }
}

struct Ayar {
    arac: Arac,
    renk: Renk,
    kalinlik: f64,
    dolu: bool,
}

pub struct Pencere {
    pencere: gtk::ApplicationWindow,
    katman: gtk::Overlay,
    tuval: Tuval,
    cubuk: Cubuk,
    bicim: gtk::CssProvider,
    x11: Option<X11>,
    ayar: RefCell<Ayar>,
    duzenleyici: RefCell<Option<Duzenleyici>>,
    /// Çizim açılmadan önce klavyeyi tutan pencere.
    onceki: Cell<Option<u32>>,
    /// Pencerenin X11'de aldığı en ve boy. GTK büyük boyutu tek monitöre kırpar.
    boyut: Cell<(i32, i32)>,
    /// Sürükleme bu tuvalde bir çizim başlattı mı?
    ciziyor: Cell<bool>,
    /// Kısa ileti ve onu gizleyecek zamanlayıcı.
    bilgi: gtk::Label,
    bilgi_sayaci: Cell<u32>,
    /// Seçilen alanın yanında duran çek ve vazgeç düğmeleri.
    secim_cubugu: gtk::Box,
    /// Sürüklenen yer ve alanın sürükleme başındaki hali.
    tutus: Cell<Option<(Tutus, Alan)>>,
    /// Ekran görüntüsü alınırken yeni istek kabul edilmez.
    cekiliyor: Cell<bool>,
}

impl Pencere {
    pub fn yeni(app: &gtk::Application) -> Rc<Self> {
        let pencere = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Tebeşir")
            .decorated(false)
            .css_classes(["tebesir"])
            .build();
        let ekran = WidgetExt::display(&pencere);
        let sabit = gtk::CssProvider::new();
        sabit.load_from_string(include_str!("bicim.css"));
        let bicim = gtk::CssProvider::new();
        for b in [&sabit, &bicim] {
            // Kullanıcının teması saydamlığı bozmasın diye önceliği yüksektir.
            gtk::style_context_add_provider_for_display(
                &ekran,
                b,
                gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
            );
        }
        let x11 = if ekran.backend().is_x11() {
            X11::baglan().inspect_err(|h| bildir(h.as_ref())).ok()
        } else {
            None
        };

        let p = Rc::new_cyclic(|zayif: &std::rc::Weak<Self>| {
            let z = zayif.clone();
            let cubuk = Cubuk::yeni(move |istek| {
                if let Some(p) = z.upgrade() {
                    p.uygula(istek);
                }
            });
            Self {
                pencere,
                katman: gtk::Overlay::new(),
                tuval: Tuval::default(),
                cubuk,
                bicim,
                x11,
                ayar: RefCell::new(Ayar {
                    arac: Arac::Kalem,
                    renk: RENKLER[0].1,
                    kalinlik: 6.0,
                    dolu: false,
                }),
                duzenleyici: RefCell::default(),
                onceki: Cell::default(),
                boyut: Cell::default(),
                ciziyor: Cell::default(),
                bilgi: gtk::Label::builder()
                    .halign(gtk::Align::Start)
                    .valign(gtk::Align::Start)
                    .can_target(false)
                    .visible(false)
                    .css_classes(["bilgi"])
                    .build(),
                bilgi_sayaci: Cell::default(),
                secim_cubugu: gtk::Box::builder()
                    .spacing(4)
                    .halign(gtk::Align::Start)
                    .valign(gtk::Align::Start)
                    .visible(false)
                    .css_classes(["cubuk", "secim"])
                    .build(),
                tutus: Cell::default(),
                cekiliyor: Cell::default(),
            }
        });
        p.katman.set_child(Some(&p.tuval));
        p.katman.add_overlay(&p.cubuk.kutu);
        p.katman.add_overlay(&p.bilgi);
        p.katman.add_overlay(&p.secim_cubugu);
        p.pencere.set_child(Some(&p.katman));
        p.olaylari_bagla();
        p.secim_cubugunu_kur();
        p.guncelle();
        p
    }

    fn olaylari_bagla(self: &Rc<Self>) {
        let surukle = gtk::GestureDrag::new();
        surukle.set_button(gdk::BUTTON_PRIMARY);
        let p = Rc::downgrade(self);
        surukle.connect_drag_begin(move |_, x, y| {
            if let Some(p) = p.upgrade() {
                p.basla(Nokta::yeni(x, y));
            }
        });
        let p = Rc::downgrade(self);
        surukle.connect_drag_update(move |s, dx, dy| {
            if let (Some(p), Some((x, y))) = (p.upgrade(), s.start_point()) {
                let shift = s
                    .current_event_state()
                    .contains(gdk::ModifierType::SHIFT_MASK);
                p.surdur(Nokta::yeni(x, y), Nokta::yeni(x + dx, y + dy), shift);
            }
        });
        let p = Rc::downgrade(self);
        surukle.connect_drag_end(move |_, _, _| {
            if let Some(p) = p.upgrade() {
                p.bitir();
            }
        });
        self.tuval.add_controller(surukle);

        let tikla = gtk::GestureClick::new();
        let p = Rc::downgrade(self);
        // Basışta açılsa aynı basışın sürüklemesi yazıyı hemen bitirirdi.
        tikla.connect_released(move |_, kez, x, y| {
            if let Some(p) = p.upgrade()
                && kez == 2
                && !p.alan_seciliyor()
                && p.ayar.borrow().arac == Arac::Sec
            {
                p.yaziyi_ac(Nokta::yeni(x, y));
            }
        });
        self.tuval.add_controller(tikla);

        let teker = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        let p = Rc::downgrade(self);
        teker.connect_scroll(move |_, _, dy| {
            if let Some(p) = p.upgrade().filter(|p| !p.alan_seciliyor()) {
                let (az, cok) = KALINLIK_SINIRI;
                let k = p.ayar.borrow().kalinlik;
                p.uygula(Istek::Kalinlik((k - dy.signum()).clamp(az, cok)));
            }
            glib::Propagation::Stop
        });
        self.tuval.add_controller(teker);

        let tus = gtk::EventControllerKey::new();
        tus.set_propagation_phase(gtk::PropagationPhase::Capture);
        let p = Rc::downgrade(self);
        tus.connect_key_pressed(move |_, tus, _, durum| match p.upgrade() {
            Some(p) if p.tusa_basildi(tus, durum) => glib::Propagation::Stop,
            _ => glib::Propagation::Proceed,
        });
        self.pencere.add_controller(tus);

        // Çubuk tutamağından sürüklenir.
        let tasi = gtk::GestureDrag::new();
        let p = Rc::downgrade(self);
        tasi.connect_drag_update(move |s, dx, dy| {
            if let (Some(p), Some((x, y))) = (p.upgrade(), s.start_point()) {
                p.cubugu_tasi(Nokta::yeni(x, y), dx, dy);
            }
        });
        let p = Rc::downgrade(self);
        tasi.connect_drag_end(move |_, _, _| {
            if let Some(p) = p.upgrade() {
                p.girdi_alanini_ayarla();
            }
        });
        self.cubuk.tutamak.add_controller(tasi);

        let p = Rc::downgrade(self);
        self.pencere.connect_close_request(move |_| {
            if let Some(p) = p.upgrade() {
                p.gizle();
            }
            glib::Propagation::Stop
        });
    }

    // --- Açma ve kapama ---

    pub fn ac_kapat(self: &Rc<Self>) {
        if !self.pencere.is_visible() {
            self.goster();
        } else if self.ayar.borrow().arac == Arac::Fare {
            // Fare kipindeyken kısayol çizime döndürür.
            self.uygula(Istek::Arac(Arac::Kalem));
        } else {
            self.gizle();
        }
    }

    fn goster(self: &Rc<Self>) {
        if self.ayar.borrow().arac == Arac::Fare {
            self.ayar.borrow_mut().arac = Arac::Kalem;
        }
        if let Err(hata) = self.x11_goster() {
            bildir(hata.as_ref());
        }
        self.guncelle();
    }

    fn xid(&self) -> Option<u32> {
        let yuzey = self.pencere.surface()?;
        let yuzey = yuzey.downcast::<gdk4_x11::X11Surface>().ok()?;
        Some(yuzey.xid() as u32)
    }

    fn x11_goster(self: &Rc<Self>) -> Sonuc<()> {
        let Some(x11) = &self.x11 else {
            // Wayland konum vermeye izin vermez, yalnızca etkin monitör kaplanır.
            self.pencere.fullscreen();
            self.pencere.present();
            return Ok(());
        };
        let (en, boy) = x11.ekran_boyutu()?;
        // Tam ekran boyundaki pencere GNOME'a paneli gizletir, bir piksel fazlası gizletmez.
        let boyut = (en, boy + 1);
        self.onceki.set(x11.etkin_pencere()?);
        self.boyut.set((boyut.0 as i32, boyut.1 as i32));
        self.pencere
            .set_default_size(boyut.0 as i32, boyut.1 as i32);
        WidgetExt::realize(&self.pencere);
        let ekran = WidgetExt::display(&self.pencere);
        ekran.sync();
        let xid = self.xid().ok_or("no X11 window")?;
        x11.bagimsiz_yap(xid)?;
        self.pencere.present();
        ekran.sync();
        x11.yay(xid, boyut)?;

        let m = x11.imlecin_monitoru()?;
        let (en, _) = self.cubuk_boyutu();
        self.cubuk_yeri(m.x + f64::from(m.en as i32 - en) / 2.0, m.y + 44.0);

        // Klavye ancak pencere ekrana gelince alınabilir.
        let p = Rc::downgrade(self);
        let mut deneme = 0;
        glib::timeout_add_local(Duration::from_millis(10), move || {
            let Some(p) = p.upgrade() else {
                return glib::ControlFlow::Break;
            };
            deneme += 1;
            let hazir = p
                .x11
                .as_ref()
                .is_some_and(|x| x.gorunur_mu(xid).unwrap_or(false));
            if !hazir && deneme < 100 {
                return glib::ControlFlow::Continue;
            }
            p.klavyeyi_al();
            glib::ControlFlow::Break
        });
        Ok(())
    }

    fn klavyeyi_al(&self) {
        if let (Some(x11), Some(xid)) = (&self.x11, self.xid())
            && self.pencere.is_visible()
            && (self.ayar.borrow().arac != Arac::Fare || self.alan_seciliyor())
            && let Err(hata) = x11.odak_al(xid)
        {
            bildir(hata.as_ref());
        }
    }

    fn klavyeyi_birak(&self) {
        if let (Some(x11), Some(onceki)) = (&self.x11, self.onceki.get())
            && let Err(hata) = x11.etkinlestir(onceki)
        {
            bildir(hata.as_ref());
        }
    }

    fn gizle(&self) {
        self.yaziyi_bitir();
        self.cizimi_birak();
        self.alan_secimini_kapat();
        self.bilgi.set_visible(false);
        let fare = self.ayar.borrow().arac == Arac::Fare;
        self.pencere.set_visible(false);
        if !fare {
            self.klavyeyi_birak();
        }
    }

    /// Fare kipinde yalnızca çubuk tıklanır, gerisi alttaki pencerelere geçer.
    fn girdi_alanini_ayarla(&self) {
        let Some(yuzey) = self.pencere.surface() else {
            return;
        };
        if self.ayar.borrow().arac != Arac::Fare || self.alan_seciliyor() {
            yuzey.set_input_region(None);
            return;
        }
        if let Some(k) = self.cubuk.kutu.compute_bounds(&self.pencere) {
            let alan = cairo::RectangleInt::new(
                k.x() as i32,
                k.y() as i32,
                k.width() as i32,
                k.height() as i32,
            );
            yuzey.set_input_region(Some(&cairo::Region::create_rectangle(&alan)));
        }
    }

    /// GTK ölçüye kenar boşluğunu da katar, burada çıkarılır.
    fn cubuk_boyutu(&self) -> (i32, i32) {
        let kutu = &self.cubuk.kutu;
        let (_, en, _, _) = kutu.measure(gtk::Orientation::Horizontal, -1);
        let (_, boy, _, _) = kutu.measure(gtk::Orientation::Vertical, -1);
        (en - kutu.margin_start(), boy - kutu.margin_top())
    }

    fn cubuk_yeri(&self, x: f64, y: f64) {
        let kutu = &self.cubuk.kutu;
        let (en, boy) = self.cubuk_boyutu();
        let (sag, alt) = match self.boyut.get() {
            (0, 0) => (self.pencere.width(), self.pencere.height()),
            boyut => boyut,
        };
        kutu.set_margin_start((x as i32).clamp(0, (sag - en).max(0)));
        kutu.set_margin_top((y as i32).clamp(0, (alt - boy).max(0)));
    }

    fn cubugu_tasi(&self, bas: Nokta, dx: f64, dy: f64) {
        let nokta = |x: f64, y: f64| gtk::graphene::Point::new(x as f32, y as f32);
        let (tutamak, kutu) = (&self.cubuk.tutamak, &self.cubuk.kutu);
        let imlec = tutamak.compute_point(&self.katman, &nokta(bas.x + dx, bas.y + dy));
        let pay = tutamak.compute_point(kutu, &nokta(bas.x, bas.y));
        if let (Some(i), Some(pay)) = (imlec, pay) {
            self.cubuk_yeri((i.x() - pay.x()).into(), (i.y() - pay.y()).into());
        }
    }

    // --- Klavye ve çubuk ---

    fn tusa_basildi(self: &Rc<Self>, tus: gdk::Key, durum: gdk::ModifierType) -> bool {
        let ctrl = durum.contains(gdk::ModifierType::CONTROL_MASK);
        let shift = durum.contains(gdk::ModifierType::SHIFT_MASK);
        if self.duzenleyici.borrow().is_some() {
            let bitti = tus == gdk::Key::Escape
                || (ctrl && matches!(tus, gdk::Key::Return | gdk::Key::KP_Enter));
            if bitti {
                self.yaziyi_bitir();
            }
            return bitti;
        }
        let harf = tus.to_unicode().and_then(|h| h.to_lowercase().next());
        let istek = match (tus, harf) {
            (gdk::Key::Escape, _) if self.alan_seciliyor() => {
                self.secimden_vazgec();
                return true;
            }
            (gdk::Key::Return | gdk::Key::KP_Enter, _) if self.alan_seciliyor() => {
                self.secimi_cek();
                return true;
            }
            (gdk::Key::Escape, _) => Istek::Kapat,
            (gdk::Key::Delete, _) if ctrl => Istek::Temizle,
            (gdk::Key::Delete | gdk::Key::BackSpace, _) => {
                self.secileni_sil();
                return true;
            }
            (_, Some('z')) if ctrl && shift => Istek::Yinele,
            (_, Some('z')) if ctrl => Istek::GeriAl,
            (_, Some('y')) if ctrl => Istek::Yinele,
            _ if ctrl => return false,
            (_, Some('b')) => Istek::Dolgu,
            (_, Some('t')) => Istek::EkranGoruntusu,
            (_, Some('a')) => Istek::AlanGoruntusu,
            (_, Some(h @ '1'..='8')) => Istek::Renk(RENKLER[h as usize - '1' as usize].1),
            (_, Some(h)) => match ARACLAR.iter().find(|a| a.2 == h) {
                Some(a) => Istek::Arac(a.0),
                None => return false,
            },
            _ => return false,
        };
        self.uygula(istek);
        true
    }

    fn uygula(self: &Rc<Self>, istek: Istek) {
        if self.cekiliyor.get() {
            return;
        }
        // Renk ve kalınlık yazılmakta olan yazıyı değiştirir, gerisi onu bitirir.
        if !matches!(istek, Istek::Renk(_) | Istek::Kalinlik(_)) {
            self.yaziyi_bitir();
        }
        self.cizimi_birak();
        self.alan_secimini_kapat();
        match istek {
            Istek::Arac(arac) => {
                let eski = std::mem::replace(&mut self.ayar.borrow_mut().arac, arac);
                self.tuval.degistir().secili = None;
                match (eski == Arac::Fare, arac == Arac::Fare) {
                    (false, true) => self.klavyeyi_birak(),
                    (true, false) => {
                        if let Some(x11) = &self.x11 {
                            self.onceki.set(x11.etkin_pencere().unwrap_or(None));
                        }
                        self.klavyeyi_al();
                    }
                    _ => {}
                }
            }
            Istek::Renk(renk) => {
                self.ayar.borrow_mut().renk = renk;
                self.secileni_degistir(|o| o.renk = renk);
            }
            Istek::Kalinlik(k) => {
                self.ayar.borrow_mut().kalinlik = k;
                self.secileni_degistir(|o| {
                    o.kalinlik = k;
                    yaziyi_olc(o);
                });
            }
            Istek::Dolgu => {
                let dolu = !self.ayar.borrow().dolu;
                self.ayar.borrow_mut().dolu = dolu;
                self.secileni_degistir(|o| {
                    if let Sekil::Dikdortgen { dolu: d, .. } | Sekil::Elips { dolu: d, .. } =
                        &mut o.sekil
                    {
                        *d = dolu;
                    }
                });
            }
            Istek::GeriAl => self.tuval.degistir().belge.geri_al(),
            Istek::Yinele => self.tuval.degistir().belge.yinele(),
            Istek::Temizle => self.tuval.degistir().belge.temizle(),
            Istek::EkranGoruntusu => self.ekrani_cek(),
            Istek::AlanGoruntusu => self.alan_sec(),
            Istek::Kapat => self.gizle(),
        }
        self.guncelle();
    }

    fn secileni_degistir(&self, islev: impl FnOnce(&mut Oge)) {
        let mut sahne = self.tuval.degistir();
        if let Some(id) = sahne.secili {
            sahne.secili = sahne.belge.degistir(id, islev);
        }
    }

    fn secileni_sil(&self) {
        {
            let mut sahne = self.tuval.degistir();
            if let Some(id) = sahne.secili.take() {
                sahne.belge.sil(&[id]);
            }
        }
        self.guncelle();
    }

    /// Çubuğu, imleci, girdi alanını ve açık yazının biçimini duruma uydurur.
    fn guncelle(&self) {
        {
            let mut sahne = self.tuval.degistir();
            // Geri alma seçili öğeyi ortadan kaldırmış olabilir.
            sahne.secili = sahne.secili.filter(|id| sahne.belge.al(*id).is_some());
        }
        let ayar = self.ayar.borrow();
        let sahne = self.tuval.sahne();
        self.cubuk.guncelle(&Gorunum {
            arac: ayar.arac,
            renk: ayar.renk,
            kalinlik: ayar.kalinlik,
            dolu: ayar.dolu,
            geri_alinir: sahne.belge.geri_alinir(),
            yinelenir: sahne.belge.yinelenir(),
            bos: sahne.belge.ogeler().is_empty(),
        });
        self.tuval.set_cursor_from_name(Some(match ayar.arac {
            _ if sahne.alan.is_some() => "crosshair",
            Arac::Fare | Arac::Sec => "default",
            Arac::Yazi | Arac::Not => "text",
            Arac::Silgi => "cell",
            _ => "crosshair",
        }));
        if let Some(d) = &*self.duzenleyici.borrow() {
            let boy = yazi_boyu(ayar.kalinlik);
            self.bicim
                .load_from_string(&yazi_bicimi(ayar.renk, boy, d.not));
            d.boyutla(boy);
        }
        drop(ayar);
        self.girdi_alanini_ayarla();
    }

    // --- Fareyle çizim ---

    fn yeni_oge(&self, sekil: Sekil) -> Oge {
        let ayar = self.ayar.borrow();
        Oge {
            id: 0,
            sekil,
            renk: ayar.renk,
            kalinlik: ayar.kalinlik,
        }
    }

    fn basla(self: &Rc<Self>, n: Nokta) {
        if self.cekiliyor.get() {
            return;
        }
        self.klavyeyi_al();
        let alan = self.tuval.sahne().alan;
        if let Some(alan) = alan {
            self.bilgi.set_visible(false);
            self.secim_cubugu.set_visible(false);
            self.tutus.set(Some((Tutus::bul(alan, n), alan)));
            self.ciziyor.set(true);
            return;
        }
        let (arac, dolu) = {
            let ayar = self.ayar.borrow();
            (ayar.arac, ayar.dolu)
        };
        let yaziyordu = self.yaziyi_bitir();
        let sekil = match arac {
            Arac::Fare => return,
            Arac::Yazi | Arac::Not => {
                // Yazarken boşluğa tıklamak yalnızca yazıyı bitirir.
                if !yaziyordu && !self.yaziyi_ac(n) {
                    self.yaziya_basla(n, arac == Arac::Not, None, "");
                }
                return;
            }
            Arac::Numara => {
                let no = self.tuval.sahne().belge.sonraki_numara();
                let oge = self.yeni_oge(Sekil::Numara { konum: n, no });
                self.tuval.degistir().belge.ekle(oge);
                self.guncelle();
                return;
            }
            Arac::Sec => {
                {
                    let mut sahne = self.tuval.degistir();
                    sahne.secili = sahne.belge.bul(n, TIKLAMA_PAYI).map(|o| o.id);
                    sahne.kayma = (0.0, 0.0);
                }
                self.ciziyor.set(true);
                return;
            }
            Arac::Silgi => {
                self.ciziyor.set(true);
                self.sil_altindakini(n);
                return;
            }
            Arac::Kalem | Arac::Fosforlu => Sekil::Serbest {
                noktalar: vec![n],
                fosforlu: arac == Arac::Fosforlu,
            },
            Arac::Cizgi => Sekil::Cizgi { a: n, b: n },
            Arac::Ok => Sekil::Ok { a: n, b: n },
            Arac::Dikdortgen => Sekil::Dikdortgen { a: n, b: n, dolu },
            Arac::Elips => Sekil::Elips { a: n, b: n, dolu },
        };
        let oge = self.yeni_oge(sekil);
        self.tuval.degistir().gecici = Some(oge);
        self.ciziyor.set(true);
    }

    fn sil_altindakini(&self, n: Nokta) {
        let mut sahne = self.tuval.degistir();
        let altta: Vec<u64> = sahne
            .belge
            .ogeler()
            .iter()
            .filter(|o| !sahne.gizli.contains(&o.id) && o.isabet(n, TIKLAMA_PAYI))
            .map(|o| o.id)
            .collect();
        sahne.gizli.extend(altta);
    }

    fn surdur(&self, bas: Nokta, n: Nokta, shift: bool) {
        if !self.ciziyor.get() {
            return;
        }
        if self.alan_seciliyor() {
            // Alanın dışına yalnızca tıklamak seçimi bozmaz.
            if let Some((tutus, alan)) = self.tutus.get()
                && (tutus != Tutus::Yeni || bas.uzaklik(n) >= EN_KISA_SEKIL)
            {
                self.tuval.degistir().alan = Some(tutus.uygula(alan, bas, n, self.sinir()));
            }
            return;
        }
        match self.ayar.borrow().arac {
            Arac::Silgi => return self.sil_altindakini(n),
            Arac::Sec => {
                self.tuval.degistir().kayma = (n.x - bas.x, n.y - bas.y);
                return;
            }
            _ => {}
        }
        let mut sahne = self.tuval.degistir();
        let Some(oge) = &mut sahne.gecici else {
            return;
        };
        match &mut oge.sekil {
            // Shift ile kalem düz çizgi çeker.
            Sekil::Serbest { noktalar, .. } if shift => {
                *noktalar = vec![bas, aciya_oturt(bas, n)];
            }
            Sekil::Serbest { noktalar, .. } => {
                if noktalar.last().is_none_or(|s| s.uzaklik(n) >= 1.0) {
                    noktalar.push(n);
                }
            }
            Sekil::Cizgi { a, b } | Sekil::Ok { a, b } => {
                *b = if shift { aciya_oturt(*a, n) } else { n };
            }
            Sekil::Dikdortgen { a, b, .. } | Sekil::Elips { a, b, .. } => {
                *b = if shift { kareye_oturt(*a, n) } else { n };
            }
            Sekil::Yazi { .. } | Sekil::Not { .. } | Sekil::Numara { .. } => {}
        }
    }

    fn bitir(self: &Rc<Self>) {
        if !self.ciziyor.replace(false) {
            return;
        }
        let alan = self.tuval.sahne().alan;
        if let Some(alan) = alan {
            // Görüntü ancak düğmeyle alınır, seçim düzenlenebilir kalır.
            let eski = self.tutus.take().map(|t| t.1);
            if let Some(alan) = [Some(alan), eski].into_iter().flatten().find(yeterli_mi) {
                self.tuval.degistir().alan = Some(alan);
                self.secim_cubugunu_yerlestir(alan);
            } else {
                self.alan_sec();
            }
            return;
        }
        {
            let mut sahne = self.tuval.degistir();
            let silinecek = std::mem::take(&mut sahne.gizli);
            sahne.belge.sil(&silinecek);
            let (dx, dy) = std::mem::take(&mut sahne.kayma);
            if let Some(id) = sahne.secili {
                sahne.secili = sahne.belge.tasi(id, dx, dy);
            }
            if let Some(oge) = sahne.gecici.take() {
                let yeterli = match &oge.sekil {
                    Sekil::Cizgi { a, b }
                    | Sekil::Ok { a, b }
                    | Sekil::Dikdortgen { a, b, .. }
                    | Sekil::Elips { a, b, .. } => a.uzaklik(*b) >= EN_KISA_SEKIL,
                    _ => true,
                };
                if yeterli {
                    sahne.belge.ekle(oge);
                }
            }
        }
        self.guncelle();
    }

    /// Yarım kalan sürüklemeyi iz bırakmadan bırakır.
    fn cizimi_birak(&self) {
        if self.ciziyor.replace(false) {
            let mut sahne = self.tuval.degistir();
            sahne.gecici = None;
            sahne.gizli.clear();
            sahne.kayma = (0.0, 0.0);
        }
    }

    // --- Ekran görüntüsü ---

    fn alan_seciliyor(&self) -> bool {
        self.tuval.sahne().alan.is_some()
    }

    /// Çubuk gizliyken de yerini korur, yoksa fare kipinde tıklanacak alan şaşar.
    fn cubugu_goster(&self, goster: bool) {
        self.cubuk.kutu.set_opacity(if goster { 1.0 } else { 0.0 });
        self.cubuk.kutu.set_can_target(goster);
    }

    /// İmlecin bulunduğu monitör, pencerenin ölçü biriminde.
    fn monitor(&self) -> Alan {
        let olcek = f64::from(self.pencere.scale_factor());
        match self.x11.as_ref().map(X11::imlecin_monitoru) {
            Some(Ok(m)) => Alan {
                x: m.x / olcek,
                y: m.y / olcek,
                en: m.en / olcek,
                boy: m.boy / olcek,
            },
            _ => Alan {
                x: 0.0,
                y: 0.0,
                en: self.pencere.width().into(),
                boy: self.pencere.height().into(),
            },
        }
    }

    /// İmlecin bulunduğu monitörün üst ortasında ileti gösterir.
    fn bilgi_ver(self: &Rc<Self>, metin: &str, sure: Option<Duration>) {
        self.bilgi.set_label(metin);
        self.bilgi.set_visible(true);
        // Ölçü kenar boşluğunu da katar.
        self.bilgi.set_margin_start(0);
        let (_, en, _, _) = self.bilgi.measure(gtk::Orientation::Horizontal, -1);
        let m = self.monitor();
        let x = m.x + (m.en - f64::from(en)) / 2.0;
        self.bilgi.set_margin_start(x.max(0.0) as i32);
        self.bilgi.set_margin_top((m.y + 112.0) as i32);

        let sira = self.bilgi_sayaci.get().wrapping_add(1);
        self.bilgi_sayaci.set(sira);
        if let Some(sure) = sure {
            let p = Rc::downgrade(self);
            glib::timeout_add_local_once(sure, move || {
                // Arada yeni ileti geldiyse ona dokunulmaz.
                if let Some(p) = p.upgrade().filter(|p| p.bilgi_sayaci.get() == sira) {
                    p.bilgi.set_visible(false);
                }
            });
        }
    }

    fn ekrani_cek(self: &Rc<Self>) {
        self.goruntu_al(self.monitor());
    }

    /// Sürüklenerek alan seçilmesini bekler.
    fn alan_sec(self: &Rc<Self>) {
        if self.x11.is_none() {
            return self.x11_gerekli();
        }
        if self.ayar.borrow().arac == Arac::Fare
            && !self.alan_seciliyor()
            && let Some(x11) = &self.x11
        {
            // Fare kipinde klavye başka penceredeydi, seçim bitince ona döner.
            self.onceki.set(x11.etkin_pencere().unwrap_or(None));
        }
        {
            let mut sahne = self.tuval.degistir();
            sahne.secili = None;
            sahne.alan = Some(Alan {
                x: 0.0,
                y: 0.0,
                en: 0.0,
                boy: 0.0,
            });
        }
        self.cubugu_goster(false);
        self.secim_cubugu.set_visible(false);
        self.bilgi_ver(
            Metin(
                "Alanı sürükleyerek seç · Vazgeçmek için Esc",
                "Drag to select an area · Esc to cancel",
            )
            .oku(),
            None,
        );
        self.klavyeyi_al();
        self.guncelle();
    }

    fn alan_secimini_kapat(&self) {
        if self.tuval.degistir().alan.take().is_some() {
            self.cubugu_goster(true);
            self.bilgi.set_visible(false);
            self.secim_cubugu.set_visible(false);
            self.tutus.set(None);
            if self.ayar.borrow().arac == Arac::Fare {
                self.klavyeyi_birak();
            }
        }
    }

    /// Seçimin taşamayacağı en ve boy.
    fn sinir(&self) -> (f64, f64) {
        let olcek = f64::from(self.pencere.scale_factor());
        match self.x11.as_ref().map(X11::ekran_boyutu) {
            Some(Ok((en, boy))) => (f64::from(en) / olcek, f64::from(boy) / olcek),
            _ => (self.pencere.width().into(), self.pencere.height().into()),
        }
    }

    fn secim_cubugunu_kur(self: &Rc<Self>) {
        let dugme = |metin: Metin, islev: fn(&Rc<Self>)| {
            let d = gtk::Button::builder()
                .label(metin.oku())
                .focusable(false)
                .focus_on_click(false)
                .build();
            let p = Rc::downgrade(self);
            d.connect_clicked(move |_| {
                if let Some(p) = p.upgrade() {
                    islev(&p);
                }
            });
            self.secim_cubugu.append(&d);
            d
        };
        dugme(Metin("Vazgeç", "Cancel"), Self::secimden_vazgec);
        dugme(
            Metin("Ekran görüntüsü al", "Take screenshot"),
            Self::secimi_cek,
        )
        .add_css_class("secili");

        // İmleç, üstünde durduğu yerin ne yapacağını gösterir.
        let gezin = gtk::EventControllerMotion::new();
        let p = Rc::downgrade(self);
        gezin.connect_motion(move |_, x, y| {
            let Some(p) = p.upgrade().filter(|p| !p.ciziyor.get()) else {
                return;
            };
            let alan = p.tuval.sahne().alan;
            if let Some(alan) = alan {
                let imlec = Tutus::bul(alan, Nokta::yeni(x, y)).imlec();
                p.tuval.set_cursor_from_name(Some(imlec));
            }
        });
        self.tuval.add_controller(gezin);
    }

    /// Düğmeleri alanın altına, sığmazsa üstüne, o da olmazsa içine koyar.
    fn secim_cubugunu_yerlestir(&self, a: Alan) {
        const ARA: f64 = 14.0;
        let kutu = &self.secim_cubugu;
        kutu.set_margin_start(0);
        kutu.set_margin_top(0);
        kutu.set_visible(true);
        let (_, en, _, _) = kutu.measure(gtk::Orientation::Horizontal, -1);
        let (_, boy, _, _) = kutu.measure(gtk::Orientation::Vertical, -1);
        let (en, boy) = (f64::from(en), f64::from(boy));
        let m = self.monitor();
        let (sag, alt) = (m.x + m.en - en, m.y + m.boy - boy);
        let y = [a.y + a.boy + ARA, a.y - ARA - boy]
            .into_iter()
            .find(|y| (m.y..=alt).contains(y))
            .unwrap_or(a.y + a.boy - ARA - boy);
        let x = a.x + a.en - en;
        kutu.set_margin_start(x.min(sag).max(m.x) as i32);
        kutu.set_margin_top(y.min(alt).max(m.y) as i32);
    }

    fn secimden_vazgec(self: &Rc<Self>) {
        self.cizimi_birak();
        self.alan_secimini_kapat();
        self.guncelle();
    }

    fn secimi_cek(self: &Rc<Self>) {
        let alan = self.tuval.sahne().alan;
        if let Some(alan) = alan.filter(yeterli_mi)
            && !self.ciziyor.get()
        {
            self.goruntu_al(alan);
        }
    }

    fn x11_gerekli(self: &Rc<Self>) {
        self.bilgi_ver(
            Metin(
                "Ekran görüntüsü yalnızca X11 oturumunda alınabilir",
                "Screenshots only work in an X11 session",
            )
            .oku(),
            Some(BILGI_SURESI),
        );
    }

    /// Alanı çizimlerle birlikte resme çevirir, kaydeder ve panoya kopyalar.
    fn goruntu_al(self: &Rc<Self>, alan: Alan) {
        if self.x11.is_none() {
            return self.x11_gerekli();
        }
        self.cekiliyor.set(true);
        self.alan_secimini_kapat();
        self.tuval.degistir().secili = None;
        self.cubugu_goster(false);
        self.bilgi.set_visible(false);
        self.guncelle();
        let p = self.clone();
        glib::spawn_future_local(async move {
            // Çubuğun görüntüden çıkması için ekranın yeniden çizilmesi beklenir.
            p.kareleri_bekle(3).await;
            glib::timeout_future(Duration::from_millis(80)).await;
            let resim = p.ekrani_oku(alan);
            p.cubugu_goster(true);
            p.cekiliyor.set(false);
            let sonuc = match resim {
                Ok(None) => return,
                Ok(Some(resim)) => p.kaydet_ve_kopyala(resim).await,
                Err(hata) => Err(hata),
            };
            let ileti = match sonuc {
                Ok(()) => Metin(
                    "Görüntü kaydedildi ve kopyalandı",
                    "Screenshot saved and copied",
                ),
                Err(hata) => {
                    bildir(hata.as_ref());
                    Metin("Görüntü kaydedilemedi", "Couldn’t save the screenshot")
                }
            };
            p.bilgi_ver(ileti.oku(), Some(BILGI_SURESI));
        });
    }

    async fn kareleri_bekle(&self, sayi: u32) {
        for _ in 0..sayi {
            let kare = std::pin::pin!(gio::GioFuture::new(&self.pencere, |pencere, _, yanit| {
                let yanit = Cell::new(Some(yanit));
                pencere.add_tick_callback(move |_, _| {
                    if let Some(y) = yanit.take() {
                        y.resolve(());
                    }
                    glib::ControlFlow::Break
                });
            }));
            // Pencere gizlenirse kare gelmez, sonsuza dek beklenmez.
            let _ = glib::future_with_timeout(Duration::from_millis(200), kare).await;
        }
    }

    /// Pencere bu arada kapatıldıysa None döner.
    fn ekrani_oku(&self, a: Alan) -> Sonuc<Option<gdk::Texture>> {
        let Some(x11) = self.x11.as_ref().filter(|_| self.pencere.is_visible()) else {
            return Ok(None);
        };
        let olcek = f64::from(self.pencere.scale_factor());
        let piksel = Alan {
            x: a.x * olcek,
            y: a.y * olcek,
            en: a.en * olcek,
            boy: a.boy * olcek,
        };
        let bolge = Bolge::yeni(piksel, x11.ekran_boyutu()?).ok_or("empty area")?;
        Ok(Some(goruntu::resim(x11.goruntu(bolge)?, bolge)))
    }

    async fn kaydet_ve_kopyala(&self, resim: gdk::Texture) -> Sonuc<()> {
        // Kaydedilemese bile görüntü panoda kalır.
        WidgetExt::display(&self.pencere)
            .clipboard()
            .set_texture(&resim);
        // Sıkıştırma büyük ekranda sürer, arayüzü bekletmesin.
        gio::spawn_blocking(move || goruntu::kaydet(&resim.save_to_png_bytes()))
            .await
            .map_err(|_| "couldn't encode the screenshot")??;
        Ok(())
    }

    // --- Klavyeyle yazı ---

    /// Noktada yazı veya not varsa düzenlemeye açar.
    fn yaziyi_ac(self: &Rc<Self>, n: Nokta) -> bool {
        let oge = self.tuval.sahne().belge.bul(n, 0.0).cloned();
        let Some(oge) = oge else {
            return false;
        };
        let (konum, metin, not) = match &oge.sekil {
            Sekil::Yazi { konum, metin, .. } => (*konum, metin, false),
            Sekil::Not { konum, metin, .. } => (*konum, metin, true),
            _ => return false,
        };
        self.cizimi_birak();
        {
            let mut ayar = self.ayar.borrow_mut();
            ayar.renk = oge.renk;
            ayar.kalinlik = oge.kalinlik;
        }
        self.yaziya_basla(konum, not, Some(oge.id), metin);
        true
    }

    fn yaziya_basla(self: &Rc<Self>, konum: Nokta, not: bool, eski: Option<u64>, metin: &str) {
        let gorunum = gtk::TextView::builder()
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Start)
            .margin_start(konum.x as i32)
            .margin_top(konum.y as i32)
            .css_classes(["yazi"])
            .wrap_mode(if not {
                gtk::WrapMode::WordChar
            } else {
                gtk::WrapMode::None
            })
            .build();
        gorunum.buffer().set_text(metin);
        let p = Rc::downgrade(self);
        gorunum.buffer().connect_changed(move |_| {
            if let Some(p) = p.upgrade()
                && let Some(d) = &*p.duzenleyici.borrow()
            {
                d.boyutla(yazi_boyu(p.ayar.borrow().kalinlik));
            }
        });
        self.katman.add_overlay(&gorunum);
        {
            let mut sahne = self.tuval.degistir();
            sahne.secili = None;
            sahne.gizli.extend(eski);
        }
        gorunum.grab_focus();
        let konum = Nokta::yeni(konum.x.trunc(), konum.y.trunc());
        self.duzenleyici.replace(Some(Duzenleyici {
            gorunum,
            konum,
            not,
            eski,
        }));
        self.guncelle();
    }

    /// Yazıyı çizime ekler. Yazılan yoksa `false` döner.
    fn yaziyi_bitir(&self) -> bool {
        let Some(d) = self.duzenleyici.take() else {
            return false;
        };
        let tampon = d.gorunum.buffer();
        let (bas, son) = tampon.bounds();
        let metin = tampon.text(&bas, &son, false).trim_end().to_string();
        self.katman.remove_overlay(&d.gorunum);

        let (konum, boyut) = (d.konum, (0.0, 0.0));
        let bos = metin.is_empty();
        let mut yeni = self.yeni_oge(if d.not {
            Sekil::Not {
                konum,
                metin,
                boyut,
            }
        } else {
            Sekil::Yazi {
                konum,
                metin,
                boyut,
            }
        });
        yaziyi_olc(&mut yeni);
        {
            let mut sahne = self.tuval.degistir();
            sahne.gizli.clear();
            match d.eski {
                Some(id) if bos => sahne.belge.sil(&[id]),
                Some(id) => {
                    sahne.belge.degistir(id, |o| *o = Oge { id, ..yeni });
                }
                None if bos => {}
                None => {
                    sahne.belge.ekle(yeni);
                }
            }
        }
        self.guncelle();
        true
    }
}

/// Alan görüntüsü alınacak kadar büyük mü?
fn yeterli_mi(a: &Alan) -> bool {
    a.en >= EN_KISA_SEKIL && a.boy >= EN_KISA_SEKIL
}

/// Yazının kapladığı alanı metnine ve boyuna göre yeniler.
fn yaziyi_olc(oge: &mut Oge) {
    let boy = oge.yazi_boyu();
    let (metin, boyut, not) = match &mut oge.sekil {
        Sekil::Yazi { metin, boyut, .. } => (metin, boyut, false),
        Sekil::Not { metin, boyut, .. } => (metin, boyut, true),
        _ => return,
    };
    match boya::yazi_olc(metin, boy, not) {
        Ok(olcu) => *boyut = olcu,
        Err(hata) => bildir(&hata),
    }
}

/// Düzenlenen yazı, bitmiş haliyle aynı görünsün.
fn yazi_bicimi(renk: Renk, boy: f64, not: bool) -> String {
    let css = |r: Renk| {
        let k = |d: f64| (d * 255.0).round() as u8;
        format!("rgb({}, {}, {})", k(r.0), k(r.1), k(r.2))
    };
    let (yazi, zemin, pay) = if not {
        (
            css(boya::not_yazisi()),
            css(boya::kagit(renk)),
            boya::NOT_PAYI,
        )
    } else {
        (css(renk), "transparent".to_string(), 0.0)
    };
    let tip = boya::YAZI_TIPI;
    format!(
        "textview.yazi {{ font: 600 {boy}px {tip}; color: {yazi}; background: {zemin}; \
         padding: {pay}px; border-radius: 8px; caret-color: {yazi}; \
         outline: 2px dashed rgba(47, 127, 240, 0.9); outline-offset: 4px; }}
         textview.yazi text {{ background: transparent; color: {yazi}; }}
         textview.yazi text selection {{ background: rgba(47, 127, 240, 0.45); }}"
    )
}

fn bildir(hata: &dyn std::error::Error) {
    eprintln!("tebesir: {hata}");
}
