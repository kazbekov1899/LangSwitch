//! Объявления C API macOS (CoreGraphics, Carbon, CoreFoundation), которые использует LangSwitch.

#![allow(non_upper_case_globals)]

use std::ffi::{c_char, c_void};

pub type CFTypeRef = *const c_void;
pub type CGEventRef = *mut c_void;
pub type TapCallback = extern "C" fn(*mut c_void, u32, CGEventRef, *mut c_void) -> CGEventRef;

pub const UTF8: u32 = 0x0800_0100;

// Типы событий CGEventType.
pub const EV_LEFT_DOWN: u32 = 1;
pub const EV_RIGHT_DOWN: u32 = 3;
pub const EV_KEY_DOWN: u32 = 10;
pub const EV_FLAGS_CHANGED: u32 = 12;
pub const EV_SCROLL: u32 = 22;
pub const EV_OTHER_DOWN: u32 = 25;
pub const EV_TAP_DISABLED_TIMEOUT: u32 = 0xFFFF_FFFE;
pub const EV_TAP_DISABLED_USER: u32 = 0xFFFF_FFFF;

// Поля CGEventField.
pub const FIELD_KEYCODE: u32 = 9;
pub const FIELD_SOURCE_PID: u32 = 41;
pub const FIELD_SCROLL_MOMENTUM: u32 = 123;

pub const SESSION_EVENT_TAP: u32 = 1;
pub const TAIL_APPEND: u32 = 1;
pub const LISTEN_ONLY: u32 = 1;
pub const HID_SYSTEM_STATE: i32 = 1;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    pub fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        mask: u64,
        callback: TapCallback,
        info: *mut c_void,
    ) -> CFTypeRef;
    pub fn CGEventTapEnable(tap: CFTypeRef, enable: bool);
    pub fn CGEventGetFlags(event: CGEventRef) -> u64;
    pub fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    pub fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    pub fn CGPreflightListenEventAccess() -> bool;
    pub fn CGRequestListenEventAccess() -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub static kCFRunLoopCommonModes: CFTypeRef;
    pub fn CFMachPortCreateRunLoopSource(alloc: CFTypeRef, port: CFTypeRef, order: isize) -> CFTypeRef;
    pub fn CFRunLoopGetMain() -> CFTypeRef;
    pub fn CFRunLoopAddSource(rl: CFTypeRef, source: CFTypeRef, mode: CFTypeRef);
    pub fn CFRelease(cf: CFTypeRef);
    pub fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> u8;
    pub fn CFArrayGetCount(array: CFTypeRef) -> isize;
    pub fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> CFTypeRef;
    pub fn CFBooleanGetValue(b: CFTypeRef) -> u8;
    pub fn CFStringGetCString(s: CFTypeRef, buf: *mut c_char, size: isize, encoding: u32) -> u8;
}

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    pub static kTISPropertyInputSourceCategory: CFTypeRef;
    pub static kTISCategoryKeyboardInputSource: CFTypeRef;
    pub static kTISPropertyInputSourceIsSelectCapable: CFTypeRef;
    pub static kTISPropertyInputSourceID: CFTypeRef;
    pub static kTISPropertyLocalizedName: CFTypeRef;
    pub static kTISPropertyInputSourceLanguages: CFTypeRef;
    pub fn TISCreateInputSourceList(filter: CFTypeRef, include_all: u8) -> CFTypeRef;
    pub fn TISCopyCurrentKeyboardInputSource() -> CFTypeRef;
    pub fn TISGetInputSourceProperty(source: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
    pub fn TISSelectInputSource(source: CFTypeRef) -> i32;
    pub fn IsSecureEventInputEnabled() -> u8;
}
