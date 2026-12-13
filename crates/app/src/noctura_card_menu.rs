//! Meniul de la clic dreapta pe un card ca parte din `Noctura`: îl deschide cu
//! rândurile potrivite cardului (`card_menu.rs`), îl închide și face ce s-a ales.
//! Schimbările din istoric sunt în `noctura_marks.rs`.

use gpui::{Context, Pixels, Point, Window};

use crate::card_menu::{CardMenu, Choice, Facts, choices, is_film};
use crate::catalog::Item;
use crate::history::source_of;
use crate::noctura::Noctura;

impl Noctura {
    pub fn open_card_menu(
        &mut self,
        item: Item,
        resumable: bool,
        show: bool,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let facts = Facts {
            resumable,
            film_seen: self.film_seen(&item),
            in_list: self.my_list.iter().any(|kept| kept.id == item.id),
        };
        let focus = cx.focus_handle();
        window.focus(&focus);
        self.menu = None;
        self.card_menu = Some(CardMenu {
            item,
            at,
            choices: choices(&facts),
            focus,
            show,
        });
        cx.notify();
    }

    pub fn close_card_menu(&mut self, cx: &mut Context<Self>) {
        self.card_menu = None;
        cx.notify();
    }

    pub fn pick_card_choice(
        &mut self,
        choice: Choice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.card_menu.take() else {
            return;
        };
        let item = menu.item;
        match choice {
            Choice::Details if menu.show => self.open_show(item, None, window, cx),
            Choice::Details => self.open_details(item, window, cx),
            Choice::LeaveContinue => self.leave_continue(&item, cx),
            Choice::MarkSeen => self.mark_seen(&item, true, cx),
            Choice::MarkUnseen => self.mark_seen(&item, false, cx),
            Choice::AddToList => self.list_card(item, cx),
            Choice::RemoveFromList => self.unlist_card(item, cx),
        }
        cx.notify();
    }

    /// Văzut sau doar început, la un film din istoric; `None` altfel (`Facts`).
    fn film_seen(&self, item: &Item) -> Option<bool> {
        if !is_film(item) {
            return None;
        }
        let library = self.library.as_ref()?;
        match library.title_progress(source_of(item), &item.id) {
            Ok(Some(progress)) => Some(progress.finished),
            _ => None,
        }
    }
}
