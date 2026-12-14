//! Ce magnet are fișier `.torrent` păstrat și unde stă acesta.

use crate::metainfo::{magnet_hash, magnet_trackers, path, save};
use crate::pieces::{PIECES, forget};

const HASH: &str = "08ada5a7a6183aae1e09d831df6748d566095a10";

#[test]
fn a_magnet_gives_its_infohash_in_lowercase_hex() {
    let magnet = format!("magnet:?xt=urn:btih:{}&dn=Film", HASH.to_uppercase());
    assert_eq!(magnet_hash(&magnet).as_deref(), Some(HASH));
}

#[test]
fn a_base32_magnet_gives_the_same_hex_infohash() {
    let magnet = "magnet:?xt=urn:btih:BCW2LJ5GDA5K4HQJ3AY56Z2I2VTASWQQ";
    assert_eq!(magnet_hash(magnet).as_deref(), Some(HASH));
}

#[test]
fn a_torrent_link_has_no_kept_metainfo() {
    let link = "https://archive.org/download/film/film_archive.torrent";
    assert_eq!(magnet_hash(link), None);
    assert!(magnet_trackers(link).is_empty());
}

#[test]
fn the_magnet_trackers_are_kept_for_the_add() {
    let magnet = format!(
        "magnet:?xt=urn:btih:{HASH}&tr=udp%3A%2F%2Ftracker.example%3A1337%2Fannounce&tr=udp%3A%2F%2Fother.example%3A6969"
    );
    let trackers = magnet_trackers(&magnet);
    assert_eq!(
        trackers,
        [
            "udp://tracker.example:1337/announce",
            "udp://other.example:6969"
        ]
    );
}

#[test]
fn the_kept_file_sits_next_to_the_pieces_and_goes_with_them() {
    let cache = std::env::temp_dir().join(format!("noctura-metainfo-{}", std::process::id()));
    let kept = path(&cache, HASH);
    assert_eq!(kept, cache.join(PIECES).join(format!("{HASH}.torrent")));
    save(&cache, HASH, b"d4:infod4:name4:Filmee");
    assert_eq!(std::fs::read(&kept).unwrap(), b"d4:infod4:name4:Filmee");
    // Al doilea „Redă” nu-l rescrie: e același torrent.
    save(&cache, HASH, b"altceva");
    assert_eq!(std::fs::read(&kept).unwrap(), b"d4:infod4:name4:Filmee");
    forget(&cache, HASH);
    assert!(!kept.exists());
    let _ = std::fs::remove_dir_all(&cache);
}
