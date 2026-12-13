//! Titlurile dintr-un catalog (`Preview`) și detaliile unui titlu (`Meta`, din
//! `meta/{type}/{id}.json`), cu episoadele unui serial în `videos`. Câmpurile pe care
//! add-on-urile le scriu în mai multe feluri sunt `Loose` (vezi `loose.rs`).

use serde::{Deserialize, Serialize};

use crate::loose::Loose;

/// Un titlu dintr-un catalog: cât trebuie pentru un card.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preview {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub poster: Option<String>,
    pub release_info: Option<Loose>,
    /// Nu toate cataloagele le scriu; ecranul Filme filtrează după ele.
    pub genres: Option<Loose>,
    pub genre: Option<Loose>,
    /// Nota IMDb („7.2”); Cinemeta n-o dă la filmele încă neieșite.
    pub imdb_rating: Option<Loose>,
}

impl Preview {
    pub fn rating(&self) -> Option<f32> {
        self.imdb_rating.as_ref()?.first()?.parse().ok()
    }

    pub fn year(&self) -> Option<u32> {
        self.release_info.as_ref()?.year()
    }

    pub fn genre_list(&self) -> Vec<String> {
        match (&self.genres, &self.genre) {
            (Some(genres), _) => genres.all(),
            (None, Some(genre)) => genre.all(),
            (None, None) => Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Meta {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub poster: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    pub description: Option<String>,
    pub release_info: Option<Loose>,
    pub runtime: Option<Loose>,
    pub genres: Option<Loose>,
    /// Cinemeta scrie genurile și în `genre`; îl citim când lipsește `genres`.
    pub genre: Option<Loose>,
    pub cast: Option<Loose>,
    pub director: Option<Loose>,
    pub imdb_rating: Option<Loose>,
    pub videos: Vec<Video>,
    /// Trailerele; se citesc câmp cu câmp în `meta_trailer.rs`, ca o formă
    /// neașteptată să nu strice tot titlul.
    pub trailers: Option<serde_json::Value>,
    pub trailer_streams: Option<serde_json::Value>,
}

impl Meta {
    pub fn year(&self) -> Option<u32> {
        self.release_info.as_ref()?.year()
    }

    pub fn minutes(&self) -> Option<u32> {
        self.runtime.as_ref()?.minutes()
    }

    pub fn genre_list(&self) -> Vec<String> {
        match (&self.genres, &self.genre) {
            (Some(genres), _) => genres.all(),
            (None, Some(genre)) => genre.all(),
            (None, None) => Vec::new(),
        }
    }

    pub fn cast_list(&self) -> Vec<String> {
        list_of(&self.cast)
    }

    pub fn directors(&self) -> Vec<String> {
        list_of(&self.director)
    }
}

/// Un episod (sau, la un canal, un clip). Id-ul lui e cel cerut la `stream/`:
/// la seriale, `tt…:sezon:episod`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Video {
    pub id: String,
    /// Protocolul spune `title`; Cinemeta scrie `name`. Citim ce există.
    pub title: Option<String>,
    pub name: Option<String>,
    pub season: Option<Loose>,
    pub episode: Option<Loose>,
    pub released: Option<String>,
    pub thumbnail: Option<String>,
    pub overview: Option<String>,
}

impl Video {
    pub fn label(&self) -> String {
        match (&self.title, &self.name) {
            (Some(title), _) => title.clone(),
            (None, Some(name)) => name.clone(),
            (None, None) => String::new(),
        }
    }

    pub fn season_no(&self) -> Option<u32> {
        self.season.as_ref()?.number()
    }

    pub fn episode_no(&self) -> Option<u32> {
        self.episode.as_ref()?.number()
    }
}

fn list_of(field: &Option<Loose>) -> Vec<String> {
    match field {
        Some(field) => field.all(),
        None => Vec::new(),
    }
}
