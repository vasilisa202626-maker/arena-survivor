//! Camera: smooth follow plus screen shake, and the world/screen transforms.

use crate::math::{clamp, Vec2};

/// Trauma-based shake: hits add trauma, it decays, the offset is trauma^2 so
/// small taps barely move the view.
#[derive(Debug, Clone, Default)]
pub struct ScreenShake {
    pub trauma: f32,
    pub offset: Vec2,
    phase: f32,
}

impl ScreenShake {
    pub fn add(&mut self, amount: f32) {
        self.trauma = clamp(self.trauma + amount, 0.0, 1.0);
    }

    pub fn update(&mut self, dt: f32) {
        self.trauma = (self.trauma - dt * 1.6).max(0.0);
        self.phase += dt;
        let magnitude = self.trauma * self.trauma * 22.0;
        self.offset = Vec2::new((self.phase * 57.0).sin(), (self.phase * 43.0).cos()) * magnitude;
    }
}

#[derive(Debug, Clone)]
pub struct Camera {
    pub center: Vec2,
    /// Half of the visible world area, in world units.
    pub half_size: Vec2,
    pub shake: ScreenShake,
}

impl Camera {
    pub fn new(half_size: Vec2) -> Camera {
        Camera {
            center: Vec2::ZERO,
            half_size,
            shake: ScreenShake::default(),
        }
    }

    /// Exponential-ish follow towards `target`.
    pub fn follow(&mut self, target: Vec2, dt: f32, stiffness: f32) {
        let t = (dt * stiffness).min(1.0);
        self.center = self.center.lerp(target, t);
    }

    pub fn scale(&self, screen_size: Vec2) -> f32 {
        screen_size.x / (self.half_size.x * 2.0)
    }

    pub fn world_to_screen(&self, world: Vec2, screen_size: Vec2) -> Vec2 {
        let scale = self.scale(screen_size);
        (world - self.center) * scale + screen_size * 0.5 + self.shake.offset
    }

    pub fn screen_to_world(&self, screen: Vec2, screen_size: Vec2) -> Vec2 {
        let scale = self.scale(screen_size);
        (screen - screen_size * 0.5 - self.shake.offset) / scale + self.center
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_screen_roundtrip() {
        let mut camera = Camera::new(Vec2::new(800.0, 450.0));
        camera.center = Vec2::new(120.0, -40.0);
        let screen = Vec2::new(1280.0, 720.0);
        for world in [
            Vec2::new(120.0, -40.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(-500.0, 300.0),
        ] {
            let projected = camera.world_to_screen(world, screen);
            let back = camera.screen_to_world(projected, screen);
            assert!((back.x - world.x).abs() < 1e-3, "{back:?}");
            assert!((back.y - world.y).abs() < 1e-3, "{back:?}");
        }
        let center_screen = camera.world_to_screen(camera.center, screen);
        assert!((center_screen.x - 640.0).abs() < 1e-3);
        assert!((center_screen.y - 360.0).abs() < 1e-3);
    }

    #[test]
    fn follow_moves_towards_target() {
        let mut camera = Camera::new(Vec2::new(800.0, 450.0));
        camera.center = Vec2::ZERO;
        camera.follow(Vec2::new(100.0, 0.0), 0.1, 8.0);
        assert!(camera.center.x > 0.0 && camera.center.x < 100.0);
        for _ in 0..100 {
            camera.follow(Vec2::new(100.0, 0.0), 0.1, 8.0);
        }
        assert!((camera.center.x - 100.0).abs() < 1.0);
    }

    #[test]
    fn shake_decays_to_zero() {
        let mut shake = ScreenShake::default();
        shake.add(1.0);
        assert!(shake.trauma > 0.9);
        for _ in 0..300 {
            shake.update(1.0 / 60.0);
        }
        assert_eq!(shake.trauma, 0.0);
        assert_eq!(shake.offset, Vec2::ZERO);
    }
}
