//! Presentation-only helpers for the V8 visual direction.
//!
//! This module is deliberately `std`-only. It never feeds values back into the
//! simulation RNG, save data, combat stats, or fixed-step clock.

use crate::biomes::BiomeKind;
use crate::characters::CharacterKind;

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

    /// Maximum amount of ambient biome weather rendered per frame.
    /// This is a draw-only budget and never alters simulation particles or RNG.
    pub fn weather_budget(self) -> usize {
        match self {
            Self::Low => 18,
            Self::Medium => 36,
            Self::High => 54,
            Self::Ultra => 72,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Ultra,
            Self::Ultra => Self::Low,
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

    /// Safe margin converted from logical design units to physical screen pixels.
    pub fn safe_margin_pixels(self) -> f32 {
        self.safe_margin() * self.scale
    }
}

/// Internal render target dimensions for the selected quality preset.
/// UI is rendered separately at the native display resolution.
pub fn render_dimensions(width: u32, height: u32, quality: Quality) -> (u32, u32) {
    let viewport = Viewport::fit(width as f32, height as f32);
    let quality_scale = quality.render_scale().clamp(0.1, 1.0);
    let physical_width = viewport.width * viewport.scale * quality_scale;
    let physical_height = viewport.height * viewport.scale * quality_scale;
    (
        (physical_width.round() as u32).max(1),
        (physical_height.round() as u32).max(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn viewport_safe_area_is_scaled_to_physical_pixels() {
        let hd = Viewport::fit(1920.0, 1080.0);
        let qhd = Viewport::fit(2560.0, 1440.0);
        let uhd = Viewport::fit(3840.0, 2160.0);
        assert_eq!(hd.safe_margin_pixels(), 48.0);
        assert_eq!(qhd.safe_margin_pixels(), 64.0);
        assert_eq!(uhd.safe_margin_pixels(), 96.0);
    }

    #[test]
    fn quality_render_dimensions_preserve_display_aspect_ratio() {
        for (width, height) in [(1920, 1080), (2560, 1440), (3840, 2160)] {
            let ultra = render_dimensions(width, height, Quality::Ultra);
            assert_eq!(ultra, (width, height));
            let low = render_dimensions(width, height, Quality::Low);
            let medium = render_dimensions(width, height, Quality::Medium);
            let high = render_dimensions(width, height, Quality::High);
            assert!(low.0 < medium.0 && medium.0 < high.0 && high.0 < ultra.0);
            let source_ratio = width as f32 / height as f32;
            for (w, h) in [low, medium, high, ultra] {
                let ratio = w as f32 / h as f32;
                assert!((ratio - source_ratio).abs() < 0.002);
            }
        }
    }

    #[test]
    fn quality_weather_budget_is_monotonic_and_bounded() {
        let budgets: Vec<usize> = Quality::ALL
            .into_iter()
            .map(Quality::weather_budget)
            .collect();
        assert_eq!(budgets, vec![18, 36, 54, 72]);
        assert!(budgets.windows(2).all(|pair| pair[0] < pair[1]));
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
}
