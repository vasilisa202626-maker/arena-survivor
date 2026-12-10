//! Small vector, colour and shape types used by the simulation.
//!
//! Deliberately independent from the renderer: the game rules only need
//! arithmetic, so tests do not open a window.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

/// 2D vector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }

    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn len_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    /// Unit vector; zero input stays zero (no NaN).
    pub fn normalized(self) -> Vec2 {
        let len = self.len();
        if len > 1e-6 {
            Vec2::new(self.x / len, self.y / len)
        } else {
            Vec2::ZERO
        }
    }

    /// Clamp the vector length to `max`.
    pub fn clamped(self, max: f32) -> Vec2 {
        let len = self.len();
        if len > max && len > 1e-6 {
            self * (max / len)
        } else {
            self
        }
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn dist(self, other: Vec2) -> f32 {
        (self - other).len()
    }

    pub fn dist_sq(self, other: Vec2) -> f32 {
        (self - other).len_sq()
    }

    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }

    pub fn from_angle(angle: f32) -> Vec2 {
        Vec2::new(angle.cos(), angle.sin())
    }

    pub fn rotated(self, angle: f32) -> Vec2 {
        let (sin, cos) = angle.sin_cos();
        Vec2::new(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }

    pub fn perp(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }

    pub fn lerp(self, other: Vec2, t: f32) -> Vec2 {
        Vec2::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, rhs: f32) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

impl Div<f32> for Vec2 {
    type Output = Vec2;
    fn div(self, rhs: f32) -> Vec2 {
        Vec2::new(self.x / rhs, self.y / rhs)
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Vec2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Vec2) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl MulAssign<f32> for Vec2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Straight RGBA colour, renderer-agnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
        Rgba { r, g, b, a: 255 }
    }

    pub fn with_alpha(self, a: u8) -> Rgba {
        Rgba { a, ..self }
    }
}

/// Circle useful for overlap tests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}

impl Circle {
    pub fn new(center: Vec2, radius: f32) -> Circle {
        Circle { center, radius }
    }

    pub fn overlaps(&self, other: &Circle) -> bool {
        let radii = self.radius + other.radius;
        self.center.dist_sq(other.center) <= radii * radii
    }

    pub fn contains_point(&self, point: Vec2) -> bool {
        self.center.dist_sq(point) <= self.radius * self.radius
    }
}

/// Axis-aligned rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    pub fn from_center(center: Vec2, half_size: Vec2) -> Rect {
        Rect {
            min: center - half_size,
            max: center + half_size,
        }
    }

    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    pub fn contains_point(&self, point: Vec2) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }

    /// Keep a point inside the rectangle, leaving `margin` to the edges.
    pub fn clamp_point(&self, point: Vec2, margin: f32) -> Vec2 {
        Vec2::new(
            clamp(point.x, self.min.x + margin, self.max.x - margin),
            clamp(point.y, self.min.y + margin, self.max.y - margin),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_arithmetic() {
        let a = Vec2::new(3.0, 4.0);
        assert_eq!(a.len(), 5.0);
        assert_eq!(a.normalized(), Vec2::new(0.6, 0.8));
        assert_eq!((a + a), Vec2::new(6.0, 8.0));
        assert_eq!((a - a), Vec2::ZERO);
        assert_eq!(a * 2.0, Vec2::new(6.0, 8.0));
        assert_eq!(a.dot(a), 25.0);
    }

    #[test]
    fn zero_vector_normalizes_without_nan() {
        let n = Vec2::ZERO.normalized();
        assert!(n.x.is_finite() && n.y.is_finite());
        assert_eq!(n, Vec2::ZERO);
    }

    #[test]
    fn rotation_and_clamp() {
        let rotated = Vec2::new(1.0, 0.0).rotated(std::f32::consts::FRAC_PI_2);
        assert!((rotated.x - 0.0).abs() < 1e-6);
        assert!((rotated.y - 1.0).abs() < 1e-6);

        let clamped = Vec2::new(10.0, 0.0).clamped(4.0);
        assert!((clamped.len() - 4.0).abs() < 1e-5);
        assert_eq!(Vec2::new(1.0, -1.0).clamped(100.0), Vec2::new(1.0, -1.0));
    }

    #[test]
    fn circle_overlap() {
        let a = Circle::new(Vec2::new(0.0, 0.0), 5.0);
        let b = Circle::new(Vec2::new(8.0, 0.0), 4.0);
        assert!(a.overlaps(&b));
        assert!(!a.overlaps(&Circle::new(Vec2::new(20.0, 0.0), 4.0)));
        assert!(a.contains_point(Vec2::new(3.0, 3.0)));
        assert!(!a.contains_point(Vec2::new(5.0, 5.0)));
    }

    #[test]
    fn rect_clamps_point() {
        let rect = Rect::from_center(Vec2::ZERO, Vec2::new(100.0, 50.0));
        assert!(rect.contains_point(Vec2::new(0.0, 0.0)));
        assert!(!rect.contains_point(Vec2::new(101.0, 0.0)));
        assert_eq!(
            rect.clamp_point(Vec2::new(200.0, 0.0), 10.0),
            Vec2::new(90.0, 0.0)
        );
    }
}
