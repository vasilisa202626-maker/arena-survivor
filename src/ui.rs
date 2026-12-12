//! Presentation-only navigation and layout primitives for the V10 menu system.
//! This module is std-only: it does not depend on macroquad or simulation state.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    Splash,
    MainMenu,
    PlaySetup,
    Loadout,
    Profile,
    Codex,
    Arsenal,
    Achievements,
    Workshop,
    Settings,
    Pause,
    LevelUp,
    IntermissionShop,
    Victory,
    Defeat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackStack<T> {
    entries: Vec<T>,
    capacity: usize,
}

impl<T> Default for BackStack<T> {
    fn default() -> Self {
        Self::new(24)
    }
}

impl<T> BackStack<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: Vec::with_capacity(capacity.min(64)),
            capacity: capacity.max(1),
        }
    }
    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.capacity {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }
    pub fn pop(&mut self) -> Option<T> {
        self.entries.pop()
    }
    pub fn peek(&self) -> Option<&T> {
        self.entries.last()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Stable focus ring used by keyboard and controller-style navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FocusRing {
    selected: usize,
    len: usize,
}

impl FocusRing {
    pub fn new(len: usize) -> Self {
        Self { selected: 0, len }
    }
    pub fn selected(self) -> usize {
        if self.len == 0 {
            0
        } else {
            self.selected.min(self.len - 1)
        }
    }
    pub fn len(self) -> usize {
        self.len
    }
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
    pub fn select(&mut self, index: usize) {
        self.selected = if self.len == 0 {
            0
        } else {
            index.min(self.len - 1)
        };
    }
    pub fn step(&mut self, delta: isize) -> usize {
        if self.len == 0 {
            self.selected = 0;
            return 0;
        }
        self.selected = (self.selected as isize + delta).rem_euclid(self.len as isize) as usize;
        self.selected
    }
    pub fn resize(&mut self, len: usize) {
        self.len = len;
        self.select(self.selected);
    }
}

/// Logical 1920×1080 composition. Pixel density changes scale, not layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiMetrics {
    pub scale: f32,
    pub safe_x: f32,
    pub safe_y: f32,
    pub width: f32,
    pub height: f32,
}

impl UiMetrics {
    pub fn fit(pixel_width: f32, pixel_height: f32) -> Self {
        let scale = (pixel_width / 1920.0)
            .min(pixel_height / 1080.0)
            .clamp(0.55, 2.0);
        let width = pixel_width / scale;
        let height = pixel_height / scale;
        let extra_x = (width - 1920.0).max(0.0) * 0.5;
        let extra_y = (height - 1080.0).max(0.0) * 0.5;
        Self {
            scale,
            safe_x: 48.0 + extra_x,
            safe_y: 36.0 + extra_y,
            width,
            height,
        }
    }
    pub fn safe_right(self) -> f32 {
        self.width - self.safe_x
    }
    pub fn safe_bottom(self) -> f32 {
        self.height - self.safe_y
    }
    pub fn content_width(self) -> f32 {
        self.safe_right() - self.safe_x
    }
    pub fn content_height(self) -> f32 {
        self.safe_bottom() - self.safe_y
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionPreference {
    Full,
    Reduced,
}

impl MotionPreference {
    pub fn duration_ms(self, standard: u16) -> u16 {
        match self {
            Self::Full => standard.clamp(120, 250),
            Self::Reduced => standard.min(120),
        }
    }
    pub fn amount(self) -> f32 {
        match self {
            Self::Full => 1.0,
            Self::Reduced => 0.22,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Normal,
    Hover,
    Pressed,
    Focused,
    Disabled,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn back_stack_is_lifo_and_bounded() {
        let mut stack = BackStack::new(2);
        stack.push(1);
        stack.push(2);
        stack.push(3);
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.pop(), Some(3));
        assert_eq!(stack.pop(), Some(2));
        assert_eq!(stack.pop(), None);
    }
    #[test]
    fn focus_ring_wraps_and_clamps() {
        let mut focus = FocusRing::new(7);
        assert_eq!(focus.step(-1), 6);
        assert_eq!(focus.step(2), 1);
        focus.select(99);
        assert_eq!(focus.selected(), 6);
        focus.resize(0);
        assert_eq!(focus.step(1), 0);
    }
    #[test]
    fn viewport_metrics_are_consistent_at_1080p_1440p_and_4k() {
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (3840.0, 2160.0)] {
            let metrics = UiMetrics::fit(w, h);
            assert!((metrics.width - 1920.0).abs() < 0.1);
            assert!((metrics.height - 1080.0).abs() < 0.1);
            assert!(metrics.content_width() > 0.0 && metrics.content_height() > 0.0);
            assert!((metrics.scale - w / 1920.0).abs() < 0.001);
        }
    }
    #[test]
    fn reduced_motion_never_increases_animation_amplitude() {
        assert!(MotionPreference::Reduced.amount() < MotionPreference::Full.amount());
        assert!(MotionPreference::Reduced.duration_ms(200) <= 120);
    }
}
