//! Trailerul unui titlu, ca id YouTube. Cinemeta îl scrie de două ori: în `trailers`
//! (`{"source": id, "type": "Trailer"}`, cu tipul) și în `trailerStreams`
//! (`{"title": …, "ytId": id}`). Le citim din JSON liber, câmp cu câmp: un add-on
//! care le scrie altfel pierde doar trailerul, nu tot titlul (vezi `loose.rs`).

use serde_json::Value;

use crate::meta::Meta;

impl Meta {
    /// Întâi un rând din `trailers` cu tipul „Trailer”, apoi primul din
    /// `trailerStreams`, apoi orice din `trailers` (de exemplu un „Clip”).
    pub fn trailer(&self) -> Option<String> {
        if let Some(id) = first_id(&self.trailers, "source", Some("Trailer")) {
            return Some(id);
        }
        if let Some(id) = first_id(&self.trailer_streams, "ytId", None) {
            return Some(id);
        }
        first_id(&self.trailers, "source", None)
    }
}

/// Primul id YouTube valid din listă, din câmpul `key`; cu `kind`, doar din
/// rândurile cu tipul acela.
fn first_id(field: &Option<Value>, key: &str, kind: Option<&str>) -> Option<String> {
    let Some(Value::Array(entries)) = field else {
        return None;
    };
    for entry in entries {
        if let Some(kind) = kind {
            let same = match entry["type"].as_str() {
                Some(found) => found.eq_ignore_ascii_case(kind),
                None => false,
            };
            if !same {
                continue;
            }
        }
        if let Some(id) = entry[key].as_str()
            && youtube_id(id)
        {
            return Some(id.to_string());
        }
    }
    None
}

/// Un id YouTube: 11 caractere, litere, cifre, `-` și `_`. Orice altceva nu intră
/// într-o adresă deschisă în browser.
pub fn youtube_id(id: &str) -> bool {
    if id.len() != 11 {
        return false;
    }
    for c in id.chars() {
        if !(c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return false;
        }
    }
    true
}
