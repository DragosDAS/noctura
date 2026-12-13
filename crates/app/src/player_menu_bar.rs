//! Meniul Redare din bara de sus: comenzile din player, cu tasta scrisă în nume
//! unde are una, ca în etichetele butoanelor. Rândurile n-au scurtături de meniu:
//! o tastă fără ⌘ pusă în meniu ar putea fi prinsă de macOS și când scrii în
//! căutare. Ce face fiecare rând e în `player_actions.rs`.

use gpui::{Menu, MenuItem};

use crate::lang::tr;
use crate::player_actions::{
    NextEpisode, NextSubtitles, PlayPause, SetSpeed, ShowAudioAndSubtitles, ShowEpisodes,
    ShowSources, ShowStreamDetails, SkipBack, SkipForward, SkipIntro, ToggleFill, ToggleMute,
    VolumeDown, VolumeUp,
};
use crate::player_speed::{SPEEDS, speed_label};

pub fn playback_menu() -> Menu {
    Menu {
        name: tr("Redare").into(),
        items: vec![
            MenuItem::action(tr("Redă / Pauză (Spațiu)"), PlayPause),
            MenuItem::action(tr("Înapoi 10 s (←)"), SkipBack),
            MenuItem::action(tr("Înainte 10 s (→)"), SkipForward),
            MenuItem::action(tr("Sari peste intro"), SkipIntro),
            MenuItem::separator(),
            MenuItem::action(tr("Episodul următor"), NextEpisode),
            MenuItem::action(tr("Episoade"), ShowEpisodes),
            MenuItem::separator(),
            MenuItem::action(tr("Mai tare (↑)"), VolumeUp),
            MenuItem::action(tr("Mai încet (↓)"), VolumeDown),
            MenuItem::action(tr("Oprește / pornește sunetul (M)"), ToggleMute),
            MenuItem::separator(),
            MenuItem::action(tr("Subtitrarea următoare (S)"), NextSubtitles),
            MenuItem::action(tr("Sunet și subtitrări…"), ShowAudioAndSubtitles),
            speed_menu(),
            MenuItem::separator(),
            MenuItem::action(tr("Umple ecranul (Z)"), ToggleFill),
            MenuItem::action(tr("Altă sursă"), ShowSources),
            MenuItem::action(tr("Detalii stream"), ShowStreamDetails),
        ],
    }
}

fn speed_menu() -> MenuItem {
    let mut items = Vec::new();
    for speed in SPEEDS {
        items.push(MenuItem::action(speed_label(speed), SetSpeed { speed }));
    }
    MenuItem::submenu(Menu {
        name: tr("Viteza de redare").into(),
        items,
    })
}
