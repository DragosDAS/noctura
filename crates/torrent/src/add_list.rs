//! Lista de fișiere a unui torrent, fără să descarce nimic din el (`list_only`).
//! Pentru un link `.torrent` e o singură cerere HTTP; un magnet are nevoie de peers
//! care să trimită metadatele, așa că pe cel deschis o dată îl ținem minte
//! (`metainfo.rs`) și a doua oară lista vine pe loc, chiar fără niciun peer.

use std::sync::Arc;

use anyhow::bail;
use librqbit::{AddTorrent, AddTorrentOptions, AddTorrentResponse, ListOnlyResponse, Session};

use crate::metainfo::{self, magnet_hash};
use crate::shared::Shared;

pub(crate) async fn list_files(shared: &Shared, source: &str) -> anyhow::Result<ListOnlyResponse> {
    let hash = magnet_hash(source);
    if let Some(hash) = &hash
        && let Some(listed) = list_known(shared, hash).await
    {
        return Ok(listed);
    }
    let listed = list_from(&shared.session, AddTorrent::from_url(source), source).await?;
    if let Some(hash) = &hash
        && *hash == listed.info_hash.as_string()
    {
        metainfo::save(&shared.folder, hash, &listed.torrent_bytes);
    }
    Ok(listed)
}

/// Lista din fișierul `.torrent` păstrat, fără peers. Unul care nu se poate citi
/// sau e al altui torrent se șterge, iar lista se cere din nou de la peers.
async fn list_known(shared: &Shared, hash: &str) -> Option<ListOnlyResponse> {
    let bytes = metainfo::known(&shared.session, &shared.folder, hash)?;
    let torrent = AddTorrent::from_bytes(bytes);
    match list_from(&shared.session, torrent, hash).await {
        Ok(listed) if listed.info_hash.as_string() == hash => {
            // Venită din sesiune, poate încă nu e pe disc; după repornire ar lipsi.
            metainfo::save(&shared.folder, hash, &listed.torrent_bytes);
            eprintln!("noctura-torrent: lista de fișiere {hash} e păstrată, fără peers");
            Some(listed)
        }
        _ => {
            let _ = std::fs::remove_file(metainfo::path(&shared.folder, hash));
            None
        }
    }
}

async fn list_from(
    session: &Arc<Session>,
    torrent: AddTorrent<'_>,
    source: &str,
) -> anyhow::Result<ListOnlyResponse> {
    let only_list = AddTorrentOptions {
        list_only: true,
        ..Default::default()
    };
    match session.add_torrent(torrent, Some(only_list)).await? {
        AddTorrentResponse::ListOnly(listed) => Ok(listed),
        _ => bail!("librqbit nu a dat lista de fișiere pentru {source}"),
    }
}
