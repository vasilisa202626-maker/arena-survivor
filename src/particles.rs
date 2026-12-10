//! Particle bursts for hits, deaths and pickups.

use crate::math::{Rgba, Vec2};
use crate::rng::Rng;

/// One radial burst: how many, how fast, how big, how long, in which colours.
#[derive(Debug, Clone, Copy)]
pub struct Burst<'a> {
    pub count: usize,
    pub speed: f32,
    pub size: f32,
    pub life: f32,
    pub colors: &'a [Rgba],
}

impl<'a> Burst<'a> {
    pub fn new(count: usize, speed: f32, size: f32, life: f32, colors: &'a [Rgba]) -> Burst<'a> {
        Burst {
            count,
            speed,
            size,
            life,
            colors,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Rgba,
    pub drag: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Particles {
    pub list: Vec<Particle>,
    pub max: usize,
}

impl Particles {
    pub fn new(max: usize) -> Particles {
        Particles {
            list: Vec::new(),
            max: max.max(1),
        }
    }

    /// Spawn a radial burst; silently stops when the particle budget is full.
    pub fn spawn_burst(&mut self, pos: Vec2, burst: Burst<'_>, rng: &mut Rng) {
        for _ in 0..burst.count {
            if self.list.len() >= self.max {
                break;
            }
            let angle = rng.range_f32(0.0, std::f32::consts::TAU);
            let speed = rng.range_f32(burst.speed * 0.25, burst.speed);
            let life = rng.range_f32(burst.life * 0.5, burst.life);
            let color = rng
                .pick(burst.colors)
                .copied()
                .unwrap_or(Rgba::rgb(255, 255, 255));
            self.list.push(Particle {
                pos,
                vel: Vec2::from_angle(angle) * speed,
                life,
                max_life: life,
                size: burst.size * rng.range_f32(0.6, 1.4),
                color,
                drag: 2.2,
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for particle in &mut self.list {
            particle.life -= dt;
            if particle.life > 0.0 {
                particle.pos += particle.vel * dt;
                let damping = (1.0 - particle.drag * dt).max(0.0);
                particle.vel *= damping;
            }
        }
        self.list.retain(|particle| particle.life > 0.0);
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
    fn burst_respects_budget() {
        let mut rng = Rng::new(5);
        let mut particles = Particles::new(10);
        particles.spawn_burst(
            Vec2::ZERO,
            Burst::new(100, 200.0, 3.0, 0.5, &[Rgba::rgb(255, 0, 0)]),
            &mut rng,
        );
        assert_eq!(particles.len(), 10);
    }

    #[test]
    fn particles_die_after_their_lifetime() {
        let mut rng = Rng::new(11);
        let mut particles = Particles::new(32);
        particles.spawn_burst(
            Vec2::ZERO,
            Burst::new(8, 100.0, 2.0, 0.2, &[Rgba::rgb(0, 255, 0)]),
            &mut rng,
        );
        assert_eq!(particles.len(), 8);
        particles.update(0.1);
        assert_eq!(particles.len(), 8);
        assert!(particles.list.iter().all(|particle| particle.life > 0.0));
        particles.update(0.2);
        assert!(particles.is_empty());
    }
}
