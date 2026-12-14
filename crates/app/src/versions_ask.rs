//! Cererile pentru variante, în afara ferestrei: ce id se cere (titlul sau
//! episodul) și întrebarea tuturor add-on-urilor deodată, pe runtime-ul tokio.
//! Fiecare add-on își trimite răspunsul de cum îl are (`ask_each`), ca fereastra
//! de detalii să nu aștepte după cel mai lent; lista se pune apoi la loc în ordinea
//! add-on-urilor (`merged`), ca și cum ar fi venit toate deodată. Un add-on care
//! dă eroare doar lipsește din listă.

use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use noctura_addons::{Addon, Stream};

use crate::catalog::{Details, Origin};
use crate::versions::Version;

/// Răspunsul unui add-on: al câtelea e în lista celor întrebați și ce variante a dat.
#[derive(Clone)]
pub struct Answer {
    pub index: usize,
    pub versions: Vec<Version>,
}

/// Tipul și id-ul de cerut: episodul ales la un serial, altfel titlul.
pub fn stream_target(d: &Details, episode: usize) -> Option<(String, String)> {
    if let Some(meta) = &d.meta
        && let Some(chosen) = meta.episodes.get(episode)
    {
        // Un capitol de pe archive.org pe care Cinemeta nu-l știe n-are ce cere.
        if chosen.id.is_empty() {
            return None;
        }
        let kind = meta.stremio_kind.clone().unwrap_or("series".to_string());
        return Some((kind, chosen.id.clone()));
    }
    match &d.item.origin {
        Origin::Addon { kind } => Some((kind.to_string(), d.item.id.to_string())),
        Origin::Archive => {
            let meta = d.meta.as_ref()?;
            Some((meta.stremio_kind.clone()?, meta.stremio_id.clone()?))
        }
    }
}

/// Toate variantele deodată, după ce a răspuns fiecare add-on (serialele din
/// `noctura_series_play.rs` le vor așa). Trebuie chemată pe runtime-ul tokio.
pub async fn ask_all(
    http: reqwest::Client,
    addons: Vec<Addon>,
    kind: String,
    id: String,
) -> Vec<Version> {
    let (sender, mut receiver) = unbounded();
    ask_each(http, addons, kind, id, sender);
    let mut answers = Vec::new();
    while let Some(answer) = receiver.next().await {
        answers.push(answer);
    }
    merged(&answers)
}

/// Întreabă fiecare add-on pe runtime-ul tokio (trebuie chemată pe el) și trimite
/// răspunsul de cum vine. Canalul se închide după ultimul răspuns.
pub fn ask_each(
    http: reqwest::Client,
    addons: Vec<Addon>,
    kind: String,
    id: String,
    answers: UnboundedSender<Answer>,
) {
    for (index, addon) in addons.into_iter().enumerate() {
        let (http, kind, id, answers) = (http.clone(), kind.clone(), id.clone(), answers.clone());
        tokio::spawn(async move {
            let found = addon.streams(&http, &kind, &id).await;
            let versions = versions_of(&addon.manifest.name, found);
            let _ = answers.unbounded_send(Answer { index, versions });
        });
    }
}

/// Variantele care se pot reda dintr-un răspuns; o eroare se scrie în jurnal și
/// lasă add-on-ul fără variante.
fn versions_of(addon: &str, found: anyhow::Result<Vec<Stream>>) -> Vec<Version> {
    let streams = match found {
        Ok(streams) => streams,
        Err(error) => {
            eprintln!("noctura: {addon} n-a dat variante: {error:#}");
            return Vec::new();
        }
    };
    let mut list = Vec::new();
    for stream in streams {
        if let Some(play) = stream.play() {
            list.push(Version {
                addon: addon.to_string(),
                label: stream.label(),
                play,
            });
        }
    }
    list
}

/// Variantele venite până acum, în ordinea add-on-urilor, nu a sosirii: așa lista
/// (și alegerea la scor egal) iese la fel oricare add-on ar răspunde primul.
pub fn merged(answers: &[Answer]) -> Vec<Version> {
    let mut sorted: Vec<&Answer> = answers.iter().collect();
    sorted.sort_by_key(|answer| answer.index);
    let mut list = Vec::new();
    for answer in sorted {
        list.extend(answer.versions.iter().cloned());
    }
    list
}
