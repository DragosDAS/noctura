//! Punctul de pornire al aplicației Noctura: deschide fereastra principală cu ecranul
//! Acasă (sau cu configurarea, la prima pornire). Restul aplicației (torrent, stream, bibliotecă) se leagă aici pe rând.

// Pe Windows, fără asta pornește și o fereastră neagră de consolă lângă aplicație.
// La dezvoltare o păstrăm: acolo apar mesajele din jurnal.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod actor_films;
#[cfg(test)]
mod actor_films_tests;
mod addon_browse;
mod addon_install;
mod addon_lists;
mod addon_popular;
#[cfg(test)]
mod addon_popular_tests;
mod addon_search;
mod addons_disk;
mod anim;
mod app_keys;
mod app_menu;
mod archive_off;
#[cfg(test)]
mod archive_off_tests;
#[cfg(test)]
mod archive_meta_tests;
mod archive_picks;
mod audio_commentary;
#[cfg(test)]
mod audio_commentary_tests;
mod assets;
mod avatars;
mod because;
#[cfg(test)]
mod because_tests;
mod builtin_sources;
#[cfg(test)]
mod builtin_sources_tests;
mod cache_dir;
#[cfg(test)]
mod cache_dir_tests;
mod card;
mod card_parts;
mod catalog;
mod catalog_pages;
mod chip;
mod cinemeta;
mod cinemeta_enrich;
mod cinemeta_match;
mod controls;
mod details;
mod details_body;
mod details_buttons;
mod details_episode;
mod details_facts;
mod details_header;
mod details_more;
#[cfg(test)]
mod details_nothing_tests;
mod details_pick;
mod details_quality;
mod details_similar;
mod details_stream_facts;
mod details_stream_row;
mod details_streams;
mod details_thumbs;
mod details_toggle;
mod details_versions;
mod discover_fetch;
mod discover_plan;
#[cfg(test)]
mod discover_plan_tests;
mod discover_rows;
mod disk_json;
mod disk_name;
mod downloads_words;
#[cfg(test)]
mod downloads_words_tests;
mod episode_ref;
mod era_rows;
mod favorite_actors;
mod favorite_studios;
mod film;
mod film_pool;
mod finale;
mod focus_move;
mod focus_nav;
mod focus_pick;
mod focus_press;
mod focus_ring;
mod focus_scroll;
mod focus_state;
mod footer;
mod found_addon_cards;
mod found_cards;
mod frame_meter;
mod gamepad;
mod gamepad_map;
mod gamepad_repeat;
mod genre_names;
mod goal;
mod goal_cards;
mod grid;
mod grid_mix;
mod grid_skeleton;
mod grid_window;
mod hero;
mod hero_buttons;
mod hero_details;
mod hero_pick;
#[cfg(test)]
mod hero_pick_tests;
mod history;
mod history_shelf;
#[cfg(test)]
mod history_shelf_tests;
mod home;
mod home_addons;
mod home_archive;
mod home_build;
mod home_disk;
mod home_mix;
#[cfg(test)]
mod home_mix_tests;
mod home_order;
#[cfg(test)]
mod home_order_tests;
mod home_rows;
#[cfg(test)]
mod home_rows_tests;
mod home_seed;
mod home_server;
mod home_window;
mod icon;
#[cfg(test)]
mod icon_tests;
mod imdb_find;
mod ip_check;
mod keep;
mod kids;
mod kids_noctura;
mod kids_plan;
mod kids_search;
#[cfg(test)]
mod kids_tests;
mod lang;
#[cfg(all(windows, not(debug_assertions)))]
mod log_file_windows;
mod lang_ar;
mod lang_bn;
mod lang_de;
mod lang_en;
mod lang_es;
mod lang_find;
mod lang_fr;
mod lang_hi;
mod lang_id;
mod lang_ja;
mod lang_pt;
mod lang_ru;
mod lang_system;
#[cfg(test)]
mod lang_tests;
mod lang_ur;
mod lang_zh;
mod layout;
mod load_more;
#[cfg(target_os = "macos")]
mod mac_titlebar;
#[cfg(target_os = "macos")]
mod mac_window_place;
mod menu_downloads;
mod menu_downloads_cache;
mod menu_downloads_row;
mod menu_language;
mod menu_pages;
mod menu_profile;
mod menu_protection;
#[cfg(test)]
mod menu_protection_tests;
mod menu_protection_words;
mod menu_viewers;
mod movie_genres;
#[cfg(test)]
mod movie_genres_tests;
mod movies;
mod movies_addons;
mod movies_disk;
mod movies_list;
mod my_list;
mod my_list_disk;
mod my_list_form;
#[cfg(test)]
mod my_list_tests;
mod nav_menu;
mod net_state;
mod next_up;
mod noctura;
mod noctura_actor_films;
mod noctura_addon_browse;
mod noctura_addon_meta;
mod noctura_addons;
mod noctura_addons_refresh;
mod noctura_addons_remove;
mod noctura_archive_off;
mod noctura_cache;
mod noctura_cache_clear;
mod noctura_card_buttons;
mod noctura_chosen;
mod noctura_crossfade;
mod noctura_cache_check;
mod noctura_details;
mod noctura_dev;
mod noctura_dev_addon;
mod noctura_dev_details;
mod noctura_dev_downloads;
mod noctura_dev_extra;
mod noctura_dev_list;
mod noctura_dev_log;
mod noctura_dev_movies;
mod noctura_dev_open;
mod noctura_dev_photos;
mod noctura_dev_photos_log;
mod noctura_dev_play;
mod noctura_dev_remove;
mod noctura_dev_seek;
mod noctura_dev_series;
mod noctura_discover;
mod noctura_downloads;
mod noctura_finale;
mod noctura_go;
mod noctura_hero;
mod noctura_hero_play;
mod noctura_history;
mod noctura_home;
mod noctura_home_search;
mod noctura_ip_check;
mod noctura_late_sources;
mod noctura_meta;
mod noctura_movie;
mod noctura_movie_addon;
mod noctura_movie_ready;
mod noctura_movies;
mod noctura_movies_more;
mod noctura_movies_search;
mod noctura_nav;
mod noctura_net;
mod noctura_net_restart;
mod noctura_next;
mod noctura_next_prefetch;
mod noctura_next_start;
mod noctura_now_playing;
mod noctura_pad;
mod noctura_photo_open;
mod noctura_photos;
mod noctura_photos_album;
mod noctura_pick;
mod noctura_play_details;
mod noctura_player;
mod noctura_quality;
mod noctura_race;
mod noctura_render;
mod noctura_search;
mod noctura_series;
mod noctura_series_links;
mod noctura_series_page;
mod noctura_series_play;
mod noctura_series_popular;
mod noctura_server;
mod noctura_server_accounts;
mod noctura_setup_genres;
mod noctura_setup_popular;
mod noctura_setup_taste;
mod noctura_shelves;
mod noctura_shortcuts;
mod noctura_source_switch;
mod noctura_speeds;
mod noctura_streams;
mod noctura_streams_ahead;
mod noctura_streams_arrive;
mod noctura_streams_cached;
mod noctura_studio_films;
mod noctura_studios;
mod noctura_subs;
mod noctura_subs_addons;
mod noctura_subs_meta;
mod noctura_subs_more;
mod noctura_subs_wait;
mod noctura_row_page;
mod noctura_server_devices;
mod noctura_sync;
mod noctura_sync_join;
mod noctura_sync_link;
mod noctura_sync_profiles;
mod noctura_sync_queue;
mod noctura_sync_take;
mod noctura_tabs;
mod noctura_taste;
mod noctura_taste_facts;
mod noctura_thumb;
mod noctura_thumbs;
mod noctura_tmdb_cards;
mod noctura_update;
mod noctura_update_install;
mod noctura_versions;
mod noctura_viewer_form;
mod noctura_viewers;
mod now_playing;
#[cfg(target_os = "macos")]
mod now_playing_mac;
#[cfg(target_os = "macos")]
mod now_playing_mac_info;
mod overlay;
mod page;
mod paging;
mod people_rows;
mod photo_full;
mod photo_full_fetch;
mod photos;
mod photos_albums;
mod photos_chips;
mod photos_files;
mod photos_grid;
mod photos_header;
mod photos_lightbox;
mod photos_lightbox_parts;
mod photos_meta;
#[cfg(test)]
mod photos_meta_tests;
mod photos_picture;
mod photos_rights;
mod photos_web;
mod photos_words;
mod player;
mod player_audio_menu;
mod player_buffer;
mod player_buttons;
mod player_controls;
mod player_cursor;
mod player_episodes;
mod player_fill;
mod player_finale;
#[cfg(target_os = "macos")]
mod player_gl;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod player_gl_egl;
#[cfg(target_os = "macos")]
mod player_gl_ffi;
#[cfg(not(target_os = "macos"))]
mod player_gl_fns;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod player_gl_linux;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod player_gl_linux_memory;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod player_gl_linux_target;
mod player_gl_platform;
#[cfg(target_os = "macos")]
mod player_gl_target;
#[cfg(not(target_os = "macos"))]
mod player_gl_textures;
#[cfg(windows)]
mod player_gl_wgl;
#[cfg(windows)]
mod player_gl_wgl_context;
#[cfg(windows)]
mod player_gl_windows;
#[cfg(windows)]
mod player_gl_windows_lock;
#[cfg(windows)]
mod player_gl_windows_target;
mod player_hdr;
mod player_hud;
mod player_idle;
mod player_menu_parts;
mod player_mpv;
mod player_mpv_audio;
mod player_mpv_chapters;
mod player_mpv_controls;
mod player_mpv_ffi;
mod player_mpv_frame;
mod player_mpv_frame_thread;
mod player_mpv_inner_subs;
mod player_mpv_props;
mod player_mpv_render;
mod player_mpv_render_gl;
mod player_mpv_renderer;
mod player_mpv_subs;
mod player_mpv_subs_pro;
mod player_mpv_watch;
mod player_next;
mod player_next_button;
mod player_notice;
mod player_playback;
mod player_progress;
mod player_percent;
#[cfg(test)]
mod player_percent_tests;
mod player_screen;
mod player_shield;
mod player_skip;
mod player_sound;
mod player_sources_menu;
mod player_speed;
mod player_spinner;
mod player_stats;
mod player_stats_link;
mod player_stats_values;
#[cfg(test)]
mod player_stats_values_tests;
mod player_subs;
mod player_subs_menu;
mod player_top;
mod player_video;
mod player_volume;
mod prefs;
mod prefs_file;
mod prefs_saved;
mod prefs_sync;
mod quality;
#[cfg(test)]
mod quality_tests;
mod rating_badge;
mod recommend;
#[cfg(test)]
mod recommend_luck_tests;
#[cfg(test)]
mod recommend_profile_tests;
#[cfg(test)]
mod recommend_signals_tests;
#[cfg(test)]
mod recommend_tests;
mod resources;
mod rich_catalog;
mod row;
mod row_arrows;
mod row_page;
mod row_slide;
#[cfg(test)]
mod wheel_gesture_tests;
mod search;
mod search_bar;
mod search_empty;
mod search_hints;
mod search_results;
mod series;
mod series_addons;
mod series_body;
mod series_buttons;
mod series_card;
mod series_chapters;
mod series_dialog;
mod series_header;
mod series_list;
mod series_next;
mod series_note;
mod series_show;
#[cfg(test)]
mod series_show_tests;
mod series_thumb;
mod series_words;
mod settings;
mod settings_addon_browse;
mod settings_addon_card;
mod settings_addon_check;
mod settings_addon_tabs;
mod settings_advanced;
mod settings_clear_cache;
mod settings_connection;
mod settings_folder;
mod settings_mode_details;
mod settings_parts;
mod settings_picker;
mod settings_privacy;
mod settings_privacy_parts;
mod settings_privacy_words;
mod settings_quality;
mod settings_server;
mod settings_server_accounts;
mod settings_source_add;
mod settings_source_list;
mod settings_source_parts;
mod settings_sources;
mod settings_storage;
mod settings_subsro;
mod settings_subtitles;
mod settings_subtitles_parts;
mod settings_subs_color;
mod settings_subs_controls;
mod settings_subs_fonts;
mod settings_subs_preview;
mod settings_subs_pro;
mod settings_switch_row;
mod settings_sync;
mod settings_tabs;
mod settings_toggles;
mod settings_usage;
mod settings_usage_limit;
mod setup;
mod setup_backdrop;
mod setup_buttons;
mod setup_heading;
mod setup_language;
mod setup_limit;
mod setup_nav;
mod setup_network;
mod setup_parts;
mod setup_quality;
mod setup_sources;
mod setup_storage;
mod setup_summary;
mod setup_taste;
mod setup_taste_films;
mod setup_taste_pick;
#[cfg(test)]
mod setup_taste_pick_tests;
mod setup_viewers;
mod setup_welcome;
mod setup_welcome_parts;
mod size_text;
mod skeleton;
mod stremio_cache;
mod stremio_meta;
mod streams_ahead;
#[cfg(test)]
mod streams_ahead_tests;
mod streams_cache;
#[cfg(test)]
mod streams_cache_tests;
mod streams_on_way;
#[cfg(test)]
mod streams_on_way_tests;
mod studio_films;
#[cfg(test)]
mod studio_films_tests;
mod studio_rows;
#[cfg(test)]
mod subs_dedupe_tests;
mod subs_fetch;
mod subs_lang;
mod subs_pick;
mod subs_pro;
mod subs_pro_parts;
#[cfg(test)]
mod subs_pro_tests;
#[cfg(test)]
mod subs_pick_tests;
#[cfg(test)]
mod subs_remember_tests;
mod subs_state;
mod subs_style;
mod settings_devices;
mod settings_sync_form;
mod sync_body;
mod sync_client;
mod sync_link;
mod sync_profiles;
mod sync_profiles_take;
mod sync_round;
mod sync_state;
mod sync_take;
#[cfg(test)]
mod sync_take_tests;
#[cfg(test)]
mod sync_profiles_tests;
#[cfg(test)]
mod sync_server_tests;
mod taste;
#[cfg(test)]
mod taste_tests_util;
mod text_input;
mod text_input_content;
mod text_input_keys;
mod theme;
mod this_computer;
mod thumbs;
mod thumbs_backdrop;
mod thumbs_fetch;
mod thumbs_waiting;
mod thumbs_wide;
mod title_meta;
mod titlebar_zoom;
mod tmdb_company;
mod tmdb_credit;
mod tmdb_get;
mod tmdb_local;
mod tmdb_studios;
#[cfg(test)]
mod tmdb_tests;
mod tmdb_titles;
mod tooltip;
mod top_nav;
mod top_nav_actions;
mod top_nav_buttons;
mod top_nav_update;
mod update_appimage;
mod update_card;
mod update_card_parts;
mod update_channel;
#[cfg(test)]
mod update_channel_tests;
mod update_check;
#[cfg(test)]
mod update_check_tests;
mod update_download;
mod update_install;
#[cfg(test)]
mod update_install_tests;
mod update_mac;
mod update_restart;
mod update_route;
mod update_state;
mod update_target;
mod update_version;
mod update_windows;
mod version_look;
mod version_look_put;
#[cfg(test)]
mod version_look_tests;
mod versions;
mod versions_ask;
#[cfg(test)]
mod versions_ask_tests;
mod versions_wait;
#[cfg(test)]
mod versions_wait_tests;
mod viewer;
mod viewer_list;
mod viewer_path;
mod viewer_uid;
mod viewers_disk;
mod viewers_state;
#[cfg(test)]
mod viewers_tests;
mod vpn_auto;
mod watched;
mod web;
mod web_meta;
mod web_route;
mod web_search;
mod who_avatar;
mod who_colors;
mod who_form;
mod who_form_picture;
mod who_pin;
mod who_screen;
mod who_switch;
mod who_tile;
mod window_buttons;
mod window_file;
mod window_options;
mod window_saved;

