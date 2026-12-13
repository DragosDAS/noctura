//! Tragerea de bara de progres. Cât ții apăsat, bulina și linia urmăresc mouse-ul,
//! iar filmul sare abia când dai drumul. Fiecare salt într-un film din torrent cere
//! alte bucăți de la ceilalți și golește ce adunase mpv înainte, deci zeci de salturi
//! pe secundă l-ar ține în loc pe drum, nu l-ar duce mai repede unde vrei. Ora de
//! deasupra barei (`player_seek_time.rs`) arată unde ajungi, așa că sari o singură dată.

use gpui::{App, Canvas, Context, DispatchPhase, MouseButton, MouseMoveEvent, Window, canvas};

use crate::noctura::Noctura;
use crate::player_progress::bar_fraction;

/// Apăsarea pe bară: bulina vine sub mouse, dar filmul încă nu sare.
pub fn press(noctura: &mut Noctura, x: f32, window: &Window) {
    let at = bar_fraction(x, f32::from(window.viewport_size().width));
    if let Some(player) = &mut noctura.player {
        player.seek_drag = Some(at);
        player.wake();
    }
}

/// Butonul s-a ridicat, oriunde în fereastră: abia acum sare filmul.
pub fn release(noctura: &mut Noctura) {
    if let Some(player) = &mut noctura.player
        && let Some(at) = player.seek_drag.take()
    {
        player.seek_fraction(at);
        player.wake();
    }
}

/// Cât ții apăsat, mouse-ul poate ieși de pe bară (în sus, peste butoane sau pe lângă
/// ea), iar bulina trebuie să-l urmeze și acolo. Ascultătorii unui element prind doar
/// mișcările de deasupra lui, deci punem unul pe toată fereastra, doar cât ții apăsat.
pub fn follow_mouse(cx: &mut Context<Noctura>) -> Canvas<()> {
    let noctura = cx.entity().downgrade();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx: &mut App| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let at = bar_fraction(
                    f32::from(event.position.x),
                    f32::from(window.viewport_size().width),
                );
                let held = event.pressed_button == Some(MouseButton::Left);
                let _ = noctura.update(cx, |noctura, cx| {
                    // Butonul ridicat fără să vedem ridicarea (de exemplu, în afara ferestrei).
                    match held {
                        true => moved(noctura, at),
                        false => release(noctura),
                    }
                    cx.notify();
                });
            });
        },
    )
}

fn moved(noctura: &mut Noctura, at: f32) {
    if let Some(player) = &mut noctura.player
        && player.seek_drag.is_some()
    {
        player.seek_drag = Some(at);
        player.wake();
    }
}
