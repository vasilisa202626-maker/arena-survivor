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
    ObsidianForge,
    AstralVault,
    SolarBastion,
    AbyssalRift,
    AetherSpire,
    CrimsonMarsh,
    RunicSanctuary,
    StarlightGlade,
    ShadowCatacomb,
    VenomHollow,
    IronCitadel,
    FrostPeak,
    ThunderPlateau,
    AstralNexus,
    DawnCitadel,
    DuskHollow,
}

impl BiomeKind {
    pub const ALL: [Self; 24] = [
        Self::AshenFoundry,
        Self::VerdantRift,
        Self::FrozenSanctum,
        Self::VoidCore,
        Self::SunkenArchive,
        Self::CrimsonCitadel,
        Self::CrystalAbyss,
        Self::StormSpire,
        Self::ObsidianForge,
        Self::AstralVault,
        Self::SolarBastion,
        Self::AbyssalRift,
        Self::AetherSpire,
        Self::CrimsonMarsh,
        Self::RunicSanctuary,
        Self::StarlightGlade,
        Self::ShadowCatacomb,
        Self::VenomHollow,
        Self::IronCitadel,
        Self::FrostPeak,
        Self::ThunderPlateau,
        Self::AstralNexus,
        Self::DawnCitadel,
        Self::DuskHollow,
    ];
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
            BiomeKind::ObsidianForge => (1.15, 0.98, 1.12),
            BiomeKind::AstralVault => (1.08, 1.12, 1.08),
            BiomeKind::SolarBastion => (1.16, 1.04, 1.10),
            BiomeKind::AbyssalRift => (1.10, 1.14, 1.14),
            BiomeKind::AetherSpire => (1.04, 1.10, 1.06),
            BiomeKind::CrimsonMarsh => (1.08, 0.96, 1.12),
            BiomeKind::RunicSanctuary => (1.14, 1.00, 1.08),
            BiomeKind::StarlightGlade => (0.98, 1.14, 1.04),
            BiomeKind::ShadowCatacomb => (1.06, 1.12, 1.10),
            BiomeKind::VenomHollow => (1.02, 1.08, 1.14),
            BiomeKind::IronCitadel => (1.18, 0.94, 1.12),
            BiomeKind::FrostPeak => (1.12, 0.92, 1.06),
            BiomeKind::ThunderPlateau => (1.06, 1.16, 1.10),
            BiomeKind::AstralNexus => (1.14, 1.12, 1.14),
            BiomeKind::DawnCitadel => (1.08, 1.06, 1.06),
            BiomeKind::DuskHollow => (1.06, 1.12, 1.08),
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
            BiomeKind::ObsidianForge => (10.5, 2, 95.0, 22.0, 1.10),
            BiomeKind::AstralVault => (9.5, 3, 76.0, 18.0, 1.05),
            BiomeKind::SolarBastion => (11.0, 2, 90.0, 20.0, 1.15),
            BiomeKind::AbyssalRift => (9.0, 3, 82.0, 23.0, 1.00),
            BiomeKind::AetherSpire => (10.0, 2, 80.0, 19.0, 1.10),
            BiomeKind::CrimsonMarsh => (11.5, 3, 74.0, 20.0, 1.15),
            BiomeKind::RunicSanctuary => (12.0, 2, 88.0, 21.0, 1.20),
            BiomeKind::StarlightGlade => (9.5, 3, 70.0, 17.0, 1.05),
            BiomeKind::ShadowCatacomb => (10.5, 2, 82.0, 22.0, 1.00),
            BiomeKind::VenomHollow => (9.0, 3, 68.0, 19.0, 1.05),
            BiomeKind::IronCitadel => (13.0, 2, 96.0, 23.0, 1.25),
            BiomeKind::FrostPeak => (12.5, 2, 92.0, 18.0, 1.30),
            BiomeKind::ThunderPlateau => (8.5, 3, 72.0, 20.0, 0.95),
            BiomeKind::AstralNexus => (10.0, 3, 84.0, 22.0, 1.00),
            BiomeKind::DawnCitadel => (10.5, 2, 82.0, 19.0, 1.10),
            BiomeKind::DuskHollow => (9.5, 3, 74.0, 18.0, 1.05),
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
            BiomeKind::ObsidianForge => (0.28, 0.20),
            BiomeKind::AstralVault => (0.12, 0.38),
            BiomeKind::SolarBastion => (0.24, 0.24),
            BiomeKind::AbyssalRift => (0.16, 0.36),
            BiomeKind::AetherSpire => (0.14, 0.34),
            BiomeKind::CrimsonMarsh => (0.22, 0.24),
            BiomeKind::RunicSanctuary => (0.24, 0.22),
            BiomeKind::StarlightGlade => (0.10, 0.40),
            BiomeKind::ShadowCatacomb => (0.16, 0.32),
            BiomeKind::VenomHollow => (0.14, 0.36),
            BiomeKind::IronCitadel => (0.30, 0.18),
            BiomeKind::FrostPeak => (0.22, 0.20),
            BiomeKind::ThunderPlateau => (0.16, 0.38),
            BiomeKind::AstralNexus => (0.18, 0.34),
            BiomeKind::DawnCitadel => (0.18, 0.30),
            BiomeKind::DuskHollow => (0.14, 0.34),
        }
    }
}

