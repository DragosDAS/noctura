//! Playerul video, pe libmpv: redă aproape orice (MP4, MKV, AVI, subtitrări SRT și
//! ASS) pe Mac, Windows și Linux. Tot codul `unsafe` stă aici și în fișierele
//! `player_mpv_*.rs`; restul aplicației vede doar funcțiile sigure de mai jos
//! și din `player_mpv_controls.rs`.
//! Comenzile merg prin proprietățile mpv: `pause`, `mute`, `volume`, `time-pos`…

use std::cell::{Cell, RefCell};

use futures::channel::mpsc::UnboundedReceiver;
use gpui::Window;

use crate::chapters::Chapter;
use crate::lang::current;
use crate::lang_audio::audio_codes;
use crate::player_hdr::Hdr;
use crate::player_mpv_chapters::watch_chapters;
use crate::player_mpv_ffi::*;
use crate::player_mpv_frame::Picture;
use crate::player_mpv_props::set_option;
use crate::player_mpv_renderer::{Frame, Sizes};
use crate::player_mpv_watch::{DHEIGHT, DWIDTH, Values, watch_all};

/// Cel mai mare cadru pe care îl randăm; destul pentru un ecran obișnuit.
const MAX_WIDTH: f64 = 1920.;
const MAX_HEIGHT: f64 = 1080.;

pub struct Video {
    /// Playerul mpv; îl folosesc și funcțiile din `player_mpv_props.rs`.
    pub(crate) mpv: *mut MpvHandle,
    picture: Picture,
    /// Ultimele valori ale proprietăților urmărite (`player_mpv_watch.rs`).
    pub(crate) watched: Cell<Values>,
    /// Capitolele filmului (`player_mpv_chapters.rs`).
    pub(crate) chapters: RefCell<Vec<Chapter>>,
    /// „Umple ecranul” (`player_fill.rs`): cadrul are forma ferestrei, iar mpv
    /// taie din film cât prisosește.
    fill: bool,
    /// HDR pe ecranele care îl au (`player_hdr.rs`).
    pub(crate) hdr: Cell<Hdr>,
}

impl Video {
    /// Pornește playerul, încă fără film: filmul vine cu `load`, poate abia după
    /// câteva secunde (torrentul). `None` dacă libmpv nu pornește.
    pub fn open() -> Option<Video> {
        // SAFETY: opțiunile se pun înainte de `mpv_initialize`, cum cere mpv.
        unsafe {
            let mpv = mpv_create();
            if mpv.is_null() {
                return None;
            }
            // Imaginea vine la noi prin API-ul de randare, nu într-o fereastră a mpv.
            set_option(mpv, "vo", "libmpv");
            // La final rămâne ultimul cadru pe ecran, în loc să se închidă filmul.
            set_option(mpv, "keep-open", "yes");
            set_option(mpv, "ytdl", "no");
            // Fără film, mpv așteaptă comanda `loadfile` în loc să se oprească.
            set_option(mpv, "idle", "yes");
            // `NOCTURA_MPV_LOG=/cale/mpv.log`: jurnalul lui mpv, pentru o redare care
            // se oprește fără eroare (de exemplu doar pe un sistem). Doar la depanare.
            if let Ok(path) = std::env::var("NOCTURA_MPV_LOG") {
                set_option(mpv, "log-file", &path);
            }
            // Decodarea pe placa video (VideoToolbox pe Mac), cu cadrele copiate
            // înapoi în memorie: randarea „software” le vrea acolo. Fără ea,
            // procesorul decoda singur fiecare cadru, mai ales la 4K/HEVC. Pe Mac,
            // randarea OpenGL (`player_mpv_render_gl.rs`) renunță apoi la copie.
            set_option(mpv, "hwdec", "auto-copy-safe");
            let picture = match mpv_initialize(mpv) {
                0.. => Picture::new(mpv),
                _ => None,
            };
            let Some(picture) = picture else {
                mpv_terminate_destroy(mpv);
                return None;
            };
            watch_all(mpv);
            watch_chapters(mpv);
            Some(Video {
                mpv,
                picture,
                watched: Cell::new(Values::default()),
                chapters: RefCell::new(Vec::new()),
                fill: false,
                hdr: Cell::new(Hdr::default()),
            })
        }
    }

