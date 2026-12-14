//! Fereastra de detalii a unui titlu, ca parte din `Noctura`: deschidere (cu
//! metadatele cerute de la archive.org), închidere, butoanele din ea și „Lista
//! mea”, care trebuie ținută minte și după ce fereastra se închide.

use gpui::{Context, Window};

use crate::catalog::Item;
use crate::details::DetailsState;
use crate::keep;
use crate::my_list_disk;
use crate::noctura::Noctura;
use crate::noctura_streams::asks_early;

impl Noctura {
    pub fn open_details(&mut self, item: Item, window: &mut Window, cx: &mut Context<Self>) {
        let mut state = DetailsState::new(item.clone());
        state.details.watched = self.watched(&item.id);
        state.related = self.related(&item.id);
        state.in_list = self.my_list.iter().any(|kept| kept.id == item.id);
        state.thumb = self.taste.thumb_of(&item.id);
        state.keep = self
            .kept
            .iter()
            .any(|kept| kept.as_str() == item.id.as_ref());
        self.details = Some(state);
        self.menu = None;
        eprintln!("noctura: deschid detaliile {}", item.id);
        self.fetch_meta(&item, cx);
        // Un film din add-on-uri își cere variantele odată cu detaliile, nu după ele.
        if asks_early(&item) {
            self.fetch_streams(cx);
        }
        self.note_opened(&item);
        window.focus(&self.details_focus);
        cx.notify();
    }

    pub fn close_details(&mut self, cx: &mut Context<Self>) {
        self.details = None;
        cx.notify();
    }

    /// Butonul +/✓: adaugă titlul deschis în „Lista mea” sau îl scoate. Lista se
    /// scrie pe disc imediat, ca la „Păstrează pe disc”.
    pub fn toggle_in_list(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.details.as_mut() else {
            return;
        };
        let item = state.details.item.clone();
        state.in_list = !state.in_list;
        state.list_turn += 1;
        let on = state.in_list;
        self.note_listed(&item, on);
        self.queue_list(&item, on);
        match on {
            true => self.my_list.push(item),
            false => self.my_list.retain(|kept| kept.id != item.id),
        }
        my_list_disk::save(&self.my_list);
        cx.notify();
    }

    /// Butonul „Păstrează pe disc”: curățenia cache-ului nu mai atinge titlul. Lista
    /// se scrie pe disc imediat, ca alegerea să rămână și după repornire.
    pub fn toggle_keep(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.details.as_mut() else {
            return;
        };
        // Motorul vede folderele din cache, care au numele identificatorului.
        let id = state.details.item.id.to_string();
        state.keep = !state.keep;
        state.keep_turn += 1;
        match state.keep {
            true => self.kept.push(id),
            false => self.kept.retain(|kept| *kept != id),
        }
        keep::save(&self.kept);
        cx.notify();
    }
}
