//! Настройки: LangSwitch.ini рядом с exe (формат совместим с v1.1–v1.3).

use std::cell::{Cell, RefCell};

use super::win::{GetPrivateProfileIntW, GetPrivateProfileStringW, WritePrivateProfileStringW};

use super::keys::{KEY_COUNT, KEY_INI};
use super::util::{exe_dir, from_wide, w};

pub const HOLD_MIN: u32 = 50;
pub const HOLD_MAX: u32 = 1000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    /// Максимальная длительность «короткого» нажатия, мс.
    pub hold_ms: u32,
    /// Язык (LANGID) для каждой клавиши; 0 — клавиша не используется.
    pub lang: [u16; KEY_COUNT],
}

impl Default for Config {
    fn default() -> Self {
        // LShift -> русский, RShift -> английский, RCtrl -> казахский.
        Config { hold_ms: 150, lang: [0x0419, 0x0409, 0, 0x043F, 0, 0] }
    }
}

thread_local! {
    static CURRENT: Cell<Config> = Cell::new(Config::default());
    static INI_PATH: RefCell<Vec<u16>> = RefCell::new(w(&(exe_dir() + "LangSwitch.ini")));
}

pub fn get() -> Config {
    CURRENT.with(Cell::get)
}

pub fn set(cfg: Config) {
    CURRENT.with(|c| c.set(cfg));
}

pub fn load() {
    let mut cfg = Config::default();
    INI_PATH.with(|p| {
        let path = p.borrow();
        let ms = unsafe {
            GetPrivateProfileIntW(w("Settings").as_ptr(), w("HoldMs").as_ptr(), cfg.hold_ms as i32, path.as_ptr())
        };
        cfg.hold_ms = ms.clamp(HOLD_MIN, HOLD_MAX);

        for (i, key) in KEY_INI.iter().enumerate() {
            let mut buf = [0u16; 32];
            let n = unsafe {
                GetPrivateProfileStringW(
                    w("Keys").as_ptr(),
                    w(key).as_ptr(),
                    w("").as_ptr(),
                    buf.as_mut_ptr(),
                    buf.len() as u32,
                    path.as_ptr(),
                )
            };
            if n > 0 {
                if let Some(id) = parse_langid(&from_wide(&buf)) {
                    cfg.lang[i] = id;
                }
            }
        }
    });
    set(cfg);
}

/// Сохраняет настройки; false — нет доступа на запись.
pub fn save(cfg: &Config) -> bool {
    INI_PATH.with(|p| {
        let path = p.borrow();
        let write = |sec: &str, key: &str, val: &str| unsafe {
            WritePrivateProfileStringW(w(sec).as_ptr(), w(key).as_ptr(), w(val).as_ptr(), path.as_ptr()) != 0
        };
        let mut ok = write("Settings", "HoldMs", &cfg.hold_ms.to_string());
        for (i, key) in KEY_INI.iter().enumerate() {
            let val = if cfg.lang[i] == 0 { "0".to_string() } else { format!("{:04X}", cfg.lang[i]) };
            ok &= write("Keys", key, &val);
        }
        ok
    })
}

/// "0419" / "0x0419" -> 0x0419. Пустая или неверная строка -> None.
pub fn parse_langid(s: &str) -> Option<u16> {
    let s = s.trim();
    let s = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s);
    u16::from_str_radix(s, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn langid_parsing() {
        assert_eq!(parse_langid("0419"), Some(0x0419));
        assert_eq!(parse_langid(" 0x043F "), Some(0x043F));
        assert_eq!(parse_langid("0"), Some(0));
        assert_eq!(parse_langid("abc!"), None);
        assert_eq!(parse_langid(""), None);
    }
}
