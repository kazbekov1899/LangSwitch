//! Версия для macOS: значок в строке меню, все настройки — в его меню.

mod autostart;
mod config;
mod ffi;
mod keys;
mod sources;

use std::cell::RefCell;
use std::fs::File;
use std::process::Command;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{define_class, msg_send, sel, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAlert, NSApplication, NSApplicationActivationPolicy, NSControlStateValueOn, NSImage, NSMenu, NSMenuDelegate,
    NSMenuItem, NSStatusBar, NSVariableStatusItemLength,
};
use objc2_foundation::{ns_string, NSData, NSObject, NSObjectProtocol, NSSize, NSString, NSTimer};

use keys::KEYS;
use sources::Source;

const HOLD_CHOICES: [u32; 7] = [100, 150, 200, 250, 300, 400, 500];
/// tag пункта меню = клавиша * TAG_STEP + (0 — «не использовать», иначе номер раскладки + 1).
const TAG_STEP: isize = 1000;

thread_local! {
    /// Раскладки, показанные в открытом меню: на них ссылаются tag пунктов.
    static SHOWN: RefCell<Vec<Source>> = const { RefCell::new(Vec::new()) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LangSwitchController"]
    struct Controller;

    unsafe impl NSObjectProtocol for Controller {}

    unsafe impl NSMenuDelegate for Controller {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            self.fill(menu);
        }
    }

    impl Controller {
        #[unsafe(method(pickSource:))]
        fn pick_source(&self, item: &NSMenuItem) {
            let tag = item.tag();
            let (key, n) = ((tag / TAG_STEP) as usize, (tag % TAG_STEP) as usize);
            let value = match n {
                0 => String::new(),
                n => SHOWN.with(|s| s.borrow().get(n - 1).map(|s| s.id.clone()).unwrap_or_default()),
            };
            self.save(|c| c.lang[key] = value);
        }

        #[unsafe(method(pickHold:))]
        fn pick_hold(&self, item: &NSMenuItem) {
            let ms = item.tag() as u32;
            self.save(|c| c.hold_ms = ms);
        }

        #[unsafe(method(toggleAutostart:))]
        fn toggle_autostart(&self, _item: &NSMenuItem) {
            if let Err(e) = autostart::set(!autostart::enabled()) {
                self.alert("Не удалось изменить автозапуск", &e);
            }
        }

        #[unsafe(method(openPrivacy:))]
        fn open_privacy(&self, _item: &NSMenuItem) {
            keys::request_access();
            let _ = Command::new("/usr/bin/open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")
                .status();
        }

        /// Ждём, пока пользователь выдаст разрешение; после этого таймер не нужен.
        #[unsafe(method(tick:))]
        fn tick(&self, timer: &NSTimer) {
            if keys::start() {
                timer.invalidate();
            }
        }
    }
);

impl Controller {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }

    fn save(&self, change: impl FnOnce(&mut config::Config)) {
        keys::reset();
        if let Err(e) = config::update(change) {
            self.alert("Настройки применены, но не сохранены", &e.to_string());
        }
    }

    fn alert(&self, title: &str, text: &str) {
        let alert = NSAlert::new(self.mtm());
        alert.setMessageText(&NSString::from_str(title));
        alert.setInformativeText(&NSString::from_str(text));
        alert.runModal();
    }

    fn item(&self, title: &str, action: Option<Sel>, tag: isize, on: bool) -> Retained<NSMenuItem> {
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm()),
                &NSString::from_str(title),
                action,
                ns_string!(""),
            )
        };
        if action.is_some() {
            let target: &AnyObject = self;
            unsafe { item.setTarget(Some(target)) };
        }
        item.setTag(tag);
        if on {
            item.setState(NSControlStateValueOn);
        }
        item
    }

    fn submenu(&self, menu: &NSMenu, title: &str, items: Vec<Retained<NSMenuItem>>) {
        let sub = NSMenu::new(self.mtm());
        for i in &items {
            sub.addItem(i);
        }
        let parent = self.item(title, None, 0, false);
        parent.setSubmenu(Some(&sub));
        menu.addItem(&parent);
    }

    /// Меню строится заново при каждом открытии: список раскладок и права могли измениться.
    fn fill(&self, menu: &NSMenu) {
        menu.removeAllItems();
        let cfg = config::get();
        let list = sources::installed();
        let separator = || menu.addItem(&NSMenuItem::separatorItem(self.mtm()));

        if !keys::running() {
            menu.addItem(&self.item("⚠️ Разрешить «Мониторинг ввода»…", Some(sel!(openPrivacy:)), 0, false));
            separator();
        }

        for (k, key) in KEYS.iter().enumerate() {
            let value = &cfg.lang[k];
            let active = sources::resolve(value, &list).filter(|_| !value.is_empty());
            let base = k as isize * TAG_STEP;
            let pick = Some(sel!(pickSource:));
            let mut items = vec![self.item("Не использовать", pick, base, value.is_empty())];
            for (i, s) in list.iter().enumerate() {
                items.push(self.item(&s.name, pick, base + i as isize + 1, active == Some(s)));
            }
            let title = match active {
                Some(s) => format!("{} → {}", key.name, s.name),
                None if value.is_empty() => key.name.to_string(),
                None => format!("{} → {value} (не добавлен)", key.name),
            };
            self.submenu(menu, &title, items);
        }
        separator();

        let holds = HOLD_CHOICES
            .iter()
            .map(|&ms| self.item(&format!("{ms} мс"), Some(sel!(pickHold:)), ms as isize, ms == cfg.hold_ms))
            .collect();
        self.submenu(menu, &format!("Порог удержания: {} мс", cfg.hold_ms), holds);
        menu.addItem(&self.item("Запускать при входе", Some(sel!(toggleAutostart:)), 0, autostart::enabled()));
        separator();

        menu.addItem(&self.item(concat!("LangSwitch ", env!("CARGO_PKG_VERSION")), None, 0, false));
        let quit = self.item("Завершить", Some(sel!(terminate:)), 0, false);
        unsafe { quit.setTarget(Some(&NSApplication::sharedApplication(self.mtm()))) };
        menu.addItem(&quit);
        SHOWN.with(|s| *s.borrow_mut() = list);
    }
}

pub fn main() {
    // Один экземпляр на пользователя: блокировка снимается сама при завершении процесса.
    let lock = File::create(config::dir().join("lock"));
    if let Ok(f) = &lock {
        if matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock)) {
            return;
        }
    }

    let mtm = MainThreadMarker::new().expect("главный поток");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    config::load();
    autostart::refresh();

    let controller = Controller::new(mtm);
    let menu = NSMenu::new(mtm);
    menu.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*controller)));

    let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    if let Some(button) = status.button(mtm) {
        let data = NSData::with_bytes(include_bytes!("../../assets/menubar.png"));
        match NSImage::initWithData(NSImage::alloc(), &data) {
            Some(image) => {
                image.setSize(NSSize::new(20.0, 20.0));
                image.setTemplate(true); // цвет под светлую/тёмную строку меню подбирает система
                button.setImage(Some(&image));
            }
            None => button.setTitle(ns_string!("LS")),
        }
    }
    status.setMenu(Some(&menu));

    if !keys::start() {
        keys::request_access();
        unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                2.0,
                &controller,
                sel!(tick:),
                None,
                true,
            )
        };
    }
    app.run();
    drop(lock);
}
