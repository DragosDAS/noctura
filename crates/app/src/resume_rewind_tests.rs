//! Reluarea din istoric dă câteva secunde înapoi, dar nu sub început.

use crate::resume_rewind::{REWIND, rewound};

#[test]
fn resuming_goes_back_a_few_seconds() {
    assert_eq!(rewound(600.), 600. - REWIND);
}

#[test]
fn resuming_near_the_start_starts_from_zero() {
    assert_eq!(rewound(3.), 0.);
    assert_eq!(rewound(REWIND), 0.);
    assert_eq!(rewound(0.), 0.);
}
