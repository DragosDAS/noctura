//! Pornirea episodului următor din cardul „Urmează” (la capătul numărătorii sau
//! din „Pornește acum”), a altui episod din lista din player, și „Anulează”.

use std::time::Duration;

use gpui::{Context, Window};

use crate::noctura::Noctura;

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
        if let Some(opened) = player.torrent.take() {
            held.push(opened.info_hash);
        }
        if let Some(opened) = player.next.prefetch.take() {
            held.push(opened.info_hash);
        }
        // Prin fereastra serialului, ca la un click pe rând: un episod de la un
        // add-on are nevoie întâi de variante, iar rândul lui spune că se caută.
        // Fereastra serialului închide playerul și, odată cu el, oprirea la ora de
        // somn (`noctura_go.rs`); la episodul următor ea trebuie să continue.
        let sleep = std::mem::take(&mut self.sleep);
        self.open_show(item, None, window, cx);
        self.play_episode(index, window, cx);
        self.sleep = sleep;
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
