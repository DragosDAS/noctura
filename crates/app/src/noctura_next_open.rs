//! Deschiderea dinainte a torrentului episodului următor (`noctura_next_addon.rs`).
//! Primul din listă poate fi un torrent cu seederi raportați, dar morți: motorul
//! îl caută la nesfârșit, fără eroare. Dacă după `WAIT` nu e deschis, încercăm
//! următorul; cel care răspunde primul rămâne, iar unul venit după e eliberat
//! (`prefetch_ready`). Așa rămâne pornit un singur torrent, nu o cursă întreagă.

use std::time::Duration;

use gpui::Context;
use noctura_addons::Play;

use crate::catalog::Item;
use crate::noctura::Noctura;
use crate::noctura_movie_addon::torrent_pick;
use crate::versions::Version;

/// Cât așteptăm un torrent până încercăm următorul. Un torrent viu își dă lista de
/// fișiere de obicei în una-două secunde; la 90% din episod mai sunt minute bune.
const WAIT: Duration = Duration::from_secs(15);

impl Noctura {
    /// Deschide primul torrent din `order`, iar dacă nu răspunde, pe următorul.
    pub fn open_next(
        &mut self,
        visit: usize,
        index: usize,
        item: Item,
        mut order: Vec<Version>,
        cx: &mut Context<Self>,
    ) {
        if order.is_empty() || !self.wants_next(visit, index) {
            return;
        }
        let version = order.remove(0);
        let Play::Torrent {
            magnet,
            file_idx,
            filename,
        } = &version.play
        else {
            return;
        };
        let Some(engine) = &self.torrents else {
            return;
        };
        eprintln!("noctura: deschid dinainte {}", version.label);
        let pick = torrent_pick(*file_idx, filename.clone(), item.episode.as_ref());
        let answer = engine.open(magnet, pick);
        cx.spawn(async move |noctura, cx| {
            let Ok(Ok(opened)) = answer.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, _| {
                noctura.prefetch_ready(visit, opened, Some(version))
            });
        })
        .detach();
        cx.spawn(async move |noctura, cx| {
            cx.background_executor().timer(WAIT).await;
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.open_next(visit, index, item, order, cx)
            });
        })
        .detach();
    }

    /// Episodul `index` e tot cel următor și n-are încă torrentul deschis.
    fn wants_next(&self, visit: usize, index: usize) -> bool {
        let Some(player) = &self.player else {
            return false;
        };
        self.visit == visit && player.next.index == Some(index) && player.next.prefetch.is_none()
    }
}
