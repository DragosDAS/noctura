//! Reluarea din istoric pornește cu câteva secunde înainte de locul unde ai rămas,
//! ca să-ți amintești ce se întâmpla și să nu prinzi o replică de la jumătate. Doar
//! la reluarea din istoric: după „Altă sursă” filmul continuă exact de unde era,
//! fiindcă acolo n-a fost nicio pauză.

/// Câte secunde dăm înapoi la reluare.
pub const REWIND: f64 = 5.;

/// Unde pornește un film reluat de la `position`; aproape de început, de la 0.
pub fn rewound(position: f64) -> f64 {
    if position <= REWIND {
        return 0.;
    }
    position - REWIND
}
