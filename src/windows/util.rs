//! Мелкие помощники для Win32: строки UTF-16, экземпляр модуля, сообщения.

use std::cell::Cell;

use super::win::{GetModuleFileNameW, GetModuleHandleW, MessageBoxW, HINSTANCE, HWND};

pub const APP_NAME: &str = "LangSwitch";

/// Строка Rust -> UTF-16 с завершающим нулём.
pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Копирует строку в фиксированный буфер UTF-16 (с обрезкой и нулём в конце).
pub fn copy_to(buf: &mut [u16], s: &str) {
    let mut n = 0;
    let max = buf.len().saturating_sub(1);
    for (dst, c) in buf.iter_mut().zip(s.encode_utf16()).take(max) {
        *dst = c;
        n += 1;
    }
    buf[n] = 0;
}

/// Буфер UTF-16 (до первого нуля) -> String.
pub fn from_wide(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

pub fn hinstance() -> HINSTANCE {
    unsafe { GetModuleHandleW(std::ptr::null()) }
}

pub fn exe_path() -> String {
    let mut buf = vec![0u16; 1024];
    let len = unsafe { GetModuleFileNameW(std::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
    String::from_utf16_lossy(&buf[..len as usize])
}

pub fn exe_dir() -> String {
    let p = exe_path();
    match p.rfind('\\') {
        Some(i) => p[..=i].to_string(),
        None => String::new(),
    }
}

pub fn message(owner: HWND, text: &str, style: u32) {
    unsafe { MessageBoxW(owner, w(text).as_ptr(), w(APP_NAME).as_ptr(), style) };
}

/// Ресурс по числовому id (аналог MAKEINTRESOURCEW).
pub fn res_id(id: u16) -> *const u16 {
    id as usize as *const u16
}

thread_local! {
    static DPI: Cell<i32> = const { Cell::new(96) };
}

pub fn set_dpi(dpi: i32) {
    DPI.with(|d| d.set(dpi.max(96)));
}

/// Масштабирование логических пикселей (96 dpi) под системный DPI.
pub fn scale(x: i32) -> i32 {
    DPI.with(|d| x * d.get() / 96)
}
