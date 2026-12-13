//! Ce face bara de sus a Mac-ului și GPUI nu știe: fereastra „Despre” și înscrierea
//! meniurilor Fereastră și Ajutor la macOS. GPUI înscrie meniul Fereastră doar
//! dacă se numește exact „Window”, deci în română și în celelalte limbi macOS nu-i
//! punea lista ferestrelor și așezarea pe ecran. Meniul Ajutor înscris primește
//! căsuța care caută prin toate meniurile.

// Macro-urile vechi ale crate-ului `objc` verifică o opțiune `cargo-clippy` pe
// care Rust nu o mai cunoaște; avertismentul e despre ele, nu despre codul nostru.
#![allow(unexpected_cfgs)]

use std::ffi::CString;
use std::ptr;

use objc::runtime::{Object, YES};
use objc::{class, msg_send, sel, sel_impl};

/// Meniurile cu locul `window` și `help` din bară devin Fereastră și Ajutor.
pub fn mark_system_menus(window: isize, help: isize) {
    // SIGURANȚĂ: GPUI tocmai a pus bara, pe firul principal; mesaje publice AppKit.
    unsafe {
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let bar: *mut Object = msg_send![app, mainMenu];
        let window = submenu(bar, window);
        if !window.is_null() {
            let _: () = msg_send![app, setWindowsMenu: window];
        }
        let help = submenu(bar, help);
        if !help.is_null() {
            let _: () = msg_send![app, setHelpMenu: help];
        }
    }
}

/// Fereastra „Despre” a Mac-ului, cu numele și versiunea și când aplicația nu
/// rulează din pachetul `.app` (în dezvoltare n-ar ști nici versiunea).
pub fn show_about(version: &str) {
    // SIGURANȚĂ: vine dintr-o acțiune de meniu, pe firul principal.
    unsafe {
        let keys = [text("ApplicationName"), text("ApplicationVersion")];
        let values = [text("Noctura"), text(version)];
        let options: *mut Object = msg_send![class!(NSDictionary),
            dictionaryWithObjects: values.as_ptr() forKeys: keys.as_ptr() count: 2usize];
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, activateIgnoringOtherApps: YES];
        let _: () = msg_send![app, orderFrontStandardAboutPanelWithOptions: options];
    }
}

unsafe fn submenu(bar: *mut Object, index: isize) -> *mut Object {
    if bar.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        let count: isize = msg_send![bar, numberOfItems];
        if index >= count {
            return ptr::null_mut();
        }
        let item: *mut Object = msg_send![bar, itemAtIndex: index];
        msg_send![item, submenu]
    }
}

unsafe fn text(value: &str) -> *mut Object {
    let value = CString::new(value).unwrap_or_default();
    unsafe { msg_send![class!(NSString), stringWithUTF8String: value.as_ptr()] }
}
