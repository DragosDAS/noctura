//! Desenează filmul: ultimul cadru primit de la mpv (`player_mpv.rs`), cât tot
//! ecranul, cu benzi negre dacă forma nu se potrivește. Restul playerului vede
//! doar `Video` și `picture`, deci un player nou se schimbă doar aici.

use gpui::{
    AnyElement, ImageSource, Img, IntoElement, ObjectFit, Styled, StyledImage, Window, div, img,
    surface,
};

use crate::player::PlayerState;
use crate::player_mpv_renderer::Frame;
use crate::start_log;
use crate::thumbs::{art_image, web_image};

pub use crate::player_mpv::Video;

/// Rezerva pentru când motorul de torrent n-a pornit: filmele libere ale Blender
/// Studio, direct de pe site-ul lor. Restul primesc trailerul lui Sintel, ca
/// playerul să aibă ce arăta.
pub fn direct_url(title: &str) -> &'static str {
    match title {
        "Tears of Steel" => "https://download.blender.org/demo/movies/ToS/tears_of_steel_720p.mov",
        "Big Buck Bunny" => "https://download.blender.org/peach/trailer/trailer_1080p.mov",
        _ => "https://download.blender.org/durian/trailer/sintel_trailer-1080p.mp4",
    }
}

/// Până sosește primul cadru (sau dacă filmul nu se poate încărca) arătăm imaginea titlului.
/// Imaginea episodului, dacă e deja pe disc; altfel cea a titlului.
fn loading_image(state: &PlayerState) -> Option<Img> {
    if let Some(still) = &state.still
        && let Some(picture) = web_image(still)
    {
        return Some(picture);
    }
    art_image(&state.item.art)
}

pub fn picture(state: &mut PlayerState, window: &mut Window) -> AnyElement {
    let frame = match &mut state.video {
        Some(video) => video.frame(window),
        None => None,
    };
    if frame.is_some() && !state.first_frame {
        start_log::finish("primul cadru pe ecran");
    }
    if frame.is_some() {
        state.first_frame = true;
    }
    // Filmul întreg, cu benzi negre, afară de „Umple ecranul” (`player_fill.rs`);
    // poza de dinainte de primul cadru umple mereu ecranul.
    let fit = match (state.video.is_some(), state.fill) {
        (true, false) => ObjectFit::Contain,
        _ => ObjectFit::Cover,
    };
    let picture = match frame {
        Some(Frame::Image(frame)) => Some(img(ImageSource::Render(frame))),
        // Cadrul de pe placa video are deja forma ferestrei (`player_mpv.rs`).
        Some(Frame::Surface(frame)) => {
            return surface(frame.0)
                .absolute()
                .size_full()
                .object_fit(ObjectFit::Fill)
                .into_any_element();
        }
        None => loading_image(state),
    };
    // Fără cadru și fără imagine (miniatura nu e încă pe disc) rămâne fundalul negru.
    // `absolute`: altfel GPUI calculează înălțimea imaginii din lățime și forma
    // filmului (un 4:3 iese mai înalt decât fereastra), iar partea de jos, cu tot
    // cu subtitrarea, ajunge sub bara de comenzi și în afara ecranului.
    match picture {
        Some(picture) => picture
            .absolute()
            .size_full()
            .object_fit(fit)
            .into_any_element(),
        None => div().size_full().into_any_element(),
    }
}
