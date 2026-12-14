//! Istoricul de vizionare ca parte din `Noctura`: filmul pornește de unde ai rămas,
//! poziția se salvează la ~10 secunde și la ieșirea din player sau din aplicație,
//! iar Acasă se reface din istoric după fiecare film (`noctura_home.rs`).
//!
//! Toate citirile și scrierile se fac pe firul ferestrei: fiecare atinge un singur
//! rând dintr-o bază de date locală în modul WAL (vezi `noctura-library`), deci
//! durează sub o milisecundă, mult sub un cadru. Un fir separat ar complica totul
//! fără să se vadă vreo diferență.

use std::time::Duration;

use gpui::Context;
use noctura_torrent::Opened;

use crate::catalog::Watched;
use crate::history::{duration_of, remember, start_at, watched};
use crate::noctura::Noctura;

/// Cât de des se salvează poziția în timpul redării (PLAN.md, secțiunea 8).
const SAVE_EVERY: Duration = Duration::from_secs(10);

impl Noctura {
    /// Unde ai rămas într-un titlu, pentru fereastra de detalii.
    pub fn watched(&self, id: &str) -> Option<Watched> {
        watched(self.library.as_ref()?, id)
    }

    /// Torrentul e gata: filmul intră în istoric și pornește de unde ai rămas.
    /// mpv sare la `start` înainte de primul cadru, deci începutul nu se vede deloc.
    pub fn start_movie(&mut self, link: &str, opened: Opened) {
        let Some(player) = &mut self.player else {
            return;
        };
        let (mut start, mut duration) = (0., 0.);
        // Istoricul reia titlul prin torrentul lui: linkul .torrent de pe archive.org
        // sau magnetul din add-on, cu fișierul ales. Fără link n-ar avea cum.
        let remembered = !link.is_empty();
        if let Some(library) = &self.library
            && remembered
        {
            player.file_id = remember(library, &player.item, link, &opened);
            if let Some(file_id) = player.file_id {
                start = start_at(library, file_id, &player.item);
                duration = duration_of(library, file_id, &player.item);
            }
        }
        // După „Altă sursă” filmul continuă de unde era în sursa veche.
        if let Some(from) = player.start_from.take() {
            start = from;
            duration = player.duration();
        }
        // În terminal se vede de unde s-a reluat, ca reluarea să poată fi verificată.
        eprintln!("noctura: {} pornește de la {start:.0} s", player.item.name);
        // La reluare mpv sare direct la poziție; motorul o cere din timp (`warm.rs`),
        // dacă n-a cerut-o deja cursa dintre surse.
        if let Some(engine) = &self.torrents
            && start > 0.
            && duration > 0.
        {
            engine.warm_at(&opened, start / duration);
        }
        if let Some(video) = &player.video {
            video.load(&opened.url, start);
        }
        let (hash, item) = (opened.info_hash.clone(), player.item.clone());
        player.torrent = Some(opened);
        self.remember_torrent(&hash, &item);
        self.note_played(&item);
    }

    /// Scrie unde a ajuns filmul deschis, dacă e în istoric.
    pub fn save_progress(&self) {
        let (Some(library), Some(player)) = (&self.library, &self.player) else {
            return;
        };
        let Some(file_id) = player.file_id else {
            return;
        };
        // Cât timp mpv încă citește începutul, durata e 0 și poziția nu înseamnă
        // nimic; n-o scriem peste cea bună de data trecută.
        let duration = player.duration();
        if duration <= 0. {
            return;
        }
        if let Err(error) = library.save_position(file_id, player.position(), duration) {
            eprintln!("noctura: nu pot salva poziția: {error:#}");
        }
    }

    /// Salvează poziția la fiecare `SAVE_EVERY`, până la ieșirea din player
    /// (atunci `visit` se schimbă și bucla se oprește).
    pub fn keep_saving(&self, cx: &mut Context<Self>) {
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            loop {
                cx.background_executor().timer(SAVE_EVERY).await;
                let open = noctura.update(cx, |noctura, _| {
                    if noctura.visit == visit {
                        noctura.save_progress();
                    }
                    noctura.visit == visit
                });
                match open {
                    Ok(true) => {}
                    _ => return,
                }
            }
        })
        .detach();
    }

    /// La Cmd+Q și la închiderea ferestrei, poziția și setările se salvează o ultimă dată.
    pub fn save_on_quit(cx: &mut Context<Self>) {
        cx.on_app_quit(|noctura, _| {
            noctura.save_progress();
            noctura.queue_progress();
            noctura.note_watched();
            noctura.prefs.save_if_changed();
            close_engine(noctura);
            async {}
        })
        .detach();
        // Butonul X închide fereastra înainte de Quit, iar odată cu ea pleacă și
        // `Noctura`: motorul trebuie scos și de aici, altfel se închide pe firul ferestrei.
        cx.on_release(|noctura, _| {
            noctura.save_progress();
            noctura.prefs.save_if_changed();
            close_engine(noctura);
        })
        .detach();
    }
}

/// Motorul se închide pe alt fir: pe un disc HFS+ (Mac OS Extended) închiderea unui
/// torrent început umple cu zerouri golurile din fișier, ceea ce pe un disc USB
/// durează și un minut. Pe firul ferestrei, aplicația ar părea înghețată tot timpul acesta.
fn close_engine(noctura: &mut Noctura) {
    if let Some(engine) = noctura.torrents.take() {
        std::thread::spawn(move || drop(engine));
    }
}
