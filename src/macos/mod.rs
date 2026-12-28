//! Версия для macOS: значок в строке меню и окно настроек.

mod autostart;
mod config;
mod ffi;
mod keys;
mod settings;
mod sources;

use std::cell::OnceCell;
use std::fs::File;
use std::process::Command;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAlert, NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSControlStateValueOn, NSImage, NSMenu,
    NSMenuDelegate, NSMenuItem, NSPopUpButton, NSSlider, NSStatusBar, NSVariableStatusItemLength, NSWindowDelegate,
};
use objc2_foundation::{ns_string, NSData, NSNotification, NSObject, NSObjectProtocol, NSSize, NSString, NSTimer};

use settings::Settings;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "LangSwitchController"]
    #[ivars = OnceCell<Settings>]
    struct Controller;

    unsafe impl NSObjectProtocol for Controller {}

    unsafe impl NSMenuDelegate for Controller {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            self.fill(menu);
        }
    }

    unsafe impl NSApplicationDelegate for Controller {
        /// Повторный запуск уже работающей программы открывает настройки.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopen(&self, _app: &NSApplication, _visible: bool) -> bool {
            self.show();
            false
        }
    }

    unsafe impl NSWindowDelegate for Controller {
        /// Пока окно было неактивно, в системе могли добавить раскладку или выдать разрешение.
        #[unsafe(method(windowDidBecomeKey:))]
        fn window_did_become_key(&self, _n: &NSNotification) {
            self.refresh();
        }
    }

    impl Controller {
        #[unsafe(method(showSettings:))]
        fn show_settings(&self, _item: &NSMenuItem) {
            self.show();
        }

        #[unsafe(method(pickSource:))]
        fn pick_source(&self, popup: &NSPopUpButton) {
            let key = popup.tag() as usize;
            if let Some(value) = self.ivars().get().and_then(|s| s.picked(popup)) {
                self.save(|c| c.lang[key] = value);
            }
            self.refresh();
        }

        #[unsafe(method(pickHold:))]
        fn pick_hold(&self, slider: &NSSlider) {
            let ms = settings::hold_value(slider);
            if ms != config::get().hold_ms {
                self.save(|c| c.hold_ms = ms);
            }
            self.refresh_hold();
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
                self.refresh();
            }
        }
    }
);

impl Controller {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(OnceCell::new());
        unsafe { msg_send![super(this), init] }
    }

    fn show(&self) {
        self.ivars().get_or_init(|| Settings::new(self, self.mtm()));
        self.refresh();
        if let Some(s) = self.ivars().get() {
            s.show();
        }
    }

    fn refresh(&self) {
        if let Some(s) = self.ivars().get() {
            s.refresh();
        }
    }

    fn refresh_hold(&self) {
        if let Some(s) = self.ivars().get() {
            s.refresh_hold();
        }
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

    /// Меню строится заново при каждом открытии: права и автозапуск могли измениться.
    fn fill(&self, menu: &NSMenu) {
        menu.removeAllItems();
        let separator = || menu.addItem(&NSMenuItem::separatorItem(self.mtm()));

        if !keys::running() {
            menu.addItem(&self.item("⚠️ Нет доступа к клавиатуре…", Some(sel!(openPrivacy:)), 0, false));
            separator();
        }

        menu.addItem(&self.item("Настройки…", Some(sel!(showSettings:)), 0, false));
        menu.addItem(&self.item("Запускать при входе", Some(sel!(toggleAutostart:)), 0, autostart::enabled()));
        separator();

        menu.addItem(&self.item(concat!("LangSwitch ", env!("CARGO_PKG_VERSION")), None, 0, false));
        let quit = self.item("Завершить", Some(sel!(terminate:)), 0, false);
        unsafe { quit.setTarget(Some(&NSApplication::sharedApplication(self.mtm()))) };
        menu.addItem(&quit);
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
    app.setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(&*controller)));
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
