//! Motorul de torrent al lui Noctura (PLAN.md, secțiunile 1, 2, 5, 6 și 7): o sesiune
//! librqbit care descarcă doar filmul ales dintr-un torrent și un server HTTP local
//! din care playerul îl citește în timp ce se descarcă, cu salt oriunde în film.
//! Când torrentul n-are peers, filmul vine din sursa lui web (BEP 19), prin același
//! server. După film, motorul pune torrentul pe pauză sau îl lasă să trimită altora
//! o vreme și ține cache-ul în limita aleasă. Totul pleacă direct, prin interfața
//! VPN (cu kill switch) sau prin proxy SOCKS5, după `Network`. Aplicația vede doar
//! `Engine`; tokio și librqbit rămân în acest crate.

mod add;
mod add_list;
mod add_only;
mod add_prepare;
mod cache_pick;
mod cache_scan;
mod clean;
mod downloads;
mod engine;
mod engine_cache;
mod engine_net;
mod episode_pick;
mod episodes;
#[cfg(test)]
mod episodes_tests;
mod files;
mod guard;
mod health;
mod http;
mod listing;
mod metainfo;
#[cfg(test)]
mod metainfo_tests;
mod network;
mod pieces;
mod proxy;
mod race;
mod race_end;
mod race_runner;
#[cfg(test)]
mod race_tests;
mod range;
mod reply;
mod seed;
mod server;
mod shared;
mod source;
mod space;
mod starting;
mod stats;
mod stop;
mod uses;
#[cfg(test)]
mod uses_tests;
mod warm;
mod watch;
mod webseed;
mod webseed_magnet;

pub use add::{Opened, Pick};
pub use cache_pick::{CacheMode, GB, Policy, real_limit};
pub use downloads::{Doing, Download};
pub use engine::{Engine, cache_folder};
pub use engine_cache::Usage;
pub use episodes::{Numbered, episode_in_name, episode_title};
pub use guard::{Protection, Unprotected};
pub use health::interface_up;
pub use http::route_http;
pub use listing::Video;
pub use network::{Network, Route};
pub use race::{Measured, RACE_TIME, Won};
pub use race_runner::BUFFER;
pub use space::{NoSpace, RESERVE};
pub use stats::Stats;
