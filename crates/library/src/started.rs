//! Ce înseamnă „început” în istoric. Rândurile nu se șterg niciodată de mână: un rând
//! șters s-ar întoarce de pe celelalte dispozitive la următoarea sincronizare, fiindcă
//! acolo poziția veche încă există și câștigă cea mai nouă (`synced.rs`). Așa că un
//! fișier se întoarce la 0 și nevăzut, cu ora de acum, iar unul așa e ca nepornit:
//! nu apare în „Continuă vizionarea” și nici ca văzut.

/// Un fișier început sau văzut; unul la 0 și nevăzut e ca nepornit (vezi mai sus).
pub(crate) const STARTED: &str = "(p.finished = 1 OR p.position_s > 0)";
