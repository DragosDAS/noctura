//! Fila Confidențialitate: dacă ești protejat, cum te conectezi, kill switch-ul,
//! setările avansate (PLAN.md, secțiunea 5) și ștergerea istoricului de vizionare
//! (`settings_history.rs`). Blocul de sus spune pe înțeles
//! ce văd ceilalți, pentru că asta e întrebarea pe care și-o pune omul, cu adresa
//! IP pe care o vede chiar acum internetul (`ip_check.rs`).

use gpui::{Context, Div, FontWeight, ParentElement, Styled, Window, div, px, rgb};

use crate::anim::fade;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_advanced::advanced;
use crate::settings_connection::connection;
use crate::settings_history::history_section;
use crate::settings_parts::{AMBER, AMBER_BG, CALM_BG, CALM_TEXT};
use crate::settings_privacy_parts::{badge, check_again};
use crate::settings_privacy_words::{ip_words, status_words};
use crate::settings_switch_row::switch_row;
use crate::theme::SAFE;

pub fn privacy_tab(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let kill_switch = switch_row(
        "settings-kill-switch",
        "Oprește torentele dacă VPN-ul cade",
        "Descărcările se pun pe pauză până revine conexiunea.",
        noctura.prefs.kill_switch,
        |s, _| s.prefs.kill_switch = !s.prefs.kill_switch,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(status(noctura, cx))
        .child(connection(noctura, window, cx))
        .child(kill_switch)
        .child(advanced(noctura, cx))
        .child(history_section(cx))
}

/// „Ești protejat” doar când VPN-ul sau proxy-ul chiar merg; altfel avertismentul galben.
fn status(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let (title, seen, safe) = status_words(noctura);
    let (accent, back, text) = match safe {
        true => (SAFE, CALM_BG, CALM_TEXT),
        false => (AMBER, AMBER_BG, AMBER),
    };
    // Un mod nou se aplică abia după ce ieși din Setări (vezi `noctura_net.rs`).
    let seen = match noctura.prefs.network() == noctura.network {
        true => seen,
        false => "Modul nou se aplică după ce ieși din Setări.",
    };
    let about = format!("{} {}", tr(seen), ip_words(&noctura.settings.ip_seen));
    let words = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child(tr(title)),
        )
        .child(div().text_size(px(15.)).text_color(rgb(text)).child(about));
    div()
        .p(px(28.))
        .flex()
        .items_center()
        .gap(px(20.))
        .rounded(px(14.))
        .bg(rgb(back))
        .child(badge(accent))
        // La fiecare verificare textul clipește scurt, ca să se vadă că s-a reîmprospătat.
        .child(fade(
            ("settings-check", noctura.settings.checks),
            400,
            words,
        ))
        .child(check_again(accent, cx))
}
