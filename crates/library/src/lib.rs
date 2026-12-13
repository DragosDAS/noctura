//! Biblioteca locală a lui Noctura (PLAN.md, secțiunea 8): ce ai văzut și unde ai
//! rămas, într-un fișier SQLite din folderul de date al aplicației. Istoricul nu
//! depinde de cache: un film șters de pe disc rămâne aici cu poziția și linkul lui,
//! ca „Redă” să-l poată porni din nou de unde ai rămas.

mod chosen;
mod episodes;
mod known;
mod marks;
mod migrate;
mod old_name;
mod progress;
mod resume;
mod retag;
mod speeds;
mod started;
mod synced;
mod watch;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_chosen;
#[cfg(test)]
mod tests_episodes;
#[cfg(test)]
mod tests_known;
#[cfg(test)]
mod tests_marks;
#[cfg(test)]
mod tests_speeds;
#[cfg(test)]
mod tests_synced;

use std::path::{Path, PathBuf};

use rusqlite::Connection;

pub use episodes::EpisodeSeen;
pub use known::Known;
pub use old_name::move_old_data;
pub use progress::Progress;
pub use resume::Resume;
pub use speeds::{KEEP_DAYS, Speed};
pub use synced::Synced;
pub use watch::{MediaFile, Title};

pub struct Library {
    conn: Connection,
}

/// Unde stă biblioteca: `Noctura/library.db` în folderul de date al aplicației
/// (pe macOS, ~/Library/Application Support/Noctura), lângă cache, dar nu în el,
/// ca golirea cache-ului să nu șteargă istoricul.
pub fn default_path() -> PathBuf {
    let data = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    data.join("Noctura").join("library.db")
}

impl Library {
    /// Deschide (sau creează) biblioteca și o aduce la ultima versiune a tabelelor.
    pub fn open(path: &Path) -> anyhow::Result<Library> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let conn = Connection::open(path)?;
        // WAL cu `synchronous=NORMAL`: o scriere de un rând nu mai așteaptă discul,
        // deci poziția se poate salva de pe firul ferestrei fără să se simtă.
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        conn.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
        migrate::migrate(&conn)?;
        Ok(Library { conn })
    }

    /// O bibliotecă doar în memorie, pentru teste.
    pub fn open_in_memory() -> anyhow::Result<Library> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        migrate::migrate(&conn)?;
        Ok(Library { conn })
    }
}
