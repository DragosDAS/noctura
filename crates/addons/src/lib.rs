//! Clientul Noctura pentru add-on-urile Stremio (PLAN.md, secțiunea 4b). Un add-on e
//! un server HTTP care răspunde cu JSON: `manifest.json` spune ce știe, iar
//! `catalog/`, `meta/`, `stream/` și `subtitles/` dau titluri, detalii, surse de
//! redare și subtitrări. Aici sunt doar structurile protocolului public și cererile;
//! nu folosim cod de la Stremio. Clientul HTTP îl dă aplicația, ca add-on-urile să
//! meargă pe același drum ca restul traficului (VPN, proxy sau direct).

mod client;
mod collection;
mod fetch;
mod link;
mod loose;
mod magnet;
mod manifest;
mod manifest_ask;
mod meta;
mod meta_trailer;
mod parse;
mod path;
mod stream;
mod subtitles;

pub use client::{Addon, install};
pub use collection::{Listed, parse_collection};
pub use link::{base_of, manifest_url};
pub use loose::Loose;
pub use magnet::magnet;
pub use manifest::{Catalog, Extra, Manifest, ManifestHints, Resource, ResourceFull};
pub use meta::{Meta, Preview, Video};
pub use meta_trailer::youtube_id;
pub use parse::{parse_catalog, parse_manifest, parse_meta, parse_streams, parse_subtitles};
pub use path::resource_url;
pub use stream::{Hints, Play, Stream};
pub use subtitles::Subtitle;
