//! Çizimleri gösteren saydam yüzey.

use crate::boya;
use crate::cizim::{Alan, Belge, Oge};
use crate::dil::Metin;
use gtk::{gdk, glib, graphene, prelude::*, subclass::prelude::*};
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;
use std::collections::hash_map::Entry;

const CIZILEMEDI: Metin = Metin("öğe çizilemedi", "couldn't draw an item");

#[derive(Default)]
pub struct Sahne {
    pub belge: Belge,
    /// Fare basılıyken çizilmekte olan öğe.
    pub gecici: Option<Oge>,
    pub secili: Option<u64>,
    /// Seçili öğenin sürüklenirken aldığı yol.
    pub kayma: (f64, f64),
    /// Yazısı düzenlenen veya silinmek üzere olan öğeler çizilmez.
    pub gizli: Vec<u64>,
    /// Ekran görüntüsü için seçilen alan. Seçim başlamadıysa boyutu sıfırdır.
    pub alan: Option<Alan>,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Tuval {
        pub sahne: RefCell<Sahne>,
        dokular: RefCell<HashMap<u64, (i32, gdk::MemoryTexture)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Tuval {
        const NAME: &'static str = "TebesirTuval";
        type Type = super::Tuval;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Tuval {}

    impl WidgetImpl for Tuval {
        fn snapshot(&self, s: &gtk::Snapshot) {
            let sahne = self.sahne.borrow();
            let mut dokular = self.dokular.borrow_mut();
            let olcek = self.obj().scale_factor();
            dokular.retain(|id, d| d.0 == olcek && sahne.belge.al(*id).is_some());

            for oge in sahne.belge.ogeler() {
                if sahne.gizli.contains(&oge.id) {
                    continue;
                }
                let secili = sahne.secili == Some(oge.id);
                let (dx, dy) = if secili { sahne.kayma } else { (0.0, 0.0) };
                let a = boya::doku_alani(oge);
                let alan = graphene::Rect::new(
                    (a.x + dx) as f32,
                    (a.y + dy) as f32,
                    a.en as f32,
                    a.boy as f32,
                );
                if let Entry::Vacant(yer) = dokular.entry(oge.id) {
                    match boya::doku(oge, olcek) {
                        Ok(d) => {
                            yer.insert((olcek, d));
                        }
                        Err(hata) => eprintln!("tebesir: {}: {hata}", CIZILEMEDI.oku()),
                    }
                }
                if let Some((_, doku)) = dokular.get(&oge.id) {
                    s.append_texture(doku, &alan);
                }
                if secili {
                    secim_cercevesi(s, &alan);
                }
            }
            if let Some(oge) = &sahne.gecici {
                let a = boya::doku_alani(oge);
                let alan = graphene::Rect::new(a.x as f32, a.y as f32, a.en as f32, a.boy as f32);
                if let Err(hata) = boya::ciz(&s.append_cairo(&alan), oge) {
                    eprintln!("tebesir: {}: {hata}", CIZILEMEDI.oku());
                }
            }
            if let Some(alan) = sahne.alan {
                let (en, boy) = (self.obj().width() as f32, self.obj().height() as f32);
                alan_secimi(s, alan, en, boy);
            }
        }
    }

    /// Seçilen alanın dışını karartır, kenarını çizer.
    fn alan_secimi(s: &gtk::Snapshot, a: Alan, en: f32, boy: f32) {
        let (x, y, a_en, a_boy) = (a.x as f32, a.y as f32, a.en as f32, a.boy as f32);
        let karart = gdk::RGBA::new(0.0, 0.0, 0.0, 0.42);
        for (x, y, en, boy) in [
            (0.0, 0.0, en, y),
            (0.0, y, x, a_boy),
            (x + a_en, y, en - x - a_en, a_boy),
            (0.0, y + a_boy, en, boy - y - a_boy),
        ] {
            if en > 0.0 && boy > 0.0 {
                s.append_color(&karart, &graphene::Rect::new(x, y, en, boy));
            }
        }
        if a_en > 0.0 && a_boy > 0.0 {
            let kenar = graphene::Rect::new(x, y, a_en, a_boy).inset_r(-2.0, -2.0);
            let kose = gtk::gsk::RoundedRect::from_rect(kenar, 0.0);
            s.append_border(&kose, &[2.0; 4], &[gdk::RGBA::WHITE; 4]);
            tutamaklar(s, x, y, a_en, a_boy);
        }
    }

    /// Köşelere ve sığarsa kenar ortalarına tutamak çizer.
    fn tutamaklar(s: &gtk::Snapshot, x: f32, y: f32, en: f32, boy: f32) {
        const EN_AZ: f32 = 48.0;
        for (i, tx) in [x, x + en / 2.0, x + en].into_iter().enumerate() {
            for (j, ty) in [y, y + boy / 2.0, y + boy].into_iter().enumerate() {
                if (i == 1 && (j == 1 || en < EN_AZ)) || (j == 1 && boy < EN_AZ) {
                    continue;
                }
                let kare = graphene::Rect::new(tx - 6.0, ty - 6.0, 12.0, 12.0);
                s.append_color(&gdk::RGBA::WHITE, &kare);
                let kose = gtk::gsk::RoundedRect::from_rect(kare, 0.0);
                let mavi = gdk::RGBA::new(0.18, 0.5, 0.94, 1.0);
                s.append_border(&kose, &[2.0; 4], &[mavi; 4]);
            }
        }
    }

    /// Her zeminde görünsün diye beyaz çerçevenin çevresine koyu çerçeve çizer.
    fn secim_cercevesi(s: &gtk::Snapshot, alan: &graphene::Rect) {
        let dis = alan.inset_r(-3.0, -3.0);
        let ic = alan.inset_r(-2.0, -2.0);
        for (r, en, renk) in [
            (dis, 4.0, gdk::RGBA::new(0.0, 0.0, 0.0, 0.45)),
            (ic, 2.0, gdk::RGBA::new(1.0, 1.0, 1.0, 1.0)),
        ] {
            let kose = gtk::gsk::RoundedRect::from_rect(r, 6.0);
            s.append_border(&kose, &[en; 4], &[renk; 4]);
        }
    }
}

glib::wrapper! {
    pub struct Tuval(ObjectSubclass<imp::Tuval>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Tuval {
    fn default() -> Self {
        glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .build()
    }
}

impl Tuval {
    pub fn sahne(&self) -> Ref<'_, Sahne> {
        self.imp().sahne.borrow()
    }

    /// Sahneyi değiştirmek için açar ve yeniden çizim ister.
    pub fn degistir(&self) -> RefMut<'_, Sahne> {
        self.queue_draw();
        self.imp().sahne.borrow_mut()
    }
}
