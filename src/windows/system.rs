//! Права администратора и автозапуск.
//!
//! Автозапуск:
//!   * обычный режим — значение в HKCU\...\Run;
//!   * если LangSwitch запущен от администратора — задание Планировщика с наивысшими
//!     правами, чтобы язык переключался и в окнах, запущенных от администратора
//!     (из обычного процесса Windows такие окна переключать не даёт).

use std::mem::{size_of, zeroed};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

use super::util::{exe_path, w};
use super::win::*;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "LangSwitch";
const TASK_NAME: &str = "LangSwitch";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Аргумент, с которым новый экземпляр ждёт завершения старого (перезапуск от администратора).
pub const ARG_WAIT: &str = "--wait";

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut info: TOKEN_ELEVATION = zeroed();
        let mut len = 0u32;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION_CLASS,
            &mut info as *mut _ as *mut _,
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        );
        CloseHandle(token);
        ok != 0 && info.TokenIsElevated != 0
    }
}

/// Светлая ли тема панели задач и трея (Параметры → Персонализация → Цвета).
/// Если значения нет (старые сборки Windows) — панель тёмная.
pub fn taskbar_is_light() -> bool {
    let mut value = 0u32;
    let mut size = 4u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize").as_ptr(),
            w("SystemUsesLightTheme").as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut value as *mut _ as *mut _,
            &mut size,
        )
    };
    r == 0 && value != 0
}

/// Запускает копию программы от администратора (запрос UAC). true — запущена.
pub fn restart_as_admin(owner: HWND) -> bool {
    let r = unsafe {
        ShellExecuteW(
            owner,
            w("runas").as_ptr(),
            w(&exe_path()).as_ptr(),
            w(ARG_WAIT).as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    r as usize > 32
}

fn quoted_exe() -> String {
    format!("\"{}\"", exe_path())
}

fn run_value() -> Option<String> {
    unsafe {
        let mut size = 0u32;
        let key = w(RUN_KEY);
        let name = w(RUN_VALUE);
        if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) != 0 {
            return None;
        }
        let mut buf = vec![0u16; size as usize / 2 + 1];
        size = (buf.len() * 2) as u32;
        if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut size) != 0 {
            return None;
        }
        Some(super::util::from_wide(&buf))
    }
}

fn set_run_value() -> bool {
    let data = w(&quoted_exe());
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            w(RUN_KEY).as_ptr(),
            w(RUN_VALUE).as_ptr(),
            REG_SZ,
            data.as_ptr() as *const _,
            (data.len() * 2) as u32,
        ) == 0
    }
}

fn delete_run_value() {
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, w(RUN_KEY).as_ptr(), w(RUN_VALUE).as_ptr()) };
}

fn schtasks(args: &[&str]) -> bool {
    Command::new("schtasks.exe")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn task_exists() -> bool {
    schtasks(&["/Query", "/TN", TASK_NAME])
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn create_task() -> bool {
    let user = format!(
        "{}\\{}",
        std::env::var("USERDOMAIN").unwrap_or_default(),
        std::env::var("USERNAME").unwrap_or_default()
    );
    let user = xml_escape(&user);
    let exe = xml_escape(&exe_path());
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>LangSwitch: переключение языка коротким нажатием Shift/Ctrl/Alt</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{exe}</Command></Exec></Actions>
</Task>
"#
    );
    // schtasks читает XML в UTF-16 LE с BOM.
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(xml.encode_utf16().flat_map(u16::to_le_bytes));
    let path = std::env::temp_dir().join(format!("LangSwitch-task-{}.xml", std::process::id()));
    if std::fs::write(&path, bytes).is_err() {
        return false;
    }
    let ok = schtasks(&["/Create", "/F", "/TN", TASK_NAME, "/XML", &path.to_string_lossy()]);
    let _ = std::fs::remove_file(&path);
    ok
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Autostart {
    Off,
    /// HKCU\...\Run — с обычными правами.
    User,
    /// Задание Планировщика — с правами администратора.
    Admin,
}

pub fn autostart() -> Autostart {
    if task_exists() {
        Autostart::Admin
    } else if run_value().is_some() {
        Autostart::User
    } else {
        Autostart::Off
    }
}

pub fn set_autostart(enable: bool) -> Result<Autostart, String> {
    if enable {
        if is_elevated() {
            if !create_task() {
                return Err("Не удалось создать задание в Планировщике заданий.".into());
            }
            delete_run_value();
            Ok(Autostart::Admin)
        } else if set_run_value() {
            Ok(Autostart::User)
        } else {
            Err("Не удалось записать автозапуск в реестр.".into())
        }
    } else {
        delete_run_value();
        if task_exists() && !schtasks(&["/Delete", "/F", "/TN", TASK_NAME]) {
            return Err("Автозапуск с правами администратора можно отключить только из LangSwitch, \
                        запущенного от администратора (трей → «Перезапустить от администратора»)."
                .into());
        }
        Ok(Autostart::Off)
    }
}

/// Если exe перенесли в другую папку — обновить путь в HKCU\...\Run.
pub fn refresh_autostart_path() {
    if let Some(v) = run_value() {
        if !v.eq_ignore_ascii_case(&quoted_exe()) {
            set_run_value();
        }
    }
}
