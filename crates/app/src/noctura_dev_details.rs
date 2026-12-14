//! Cârlig doar pentru dezvoltare, ca `NOCTURA_SEARCH`: `NOCTURA_DETAILS=Nosferatu1922`
//! deschide la pornire detaliile titlului de pe archive.org cu acest identificator
//! și pune în jurnal metadatele (și potrivirea cu Cinemeta), fără film și fără click-uri;
//! cu `NOCTURA_DETAILS_PLAY=1` pornește apoi și filmul, ca „Redă” din detalii, iar
//! cu `NOCTURA_DETAILS_PLAY=now` apasă „Redă” chiar la deschidere. Un id
//! IMDb (`NOCTURA_DETAILS=tt0063350`) deschide filmul ca pe unul din add-on-uri.

use gpui::{Context, Window};

use crate::archive_picks::item;
use crate::catalog::{Art, Origin};
use crate::noctura::Noctura;
use crate::noctura_dev_open::open_and_play;

impl Noctura {
    pub fn details_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = std::env::var("NOCTURA_DETAILS").unwrap_or_default();
        if id.trim().is_empty() {
            return;
        }
        // Pentru titlurile alese, numele de pe card e cel din tabel, ca la un click.
        let mut wanted = item(&id, &id);
        if let Some(known) = crate::archive_picks::all()
            .iter()
            .find(|known| known.id == id)
        {
            wanted = item(&id, known.name);
        }
        // Un id IMDb („tt…”) e un film dintr-un add-on, ca un card din căutare.
        if id.starts_with("tt") {
            wanted.origin = Origin::Addon {
                kind: "movie".into(),
            };
            wanted.art = Art::Poster("".into());
        }
        // `NOCTURA_DETAILS_PLAY=1` apasă și „Redă”, ca subtitrările să se vadă în jurnal.
        // `=now` îl apasă chiar la deschidere, ca un click grăbit, fără să aștepte
        // detaliile și variantele: așa se măsoară cât durează până pornește filmul.
        let play = std::env::var("NOCTURA_DETAILS_PLAY").unwrap_or_default();
        cx.spawn_in(window, async move |noctura, cx| {
            if play == "now" {
                let _ = noctura.update_in(cx, |noctura, window, cx| {
                    noctura.open_details(wanted, window, cx);
                    noctura.play_details(window, cx);
                });
                return;
            }
            open_and_play(&noctura, wanted, cx, play == "1").await;
        })
        .detach();
    }
}
