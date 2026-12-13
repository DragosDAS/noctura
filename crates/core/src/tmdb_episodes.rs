//! Durata fiecărui episod de serial, de la TMDB, după id-ul IMDb al serialului.
//! Cinemeta dă o singură durată pentru tot serialul, uneori a tuturor episoadelor
//! adunate („1014 min”), deci n-ai ști cât ține un episod înainte să-l pornești.
//! Toate sezoanele vin dintr-o singură cerere (`append_to_response`, câte 20).

use std::time::Duration;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tmdb::KEY;

/// Fereastra serialului așteaptă după TMDB, deci nu-l lăsăm să o țină mult.
const WAIT: Duration = Duration::from_secs(6);
/// Câte sezoane primește TMDB într-o cerere cu `append_to_response`.
const SEASONS_PER_ASK: usize = 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EpisodeMinutes {
    pub season: u32,
    pub number: u32,
    pub minutes: u32,
}

pub enum EpisodeAnswer {
    /// Gol dacă TMDB nu știe serialul.
    Found(Vec<EpisodeMinutes>),
    /// Cheia nu mai e primită (401): a expirat sau a fost retrasă.
    KeyRefused,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Found {
    tv_results: Vec<Show>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Show {
    id: u64,
}

/// `seasons` sunt sezoanele știute de la Cinemeta; specialele (0) nu se cer.
pub async fn episode_minutes(
    http: &reqwest::Client,
    imdb: &str,
    seasons: &[u32],
) -> Result<EpisodeAnswer> {
    let url = format!("https://api.themoviedb.org/3/find/{imdb}?external_source=imdb_id");
    let response = http.get(url).bearer_auth(KEY).timeout(WAIT).send().await?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Ok(EpisodeAnswer::KeyRefused);
    }
    let found: Found = response.error_for_status()?.json().await?;
    let Some(show) = found.tv_results.first() else {
        return Ok(EpisodeAnswer::Found(Vec::new()));
    };
    let mut wanted = Vec::new();
    for season in seasons {
        if *season > 0 && !wanted.contains(season) {
            wanted.push(*season);
        }
    }
    let mut all = Vec::new();
    for group in wanted.chunks(SEASONS_PER_ASK) {
        let mut parts = Vec::new();
        for season in group {
            parts.push(format!("season/{season}"));
        }
        let url = format!(
            "https://api.themoviedb.org/3/tv/{}?append_to_response={}",
            show.id,
            parts.join(",")
        );
        let response = http.get(url).bearer_auth(KEY).timeout(WAIT).send().await?;
        let body: Value = response.error_for_status()?.json().await?;
        all.extend(read_seasons(&body, group));
    }
    Ok(EpisodeAnswer::Found(all))
}

/// Din răspunsul cu `season/N` atașate, episoadele care au o durată știută.
pub fn read_seasons(body: &Value, seasons: &[u32]) -> Vec<EpisodeMinutes> {
    let mut all = Vec::new();
    for season in seasons {
        let key = format!("season/{season}");
        let Some(episodes) = body[key.as_str()]["episodes"].as_array() else {
            continue;
        };
        for episode in episodes {
            let number = episode["episode_number"].as_u64().unwrap_or(0);
            // TMDB pune `null` sau 0 când nu știe durata.
            let minutes = episode["runtime"].as_u64().unwrap_or(0);
            if number == 0 || minutes == 0 {
                continue;
            }
            all.push(EpisodeMinutes {
                season: *season,
                number: number as u32,
                minutes: minutes as u32,
            });
        }
    }
    all
}
