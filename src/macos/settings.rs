//! Окно «LangSwitch — настройки». Действия обрабатывает Controller, изменения применяются сразу.

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, ProtocolObject};
use objc2::{msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSButton, NSFont, NSGlassEffectView, NSImageView, NSMenuItem, NSPopUpButton, NSSlider,
    NSTextAlignment, NSTextField, NSView, NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectView, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{ns_string, NSPoint, NSRect, NSSize, NSString};

use super::config::{HOLD_MAX, HOLD_MIN};
use super::keys::KEYS;
use super::sources::Source;
use super::{config, keys, sources, Controller};

const WIDTH: f64 = 480.0;
/// Высота прозрачного заголовка окна: содержимое начинается под ним.
const TITLEBAR: f64 = 28.0;
const PAD: f64 = 28.0;
/// Отступ стеклянных панелей от края окна.
const CARD_PAD: f64 = 14.0;
const ROW: f64 = 32.0;
const LABEL_W: f64 = 150.0;
/// Верх панели с порогом удержания.
const HOLD_TOP: f64 = 162.0 + ROW * KEYS.len() as f64;
const HEIGHT: f64 = HOLD_TOP + 122.0;
/// Шаг ползунка, мс.
const HOLD_STEP: f64 = 10.0;

pub struct Settings {
    window: Retained<NSWindow>,
    popups: Vec<Retained<NSPopUpButton>>,
    slider: Retained<NSSlider>,
    hold: Retained<NSTextField>,
    access: Retained<NSButton>,
    /// Раскладки, показанные в списках: пункт n соответствует list[n - 1].
    list: RefCell<Vec<Source>>,
}

/// Прямоугольник с отсчётом сверху: в AppKit ось Y направлена вверх.
fn rect(x: f64, top: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, HEIGHT - top - h), NSSize::new(w, h))
}

/// Стеклянная панель. Возвращает вид для её содержимого; координаты в нём те же, что в окне.
/// Liquid Glass есть с macOS 26, раньше панель просто прозрачна.
fn card(parent: &NSView, frame: NSRect, mtm: MainThreadMarker) -> Retained<NSView> {
    let content = NSView::initWithFrame(NSView::alloc(mtm), frame);
    if AnyClass::get(c"NSGlassEffectView").is_some() {
        let glass = NSGlassEffectView::initWithFrame(NSGlassEffectView::alloc(mtm), frame);
        glass.setCornerRadius(18.0);
        glass.setContentView(Some(&content));
        parent.addSubview(&glass);
    } else {
        parent.addSubview(&content);
    }
    content.setBoundsOrigin(frame.origin);
    content
}

pub fn hold_value(slider: &NSSlider) -> u32 {
    ((slider.doubleValue() / HOLD_STEP).round() * HOLD_STEP) as u32
}

