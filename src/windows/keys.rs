//! Чтение клавиатуры/мыши через Raw Input, распознавание «тапа» модификатора
//! и переключение языка в активном окне.

use std::cell::Cell;
use std::mem::{size_of, zeroed};

use super::config;
use crate::tap::Tracker;
use super::util::from_wide;
use super::win::*;

pub const KEY_COUNT: usize = 6;
pub const KEY_INI: [&str; KEY_COUNT] = ["LShift", "RShift", "LControl", "RControl", "LAlt", "RAlt"];
pub const KEY_NAME: [&str; KEY_COUNT] =
    ["Левый Shift", "Правый Shift", "Левый Ctrl", "Правый Ctrl", "Левый Alt", "Правый Alt"];
/// Виртуальные коды для GetAsyncKeyState: VK_LSHIFT … VK_RMENU.
const KEY_VK: [i32; KEY_COUNT] = [0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5];

const RI_KEY_BREAK: u16 = 1;
const RI_KEY_E0: u16 = 2;
/// Нажатия кнопок мыши и колесо (RI_MOUSE_*_DOWN, WHEEL, HWHEEL).
const MOUSE_PRESS_MASK: u16 = 0x0001 | 0x0004 | 0x0010 | 0x0040 | 0x0100 | 0x0400 | 0x0800;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyClass {
    /// Одна из шести отслеживаемых клавиш (индекс в KEY_*).
    Mod(usize),
    /// «Фальшивый» Shift, который клавиатура шлёт вокруг стрелок/Home/End при NumLock.
    FakeShift,
    Other,
}

pub fn classify(vkey: u16, make_code: u16, flags: u16) -> KeyClass {
    let e0 = flags & RI_KEY_E0 != 0;
    match vkey {
        0x10 | 0xA0 | 0xA1 => match (make_code, e0) {
            (0x2A | 0x36, true) => KeyClass::FakeShift,
            (0x2A, false) => KeyClass::Mod(0),
            (0x36, false) => KeyClass::Mod(1),
            _ => KeyClass::Other,
        },
        0x11 | 0xA2 | 0xA3 => KeyClass::Mod(if e0 { 3 } else { 2 }),
        0x12 | 0xA4 | 0xA5 => KeyClass::Mod(if e0 { 5 } else { 4 }),
        _ => KeyClass::Other,
    }
}

thread_local! {
    static TRACKER: Cell<Tracker> = Cell::new(Tracker::default());
}

pub fn reset() {
    TRACKER.with(|t| t.set(Tracker::default()));
}

