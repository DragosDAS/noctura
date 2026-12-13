//! Butoanele rotunde de pe un card, la hover: ▶ pornește titlul, ca „Redă” din
//! imaginea mare, iar + îl pune în „Lista mea” (meniul de la clic dreapta îl poate
//! și scoate). Click în rest pe card deschide detaliile (`card.rs`); fără butoane
//! adevărate, și ▶ deschidea doar detaliile.

use gpui::{Context, Window};

use crate::catalog::Item;
use crate::my_list_disk;
use crate::noctura::Noctura;

impl Noctura {
    /// Un titlu început continuă de unde ai rămas; altfel pornește ca din imaginea
    /// mare (un film își caută cea mai bună variantă, un serial primul episod).
    pub fn play_card(
        &mut self,
        item: Item,
        started: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match started {
            true => self.play(item, window, cx),
            false => self.play_hero(item, window, cx),
        }
    }

    /// Doar adaugă: cardul arată mereu +, deci un al doilea click nu-l scoate.
    pub fn list_card(&mut self, item: Item, cx: &mut Context<Self>) {
        if self.my_list.iter().any(|kept| kept.id == item.id) {
            return;
        }
        self.note_listed(&item, true);
        self.queue_list(&item, true);
        self.my_list.push(item);
        my_list_disk::save(&self.my_list);
        cx.notify();
    }

    /// „Scoate din Lista mea”, din meniul de la clic dreapta pe card.
    pub fn unlist_card(&mut self, item: Item, cx: &mut Context<Self>) {
        self.note_listed(&item, false);
        self.queue_list(&item, false);
        self.my_list.retain(|kept| kept.id != item.id);
        my_list_disk::save(&self.my_list);
        cx.notify();
    }
}
