//! Cere din timp bucățile pe care mpv le citește înainte de primul cadru. Primul e
//! sfârșitul fișierului: unele MP4-uri își țin acolo indexul (`moov`), iar un MKV
//! lista de salturi, citită la reluare. Al doilea, la reluare, e locul de unde
//! continuă filmul; la o cursă îl cer toți candidații (`race.rs`). librqbit cere o
//! bucată abia când o citește cineva, iar atunci ajunge des la un peer lent: la
//! Sintel, indexul de 600 KB de la final venea în 4–6 secunde, deși restul filmului
//! curgea cu 8–15 MiB/s. Cerute devreme, în paralel cu începutul, bucățile sunt gata
//! sau aproape gata când le cere mpv.

use std::io::SeekFrom;
use std::sync::Arc;
use std::time::Duration;

use librqbit::ManagedTorrent;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use crate::add::Opened;
use crate::engine::Engine;
use crate::shared::Shared;
use crate::warming::claim;

/// Cât din coada fișierului cerem: indexul unui MP4 de 15 minute are 600 KB, iar
/// lista de salturi a unui MKV de două ore are de obicei sub 1 MB.
pub const TAIL: u64 = 2 * 1024 * 1024;
/// Cât cerem în jurul locului de reluare, cel puțin (`resume_window`).
const AROUND: u64 = 8 * 1024 * 1024;
/// O citire care nu se termină (torrentul a pierdut cursa și e pe pauză) se
/// oprește singură, ca streamul ei să nu rămână deschis.
const GIVE_UP: Duration = Duration::from_secs(30);

impl Engine {
    /// La reluare: cere bucata din jurul locului `share` (0–1) din film. Dacă
    /// a cerut-o deja cursa (`race.rs`), nu o mai cerem o dată.
    pub fn warm_at(&self, opened: &Opened, share: f64) {
        let Some(torrent) = self.shared.find(&opened.info_hash) else {
            return;
        };
        let read = warm_resume(
            self.shared.clone(),
            torrent,
            opened.file_index,
            opened.len,
            share,
        );
        self.runtime.spawn(read);
    }
}

/// Bucata din jurul locului de reluare `share` (0–1) dintr-un fișier de `len`
/// octeți: de unde începe și câți octeți are. Fișierul are cam același bitrate
/// peste tot, deci poziția în octeți e cam aceeași parte; locul e doar ghicit din
/// durată, deci luăm o bucată în jurul lui, nu doar de la el.
pub(crate) fn resume_window(len: u64, share: f64) -> (u64, u64) {
    let around = (len / 200).max(AROUND);
    let middle = (len as f64 * share.clamp(0., 1.)) as u64;
    let from = middle.saturating_sub(around / 2).min(len);
    (from, around.min(len - from))
}

/// Cere bucata de reluare, dacă n-o cere deja altcineva (`warming.rs`).
pub(crate) async fn warm_resume(
    shared: Shared,
    torrent: Arc<ManagedTorrent>,
    file_index: usize,
    len: u64,
    share: f64,
) {
    let (from, bytes) = resume_window(len, share);
    let info_hash = torrent.info_hash().as_string();
    let Some(claim) = claim(&shared.warming, &info_hash, file_index, from) else {
        return;
    };
    warm(torrent, file_index, from, bytes).await;
    drop(claim);
}

/// Citește `bytes` octeți de la `from` și îi aruncă: doar citirea contează, pentru
/// că librqbit aduce întâi bucățile de lângă un stream deschis.
pub(crate) async fn warm(torrent: Arc<ManagedTorrent>, file_index: usize, from: u64, bytes: u64) {
    let read = async {
        let mut film = torrent.stream(file_index).await?;
        film.seek(SeekFrom::Start(from)).await?;
        tokio::io::copy(&mut film.take(bytes), &mut tokio::io::sink()).await?;
        anyhow::Ok(())
    };
    if let Ok(Err(error)) = tokio::time::timeout(GIVE_UP, read).await {
        eprintln!("noctura-torrent: n-am putut cere din timp o parte din film: {error:#}");
    }
}
