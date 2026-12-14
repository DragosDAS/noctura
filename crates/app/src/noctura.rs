//! Rădăcina aplicației: ce ecran e deschis, ce meniu derulant și ce fereastră de
//! detalii. Ține și starea fiecărui ecran, ca orice buton, de oriunde, să poată
//! schimba ecranul sau starea lui direct, fără să caute alte obiecte.

use gpui::{Context, FocusHandle, Window};
use noctura_addons::Addon;
use noctura_library::Library;
use noctura_torrent::{Engine, Network, Protection, Usage};

use crate::cache_dir::{self, CacheDir};
use crate::catalog::{Featured, Item, Shelf};
use crate::details::DetailsState;
use crate::history::open_library;
use crate::keep;
use crate::movies_list::MoviesState;
use crate::my_list_disk;
use crate::nav_menu::NavMenu;
use crate::net_state::start_torrents;
use crate::noctura_hero::HeroState;
use crate::noctura_home::HomeRow;
use crate::noctura_late_sources::LateSources;
use crate::photos::PhotosState;
use crate::pick_group::Candidate;
use crate::player::PlayerState;
use crate::prefs::Prefs;
use crate::search::SearchState;
use crate::series::SeriesState;
use crate::settings::SettingsState;
use crate::setup::{SetupState, setup_done};
use crate::streams_ahead::Ahead;
use crate::streams_cache::StreamCache;
use crate::viewers_state::ViewersState;
use crate::web::Web;
use crate::who_switch::use_last_viewer;

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Setup,
    /// „Cine se uită?”: alegerea profilului (`who_screen.rs`).
    Viewers,
    Home,
    /// Toate titlurile unui rând de pe Acasă (`row_page.rs`).
    Row,
    Movies,
    Series,
    Photos,
    MyList,
    Search,
    Settings,
    Player,
}

pub struct Noctura {
    pub screen: Screen,
    /// Crește la fiecare schimbare de ecran, ca animația de intrare să pornească din nou.
    pub visit: usize,
    pub menu: Option<NavMenu>,
    pub details: Option<DetailsState>,
    /// Fereastra de detalii ia focusul, ca Escape s-o închidă.
    pub details_focus: FocusHandle,
    /// Titlul din imaginea mare; `None` până găsim unul cu poză mare (`noctura_hero.rs`).
    pub featured: Option<Featured>,
    pub hero: HeroState,
    /// Variantele aduse de curând și cererile pe drum, pe titlu (`streams_cache.rs`).
    pub stream_cache: StreamCache,
    /// Cererile de variante făcute înainte de „Redă” (`streams_ahead.rs`).
    pub ahead: Ahead,
    /// Ce trebuie ca variantele sosite după pornire să intre în „Altă sursă”.
    pub late: Option<LateSources>,
    pub shelves: Vec<Shelf>,
    /// Rândul deschis pe pagina lui, copiat la deschidere (`noctura_row_page.rs`).
    pub row_page: Option<Shelf>,
    /// Rândurile din `rows.json`, cu ultimele titluri găsite; din ele se fac `shelves`.
    pub home: Vec<HomeRow>,
    /// Altul la fiecare pornire: Acasă alege după el genurile și de unde începe
    /// fiecare rând. Rămâne același cât merge aplicația, ca rândurile să nu sară.
    pub home_seed: u64,
    /// Titlurile din „Lista mea”, în ordinea în care au fost adăugate.
    pub my_list: Vec<Item>,
    /// Identificatorii titlurilor marcate „Păstrează pe disc”; vezi `keep.rs`.
    pub kept: Vec<String>,
    /// Genurile și filmele ecranului Filme; vezi `noctura_movies.rs`.
    pub movies: MoviesState,
    /// Filmele pornite, pentru „Recomandate pentru tine”; vezi `taste.rs`.
    pub taste: crate::taste::Taste,
    pub prefs: Prefs,
    pub setup: SetupState,
    pub search: SearchState,
    pub settings: SettingsState,
    pub photos: PhotosState,
    pub series: SeriesState,
    /// Playerul deschis; `None` pe celelalte ecrane, ca filmul să nu ruleze în fundal.
    pub player: Option<PlayerState>,
    /// Motorul de torrent; `None` dacă n-a pornit. Atunci, în modul direct, „Redă”
    /// folosește linkuri directe; cu VPN sau proxy, playerul spune că protecția lipsește.
    pub torrents: Option<Engine>,
    /// Folderul în care a pornit motorul; vezi `cache_dir.rs` și `noctura_net.rs`.
    pub cache_dir: CacheDir,
    /// Drumul pe care au pornit motorul și clientul web; vezi `noctura_net.rs`.
    pub network: Network,
    /// Starea protecției la ultima verificare, ca să redesenăm doar când se schimbă.
    pub protection_seen: Protection,
    /// Istoricul de vizionare; `None` dacă baza de date nu s-a deschis.
    pub library: Option<Library>,
    /// Cât ocupă cache-ul și cât e liber pe disc; `None` până răspunde motorul.
    pub cache_usage: Option<Usage>,
    /// Căutarea, metadatele și miniaturile; `None` dacă runtime-ul n-a pornit.
    pub web: Option<Web>,
    /// Add-on-urile Stremio instalate de om; vezi `noctura_addons.rs`.
    pub addons: Vec<Addon>,
    /// Candidații lăsați de „Redă” pentru cursa filmului care pornește acum
    /// (`noctura_race.rs`); îi ia `load_addon_movie`, deci rămân aici doar o clipă.
    pub racers: Vec<Candidate>,
    /// Ce titlu e în spatele fiecărui torrent pornit, după info hash (`noctura_downloads.rs`).
    pub torrent_titles: Vec<(String, Item)>,
    /// Numărul ultimei deschideri a meniului de descărcări.
    pub downloads_watch: usize,
    /// Serverul de acasă și conturile lui; vezi `noctura_server.rs`.
    pub home_server: crate::home_server::HomeServer,
    /// Legătura profilului cu un server, pentru sincronizare; vezi `noctura_sync.rs`.
    pub sync: crate::sync_link::Syncing,
    /// Profilurile celor care se uită; vezi `noctura_viewers.rs`.
    pub viewers: ViewersState,
    /// Versiunea nouă de pe GitHub, dacă a apărut una; vezi `noctura_update.rs`.
    pub new_version: Option<crate::update_state::NewVersion>,
    /// Crește la fiecare pornire a verificării; bucla veche vede că nu mai e a ei
    /// și se oprește (`noctura_update.rs`).
    pub update_round: u32,
}

