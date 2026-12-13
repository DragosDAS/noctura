//! Un film (sau serial) cu tot ce putem ști despre el: genurile Cinemeta, actorii,
//! regizorii, anul, nota IMDb și studiourile (de la TMDB, `tmdb_studios.rs`). Vine
//! din cataloagele bogate de la Cinemeta (`rich_catalog.rs`), din filmele ecranului
//! Filme (`film_pool.rs`) sau din fereastra de detalii. E forma în care îl compară
//! motorul de recomandări.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Film {
    pub id: String,
    /// `movie` sau `series` din add-on-uri; `archive` pentru archive.org.
    pub kind: String,
    pub title: String,
    pub year: Option<u32>,
    pub poster: Option<String>,
    /// Numele Cinemeta, în engleză („Horror”, „Sci-Fi”).
    pub genres: Vec<String>,
    pub cast: Vec<String>,
    pub directors: Vec<String>,
    pub rating: Option<f32>,
    /// Companiile de producție („Marvel Studios”, „Pixar”); Cinemeta nu le dă.
    pub studios: Vec<String>,
    /// Durata în minute, de la Cinemeta; la seriale poate fi a tuturor episoadelor.
    pub minutes: Option<u32>,
}

impl Film {
    /// Completează ce lipsește cu ce știe `other` despre același titlu.
    pub fn fill(&mut self, other: &Film) {
        if self.genres.is_empty() {
            self.genres = other.genres.clone();
        }
        if self.cast.is_empty() {
            self.cast = other.cast.clone();
        }
        if self.directors.is_empty() {
            self.directors = other.directors.clone();
        }
        if self.studios.is_empty() {
            self.studios = other.studios.clone();
        }
        self.year = self.year.or(other.year);
        self.rating = self.rating.or(other.rating);
        self.minutes = self.minutes.or(other.minutes);
        if self.poster.is_none() {
            self.poster = other.poster.clone();
        }
    }
}
