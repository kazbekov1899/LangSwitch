//! Минимальные объявления Win32 API, которые использует LangSwitch.
//! Без внешних crate: собирается и MSVC-, и GNU-тулчейном без дополнительных утилит.

#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms, dead_code)]

use core::ffi::c_void;

pub type BOOL = i32;
pub type HANDLE = *mut c_void;
pub type HWND = HANDLE;
pub type HINSTANCE = HANDLE;
pub type HMENU = HANDLE;
pub type HICON = HANDLE;
pub type HCURSOR = HANDLE;
pub type HBRUSH = HANDLE;
pub type HFONT = HANDLE;
pub type HBITMAP = HANDLE;
pub type HGDIOBJ = HANDLE;
pub type HDC = HANDLE;
pub type HKL = HANDLE;
pub type HKEY = HANDLE;
pub type HRAWINPUT = HANDLE;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type PCWSTR = *const u16;
pub type PWSTR = *mut u16;
pub type WNDPROC = Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>;

// ---------- структуры ----------

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
    pub lPrivate: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: PCWSTR,
    pub lpszClassName: PCWSTR,
    pub hIconSm: HICON,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUITHREADINFO {
    pub cbSize: u32,
    pub flags: u32,
    pub hwndActive: HWND,
    pub hwndFocus: HWND,
    pub hwndCapture: HWND,
    pub hwndMenuOwner: HWND,
    pub hwndMoveSize: HWND,
    pub hwndCaret: HWND,
    pub rcCaret: RECT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUTDEVICE {
    pub usUsagePage: u16,
    pub usUsage: u16,
    pub dwFlags: u32,
    pub hwndTarget: HWND,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUTHEADER {
    pub dwType: u32,
    pub dwSize: u32,
    pub hDevice: HANDLE,
    pub wParam: WPARAM,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWMOUSE {
    pub usFlags: u16,
    pub _pad: u16,
    pub usButtonFlags: u16,
    pub usButtonData: u16,
    pub ulRawButtons: u32,
    pub lLastX: i32,
    pub lLastY: i32,
    pub ulExtraInformation: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWKEYBOARD {
    pub MakeCode: u16,
    pub Flags: u16,
    pub Reserved: u16,
    pub VKey: u16,
    pub Message: u32,
    pub ExtraInformation: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union RAWINPUT_DATA {
    pub mouse: RAWMOUSE,
    pub keyboard: RAWKEYBOARD,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUT {
    pub header: RAWINPUTHEADER,
    pub data: RAWINPUT_DATA,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAP {
    pub bmType: i32,
    pub bmWidth: i32,
    pub bmHeight: i32,
    pub bmWidthBytes: i32,
    pub bmPlanes: u16,
    pub bmBitsPixel: u16,
    pub bmBits: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LOGFONTW {
    pub lfHeight: i32,
    pub lfWidth: i32,
    pub lfEscapement: i32,
    pub lfOrientation: i32,
    pub lfWeight: i32,
    pub lfItalic: u8,
    pub lfUnderline: u8,
    pub lfStrikeOut: u8,
    pub lfCharSet: u8,
    pub lfOutPrecision: u8,
    pub lfClipPrecision: u8,
    pub lfQuality: u8,
    pub lfPitchAndFamily: u8,
    pub lfFaceName: [u16; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NONCLIENTMETRICSW {
    pub cbSize: u32,
    pub iBorderWidth: i32,
    pub iScrollWidth: i32,
    pub iScrollHeight: i32,
    pub iCaptionWidth: i32,
    pub iCaptionHeight: i32,
    pub lfCaptionFont: LOGFONTW,
    pub iSmCaptionWidth: i32,
    pub iSmCaptionHeight: i32,
    pub lfSmCaptionFont: LOGFONTW,
    pub iMenuWidth: i32,
    pub iMenuHeight: i32,
    pub lfMenuFont: LOGFONTW,
    pub lfStatusFont: LOGFONTW,
    pub lfMessageFont: LOGFONTW,
    pub iPaddedBorderWidth: i32,
}

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: u32,
    pub dwICC: u32,
}

#[repr(C)]
pub struct TOKEN_ELEVATION {
    pub TokenIsElevated: u32,
}

// ---------- константы ----------

pub const ERROR_ACCESS_DENIED: u32 = 5;
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const WAIT_OBJECT_0: u32 = 0;
pub const WAIT_ABANDONED: u32 = 0x80;

pub const WM_NULL: u32 = 0x0000;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_INPUTLANGCHANGEREQUEST: u32 = 0x0050;
pub const WM_CONTEXTMENU: u32 = 0x007B;
pub const WM_INPUT: u32 = 0x00FF;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const MSGFLT_ALLOW: u32 = 1;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_APP: u32 = 0x8000;

pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;
pub const WS_EX_CONTROLPARENT: u32 = 0x0001_0000;

pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;

pub const SS_CENTERIMAGE: u32 = 0x0200;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const ES_NUMBER: u32 = 0x2000;
pub const EM_LIMITTEXT: u32 = 0x00C5;
pub const BS_PUSHBUTTON: u32 = 0;
pub const BS_DEFPUSHBUTTON: u32 = 1;
pub const BS_AUTOCHECKBOX: u32 = 3;
pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const BST_CHECKED: isize = 1;
pub const CBS_DROPDOWNLIST: u32 = 3;
pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_SETCURSEL: u32 = 0x014E;
pub const CB_GETITEMDATA: u32 = 0x0150;
pub const CB_SETITEMDATA: u32 = 0x0151;

pub const MB_ICONERROR: u32 = 0x10;
pub const MB_ICONWARNING: u32 = 0x30;

pub const MF_STRING: u32 = 0;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_RETURNCMD: u32 = 0x0100;

pub const SPI_GETNONCLIENTMETRICS: u32 = 0x0029;
pub const SPI_GETWORKAREA: u32 = 0x0030;

pub const SM_CXICON: i32 = 11;
pub const SM_CYICON: i32 = 12;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;

pub const IMAGE_ICON: u32 = 1;
pub const DI_NORMAL: u32 = 0x0003;
pub const IDC_ARROW: PCWSTR = 32512 as PCWSTR;

pub const COLOR_BTNFACE: u32 = 15;
pub const LOGPIXELSY: i32 = 90;
pub const HALFTONE: i32 = 4;
pub const SRCCOPY: u32 = 0x00CC_0020;

pub const ICC_STANDARD_CLASSES: u32 = 0x4000;

pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 0x01;
pub const NIF_ICON: u32 = 0x02;
pub const NIF_TIP: u32 = 0x04;
pub const NIF_INFO: u32 = 0x10;
pub const NIIF_WARNING: u32 = 0x02;

pub const RID_INPUT: u32 = 0x1000_0003;
pub const RIM_TYPEMOUSE: u32 = 0;
pub const RIM_TYPEKEYBOARD: u32 = 1;
pub const RIDEV_INPUTSINK: u32 = 0x0100;

pub const TOKEN_QUERY: u32 = 0x0008;
pub const TOKEN_ELEVATION_CLASS: i32 = 20; // TokenElevation

pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as i32 as isize as HKEY;
pub const REG_SZ: u32 = 1;
pub const RRF_RT_REG_SZ: u32 = 0x0002;
pub const RRF_RT_REG_DWORD: u32 = 0x0010;

// ---------- функции ----------

#[link(name = "user32")]
extern "system" {
    pub fn AdjustWindowRectEx(rect: *mut RECT, style: u32, menu: BOOL, ex_style: u32) -> BOOL;
    pub fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: PCWSTR) -> BOOL;
    pub fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    pub fn ChangeWindowMessageFilterEx(hwnd: HWND, msg: u32, action: u32, info: *mut c_void) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    pub fn SetTimer(hwnd: HWND, id: usize, ms: u32, func: *const c_void) -> usize;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: PCWSTR,
        name: PCWSTR,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        inst: HINSTANCE,
        param: *const c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    pub fn DestroyMenu(menu: HMENU) -> BOOL;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    pub fn DrawIconEx(
        dc: HDC,
        x: i32,
        y: i32,
        icon: HICON,
        w: i32,
        h: i32,
        step: u32,
        brush: HBRUSH,
        flags: u32,
    ) -> BOOL;
    pub fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> BOOL;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetClassNameW(hwnd: HWND, buf: PWSTR, len: i32) -> i32;
    pub fn GetCursorPos(pt: *mut POINT) -> BOOL;
    pub fn GetDC(hwnd: HWND) -> HDC;
    pub fn GetForegroundWindow() -> HWND;
    pub fn GetGUIThreadInfo(thread: u32, info: *mut GUITHREADINFO) -> BOOL;
    pub fn GetKeyboardLayout(thread: u32) -> HKL;
    pub fn GetKeyboardLayoutList(n: i32, list: *mut HKL) -> i32;
    pub fn GetMessageTime() -> i32;
    pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> BOOL;
    pub fn GetRawInputData(h: HRAWINPUT, cmd: u32, data: *mut c_void, size: *mut u32, header_size: u32) -> u32;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn GetWindowTextW(hwnd: HWND, buf: PWSTR, len: i32) -> i32;
    pub fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    pub fn IsDialogMessageW(dlg: HWND, msg: *const MSG) -> BOOL;
    pub fn LoadCursorW(inst: HINSTANCE, name: PCWSTR) -> HCURSOR;
    pub fn LoadImageW(inst: HINSTANCE, name: PCWSTR, kind: u32, cx: i32, cy: i32, flags: u32) -> HANDLE;
    pub fn MessageBoxW(hwnd: HWND, text: PCWSTR, caption: PCWSTR, style: u32) -> i32;
    pub fn PostMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> BOOL;
    pub fn PostQuitMessage(code: i32);
    pub fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    pub fn RegisterRawInputDevices(devices: *const RAWINPUTDEVICE, n: u32, size: u32) -> BOOL;
    pub fn RegisterWindowMessageW(name: PCWSTR) -> u32;
    pub fn ReleaseDC(hwnd: HWND, dc: HDC) -> i32;
    pub fn SendMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn SetMenuDefaultItem(menu: HMENU, item: u32, by_pos: u32) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    pub fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, ini: u32) -> BOOL;
    pub fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rc: *const RECT) -> BOOL;
    pub fn TranslateMessage(msg: *const MSG) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: HDC) -> HDC;
    pub fn CreateFontIndirectW(lf: *const LOGFONTW) -> HFONT;
    pub fn DeleteDC(dc: HDC) -> BOOL;
    pub fn GetDeviceCaps(dc: HDC, index: i32) -> i32;
    pub fn GetObjectW(h: HGDIOBJ, size: i32, out: *mut c_void) -> i32;
    pub fn SelectObject(dc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn SetBrushOrgEx(dc: HDC, x: i32, y: i32, old: *mut POINT) -> BOOL;
    pub fn SetStretchBltMode(dc: HDC, mode: i32) -> i32;
    pub fn StretchBlt(
        dst: HDC,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: HDC,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        rop: u32,
    ) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn CreateMutexW(attrs: *const c_void, initial_owner: BOOL, name: PCWSTR) -> HANDLE;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn GetLocaleInfoW(locale: u32, kind: u32, buf: PWSTR, len: i32) -> i32;
    pub fn GetModuleFileNameW(module: HINSTANCE, buf: PWSTR, len: u32) -> u32;
    pub fn GetModuleHandleW(name: PCWSTR) -> HINSTANCE;
    pub fn GetPrivateProfileIntW(app: PCWSTR, key: PCWSTR, default: i32, file: PCWSTR) -> u32;
    pub fn GetPrivateProfileStringW(app: PCWSTR, key: PCWSTR, default: PCWSTR, buf: PWSTR, len: u32, file: PCWSTR) -> u32;
    pub fn SetProcessWorkingSetSize(process: HANDLE, min: usize, max: usize) -> BOOL;
    pub fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    pub fn WritePrivateProfileStringW(app: PCWSTR, key: PCWSTR, value: PCWSTR, file: PCWSTR) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn GetTokenInformation(token: HANDLE, class: i32, info: *mut c_void, len: u32, ret: *mut u32) -> BOOL;
    pub fn OpenProcessToken(process: HANDLE, access: u32, token: *mut HANDLE) -> BOOL;
    pub fn RegDeleteKeyValueW(key: HKEY, subkey: PCWSTR, value: PCWSTR) -> i32;
    pub fn RegGetValueW(
        key: HKEY,
        subkey: PCWSTR,
        value: PCWSTR,
        flags: u32,
        kind: *mut u32,
        data: *mut c_void,
        size: *mut u32,
    ) -> i32;
    pub fn RegSetKeyValueW(key: HKEY, subkey: PCWSTR, value: PCWSTR, kind: u32, data: *const c_void, size: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteW(hwnd: HWND, op: PCWSTR, file: PCWSTR, params: PCWSTR, dir: PCWSTR, show: i32) -> HINSTANCE;
    pub fn Shell_NotifyIconW(msg: u32, data: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(icc: *const INITCOMMONCONTROLSEX) -> BOOL;
}
