//! Alegerile utilizatorului despre rețea, stocare, seed și surse, din PLAN.md
//! (secțiunile 5–7). Le scrie configurarea de la prima pornire și le schimbă
//! ecranul Setări; de aceea stau într-un singur loc, nu în fiecare ecran. Pe disc
//! le ține `prefs_file.rs`, ca să rămână aceleași și după repornire.

use gpui::App;
use serde::{Deserialize, Serialize};

use crate::goal::Goal;
use crate::prefs_saved::Saved;
use crate::subs_pro::SubPro;
use crate::subs_style::SubStyle;
use crate::text_input::TextField;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetMode {
    /// Totul trece prin interfața VPN aleasă (implicit `wg0`).
    Vpn,
    /// Doar TCP, printr-un proxy SOCKS5; UDP e oprit complet.
    Proxy,
    /// Fără protecție: ceilalți îți văd adresa IP.
    Direct,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CacheMode {
    AfterWatch,
    Limit,
    KeepAll,
}

/// O sursă de titluri sau un add-on Stremio din „Surse și add-on-uri”.
pub struct Source {
    pub name: &'static str,
    pub kind: &'static str,
    pub about: &'static str,
    /// Culoarea pătratului cu inițiala sursei.
    pub color: u32,
    pub enabled: bool,
    /// Definiția sursei are o greșeală și nu se poate folosi; textul e eroarea ei.
    pub broken: Option<&'static str>,
    /// Linkul sau calea sursei adăugate de om; gol la sursele care vin cu Noctura.
    /// După el se salvează lista și se găsește add-on-ul instalat (`addons_disk.rs`).
    pub link: &'static str,
}

pub struct Prefs {
    pub net: NetMode,
    pub interface: TextField,
    pub proxy: TextField,
    pub kill_switch: bool,
    pub dht: bool,
    pub lsd: bool,
    pub cache: CacheMode,
    /// Limita de spațiu în GB, pentru `CacheMode::Limit`.
    pub cache_limit: u32,
    pub cache_folder: TextField,
    /// Seed după terminare: până la raport 1.0 sau 60 de minute.
    pub seed: bool,
    pub sources: Vec<Source>,
    /// Sunetul ultimului film, pentru următorul (vezi `Saved::volume`).
    pub volume: f32,
    pub muted: bool,
    /// „Umple ecranul” în player (vezi `Saved::fill`).
    pub fill: bool,
    /// Cheia subs.ro (vezi `Saved::subsro_key`); pe ecran apar doar buline.
    pub subsro_key: TextField,
    pub subs_style: SubStyle,
    /// Modul Pro al subtitrărilor (`subs_pro.rs`).
    pub subs_pro: SubPro,
    /// Limba subtitrării aleasă ultima oară (vezi `Saved::subs_lang`).
    pub subs_lang: String,
    pub quality: u32,
    /// Ce caută „Redă”: pornire ușoară sau cea mai bună imagine (`goal.rs`).
    pub goal: Goal,
    /// Serverul de acasă pornește odată cu aplicația (vezi `noctura_server.rs`).
    pub server: bool,
    /// Primește și versiunile de test (vezi `Saved::dev_updates`).
    pub dev_updates: bool,
    /// Episodul următor pornește singur (vezi `Saved::auto_next`).
    pub auto_next: bool,
    /// Intro-ul se sare singur (vezi `Saved::auto_skip_intro`).
    pub auto_skip_intro: bool,
    /// Ce e acum în `prefs.json`, ca să-l scriem din nou doar când s-a schimbat ceva.
    pub on_disk: Saved,
}

impl Prefs {
    /// Alegerile de data trecută sau, la prima pornire, cele implicite din PLAN.md.
    pub fn new(cx: &mut App) -> Self {
        let saved = crate::prefs_file::load();
        let mut sources = crate::builtin_sources::builtin_sources();
        for link in &saved.sources_added {
            crate::settings_source_add::push_source(&mut sources, link.clone());
        }
        for source in &mut sources {
            if saved.sources_off.iter().any(|name| name == source.name) {
                source.enabled = false;
            }
        }
        Prefs {
            net: saved.net,
            interface: TextField::new(cx, interface_of(&saved.interface)),
            proxy: TextField::new(cx, &saved.proxy),
            kill_switch: saved.kill_switch,
            dht: saved.dht,
            lsd: saved.lsd,
            cache: saved.cache,
            cache_limit: saved.cache_limit,
            cache_folder: TextField::new(cx, &saved.cache_folder),
            seed: saved.seed,
            sources,
            volume: saved.volume,
            muted: saved.muted,
            fill: saved.fill,
            subsro_key: TextField {
                secret: true,
                ..TextField::new(cx, &saved.subsro_key)
            },
            subs_style: saved.subs_style,
            subs_pro: saved.subs_pro.clone(),
            subs_lang: saved.subs_lang.clone(),
            quality: saved.quality,
            goal: saved.goal,
            server: saved.server,
            dev_updates: saved.dev_updates,
            auto_next: saved.auto_next,
            auto_skip_intro: saved.auto_skip_intro,
            on_disk: saved,
        }
    }
}

/// „wg0” era valoarea implicită de dinainte, dar pe macOS nu există (acolo orice VPN
/// e `utunN`); cine n-a schimbat-o trece pe găsirea automată.
fn interface_of(saved: &str) -> &str {
    match saved {
        "wg0" if cfg!(target_os = "macos") => "",
        other => other,
    }
}
