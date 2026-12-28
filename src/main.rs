//! LangSwitch — переключение языка ввода коротким нажатием клавиши-модификатора.
//!
//! Удержание дольше порога или нажатие другой клавиши/кнопки мыши во время удержания —
//! обычная работа модификатора (Shift+буква, Ctrl+C, Shift+клик и т. д.).
//!
//! `tap` — общая логика распознавания нажатия, `windows` и `macos` — всё, что зависит от системы.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod tap;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
fn main() {
    macos::main();
}

#[cfg(windows)]
fn main() {
    windows::main();
}

#[cfg(not(any(windows, target_os = "macos")))]
compile_error!("LangSwitch поддерживает только Windows и macOS");
