//! Rândul „Continuă vizionarea”: titlurile începute și nevăzute până la capăt,
//! cele atinse cel mai de curând primele. Un fișier întors la 0 (`marks.rs`) nu
//! mai e început, deci nu apare. La un serial, cardul e al episodului
//! atins ultimul, deci fiecare rând spune și fișierul, cu episodul lui.

use rusqlite::{Row, params};

use crate::Library;
use crate::progress::Progress;
use crate::watch::MediaFile;

/// Un titlu de continuat, cu tot ce trebuie pentru card și pentru „Redă”.
pub struct Resume {
    pub name: String,
    pub poster: String,
    pub source: String,
    pub source_id: String,
    /// Fișierul atins ultimul: episodul, la un serial.
    pub file: MediaFile,
    pub progress: Progress,
}

impl Library {
    /// Cel mult `limit` titluri; un titlu văzut din două torente (sau un serial cu
    /// mai multe episoade începute) apare o singură dată, cu fișierul atins ultimul.
    pub fn continue_watching(&self, limit: usize) -> anyhow::Result<Vec<Resume>> {
        let mut query = self.conn.prepare(
            "SELECT t.title, COALESCE(t.poster_file, ''), t.source, COALESCE(t.source_id, ''),
                    m.infohash, m.file_index, m.file_name, m.magnet, m.season, m.episode,
                    p.position_s, m.duration_s, p.finished
             FROM watch_progress p
             JOIN media_files m ON m.id = p.media_file_id
             JOIN titles t ON t.id = m.title_id
             WHERE p.finished = 0 AND p.position_s > 0
             ORDER BY p.updated_at DESC, p.media_file_id DESC",
        )?;
        let rows = query.query_map(params![], resume_of)?;
        let mut list: Vec<Resume> = Vec::new();
        for row in rows {
            let resume = row?;
            let seen = list
                .iter()
                .any(|r| r.source == resume.source && r.source_id == resume.source_id);
            if !seen && list.len() < limit {
                list.push(resume);
            }
        }
        Ok(list)
    }
}

fn resume_of(row: &Row) -> rusqlite::Result<Resume> {
    Ok(Resume {
        name: row.get(0)?,
        poster: row.get(1)?,
        source: row.get(2)?,
        source_id: row.get(3)?,
        file: MediaFile {
            infohash: row.get(4)?,
            file_index: row.get(5)?,
            file_name: row.get(6)?,
            magnet: row.get(7)?,
            season: row.get(8)?,
            episode: row.get(9)?,
        },
        progress: Progress::from_row(row, 10)?,
    })
}
