//! Источники ввода (раскладки) macOS: список включённых и переключение. Только главный поток.

use std::ffi::{c_char, CStr};

use super::ffi::*;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Source {
    /// Например, com.apple.keylayout.Russian.
    pub id: String,
    /// Название, как в системном меню.
    pub name: String,
    /// Основной язык: ru, en, kk…
    pub lang: String,
}

fn string(s: CFTypeRef) -> String {
    if s.is_null() {
        return String::new();
    }
    let mut buf = [0 as c_char; 512];
    unsafe {
        if CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, UTF8) == 0 {
            return String::new();
        }
        CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned()
    }
}

fn describe(src: CFTypeRef) -> Source {
    unsafe {
        let langs = TISGetInputSourceProperty(src, kTISPropertyInputSourceLanguages);
        let lang = if !langs.is_null() && CFArrayGetCount(langs) > 0 {
            string(CFArrayGetValueAtIndex(langs, 0))
        } else {
            String::new()
        };
        Source {
            id: string(TISGetInputSourceProperty(src, kTISPropertyInputSourceID)),
            name: string(TISGetInputSourceProperty(src, kTISPropertyLocalizedName)),
            lang,
        }
    }
}

/// Обходит включённые раскладки, которые можно выбрать; `f` возвращает true, чтобы остановиться.
fn each(mut f: impl FnMut(CFTypeRef, Source) -> bool) {
    unsafe {
        let list = TISCreateInputSourceList(std::ptr::null(), 0);
        if list.is_null() {
            return;
        }
        for i in 0..CFArrayGetCount(list) {
            let src = CFArrayGetValueAtIndex(list, i);
            let category = TISGetInputSourceProperty(src, kTISPropertyInputSourceCategory);
            let selectable = TISGetInputSourceProperty(src, kTISPropertyInputSourceIsSelectCapable);
            if category.is_null()
                || CFEqual(category, kTISCategoryKeyboardInputSource) == 0
                || selectable.is_null()
                || CFBooleanGetValue(selectable) == 0
            {
                continue;
            }
            if f(src, describe(src)) {
                break;
            }
        }
        CFRelease(list);
    }
}

pub fn installed() -> Vec<Source> {
    let mut out = Vec::new();
    each(|_, s| {
        out.push(s);
        false
    });
    out
}

/// Раскладка для значения из настроек: точный идентификатор либо код языка
/// (тогда — первая включённая раскладка этого языка).
pub fn resolve<'a>(value: &str, list: &'a [Source]) -> Option<&'a Source> {
    list.iter().find(|s| s.id == value).or_else(|| list.iter().find(|s| s.lang == value))
}

fn current() -> Option<Source> {
    unsafe {
        let src = TISCopyCurrentKeyboardInputSource();
        if src.is_null() {
            return None;
        }
        let s = describe(src);
        CFRelease(src);
        Some(s)
    }
}

pub fn switch_to(value: &str) {
    // Если задан язык и сейчас включена любая его раскладка — оставляем её.
    if current().is_some_and(|c| c.id == value || c.lang == value) {
        return;
    }
    let list = installed();
    let Some(target) = resolve(value, &list) else { return };
    each(|src, s| {
        if s.id != target.id {
            return false;
        }
        unsafe { TISSelectInputSource(src) };
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(id: &str, lang: &str) -> Source {
        Source { id: id.into(), name: id.into(), lang: lang.into() }
    }

    #[test]
    fn resolve_by_id_or_language() {
        let list = [src("layout.ABC", "en"), src("layout.Russian", "ru"), src("layout.RussianPC", "ru")];
        assert_eq!(resolve("ru", &list).unwrap().id, "layout.Russian");
        assert_eq!(resolve("layout.RussianPC", &list).unwrap().id, "layout.RussianPC");
        assert!(resolve("kk", &list).is_none());
    }

    #[test]
    fn system_list_is_readable() {
        // На любой машине с macOS включена хотя бы одна раскладка.
        let list = installed();
        assert!(!list.is_empty());
        assert!(list.iter().all(|s| !s.id.is_empty()));
    }
}
