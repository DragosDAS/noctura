//! Funcțiile din libmpv pe care le folosim, scrise de mână după `mpv/client.h` și
//! `mpv/render.h`. Sunt puține, deci nu merită un crate întreg de legături.
//! Le apelează doar fișierele `player_mpv*.rs`, care le ascund în
//! spatele unor funcții sigure. libmpv e LGPL, deci o legăm dinamic.

use std::ffi::{c_char, c_double, c_int, c_void};

/// Obiectele mpv sunt opace: le ținem doar ca pointeri.
#[repr(C)]
pub struct MpvHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MpvRenderContext {
    _private: [u8; 0],
}

/// Un parametru pentru randare: tipul lui și un pointer la valoare.
#[repr(C)]
pub struct MpvRenderParam {
    pub kind: c_int,
    pub data: *mut c_void,
}

/// Un eveniment din coada mpv (`mpv_event`); `event_id` 0 = niciunul.
#[repr(C)]
pub struct MpvEvent {
    pub event_id: c_int,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

/// Valoarea nouă a unei proprietăți urmărite (`mpv_event_property`).
#[repr(C)]
pub struct MpvEventProperty {
    pub name: *const c_char,
    pub format: c_int,
    pub data: *mut c_void,
}

/// Din `mpv_event_id`: s-a schimbat o proprietate urmărită.
pub const EVENT_PROPERTY_CHANGE: c_int = 22;

/// Din `mpv_format`: valoarea citită e text (`char*`, eliberat cu `mpv_free`),
/// un da/nu (`c_int`), un `f64` sau un `i64`.
pub const FORMAT_STRING: c_int = 1;
pub const FORMAT_FLAG: c_int = 3;
pub const FORMAT_INT64: c_int = 4;
pub const FORMAT_DOUBLE: c_int = 5;

/// Din `mpv_render_param_type`.
pub const PARAM_END: c_int = 0;
pub const PARAM_API_TYPE: c_int = 1;
pub const PARAM_OPENGL_INIT_PARAMS: c_int = 2;
pub const PARAM_OPENGL_FBO: c_int = 3;
pub const PARAM_FLIP_Y: c_int = 4;
pub const PARAM_DEPTH: c_int = 5;
pub const PARAM_BLOCK_FOR_TARGET_TIME: c_int = 12;
pub const PARAM_SW_SIZE: c_int = 17;
pub const PARAM_SW_FORMAT: c_int = 18;
pub const PARAM_SW_STRIDE: c_int = 19;
pub const PARAM_SW_POINTER: c_int = 20;

/// Pentru randarea OpenGL (`mpv/render_gl.h`): cum află mpv funcțiile OpenGL…
#[repr(C)]
pub struct MpvOpenglInitParams {
    pub get_proc_address: extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void,
    pub get_proc_address_ctx: *mut c_void,
}

/// …și în ce framebuffer desenează.
#[repr(C)]
pub struct MpvOpenglFbo {
    pub fbo: c_int,
    pub w: c_int,
    pub h: c_int,
    pub internal_format: c_int,
}

/// Din `mpv_render_update_flag`: e gata un cadru nou de desenat.
pub const UPDATE_FRAME: u64 = 1;

pub type UpdateFn = extern "C" fn(ctx: *mut c_void);

#[link(name = "mpv")]
unsafe extern "C" {
    pub fn mpv_create() -> *mut MpvHandle;
    pub fn mpv_initialize(ctx: *mut MpvHandle) -> c_int;
    pub fn mpv_terminate_destroy(ctx: *mut MpvHandle);
    pub fn mpv_set_option_string(
        ctx: *mut MpvHandle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    pub fn mpv_set_property_string(
        ctx: *mut MpvHandle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    pub fn mpv_get_property(
        ctx: *mut MpvHandle,
        name: *const c_char,
        format: c_int,
        data: *mut c_void,
    ) -> c_int;
    pub fn mpv_free(data: *mut c_void);
    pub fn mpv_command(ctx: *mut MpvHandle, args: *mut *const c_char) -> c_int;
    pub fn mpv_wait_event(ctx: *mut MpvHandle, timeout: c_double) -> *const MpvEvent;
    pub fn mpv_observe_property(
        ctx: *mut MpvHandle,
        reply_userdata: u64,
        name: *const c_char,
        format: c_int,
    ) -> c_int;

    pub fn mpv_render_context_create(
        res: *mut *mut MpvRenderContext,
        mpv: *mut MpvHandle,
        params: *mut MpvRenderParam,
    ) -> c_int;
    pub fn mpv_render_context_set_update_callback(
        ctx: *mut MpvRenderContext,
        callback: UpdateFn,
        callback_ctx: *mut c_void,
    );
    pub fn mpv_render_context_update(ctx: *mut MpvRenderContext) -> u64;
    pub fn mpv_render_context_render(
        ctx: *mut MpvRenderContext,
        params: *mut MpvRenderParam,
    ) -> c_int;
    pub fn mpv_render_context_free(ctx: *mut MpvRenderContext);
}
