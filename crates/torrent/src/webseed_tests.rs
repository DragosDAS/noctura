//! Adresa web a filmului din `url-list`, în formele în care o dau torentele.

use crate::webseed::file_url;

/// Un .torrent ca cele de pe Internet Archive: `info` (cu bucăți binare) înaintea
/// listei de adrese, cum cere ordinea cheilor din bencode.
fn archive_like(url_list: &[u8]) -> Vec<u8> {
    let mut torrent = b"d4:infod5:filesld6:lengthi600e4:pathl8:Film.mp4eee".to_vec();
    torrent.extend_from_slice(b"4:name4:Item12:piece lengthi4194304e6:pieces20:");
    torrent.extend_from_slice(&[0xff, 0xfe, 0x80, 0x00, 0xc0, 0x9f, 0xf5, 0x01, 0x02, 0x03]);
    torrent.extend_from_slice(&[0xff, 0xfe, 0x80, 0x00, 0xc0, 0x9f, 0xf5, 0x01, 0x02, 0x03]);
    torrent.extend_from_slice(b"e8:url-list");
    torrent.extend_from_slice(url_list);
    torrent.push(b'e');
    torrent
}

const FILM: &str = "https://archive.org/download/Item/Film.mp4";

#[test]
fn reads_the_list_after_the_binary_pieces() {
    let torrent =
        archive_like(b"l29:https://archive.org/download/29:http://ia1.example/items/abc/e");
    assert_eq!(
        file_url(&torrent, "Item", "Film.mp4", false).as_deref(),
        Some(FILM)
    );
}

#[test]
fn reads_a_single_address_written_without_a_list() {
    let torrent = archive_like(b"29:https://archive.org/download/");
    assert_eq!(
        file_url(&torrent, "Item", "Film.mp4", false).as_deref(),
        Some(FILM)
    );
}

#[test]
fn asks_an_http_only_seed_over_https() {
    let torrent = archive_like(b"l28:http://archive.org/download/e");
    assert_eq!(
        file_url(&torrent, "Item", "Film.mp4", false).as_deref(),
        Some(FILM)
    );
}

#[test]
fn prefers_an_https_address_from_the_list() {
    let torrent = archive_like(b"l25:http://ia1.example/items/29:https://archive.org/download/e");
    assert_eq!(
        file_url(&torrent, "Item", "Film.mp4", false).as_deref(),
        Some(FILM)
    );
}

#[test]
fn no_list_no_address() {
    let torrent = b"d4:infod4:name4:Itemee";
    assert_eq!(file_url(torrent, "Item", "Film.mp4", false), None);
    let other = archive_like(b"l20:ftp://example.org/a/e");
    assert_eq!(file_url(&other, "Item", "Film.mp4", false), None);
}
