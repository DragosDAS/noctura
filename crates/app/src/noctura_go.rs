//! Mutarea între ecrane și meniurile derulante: `go` deschide alt ecran și
//! pornește ce are nevoie acel ecran la intrare (poze, filme, spațiul pe disc).
//! Separat de `noctura.rs`, care ține doar starea și pornirea aplicației.

use gpui::{Context, Window};

use crate::nav_menu::NavMenu;
use crate::noctura::{Noctura, Screen};
use crate::settings::SettingsTab;
use crate::sleep_timer::Sleep;

impl Noctura {
    /// Deschide alt ecran. Închide meniul și fereastra de detalii, ca noul ecran
    /// să apară curat; pe Căutare cursorul intră direct în câmpul de text.
    pub fn go(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        // Profilul „Copii” n-are setări și nici configurarea de la prima pornire.
        if self.kids() && matches!(screen, Screen::Settings | Screen::Setup) {
            return;
        }
        self.screen = screen;
        self.visit += 1;
        self.menu = None;
        self.details = None;
        self.photos.open = None;
        // Ieșirea din player închide filmul; `play` îl deschide după ce intră aici.
        if screen != Screen::Player {
            self.close_player(window);
            // Oprirea la ora de somn ține de filmul care rulează; schimbarea
            // episodului o păstrează (`noctura_next_start.rs`).
            self.sleep = Sleep::default();
        }
        if screen == Screen::Search {
            window.focus(&self.search.query.focus);
        }
        // Albumele de poze se cer abia când intri prima dată pe ecranul lor.
        if screen == Screen::Photos {
            self.load_photos(cx);
        }
        // La întoarcere (din player, de exemplu) rândurile s-ar fi putut schimba.
        if screen == Screen::Home {
            self.pick_featured(cx);
            self.load_addon_rows(cx);
        }
        // La fel filmele: genurile se caută abia la prima intrare pe ecranul Filme.
        if screen == Screen::Movies {
            self.load_movies(cx);
        }
        if screen == Screen::Series {
            self.load_popular_series(cx);
        }
        // Fila „Stocare” arată cât ocupă cache-ul acum, nu la pornirea aplicației.
        if screen == Screen::Settings {
            self.refresh_usage(cx);
            self.check_ip(cx);
            self.load_addon_lists(cx);
        }
        cx.notify();
    }

    pub fn open_settings(&mut self, tab: SettingsTab, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.tab = tab;
        self.go(Screen::Settings, window, cx);
    }

    pub fn open_menu(&mut self, menu: NavMenu, cx: &mut Context<Self>) {
        self.menu = Some(menu);
        if menu == NavMenu::Downloads {
            self.watch_downloads_menu(cx);
        }
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }
}
