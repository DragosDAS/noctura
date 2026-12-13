//! Butonul „De la început”, lângă „Redă de la …” în fereastra de detalii și lângă
//! „Continuă: …” în cea a serialului. Apare doar când reluarea ar sări undeva
//! (`worth_starting_over`); ce face e în `noctura_start_over.rs`.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::noctura_start_over::worth_starting_over;
use crate::series_show::Show;
use crate::theme::TEXT;

/// Ce pornește butonul: filmul din detalii sau un episod al serialului deschis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Restart {
    Details,
    Episode(usize),
}

/// În fereastra serialului: episodul de la care „Continuă” ar relua, dacă e început
/// și nevăzut până la capăt; altfel „Continuă” pornește oricum de la 0.
pub fn series_start_over(show: &Show, cx: &mut Context<Noctura>) -> Option<Stateful<Div>> {
    let index = show.resume_index()?;
    let progress = show.progress_of(show.episodes().get(index)?)?;
    match worth_starting_over(progress.position_s, progress.finished) {
        true => Some(start_over_button(Restart::Episode(index), cx)),
        false => None,
    }
}

/// Ca „Păstrează serialul pe disc”: contur alb și text, sub greutatea lui „Redă”.
pub fn start_over_button(restart: Restart, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let start = cx.listener(move |noctura, _: &ClickEvent, window, cx| match restart {
        Restart::Details => noctura.play_details_from_start(window, cx),
        Restart::Episode(index) => noctura.play_episode_from_start(index, window, cx),
    });
    div()
        .id("start-over")
        .h(px(48.))
        .px(px(18.))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(8.))
        .border_2()
        .border_color(rgba(0xFFFFFFB3))
        .bg(rgba(0x252D4266))
        .text_color(rgb(TEXT))
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0x252D42CC)))
        .on_press(start)
        .child(tr("De la început"))
}
