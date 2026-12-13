//! Ecranul aprins pe Windows: `SetThreadExecutionState` cu `ES_DISPLAY_REQUIRED`,
//! cum fac playerele video. Starea ține de firul care o cere, deci se cere și se
//! ridică tot din firul ferestrei, unde se desenează playerul.

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetThreadExecutionState(flags: u32) -> u32;
}

const ES_CONTINUOUS: u32 = 0x8000_0000;
const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;

/// Cât există, ecranul nu se stinge singur; la `drop` totul revine ca înainte.
pub struct Hold;

pub fn hold() -> Option<Hold> {
    let flags = ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED;
    // 0 înseamnă că Windows a refuzat cererea.
    match unsafe { SetThreadExecutionState(flags) } {
        0 => {
            eprintln!("noctura: Windows nu ține ecranul aprins");
            None
        }
        _ => Some(Hold),
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    }
}
