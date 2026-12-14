//! Adaugă un torrent și pregătește filmul din el. Întâi citim doar lista de fișiere
//! (`add_list.rs`), alegem filmul, apoi adăugăm torrentul cerând doar acel fișier.
//!
//! Torrentul se adaugă pe pauză: librqbit verifică întâi ce e deja pe disc, iar noi
//! aflăm cât mai lipsește din film. Doar dacă încape (vezi `space.rs`) pornește
//! descărcarea; altfel rămâne pe pauză și playerul primește eroarea `NoSpace`.
//! Cu kill switch-ul pornit și VPN-ul căzut, eroarea e `Unprotected`.

use std::time::Instant;

use anyhow::bail;

use crate::add_list::list_files;
use crate::add_prepare::prepare;
use crate::episode_pick::pick_episode;
use crate::files::{list, pick_index, pick_video};
use crate::guard::Unprotected;
use crate::seed::release;
use crate::shared::Shared;

/// Filmul gata de redat: `url` e adresa locală pe care o deschide playerul.
pub struct Opened {
    pub url: String,
    pub info_hash: String,
    pub file_index: usize,
    pub file_name: String,
    pub len: u64,
    /// Adresa sursei web a filmului, dacă torrentul are una.
    pub webseed: Option<String>,
}

/// Care fișier din torrent se redă.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// Cel mai mare video, eventual doar dintre cele cu bucata asta în nume (`pick_video`).
    Largest(Option<String>),
    /// Fișierul cu indexul dat (`fileIdx` de la un add-on, vezi `pick_index`).
    Index(usize),
    /// Episodul dintr-un pachet de sezon, găsit după nume (`episode_pick.rs`).
    Episode { season: u32, episode: u32 },
}

/// `source` e un link `.torrent` (http/https) sau un magnet.
/// Torrentul e „în folosință” de cum îi știm infohash-ul, ca o curățenie a cache-ului
/// pornită chiar acum să nu-i șteargă folderul; după o eroare, nu mai e.
pub async fn open(shared: &Shared, source: &str, pick: &Pick) -> anyhow::Result<Opened> {
    // Kill switch: cât VPN-ul lipsește nu cerem nici măcar lista de fișiere.
    if shared.guard.blocked() {
        return Err(Unprotected.into());
    }
    let started = Instant::now();
    let listed = list_files(shared, source).await?;
    // În jurnal, ca o pornire lentă să arate dacă a așteptat lista sau bucățile.
    eprintln!(
        "noctura-torrent: lista de fișiere {} după {:.1} s",
        listed.info_hash.as_string(),
        started.elapsed().as_secs_f64()
    );
    let files = list(&listed.info);
    let picked = match pick {
        Pick::Largest(hint) => pick_video(&files, hint.as_deref()),
        Pick::Index(index) => pick_index(&files, *index),
        Pick::Episode { season, episode } => pick_episode(&files, *season, *episode),
    };
    let Some(film) = picked else {
        bail!("niciun fișier video în {source}");
    };
    let info_hash = listed.info_hash.as_string();
    shared.uses().play(&info_hash);
    shared.update_upload_limit();
    let prepared = prepare(shared, listed, film, source).await;
    if prepared.is_err() {
        release(shared.clone(), info_hash).await;
    }
    prepared
}