    /// Încarcă filmul de la `url`, de la secunda `start_s` (unde ai rămas data
    /// trecută); dacă playerul nu e pe pauză, pornește imediat. Opțiunea `start`,
    /// pusă înainte de `loadfile`, face saltul înainte de primul cadru, deci merge și
    /// cu playerul pornit gol (`idle`), fără să așteptăm să se afle durata.
    pub fn load(&self, url: &str, start_s: f64) {
        // De la început, fără `start`: și „0” e un salt, iar la un MKV saltul citește
        // întâi lista de salturi de la sfârșitul fișierului și abia apoi cere din nou
        // începutul. „none” șterge și locul unui film reluat înainte în același player.
        let start = match start_s > 0. {
            true => format!("{start_s:.2}"),
            false => "none".to_string(),
        };
        self.set("start", &start);
        // Pista audio după limbă, nu cea marcată implicită în fișier (`lang_audio.rs`).
        self.set("alang", audio_codes(current()));
        self.command(&["loadfile", url]);
    }

    /// Semnalul trimis de mpv la fiecare cadru nou; vezi `Noctura::play`.
    pub fn take_frame_signal(&mut self) -> Option<UnboundedReceiver<()>> {
        self.picture.take_signal()
    }

    /// Cadrul de desenat acum, dacă a sosit vreunul.
    pub fn frame(&mut self, window: &mut Window) -> Option<Frame> {
        self.update_hdr(window);
        let image = match self.fill {
            true => fill_size(window),
            false => self.frame_size(),
        };
        let sizes = Sizes {
            image,
            surface: window_pixels(window),
        };
        self.picture.frame(sizes, window)
    }

    /// Taie filmul cât să umple fereastra. Tăierea o face mpv (`panscan`), nu
    /// GPUI: el pune subtitrarea în partea care se vede, nu peste marginile tăiate.
    pub fn set_fill(&mut self, fill: bool) {
        self.fill = fill;
        self.set("panscan", if fill { "1.0" } else { "0.0" });
    }

    /// Înainte de închidere: scoate ultimul cadru din memoria GPU a ferestrei, iar
    /// fereastra iese din HDR.
    pub fn forget_frame(&mut self, window: &mut Window) {
        self.stop_hdr(window);
        self.picture.forget(window);
    }

    /// Randarea poate face HDR (`player_hdr.rs`).
    pub(crate) fn can_hdr(&self) -> bool {
        self.picture.can_hdr()
    }

    /// Cere firului de randare cadre HDR sau iar obișnuite (`player_hdr.rs`).
    pub(crate) fn want_hdr(&self, on: bool) {
        self.picture.want_hdr(on);
    }

    /// Mărimea filmului, micșorată să încapă în 1920×1080. Lățimea e multiplu de
    /// 16, ca rândurile să fie aliniate cum îi place mpv (merge mai repede).
    fn frame_size(&self) -> (usize, usize) {
        let width = self.watched(DWIDTH);
        let height = self.watched(DHEIGHT);
        if width <= 0. || height <= 0. {
            return (0, 0);
        }
        let scale = (MAX_WIDTH / width).min(MAX_HEIGHT / height).min(1.);
        let width = (width * scale) as usize / 16 * 16;
        (width, (height * scale) as usize)
    }
}

/// Închiderea oprește filmul și sunetul. O face firul de randare, ca fereastra să
/// nu aștepte după mpv (`player_mpv_frame_thread.rs`).
impl Drop for Video {
    fn drop(&mut self) {
        self.picture.close();
    }
}

/// Fereastra în pixeli reali (pe Retina, de două ori mărimea ei): pe placa video
/// desenăm cât tot ecranul, iar benzile negre și tăierea le face mpv.
fn window_pixels(window: &Window) -> (usize, usize) {
    let view = window.viewport_size();
    let scale = window.scale_factor();
    let width = f32::from(view.width) * scale;
    let height = f32::from(view.height) * scale;
    (
        width.round().max(0.) as usize,
        height.round().max(0.) as usize,
    )
}

/// Un cadru cu forma ferestrei, cât încape în 1920×1080 (vezi `Video::set_fill`).
fn fill_size(window: &Window) -> (usize, usize) {
    let view = window.viewport_size();
    let (width, height) = (f64::from(view.width), f64::from(view.height));
    if width <= 0. || height <= 0. {
        return (0, 0);
    }
    let scale = (MAX_WIDTH / width).min(MAX_HEIGHT / height);
    let width = (width * scale) as usize / 16 * 16;
    (width, (height * scale) as usize)
}
