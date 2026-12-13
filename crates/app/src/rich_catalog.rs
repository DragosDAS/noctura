//! Cataloagele Cinemeta pe genuri dau pentru fiecare titlu mult mai mult decât
//! citește `noctura_addons::Preview`: actorii, regizorii, nota IMDb și durata. Le citim aici
//! direct din JSON, ca motorul de recomandări să aibă trăsăturile fără să ceară
//! detaliile fiecărui film în parte.

use noctura_addons::Loose;
use serde::Deserialize;

use crate::film::Film;

#[derive(Deserialize)]
struct Page {
    #[serde(default)]
    metas: Vec<RichMeta>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RichMeta {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    poster: Option<String>,
    release_info: Option<Loose>,
    genres: Option<Loose>,
    genre: Option<Loose>,
    cast: Option<Loose>,
    director: Option<Loose>,
    imdb_rating: Option<Loose>,
    runtime: Option<Loose>,
}

/// Titlurile paginii; cele fără id sau nume se sar.
pub fn parse_rich(body: &str, kind: &str) -> anyhow::Result<Vec<Film>> {
    let page: Page = serde_json::from_str(body)?;
    let mut films = Vec::new();
    for meta in page.metas {
        if meta.id.is_empty() || meta.name.is_empty() {
            continue;
        }
        let genres = meta.genres.as_ref().or(meta.genre.as_ref());
        let rating = meta.imdb_rating.as_ref().and_then(Loose::first);
        films.push(Film {
            id: meta.id,
            kind: kind.to_string(),
            title: meta.name,
            year: meta.release_info.as_ref().and_then(Loose::year),
            poster: meta.poster,
            genres: all(genres),
            cast: all(meta.cast.as_ref()),
            directors: all(meta.director.as_ref()),
            rating: rating.and_then(|text| text.parse().ok()),
            studios: Vec::new(),
            minutes: meta.runtime.as_ref().and_then(Loose::minutes),
        });
    }
    Ok(films)
}

fn all(field: Option<&Loose>) -> Vec<String> {
    match field {
        Some(field) => field.all(),
        None => Vec::new(),
    }
}