impl Settings {
    pub fn new(controller: &Controller, mtm: MainThreadMarker) -> Settings {
        let target: &AnyObject = controller;
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT + TITLEBAR)),
                NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::FullSizeContentView,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        // Окно принадлежит Settings: закрытие только прячет его.
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(ns_string!("LangSwitch — настройки"));
        window.setDelegate(Some(ProtocolObject::from_ref(controller)));
        let view = NSView::initWithFrame(NSView::alloc(mtm), rect(0.0, 0.0, WIDTH, HEIGHT));
        // Размытый фон: сквозь окно просвечивает то, что за ним.
        let back = NSVisualEffectView::initWithFrame(
            NSVisualEffectView::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT + TITLEBAR)),
        );
        back.setMaterial(NSVisualEffectMaterial::HUDWindow);
        back.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        back.addSubview(&view);
        window.setTitlebarAppearsTransparent(true);
        window.setContentView(Some(&back));

        let width = WIDTH - 2.0 * CARD_PAD;
        let keys_card = card(&view, rect(CARD_PAD, 98.0, width, HOLD_TOP - 24.0 - 98.0), mtm);
        let hold_card = card(&view, rect(CARD_PAD, HOLD_TOP - 14.0, width, 74.0), mtm);

        let icon = NSImageView::initWithFrame(NSImageView::alloc(mtm), rect(PAD, 20.0, 64.0, 64.0));
        icon.setImage(NSApplication::sharedApplication(mtm).applicationIconImage().as_deref());
        view.addSubview(&icon);

        let text = |parent: &NSView, s: &str, frame: NSRect| {
            let t = NSTextField::wrappingLabelWithString(&NSString::from_str(s), mtm);
            t.setSelectable(false);
            t.setFrame(frame);
            parent.addSubview(&t);
            t
        };
        text(
            &view,
            "Короткое нажатие клавиши включает выбранный язык. Удержание или сочетание с другой клавишей — \
             обычная работа клавиши. Изменения применяются сразу.",
            rect(PAD + 80.0, 18.0, WIDTH - 2.0 * PAD - 80.0, 70.0),
        );
        let bold = NSFont::boldSystemFontOfSize(NSFont::systemFontSize());
        text(&keys_card, "Язык при коротком нажатии", rect(PAD, 112.0, WIDTH - 2.0 * PAD, 18.0)).setFont(Some(&bold));

        let mut popups = Vec::new();
        for (k, key) in KEYS.iter().enumerate() {
            let top = 140.0 + ROW * k as f64;
            let label = text(&keys_card, key.name, rect(PAD, top + 4.0, LABEL_W, 18.0));
            label.setAlignment(NSTextAlignment::Right);
            let x = PAD + LABEL_W + 10.0;
            let popup = NSPopUpButton::initWithFrame_pullsDown(
                NSPopUpButton::alloc(mtm),
                rect(x, top, WIDTH - PAD - x, 26.0),
                false,
            );
            popup.setTag(k as isize);
            unsafe {
                let _: () = msg_send![&popup, setAccessibilityLabel: &*NSString::from_str(key.name)];
                popup.setTarget(Some(target));
                popup.setAction(Some(sel!(pickSource:)));
            }
            keys_card.addSubview(&popup);
            popups.push(popup);
        }

        let hold = text(&hold_card, "", rect(PAD, HOLD_TOP, WIDTH - 2.0 * PAD, 18.0));
        hold.setFont(Some(&bold));
        let slider = NSSlider::initWithFrame(NSSlider::alloc(mtm), rect(PAD, HOLD_TOP + 22.0, WIDTH - 2.0 * PAD, 24.0));
        slider.setMinValue(HOLD_MIN as f64);
        slider.setMaxValue(HOLD_MAX as f64);
        unsafe {
            slider.setTarget(Some(target));
            slider.setAction(Some(sel!(pickHold:)));
        }
        hold_card.addSubview(&slider);

        let access = unsafe {
            NSButton::buttonWithTitle_target_action(
                ns_string!("⚠️ Нет доступа к клавиатуре…"),
                Some(target),
                Some(sel!(openPrivacy:)),
                mtm,
            )
        };
        access.setFrame(rect(PAD, HOLD_TOP + 74.0, WIDTH - 2.0 * PAD, 30.0));
        view.addSubview(&access);

        window.center();
        Settings { window, popups, slider, hold, access, list: RefCell::new(Vec::new()) }
    }

    pub fn show(&self) {
        // Программа без значка в Dock сама вперёд не выходит; activate() есть только с macOS 14.
        #[allow(deprecated)]
        NSApplication::sharedApplication(self.window.mtm()).activateIgnoringOtherApps(true);
        self.window.makeKeyAndOrderFront(None);
    }

    pub fn refresh(&self) {
        let cfg = config::get();
        let list = sources::installed();
        for (popup, value) in self.popups.iter().zip(&cfg.lang) {
            popup.removeAllItems();
            let Some(menu) = popup.menu() else { continue };
            // Не addItemWithTitle: он удаляет другой пункт с тем же названием.
            let add = |title: &str| {
                let item = NSMenuItem::new(self.window.mtm());
                item.setTitle(&NSString::from_str(title));
                menu.addItem(&item);
            };
            add("— не использовать —");
            list.iter().for_each(|s| add(&s.name));
            let selected = if value.is_empty() {
                0
            } else if let Some(i) = sources::resolve(value, &list).and_then(|s| list.iter().position(|x| x == s)) {
                i + 1
            } else {
                add(&format!("{value} (не включён)"));
                list.len() + 1
            };
            popup.selectItemAtIndex(selected as isize);
        }
        *self.list.borrow_mut() = list;
        self.slider.setDoubleValue(cfg.hold_ms as f64);
        self.refresh_hold();
        self.access.setHidden(keys::running());
    }

    pub fn refresh_hold(&self) {
        self.hold.setStringValue(&NSString::from_str(&format!("Порог удержания: {} мс", config::get().hold_ms)));
    }

    /// Значение для настроек по выбранному пункту; None — выбран прежний, не включённый язык.
    pub fn picked(&self, popup: &NSPopUpButton) -> Option<String> {
        match popup.indexOfSelectedItem() {
            0 => Some(String::new()),
            n => self.list.borrow().get(usize::try_from(n).ok()?.checked_sub(1)?).map(|s| s.id.clone()),
        }
    }
}
