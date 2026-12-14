//! „Urmează” ca parte din `Noctura`: o dată pe secundă, cât e deschis playerul cu
//! un episod, aflăm episodul următor din lista serialului (o cerem în fundal dacă
//! episodul a pornit din „Continuă” sau din detalii), cerem dinainte fișierul lui
//! și, la final, numărăm până îl pornim. Cardul îl desenează `player_next.rs`.

use std::time::{Duration, Instant};

use gpui::{Context, Window};

use crate::catalog::Item;
use crate::episode_ref::EpisodeRef;
use crate::next_up::COUNTDOWN;
use crate::noctura::Noctura;
use crate::series_show::Show;
use crate::series_words::episode_name;
use crate::sleep_timer::SleepChoice;

const TICK: Duration = Duration::from_secs(1);

impl Noctura {
    /// Din `play`: bucla se oprește singură la ieșirea din player (`visit` se schimbă).
    pub fn watch_next(&self, window: &mut Window, cx: &mut Context<Self>) {
        let visit = self.visit;
        cx.spawn_in(window, async move |noctura, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let open = noctura.update_in(cx, |noctura, window, cx| {
                    let open = noctura.visit == visit && noctura.player.is_some();
                    if open {
                        noctura.next_tick(window, cx);
                    }
                    open
                });
                match open {
                    Ok(true) => {}
                    _ => return,
                }
            }
        })
        .detach();
    }

    fn next_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.find_next(cx);
        self.note_finale();
        self.prefetch_next(cx);
        self.sleep_tick(cx);
        self.count_down(window, cx);
        self.show_now_playing();
    }

    /// Episodul următor, din serialul ținut în `series.show`.
    fn find_next(&mut self, cx: &mut Context<Self>) {
        let Some(player) = &self.player else {
            return;
        };
        let Some(current) = player.item.episode.clone() else {
            return;
        };
        if player.next.index.is_some() {
            return;
        }
        let item = player.item.clone();
        let same = match &self.series.show {
            Some(show) => show.item.id == item.id,
            None => false,
        };
        if !same {
            self.load_show_quietly(item, cx);
            return;
        }
        let Some(show) = &self.series.show else {
            return;
        };
        let Some(index) = show.next_index(&current) else {
            return;
        };
        let episode = &show.episodes()[index];
        let label = format!(
            "{} · {}",
            EpisodeRef::of(episode).tag(),
            episode_name(episode)
        );
        if let Some(player) = &mut self.player {
            player.next.index = Some(index);
            player.next.label = label;
        }
    }

    /// Lista episoadelor, fără să deschidă fereastra serialului (`series.open` rămâne).
    fn load_show_quietly(&mut self, mut item: Item, cx: &mut Context<Self>) {
        item.file = None;
        item.stream = None;
        item.episode = None;
        self.series.show = Some(Show::new(item.clone(), None));
        self.refresh_series_seen();
        self.fetch_meta(&item, cx);
    }

    /// La final (sau de la generic) numără `COUNTDOWN`, apoi pornește episodul.
    /// Dacă s-a dat înapoi în film, numărătoarea se oprește.
    fn count_down(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(player) = &mut self.player else {
            return;
        };
        if player.next.index.is_none() || player.next.cancelled {
            return;
        }
        // „După episodul ăsta” (`sleep_timer.rs`): filmul se oprește la final, fără card.
        if self.sleep.choice == SleepChoice::AfterEpisode {
            player.next.countdown_from = None;
            return;
        }
        // Ca pe Netflix, de la genericul de final, dacă filmul are capitole.
        if !player.at_end() && !player.in_credits() {
            player.next.countdown_from = None;
            return;
        }
        let Some(started) = player.next.countdown_from else {
            eprintln!("noctura: Urmează {}", player.next.label);
            player.next.countdown_from = Some(Instant::now());
            cx.notify();
            return;
        };
        match started.elapsed() >= COUNTDOWN {
            true => self.start_next(window, cx),
            false => cx.notify(),
        }
    }
}
