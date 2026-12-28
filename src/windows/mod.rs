//! Версия для Windows: значок в трее, окно настроек, Raw Input без системного хука.
//! Portable: один exe, настройки в LangSwitch.ini рядом с ним.

mod config;
mod keys;
mod settings;
mod system;
mod util;
mod win;

use std::cell::Cell;
use std::mem::{size_of, zeroed};

use keys::SwitchResult;
use util::{copy_to, hinstance, message, res_id, w, APP_NAME};
use win::*;

/// Иконки в ресурсах (см. build.rs): чёрный логотип для светлой темы, белый — для тёмной.
const IDI_LIGHT_THEME: u16 = 1;
const IDI_DARK_THEME: u16 = 2;
const WM_APP_TRAY: u32 = WM_APP + 2;
const ID_SETTINGS: usize = 1;
const ID_ADMIN: usize = 2;
const ID_EXIT: usize = 3;
const TIMER_TRAY_RETRY: usize = 1;

thread_local! {
    static NID: Cell<NOTIFYICONDATAW> = Cell::new(unsafe { zeroed() });
    /// Маленькие иконки для трея: [светлая тема, тёмная тема].
    static TRAY_ICONS: Cell<[HICON; 2]> = const { Cell::new([std::ptr::null_mut(); 2]) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
    static WARNED_ADMIN: Cell<bool> = const { Cell::new(false) };
    static WARNED_MISSING: Cell<bool> = const { Cell::new(false) };
}

fn tray(op: u32) {
    NID.with(|n| {
        let nid = n.get();
        unsafe { Shell_NotifyIconW(op, &nid) };
    });
}

/// Добавляет значок в трей. При автозапуске программа может стартовать раньше, чем
/// Проводник создаст панель задач, — тогда повторяем попытку раз в 2 с, пока не получится.
fn ensure_tray(h: HWND) {
    // Значок мог уже остаться (повторное TaskbarCreated) — убираем, чтобы не было дубля.
    tray(NIM_DELETE);
    let added = NID.with(|n| unsafe { Shell_NotifyIconW(NIM_ADD, &n.get()) != 0 });
    unsafe {
        if added {
            KillTimer(h, TIMER_TRAY_RETRY);
        } else {
            SetTimer(h, TIMER_TRAY_RETRY, 2000, std::ptr::null());
        }
    }
}

/// Иконка трея под текущую тему панели задач.
fn tray_icon_for_theme() -> HICON {
    let [light, dark] = TRAY_ICONS.with(Cell::get);
    if system::taskbar_is_light() { light } else { dark }
}

/// Тема Windows сменилась — поменять иконку в трее.
fn refresh_tray_icon() {
    let icon = tray_icon_for_theme();
    NID.with(|n| {
        let mut nid = n.get();
        if nid.hIcon == icon {
            return;
        }
        nid.hIcon = icon;
        n.set(nid);
        nid.uFlags = NIF_ICON;
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
    });
}

/// Всплывающее уведомление у значка в трее.
fn balloon(title: &str, text: &str) {
    NID.with(|n| {
        let mut nid = n.get();
        nid.uFlags = NIF_INFO;
        nid.dwInfoFlags = NIIF_WARNING;
        copy_to(&mut nid.szInfoTitle, title);
        copy_to(&mut nid.szInfo, text);
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
    });
}

fn warn_once(flag: &'static std::thread::LocalKey<Cell<bool>>, title: &str, text: &str) {
    if !flag.with(|f| f.replace(true)) {
        balloon(title, text);
    }
}

fn do_switch(lang: u16) {
    match keys::switch_to(lang) {
        SwitchResult::AccessDenied => warn_once(
            &WARNED_ADMIN,
            "Окно запущено от администратора",
            "Windows не даёт обычной программе переключать язык в таком окне. \
             Трей → «Перезапустить от администратора».",
        ),
        SwitchResult::NotInstalled => warn_once(
            &WARNED_MISSING,
            "Язык не установлен",
            "Назначенного клавише языка нет в списке раскладок Windows. \
             Добавьте его в параметрах Windows или выберите другой в настройках LangSwitch.",
        ),
        _ => {}
    }
}

fn exit_app(h: HWND) {
    settings::close();
    unsafe { DestroyWindow(h) };
}

fn tray_menu(h: HWND) {
    unsafe {
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        let menu = CreatePopupMenu();
        AppendMenuW(menu, MF_STRING, ID_SETTINGS, w("Настройки…").as_ptr());
        if !system::is_elevated() {
            AppendMenuW(menu, MF_STRING, ID_ADMIN, w("Перезапустить от администратора").as_ptr());
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, ID_EXIT, w("Выход").as_ptr());
        SetMenuDefaultItem(menu, ID_SETTINGS as u32, 0);
        SetForegroundWindow(h);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, h, std::ptr::null()) as usize;
        DestroyMenu(menu);
        PostMessageW(h, WM_NULL, 0, 0);
        match cmd {
            ID_SETTINGS => settings::show(),
            ID_ADMIN => {
                if system::restart_as_admin(h) {
                    exit_app(h);
                }
            }
            ID_EXIT => exit_app(h),
            _ => {}
        }
    }
}

