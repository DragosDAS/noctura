//! Pe la 90% dintr-un capitol de pe archive.org, fișierul capitolului următor
//! (din același torrent) intră în descărcare, ca „Urmează” să pornească fără
//! așteptare. Doar el, nu tot serialul. La un episod de la add-on, tot atunci îi
//! cerem variantele și îl deschidem pe cel mai bun (`noctura_next_addon.rs`).

use gpui::Context;
use noctura_torrent::{Opened, Pick};

use crate::archive::torrent_url;
use crate::noctura::Noctura;
use crate::versions::Version;

/// Cât din episod trebuie să fi trecut.
const NEAR_END: f64 = 0.9;

impl Noctura {
    pub fn prefetch_next(&mut self, cx: &mut Context<Self>) {
        let Some(player) = &mut self.player else {
            return;
        };
        let Some(index) = player.next.index else {
            return;
        };
        let duration = player.duration();
        if player.next.asked || duration <= 0. || player.position() < NEAR_END * duration {
            return;
        }
        player.next.asked = true;
        let id = player.item.id.to_string();
        if player.item.stream.is_some() {
            self.prefetch_addon_next(index, cx);
            return;
        }
        let Some(file) = self.next_file(index) else {
            return;
        };
        let Some(engine) = &self.torrents else {
            return;
        };
        eprintln!("noctura: cer dinainte {file}");
        let answer = engine.open(&torrent_url(&id), Pick::Largest(Some(file)));
        let visit = self.visit;
        cx.spawn(async move |noctura, cx| {
            let Ok(Ok(opened)) = answer.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, _| noctura.prefetch_ready(visit, opened, None));
        })
        .detach();
    }

    fn next_file(&self, index: usize) -> Option<String> {
        let show = self.series.show.as_ref()?;
        show.episodes().get(index)?.file.clone()
    }

    /// Dacă între timp s-a ieșit din player, fișierul nu mai trebuie. `version` e
    /// varianta de la add-on a episodului, la archive.org `None`.
    pub fn prefetch_ready(&mut self, visit: usize, opened: Opened, version: Option<Version>) {
        if self.visit == visit
            && let Some(player) = &mut self.player
            && player.next.prefetch.is_none()
        {
            player.next.prefetch = Some(opened);
            player.next.prefetched = version;
            return;
        }
        if let Some(engine) = &self.torrents {
            engine.release(&opened.info_hash);
        }
    }
}