// Regulile comune cu telefonul stau în crate-ul `noctura-core`. Aduse aici, la
// rădăcină, se cheamă ca înainte (`crate::pick_text::words`), din orice modul.
use noctura_core::{
    archive, archive_meta, archive_text, archive_title, chapters, jitter, lang_audio,
    opensubtitles, pick, pick_group, pick_text, profile, rank, subsro, thumb, tmdb,
};

use gpui::{App, AppContext, Application};

use window_options::window_options;

fn main() {
    // Fără consolă pe Windows, mesajele aplicației merg într-un fișier.
    #[cfg(all(windows, not(debug_assertions)))]
    log_file_windows::send_errors_to_file();
    // Înainte de orice fișier: datele de pe vremea numelui Swell trec în Noctura.
    noctura_library::move_old_data();
    // Limba aleasă data trecută, înainte să se deseneze primul text.
    lang::load();
    #[cfg(target_os = "macos")]
    player_gl::warm_up();
    Application::new()
        .with_assets(assets::Assets::new())
        .run(|cx: &mut App| {
            app_menu::set_up_menus(cx);

            // Pe Windows și Linux aplicația se închide odată cu ultima fereastră.
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.open_window(window_options(cx), |window, cx| {
                #[cfg(target_os = "macos")]
                mac_titlebar::make_titlebar_taller(window);
                #[cfg(target_os = "macos")]
                mac_window_place::place_in_free_area(window);
                window_saved::save_on_close(window, cx);
                let noctura = cx.new(|cx| noctura::Noctura::new(window, cx));
                noctura.update(cx, |noctura, cx| {
                    noctura.play_from_env(window, cx);
                    noctura.search_from_env(window, cx);
                    noctura.details_from_env(window, cx);
                    noctura.series_from_env(window, cx);
                    noctura.addon_from_env(window, cx);
                    noctura.log_list_from_env();
                    noctura.remove_from_env(cx);
                    noctura.photos_from_env(window, cx);
                    noctura.movies_from_env(window, cx);
                    noctura.downloads_from_env(window, cx);
                });
                noctura
            })
            .expect("fereastra principală nu s-a putut deschide");
            cx.activate(true);
        });
}
