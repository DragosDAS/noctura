//! „Șterge istoricul” din Setări: „Continuă vizionarea”, semnele „Văzut” și barele
//! de progres ale profilului se golesc.
//!
//! Nimic nu se șterge din tabel: un rând șters s-ar întoarce de pe celelalte
//! dispozitive la următoarea sincronizare, fiindcă acolo poziția veche încă există
//! și câștigă cea mai nouă (`synced.rs`). Așa că fiecare fișier pornit se pune
//! înapoi la 0 și nevăzut, cu ora de acum, și pleacă la celelalte ca orice
//! schimbare. Un fișier la 0 și nevăzut înseamnă „nepornit” (`STARTED`).

use rusqlite::params;

use crate::Library;
use crate::progress::NOW;
use crate::started::STARTED;

impl Library {
    /// Toate fișierele pornite se întorc la început, nevăzute. Întoarce id-urile
    /// schimbate, ca aplicația să le trimită și celorlalte dispozitive.
    pub fn clear_history(&self) -> anyhow::Result<Vec<i64>> {
        let sql = format!("SELECT p.media_file_id FROM watch_progress p WHERE {STARTED}");
        let mut ids = Vec::new();
        let mut query = self.conn.prepare(&sql)?;
        for row in query.query_map(params![], |row| row.get(0))? {
            ids.push(row?);
        }
        // Toate odată sau deloc, ca istoricul să nu rămână pe jumătate golit.
        let reset = format!(
            "UPDATE watch_progress SET position_s = 0, finished = 0, updated_at = {NOW}
             WHERE media_file_id = ?1"
        );
        let tx = self.conn.unchecked_transaction()?;
        for id in &ids {
            tx.execute(&reset, params![id])?;
        }
        tx.commit()?;
        Ok(ids)
    }
}
