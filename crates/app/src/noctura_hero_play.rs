//! „Redă” din imaginea mare de pe Acasă. Un titlu din add-on-uri n-are încă o
//! sursă aleasă, iar playerul ar spune doar „alege întâi o variantă”. Așa că un
//! serial se deschide și pornește singur episodul de la care continui (sau
//! primul), iar un film își caută variantele și pornește cea mai bună.
//! Variantele și episoadele sosesc mai târziu, fără fereastră la îndemână; de aceea
//! ținem fereastra (`AnyWindowHandle`) și pornim playerul în ea după ce sosesc.

use gpui::{AnyWindowHandle, Context, Window};

use crate::catalog::{Item, Origin};
use crate::noctura::Noctura;

impl Noctura {
    pub fn play_hero(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        eprintln!("noctura: click pe „Redă” pe Acasă");
        let series = matches!(&item.origin, Origin::Addon { kind } if kind.as_ref() == "series");
        let addon = matches!(item.origin, Origin::Addon { .. });
        if series {
            self.open_show(item, None, window, cx);
            self.series.start = Some(window.window_handle());
            self.start_show_soon(cx);
        } else if addon && item.stream.is_none() {
            self.open_details(item, window, cx);
            if let Some(state) = &mut self.details {
                state.play_soon = Some(window.window_handle());
            }
        } else {
            self.play(item, window, cx);
        }
    }

    /// Din `series_meta_ready`: dacă „Redă” așteaptă episoadele, le avem acum.
    pub fn start_show_soon(&mut self, cx: &mut Context<Self>) {
        let Some(show) = &self.series.show else {
            return;
        };
        if !show.loaded {
            return;
        }
        let Some(handle) = self.series.start.take() else {
            return;
        };
        let Some(index) = show.resume_index() else {
            return;
        };
        in_window(handle, cx, move |noctura, window, cx| {
            noctura.play_episode(index, window, cx)
        });
    }

    /// Din `refresh_versions` și `meta_ready`, cu „Redă” apăsat înainte să fie gata
    /// totul. Fără nicio variantă, fereastra de detalii rămâne deschisă, ca omul să
    /// vadă că nu s-a găsit nimic.
    pub fn play_details_soon(&mut self, cx: &mut Context<Self>) {
        let Some(state) = &mut self.details else {
            return;
        };
        if state.play_soon.is_none() {
            return;
        }
        // Fără nicio variantă încă, „Redă” rămâne în așteptare; dacă și căutarea
        // s-a terminat goală, n-are ce mai aștepta (detaliile spun de ce).
        if state.versions.list.is_empty() {
            if state.details.loaded && !state.versions.loading {
                state.play_soon = None;
            }
            return;
        }
        let Some(handle) = state.play_soon.take() else {
            return;
        };
        in_window(handle, cx, |noctura, window, cx| {
            noctura.play_details(window, cx)
        });
    }
}

/// Rulează `job` cu fereastra, după ce actualizarea de acum s-a terminat: în
/// mijlocul ei `Noctura` e deja împrumutat și n-ar putea fi atins din nou.
fn in_window(
    handle: AnyWindowHandle,
    cx: &mut Context<Noctura>,
    job: impl FnOnce(&mut Noctura, &mut Window, &mut Context<Noctura>) + 'static,
) {
    cx.spawn(async move |noctura, cx| {
        let _ = handle.update(cx, |_, window, cx| {
            let _ = noctura.update(cx, |noctura, cx| job(noctura, window, cx));
        });
    })
    .detach();
}
