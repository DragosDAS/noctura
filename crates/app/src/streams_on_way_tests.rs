//! Cererile pe drum (`streams_on_way.rs`): o fereastră deschisă între timp vede ce a
//! sosit deja, iar la sfârșit răspunsurile ies toate, o singură dată.

use crate::streams_on_way::OnTheWay;
use crate::versions_ask::Answer;

fn answer(index: usize) -> Answer {
    Answer {
        index,
        versions: Vec::new(),
    }
}

#[test]
fn a_request_not_started_has_nothing() {
    let way = OnTheWay::default();
    assert!(!way.has("tt1"));
    assert!(way.so_far("tt1").is_none());
}

#[test]
fn answers_so_far_are_seen_while_on_the_way() {
    let mut way = OnTheWay::default();
    way.start("tt1");
    assert_eq!(way.so_far("tt1").map(|so_far| so_far.len()), Some(0));
    way.add("tt1", answer(1));
    way.add("tt2", answer(0));
    assert_eq!(way.so_far("tt1").map(|so_far| so_far.len()), Some(1));
}

#[test]
fn finishing_gives_every_answer_once() {
    let mut way = OnTheWay::default();
    way.start("tt1");
    way.start("tt2");
    way.add("tt1", answer(0));
    way.add("tt1", answer(1));
    assert_eq!(way.finish("tt1").len(), 2);
    assert!(!way.has("tt1"));
    assert!(way.has("tt2"));
    assert!(way.finish("tt1").is_empty());
}