impl Noctura {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Tastatura și gamepad-ul mută focusul între butoane (vezi `noctura_nav.rs`).
        Noctura::listen_to_keys(cx);
        Noctura::listen_to_gamepad(window, cx);
        // Tastele media ale sistemului și „Se redă acum” (`noctura_now_playing.rs`).
        Noctura::listen_to_media_keys(window, cx);
        Noctura::save_on_quit(cx);
        Noctura::keep_prefs_saved(cx);
        Noctura::watch_network(cx);
        // Întâi profilul, ca gusturile, istoricul și lista de mai jos să fie ale lui.
        let viewers = use_last_viewer();
        // Configurarea apare doar la prima pornire; după aceea se poate reface din profil.
        // Cu mai multe profiluri sau cu un PIN, întâi „Cine se uită?”.
        let choose = viewers.list.len() >= 2 || viewers.now().locked();
        let screen = match (setup_done(), choose) {
            (false, _) => Screen::Setup,
            (true, true) => Screen::Viewers,
            (true, false) => Screen::Home,
        };
        // Alegerile de data trecută, de care depind motorul și clientul web.
        let prefs = Prefs::new(cx);
        crate::vpn_auto::search();
        let network = prefs.network();
        let cache_dir = cache_dir::resolve(&prefs.cache_folder.text);
        // Același pentru Acasă, Filme și Seriale, ca toate să se amestece la fel.
        let seed = crate::home_seed::new_seed();
        let mut noctura = Noctura {
            screen,
            visit: 0,
            menu: None,
            details: None,
            details_focus: cx.focus_handle(),
            featured: None,
            hero: HeroState::default(),
            stream_cache: StreamCache::default(),
            ahead: Ahead::default(),
            late: None,
            // Le umple `refresh_shelves`, din istoric și din rândurile de pe Acasă.
            shelves: Vec::new(),
            row_page: None,
            home: Vec::new(),
            home_seed: seed,
            my_list: my_list_disk::load(),
            kept: keep::load(),
            movies: MoviesState {
                seed,
                ..MoviesState::default()
            },
            taste: crate::taste::read_taste(),
            prefs,
            setup: SetupState::new(cx),
            search: SearchState::new(cx),
            settings: SettingsState::new(cx),
            photos: PhotosState::new(cx),
            series: SeriesState::new(cx),
            player: None,
            torrents: start_torrents(&cache_dir.path, &network),
            cache_dir,
            library: open_library(),
            cache_usage: None,
            web: Web::start(&network),
            network,
            protection_seen: Protection::Direct,
            addons: Vec::new(),
            racers: Vec::new(),
            torrent_titles: Vec::new(),
            downloads_watch: 0,
            home_server: crate::home_server::HomeServer::new(cx),
            sync: crate::sync_link::Syncing::new(cx),
            viewers: ViewersState::new(viewers, cx),
            new_version: None,
            update_round: 0,
        };
        noctura.load_addons();
        noctura.refresh_missing_addons(cx);
        noctura.refresh_shelves();
        noctura.fetch_shelf_thumbs(cx);
        noctura.pick_featured(cx);
        // Rândurile apar întâi din cache, apoi se caută din nou, fără să țină fereastra.
        noctura.load_home(cx);
        // Curățenia de la pornire merge pe firele motorului; fereastra nu o așteaptă.
        noctura.clean_cache();
        noctura.check_for_update(cx);
        noctura.keep_syncing(cx);
        if noctura.prefs.server {
            noctura.start_server(cx);
        }
        noctura
    }
}
