//! Forma de pe disc a alegerilor din `Prefs` (`prefs.json`, lângă alegerea limbii): altfel
//! fiecare pornire ar începe cu valorile implicite și ar uita VPN-ul, cache-ul sau
//! sursele oprite. JSON, pentru că serde îl scrie și îl citește fără cod de mână,
//! iar un om îl poate deschide și înțelege.
//!
//! Citirea și scrierea fișierului sunt în `prefs_file.rs`. Un câmp lipsă (de
//! exemplu unul adăugat într-o versiune nouă) ia valoarea implicită de aici, iar
//! unul care nu mai există (`pex`, `upnp`, `encryption`) e ignorat la citire.

use serde::{Deserialize, Serialize};

use crate::cache_dir::default_text;
use crate::goal::Goal;
use crate::prefs::{CacheMode, NetMode};
use crate::subs_pro::SubPro;
use crate::subs_style::SubStyle;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub net: NetMode,
    pub interface: String,
    pub proxy: String,
    pub kill_switch: bool,
    /// DHT prin VPN. Pe disc are alt nume decât vechiul `dht`, care nu pornea nimic
    /// și era salvat oprit la toată lumea: așa noua valoare implicită ajunge la toți.
    #[serde(rename = "vpn_dht")]
    pub dht: bool,
    pub lsd: bool,
    pub cache: CacheMode,
    pub cache_limit: u32,
    pub cache_folder: String,
    pub seed: bool,
    /// Numele surselor oprite din „Surse și add-on-uri”.
    pub sources_off: Vec<String>,
    /// Linkurile surselor adăugate de mână, în ordinea în care au fost adăugate.
    pub sources_added: Vec<String>,
    /// Volumul playerului (0–1) și mutul: altfel fiecare film sau episod pornea
    /// iar la 100%, chiar dacă cel dinainte fusese dat mai încet.
    pub volume: f32,
    pub muted: bool,
    /// „Umple ecranul” în player: filmele late fără benzi negre (`player_fill.rs`).
    /// Pornit din oficiu. Cheia nouă din fișier e ca să-l primească și cine a avut
    /// 0.1.12, unde era oprit din oficiu și `"fill": false` ajunsese deja pe disc.
    #[serde(rename = "fill_screen")]
    pub fill: bool,
    /// Cheia gratuită a omului de pe subs.ro (`subsro.rs`); goală, subs.ro nu e întrebat.
    pub subsro_key: String,
    /// Cum arată subtitrările; vezi `subs_style.rs`.
    pub subs_style: SubStyle,
    /// Modul Pro al subtitrărilor: fontul, culorile, conturul (`subs_pro.rs`).
    pub subs_pro: SubPro,
    /// Limba subtitrării aleasă ultima oară în player („ro”); goală până alege omul
    /// una, iar atunci pornește limba aplicației. Vezi `wanted_key` din `subs_pick.rs`.
    pub subs_lang: String,
    /// Calitatea preferată (2160, 1080, 720, 480); 0 e „Automată” (`quality.rs`).
    pub quality: u32,
    /// Pornire ușoară sau cea mai bună imagine (`goal.rs`); lipsă la cine avea o
    /// versiune mai veche, deci pornire ușoară, ca până acum.
    pub goal: Goal,
    /// Serverul de acasă pornește odată cu aplicația (Setări → Server acasă).
    pub server: bool,
    /// Canalul de actualizări: oprit, doar versiunile stabile; pornit, și cele de
    /// test, publicate la fiecare schimbare (`update_channel.rs`).
    pub dev_updates: bool,
    /// La finalul unui episod, următorul pornește singur după numărătoare (`next_up.rs`).
    /// Pornit din oficiu, ca până acum; oprit, cardul „Urmează” așteaptă un click.
    pub auto_next: bool,
    /// Intro-ul marcat în capitole se sare singur, o dată pe episod (`player_auto_skip.rs`).
    /// Oprit din oficiu: unii vor să-l vadă, iar butonul „Sari peste intro” rămâne.
    pub auto_skip_intro: bool,
}

/// Valorile implicite din PLAN.md: VPN cu kill switch, limită de 20 GB, seed activ.
impl Default for Saved {
    fn default() -> Self {
        Saved {
            net: NetMode::Vpn,
            // Gol: Noctura găsește singur VPN-ul pornit (`vpn_auto.rs`).
            interface: String::new(),
            proxy: "socks5://127.0.0.1:1080".to_string(),
            kill_switch: true,
            dht: true,
            lsd: false,
            cache: CacheMode::Limit,
            cache_limit: 20,
            // Folderul în care motorul descărca deja, ca filmele de până acum să fie găsite.
            cache_folder: default_text(),
            seed: true,
            sources_off: Vec::new(),
            sources_added: Vec::new(),
            volume: 1.,
            muted: false,
            fill: true,
            subsro_key: String::new(),
            subs_style: SubStyle::default(),
            subs_pro: SubPro::default(),
            subs_lang: String::new(),
            quality: 0,
            goal: Goal::Streaming,
            server: false,
            dev_updates: false,
            auto_next: true,
            auto_skip_intro: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_every_choice() {
        let saved = Saved {
            net: NetMode::Proxy,
            proxy: "socks5://10.0.0.1:9050".to_string(),
            sources_off: vec!["Cinemeta".to_string()],
            volume: 0.4,
            muted: true,
            ..Saved::default()
        };
        let text = serde_json::to_string(&saved).unwrap();
        assert!(serde_json::from_str::<Saved>(&text).unwrap() == saved);
    }

    #[test]
    fn missing_fields_take_the_defaults() {
        let saved: Saved = serde_json::from_str(r#"{"net":"direct"}"#).unwrap();
        assert!(saved.net == NetMode::Direct);
        assert!(saved.kill_switch);
        assert_eq!(saved.interface, "");
        // Un prefs.json de dinainte de volum pornește filmul la 100%, cu sunet.
        assert_eq!(saved.volume, 1.);
        assert!(!saved.muted);
        // Cine avea o versiune de dinainte de aceste alegeri rămâne cum era.
        assert!(saved.auto_next);
        assert!(!saved.auto_skip_intro);
    }

    #[test]
    fn unknown_mode_is_an_error_not_a_crash() {
        assert!(serde_json::from_str::<Saved>(r#"{"net":"tor"}"#).is_err());
    }

    #[test]
    fn fill_screen_is_on_even_after_0_1_12_saved_it_off() {
        let saved: Saved = serde_json::from_str(r#"{"fill":false}"#).unwrap();
        assert!(saved.fill);
    }
}
