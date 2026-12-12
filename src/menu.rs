//! Навигация главного меню: чистые функции, которые можно тестировать без окна.

use crate::ui::FocusRing;

/// Пункты главного меню входа.
pub const MAIN_MENU_OPTIONS: [&str; 7] = [
    "ИГРАТЬ",
    "ПРОДОЛЖИТЬ",
    "ЕЖЕДНЕВНО",
    "ПРОФИЛЬ",
    "МАСТЕРСКАЯ",
    "НАСТРОЙКИ",
    "ВЫХОД",
];

/// Переместить выделение по кругу.
pub fn step_selection(current: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let mut focus = FocusRing::new(len);
    focus.select(current % len);
    focus.step(delta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_wraps_around_both_directions() {
        assert_eq!(step_selection(0, 1, 4), 1);
        assert_eq!(step_selection(3, 1, 4), 0);
        assert_eq!(step_selection(0, -1, 4), 3);
        assert_eq!(step_selection(2, -3, 4), 3);
        assert_eq!(step_selection(5, 0, 4), 1);
        assert_eq!(step_selection(0, 1, 0), 0);
    }

    #[test]
    fn main_menu_has_entry_profile_and_exit() {
        assert_eq!(MAIN_MENU_OPTIONS.len(), 7);
        assert_eq!(MAIN_MENU_OPTIONS[0], "ИГРАТЬ");
        assert!(MAIN_MENU_OPTIONS.contains(&"ПРОФИЛЬ"));
        assert!(MAIN_MENU_OPTIONS.contains(&"ПРОДОЛЖИТЬ"));
        assert!(MAIN_MENU_OPTIONS.contains(&"НАСТРОЙКИ"));
        assert!(MAIN_MENU_OPTIONS.contains(&"ВЫХОД"));
    }
}