pub fn register_raw_input(hwnd: HWND) -> bool {
    let devices = [
        RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x06, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd }, // клавиатура
        RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd }, // мышь
    ];
    unsafe { RegisterRawInputDevices(devices.as_ptr(), devices.len() as u32, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
}

/// Обработка WM_INPUT. Возвращает язык, на который нужно переключиться.
pub fn on_raw_input(h: HRAWINPUT) -> Option<u16> {
    let mut ri: RAWINPUT = unsafe { zeroed() };
    let mut size = size_of::<RAWINPUT>() as u32;
    let got = unsafe {
        GetRawInputData(h, RID_INPUT, &mut ri as *mut _ as *mut _, &mut size, size_of::<RAWINPUTHEADER>() as u32)
    };
    if got == u32::MAX {
        return None;
    }
    // hDevice == NULL — ввод, сымитированный программами (SendInput); его не трогаем.
    if ri.header.hDevice.is_null() {
        return None;
    }

    let mut tracker = TRACKER.with(Cell::get);
    let mut result = None;

    if ri.header.dwType == RIM_TYPEMOUSE {
        let flags = unsafe { ri.data.mouse.usButtonFlags };
        if flags & MOUSE_PRESS_MASK != 0 {
            tracker.mouse_press();
        }
    } else if ri.header.dwType == RIM_TYPEKEYBOARD {
        let kb = unsafe { ri.data.keyboard };
        if kb.VKey == 0xFF {
            return None; // служебные коды (часть последовательностей Pause и т. п.)
        }
        let cfg = config::get();
        let key = match classify(kb.VKey, kb.MakeCode, kb.Flags) {
            KeyClass::FakeShift => return None,
            KeyClass::Mod(k) if cfg.lang[k] != 0 => Some(k),
            _ => None, // клавиша без назначенного языка — обычная клавиша
        };
        let up = kb.Flags & RI_KEY_BREAK != 0;
        let now = unsafe { GetMessageTime() } as u32;
        let held = |k: usize| unsafe { GetAsyncKeyState(KEY_VK[k]) } as u16 & 0x8000 != 0;
        if let Some(k) = tracker.key(key, up, now, cfg.hold_ms, held) {
            result = Some(cfg.lang[k]);
        }
    }

    TRACKER.with(|t| t.set(tracker));
    result
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SwitchResult {
    Switched,
    AlreadyActive,
    NoWindow,
    /// Язык не установлен в системе.
    NotInstalled,
    /// Окно запущено с более высокими правами (UIPI не пропускает сообщение).
    AccessDenied,
}

fn langid(hkl: HKL) -> u16 {
    (hkl as usize & 0xFFFF) as u16
}

pub fn installed_layouts() -> Vec<HKL> {
    unsafe {
        let n = GetKeyboardLayoutList(0, std::ptr::null_mut());
        let mut list = vec![std::ptr::null_mut(); n.max(0) as usize];
        let n = GetKeyboardLayoutList(list.len() as i32, list.as_mut_ptr());
        list.truncate(n.max(0) as usize);
        list
    }
}

/// Уникальные языки установленных раскладок, в порядке системного списка.
pub fn installed_languages() -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for hkl in installed_layouts() {
        let id = langid(hkl);
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

pub fn switch_to(lang: u16) -> SwitchResult {
    unsafe {
        // Фокус активного потока: работает и для UWP-окон, где окно-рамка
        // принадлежит ApplicationFrameHost, а поле ввода — другому процессу.
        let mut gti: GUITHREADINFO = zeroed();
        gti.cbSize = size_of::<GUITHREADINFO>() as u32;
        let fg = GetForegroundWindow();
        let target = if GetGUIThreadInfo(0, &mut gti) != 0 && !gti.hwndFocus.is_null() {
            gti.hwndFocus
        } else if !gti.hwndActive.is_null() {
            gti.hwndActive
        } else {
            fg
        };
        if target.is_null() {
            return SwitchResult::NoWindow;
        }

        // У консоли (conhost) раскладка потока окна не отражает раскладку ввода,
        // поэтому для неё проверку «уже включено» не делаем.
        let mut cls = [0u16; 64];
        GetClassNameW(fg, cls.as_mut_ptr(), cls.len() as i32);
        let console = from_wide(&cls) == "ConsoleWindowClass";

        let tid = GetWindowThreadProcessId(target, std::ptr::null_mut());
        let current = GetKeyboardLayout(tid);
        if !console && langid(current) == lang {
            return SwitchResult::AlreadyActive;
        }

        let layouts = installed_layouts();
        // Если у языка несколько раскладок и текущая уже его — оставляем её.
        let hkl = if langid(current) == lang {
            Some(current)
        } else {
            layouts.iter().copied().find(|&h| langid(h) == lang)
        };
        let Some(hkl) = hkl else {
            return SwitchResult::NotInstalled;
        };

        if PostMessageW(target, WM_INPUTLANGCHANGEREQUEST, 0, hkl as isize) != 0 {
            SwitchResult::Switched
        } else if GetLastError() == ERROR_ACCESS_DENIED {
            SwitchResult::AccessDenied
        } else {
            SwitchResult::NoWindow
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification() {
        assert_eq!(classify(0x10, 0x2A, 0), KeyClass::Mod(0));
        assert_eq!(classify(0x10, 0x36, 0), KeyClass::Mod(1));
        assert_eq!(classify(0x10, 0x2A, RI_KEY_E0), KeyClass::FakeShift);
        assert_eq!(classify(0x11, 0x1D, 0), KeyClass::Mod(2));
        assert_eq!(classify(0x11, 0x1D, RI_KEY_E0), KeyClass::Mod(3));
        assert_eq!(classify(0x12, 0x38, 0), KeyClass::Mod(4));
        assert_eq!(classify(0x12, 0x38, RI_KEY_E0), KeyClass::Mod(5));
        assert_eq!(classify(0x41, 0x1E, 0), KeyClass::Other);
    }
}
