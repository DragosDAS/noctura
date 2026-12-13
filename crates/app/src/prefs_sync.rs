//! Ține `prefs.json` la zi. Alegerile se schimbă din multe locuri (configurarea,
//! filele din Setări, câmpurile de text), așa că nu salvăm din fiecare buton: la
//! câteva secunde comparăm alegerile cu ce e pe disc și scriem doar dacă diferă,
//! plus o dată la ieșire. Așa un buton nou nu poate uita să salveze.

use std::time::Duration;

use gpui::Context;

use crate::noctura::Noctura;
use crate::prefs::Prefs;
use crate::prefs_saved::Saved;

/// Cât poate pierde, cel mult, o cădere a aplicației: ultimele două secunde.
const CHECK_EVERY: Duration = Duration::from_secs(2);

impl Prefs {
    /// Alegerile de acum, în forma de pe disc.
    pub fn saved(&self) -> Saved {
        // Sursele care vin cu Noctura sunt mereu în cod; pe disc stau doar cele adăugate.
        let mut sources_off = Vec::new();
        let mut sources_added = Vec::new();
        for source in &self.sources {
            // O definiție stricată e oprită oricum; numele ei n-are ce căuta pe disc.
            if !source.enabled && source.broken.is_none() {
                sources_off.push(source.name.to_string());
            }
            if !source.link.is_empty() {
                sources_added.push(source.link.to_string());
            }
        }
        Saved {
            net: self.net,
            interface: self.interface.text.trim().to_string(),
            proxy: self.proxy.text.trim().to_string(),
            kill_switch: self.kill_switch,
            dht: self.dht,
            lsd: self.lsd,
            cache: self.cache,
            cache_limit: self.cache_limit,
            cache_folder: self.cache_folder.text.trim().to_string(),
            seed: self.seed,
            sources_off,
            sources_added,
            volume: self.volume,
            muted: self.muted,
            fill: self.fill,
            subsro_key: self.subsro_key.text.trim().to_string(),
            subs_style: self.subs_style,
            subs_pro: self.subs_pro.clone(),
            subs_lang: self.subs_lang.clone(),
            quality: self.quality,
            goal: self.goal,
            server: self.server,
            dev_updates: self.dev_updates,
            auto_next: self.auto_next,
            auto_skip_intro: self.auto_skip_intro,
        }
    }

    pub fn save_if_changed(&mut self) {
        let now = self.saved();
        if now != self.on_disk {
            crate::prefs_file::save(&now);
            self.on_disk = now;
        }
    }
}

impl Noctura {
    /// Bucla care salvează alegerile; se oprește singură odată cu fereastra.
    pub fn keep_prefs_saved(cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                if noctura
                    .update(cx, |noctura, _| noctura.prefs.save_if_changed())
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();
    }
}
