//! Subtitrările din player: fișierele sosite de la add-on-uri (`subs_fetch.rs`)
//! așteaptă până mpv a deschis filmul, apoi devin piste. Tasta S trece prin ele
//! (oprite, prima limbă, a doua… și iar oprite); meniul de subtitrări
//! (`player_subs_menu.rs`) alege direct una, fără să le treci pe toate.

use std::time::Instant;

use crate::player::PlayerState;
use crate::subs_fetch::SubFile;
use crate::subs_state::{Track, next_shown};

impl PlayerState {
    /// Dacă filmul e deschis și au venit subtitrări, le adaugă (vezi `noctura_subs_wait.rs`)
    /// și o arată pe cea în limba dorită (`Subs::first_shown`), dacă există.
    /// Întâi intră pistele din film, o singură dată; o limbă pe care filmul o are
    /// deja nu se mai adaugă și din fișierele descărcate.
    pub fn attach_subtitles(&mut self) {
        let first_look = !self.subs.inner_read;
        if (self.subs.waiting.is_empty() && !first_look) || self.duration() <= 0. {
            return;
        }
        let Some(video) = &self.video else {
            return;
        };
        if first_look {
            self.subs.inner_read = true;
            self.subs.tracks.extend(video.inner_subtitles());
        }
        for file in std::mem::take(&mut self.subs.waiting) {
            if self.subs.has(&file.key) {
                eprintln!("noctura: filmul are deja {}, nu mai adaug una", file.label);
                continue;
            }
            if let Some(sid) = video.add_subtitle(&file.path, &file.label) {
                self.subs.tracks.push(track(file, sid));
            }
        }
        self.subs.drop_known_offers();
        self.subs.shown = self.subs.first_shown();
        eprintln!(
            "noctura: {} subtitrări în player, se vede: {}",
            self.subs.tracks.len(),
            self.subs.hud_text()
        );
        video.show_subtitle(self.subs.sid());
        video.delay_subtitles(self.subs.delay());
    }

    /// Tasta S: următoarea limbă, apoi oprite.
    pub fn cycle_subtitles(&mut self) {
        self.choose_subtitle(next_shown(self.subs.shown, self.subs.tracks.len()));
    }

    /// O limbă descărcată la cerere (`noctura_subs_more.rs`): o adaugă și o arată,
    /// pentru că omul tocmai a ales-o.
    pub fn attach_chosen(&mut self, file: SubFile) {
        let Some(video) = &self.video else {
            return;
        };
        match video.add_subtitle(&file.path, &file.label) {
            Some(sid) => {
                self.subs.tracks.push(track(file, sid));
                self.choose_subtitle(Some(self.subs.tracks.len() - 1));
            }
            None => eprintln!("noctura: mpv n-a putut citi subtitrarea {}", file.label),
        }
    }

    /// Cât se văd comenzile, subtitrarea urcă deasupra lor; altfel bara de progres
    /// și titlul treceau peste text. Doar la schimbare, nu la fiecare cadru.
    pub fn lift_subtitles(&mut self, lift: bool) {
        if lift == self.subs.lifted {
            return;
        }
        self.subs.lifted = lift;
        if let Some(video) = &self.video {
            video.lift_subtitles(lift);
        }
    }

    /// Din meniul de subtitrări: pista cu indexul dat sau, cu `None`, niciuna.
    pub fn choose_subtitle(&mut self, shown: Option<usize>) {
        self.subs.choose(shown);
        if let Some(video) = &self.video {
            video.show_subtitle(self.subs.sid());
            // Decalajul e al pistei: alt fișier vine cu alt decalaj (`subs_delay.rs`).
            video.delay_subtitles(self.subs.delay());
        }
        self.subs.hud_delay = false;
        self.subs.hud_at = Some(Instant::now());
    }
}

fn track(file: SubFile, sid: i64) -> Track {
    Track {
        label: file.label,
        key: file.key,
        sid,
        delay: 0,
    }
}
