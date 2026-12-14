//! Pornirea episodului următor din cardul „Urmează” (la capătul numărătorii sau
//! din „Pornește acum”), a altui episod din lista din player, și „Anulează”.

use std::time::Duration;

use gpui::{Context, Window};
use noctura_torrent::{Engine, Opened};

use crate::noctura::Noctura;
use crate::ready_episode::{ReadyEpisode, warm_enough};

/// Cât mai ținem torrentul vechi după ce a pornit episodul următor. Fără pauza
/// asta motorul l-ar pune pe pauză chiar când îl redeschide noul episod (același
/// torrent, la capitolele de pe archive.org).
const HOLD: Duration = Duration::from_secs(30);

impl Noctura {
    pub fn start_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(player) = &self.player else {
            return;
        };
        let Some(index) = player.next.index else {
            return;
        };
        eprintln!("noctura: pornesc episodul următor, {}", player.next.label);
        self.switch_episode(index, window, cx);
    }

    /// Alt episod din serialul care rulează: din „Urmează” sau din lista din player.
    pub fn switch_episode(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(player) = &mut self.player else {
            return;
        };
        let Some(show) = &self.series.show else {
            return;
        };
        let item = show.item.clone();
        // Torrentele vechiului episod nu se eliberează la închiderea playerului,
        // ci puțin mai târziu (`HOLD`).
        let mut held = Vec::new();
        let mut same = None;
        if let Some(opened) = player.torrent.take() {
            same = Some(opened.info_hash.to_lowercase());
            held.push(opened.info_hash);
        }
        // Ce s-a pregătit pentru episodul următor (`noctura_next_addon.rs`) merge doar
        // la el; torrentul gata trece la noul player, cel neterminat se ține și el puțin.
        let mut ready = ReadyEpisode {
            index,
            versions: Vec::new(),
            warm: None,
            same,
        };
        let next = &mut player.next;
        let ours = next.index == Some(index);
        if ours {
            ready.versions = std::mem::take(&mut next.versions);
        }
        if let Some(opened) = next.prefetch.take() {
            let version = next.prefetched.take();
            match (ours, version, &self.torrents) {
                (true, Some(version), Some(engine)) if is_warm(engine, &opened) => {
                    ready.warm = Some((version, opened));
                }
                _ => held.push(opened.info_hash),
            }
        }
        self.ready_episode = Some(ready);
        // Prin fereastra serialului, ca la un click pe rând: un episod de la un
        // add-on are nevoie întâi de variante, iar rândul lui spune că se caută.
        self.open_show(item, None, window, cx);
        self.play_episode(index, window, cx);
        // Un capitol de pe archive.org nu-l ia; torrentul gata nu rămâne deschis degeaba.
        if let Some(ready) = self.ready_episode.take()
            && let Some((_, opened)) = ready.warm
        {
            held.push(opened.info_hash);
        }
        // Din player în player: fără ecranul serialului dedesubt cât apare noul
        // episod. Un episod de la un add-on pornește mai târziu, din fereastra
        // serialului, iar atunci trecerea de acolo e firească.
        if let Some(player) = &mut self.player {
            player.crossfade = false;
        }
        self.release_later(held, cx);
    }

    pub fn cancel_next(&mut self, cx: &mut Context<Self>) {
        if let Some(player) = &mut self.player {
            player.next.cancelled = true;
            player.next.countdown_from = None;
        }
        cx.notify();
    }

    fn release_later(&self, held: Vec<String>, cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = noctura.update(cx, |noctura, _| {
                let Some(engine) = &noctura.torrents else {
                    return;
                };
                for info_hash in &held {
                    engine.release(info_hash);
                }
            });
        })
        .detach();
    }
}

/// Torrentul deschis dinainte a adus destul ca episodul să pornească direct cu el.
fn is_warm(engine: &Engine, opened: &Opened) -> bool {
    let Some(stats) = engine.stats(&opened.info_hash, opened.file_index) else {
        return false;
    };
    let warm = warm_enough(opened.len, stats.done);
    eprintln!(
        "noctura: episodul deschis dinainte are {:.1}% (peers {}), gata: {warm}",
        stats.done * 100.,
        stats.peers
    );
    warm
}
