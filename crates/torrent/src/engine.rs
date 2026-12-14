//! Motorul: sesiunea librqbit și serverul local, pe un runtime tokio propriu, cu
//! firele lui de fundal, pentru că GPUI nu folosește tokio. Aplicația vede doar
//! funcții obișnuite, fără `async`; ce durează (rețeaua) vine înapoi pe un canal.
//! Ce se întâmplă după film (pauză, seed, curățenia cache-ului) e în `engine_cache.rs`,
//! iar VPN-ul, proxy-ul și kill switch-ul în `engine_net.rs`.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use futures::channel::oneshot;
use librqbit::Session;
use tokio::runtime::Runtime;

use crate::add::{Opened, Pick, open};
use crate::cache_pick::Policy;
use crate::engine_net::first_guard;
use crate::network::{Network, session_options};
use crate::pieces;
use crate::seed::release;
use crate::server;
use crate::shared::Shared;
use crate::stats::{Stats, read};
use crate::uses::Uses;
use crate::webseed::WebSeeds;

/// Când aplicația se închide, `Engine` dispare cu runtime-ul lui, deci și cu
/// torentele, seed-ul și serverul: nu rămâne niciun proces în fundal.
pub struct Engine {
    pub(crate) runtime: Runtime,
    pub(crate) shared: Shared,
}

/// Unde se descarcă filmele: `Noctura/cache` în folderul de date al aplicației
/// (pe macOS, ~/Library/Application Support/Noctura/cache).
pub fn cache_folder() -> PathBuf {
    let data = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    data.join("Noctura").join("cache")
}

impl Engine {
    /// Pornește sesiunea și serverul, pe drumul din `network`. Nu iese în rețea (fără
    /// DHT și fără port deschis), deci durează câteva milisecunde și se poate chema de
    /// pe firul ferestrei. Cu VPN, dacă interfața lipsește, dă eroarea `Unprotected`.
    pub fn start(folder: PathBuf, network: &Network) -> anyhow::Result<Engine> {
        let guard = first_guard(network)?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .thread_name("noctura-torrent")
            .enable_all()
            .build()?;
        std::fs::create_dir_all(&folder)?;
        let mut options = session_options(network);
        options.bitv_folder = Some(pieces::folder(&folder));
        let session = runtime.block_on(Session::new_with_opts(folder.clone(), options))?;
        let webseeds = WebSeeds::default();
        let serve = server::start(session.clone(), webseeds.clone(), network, guard.clone());
        let port = runtime.block_on(serve)?;
        let shared = Shared {
            session,
            webseeds,
            uses: Arc::new(Mutex::new(Uses::default())),
            policy: Arc::new(Mutex::new(Policy::default())),
            folder,
            port,
            guard,
            starting: Default::default(),
            warming: Default::default(),
        };
        let engine = Engine { runtime, shared };
        engine.watch(network);
        Ok(engine)
    }

    /// Pornește torrentul de la `source` (link `.torrent` sau magnet) și alege filmul
    /// din el după `pick` (cel mai mare video, un index sau un episod). Răspunsul
    /// vine pe canal după ce torrentul e pregătit, de obicei în câteva secunde;
    /// primele bucăți se descarcă abia când playerul începe să citească. Fiecare
    /// `Ok` primit cere, la ieșirea din player, un `release`.
    pub fn open(&self, source: &str, pick: Pick) -> oneshot::Receiver<anyhow::Result<Opened>> {
        let (answer, receiver) = oneshot::channel();
        let shared = self.shared.clone();
        let source = source.to_string();
        // Procentul de pornire (`starting.rs`) nu rămâne de la cursa filmului de dinainte.
        shared.starting.store(0, Ordering::Relaxed);
        self.runtime.spawn(async move {
            let opened = open(&shared, &source, &pick).await;
            // Dacă aplicația nu mai ascultă, nimeni n-ar chema `release` și filmul
            // s-ar descărca mai departe degeaba; îl eliberăm noi.
            if let Err(Ok(opened)) = answer.send(opened) {
                release(shared, opened.info_hash).await;
            }
        });
        receiver
    }

    /// Cifrele pentru panoul de detalii; `None` dacă torrentul nu (mai) e în sesiune.
    pub fn stats(&self, info_hash: &str, file_index: usize) -> Option<Stats> {
        let torrent = self.shared.find(info_hash)?;
        Some(read(&torrent, file_index))
    }
}
