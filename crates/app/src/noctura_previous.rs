//! „Episodul anterior” ca parte din `Noctura`: episodul dinaintea celui care
//! rulează se află o dată pe secundă, în bucla lui „Urmează” (`noctura_next.rs`),
//! și pornește pe același drum ca un click în lista de episoade din player
//! (`noctura_next_start.rs`), deci reluarea, istoricul și sursele merg la fel.

use gpui::{Context, Window};

use crate::noctura::Noctura;

impl Noctura {
    /// Din serialul ținut în `series.show`; pe acela îl încarcă `find_next`.
    pub fn find_previous(&mut self) {
        let Some(player) = &mut self.player else {
            return;
        };
        let Some(current) = &player.item.episode else {
            return;
        };
        let Some(show) = &self.series.show else {
            return;
        };
        if show.item.id != player.item.id {
            return;
        }
        player.previous = show.previous_index(current);
    }

    pub fn start_previous(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(player) = &self.player else {
            return;
        };
        let Some(index) = player.previous else {
            return;
        };
        eprintln!("noctura: pornesc episodul anterior");
        self.switch_episode(index, window, cx);
    }
}
