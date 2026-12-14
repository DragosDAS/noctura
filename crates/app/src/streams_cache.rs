//! Variantele aduse deja de la add-on-uri, ținute în memorie pe titlu (sau episod).
//! „Redă” cu o listă de aici pornește cursa fără să mai întrebe add-on-urile, iar
//! fereastra de detalii o arată pe loc. Lista de torente a unui titlu se schimbă
//! încet (se schimbă mai ales numărul de surse, iar cursa oricum măsoară viteza
//! adevărată), deci o listă de până la `KEEP` e încă bună de pornit. Una mai veche
//! de `REFRESH` se arată totuși pe loc, dar se cere din nou pe fundal. Tot aici
//! stau și cererile încă pe drum (`streams_on_way.rs`), ca să nu plece de două ori.

use std::time::{Duration, Instant};

use noctura_addons::Addon;

use crate::streams_on_way::OnTheWay;
use crate::versions::Version;

/// Cât rămâne bună de pornit o listă: o jumătate de oră, cât să prindă un film
/// ales după o plimbare prin rânduri, fără ca torentele moarte să se adune.
pub const KEEP: Duration = Duration::from_secs(30 * 60);
/// Mai tânără de atât, lista nu se mai cere deloc: deschis, închis și redeschis
/// sau hover și apoi click pe același card nu mai ajung la add-on-uri.
pub const REFRESH: Duration = Duration::from_secs(5 * 60);
/// Câte titluri ținem; o listă poate avea sute de rânduri.
const MAX: usize = 40;

struct Entry {
    key: String,
    at: Instant,
    list: Vec<Version>,
}

#[derive(Default)]
pub struct StreamCache {
    entries: Vec<Entry>,
    pub on_the_way: OnTheWay,
}

impl StreamCache {
    /// Lista ținută minte și cât de veche e; nimic dacă a trecut de `KEEP`.
    pub fn get(&self, key: &str, now: Instant) -> Option<(Vec<Version>, Duration)> {
        for entry in &self.entries {
            let age = now.saturating_duration_since(entry.at);
            if entry.key == key && age < KEEP {
                return Some((entry.list.clone(), age));
            }
        }
        None
    }

    /// Adevărat dacă lista e destul de nouă cât să nu mai fie cerută deloc.
    pub fn fresh(&self, key: &str, now: Instant) -> bool {
        for entry in &self.entries {
            if entry.key == key {
                return now.saturating_duration_since(entry.at) < REFRESH;
            }
        }
        false
    }

    /// O listă goală nu intră: înseamnă de obicei că add-on-urile n-au răspuns, iar
    /// atunci data viitoare trebuie întrebate din nou.
    pub fn put(&mut self, key: String, list: Vec<Version>, now: Instant) {
        if list.is_empty() {
            return;
        }
        self.entries
            .retain(|entry| entry.key != key && now.saturating_duration_since(entry.at) < KEEP);
        if self.entries.len() >= MAX {
            self.entries.remove(0);
        }
        self.entries.push(Entry { key, at: now, list });
    }
}

/// Cheia unei liste: id-ul cerut și add-on-urile întrebate, ca un add-on pornit sau
/// oprit între timp să ceară o listă nouă, nu s-o ia pe cea veche.
pub fn cache_key(id: &str, askers: &[Addon]) -> String {
    let mut key = id.to_string();
    for addon in askers {
        key.push('|');
        key.push_str(&addon.link);
    }
    key
}
