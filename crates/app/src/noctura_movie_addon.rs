//! Redarea unei variante venite de la un add-on de stream-uri: un torrent (cu
//! fișierul ales de add-on) merge prin același motor ca torrentele archive.org,
//! un link direct merge drept la mpv. Linkul direct trece pe lângă VPN și proxy,
//! deci îl folosim doar în modul direct, ca adresa reală să nu se vadă.

use gpui::Context;
use noctura_addons::Play;
use noctura_torrent::{Opened, Pick, Route, Unprotected};

use crate::catalog::Origin;
use crate::episode_ref::EpisodeRef;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::pick_group::info_hash;

impl Noctura {
    /// Pornește varianta aleasă a titlului din player. Întoarce `false` dacă titlul
    /// e de pe archive.org și nu are variantă de add-on: atunci îl pornește `load_movie`.
    pub fn load_addon_movie(&mut self, cx: &mut Context<Self>) -> bool {
        // Candidații sunt doar pentru filmul pornit acum, nu și pentru următorul.
        let racers = std::mem::take(&mut self.racers);
        let Some(player) = &mut self.player else {
            return true;
        };
        let play = match (&player.item.stream, &player.item.origin) {
            (Some(play), _) => play.clone(),
            (None, Origin::Archive) => return false,
            (None, Origin::Addon { .. }) => {
                player.video = None;
                player.notice =
                    Some(tr("Alege întâi o variantă din fereastra de detalii.").to_string());
                return true;
            }
        };
        match play {
            Play::Torrent {
                magnet,
                file_idx,
                filename,
            } => {
                let pick = torrent_pick(file_idx, filename, player.item.episode.as_ref());
                // Episodul deschis dinainte (`noctura_next_addon.rs`): mpv îl primește direct.
                if let Some(opened) = self.take_handoff(&magnet) {
                    eprintln!(
                        "noctura: pornesc torrentul deschis dinainte {}",
                        opened.info_hash
                    );
                    let visit = self.visit;
                    self.movie_ready(visit, &magnet, Ok(opened), cx);
                    return true;
                }
                // „Redă” a lăsat mai mulți candidați: îi pornim în cursă (`noctura_race.rs`).
                match racers.len() >= 2 {
                    true => self.open_race(racers, cx),
                    false => self.open_addon_torrent(magnet, pick, cx),
                }
            }
            Play::Url(url) => self.open_addon_url(&url),
            Play::External(_) => {
                if let Some(player) = &mut self.player {
                    player.video = None;
                    player.notice = Some(
                        tr("Această variantă se deschide doar în afara aplicației.").to_string(),
                    );
                }
            }
        }
        true
    }

    /// Torrentul predat de `start_ready`, dacă e chiar al acestui magnet. Altul nu
    /// mai trebuie nimănui, deci îl eliberăm.
    fn take_handoff(&mut self, magnet: &str) -> Option<Opened> {
        let opened = self.handoff.take()?;
        let wanted = info_hash(&Play::Torrent {
            magnet: magnet.to_string(),
            file_idx: None,
            filename: None,
        });
        if wanted.as_deref() == Some(opened.info_hash.to_lowercase().as_str()) {
            return Some(opened);
        }
        if let Some(engine) = &self.torrents {
            engine.release(&opened.info_hash);
        }
        None
    }

    fn open_addon_torrent(&mut self, magnet: String, pick: Pick, cx: &mut Context<Self>) {
        let Some(engine) = &self.torrents else {
            self.movie_failed(anyhow::anyhow!("motorul de torrent nu a pornit"));
            return;
        };
        eprintln!("noctura: pornesc varianta din add-on {magnet}");
        let answer = engine.open(&magnet, pick);
        // Ca la `load_movie`: dacă s-a ieșit din player între timp, răspunsul se aruncă.
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            let opened = match answer.await {
                Ok(opened) => opened,
                Err(_) => Err(anyhow::anyhow!("motorul de torrent s-a oprit")),
            };
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.movie_ready(visit, &magnet, opened, cx)
            });
        })
        .detach();
    }

    fn open_addon_url(&mut self, url: &str) {
        if self.network.route != Route::Direct {
            self.movie_failed(Unprotected.into());
            return;
        }
        eprintln!("noctura: pornesc linkul direct din add-on {url}");
        let Some(player) = &mut self.player else {
            return;
        };
        // Un link direct nu intră în istoric, dar după „Altă sursă” continuă de unde era.
        let start = player.start_from.take().unwrap_or(0.);
        if let Some(video) = &player.video {
            video.load(url, start);
        }
    }
}

/// Fișierul de redat: indexul dat de add-on, altfel episodul căutat după nume în
/// pachetul de sezon, altfel cel mai mare video (cu numele dat de add-on).
pub fn torrent_pick(
    file_idx: Option<usize>,
    filename: Option<String>,
    episode: Option<&EpisodeRef>,
) -> Pick {
    match (file_idx, episode) {
        (Some(index), _) => Pick::Index(index),
        (None, Some(episode)) => episode.pick(),
        (None, None) => Pick::Largest(filename),
    }
}
