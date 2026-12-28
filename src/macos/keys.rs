//! Чтение клавиатуры и мыши через event tap (только прослушивание) и вызов переключения.
//! Нужно разрешение «Мониторинг ввода».

use std::cell::{Cell, OnceCell};
use std::ffi::c_void;
use std::time::Instant;

use super::ffi::*;
use super::{config, sources};
use crate::tap::Tracker;

pub struct Key {
    pub ini: &'static str,
    pub name: &'static str,
    code: u16,
    /// Бит этой конкретной клавиши во флагах события (NX_DEVICE*KEYMASK).
    mask: u64,
}

const fn key(ini: &'static str, name: &'static str, code: u16, mask: u64) -> Key {
    Key { ini, name, code, mask }
}

pub const KEY_COUNT: usize = 8;
pub const KEYS: [Key; KEY_COUNT] = [
    key("LShift", "Левый Shift", 56, 0x0002),
    key("RShift", "Правый Shift", 60, 0x0004),
    key("LControl", "Левый Control", 59, 0x0001),
    key("RControl", "Правый Control", 62, 0x2000),
    key("LOption", "Левый Option", 58, 0x0020),
    key("ROption", "Правый Option", 61, 0x0040),
    key("LCommand", "Левый Command", 55, 0x0008),
    key("RCommand", "Правый Command", 54, 0x0010),
];

thread_local! {
    static TRACKER: Cell<Tracker> = Cell::new(Tracker::default());
    static TAP: Cell<CFTypeRef> = const { Cell::new(std::ptr::null()) };
    static START: OnceCell<Instant> = const { OnceCell::new() };
}

fn now_ms() -> u32 {
    START.with(|s| s.get_or_init(Instant::now).elapsed().as_millis() as u32)
}

/// Клавиша и направление для события flagsChanged: (индекс в KEYS, отпущена ли).
fn modifier(code: u16, flags: u64) -> Option<(usize, bool)> {
    let i = KEYS.iter().position(|k| k.code == code)?;
    Some((i, flags & KEYS[i].mask == 0))
}

extern "C" fn on_event(_proxy: *mut c_void, kind: u32, event: CGEventRef, _info: *mut c_void) -> CGEventRef {
    if kind == EV_TAP_DISABLED_TIMEOUT || kind == EV_TAP_DISABLED_USER {
        // Система отключила прослушивание: часть событий потеряна — начинаем с чистого состояния.
        TRACKER.with(|t| t.set(Tracker::default()));
        unsafe { CGEventTapEnable(TAP.with(Cell::get), true) };
        return event;
    }
    // Ввод, сымитированный другими программами, не трогаем.
    if unsafe { CGEventGetIntegerValueField(event, FIELD_SOURCE_PID) } != 0 {
        return event;
    }

    let mut tracker = TRACKER.with(Cell::get);
    let mut switch = None;
    match kind {
        EV_FLAGS_CHANGED | EV_KEY_DOWN => {
            let cfg = config::get();
            let code = unsafe { CGEventGetIntegerValueField(event, FIELD_KEYCODE) } as u16;
            let m = if kind == EV_FLAGS_CHANGED { modifier(code, unsafe { CGEventGetFlags(event) }) } else { None };
            let (key, up) = match m {
                Some((k, up)) => (Some(k).filter(|&k| !cfg.lang[k].is_empty()), up),
                None => (None, false), // обычная клавиша, Caps Lock, Fn
            };
            let held = |k: usize| unsafe { CGEventSourceKeyState(HID_SYSTEM_STATE, KEYS[k].code) };
            if let Some(k) = tracker.key(key, up, now_ms(), cfg.hold_ms, held) {
                switch = Some(cfg.lang[k].clone());
            }
        }
        // Прокрутка по инерции идёт и после того, как пальцы убраны, — её не считаем.
        EV_SCROLL if unsafe { CGEventGetIntegerValueField(event, FIELD_SCROLL_MOMENTUM) } != 0 => {}
        _ => tracker.mouse_press(),
    }
    TRACKER.with(|t| t.set(tracker));

    if let Some(lang) = switch {
        // В полях паролей macOS скрывает нажатия букв, и Shift+буква выглядела бы как «тап».
        if unsafe { IsSecureEventInputEnabled() } == 0 {
            sources::switch_to(&lang);
        }
    }
    event
}

pub fn reset() {
    TRACKER.with(|t| t.set(Tracker::default()));
}

pub fn has_access() -> bool {
    unsafe { CGPreflightListenEventAccess() }
}

/// Показывает системный запрос на «Мониторинг ввода» (один раз, дальше — только в настройках).
pub fn request_access() {
    unsafe { CGRequestListenEventAccess() };
}

pub fn running() -> bool {
    !TAP.with(Cell::get).is_null()
}

/// Начинает прослушивание; false — нет разрешения.
pub fn start() -> bool {
    if running() {
        return true;
    }
    if !has_access() {
        return false;
    }
    let mask = [EV_KEY_DOWN, EV_FLAGS_CHANGED, EV_LEFT_DOWN, EV_RIGHT_DOWN, EV_OTHER_DOWN, EV_SCROLL]
        .iter()
        .fold(0u64, |m, e| m | 1 << e);
    unsafe {
        let tap =
            CGEventTapCreate(SESSION_EVENT_TAP, TAIL_APPEND, LISTEN_ONLY, mask, on_event, std::ptr::null_mut());
        if tap.is_null() {
            return false;
        }
        let source = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
        if source.is_null() {
            CFRelease(tap);
            return false;
        }
        TAP.with(|t| t.set(tap));
        CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
        CFRelease(source);
        CGEventTapEnable(tap, true);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifier_direction() {
        // Левый Shift нажат, затем отпущен при зажатом правом.
        assert_eq!(modifier(56, 0x2_0102), Some((0, false)));
        assert_eq!(modifier(56, 0x2_0104), Some((0, true)));
        assert_eq!(modifier(60, 0x2_0104), Some((1, false)));
        assert_eq!(modifier(61, 0x8_0140), Some((5, false)));
        assert_eq!(modifier(57, 0x1_0100), None); // Caps Lock
    }
}
