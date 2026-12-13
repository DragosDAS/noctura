//! Regulile Noctura care nu țin de ecran, comune desktopului și telefonului.
//! Fiecare modul e o funcție pură sau aproape: aceleași date dau același
//! rezultat, fără rețea și fără fișiere, deci se testează ușor aici.

// Limbile și ce știm despre sunetul fiecăreia.
pub mod lang;
pub mod lang_audio;
pub mod lang_names;

// Alegerea automată a celei mai bune variante pentru „Redă”.
pub mod goal;
pub mod pick;
pub mod pick_audio;
pub mod pick_filter;
pub mod pick_group;
pub mod pick_hdr;
pub mod pick_picture;
pub mod pick_score;
pub mod pick_text;
pub mod pick_weight;
pub mod version;

#[cfg(test)]
mod pick_goal_tests;
#[cfg(test)]
mod pick_hdr_tests;
#[cfg(test)]
mod pick_tests;
#[cfg(test)]
mod pick_text_tests;

// Titlurile de pe Internet Archive: adresele, metadatele, fișierul video și
// capitolele serialelor de cinema. `title_meta` e forma comună a detaliilor.
pub mod archive;
pub mod archive_chapters;
pub mod archive_frames;
pub mod archive_meta;
pub mod archive_minutes;
pub mod archive_text;
pub mod archive_title;
pub mod archive_video;
pub mod title_meta;

#[cfg(test)]
mod archive_chapters_tests;
#[cfg(test)]
mod archive_title_tests;

// Gusturile unui profil și recomandările din ele: notele, profilul de gust,
// regulile, scorul, varietatea și puțin noroc. Cum se citesc și se arată
// rândurile ține de fiecare aplicație.
pub mod because;
pub mod diversify;
pub mod film;
pub mod film_keys;
pub mod jitter;
pub mod note_weight;
pub mod personal;
pub mod pool;
pub mod profile;
pub mod rank;
pub mod recommend;
pub mod recommend_luck;
pub mod recommend_rules;
pub mod rows;
pub mod taste;
pub mod taste_events;
pub mod taste_samples;
pub mod taste_signals;
pub mod thumb;

#[cfg(test)]
mod film_keys_tests;
#[cfg(test)]
mod profile_tests;
#[cfg(test)]
mod recommend_rules_tests;
#[cfg(test)]
mod taste_events_tests;

// Playerul și subtitrările: capitolele pentru „Sari peste intro”, add-on-urile
// de subtitrări care vin cu Noctura, titlurile traduse și duratele episoadelor de la TMDB.
pub mod chapters;
pub mod opensubtitles;
pub mod subsro;
pub mod tmdb;
pub mod tmdb_episodes;

#[cfg(test)]
mod chapters_tests;
#[cfg(test)]
mod tmdb_episodes_tests;
