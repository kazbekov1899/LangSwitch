//! Окно настроек: язык для каждой клавиши, порог удержания, автозапуск.

use std::cell::Cell;
use std::mem::zeroed;

use super::config::{self, Config, HOLD_MAX, HOLD_MIN};
use super::keys::{self, KEY_COUNT, KEY_NAME};
use super::system::{self, Autostart};
use super::util::{from_wide, hinstance, message, scale, w};
use super::win::*;

pub const CLASS: &str = "LangSwitchSettings";

const IDC_COMBO0: i32 = 100;
const IDC_HOLD: i32 = 200;
const IDC_AUTOSTART: i32 = 201;
const IDOK_: i32 = 1;
const IDCANCEL_: i32 = 2;

thread_local! {
    static WND: Cell<HWND> = const { Cell::new(std::ptr::null_mut()) };
    static COMBOS: Cell<[HWND; KEY_COUNT]> = const { Cell::new([std::ptr::null_mut(); KEY_COUNT]) };
    static HOLD: Cell<HWND> = const { Cell::new(std::ptr::null_mut()) };
    static AUTOSTART: Cell<HWND> = const { Cell::new(std::ptr::null_mut()) };
    static AUTOSTART_STATE: Cell<Autostart> = const { Cell::new(Autostart::Off) };
    static FONT: Cell<HFONT> = const { Cell::new(std::ptr::null_mut()) };
    /// Логотип для светлой темы: окно настроек всегда светлое.
    static LOGO: Cell<HICON> = const { Cell::new(std::ptr::null_mut()) };
}

pub fn init(font: HFONT, logo: HICON) {
    FONT.with(|f| f.set(font));
    LOGO.with(|l| l.set(logo));
}

pub fn window() -> HWND {
    WND.with(Cell::get)
}

pub fn close() {
    let h = window();
    if !h.is_null() {
        unsafe { DestroyWindow(h) };
    }
}

pub fn show() {
    unsafe {
        let existing = window();
        if !existing.is_null() {
            ShowWindow(existing, SW_RESTORE);
            SetForegroundWindow(existing);
            return;
        }
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let ex = WS_EX_CONTROLPARENT;
        let mut rc = RECT { left: 0, top: 0, right: scale(456), bottom: scale(414) };
        AdjustWindowRectEx(&mut rc, style, 0, ex);
        let (wd, ht) = (rc.right - rc.left, rc.bottom - rc.top);

        let mut wa: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0);
        let h = CreateWindowExW(
            ex,
            w(CLASS).as_ptr(),
            w("LangSwitch — настройки").as_ptr(),
            style,
            wa.left + (wa.right - wa.left - wd) / 2,
            wa.top + (wa.bottom - wa.top - ht) / 2,
            wd,
            ht,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance(),
            std::ptr::null(),
        );
        WND.with(|c| c.set(h));
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
    }
}

fn ctl(parent: HWND, class: &str, text: &str, style: u32, ex: u32, x: i32, y: i32, wd: i32, ht: i32, id: i32) -> HWND {
    unsafe {
        let c = CreateWindowExW(
            ex,
            w(class).as_ptr(),
            w(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            scale(x),
            scale(y),
            scale(wd),
            scale(ht),
            parent,
            id as isize as _,
            hinstance(),
            std::ptr::null(),
        );
        SendMessageW(c, WM_SETFONT, FONT.with(Cell::get) as WPARAM, 0);
        c
    }
}

fn lang_name(id: u16) -> String {
    let mut buf = [0u16; 128];
    // LOCALE_SLOCALIZEDDISPLAYNAME = 2
    let n = unsafe { GetLocaleInfoW(id as u32, 2, buf.as_mut_ptr(), buf.len() as i32) };
    if n > 0 { from_wide(&buf) } else { format!("Язык {id:04X}") }
}

fn combo_add(cb: HWND, text: &str, data: u16) -> isize {
    unsafe {
        let idx = SendMessageW(cb, CB_ADDSTRING, 0, w(text).as_ptr() as LPARAM);
        SendMessageW(cb, CB_SETITEMDATA, idx as WPARAM, data as LPARAM);
        idx
    }
}

fn fill_combo(cb: HWND, current: u16) {
    let mut sel = combo_add(cb, "— не использовать —", 0);
    let installed = keys::installed_languages();
    for &id in &installed {
        let idx = combo_add(cb, &lang_name(id), id);
        if id == current {
            sel = idx;
        }
    }
    if current != 0 && !installed.contains(&current) {
        sel = combo_add(cb, &format!("{} (не установлен)", lang_name(current)), current);
    }
    unsafe { SendMessageW(cb, CB_SETCURSEL, sel as WPARAM, 0) };
}

fn autostart_caption() -> &'static str {
    if system::is_elevated() {
        "Запускать вместе с Windows (с правами администратора)"
    } else {
        "Запускать вместе с Windows"
    }
}

