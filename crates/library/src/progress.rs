//! Unde ai rămas într-un fișier: poziția din `time-pos` al playerului, salvată
//! din când în când și la închidere. Pe la 90% din durată filmul se socotește
//! văzut, ca genericul de final să nu-l țină în „Continuă vizionarea”.

use rusqlite::{OptionalExtension, Row, params};

use crate::Library;
use crate::started::STARTED;

/// De aici încolo filmul e văzut până la capăt.
const FINISHED_AT: f64 = 0.9;

/// Ora în format ISO, cu milisecunde, ca două salvări din aceeași secundă să
/// rămână în ordine.
pub(crate) const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ', 'now')";

pub struct Progress {
    pub position_s: f64,
    /// 0 dacă durata încă nu e cunoscută.
    pub duration_s: f64,
    pub finished: bool,
}

impl Progress {
    /// Cât s-a văzut, între 0 și 1, pentru barele de progres.
    pub fn fraction(&self) -> f32 {
        match self.duration_s > 0. {
            true => (self.position_s / self.duration_s).clamp(0., 1.) as f32,
            false => 0.,
        }
    }

    /// Partea comună a interogărilor: `position_s, duration_s, finished`.
    pub(crate) fn from_row(row: &Row, first: usize) -> rusqlite::Result<Progress> {
        Ok(Progress {
            position_s: row.get(first)?,
            duration_s: row.get::<_, Option<f64>>(first + 1)?.unwrap_or(0.),
            finished: row.get::<_, i64>(first + 2)? != 0,
        })
    }
}

impl Library {
    /// Salvează poziția (și durata, aflată abia după ce playerul a citit fișierul).
    pub fn save_position(
        &self,
        file_id: i64,
        position_s: f64,
        duration_s: f64,
    ) -> anyhow::Result<()> {
        let finished = duration_s > 0. && position_s >= duration_s * FINISHED_AT;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE media_files SET duration_s = ?2 WHERE id = ?1",
            params![file_id, duration_s],
        )?;
        let sql = format!(
            "INSERT INTO watch_progress (media_file_id, position_s, finished, updated_at)
             VALUES (?1, ?2, ?3, {NOW})
             ON CONFLICT (media_file_id) DO UPDATE SET position_s = excluded.position_s,
               finished = excluded.finished, updated_at = excluded.updated_at"
        );
        tx.execute(&sql, params![file_id, position_s, finished])?;
        tx.commit()?;
        Ok(())
    }

    /// Unde ai rămas în fișier; `None` dacă nu l-ai pornit niciodată.
    pub fn file_progress(&self, file_id: i64) -> anyhow::Result<Option<Progress>> {
        let found = self
            .conn
            .query_row(
                "SELECT p.position_s, m.duration_s, p.finished
                 FROM watch_progress p JOIN media_files m ON m.id = p.media_file_id
                 WHERE m.id = ?1",
                params![file_id],
                |row| Progress::from_row(row, 0),
            )
            .optional()?;
        Ok(found)
    }

    /// Unde ai rămas în titlu, oricare ar fi fișierul (torrentul) din care l-ai văzut:
    /// ultimul fișier atins. `None` dacă titlul n-a fost pornit niciodată sau a fost
    /// întors la început (`started.rs`).
    pub fn title_progress(
        &self,
        source: &str,
        source_id: &str,
    ) -> anyhow::Result<Option<Progress>> {
        let sql = format!(
            "SELECT p.position_s, m.duration_s, p.finished
             FROM watch_progress p
             JOIN media_files m ON m.id = p.media_file_id
             JOIN titles t ON t.id = m.title_id
             WHERE t.source = ?1 AND t.source_id = ?2 AND {STARTED}
             ORDER BY p.updated_at DESC, p.media_file_id DESC LIMIT 1"
        );
        let found = self
            .conn
            .query_row(&sql, params![source, source_id], |row| {
                Progress::from_row(row, 0)
            })
            .optional()?;
        Ok(found)
    }
}
