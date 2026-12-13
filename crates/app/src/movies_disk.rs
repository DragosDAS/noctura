//! Fișierele ecranului Filme: genurile din `indexers/movies/genres.json` și ultimele
//! titluri găsite, în `movies.json` din datele aplicației, ca la `home_disk.rs`.
//! Cu ele ecranul apare plin imediat, și fără internet; căutările doar îl împrospătează.
//! Se citesc și se scriu doar pe runtime-ul din `web.rs`, niciodată pe firul ferestrei.

use std::collections::HashMap;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::disk_json::{read_json, write_json};
use crate::home_rows::RowItem;
use crate::movie_genres::{GenresFile, parse_genres};
use crate::web::{data_path, indexers_folder};

const SAVED_FILE: &str = "movies.json";

/// Ce a găsit ecranul Filme data trecută.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MoviesSaved {
    /// Titlurile de pe archive.org ale fiecărui gen, după `id`-ul genului.
    pub archive: HashMap<String, Vec<RowItem>>,
    /// Filmele din cataloagele add-on-urilor instalate.
    pub addons: Vec<AddonMovie>,
}

/// Un film dintr-un catalog de add-on, cu genurile lui deja traduse în ale noastre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddonMovie {
    pub id: String,
    pub title: String,
    pub year: Option<u32>,
    pub poster: Option<String>,
    /// `id`-urile genurilor din `genres.json`; goală, filmul apare doar la „Toate”.
    pub genres: Vec<String>,
    /// Nota IMDb, când catalogul o dă; cache-urile vechi n-o au.
    #[serde(default)]
    pub rating: Option<f32>,
    /// Durata, pentru card; cache-urile vechi n-o au.
    #[serde(default)]
    pub minutes: Option<u32>,
}

/// Genurile și ce s-a găsit data trecută. Un cache lipsă sau stricat e doar gol.
pub fn read_movies() -> (Result<GenresFile>, MoviesSaved) {
    let path = indexers_folder().join("movies").join("genres.json");
    let genres = match std::fs::read_to_string(&path) {
        Ok(text) => parse_genres(&text),
        Err(error) => Err(anyhow::anyhow!("nu pot citi {}: {error}", path.display())),
    };
    let saved = read_json(&data_path(SAVED_FILE)).unwrap_or_default();
    (genres, saved)
}

/// O eroare înseamnă doar că pornirea următoare caută din nou.
pub fn save_movies(saved: &MoviesSaved) {
    if let Err(error) = write_json(&data_path(SAVED_FILE), saved) {
        eprintln!("noctura: nu pot salva filmele: {error:#}");
    }
}
