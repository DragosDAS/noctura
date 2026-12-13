//! Lista de episoade a sezonului ales: numărul, o imagine mică cu progresul,
//! titlul, ce s-a văzut din el și durata. Click pe un rând pornește episodul.
//! Rândurile apar pe rând, la fiecare schimbare de sezon.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb, rgba,
};

use crate::anim::fade_up_after;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::series_minutes::episode_length;
use crate::series_note::{Note, note};
use crate::series_show::Show;
use crate::series_thumb::thumbnail;
use crate::series_words::episode_name;
use crate::theme::TEXT_MUTED;

/// Gri stins, pentru numerele episoadelor și notele fără importanță.
pub const TEXT_FAINT: u32 = 0x8A93AA;
/// Linia dintre rânduri.
const LINE: u32 = 0x2A3247;

pub fn episode_list(show: &Show, season: u32, cx: &mut Context<Noctura>) -> Div {
    let mut list = div().flex().flex_col().border_t_1().border_color(rgb(LINE));
    let resume = show.resume_index();
    let mut shown = 0;
    for (index, episode) in show.episodes().iter().enumerate() {
        if episode.season != season {
            continue;
        }
        // Sezonul face parte din id, ca lista nouă să apară animată, nu brusc.
        let delay = (shown as u64 * 35).min(500);
        shown += 1;
        let row = episode_row(show, index, resume == Some(index), cx);
        list = list.child(fade_up_after(
            ("series-episode", season as usize * 1000 + index),
            delay,
            div().child(row),
        ));
    }
    list
}

fn episode_row(
    show: &Show,
    index: usize,
    resume: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let episode = &show.episodes()[index];
    let seen: Note = note(show, index);
    // Episodul de la care continui e scos în evidență.
    let bg = match resume {
        true => rgb(0x1B2234),
        false => rgba(0x00000000),
    };
    let minutes = episode_length(show.meta.as_ref(), episode);
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(episode_name(episode)),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(seen.color))
                .child(seen.text),
        );
    let play = cx.listener(move |noctura, _: &ClickEvent, window, cx| {
        noctura.play_episode(index, window, cx)
    });
    div()
        .id(("series-episode-row", index))
        .flex()
        .items_center()
        .gap(px(18.))
        .py(px(14.))
        .px(px(12.))
        .border_b_1()
        .border_color(rgb(LINE))
        .bg(bg)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(play)
        .child(
            div()
                .w(px(28.))
                .flex_none()
                .text_center()
                .text_size(px(22.))
                .text_color(rgb(TEXT_FAINT))
                .child(episode.number.to_string()),
        )
        .child(thumbnail(show, episode, seen.progress))
        .child(text)
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(minutes),
        )
}
