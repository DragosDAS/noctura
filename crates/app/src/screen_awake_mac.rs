//! Ecranul aprins pe macOS: o aserțiune IOKit „PreventUserIdleDisplaySleep”, ca la
//! QuickTime și IINA. Se vede cu `pmset -g assertions` cât rulează filmul.

use std::ffi::c_void;

use core_foundation::base::TCFType;
use core_foundation::string::CFString;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(
        kind: *const c_void,
        level: u32,
        name: *const c_void,
        id: *mut u32,
    ) -> i32;
    fn IOPMAssertionRelease(id: u32) -> i32;
}

/// `kIOPMAssertionLevelOn`.
const LEVEL_ON: u32 = 255;

/// Cât există, ecranul nu se stinge singur; la `drop` aserțiunea se ridică.
pub struct Hold {
    id: u32,
}

pub fn hold() -> Option<Hold> {
    let kind = CFString::new("PreventUserIdleDisplaySleep");
    let name = CFString::new("Noctura is playing a film");
    let mut id = 0;
    let result = unsafe {
        IOPMAssertionCreateWithName(
            kind.as_concrete_TypeRef() as *const c_void,
            LEVEL_ON,
            name.as_concrete_TypeRef() as *const c_void,
            &mut id,
        )
    };
    if result != 0 {
        eprintln!("noctura: macOS nu ține ecranul aprins (IOKit {result:#x})");
        return None;
    }
    Some(Hold { id })
}

impl Drop for Hold {
    fn drop(&mut self) {
        unsafe { IOPMAssertionRelease(self.id) };
    }
}
