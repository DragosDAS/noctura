//! Schimbările de mână din istoric, din meniul de la clic dreapta pe un card:
//! „Scoate din „Continuă vizionarea”” și „Marchează ca văzut / nevăzut”. Biblioteca
//! face schimbarea (`noctura-library`, `marks.rs`), iar aici pleacă la celelalte
//! dispozitive și se refac rândurile, ca titlul să iasă din „Continuă” pe loc.

use gpui::Context;

use crate::catalog::Item;
use crate::history::source_of;
use crate::noctura::Noctura;

impl Noctura {
    pub fn leave_continue(&mut self, item: &Item, cx: &mut Context<Self>) {
        let Some(library) = &self.library else {
            return;
        };
        match library.clear_resume(source_of(item), &item.id) {
            Ok(ids) => self.after_marks(item, &ids, cx),
            Err(error) => eprintln!(
                "noctura: nu pot scoate {} din „Continuă”: {error:#}",
                item.name
            ),
        }
    }

    pub fn mark_seen(&mut self, item: &Item, seen: bool, cx: &mut Context<Self>) {
        let Some(library) = &self.library else {
            return;
        };
        match library.mark_seen(source_of(item), &item.id, seen) {
            Ok(ids) => self.after_marks(item, &ids, cx),
            Err(error) => eprintln!("noctura: nu pot marca {} în istoric: {error:#}", item.name),
        }
    }

    fn after_marks(&mut self, item: &Item, ids: &[i64], cx: &mut Context<Self>) {
        self.queue_files(ids);
        self.refresh_shelves();
        // Din „Continuă” pot urca în rând carduri care încă n-au miniatura adusă.
        self.fetch_shelf_thumbs(cx);
        // Pagina unui rând e o copie făcută la deschidere (`row_page.rs`); din ea
        // scoatem doar cardul care spunea unde ai rămas în titlul acesta.
        if let Some(page) = &mut self.row_page {
            page.cards
                .retain(|card| card.item.id != item.id || card.watched.is_none());
            page.more
                .retain(|card| card.item.id != item.id || card.watched.is_none());
        }
    }
}
