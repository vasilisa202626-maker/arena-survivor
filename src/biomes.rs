//! Wave-driven arena identities. Visual themes are deterministic and do not alter saves.

use crate::math::Rgba;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiomeKind {
    AshenFoundry,
    VerdantRift,
    FrozenSanctum,
    VoidCore,
    SunkenArchive,
    CrimsonCitadel,
    CrystalAbyss,
    StormSpire,
}

#[derive(Debug, Clone, Copy)]
pub struct Biome {
    pub kind: BiomeKind,
    pub name: &'static str,
    pub grid: Rgba,
    pub border: Rgba,
    pub accent: Rgba,
    pub background: Rgba,
}

impl Biome {
    /// (enemy HP, enemy speed, enemy damage) multipliers for this region.
    pub fn enemy_scaling(self) -> (f32, f32, f32) {
        match self.kind {
            BiomeKind::AshenFoundry => (1.05, 0.96, 1.05),
            BiomeKind::VerdantRift => (0.96, 1.08, 1.00),
            BiomeKind::FrozenSanctum => (1.10, 0.92, 0.95),
            BiomeKind::VoidCore => (1.08, 1.08, 1.08),
            BiomeKind::SunkenArchive => (0.92, 0.94, 1.12),
            BiomeKind::CrimsonCitadel => (1.14, 1.10, 1.06),
            BiomeKind::CrystalAbyss => (1.06, 1.02, 1.06),
            BiomeKind::StormSpire => (1.12, 1.05, 1.03),
        }
    }

    /// (interval seconds, zones per pulse, radius, damage, warning seconds).
    /// Each realm has a distinct arena hazard cadence and footprint.
    pub fn hazard_profile(self) -> (f32, usize, f32, f32, f32) {
        match self.kind {
            BiomeKind::AshenFoundry => (12.0, 2, 78.0, 18.0, 1.15),
            BiomeKind::VerdantRift => (10.0, 3, 62.0, 14.0, 1.30),
            BiomeKind::FrozenSanctum => (13.0, 2, 92.0, 16.0, 1.45),
            BiomeKind::VoidCore => (11.0, 3, 70.0, 20.0, 1.05),
            BiomeKind::SunkenArchive => (14.0, 2, 105.0, 17.0, 1.35),
            BiomeKind::CrimsonCitadel => (9.5, 2, 84.0, 22.0, 0.95),
            BiomeKind::CrystalAbyss => (12.5, 2, 88.0, 19.0, 1.20),
            BiomeKind::StormSpire => (9.0, 3, 72.0, 21.0, 1.00),
        }
    }

    /// (tank chance, runner chance) among ordinary wave spawns.
    pub fn enemy_mix(self) -> (f32, f32) {
        match self.kind {
            BiomeKind::AshenFoundry => (0.22, 0.24),
            BiomeKind::VerdantRift => (0.10, 0.42),
            BiomeKind::FrozenSanctum => (0.20, 0.18),
            BiomeKind::VoidCore => (0.18, 0.32),
            BiomeKind::SunkenArchive => (0.08, 0.22),
            BiomeKind::CrimsonCitadel => (0.24, 0.28),
            BiomeKind::CrystalAbyss => (0.14, 0.30),
            BiomeKind::StormSpire => (0.20, 0.34),
        }
    }
}

