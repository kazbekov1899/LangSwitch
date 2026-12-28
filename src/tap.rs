//! Распознавание «тапа» модификатора. Общая логика для Windows и macOS, без вызовов системы.

/// Если клавиша «зажата» дольше этого и физически уже отпущена — отпускание было
/// потеряно (блокировка экрана, UAC и т. п.), состояние сбрасывается.
const STALE_MS: u32 = 3000;

/// Конечный автомат «тапа»: клавиша нажата и отпущена быстрее порога,
/// и пока она была нажата, не нажималось ничего другого (клавиши, кнопки мыши, колесо).
#[derive(Clone, Copy, Default, Debug)]
pub struct Tracker {
    down: Option<usize>,
    down_time: u32,
    dirty: bool,
}

impl Tracker {
    /// Событие клавиши. `key` — отслеживаемая клавиша, которой назначен язык, иначе None.
    /// Возвращает клавишу, «тап» которой завершился.
    pub fn key(&mut self, key: Option<usize>, up: bool, now: u32, hold_ms: u32, held: impl Fn(usize) -> bool) -> Option<usize> {
        if !up {
            if let Some(d) = self.down {
                if Some(d) != key && now.wrapping_sub(self.down_time) > STALE_MS && !held(d) {
                    self.down = None;
                }
            }
            match (self.down, key) {
                (Some(d), Some(k)) if d == k => {} // автоповтор
                (None, Some(k)) => {
                    self.down = Some(k);
                    self.down_time = now;
                    self.dirty = false;
                }
                _ => self.dirty = true,
            }
            None
        } else if key.is_some() && key == self.down {
            let tap = !self.dirty && now.wrapping_sub(self.down_time) < hold_ms;
            self.down = None;
            if tap { key } else { None }
        } else {
            None
        }
    }

    /// Нажатие кнопки мыши или прокрутка: Shift+клик, Ctrl+колесо и т. п. — не «тап».
    pub fn mouse_press(&mut self) {
        if self.down.is_some() {
            self.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLD: u32 = 150;
    const LSHIFT: Option<usize> = Some(0);
    const RSHIFT: Option<usize> = Some(1);
    fn not_held(_: usize) -> bool {
        false
    }
    fn held(_: usize) -> bool {
        true
    }

    #[test]
    fn short_tap_switches() {
        let mut t = Tracker::default();
        assert_eq!(t.key(LSHIFT, false, 1000, HOLD, not_held), None);
        assert_eq!(t.key(LSHIFT, true, 1080, HOLD, not_held), LSHIFT);
    }

    #[test]
    fn long_hold_does_not_switch() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, 1000, HOLD, not_held);
        assert_eq!(t.key(LSHIFT, true, 1200, HOLD, not_held), None);
    }

    #[test]
    fn autorepeat_is_ignored() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, 1000, HOLD, not_held);
        t.key(LSHIFT, false, 1030, HOLD, not_held);
        t.key(LSHIFT, false, 1060, HOLD, not_held);
        assert_eq!(t.key(LSHIFT, true, 1100, HOLD, not_held), LSHIFT);
    }

    #[test]
    fn combination_does_not_switch() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, 1000, HOLD, held);
        t.key(None, false, 1020, HOLD, held); // Shift+A
        t.key(None, true, 1040, HOLD, held);
        assert_eq!(t.key(LSHIFT, true, 1060, HOLD, held), None);
        // следующий чистый тап снова работает
        t.key(LSHIFT, false, 2000, HOLD, not_held);
        assert_eq!(t.key(LSHIFT, true, 2050, HOLD, not_held), LSHIFT);
    }

    #[test]
    fn two_modifiers_together_do_not_switch() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, 1000, HOLD, held);
        t.key(RSHIFT, false, 1010, HOLD, held);
        assert_eq!(t.key(RSHIFT, true, 1030, HOLD, held), None);
        assert_eq!(t.key(LSHIFT, true, 1040, HOLD, held), None);
    }

    #[test]
    fn mouse_click_cancels_tap() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, 1000, HOLD, held);
        t.mouse_press(); // Shift+клик — выделение
        assert_eq!(t.key(LSHIFT, true, 1050, HOLD, held), None);
    }

    #[test]
    fn mouse_click_without_modifier_is_harmless() {
        let mut t = Tracker::default();
        t.mouse_press();
        t.key(LSHIFT, false, 1000, HOLD, not_held);
        assert_eq!(t.key(LSHIFT, true, 1050, HOLD, not_held), LSHIFT);
    }

    #[test]
    fn lost_key_up_recovers() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, 1000, HOLD, not_held);
        // отпускание LShift потеряно (например, Win+L); через 10 с тап RShift
        t.key(RSHIFT, false, 11_000, HOLD, not_held);
        assert_eq!(t.key(RSHIFT, true, 11_050, HOLD, not_held), RSHIFT);
    }

    #[test]
    fn genuinely_held_key_is_not_reset() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, 1000, HOLD, held);
        t.key(RSHIFT, false, 11_000, HOLD, held);
        assert_eq!(t.key(RSHIFT, true, 11_050, HOLD, held), None);
    }

    #[test]
    fn timer_wraparound() {
        let mut t = Tracker::default();
        t.key(LSHIFT, false, u32::MAX - 20, HOLD, not_held);
        assert_eq!(t.key(LSHIFT, true, 40, HOLD, not_held), LSHIFT);
    }
}
