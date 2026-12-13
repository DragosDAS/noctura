//! Butonul „Trailer” din fereastra de detalii și din cea a serialului, când add-on-ul
//! știe trailerul titlului (`noctura_addons::Meta::trailer`). Se deschide pe YouTube,
//! în browser: playerul nostru nu poate reda YouTube, fiindcă mpv merge cu `ytdl=no`
//! și yt-dlp nu vine cu Noctura, iar o pagină YouTube nu e un fișier video.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb, rgba,
};
use noctura_addons::youtube_id;

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::TEXT;
use crate::title_meta::Meta;

/// Adresa trailerului pe YouTube; `None` fără trailer sau cu un id care nu arată ca
/// unul de YouTube (meta poate veni și de pe disc, de la o versiune mai veche).
pub fn trailer_link(meta: Option<&Meta>) -> Option<String> {
    let id = meta?.trailer.as_deref()?;
    match youtube_id(id) {
        true => Some(format!("https://www.youtube.com/watch?v={id}")),
        false => None,
    }
}

/// Ca „Păstrează serialul pe disc”: contur alb, iconița de redare și textul.
pub fn trailer_button(
    id: &'static str,
    meta: Option<&Meta>,
    cx: &mut Context<Noctura>,
) -> Option<Stateful<Div>> {
    let link = trailer_link(meta)?;
    let open = cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&link));
    let button = div()
        .id(id)
        .h(px(48.))
        .px(px(18.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .rounded(px(8.))
        .border_2()
        .border_color(rgba(0xFFFFFFB3))
        .bg(rgba(0x252D4266))
        .text_color(rgb(TEXT))
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0x252D42CC)))
        .on_press(open)
        .child(icon("play", 18., TEXT))
        .child(tr("Trailer"));
    Some(button)
}
