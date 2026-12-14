//! Ce împart `Engine` și task-urile lui de pe runtime-ul tokio: sesiunea librqbit,
//! folderul de cache, alegerile utilizatorului, starea protecției și torentele în folosință. Totul e
//! în `Arc`, deci o copie costă cât câteva numărători și poate pleca într-un task.

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard};

use librqbit::api::TorrentIdOrHash;
use librqbit::dht::Id20;
use librqbit::{ManagedTorrent, Session};

use crate::cache_pick::Policy;
use crate::guard::Guard;
use crate::network::UPLOAD_LIMIT;
use crate::starting::Starting;
use crate::uses::{SharedUses, Uses};
use crate::warming::Warming;
use crate::webseed::WebSeeds;

#[derive(Clone)]
pub struct Shared {
    pub session: Arc<Session>,
    pub webseeds: WebSeeds,
    pub uses: SharedUses,
    pub policy: Arc<Mutex<Policy>>,
    pub folder: PathBuf,
    pub port: u16,
    /// Starea VPN-ului sau a proxy-ului; vezi `watch.rs`.
    pub guard: Guard,
    /// Cât a adus cursa din bufferul de pornire; vezi `starting.rs`.
    pub starting: Starting,
    /// Bucățile de reluare cerute acum din timp; vezi `warming.rs`.
    pub warming: Warming,
}

impl Shared {
    /// Un task care a căzut ținând lacătul nu strică datele de aici (sunt doar
    /// liste), deci mergem mai departe cu ele în loc să oprim tot motorul.
    pub fn uses(&self) -> MutexGuard<'_, Uses> {
        self.uses
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn policy(&self) -> Policy {
        let policy = self
            .policy
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        policy.clone()
    }

    pub fn find(&self, info_hash: &str) -> Option<Arc<ManagedTorrent>> {
        let hash = Id20::from_str(info_hash).ok()?;
        self.session.get(TorrentIdOrHash::Hash(hash))
    }

    /// Upload limitat cât rulează un film, liber cât doar trimitem altora.
    pub fn update_upload_limit(&self) {
        let limit = match self.uses().any_playing() {
            true => NonZeroU32::new(UPLOAD_LIMIT),
            false => None,
        };
        self.session.ratelimits.set_upload_bps(limit);
    }

    /// Intrarea din cache a torrentului: folderul lui sau, la un torrent cu un
    /// singur fișier (pus direct în cache), numele fișierului.
    pub fn entry_of(&self, torrent: &ManagedTorrent) -> Option<String> {
        let inside = torrent.output_folder().strip_prefix(&self.folder).ok()?;
        match inside.components().next() {
            Some(first) => Some(first.as_os_str().to_string_lossy().into_owned()),
            None => torrent.name(),
        }
    }

    /// Toate torentele din sesiune.
    pub fn torrents(&self) -> Vec<Arc<ManagedTorrent>> {
        self.session.with_torrents(|all| {
            let mut list = Vec::new();
            for (_, torrent) in all {
                list.push(torrent.clone());
            }
            list
        })
    }
}
