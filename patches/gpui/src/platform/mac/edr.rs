//! Noctura patch: CoreGraphics pieces of the EDR layer for HDR video (see
//! `MetalRenderer::set_extended_dynamic_range`). They live here, not in
//! `metal_renderer.rs`, because build.rs runs cbindgen over that file and copies
//! its extern declarations into the Metal shader header, where they don't compile.

use std::{ffi::c_void, ptr};

use objc::{msg_send, sel, sel_impl};

/// `kCVPixelFormatType_64RGBAHalf` ('RGhA'): the half-float pixel buffers a video
/// player fills with HDR frames.
pub(crate) const PIXEL_FORMAT_RGBA_HALF: u32 = 0x5247_6841;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    static kCGColorSpaceExtendedDisplayP3: *const c_void;
    fn CGColorSpaceCreateWithName(name: *const c_void) -> *mut c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
}

/// Extended Display P3 for an EDR layer; no color space otherwise, as upstream.
pub(crate) fn set_layer_color_space(layer: &metal::MetalLayerRef, extended: bool) {
    unsafe {
        let color_space = match extended {
            true => CGColorSpaceCreateWithName(kCGColorSpaceExtendedDisplayP3),
            false => ptr::null_mut(),
        };
        let _: () = msg_send![layer, setColorspace: color_space];
        if !color_space.is_null() {
            CGColorSpaceRelease(color_space);
        }
    }
}