unsafe extern "system" fn main_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_INPUT => {
            if let Some(lang) = keys::on_raw_input(lp as _) {
                do_switch(lang);
            }
            DefWindowProcW(h, m, wp, lp) // для WM_INPUT обязателен
        }
        WM_APP_TRAY => {
            match lp as u32 {
                WM_LBUTTONDBLCLK => settings::show(),
                WM_RBUTTONUP | WM_CONTEXTMENU => tray_menu(h),
                _ => {}
            }
            0
        }
        WM_SETTINGCHANGE => {
            refresh_tray_icon(); // в т. ч. "ImmersiveColorSet" — смена светлой/тёмной темы
            DefWindowProcW(h, m, wp, lp)
        }
        WM_DESTROY => {
            tray(NIM_DELETE);
            PostQuitMessage(0);
            0
        }
        WM_TIMER if wp == TIMER_TRAY_RETRY => {
            ensure_tray(h);
            0
        }
        _ if m != 0 && m == TASKBAR_CREATED.with(Cell::get) => {
            ensure_tray(h); // Проводник (пере)запущен — вернуть значок
            0
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

/// Один экземпляр на сеанс. С `--wait` ждём, пока завершится предыдущий
/// (перезапуск от администратора).
fn single_instance() -> bool {
    let wait = std::env::args().any(|a| a == system::ARG_WAIT);
    unsafe {
        let mutex = CreateMutexW(std::ptr::null(), 1, w("LangSwitch_SingleInstance").as_ptr());
        let err = GetLastError();
        if mutex.is_null() {
            // Мьютекс создан экземпляром с правами администратора — доступа к нему нет.
            return err != ERROR_ACCESS_DENIED;
        }
        if err == ERROR_ALREADY_EXISTS {
            if !wait {
                return false;
            }
            let r = WaitForSingleObject(mutex, 10_000);
            return r == WAIT_OBJECT_0 || r == WAIT_ABANDONED;
        }
        true
    }
}

pub fn main() {
    if !single_instance() {
        return;
    }
    unsafe {
        let hi = hinstance();
        let icc = INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: ICC_STANDARD_CLASSES };
        InitCommonControlsEx(&icc);

        config::load();
        system::refresh_autostart_path();

        let sdc = GetDC(std::ptr::null_mut());
        util::set_dpi(GetDeviceCaps(sdc, LOGPIXELSY));
        ReleaseDC(std::ptr::null_mut(), sdc);

        let mut ncm: NONCLIENTMETRICSW = zeroed();
        ncm.cbSize = size_of::<NONCLIENTMETRICSW>() as u32;
        SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, ncm.cbSize, &mut ncm as *mut _ as *mut _, 0);
        let font = CreateFontIndirectW(&ncm.lfMessageFont);
        let icon = |id: u16, size: i32| LoadImageW(hi, res_id(id), IMAGE_ICON, size, size, 0);
        let (big, small) = (GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CXSMICON));
        // Окно настроек всегда светлое — ему логотип для светлой темы.
        settings::init(font, icon(IDI_LIGHT_THEME, util::scale(96)));
        let icon_big = icon(IDI_LIGHT_THEME, big);
        let icon_sm = icon(IDI_LIGHT_THEME, small);
        TRAY_ICONS.with(|c| c.set([icon_sm, icon(IDI_DARK_THEME, small)]));

        let main_class = w("LangSwitchWnd");
        let mut wc: WNDCLASSEXW = zeroed();
        wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(main_proc);
        wc.hInstance = hi;
        wc.lpszClassName = main_class.as_ptr();
        RegisterClassExW(&wc);

        let set_class = w(settings::CLASS);
        let mut sc: WNDCLASSEXW = zeroed();
        sc.cbSize = size_of::<WNDCLASSEXW>() as u32;
        sc.lpfnWndProc = Some(settings::wnd_proc);
        sc.hInstance = hi;
        sc.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
        sc.hbrBackground = (COLOR_BTNFACE + 1) as usize as HBRUSH;
        sc.hIcon = icon_big;
        sc.hIconSm = icon_sm;
        sc.lpszClassName = set_class.as_ptr();
        RegisterClassExW(&sc);

        TASKBAR_CREATED.with(|c| c.set(RegisterWindowMessageW(w("TaskbarCreated").as_ptr())));

        let hwnd = CreateWindowExW(
            0,
            main_class.as_ptr(),
            w(APP_NAME).as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hi,
            std::ptr::null(),
        );
        if hwnd.is_null() || !keys::register_raw_input(hwnd) {
            message(std::ptr::null_mut(), "Не удалось подключиться к клавиатуре.", MB_ICONERROR);
            return;
        }

        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        nid.uCallbackMessage = WM_APP_TRAY;
        nid.hIcon = tray_icon_for_theme();
        let tip = if system::is_elevated() { "LangSwitch (администратор)" } else { "LangSwitch" };
        copy_to(&mut nid.szTip, tip);
        NID.with(|n| n.set(nid));

        // С правами администратора Windows не пропускает к нам сообщения от Проводника
        // (он работает с обычными правами): разрешаем «панель задач создана» и щелчки по значку.
        for msg in [TASKBAR_CREATED.with(Cell::get), WM_APP_TRAY] {
            ChangeWindowMessageFilterEx(hwnd, msg, MSGFLT_ALLOW, std::ptr::null_mut());
        }
        ensure_tray(hwnd);

        // Программа почти всё время ждёт ввода — отдаём память системе.
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            let set = settings::window();
            if !set.is_null() && IsDialogMessageW(set, &msg) != 0 {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
