//! Intrarea în player și ieșirea din el, de oriunde din aplicație: „Redă” de pe
//! Acasă, „Continuă vizionarea”, capitolul unui serial sau fereastra de detalii.

use futures::StreamExt;
use gpui::{Context, Window};

use crate::player_fill::use_fill;
use crate::catalog::Item;
use crate::noctura::{Noctura, Screen};
use crate::noctura_start_over::applies;
use crate::player::PlayerState;
use crate::player_video::Video;

impl Noctura {
    /// Deschide playerul peste toată fereastra și pornește titlul. „Înapoi” duce
    /// la ecranul de unde s-a pornit.
    pub fn play(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        let back_to = self.screen;
        // „De la început” ține doar pentru titlul cerut; orice pornire o consumă.
        let from_start = applies(self.start_over.take(), &item);
        self.recheck_films_folder();
        let subtitles = self.subtitle_target(&item);
        let later = match subtitles {
            Some(_) => None,
            None => Some(item.clone()),
        };
        self.go(Screen::Player, window, cx);
        let mut player = PlayerState::open(item, back_to, cx);
        // Ca după „Altă sursă”: `start_movie` pornește de aici, nu din istoric.
        if from_start {
            player.start_from = Some(0.);
        }
        player.use_sound(self.prefs.volume, self.prefs.muted);
        use_fill(&mut player, self.prefs.fill);
        if let Some(video) = &player.video {
            video.style_subtitles(self.prefs.subs_style, &self.prefs.subs_pro);
        }
        player.still = self.still_of(&player.item);
        window.focus(&player.focus);
        if let Some(video) = &mut player.video {
            redraw_on_frames(video, cx);
        }
        self.player = Some(player);
        self.load_movie(cx);
        self.fetch_subtitles(subtitles, cx);
        // Fără id de la detalii, îl căutăm în metadatele titlului (`noctura_subs_meta.rs`).
        if let Some(item) = later {
            self.fetch_subtitles_from_meta(&item, cx);
        }
        self.watch_next(window, cx);
    }

    /// Oprește filmul și scoate ultimul lui cadru din memoria GPU a ferestrei.
    /// Înainte, salvează unde a rămas, iar Acasă se reface cu poziția nouă.
    /// Torrentul nu se mai descarcă după aceea (vezi `release` din noctura-torrent).
    pub fn close_player(&mut self, window: &mut Window) {
        self.save_progress();
        self.queue_progress();
        self.note_watched();
        let Some(mut player) = self.player.take() else {
            return;
        };
        // Și schimbarea episodului trece pe aici, deci sunetul ajunge la următorul.
        self.prefs.volume = player.volume;
        self.prefs.muted = player.muted;
        self.prefs.fill = player.fill;
        // La fel limba subtitrării aleasă aici: următorul film pornește tot cu ea.
        if let Some(key) = player.subs.chosen.take() {
            self.prefs.subs_lang = key;
        }
        if let Some(video) = &mut player.video {
            video.forget_frame(window);
        }
        crate::now_playing::clear();
        // Filmul nu mai rulează: motorul îl pune pe pauză sau, dacă e descărcat tot,
        // îl lasă să trimită altora o vreme, apoi face curățenia cache-ului.
        if let (Some(engine), Some(opened)) = (&self.torrents, &player.torrent) {
            engine.set_policy(self.cache_policy());
            engine.release(&opened.info_hash);
        }
        // Capitolul următor, cerut dinainte (`noctura_next_prefetch.rs`), nu mai trebuie.
        if let (Some(engine), Some(opened)) = (&self.torrents, &player.next.prefetch) {
            engine.release(&opened.info_hash);
        }
        self.refresh_shelves();
        self.refresh_series_seen();
    }

    /// Închide playerul (filmul se oprește odată cu el) și iese din ecranul
    /// complet, ca restul aplicației să revină în fereastra obișnuită.
    pub fn leave_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        let back_to = match &self.player {
            Some(player) => player.back_to,
            None => Screen::Home,
        };
        self.go(back_to, window, cx);
        self.stop_strays_soon(cx);
    }
}

/// mpv ne anunță din firul lui la fiecare cadru nou; aici, pe firul principal,
/// redesenăm ecranul. Bucla se termină singură când filmul se închide.
fn redraw_on_frames(video: &mut Video, cx: &mut Context<Noctura>) {
    let Some(mut frames) = video.take_frame_signal() else {
        return;
    };
    cx.spawn(async move |noctura, cx| {
        while frames.next().await.is_some() {
            if noctura.update(cx, |_, cx| cx.notify()).is_err() {
                return;
            }
        }
    })
    .detach();
}
