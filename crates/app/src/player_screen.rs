//! Ecranul playerului, peste toată fereastra și fără meniul de sus: filmul, iar
//! deasupra lui comenzile, care dispar cât timp filmul rulează și mouse-ul stă,
//! împreună cu cursorul (`player_cursor.rs`).
//! Click pe film: pauză; rotița peste film: volum (`player_wheel.rs`). Tastele: Space
//! pauză, ←/→ ±10 s, ↑/↓ volum ±10%, M mut, S subtitrări, F ecran complet, Enter sare
//! peste intro, Escape înapoi; în plus (`player_keys_more.rs`) 0–9 sar la 0–90%, J/L
//! ±10 s, K pauză, „,”/„.” un cadru pe pauză, „[”/„]” viteza, A pista audio.

use gpui::{
    AnimationElement, ClickEvent, Context, Div, InteractiveElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, ParentElement, ScrollWheelEvent, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use noctura_torrent::Stats;

use crate::anim::fade;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_controls::bottom_bar;
use crate::player_cursor::cursor_hider;
use crate::player_episodes::episodes_panel;
use crate::player_fill::toggle_fill;
use crate::player_finale::finale_card;
use crate::player_flash::flash_hud;
use crate::player_hud::{subs_hud, volume_hud};
use crate::player_keys_more::more_keys;
use crate::player_next::next_card;
use crate::player_notice::notice;
use crate::player_shield::{Shield, shield};
use crate::player_skip::skip_button;
use crate::player_sources_menu::sources_panel;
use crate::player_speed::speed_panel;
use crate::player_spinner::spinner;
use crate::player_stats::stats_panel;
use crate::player_stats_link::connection;
use crate::player_subs_menu::subs_panel;
use crate::player_top::top_bar;
use crate::player_video::picture;
use crate::player_wheel::STEP;
use crate::series_show::Show;

pub fn player_screen(
    noctura: &mut Noctura,
    window: &mut Window,
    cx: &mut Context<Noctura>,
) -> AnimationElement<Div> {
    let visit = noctura.visit;
    let live = noctura.torrent_stats();
    let percent = noctura.loading_percent();
    let shield = shield(noctura);
    let link = connection(noctura);
    let show = noctura.series.show.as_ref();
    let Some(state) = noctura.player.as_mut() else {
        return fade("player-empty", 0, div());
    };
    // Estomparea comenzilor și a mesajului de volum are nevoie de cadre și când
    // filmul stă pe pauză; ne oprim după câteva secunde, ca să nu ardem bateria.
    state.stop_at_end();
    if state.needs_frames() {
        window.request_animation_frame();
    }
    state.lift_subtitles(state.controls_opacity() > 0.);

    let wake = cx.listener(|noctura, _: &MouseMoveEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.wake();
        }
        cx.notify();
    });
    // Pe un ecran tactil nu se mișcă niciun mouse: o atingere trezește comenzile.
    let tap = cx.listener(|noctura, _: &MouseDownEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.wake();
        }
        cx.notify();
    });
    let screen = div()
        .id("player")
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(rgb(0x000000))
        .track_focus(&state.focus)
        .on_key_down(cx.listener(on_key))
        .on_mouse_move(wake)
        .on_mouse_down(MouseButton::Left, tap)
        .child(video_layer(state, window, cx))
        .child(notice(state))
        .child(spinner(state, percent))
        .child(controls(state, show, live, shield, link, window, cx))
        .child(volume_hud(state))
        .child(subs_hud(state))
        .children(flash_hud(state))
        .child(skip_button(state, cx))
        .child(next_card(state, cx))
        .child(finale_card(state, cx))
        .children(cursor_hider(state));
    fade(("player-in", visit), 400, div().size_full().child(screen))
}

/// Click pe film: pauză sau pornire, ca în orice player. Comenzile de deasupra
/// au `occlude`, ca un click pe un buton să nu ajungă și aici.
fn video_layer(
    state: &mut PlayerState,
    window: &mut Window,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let click = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.toggle_play();
            player.wake();
        }
        cx.notify();
    });
    // Un rând de rotiță socotim cât o treaptă întreagă de volum (`player_wheel.rs`).
    let wheel = cx.listener(|noctura, event: &ScrollWheelEvent, _, cx| {
        if let Some(player) = &mut noctura.player {
            player.wake();
            player.wheel_volume(f32::from(event.delta.pixel_delta(px(STEP)).y));
        }
        cx.notify();
    });
    div()
        .id("player-video")
        .absolute()
        .size_full()
        .on_click(click)
        .on_scroll_wheel(wheel)
        .child(picture(state, window))
}

/// Tot ce stă peste film, cu aceeași transparență, ca să apară și să dispară împreună.
fn controls(
    state: &PlayerState,
    show: Option<&Show>,
    live: Option<Stats>,
    shield: Shield,
    link: String,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Div {
    let mut layer = div()
        .absolute()
        .size_full()
        .opacity(state.controls_opacity())
        .child(top_bar(shield, window, cx))
        .child(bottom_bar(state, window, cx));
    if state.stats {
        layer = layer.child(stats_panel(state, live, link, window));
    }
    if state.episodes {
        layer = layer.child(episodes_panel(state, show, window, cx));
    }
    if state.subs_menu {
        layer = layer.child(subs_panel(state, window, cx));
    }
    if state.sources_menu {
        layer = layer.child(sources_panel(state, window, cx));
    }
    if state.speed_menu {
        layer = layer.child(speed_panel(state, cx));
    }
    layer
}

fn on_key(
    noctura: &mut Noctura,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<Noctura>,
) {
    let Some(player) = &mut noctura.player else {
        return;
    };
    player.wake();
    match event.keystroke.key.as_str() {
        "space" => player.toggle_play(),
        "left" => player.skip(-10.),
        "right" => player.skip(10.),
        "up" => player.change_volume(0.1),
        "down" => player.change_volume(-0.1),
        "m" => {
            player.toggle_mute();
            player.show_volume_hud();
        }
        "s" => player.cycle_subtitles(),
        // Ca butonul „Sari peste intro”; în rest, Enter nu face nimic în player.
        "enter" if player.skip_intro() => {}
        "f" => window.toggle_fullscreen(),
        "z" => toggle_fill(player),
        // Din ecranul complet, Escape doar iese din el; a doua oară duce înapoi.
        "escape" if window.is_fullscreen() => window.toggle_fullscreen(),
        "escape" => noctura.leave_player(window, cx),
        // Ca pe celelalte ecrane și ca butonul B de pe gamepad: înapoi.
        "backspace" => noctura.leave_player(window, cx),
        _ if more_keys(player, &event.keystroke) => {}
        _ => return,
    }
    cx.notify();
}
