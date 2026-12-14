//! Sursele web ale unui torrent (BEP 19, cheia `url-list`): servere HTTP care au
//! aceleași fișiere. Internet Archive se bazează pe ele: trackerele lui dau rar un
//! peer la care să ne putem conecta, iar librqbit 9.1 nu știe de surse web. Aici
//! doar aflăm adresa filmului; `proxy.rs` îl citește de acolo.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use librqbit_bencode::from_bytes;
use serde::Deserialize;
use url::Url;

/// Adresa web a fiecărui film deschis, după `"{infohash}/{fișier}"`. O scrie
/// `add.rs` când pornește torrentul și o citește serverul la fiecare cerere.
pub type WebSeeds = Arc<Mutex<HashMap<String, String>>>;

/// Din tot fișierul .torrent ne trebuie doar lista de adrese; restul se ignoră.
#[derive(Deserialize)]
struct Torrent {
    #[serde(rename = "url-list", default)]
    urls: Option<Urls>,
}

/// BEP 19 dă voie și la o singură adresă, scrisă direct în loc de listă.
#[derive(Deserialize)]
#[serde(untagged)]
enum Urls {
    Many(Vec<String>),
    One(String),
}

/// Adresa web a fișierului `path` (cu subfoldere, ca în torrent). `name` e numele
/// torrentului; la un torrent cu mai multe fișiere e folderul lor de pe server.
pub fn file_url(torrent_bytes: &[u8], name: &str, path: &str, single_file: bool) -> Option<String> {
    let torrent: Torrent = from_bytes(torrent_bytes).ok()?;
    let urls = match torrent.urls? {
        Urls::Many(urls) => urls,
        Urls::One(url) => vec![url],
    };
    let mut url = Url::parse(&secure_base(urls)?).ok()?;
    // BEP 19: o adresă terminată în „/” e un folder, la care se adaugă numele.
    if !url.path().ends_with('/') {
        return Some(url.to_string());
    }
    {
        let mut segments = url.path_segments_mut().ok()?;
        segments.pop_if_empty().push(name);
        if !single_file {
            for part in path.split('/') {
                segments.push(part);
            }
        }
    }
    Some(url.to_string())
}

/// Doar HTTPS: pe HTTP oricine de pe drum ar vedea și ar putea schimba filmul. O
/// adresă `http://` o cerem deci pe HTTPS, doar dacă lista n-are niciuna HTTPS:
/// Internet Archive le servește pe amândouă. Un server fără HTTPS dă o eroare, nu
/// filmul pe HTTP. Fără nicio adresă, un torrent fără peers nu dădea nimic: playerul
/// aștepta la nesfârșit (vezi `server.rs`).
fn secure_base(urls: Vec<String>) -> Option<String> {
    for url in &urls {
        if url.starts_with("https://") {
            return Some(url.clone());
        }
    }
    for url in urls {
        if let Some(rest) = url.strip_prefix("http://") {
            return Some(format!("https://{rest}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_archive_org_address() {
        let torrent = b"d8:url-listl29:https://archive.org/download/25:http://ia1.example/items/e4:infod4:name3:abcee";
        let url = file_url(torrent, "abc", "Content/Big Buck.mp4", false);
        assert_eq!(
            url.as_deref(),
            Some("https://archive.org/download/abc/Content/Big%20Buck.mp4")
        );
    }
}
