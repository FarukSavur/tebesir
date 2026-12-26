//! Pencereyi doğrudan X11 ile bütün ekranların ve panelin üstüne yayar.
//! GTK4 konum, katman ve pencere yöneticisini atlama ayarı sunmaz.

use crate::cizim::{Alan, Nokta};
use crate::goruntu::Bolge;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConfigureWindowAux,
    ConnectionExt as _, EventMask, ImageFormat, ImageOrder, InputFocus, MapState, StackMode,
    Window,
};
use x11rb::rust_connection::RustConnection;

pub type Sonuc<T> = Result<T, Box<dyn std::error::Error>>;

/// İsteğin kullanıcı eylemiyle geldiğini bildirir, GNOME odak vermeyi reddetmez.
const KAYNAK_KULLANICI: u32 = 2;

pub struct X11 {
    b: RustConnection,
    kok: Window,
}

impl X11 {
    pub fn baglan() -> Sonuc<Self> {
        let (b, ekran) = x11rb::connect(None)?;
        let kok = b.setup().roots[ekran].root;
        Ok(Self { b, kok })
    }

    /// Bütün monitörleri saran en ve boy.
    pub fn ekran_boyutu(&self) -> Sonuc<(u32, u32)> {
        let g = self.b.get_geometry(self.kok)?.reply()?;
        Ok((g.width.into(), g.height.into()))
    }

    /// İmlecin bulunduğu monitör.
    pub fn imlecin_monitoru(&self) -> Sonuc<Alan> {
        let i = self.b.query_pointer(self.kok)?.reply()?;
        let imlec = Nokta::yeni(i.root_x.into(), i.root_y.into());
        let monitorler = self.b.randr_get_monitors(self.kok, true)?.reply()?.monitors;
        let alanlar: Vec<Alan> = monitorler
            .iter()
            .map(|m| Alan {
                x: m.x.into(),
                y: m.y.into(),
                en: m.width.into(),
                boy: m.height.into(),
            })
            .collect();
        let bulunan = alanlar.iter().find(|a| a.icerir(imlec)).or(alanlar.first());
        bulunan.copied().ok_or_else(|| "no monitor found".into())
    }

    /// Pencereyi pencere yöneticisinden bağımsız kılar. Gösterilmeden önce
    /// çağrılmalıdır.
    pub fn bagimsiz_yap(&self, pencere: Window) -> Sonuc<()> {
        let ayar = ChangeWindowAttributesAux::new().override_redirect(1);
        Ok(self.b.change_window_attributes(pencere, &ayar)?.check()?)
    }

    /// Pencereyi en üste, bütün ekrana yayar.
    pub fn yay(&self, pencere: Window, (en, boy): (u32, u32)) -> Sonuc<()> {
        let ayar = ConfigureWindowAux::new()
            .x(0)
            .y(0)
            .width(en)
            .height(boy)
            .stack_mode(StackMode::ABOVE);
        Ok(self.b.configure_window(pencere, &ayar)?.check()?)
    }

    pub fn gorunur_mu(&self, pencere: Window) -> Sonuc<bool> {
        let o = self.b.get_window_attributes(pencere)?.reply()?;
        Ok(o.map_state == MapState::VIEWABLE)
    }

    /// Ekranda görünenin pikselleri; mavi, yeşil, kırmızı, boş sırasıyla.
    pub fn goruntu(&self, b: Bolge) -> Sonuc<Vec<u8>> {
        let g = self
            .b
            .get_image(ImageFormat::Z_PIXMAP, self.kok, b.x, b.y, b.en, b.boy, !0)?
            .reply()?;
        let beklenen = usize::from(b.en) * usize::from(b.boy) * 4;
        let sirali = self.b.setup().image_byte_order == ImageOrder::LSB_FIRST;
        if !sirali || !matches!(g.depth, 24 | 32) || g.data.len() != beklenen {
            return Err("unsupported screen format".into());
        }
        Ok(g.data)
    }

    pub fn odak_al(&self, pencere: Window) -> Sonuc<()> {
        let ebeveyn = InputFocus::POINTER_ROOT;
        Ok(self
            .b
            .set_input_focus(ebeveyn, pencere, x11rb::CURRENT_TIME)?
            .check()?)
    }

    fn atom(&self, ad: &[u8]) -> Sonuc<u32> {
        Ok(self.b.intern_atom(false, ad)?.reply()?.atom)
    }

    /// Klavyenin bağlı olduğu, pencere yöneticisinin bildiği pencere.
    pub fn etkin_pencere(&self) -> Sonuc<Option<Window>> {
        let atom = self.atom(b"_NET_ACTIVE_WINDOW")?;
        let o = self
            .b
            .get_property(false, self.kok, atom, AtomEnum::WINDOW, 0, 1)?
            .reply()?;
        Ok(o.value32().and_then(|mut d| d.next()).filter(|p| *p != 0))
    }

    /// Odağı çizimden önceki pencereye geri verir.
    pub fn etkinlestir(&self, pencere: Window) -> Sonuc<()> {
        let atom = self.atom(b"_NET_ACTIVE_WINDOW")?;
        let veri = [KAYNAK_KULLANICI, x11rb::CURRENT_TIME, 0, 0, 0];
        let ileti = ClientMessageEvent::new(32, pencere, atom, veri);
        let hedef = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        self.b.send_event(false, self.kok, hedef, ileti)?;
        self.b.flush()?;
        Ok(())
    }
}