pub fn for_wave(wave: u32) -> Biome {
    let kind = match (wave.saturating_sub(1) / 4) % 8 {
        0 => BiomeKind::AshenFoundry,
        1 => BiomeKind::VerdantRift,
        2 => BiomeKind::FrozenSanctum,
        3 => BiomeKind::VoidCore,
        4 => BiomeKind::SunkenArchive,
        5 => BiomeKind::CrimsonCitadel,
        6 => BiomeKind::CrystalAbyss,
        _ => BiomeKind::StormSpire,
    };
    match kind {
        BiomeKind::AshenFoundry => Biome {
            kind,
            name: "Пепельная кузня",
            grid: Rgba::rgb(42, 48, 61),
            border: Rgba::rgb(120, 74, 63),
            accent: Rgba::rgb(251, 146, 60),
            background: Rgba::rgb(8, 10, 16),
        },
        BiomeKind::VerdantRift => Biome {
            kind,
            name: "Зелёный разлом",
            grid: Rgba::rgb(34, 62, 58),
            border: Rgba::rgb(54, 130, 104),
            accent: Rgba::rgb(74, 222, 128),
            background: Rgba::rgb(5, 15, 15),
        },
        BiomeKind::FrozenSanctum => Biome {
            kind,
            name: "Ледяное святилище",
            grid: Rgba::rgb(42, 60, 82),
            border: Rgba::rgb(91, 150, 190),
            accent: Rgba::rgb(125, 211, 252),
            background: Rgba::rgb(6, 12, 22),
        },
        BiomeKind::VoidCore => Biome {
            kind,
            name: "Ядро пустоты",
            grid: Rgba::rgb(58, 42, 75),
            border: Rgba::rgb(130, 82, 160),
            accent: Rgba::rgb(192, 132, 252),
            background: Rgba::rgb(12, 6, 20),
        },
        BiomeKind::SunkenArchive => Biome {
            kind,
            name: "Затонувший архив",
            grid: Rgba::rgb(35, 67, 76),
            border: Rgba::rgb(67, 154, 168),
            accent: Rgba::rgb(103, 232, 249),
            background: Rgba::rgb(5, 17, 25),
        },
        BiomeKind::CrimsonCitadel => Biome {
            kind,
            name: "Багровая цитадель",
            grid: Rgba::rgb(75, 38, 48),
            border: Rgba::rgb(170, 64, 82),
            accent: Rgba::rgb(251, 113, 133),
            background: Rgba::rgb(22, 7, 14),
        },
        BiomeKind::CrystalAbyss => Biome {
            kind,
            name: "Кристальная бездна",
            grid: Rgba::rgb(42, 56, 82),
            border: Rgba::rgb(110, 150, 220),
            accent: Rgba::rgb(150, 220, 255),
            background: Rgba::rgb(4, 10, 22),
        },
        BiomeKind::StormSpire => Biome {
            kind,
            name: "Грозовой шпиль",
            grid: Rgba::rgb(66, 60, 42),
            border: Rgba::rgb(170, 148, 62),
            accent: Rgba::rgb(253, 224, 71),
            background: Rgba::rgb(18, 14, 5),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_biome_has_a_bounded_hazard_profile() {
        for wave in [1, 5, 9, 13, 17, 21, 25, 29] {
            let (interval, count, radius, damage, warning) = for_wave(wave).hazard_profile();
            assert!((8.0..=15.0).contains(&interval));
            assert!((1..=3).contains(&count));
            assert!((50.0..=110.0).contains(&radius));
            assert!((10.0..=25.0).contains(&damage));
            assert!((0.8..=1.6).contains(&warning));
        }
    }

    #[test]
    fn biome_changes_every_four_waves_and_cycles() {
        assert_eq!(for_wave(1).kind, BiomeKind::AshenFoundry);
        assert_eq!(for_wave(5).kind, BiomeKind::VerdantRift);
        assert_eq!(for_wave(9).kind, BiomeKind::FrozenSanctum);
        assert_eq!(for_wave(13).kind, BiomeKind::VoidCore);
        assert_eq!(for_wave(17).kind, BiomeKind::SunkenArchive);
        assert_eq!(for_wave(21).kind, BiomeKind::CrimsonCitadel);
        assert_eq!(for_wave(25).kind, BiomeKind::CrystalAbyss);
        assert_eq!(for_wave(29).kind, BiomeKind::StormSpire);
        assert_eq!(for_wave(33).kind, BiomeKind::AshenFoundry);
    }

    #[test]
    fn new_biomes_have_distinct_identities() {
        let crystal = for_wave(25);
        let storm = for_wave(29);
        assert_eq!(crystal.kind, BiomeKind::CrystalAbyss);
        assert_eq!(storm.kind, BiomeKind::StormSpire);
        assert_ne!(crystal.name, storm.name);
        assert_ne!(crystal.accent, storm.accent);
        let (hp, speed, damage) = crystal.enemy_scaling();
        assert!(hp > 0.9 && speed > 0.9 && damage > 0.9);
        let (interval, count, radius, damage, warning) = storm.hazard_profile();
        assert!((8.0..=15.0).contains(&interval));
        assert!((1..=3).contains(&count));
        assert!(radius > 0.0 && damage > 0.0 && warning > 0.0);
    }
}