pub fn for_wave(wave: u32) -> Biome {
    let kind = match (wave.saturating_sub(1) / 4) % 24 {
        0 => BiomeKind::AshenFoundry,
        1 => BiomeKind::VerdantRift,
        2 => BiomeKind::FrozenSanctum,
        3 => BiomeKind::VoidCore,
        4 => BiomeKind::SunkenArchive,
        5 => BiomeKind::CrimsonCitadel,
        6 => BiomeKind::CrystalAbyss,
        7 => BiomeKind::StormSpire,
        8 => BiomeKind::ObsidianForge,
        9 => BiomeKind::AstralVault,
        10 => BiomeKind::SolarBastion,
        11 => BiomeKind::AbyssalRift,
        12 => BiomeKind::AetherSpire,
        13 => BiomeKind::CrimsonMarsh,
        14 => BiomeKind::RunicSanctuary,
        15 => BiomeKind::StarlightGlade,
        16 => BiomeKind::ShadowCatacomb,
        17 => BiomeKind::VenomHollow,
        18 => BiomeKind::IronCitadel,
        19 => BiomeKind::FrostPeak,
        20 => BiomeKind::ThunderPlateau,
        21 => BiomeKind::AstralNexus,
        22 => BiomeKind::DawnCitadel,
        _ => BiomeKind::DuskHollow,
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
        BiomeKind::ObsidianForge => Biome {
            kind,
            name: "Обсидиановая кузня",
            grid: Rgba::rgb(52, 36, 40),
            border: Rgba::rgb(160, 72, 46),
            accent: Rgba::rgb(249, 115, 22),
            background: Rgba::rgb(14, 7, 9),
        },
        BiomeKind::AstralVault => Biome {
            kind,
            name: "Астральный чертог",
            grid: Rgba::rgb(40, 48, 86),
            border: Rgba::rgb(99, 102, 241),
            accent: Rgba::rgb(165, 180, 252),
            background: Rgba::rgb(7, 9, 24),
        },
        BiomeKind::SolarBastion => Biome {
            kind,
            name: "Солнечный бастион",
            grid: Rgba::rgb(72, 56, 36),
            border: Rgba::rgb(217, 119, 6),
            accent: Rgba::rgb(252, 211, 77),
            background: Rgba::rgb(20, 14, 4),
        },
        BiomeKind::AbyssalRift => Biome {
            kind,
            name: "Разлом бездны",
            grid: Rgba::rgb(48, 32, 70),
            border: Rgba::rgb(147, 51, 234),
            accent: Rgba::rgb(216, 180, 254),
            background: Rgba::rgb(10, 4, 18),
        },
        BiomeKind::AetherSpire => Biome {
            kind,
            name: "Эфирный шпиль",
            grid: Rgba::rgb(42, 60, 88),
            border: Rgba::rgb(96, 165, 250),
            accent: Rgba::rgb(147, 197, 253),
            background: Rgba::rgb(6, 12, 26),
        },
        BiomeKind::CrimsonMarsh => Biome {
            kind,
            name: "Багровая топь",
            grid: Rgba::rgb(68, 36, 44),
            border: Rgba::rgb(190, 58, 82),
            accent: Rgba::rgb(251, 113, 133),
            background: Rgba::rgb(18, 6, 12),
        },
        BiomeKind::RunicSanctuary => Biome {
            kind,
            name: "Руническое святилище",
            grid: Rgba::rgb(46, 54, 68),
            border: Rgba::rgb(148, 163, 184),
            accent: Rgba::rgb(226, 232, 240),
            background: Rgba::rgb(10, 14, 22),
        },
        BiomeKind::StarlightGlade => Biome {
            kind,
            name: "Звёздная поляна",
            grid: Rgba::rgb(48, 42, 78),
            border: Rgba::rgb(168, 85, 247),
            accent: Rgba::rgb(216, 180, 254),
            background: Rgba::rgb(11, 7, 24),
        },
        BiomeKind::ShadowCatacomb => Biome {
            kind,
            name: "Теневые катакомбы",
            grid: Rgba::rgb(38, 42, 52),
            border: Rgba::rgb(100, 116, 139),
            accent: Rgba::rgb(148, 163, 184),
            background: Rgba::rgb(7, 9, 14),
        },
        BiomeKind::VenomHollow => Biome {
            kind,
            name: "Ядовитая лощина",
            grid: Rgba::rgb(34, 64, 48),
            border: Rgba::rgb(74, 222, 128),
            accent: Rgba::rgb(134, 239, 172),
            background: Rgba::rgb(5, 16, 10),
        },
        BiomeKind::IronCitadel => Biome {
            kind,
            name: "Железная цитадель",
            grid: Rgba::rgb(56, 58, 64),
            border: Rgba::rgb(156, 163, 175),
            accent: Rgba::rgb(209, 213, 219),
            background: Rgba::rgb(12, 14, 18),
        },
        BiomeKind::FrostPeak => Biome {
            kind,
            name: "Ледяная вершина",
            grid: Rgba::rgb(40, 62, 84),
            border: Rgba::rgb(56, 189, 248),
            accent: Rgba::rgb(186, 230, 253),
            background: Rgba::rgb(5, 14, 24),
        },
        BiomeKind::ThunderPlateau => Biome {
            kind,
            name: "Грозовое плато",
            grid: Rgba::rgb(62, 58, 38),
            border: Rgba::rgb(250, 204, 21),
            accent: Rgba::rgb(254, 240, 138),
            background: Rgba::rgb(16, 14, 5),
        },
        BiomeKind::AstralNexus => Biome {
            kind,
            name: "Астральный нексус",
            grid: Rgba::rgb(44, 44, 88),
            border: Rgba::rgb(129, 140, 248),
            accent: Rgba::rgb(199, 210, 254),
            background: Rgba::rgb(8, 8, 26),
        },
        BiomeKind::DawnCitadel => Biome {
            kind,
            name: "Цитадель рассвета",
            grid: Rgba::rgb(72, 62, 42),
            border: Rgba::rgb(234, 179, 8),
            accent: Rgba::rgb(254, 240, 138),
            background: Rgba::rgb(18, 15, 6),
        },
        BiomeKind::DuskHollow => Biome {
            kind,
            name: "Сумрачная лощина",
            grid: Rgba::rgb(64, 42, 68),
            border: Rgba::rgb(219, 39, 119),
            accent: Rgba::rgb(249, 168, 212),
            background: Rgba::rgb(16, 8, 18),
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
        assert_eq!(for_wave(33).kind, BiomeKind::ObsidianForge);
        assert_eq!(for_wave(37).kind, BiomeKind::AstralVault);
        assert_eq!(for_wave(41).kind, BiomeKind::SolarBastion);
        assert_eq!(for_wave(45).kind, BiomeKind::AbyssalRift);
        assert_eq!(for_wave(49).kind, BiomeKind::AetherSpire);
        assert_eq!(for_wave(89).kind, BiomeKind::DawnCitadel);
        assert_eq!(for_wave(97).kind, BiomeKind::AshenFoundry);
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

    #[test]
    fn all_24_biomes_have_unique_names_and_bounded_profiles() {
        assert_eq!(BiomeKind::ALL.len(), 24);
        let mut names = std::collections::HashSet::new();
        for (idx, kind) in BiomeKind::ALL.iter().enumerate() {
            let biome = for_wave((idx as u32) * 4 + 1);
            assert_eq!(biome.kind, *kind);
            assert!(
                names.insert(biome.name),
                "duplicate biome name: {}",
                biome.name
            );
            let (hp, speed, damage) = biome.enemy_scaling();
            assert!(hp > 0.8 && speed > 0.8 && damage > 0.8);
            let (interval, count, radius, haz_dmg, warning) = biome.hazard_profile();
            assert!((8.0..=15.0).contains(&interval));
            assert!((1..=3).contains(&count));
            assert!((50.0..=110.0).contains(&radius));
            assert!((10.0..=25.0).contains(&haz_dmg));
            assert!((0.8..=1.6).contains(&warning));
        }
    }
}
