//! Căutările recente ca parte din `Noctura`: o căutare care a găsit ceva se ține
//! minte (`noctura_search.rs`), iar de sub câmp (`search_recent.rs`) se poate scoate
//! una sau toate. Fiecare schimbare se scrie pe loc: fișierul are câteva rânduri.

use crate::noctura::Noctura;
use crate::recent_searches::{forget, remember};
use crate::recent_searches_disk::save;
use crate::taste::now_secs;

impl Noctura {
    pub fn remember_search(&mut self, query: &str) {
        remember(&mut self.search.recent, query, now_secs());
        save(&self.search.recent);
    }

    pub fn forget_search(&mut self, text: &str) {
        forget(&mut self.search.recent, text);
        save(&self.search.recent);
    }

    pub fn clear_searches(&mut self) {
        self.search.recent.clear();
        save(&self.search.recent);
    }
}
