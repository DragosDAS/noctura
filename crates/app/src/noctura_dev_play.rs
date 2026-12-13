//! Cârlige doar pentru dezvoltare: `NOCTURA_PLAY` pornește un titlu la deschidere,
//! iar `NOCTURA_PLAY_SECONDS` iese din player după câteva secunde, ca redarea să
//! poată fi verificată fără click-uri, când ecranul nu poate fi privit.
//! `NOCTURA_PLAY_URL` redă alt fișier în locul torrentului titlului.

use std::time::Duration;

use gpui::{Context, Window};

use crate::archive_picks::{archive_item, item};
use crate::catalog::Item;
use crate::noctura::Noctura;

impl Noctura {
    /// `NOCTURA_PLAY=Sintel` pornește titlul chiar la deschidere, ca redarea să poată fi
    /// verificată fără click-uri (ca `NOCTURA_WINDOW` pentru mărimea ferestrei). Numele
    /// sau identificatorul se caută întâi printre titlurile alese (`archive_picks.rs`),
    /// ca să meargă și cele care nu stau în niciun rând, apoi în „Continuă vizionarea”.
    pub fn play_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("NOCTURA_PLAY").unwrap_or_default();
        let found = match archive_item(&wanted) {
            Some(known) => Some(item(known.id, known.name)),
            None => self.started_item(&wanted),
        };
        if let Some(item) = found {
            self.play(item, window, cx);
            self.leave_after_env(window, cx);
        }
    }

    /// `NOCTURA_PLAY_URL=/cale/clip.mkv`, lângă `NOCTURA_PLAY`: playerul redă fișierul
    /// (sau linkul) acesta în locul torrentului titlului, de exemplu un clip HDR de
    /// probă, pe care Internet Archive nu-l are (`player_hdr.rs`). `false` dacă
    /// variabila lipsește.
    pub fn play_url_from_env(&self) -> bool {
        let Ok(url) = std::env::var("NOCTURA_PLAY_URL") else {
            return false;
        };
        let Some(player) = &self.player else {
            return false;
        };
        let Some(video) = &player.video else {
            return false;
        };
        eprintln!("noctura: NOCTURA_PLAY_URL, redau {url}");
        video.load(&url, 0.);
        true
    }

    /// `NOCTURA_PLAY_SECONDS=20`, lângă `NOCTURA_PLAY`, iese din player după 20 de
    /// secunde, ca pauza torrentului și curățenia de după film să poată fi
    /// verificate în jurnal fără click-uri. Doar pentru dezvoltare.
    pub fn leave_after_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("NOCTURA_PLAY_SECONDS").unwrap_or_default();
        let Ok(seconds) = wanted.parse::<u64>() else {
            return;
        };
        cx.spawn_in(window, async move |noctura, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(seconds))
                .await;
            let _ = noctura.update_in(cx, |noctura, window, cx| {
                eprintln!("noctura: NOCTURA_PLAY_SECONDS, ies din player");
                noctura.leave_player(window, cx);
            });
        })
        .detach();
    }

    /// Un titlu început, din „Continuă vizionarea”, ca `NOCTURA_PLAY` să-l pornească
    /// exact ca un click pe cardul lui.
    pub fn started_item(&self, name: &str) -> Option<Item> {
        for shelf in &self.shelves {
            for card in &shelf.cards {
                if card.watched.is_some() && card.item.name.as_ref() == name {
                    eprintln!(
                        "noctura: NOCTURA_PLAY din „Continuă vizionarea”: {:?}",
                        card.item.art
                    );
                    return Some(card.item.clone());
                }
            }
        }
        None
    }
}
