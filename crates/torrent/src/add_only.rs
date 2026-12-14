//! Adaugă torrentul în librqbit cu un singur fișier ales, pe pauză. Separat de
//! `add_prepare.rs`, pentru că aici e singurul loc care știe ce face librqbit
//! când același torrent e adăugat a doua oară.

use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::bail;
use librqbit::{AddTorrent, AddTorrentOptions, AddTorrentResponse, ManagedTorrent, Session};

/// Adaugă torrentul pe pauză, cu un singur fișier ales. Dacă era deja adăugat (alt
/// episod din același torrent, sau același film a doua oară), doar adăugăm fișierul
/// la cele alese; un torrent pus pe pauză la închiderea playerului rămâne așa.
/// `peers` sunt cei găsiți cât am citit lista de fișiere: fără ei, torrentul nou
/// ar aștepta din nou DHT-ul și trackerele ca să-i găsească. `trackers` sunt cele
/// din magnet: un `.torrent` păstrat (`metainfo.rs`) le are doar pe ale primului.
pub(crate) async fn add_only(
    session: &Arc<Session>,
    torrent: AddTorrent<'_>,
    index: usize,
    peers: Vec<SocketAddr>,
    trackers: Vec<String>,
) -> anyhow::Result<Arc<ManagedTorrent>> {
    let options = AddTorrentOptions {
        only_files: Some(vec![index]),
        initial_peers: Some(peers),
        trackers: Some(trackers),
        // Fișierele stau în folderul nostru de cache: le refolosim, nu le refuzăm.
        overwrite: true,
        paused: true,
        ..Default::default()
    };
    match session.add_torrent(torrent, Some(options)).await? {
        AddTorrentResponse::Added(_, torrent) => Ok(torrent),
        AddTorrentResponse::AlreadyManaged(_, torrent) => {
            let old = torrent.only_files().unwrap_or_default();
            // Același film din nou: nimic de schimbat. librqbit refuză schimbarea
            // cât încă verifică discul, iar un al doilea „Redă” cădea cu eroare.
            if old.contains(&index) {
                return Ok(torrent);
            }
            let mut chosen = HashSet::from([index]);
            chosen.extend(old);
            session.update_only_files(&torrent, &chosen).await?;
            Ok(torrent)
        }
        AddTorrentResponse::ListOnly(_) => bail!("librqbit a răspuns doar cu lista"),
    }
}
