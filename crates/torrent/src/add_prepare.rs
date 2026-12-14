//! Pregătește filmul ales dintr-un torrent: îl adaugă cerând doar fișierul lui,
//! verifică ce e deja pe disc și dacă restul încape, apoi pornește descărcarea.
//! Stă separat de `add.rs`, care doar citește lista de fișiere și alege filmul.

use std::sync::Arc;

use librqbit::{AddTorrent, ListOnlyResponse, ManagedTorrent};

use crate::add::Opened;
use crate::add_only::add_only;
use crate::cache_scan::touch;
use crate::files::TorrentFile;
use crate::guard::Unprotected;
use crate::shared::Shared;
use crate::space::check_room;
use crate::warm::{TAIL, warm};
use crate::webseed::file_url;
use crate::webseed_magnet::magnet_url;

pub(crate) async fn prepare(
    shared: &Shared,
    listed: ListOnlyResponse,
    film: &TorrentFile,
    source: &str,
) -> anyhow::Result<Opened> {
    let webseed = web_address(&listed, film, source);
    let torrent = AddTorrent::from_bytes(listed.torrent_bytes);
    let torrent = add_only(&shared.session, torrent, film.index, listed.seen_peers).await?;
    // Până la capăt, librqbit verifică ce există deja pe disc din descărcări vechi.
    torrent.wait_until_initialized().await?;
    if let Some(name) = shared.entry_of(&torrent) {
        touch(&shared.folder.join(name));
    }
    let missing = film.len.saturating_sub(have(&torrent, film.index));
    check_room(&shared.folder, missing)?;
    // VPN-ul poate cădea cât librqbit verifica discul; atunci torrentul rămâne pe pauză.
    if shared.guard.blocked() {
        return Err(Unprotected.into());
    }
    unpause(shared, &torrent).await?;
    if missing > 0 {
        let tail = film.len.saturating_sub(TAIL);
        tokio::spawn(warm(torrent.clone(), film.index, tail, TAIL));
    }
    let info_hash = torrent.info_hash().as_string();
    // Fără așteptare după peers: serverul alege la fiecare cerere (`source.rs`).
    // În jurnal, ca un film care nu pornește să arate dacă avea sursă web.
    match &webseed {
        Some(webseed) => {
            eprintln!("noctura-torrent: sursa web {webseed}");
            let key = format!("{info_hash}/{}", film.index);
            if let Ok(mut known) = shared.webseeds.lock() {
                known.insert(key, webseed.clone());
            }
        }
        None => eprintln!("noctura-torrent: {info_hash} n-are sursă web"),
    }
    Ok(Opened {
        url: format!(
            "http://127.0.0.1:{}/stream/{info_hash}/{}",
            shared.port, film.index
        ),
        info_hash,
        file_index: film.index,
        file_name: film.name.clone(),
        len: film.len,
        webseed,
    })
}

/// Pornește descărcarea, dacă torrentul e pe pauză. Două „Redă” la rând pe același
/// film așteaptă aceeași verificare a discului și ajung aici în același timp; al
/// doilea găsea torrentul pornit deja de primul și filmul cădea cu eroare.
async fn unpause(shared: &Shared, torrent: &Arc<ManagedTorrent>) -> anyhow::Result<()> {
    if !torrent.is_paused() {
        return Ok(());
    }
    match shared.session.unpause(torrent).await {
        Ok(()) => Ok(()),
        Err(_) if torrent.live().is_some() => Ok(()),
        Err(error) => Err(error),
    }
}

/// Octeții din film care sunt deja pe disc.
pub(crate) fn have(torrent: &ManagedTorrent, index: usize) -> u64 {
    match torrent.stats().file_progress.get(index) {
        Some(bytes) => *bytes,
        None => 0,
    }
}

/// Din `url-list` al fișierului `.torrent` sau, la un magnet, din parametrul `ws`.
fn web_address(listed: &ListOnlyResponse, film: &TorrentFile, source: &str) -> Option<String> {
    let name = listed.info.name()?;
    let single_file = listed.info.info().length.is_some();
    match file_url(&listed.torrent_bytes, &name, &film.name, single_file) {
        Some(url) => Some(url),
        None => magnet_url(source, single_file),
    }
}
