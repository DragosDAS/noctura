//! Bucățile de reluare cerute deja din timp (`warm.rs`). Cursa le cere la fiecare
//! candidat cât încă se aleg sursele (`race.rs`); după ea, `Engine::warm_at` ar
//! deschide pentru câștigător încă un stream pe aceeași bucată, care ar ține un loc
//! de blocare (vezi docs/STREAMING.md) fără să aducă ceva în plus.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

/// Bucățile citite acum, după torrent, fișier și locul de început.
pub type Warming = Arc<Mutex<HashSet<String>>>;

/// Locul unei bucăți ocupat cât rulează citirea ei; se eliberează la sfârșit,
/// ca o cerere de mai târziu (de exemplu la altă pornire) să meargă din nou.
pub(crate) struct Claim {
    warming: Warming,
    key: String,
}

/// `None` dacă bucata e citită deja de altcineva.
pub(crate) fn claim(
    warming: &Warming,
    info_hash: &str,
    file_index: usize,
    from: u64,
) -> Option<Claim> {
    let key = format!("{info_hash}/{file_index}@{from}");
    let mut taken = warming
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if !taken.insert(key.clone()) {
        return None;
    }
    Some(Claim {
        warming: warming.clone(),
        key,
    })
}

impl Drop for Claim {
    fn drop(&mut self) {
        let mut taken = self
            .warming
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        taken.remove(&self.key);
    }
}
