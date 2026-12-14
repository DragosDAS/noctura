//! De unde vine filmul pornit de „Redă”: torrentul titlului de la Internet Archive,
//! citit de mpv prin serverul local, sau un link direct dacă motorul n-a pornit
//! (doar în modul direct: cu VPN sau proxy, playerul spune că protecția lipsește).
//! Torrentul are nevoie de câteva secunde (lista de fișiere, primii peers), așa că
//! îl așteptăm pe un task, fără să blocăm fereastra; până atunci playerul arată
//! imaginea titlului, ca la orice film care încă se încarcă.

use gpui::Context;
use noctura_torrent::{Pick, Route, Stats, Unprotected};

use crate::archive::torrent_url;
use crate::noctura::Noctura;
use crate::player_video::direct_url;
use crate::start_log;

impl Noctura {
    /// Încarcă filmul titlului în playerul tocmai deschis: torrentul lui de pe
    /// Internet Archive, același pentru orice titlu (din căutare, rânduri, istoric).
    pub fn load_movie(&mut self, cx: &mut Context<Self>) {
        // Doar pentru dezvoltare: alt fișier în locul torrentului (`noctura_dev_play.rs`).
        if self.play_url_from_env() {
            return;
        }
        // Variantele de la add-on-uri au drumul lor (`noctura_movie_addon.rs`).
        if self.load_addon_movie(cx) {
            return;
        }
        let Some(player) = &self.player else {
            return;
        };
        let Some(video) = &player.video else {
            return;
        };
        let Some(engine) = &self.torrents else {
            // Cu VPN sau proxy ales, un link direct ar arăta adresa reală: nu-l folosim.
            if self.network.route != Route::Direct {
                self.movie_failed(Unprotected.into());
                return;
            }
            // Linkurile directe nu intră în istoric: sunt doar o rezervă de test, iar
            // mai multe titluri împart același trailer, deci poziția ar fi a nimănui.
            video.load(direct_url(&player.item.name), 0.);
            return;
        };
        let link = torrent_url(&player.item.id);
        start_log::log(&format!("pornesc torrentul {link}"));
        let file = player.item.file.as_ref().map(|file| file.to_string());
        let answer = engine.open(&link, Pick::Largest(file));
        // Dacă între timp s-a ieșit din player, `visit` s-a schimbat și răspunsul se aruncă.
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            let opened = match answer.await {
                Ok(opened) => opened,
                Err(_) => Err(anyhow::anyhow!("motorul de torrent s-a oprit")),
            };
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.movie_ready(visit, &link, opened, cx)
            });
        })
        .detach();
    }

    /// Cifrele torrentului din player, pentru panoul „Detalii stream”.
    pub fn torrent_stats(&self) -> Option<Stats> {
        let engine = self.torrents.as_ref()?;
        let opened = self.player.as_ref()?.torrent.as_ref()?;
        engine.stats(&opened.info_hash, opened.file_index)
    }
}
