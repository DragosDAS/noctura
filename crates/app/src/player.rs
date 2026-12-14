//! Starea playerului: ce titlu rulează, dacă e pe pauză, dacă se văd comenzile
//! și panoul cu detaliile stream-ului. Redarea propriu-zisă o face `Video`; aici
//! sunt doar deciziile pe care le iau butoanele și tastele.

use std::time::Instant;

use gpui::{App, FocusHandle};

use noctura_torrent::Opened;

use crate::catalog::Item;
use crate::finale::Finale;
use crate::next_up::NextUp;
use crate::noctura::Screen;
use crate::player_tap::PendingTap;
use crate::player_video::Video;
use crate::subs_state::Subs;
use crate::versions::Version;

pub struct PlayerState {
    pub item: Item,
    /// `None` dacă filmul nu s-a putut deschide; atunci rămâne imaginea titlului.
    pub video: Option<Video>,
    /// Torrentul din care vine filmul, după ce e pregătit; `None` la un link direct.
    pub torrent: Option<Opened>,
    /// Fișierul în istoricul de vizionare, ca poziția să se poată salva; `None`
    /// până e gata torrentul și pentru linkurile directe.
    pub file_id: Option<i64>,
    pub playing: bool,
    /// Mesajul din mijlocul ecranului când filmul n-a putut porni (de exemplu, disc plin).
    /// Deja tradus: unele mesaje au cifre în ele (spațiul de pe disc).
    pub notice: Option<String>,
    /// Sunetul: `volume` rămâne neschimbat pe mut, ca să revină la același nivel.
    pub muted: bool,
    pub volume: f32,
    /// Glisorul de volum se vede cât timp mouse-ul e peste butonul de volum.
    pub volume_open: bool,
    /// Crește la fiecare deschidere a glisorului, ca animația lui să pornească din nou.
    pub volume_opened: usize,
    /// Ultima atingere a butonului sau a glisorului de volum; vezi `player_sound.rs`.
    pub volume_tapped_at: Option<Instant>,
    /// Când s-a schimbat sunetul de la tastatură, pentru mesajul din mijlocul ecranului.
    pub volume_hud_at: Option<Instant>,
    /// Imaginea mărită până dispar benzile negre; vezi `player_fill.rs`.
    pub fill: bool,
    pub stats: bool,
    /// Panoul cu episoadele serialului; vezi `player_episodes.rs`.
    pub episodes: bool,
    /// Meniul de subtitrări: limba și aspectul; vezi `player_subs_menu.rs`.
    pub subs_menu: bool,
    /// Celelalte surse bune ale titlului, pentru „Altă sursă” (`player_sources_menu.rs`).
    /// Goală când titlul n-a pornit din fereastra de detalii (de exemplu, din istoric).
    pub sources: Vec<Version>,
    pub sources_menu: bool,
    /// Viteza de redare și panoul ei (`player_speed.rs`); 1 e viteza normală.
    pub speed: f64,
    pub speed_menu: bool,
    /// Unde e bulina cât ții apăsat pe bara de progres, ca fracțiune din film; filmul
    /// sare acolo abia când dai drumul (`player_seek_drag.rs`).
    pub seek_drag: Option<f32>,
    /// Unde e mouse-ul deasupra barei de progres, pentru ora de deasupra ei
    /// (`player_seek_time.rs`).
    pub seek_hover: Option<f32>,
    /// De unde pornește filmul după o schimbare de sursă: secunda la care ai rămas
    /// în cea veche, nu poziția din istoric a fișierului nou (`noctura_history.rs`).
    pub start_from: Option<f64>,
    /// Ecranul la care duce „Înapoi”.
    pub back_to: Screen,
    /// Playerul ia focusul, ca Space, săgețile și Escape să ajungă la el.
    pub focus: FocusHandle,
    /// Ultima mișcare a mouse-ului sau ultima tastă; vezi `player_idle.rs`.
    pub active_at: Instant,
    /// Când au reapărut comenzile, pentru estomparea la intrare.
    pub shown_at: Instant,
    /// Când s-a deschis playerul și dacă ecranul de dinainte se vede dedesubt
    /// cât playerul apare; vezi `noctura_crossfade.rs`.
    pub opened_at: Instant,
    pub crossfade: bool,
    /// Imaginea episodului, arătată până la primul cadru în locul celei a serialului.
    pub still: Option<String>,
    /// Subtitrările de la add-on-uri; vezi `player_subs.rs`.
    pub subs: Subs,
    /// Episodul următor dintr-un serial; vezi `next_up.rs`.
    pub next: NextUp,
    /// Outro-ul de după ultimul episod al serialului; vezi `finale.rs`.
    pub finale: Finale,
    /// A apărut primul cadru; până atunci procentul de încărcare vine de la
    /// torrent, după aceea de la cache-ul lui mpv (`player_percent.rs`).
    pub first_frame: bool,
    /// Cel mai mare procent de pornire arătat, ca cifra să nu dea înapoi.
    pub start_shown: f32,
    /// Click pe film a cărui pauză încă așteaptă un eventual al doilea click (`player_tap.rs`).
    pub tap: PendingTap,
}

impl PlayerState {
    /// Pornește playerul, gata să redea de cum sosește filmul (vezi `noctura_movie.rs`),
    /// ca după un click pe „Redă”.
    pub fn open(item: Item, back_to: Screen, cx: &mut App) -> Self {
        let mut video = Video::open();
        if let Some(video) = &mut video {
            video.play();
        }
        let now = Instant::now();
        PlayerState {
            item,
            video,
            torrent: None,
            file_id: None,
            playing: true,
            notice: None,
            muted: false,
            volume: 1.,
            volume_open: false,
            volume_opened: 0,
            volume_tapped_at: None,
            volume_hud_at: None,
            fill: false,
            stats: false,
            episodes: false,
            subs_menu: false,
            sources: Vec::new(),
            sources_menu: false,
            speed: 1.,
            speed_menu: false,
            seek_drag: None,
            seek_hover: None,
            start_from: None,
            back_to,
            focus: cx.focus_handle(),
            active_at: now,
            shown_at: now,
            opened_at: now,
            crossfade: true,
            still: None,
            subs: Subs::default(),
            next: NextUp::default(),
            finale: Finale::default(),
            first_frame: false,
            start_shown: 0.,
            tap: PendingTap::default(),
        }
    }
}