fn on_create(h: HWND) {
    let cfg = config::get();
    ctl(h, "STATIC", "Клавиша", 0, 0, 128, 16, 110, 18, -1);
    ctl(h, "STATIC", "Язык при коротком нажатии", 0, 0, 244, 16, 200, 18, -1);
    let mut combos = [std::ptr::null_mut(); KEY_COUNT];
    for (i, cb) in combos.iter_mut().enumerate() {
        let y = 40 + i as i32 * 30;
        ctl(h, "STATIC", KEY_NAME[i], SS_CENTERIMAGE as u32, 0, 128, y, 110, 24, -1);
        *cb = ctl(
            h,
            "COMBOBOX",
            "",
            (CBS_DROPDOWNLIST as u32) | WS_TABSTOP | WS_VSCROLL,
            0,
            244,
            y,
            196,
            240,
            IDC_COMBO0 + i as i32,
        );
        fill_combo(*cb, cfg.lang[i]);
    }
    COMBOS.with(|c| c.set(combos));

    ctl(h, "STATIC", "Порог удержания, мс:", SS_CENTERIMAGE as u32, 0, 128, 232, 150, 24, -1);
    let hold = ctl(
        h,
        "EDIT",
        &cfg.hold_ms.to_string(),
        WS_TABSTOP | (ES_NUMBER as u32) | (ES_AUTOHSCROLL as u32),
        WS_EX_CLIENTEDGE,
        284,
        232,
        70,
        24,
        IDC_HOLD,
    );
    unsafe { SendMessageW(hold, EM_LIMITTEXT, 4, 0) };
    HOLD.with(|c| c.set(hold));

    let state = system::autostart();
    AUTOSTART_STATE.with(|c| c.set(state));
    let auto = ctl(h, "BUTTON", autostart_caption(), (BS_AUTOCHECKBOX as u32) | WS_TABSTOP, 0, 16, 268, 424, 24, IDC_AUTOSTART);
    unsafe { SendMessageW(auto, BM_SETCHECK, (state != Autostart::Off) as WPARAM, 0) };
    AUTOSTART.with(|c| c.set(auto));

    ctl(
        h,
        "STATIC",
        "Короткое нажатие клавиши включает выбранный язык. \
         Удержание или сочетание с другой клавишей или кнопкой мыши — обычная работа клавиши.",
        0,
        0,
        16,
        302,
        424,
        54,
        -1,
    );
    ctl(h, "BUTTON", "OK", (BS_DEFPUSHBUTTON as u32) | WS_TABSTOP, 0, 254, 370, 90, 28, IDOK_);
    ctl(h, "BUTTON", "Отмена", (BS_PUSHBUTTON as u32) | WS_TABSTOP, 0, 350, 370, 90, 28, IDCANCEL_);
    unsafe { SetFocus(combos[0]) };
}

fn apply(h: HWND) {
    unsafe {
        let hold = HOLD.with(Cell::get);
        let mut buf = [0u16; 16];
        GetWindowTextW(hold, buf.as_mut_ptr(), buf.len() as i32);
        let ms: u32 = from_wide(&buf).trim().parse().unwrap_or(0);
        if !(HOLD_MIN..=HOLD_MAX).contains(&ms) {
            message(h, &format!("Порог удержания должен быть от {HOLD_MIN} до {HOLD_MAX} мс."), MB_ICONWARNING);
            SetFocus(hold);
            return;
        }

        let mut cfg = Config { hold_ms: ms, lang: [0; KEY_COUNT] };
        for (i, &cb) in COMBOS.with(Cell::get).iter().enumerate() {
            let sel = SendMessageW(cb, CB_GETCURSEL, 0, 0);
            cfg.lang[i] = SendMessageW(cb, CB_GETITEMDATA, sel as WPARAM, 0) as u16;
        }
        config::set(cfg);
        keys::reset();
        if !config::save(&cfg) {
            message(
                h,
                "Настройки применены, но не сохранены: нет доступа на запись в папку программы.",
                MB_ICONWARNING,
            );
        }

        let want = SendMessageW(AUTOSTART.with(Cell::get), BM_GETCHECK, 0, 0) == BST_CHECKED as isize;
        let was = AUTOSTART_STATE.with(Cell::get) != Autostart::Off;
        if want != was {
            if let Err(e) = system::set_autostart(want) {
                message(h, &e, MB_ICONWARNING);
                return;
            }
        }
        DestroyWindow(h);
    }
}

fn paint(h: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(h, &mut ps);
        let logo = LOGO.with(Cell::get);
        if !logo.is_null() {
            let s = scale(96);
            DrawIconEx(dc, scale(16), scale(16), logo, s, s, 0, std::ptr::null_mut(), DI_NORMAL);
        }
        EndPaint(h, &ps);
    }
}

pub unsafe extern "system" fn wnd_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_CREATE => {
            on_create(h);
            0
        }
        WM_PAINT => {
            paint(h);
            0
        }
        WM_COMMAND => match (wp & 0xFFFF) as i32 {
            IDOK_ => {
                apply(h);
                0
            }
            IDCANCEL_ => {
                DestroyWindow(h);
                0
            }
            _ => DefWindowProcW(h, m, wp, lp),
        },
        WM_CLOSE => {
            DestroyWindow(h);
            0
        }
        WM_DESTROY => {
            WND.with(|c| c.set(std::ptr::null_mut()));
            0
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}
