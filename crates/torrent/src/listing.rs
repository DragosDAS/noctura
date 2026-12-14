//! Lista filmelor dintr-un torrent, fără să descarce nimic din ele. O folosește
//! Noctura Server ca să împartă un pachet de sezon pe episoade: fiecare episod e
//! adus apoi separat, cu `Pick::Index`, ca un film obișnuit.

use futures::channel::oneshot;

use crate::add_list::list_files;
use crate::engine::Engine;
use crate::files::{is_video, list};
use crate::guard::Unprotected;
use crate::shared::Shared;

/// Un fișier video din torrent; `index` e cel pentru `Pick::Index`.
#[derive(Clone, Debug)]
pub struct Video {
    pub index: usize,
    pub name: String,
    pub len: u64,
}

impl Engine {
    pub fn videos(&self, source: &str) -> oneshot::Receiver<anyhow::Result<Vec<Video>>> {
        let (answer, receiver) = oneshot::channel();
        let shared = self.shared.clone();
        let source = source.to_string();
        self.runtime.spawn(async move {
            let _ = answer.send(videos(&shared, &source).await);
        });
        receiver
    }
}

async fn videos(shared: &Shared, source: &str) -> anyhow::Result<Vec<Video>> {
    // Ca la `open`: cât VPN-ul lipsește nu cerem nici măcar lista.
    if shared.guard.blocked() {
        return Err(Unprotected.into());
    }
    let listed = list_files(shared, source).await?;
    let mut videos = Vec::new();
    for file in list(&listed.info) {
        if is_video(&file.name) {
            videos.push(Video {
                index: file.index,
                name: file.name,
                len: file.len,
            });
        }
    }
    Ok(videos)
}
