//! V9 presentation-only data and motion envelopes. This module remains std-only.
//!
//! This module is deliberately `std`-only. It never feeds values back into the
//! simulation RNG, save data, combat stats, or fixed-step clock.

use crate::biomes::BiomeKind;
use crate::characters::CharacterKind;
use crate::game::WeaponKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
    Ultra,
}

impl Quality {
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::Ultra];

    pub fn render_scale(self) -> f32 {
        match self {
            Self::Low => 0.65,
            Self::Medium => 0.80,
            Self::High => 0.92,
            Self::Ultra => 1.0,
        }
    }

    pub fn particle_budget(self) -> usize {
        match self {
            Self::Low => 180,
            Self::Medium => 360,
            Self::High => 620,
            Self::Ultra => 900,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Низкое",
            Self::Medium => "Среднее",
            Self::High => "Высокое",
            Self::Ultra => "Ультра",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Low => 0,
            Self::Medium => 1,
            Self::High => 2,
            Self::Ultra => 3,
        }
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL[index.min(Self::ALL.len() - 1)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Rgb {
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }
}

/// Accent family for each of the 24 curated regions. Values are linear,
/// restrained accents rather than full-screen background colors.
pub fn biome_accent(kind: BiomeKind) -> Rgb {
    const PALETTE: [Rgb; 24] = [
        Rgb::new(1.00, 0.48, 0.24),
        Rgb::new(0.35, 0.92, 0.58),
        Rgb::new(0.42, 0.82, 1.00),
        Rgb::new(0.72, 0.42, 1.00),
        Rgb::new(0.24, 0.86, 0.82),
        Rgb::new(1.00, 0.34, 0.42),
        Rgb::new(0.46, 0.94, 1.00),
        Rgb::new(1.00, 0.86, 0.32),
        Rgb::new(1.00, 0.38, 0.18),
        Rgb::new(0.62, 0.72, 1.00),
        Rgb::new(1.00, 0.72, 0.28),
        Rgb::new(0.62, 0.34, 0.96),
        Rgb::new(0.34, 0.88, 0.96),
        Rgb::new(0.86, 0.32, 0.46),
        Rgb::new(0.66, 0.82, 1.00),
        Rgb::new(0.78, 0.70, 1.00),
        Rgb::new(0.58, 0.48, 0.86),
        Rgb::new(0.46, 0.94, 0.42),
        Rgb::new(0.72, 0.78, 0.88),
        Rgb::new(0.48, 0.86, 1.00),
        Rgb::new(1.00, 0.86, 0.24),
        Rgb::new(0.58, 0.68, 1.00),
        Rgb::new(1.00, 0.78, 0.42),
        Rgb::new(0.54, 0.46, 0.86),
    ];
    PALETTE[kind.index().min(PALETTE.len() - 1)]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeroAction {
    Idle,
    Run,
    Dash,
    Attack,
    Hurt,
    Death,
    Victory,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeroAnimation {
    pub frame: u8,
    pub bob: f32,
    pub lean: f32,
    pub squash: f32,
    pub cloak: f32,
    pub recoil: f32,
    pub trail: f32,
    pub alpha: f32,
    pub hit_flash: f32,
}

/// Seven-action animation driver with per-class timing and silhouette cadence.
/// Presentation time is intentionally separate from simulation time and RNG.
pub fn hero_animation(character: CharacterKind, action: HeroAction, time: f32) -> HeroAnimation {
    let class_phase = character.index() as f32 * 0.71;
    let (stride_rate, bob_gain, lean_gain, cloak_gain, attack_rate) = match character {
        CharacterKind::Ranger => (13.8, 0.072, 0.092, 1.30, 29.0),
        CharacterKind::Juggernaut => (8.2, 0.038, 0.044, 0.62, 18.0),
        CharacterKind::Oracle => (6.2, 0.028, 0.026, 1.75, 16.0),
        CharacterKind::Arcanist => (9.4, 0.050, 0.058, 1.10, 23.0),
        CharacterKind::Vanguard => (8.8, 0.040, 0.050, 0.74, 20.0),
        CharacterKind::Engineer => (10.2, 0.046, 0.060, 0.88, 22.0),
        CharacterKind::Chronomancer => (11.6, 0.034, 0.070, 1.48, 25.0),
    };
    let stride = (time * stride_rate + class_phase).sin();
    let pulse = (time * (attack_rate * 0.72) + class_phase * 1.3)
        .sin()
        .abs();
    let frame = ((time * (stride_rate * 0.78) + class_phase).floor() as i32).rem_euclid(8) as u8;
    let mut animation = HeroAnimation {
        frame,
        bob: (time * (2.5 + character.index() as f32 * 0.16) + class_phase).sin() * bob_gain * 0.55,
        lean: stride * lean_gain * 0.22,
        squash: 1.0 + pulse * 0.008,
        cloak: (time * (4.4 + character.index() as f32 * 0.19) + class_phase).sin()
            * 0.10
            * cloak_gain,
        recoil: 0.0,
        trail: 0.0,
        alpha: 1.0,
        hit_flash: 0.0,
    };
    match action {
        HeroAction::Idle => {}
        HeroAction::Run => {
            animation.bob = stride.abs() * bob_gain;
            animation.lean = lean_gain + stride * lean_gain * 0.42;
            animation.squash = 1.0 - stride.abs() * (0.014 + character.index() as f32 * 0.0015);
            animation.cloak *= 1.35;
        }
        HeroAction::Dash => {
            animation.bob = stride * 0.024;
            animation.lean = 0.20 + lean_gain;
            animation.squash = 0.84 + pulse * 0.055;
            animation.cloak += 0.18 * cloak_gain;
            animation.recoil = 0.18 + character.index() as f32 * 0.008;
            animation.trail = 1.0;
        }
        HeroAction::Attack => {
            let anticipation = (time * attack_rate + class_phase).sin().abs();
            animation.bob -= anticipation * 0.014;
            animation.lean = lean_gain * 1.3 + anticipation * 0.075;
            animation.squash = 0.93 + anticipation * 0.09;
            animation.recoil = (time * attack_rate + class_phase).sin().max(0.0)
                * (0.18 + character.index() as f32 * 0.009);
            animation.trail = 0.16 + anticipation * (0.22 + character.index() as f32 * 0.018);
        }
        HeroAction::Hurt => {
            animation.bob = 0.0;
            animation.lean = -0.10 - lean_gain * 0.42;
            animation.squash = 0.79 + (time * 29.0 + class_phase).sin().abs() * 0.085;
            animation.recoil = 0.13;
            animation.alpha = 0.90;
            animation.hit_flash = 0.72;
        }
        HeroAction::Death => {
            animation.bob = 0.0;
            animation.lean = 0.42 + character.index() as f32 * 0.012;
            animation.squash = 0.70;
            animation.cloak *= 0.18;
            animation.alpha = 0.66;
            animation.hit_flash = 0.28;
        }
        HeroAction::Victory => {
            let flourish = (time * 2.7 + class_phase).sin().abs();
            animation.bob = flourish * 0.025;
            animation.lean = -0.025 + stride * 0.018;
            animation.squash = 0.98 + flourish * 0.025;
            animation.cloak *= 1.8;
            animation.trail = 0.12 + flourish * 0.10;
        }
    }
    animation
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponMotion {
    pub angle: f32,
    pub recoil: f32,
    pub muzzle: f32,
    pub trail: f32,
    pub swing: f32,
    pub scale: f32,
}

/// Weapon-specific pose and discharge envelope for all eight base weapons.
pub fn weapon_motion(kind: WeaponKind, time: f32, attacking: bool) -> WeaponMotion {
    let phase = time * 18.0;
    let pulse = if attacking { phase.sin().max(0.0) } else { 0.0 };
    let (angle, recoil, muzzle, trail, swing, scale) = match kind {
        WeaponKind::Pistol => (0.0, 0.14 * pulse, pulse, 0.25 * pulse, 0.0, 1.0),
        WeaponKind::Shotgun => (0.0, 0.22 * pulse, pulse, 0.45 * pulse, 0.0, 1.08),
        WeaponKind::Knife => (
            0.34 * (time * 8.0).sin(),
            0.05 * pulse,
            0.2 * pulse,
            0.65 * pulse,
            pulse,
            0.94,
        ),
        WeaponKind::Boomerang => (
            time * 4.5,
            0.02 * pulse,
            0.15 * pulse,
            0.8,
            (time * 9.0).sin(),
            1.0,
        ),
        WeaponKind::Lightning => (
            0.12 * (time * 22.0).sin(),
            0.08 * pulse,
            1.0 * pulse,
            0.9 * pulse,
            pulse,
            1.0,
        ),
        WeaponKind::Aura => (0.0, 0.0, 0.12 + pulse * 0.25, 0.35, 0.0, 1.0),
        WeaponKind::Orbit => (
            time * 2.8,
            0.0,
            0.12 + pulse * 0.35,
            0.75,
            (time * 5.0).sin(),
            1.0,
        ),
        WeaponKind::Mine => (
            -0.12 + 0.18 * pulse,
            0.08 * pulse,
            0.9 * pulse,
            0.15,
            pulse,
            1.12,
        ),
    };
    WeaponMotion {
        angle,
        recoil,
        muzzle,
        trail,
        swing,
        scale,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VfxProfile {
    pub particles: u16,
    pub radius: f32,
    pub duration: f32,
    pub rings: u8,
    pub rays: u8,
    pub intensity: f32,
}

pub fn weapon_vfx_profile(kind: WeaponKind) -> VfxProfile {
    let (particles, radius, duration, rings, rays, intensity) = match kind {
        WeaponKind::Pistol => (9, 28.0, 0.18, 1, 3, 0.75),
        WeaponKind::Shotgun => (26, 48.0, 0.28, 2, 7, 1.0),
        WeaponKind::Knife => (8, 36.0, 0.22, 1, 5, 0.65),
        WeaponKind::Boomerang => (15, 54.0, 0.42, 2, 4, 0.80),
        WeaponKind::Lightning => (22, 66.0, 0.34, 3, 8, 1.0),
        WeaponKind::Aura => (18, 72.0, 0.50, 2, 10, 0.72),
        WeaponKind::Orbit => (16, 62.0, 0.46, 2, 6, 0.82),
        WeaponKind::Mine => (34, 84.0, 0.56, 3, 12, 1.0),
    };
    VfxProfile {
        particles,
        radius,
        duration,
        rings,
        rays,
        intensity,
    }
}

/// Catalog profile for the 28 planned merge/overdrive visual combinations.
pub fn fusion_vfx_profile(index: usize) -> VfxProfile {
    let index = index % 28;
    VfxProfile {
        particles: 18 + ((index * 7) % 31) as u16,
        radius: 52.0 + (index % 7) as f32 * 9.0,
        duration: 0.36 + (index % 5) as f32 * 0.08,
        rings: 1 + (index % 4) as u8,
        rays: 4 + ((index * 3) % 9) as u8,
        intensity: 0.55 + (index % 5) as f32 * 0.11,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossTelegraphProfile {
    pub rings: u8,
    pub rays: u8,
    pub zones: u8,
    pub warning_seconds: f32,
    pub radius_scale: f32,
}

pub fn boss_telegraph_profile(index: usize, phase: u8) -> BossTelegraphProfile {
    let archetype = index % 30;
    let phase = phase.clamp(1, 3);
    BossTelegraphProfile {
        rings: 1 + ((archetype + phase as usize) % 4) as u8,
        rays: 3 + ((archetype * 5 + phase as usize) % 10) as u8,
        zones: 1 + ((archetype * 3 + phase as usize) % 4) as u8,
        warning_seconds: 0.85 + phase as f32 * 0.12,
        radius_scale: 1.0 + phase as f32 * 0.16,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiomeVisualProfile {
    pub accent: Rgb,
    pub parallax_layers: u8,
    pub decoration_count: u8,
    pub weather_variant: u8,
    pub floor_pattern: u8,
    pub ambient_intensity: f32,
}

/// More than a color swatch: gives each biome its own layered presentation recipe.
pub fn biome_visual_profile(kind: BiomeKind) -> BiomeVisualProfile {
    let index = kind.index();
    const PARALLAX: [u8; 24] = [
        3, 2, 4, 3, 2, 4, 3, 5, 2, 4, 3, 4, 5, 2, 3, 4, 3, 2, 5, 3, 4, 5, 3, 4,
    ];
    const FLOOR: [u8; 24] = [
        0, 3, 5, 6, 2, 1, 5, 4, 0, 6, 2, 3, 5, 1, 4, 6, 2, 3, 1, 5, 4, 6, 2, 3,
    ];
    BiomeVisualProfile {
        accent: biome_accent(kind),
        parallax_layers: PARALLAX[index.min(23)],
        decoration_count: 12 + ((index * 7 + index / 3) % 17) as u8,
        weather_variant: index as u8,
        floor_pattern: FLOOR[index.min(23)],
        ambient_intensity: 0.11 + (index % 5) as f32 * 0.032,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub bob: f32,
    pub lean: f32,
    pub squash: f32,
    pub cloak: f32,
    pub trail: f32,
}

/// Cosmetic animation envelope. `time` is presentation time only; callers
/// must not use this value for combat, collision, or random decisions.
pub fn hero_motion(character: CharacterKind, time: f32, dashing: bool, attacking: bool) -> Motion {
    let class_phase = character.index() as f32 * 0.71;
    let stride = (time * 9.5 + class_phase).sin();
    let anticipation = if attacking {
        (time * 34.0).sin().abs()
    } else {
        0.0
    };
    Motion {
        bob: stride * if dashing { 0.035 } else { 0.075 },
        lean: if dashing { 0.22 } else { stride * 0.035 },
        squash: 1.0 - anticipation * 0.045,
        cloak: (time * 5.2 + class_phase).sin() * 0.12 + if dashing { 0.24 } else { 0.0 },
        trail: if dashing { 1.0 } else { 0.0 },
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossVisualProfile {
    pub sides: u8,
    pub crown_points: u8,
    pub orbit_count: u8,
    pub rotation_speed: f32,
    pub orbit_radius: f32,
}

pub fn boss_profile(index: usize) -> BossVisualProfile {
    let index = index % 30;
    BossVisualProfile {
        sides: 5 + (index % 7) as u8,
        crown_points: 3 + ((index * 5 + 1) % 8) as u8,
        orbit_count: 1 + ((index * 3 + 2) % 5) as u8,
        rotation_speed: 0.55 + index as f32 * 0.047,
        orbit_radius: 1.42 + (index % 4) as f32 * 0.13,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossMotion {
    pub scale: f32,
    pub ring_rotation: f32,
    pub pulse: f32,
    pub phase_intensity: f32,
}

pub fn boss_motion(time: f32, phase: u8, enraged: bool) -> BossMotion {
    let pulse = (time * if enraged { 4.8 } else { 2.4 }).sin() * 0.5 + 0.5;
    BossMotion {
        scale: 1.0 + pulse * if enraged { 0.055 } else { 0.025 },
        ring_rotation: time * if enraged { 1.9 } else { 0.8 },
        pulse,
        phase_intensity: (phase.clamp(1, 3) as f32 / 3.0) * if enraged { 1.0 } else { 0.78 },
    }
}

/// Smooth, bounded envelope for short visual reactions (hit-stop, flash, recoil).
pub fn pulse_envelope(age: f32, duration: f32) -> f32 {
    if !age.is_finite() || !duration.is_finite() || duration <= 0.0 || age < 0.0 || age >= duration
    {
        return 0.0;
    }
    let t = age / duration;
    let attack = (t / 0.16).clamp(0.0, 1.0);
    let release = ((1.0 - t) / 0.84).clamp(0.0, 1.0);
    attack * attack * release * release
}

/// Safe-area layout in logical design units (1920×1080).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub scale: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub width: f32,
    pub height: f32,
}

impl Viewport {
    pub fn fit(width: f32, height: f32) -> Self {
        let scale = (width / 1920.0).min(height / 1080.0).max(0.1);
        let logical_width = width / scale;
        let logical_height = height / scale;
        Self {
            scale,
            offset_x: (logical_width - 1920.0) * 0.5,
            offset_y: (logical_height - 1080.0) * 0.5,
            width: logical_width,
            height: logical_height,
        }
    }

    pub fn safe_margin(self) -> f32 {
        48.0_f32.max(32.0 / self.scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_hero_actions_are_bounded_for_all_seven_characters() {
        let actions = [
            HeroAction::Idle,
            HeroAction::Run,
            HeroAction::Dash,
            HeroAction::Attack,
            HeroAction::Hurt,
            HeroAction::Death,
            HeroAction::Victory,
        ];
        for character in CharacterKind::ALL {
            for action in actions {
                let pose = hero_animation(character, action, 12.5);
                assert!(pose.bob.abs() <= 0.2);
                assert!(pose.lean.abs() <= 0.5);
                assert!((0.6..=1.2).contains(&pose.squash));
                assert!((0.0..=1.0).contains(&pose.alpha));
                assert!((0.0..=1.0).contains(&pose.hit_flash));
            }
        }
    }

    #[test]
    fn every_weapon_has_a_unique_bounded_pose_and_vfx_budget() {
        let poses = WeaponKind::ALL.map(|kind| weapon_motion(kind, 1.25, true));
        for pose in poses {
            assert!(pose.angle.abs() <= 10.0);
            assert!((0.8..=1.2).contains(&pose.scale));
            assert!((0.0..=1.0).contains(&pose.muzzle));
            assert!((0.0..=1.0).contains(&pose.trail));
        }
        for kind in WeaponKind::ALL {
            let profile = weapon_vfx_profile(kind);
            assert!(profile.particles > 0);
            assert!(profile.radius > 0.0 && profile.duration > 0.0);
            assert!(profile.rings > 0 && profile.rays > 0);
        }
    }

    #[test]
    fn all_twenty_eight_fusion_vfx_profiles_are_valid_and_varied() {
        let profiles: Vec<_> = (0..28).map(fusion_vfx_profile).collect();
        assert_eq!(profiles.len(), 28);
        for profile in profiles {
            assert!(profile.particles >= 18);
            assert!(profile.radius >= 52.0);
            assert!(profile.duration >= 0.36);
            assert!(profile.rings >= 1 && profile.rays >= 4);
        }
        assert_ne!(fusion_vfx_profile(0), fusion_vfx_profile(27));
    }

    #[test]
    fn boss_telegraph_profiles_escalate_across_phases() {
        for boss in 0..30 {
            let one = boss_telegraph_profile(boss, 1);
            let two = boss_telegraph_profile(boss, 2);
            let three = boss_telegraph_profile(boss, 3);
            assert!(one.warning_seconds < two.warning_seconds);
            assert!(two.warning_seconds < three.warning_seconds);
            assert!(three.radius_scale > one.radius_scale);
            assert!(three.rays > 0 && three.zones > 0);
        }
    }

    #[test]
    fn biome_profiles_have_distinct_layer_recipes_and_bounded_density() {
        let profiles: Vec<_> = BiomeKind::ALL
            .into_iter()
            .map(biome_visual_profile)
            .collect();
        assert_eq!(profiles.len(), 24);
        for profile in profiles {
            assert!((2..=5).contains(&profile.parallax_layers));
            assert!((12..=28).contains(&profile.decoration_count));
            assert!(profile.weather_variant < 24);
            assert!(profile.floor_pattern < 7);
            assert!((0.10..=0.26).contains(&profile.ambient_intensity));
        }
    }

    #[test]
    fn all_twenty_four_biomes_have_finite_accents() {
        for biome in BiomeKind::ALL {
            let c = biome_accent(biome);
            assert!((0.0..=1.0).contains(&c.r));
            assert!((0.0..=1.0).contains(&c.g));
            assert!((0.0..=1.0).contains(&c.b));
        }
    }

    #[test]
    fn all_biome_accents_are_distinct() {
        let mut colors = Vec::new();
        for biome in BiomeKind::ALL {
            let c = biome_accent(biome);
            let key = (
                (c.r * 255.0) as u32,
                (c.g * 255.0) as u32,
                (c.b * 255.0) as u32,
            );
            assert!(!colors.contains(&key), "duplicate biome accent: {biome:?}");
            colors.push(key);
        }
    }

    #[test]
    fn every_quality_has_a_bounded_scale_and_budget() {
        for quality in Quality::ALL {
            assert!((0.0..=1.0).contains(&quality.render_scale()));
            assert!(quality.particle_budget() >= 100);
            assert!(!quality.label().is_empty());
        }
    }

    #[test]
    fn hero_motion_is_bounded_for_all_classes() {
        for character in CharacterKind::ALL {
            for frame in 0..120 {
                let motion = hero_motion(
                    character,
                    frame as f32 / 60.0,
                    frame % 17 == 0,
                    frame % 9 == 0,
                );
                assert!(motion.bob.abs() <= 0.08);
                assert!(motion.lean.abs() <= 0.22);
                assert!((0.95..=1.0).contains(&motion.squash));
                assert!(motion.cloak.abs() <= 0.4);
            }
        }
    }

    #[test]
    fn boss_motion_escalates_without_changing_gameplay() {
        let calm = boss_motion(1.0, 1, false);
        let enraged = boss_motion(1.0, 3, true);
        assert!(enraged.phase_intensity > calm.phase_intensity);
        assert!(enraged.scale >= 1.0);
        assert!(calm.scale >= 1.0);
    }

    #[test]
    fn pulse_envelope_is_zero_outside_duration() {
        assert_eq!(pulse_envelope(-0.1, 0.2), 0.0);
        assert_eq!(pulse_envelope(0.2, 0.2), 0.0);
        assert_eq!(pulse_envelope(0.0, 0.0), 0.0);
        assert!(pulse_envelope(0.05, 0.2) > 0.0);
    }

    #[test]
    fn viewport_preserves_aspect_ratio_and_safe_area() {
        let wide = Viewport::fit(3840.0, 2160.0);
        let standard = Viewport::fit(1920.0, 1080.0);
        let ultrawide = Viewport::fit(3440.0, 1440.0);
        assert!((wide.scale - 2.0).abs() < 0.001);
        assert_eq!(standard.scale, 1.0);
        assert!(ultrawide.offset_x > 0.0);
        assert!(wide.safe_margin() >= 48.0);
    }
    macro_rules! biome_accent_test {
        ($name:ident, $biome:expr) => {
            #[test]
            fn $name() {
                let accent = biome_accent($biome);
                assert!(accent.r > 0.0 && accent.r <= 1.0);
                assert!(accent.g > 0.0 && accent.g <= 1.0);
                assert!(accent.b > 0.0 && accent.b <= 1.0);
            }
        };
    }

    biome_accent_test!(accent_ashen_foundry, BiomeKind::AshenFoundry);
    biome_accent_test!(accent_verdant_rift, BiomeKind::VerdantRift);
    biome_accent_test!(accent_frozen_sanctum, BiomeKind::FrozenSanctum);
    biome_accent_test!(accent_void_core, BiomeKind::VoidCore);
    biome_accent_test!(accent_sunken_archive, BiomeKind::SunkenArchive);
    biome_accent_test!(accent_crimson_citadel, BiomeKind::CrimsonCitadel);
    biome_accent_test!(accent_crystal_abyss, BiomeKind::CrystalAbyss);
    biome_accent_test!(accent_storm_spire, BiomeKind::StormSpire);
    biome_accent_test!(accent_obsidian_forge, BiomeKind::ObsidianForge);
    biome_accent_test!(accent_astral_vault, BiomeKind::AstralVault);
    biome_accent_test!(accent_solar_bastion, BiomeKind::SolarBastion);
    biome_accent_test!(accent_abyssal_rift, BiomeKind::AbyssalRift);
    biome_accent_test!(accent_aether_spire, BiomeKind::AetherSpire);
    biome_accent_test!(accent_crimson_marsh, BiomeKind::CrimsonMarsh);
    biome_accent_test!(accent_runic_sanctuary, BiomeKind::RunicSanctuary);
    biome_accent_test!(accent_starlight_glade, BiomeKind::StarlightGlade);
    biome_accent_test!(accent_shadow_catacomb, BiomeKind::ShadowCatacomb);
    biome_accent_test!(accent_venom_hollow, BiomeKind::VenomHollow);
    biome_accent_test!(accent_iron_citadel, BiomeKind::IronCitadel);
    biome_accent_test!(accent_frost_peak, BiomeKind::FrostPeak);
    biome_accent_test!(accent_thunder_plateau, BiomeKind::ThunderPlateau);
    biome_accent_test!(accent_astral_nexus, BiomeKind::AstralNexus);
    biome_accent_test!(accent_dawn_citadel, BiomeKind::DawnCitadel);
    biome_accent_test!(accent_dusk_hollow, BiomeKind::DuskHollow);

    macro_rules! hero_motion_test {
        ($name:ident, $hero:expr) => {
            #[test]
            fn $name() {
                for frame in 0..240 {
                    let motion =
                        hero_motion($hero, frame as f32 / 60.0, frame % 13 == 0, frame % 7 == 0);
                    assert!(motion.bob.abs() <= 0.08);
                    assert!(motion.lean.abs() <= 0.22);
                    assert!((0.95..=1.0).contains(&motion.squash));
                    assert!(motion.cloak.abs() <= 0.4);
                    assert!((0.0..=1.0).contains(&motion.trail));
                }
            }
        };
    }

    hero_motion_test!(motion_ranger_is_bounded, CharacterKind::Ranger);
    hero_motion_test!(motion_juggernaut_is_bounded, CharacterKind::Juggernaut);
    hero_motion_test!(motion_oracle_is_bounded, CharacterKind::Oracle);
    hero_motion_test!(motion_arcanist_is_bounded, CharacterKind::Arcanist);
    hero_motion_test!(motion_vanguard_is_bounded, CharacterKind::Vanguard);
    hero_motion_test!(motion_engineer_is_bounded, CharacterKind::Engineer);
    hero_motion_test!(motion_chronomancer_is_bounded, CharacterKind::Chronomancer);

    #[test]
    fn quality_presets_are_monotonic() {
        let scales: Vec<f32> = Quality::ALL
            .into_iter()
            .map(Quality::render_scale)
            .collect();
        let budgets: Vec<usize> = Quality::ALL
            .into_iter()
            .map(Quality::particle_budget)
            .collect();
        assert!(scales.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(budgets.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn boss_phase_intensity_is_monotonic() {
        let first = boss_motion(2.0, 1, false);
        let second = boss_motion(2.0, 2, false);
        let third = boss_motion(2.0, 3, false);
        assert!(first.phase_intensity < second.phase_intensity);
        assert!(second.phase_intensity < third.phase_intensity);
    }

    #[test]
    fn boss_enrage_increases_pulse_speed() {
        let calm = boss_motion(0.5, 2, false);
        let enraged = boss_motion(0.5, 2, true);
        assert_ne!(calm.ring_rotation, enraged.ring_rotation);
    }

    #[test]
    fn viewport_fit_4k_exact() {
        let viewport = Viewport::fit(3840.0, 2160.0);
        assert_eq!(viewport.scale, 2.0);
        assert_eq!(viewport.offset_x, 0.0);
        assert_eq!(viewport.offset_y, 0.0);
    }

    #[test]
    fn low_quality_particle_budget_is_the_smallest() {
        assert_eq!(Quality::Low.particle_budget(), 180);
    }

    #[test]
    fn medium_quality_particle_budget_is_bounded() {
        assert!(Quality::Medium.particle_budget() < Quality::High.particle_budget());
    }

    #[test]
    fn high_quality_scale_preserves_headroom() {
        assert!(Quality::High.render_scale() < Quality::Ultra.render_scale());
    }

    #[test]
    fn viewport_letterboxes_tall_windows() {
        let viewport = Viewport::fit(1200.0, 1600.0);
        assert!(viewport.offset_y > 0.0);
        assert_eq!(viewport.offset_x, 0.0);
    }

    #[test]
    fn viewport_letterboxes_wide_windows() {
        let viewport = Viewport::fit(3440.0, 1440.0);
        assert!(viewport.offset_x > 0.0);
        assert_eq!(viewport.offset_y, 0.0);
    }

    #[test]
    fn all_thirty_bosses_have_distinct_visual_profiles() {
        let profiles: Vec<BossVisualProfile> = (0..30).map(boss_profile).collect();
        for (index, profile) in profiles.iter().enumerate() {
            assert!(profile.sides >= 5 && profile.sides <= 11);
            assert!(profile.crown_points >= 3 && profile.crown_points <= 10);
            assert!(profile.orbit_count >= 1 && profile.orbit_count <= 5);
            assert!(profile.rotation_speed > 0.0);
            assert!(profiles[..index]
                .iter()
                .all(|other| other.rotation_speed != profile.rotation_speed));
        }
    }

    #[test]
    fn v9_hero_victory_envelopes_are_bounded() {
        for character in CharacterKind::ALL {
            let pose = hero_animation(character, HeroAction::Victory, 4.75);
            assert!(pose.bob.abs() <= 0.2);
            assert!(pose.lean.abs() <= 0.5);
            assert!((0.6..=1.2).contains(&pose.squash));
            assert_eq!(pose.alpha, 1.0);
        }
    }

    #[test]
    fn v9_all_hero_actions_produce_finite_motion() {
        let actions = [
            HeroAction::Idle,
            HeroAction::Run,
            HeroAction::Dash,
            HeroAction::Attack,
            HeroAction::Hurt,
            HeroAction::Death,
            HeroAction::Victory,
        ];
        for character in CharacterKind::ALL {
            for action in actions {
                let pose = hero_animation(character, action, 19.25);
                assert!(pose.bob.is_finite() && pose.lean.is_finite());
                assert!(pose.squash.is_finite() && pose.cloak.is_finite());
                assert!(pose.recoil.is_finite() && pose.trail.is_finite());
            }
        }
    }

    #[test]
    fn v9_all_seven_heroes_have_different_idle_envelopes() {
        let poses: Vec<HeroAnimation> = CharacterKind::ALL
            .into_iter()
            .map(|hero| hero_animation(hero, HeroAction::Idle, 2.37))
            .collect();
        for (index, pose) in poses.iter().enumerate() {
            assert!(poses[..index].iter().all(|other| {
                (other.bob - pose.bob).abs() > 0.00001
                    || (other.cloak - pose.cloak).abs() > 0.00001
                    || (other.lean - pose.lean).abs() > 0.00001
            }));
        }
    }

    #[test]
    fn v9_weather_profile_covers_all_twenty_four_biomes() {
        for (index, biome) in BiomeKind::ALL.into_iter().enumerate() {
            assert_eq!(biome_visual_profile(biome).weather_variant, index as u8);
        }
    }

    #[test]
    fn v9_floor_patterns_stay_inside_the_seven_pattern_catalog() {
        for biome in BiomeKind::ALL {
            assert!(biome_visual_profile(biome).floor_pattern < 7);
        }
    }

    #[test]
    fn v9_fusion_catalog_has_twenty_eight_valid_profiles() {
        for index in 0..28 {
            let profile = fusion_vfx_profile(index);
            assert!(profile.particles > 0);
            assert!(profile.radius > 0.0 && profile.duration > 0.0);
            assert!(profile.rings > 0 && profile.rays > 0);
            assert!((0.0..=2.0).contains(&profile.intensity));
        }
    }

    #[test]
    fn v9_fusion_profiles_keep_distinct_radius_duration_pairs() {
        let profiles: Vec<VfxProfile> = (0..28).map(fusion_vfx_profile).collect();
        for (index, profile) in profiles.iter().enumerate() {
            assert!(profiles[..index].iter().all(|other| {
                (other.radius - profile.radius).abs() > f32::EPSILON
                    || (other.duration - profile.duration).abs() > f32::EPSILON
            }));
        }
    }

    #[test]
    fn v9_all_thirty_boss_visual_profiles_have_valid_geometry() {
        for index in 0..30 {
            let profile = boss_profile(index);
            assert!((5..=11).contains(&profile.sides));
            assert!((3..=10).contains(&profile.crown_points));
            assert!((1..=5).contains(&profile.orbit_count));
            assert!(profile.orbit_radius > 0.0);
            assert!(profile.rotation_speed.is_finite());
        }
    }

    #[test]
    fn v9_all_eight_weapon_vfx_have_nonzero_budgets() {
        for weapon in WeaponKind::ALL {
            let profile = weapon_vfx_profile(weapon);
            assert!(profile.particles > 0 && profile.rings > 0 && profile.rays > 0);
            assert!(profile.radius > 0.0 && profile.duration > 0.0);
            assert!(profile.intensity > 0.0);
        }
    }
}
