//! Настройки: ~/Library/Application Support/LangSwitch/config.ini.

use std::cell::RefCell;
use std::path::PathBuf;
use std::{fs, io};

use super::keys::{KEYS, KEY_COUNT};

pub const HOLD_MIN: u32 = 50;
pub const HOLD_MAX: u32 = 1000;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Config {
    /// Максимальная длительность «короткого» нажатия, мс.
    pub hold_ms: u32,
    /// Для каждой клавиши — код языка (ru) или идентификатор раскладки; пусто — не используется.
    pub lang: [String; KEY_COUNT],
}

impl Default for Config {
    fn default() -> Self {
        let mut lang: [String; KEY_COUNT] = Default::default();
        lang[0] = "ru".into(); // левый Shift
        lang[1] = "en".into(); // правый Shift
        lang[5] = "kk".into(); // правый Option: правого Control на клавиатурах MacBook нет
        Config { hold_ms: 150, lang }
    }
}

impl Config {
    fn parse(text: &str) -> Config {
        let mut cfg = Config::default();
        for line in text.lines() {
            let Some((key, val)) = line.split_once('=') else { continue };
            let (key, val) = (key.trim(), val.trim());
            if key == "HoldMs" {
                if let Ok(ms) = val.parse::<u32>() {
                    cfg.hold_ms = ms.clamp(HOLD_MIN, HOLD_MAX);
                }
            } else if let Some(i) = KEYS.iter().position(|k| k.ini == key) {
                cfg.lang[i] = val.to_string();
            }
        }
        cfg
    }

    fn to_text(&self) -> String {
        let mut s = format!("[Settings]\nHoldMs={}\n\n[Keys]\n", self.hold_ms);
        for (k, lang) in KEYS.iter().zip(&self.lang) {
            s += &format!("{}={}\n", k.ini, lang);
        }
        s
    }
}

thread_local! {
    static CURRENT: RefCell<Config> = RefCell::new(Config::default());
}

/// Папка настроек; создаётся при первом обращении.
pub fn dir() -> PathBuf {
    let dir = home().join("Library/Application Support/LangSwitch");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

pub fn load() {
    if let Ok(text) = fs::read_to_string(dir().join("config.ini")) {
        CURRENT.with(|c| *c.borrow_mut() = Config::parse(&text));
    }
}

pub fn get() -> Config {
    CURRENT.with(|c| c.borrow().clone())
}

pub fn update(change: impl FnOnce(&mut Config)) -> io::Result<()> {
    let mut cfg = get();
    change(&mut cfg);
    CURRENT.with(|c| *c.borrow_mut() = cfg.clone());
    fs::write(dir().join("config.ini"), cfg.to_text())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut cfg = Config { hold_ms: 200, ..Config::default() };
        cfg.lang[0].clear();
        cfg.lang[7] = "com.apple.keylayout.ABC".into();
        assert_eq!(Config::parse(&cfg.to_text()), cfg);
    }

    #[test]
    fn bad_values_are_ignored() {
        let cfg = Config::parse("HoldMs=abc\nerunda\nUnknown=1\n");
        assert_eq!(cfg, Config::default());
        assert_eq!(Config::parse("HoldMs=5").hold_ms, HOLD_MIN);
    }
}
