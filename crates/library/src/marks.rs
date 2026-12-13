//! Ce schimbă omul de mână în istoric, din meniul de la clic dreapta pe un card:
//! scoate un titlu din „Continuă vizionarea” sau îl marchează ca văzut ori nevăzut.
//!
//! Nimic nu se șterge: un rând șters s-ar întoarce de pe celelalte dispozitive la
//! următoarea sincronizare, fiindcă acolo poziția veche încă există și noi n-am
//! mai avea una mai nouă (`synced.rs`, câștigă cea mai nouă). Așa că poziția se
//! pune înapoi la 0, cu ora de acum, și pleacă la celelalte ca orice schimbare.
//! Un fișier la 0 și nevăzut înseamnă „nepornit” (`STARTED`), deci titlul iese din
//! rând fără să se piardă episoadele văzute până la capăt.

use rusqlite::params;

use crate::Library;
use crate::progress::NOW;

impl Library {
    /// Fișierele începute și nevăzute ale titlului se întorc la început, ca titlul
    /// să iasă din „Continuă vizionarea”; cele văzute rămân văzute. Întoarce
    /// id-urile schimbate, pentru sincronizare.
    pub fn clear_resume(&self, source: &str, source_id: &str) -> anyhow::Result<Vec<i64>> {
        let ids = self.files_of(source, source_id, "p.finished = 0 AND p.position_s > 0")?;
        let sql = format!(
            "UPDATE watch_progress SET position_s = 0, updated_at = {NOW} WHERE media_file_id = ?1"
        );
        self.update_each(&ids, &sql)?;
        Ok(ids)
    }

    /// „Marchează ca văzut” sau „ca nevăzut”: toate fișierele pornite ale titlului.
    /// Nevăzut înseamnă și de la început, ca titlul să nu apară în „Continuă”.
    pub fn mark_seen(&self, source: &str, source_id: &str, seen: bool) -> anyhow::Result<Vec<i64>> {
        let ids = self.files_of(source, source_id, "1 = 1")?;
        let sql = match seen {
            true => format!(
                "UPDATE watch_progress SET finished = 1, updated_at = {NOW} WHERE media_file_id = ?1"
            ),
            false => format!(
                "UPDATE watch_progress SET finished = 0, position_s = 0, updated_at = {NOW}
                 WHERE media_file_id = ?1"
            ),
        };
        self.update_each(&ids, &sql)?;
        Ok(ids)
    }

    /// Fișierele titlului care au o poziție salvată și trec de `filter`.
    fn files_of(&self, source: &str, source_id: &str, filter: &str) -> anyhow::Result<Vec<i64>> {
        let sql = format!(
            "SELECT m.id FROM watch_progress p
             JOIN media_files m ON m.id = p.media_file_id
             JOIN titles t ON t.id = m.title_id
             WHERE t.source = ?1 AND t.source_id = ?2 AND {filter}"
        );
        let mut query = self.conn.prepare(&sql)?;
        let mut ids = Vec::new();
        for row in query.query_map(params![source, source_id], |row| row.get(0))? {
            ids.push(row?);
        }
        Ok(ids)
    }

    /// Toate odată sau deloc, ca un titlu să nu rămână pe jumătate marcat.
    fn update_each(&self, ids: &[i64], sql: &str) -> anyhow::Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        for id in ids {
            tx.execute(sql, params![id])?;
        }
        tx.commit()?;
        Ok(())
    }
}
