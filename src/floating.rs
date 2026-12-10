//! Floating combat text: damage numbers, pickups, level-ups.

use crate::math::{Rgba, Vec2};

#[derive(Debug, Clone)]
pub struct FloatText {
    pub pos: Vec2,
    pub text: String,
    pub color: Rgba,
    pub life: f32,
    pub max_life: f32,
    pub rise: f32,
}

#[derive(Debug, Clone, Default)]
pub struct FloatTexts {
    pub list: Vec<FloatText>,
    pub max: usize,
}

impl FloatTexts {
    pub fn new(max: usize) -> FloatTexts {
        FloatTexts {
            list: Vec::new(),
            max: max.max(1),
        }
    }

    pub fn spawn(&mut self, pos: Vec2, text: impl Into<String>, color: Rgba, life: f32, rise: f32) {
        if self.list.len() >= self.max {
            // Drop the oldest so the newest damage is always visible.
            self.list.remove(0);
        }
        self.list.push(FloatText {
            pos,
            text: text.into(),
            color,
            life,
            max_life: life.max(0.01),
            rise,
        });
    }

    pub fn update(&mut self, dt: f32) {
        for text in &mut self.list {
            text.life -= dt;
            text.pos.y -= text.rise * dt;
        }
        self.list.retain(|text| text.life > 0.0);
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_rises_and_expires() {
        let mut texts = FloatTexts::new(8);
        texts.spawn(Vec2::ZERO, "42", Rgba::rgb(255, 255, 255), 0.5, 30.0);
        assert_eq!(texts.len(), 1);
        let start_y = texts.list[0].pos.y;
        texts.update(0.2);
        assert!(texts.list[0].pos.y < start_y);
        texts.update(0.4);
        assert!(texts.is_empty());
    }

    #[test]
    fn oldest_is_dropped_over_budget() {
        let mut texts = FloatTexts::new(2);
        texts.spawn(Vec2::ZERO, "a", Rgba::rgb(255, 0, 0), 1.0, 0.0);
        texts.spawn(Vec2::ZERO, "b", Rgba::rgb(0, 255, 0), 1.0, 0.0);
        texts.spawn(Vec2::ZERO, "c", Rgba::rgb(0, 0, 255), 1.0, 0.0);
        assert_eq!(texts.len(), 2);
        assert_eq!(texts.list[0].text, "b");
        assert_eq!(texts.list[1].text, "c");
    }
}
