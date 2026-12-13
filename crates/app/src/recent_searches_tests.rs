use crate::recent_searches::{MOST, Recent, forget, remember};

const NOW: u64 = 1_000_000;

fn texts(list: &[Recent]) -> Vec<&str> {
    let mut out = Vec::new();
    for one in list {
        out.push(one.text.as_str());
    }
    out
}

#[test]
fn newest_first_without_duplicates() {
    let mut list = Vec::new();
    remember(&mut list, "comedie", NOW);
    remember(&mut list, "western", NOW + 200);
    remember(&mut list, "Comedie", NOW + 400);
    assert_eq!(texts(&list), ["Comedie", "western"]);
}

#[test]
fn trims_and_ignores_too_short() {
    let mut list = Vec::new();
    remember(&mut list, "   ", NOW);
    remember(&mut list, " x ", NOW);
    remember(&mut list, "  film   noir ", NOW);
    assert_eq!(texts(&list), ["film noir"]);
}

#[test]
fn keeps_at_most_eight() {
    let mut list = Vec::new();
    for index in 0..12 {
        remember(&mut list, &format!("căutare {index}"), NOW + index * 200);
    }
    assert_eq!(list.len(), MOST);
    assert_eq!(list[0].text, "căutare 11");
    assert_eq!(list[MOST - 1].text, "căutare 4");
}

#[test]
fn typing_on_replaces_the_half_word() {
    let mut list = Vec::new();
    remember(&mut list, "noa", NOW);
    remember(&mut list, "noaptea", NOW + 5);
    assert_eq!(texts(&list), ["noaptea"]);
}

#[test]
fn same_start_later_is_a_new_search() {
    let mut list = Vec::new();
    remember(&mut list, "noa", NOW);
    remember(&mut list, "noaptea", NOW + 600);
    assert_eq!(texts(&list), ["noaptea", "noa"]);
}

#[test]
fn forget_ignores_case() {
    let mut list = Vec::new();
    remember(&mut list, "Western", NOW);
    remember(&mut list, "comedie", NOW + 200);
    forget(&mut list, "western");
    assert_eq!(texts(&list), ["comedie"]);
}
