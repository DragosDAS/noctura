//! Desenează ecranul deschis și, deasupra lui, fereastra de detalii a unui
//! titlu. Ecranul nou apare estompat și urcă puțin, la fiecare schimbare de ecran.

use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    Styled, Window, div, rgb,
};

use crate::card_menu_view::card_menu_layer;
use crate::details::details_layer;
use crate::focus_ring::focus_ring;
use crate::home::home_screen;
use crate::movies::movies_screen;
use crate::my_list::my_list_screen;
use crate::noctura::{Noctura, Screen};
use crate::page::page;
use crate::photos::photos_screen;
use crate::player_screen::player_screen;
use crate::row_page::row_page_screen;
use crate::search::search_screen;
use crate::series::series_screen;
use crate::settings::settings_screen;
use crate::setup::setup_screen;
use crate::theme::{BG, TEXT};
use crate::titlebar_zoom::zoom_on_double_click;
use crate::update_card::update_layer;
use crate::who_screen::who_screen;

impl Render for Noctura {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Întâi lățimea ferestrei, ca fiecare ecran să știe cum să se așeze, și
        // lista goală de ținte pentru focus, pe care butoanele o umplu din nou.
        crate::frame_meter::frame_started();
        crate::layout::remember(window);
        crate::layout::remember_screen(window, cx);
        // Firul filmului ia de aici texturile ferestrei, ca să deseneze direct în ele.
        #[cfg(not(target_os = "macos"))]
        crate::player_gl_textures::remember(window);
        crate::focus_nav::clear();
        let screen = match self.screen_under_player(window, cx) {
            Some(under) => self.crossfade(under, window, cx),
            None => self.screen_element(self.screen, window, cx),
        };

        // În ecran complet ascundem bara de unelte care face bara de titlu mai înaltă;
        // altfel macOS o desenează ca o bandă gri peste meniul de sus.
        #[cfg(target_os = "macos")]
        crate::mac_titlebar::hide_toolbar_in_fullscreen(window);

        let root = div()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            // Bara de titlu e a noastră, deci tot noi tratăm dublul click pe ea:
            // mărește fereastra (sau o minimizează), după preferința din macOS.
            .on_mouse_down(MouseButton::Left, zoom_on_double_click)
            .child(crate::frame_meter::frame_start_marker().absolute())
            .child(screen);
        // Playerul are tastele lui și nu arată inelul de focus.
        let root = match self.screen {
            Screen::Player => root,
            _ => root.child(focus_ring()),
        };
        let root = match &self.details {
            Some(state) => root.child(details_layer(state, &self.details_focus, window, cx)),
            None => root,
        };
        let root = match &self.card_menu {
            Some(menu) => root.child(card_menu_layer(menu, window, cx)),
            None => root,
        };
        let root = match update_layer(self, window, cx) {
            Some(card) => root.child(card),
            None => root,
        };
        crate::frame_meter::frame_built();
        root.child(crate::frame_meter::frame_end_marker())
    }
}

impl Noctura {
    /// Ecranul `screen`, cu meniul de sus și zona care se derulează.
    pub fn screen_element(
        &mut self,
        screen: Screen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match screen {
            Screen::Setup => setup_screen(self, window, cx).into_any_element(),
            Screen::Viewers => who_screen(self, window, cx).into_any_element(),
            Screen::Home => home_screen(self, window, cx).into_any_element(),
            Screen::Player => player_screen(self, window, cx).into_any_element(),
            Screen::Movies => {
                page("movies", self, movies_screen(self, cx), window, cx).into_any_element()
            }
            Screen::Series => {
                page("series", self, series_screen(self, window, cx), window, cx).into_any_element()
            }
            Screen::Photos => {
                page("photos", self, photos_screen(self, window, cx), window, cx).into_any_element()
            }
            Screen::Row => {
                page("row", self, row_page_screen(self, cx), window, cx).into_any_element()
            }
            Screen::MyList => {
                page("my-list", self, my_list_screen(self, cx), window, cx).into_any_element()
            }
            Screen::Search => {
                page("search", self, search_screen(self, window, cx), window, cx).into_any_element()
            }
            Screen::Settings => page(
                "settings",
                self,
                settings_screen(self, window, cx),
                window,
                cx,
            )
            .into_any_element(),
        }
    }
}
