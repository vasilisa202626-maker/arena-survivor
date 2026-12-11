//! Wave-driven arena identities with declarative gameplay mechanics, hazard profiles, and enemy scaling.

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

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|b| *b == self).unwrap_or(0)
    }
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

#[derive(Debug, Clone, Copy)]
struct BiomeEntry {
    biome: Biome,
    enemy_scaling: (f32, f32, f32),
    hazard_profile: (f32, usize, f32, f32, f32),
    enemy_mix: (f32, f32),
    effect_name: &'static str,
    effect_desc: &'static str,
    player_speed_mult: f32,
    cooldown_mult: f32,
}

const BIOME_CATALOG: [BiomeEntry; 24] = [
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::AshenFoundry,
            name: "Пепельная кузня",
            grid: Rgba::rgb(46, 30, 26),
            border: Rgba::rgb(245, 118, 66),
            accent: Rgba::rgb(255, 168, 92),
            background: Rgba::rgb(13, 14, 18),
        },
        enemy_scaling: (1.05, 0.96, 1.05),
        hazard_profile: (12.0, 2, 78.0, 18.0, 1.15),
        enemy_mix: (0.22, 0.24),
        effect_name: "Жар горна",
        effect_desc: "Шлаковые выбросы каждые 12с и ускоренный темп атак (+4% КД)",
        player_speed_mult: 1.00,
        cooldown_mult: 0.96,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::VerdantRift,
            name: "Изумрудный разлом",
            grid: Rgba::rgb(24, 46, 32),
            border: Rgba::rgb(74, 222, 128),
            accent: Rgba::rgb(134, 239, 172),
            background: Rgba::rgb(10, 18, 14),
        },
        enemy_scaling: (0.96, 1.08, 1.00),
        hazard_profile: (10.0, 3, 62.0, 14.0, 1.30),
        enemy_mix: (0.10, 0.42),
        effect_name: "Колючие споры",
        effect_desc: "Тройные поля спор и высокая доля быстрых бегунов",
        player_speed_mult: 0.98,
        cooldown_mult: 0.98,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::FrozenSanctum,
            name: "Ледяной предел",
            grid: Rgba::rgb(24, 42, 58),
            border: Rgba::rgb(103, 232, 249),
            accent: Rgba::rgb(165, 243, 252),
            background: Rgba::rgb(10, 16, 26),
        },
        enemy_scaling: (1.10, 0.92, 0.95),
        hazard_profile: (13.0, 2, 92.0, 16.0, 1.45),
        enemy_mix: (0.20, 0.18),
        effect_name: "Стужа святилища",
        effect_desc: "Широкие ледяные обрушения и замедление на -3% скорости",
        player_speed_mult: 0.97,
        cooldown_mult: 1.00,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::VoidCore,
            name: "Ядро пустоты",
            grid: Rgba::rgb(36, 26, 54),
            border: Rgba::rgb(192, 132, 252),
            accent: Rgba::rgb(216, 180, 254),
            background: Rgba::rgb(12, 10, 20),
        },
        enemy_scaling: (1.08, 1.08, 1.08),
        hazard_profile: (11.0, 3, 70.0, 20.0, 1.05),
        enemy_mix: (0.18, 0.32),
        effect_name: "Гравитация пустоты",
        effect_desc: "Быстрые разломы с коротким телеграфом и +3% скорости",
        player_speed_mult: 1.03,
        cooldown_mult: 1.02,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::SunkenArchive,
            name: "Затонувший архив",
            grid: Rgba::rgb(22, 44, 48),
            border: Rgba::rgb(45, 212, 191),
            accent: Rgba::rgb(94, 234, 212),
            background: Rgba::rgb(8, 16, 20),
        },
        enemy_scaling: (0.92, 0.94, 1.12),
        hazard_profile: (14.0, 2, 105.0, 17.0, 1.35),
        enemy_mix: (0.08, 0.22),
        effect_name: "Арканный резонанс",
        effect_desc: "Крупные рунические круги и ускорение перезарядки на 4%",
        player_speed_mult: 1.00,
        cooldown_mult: 0.96,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::CrimsonCitadel,
            name: "Багровая цитадель",
            grid: Rgba::rgb(52, 22, 28),
            border: Rgba::rgb(248, 113, 113),
            accent: Rgba::rgb(252, 165, 165),
            background: Rgba::rgb(18, 8, 12),
        },
        enemy_scaling: (1.14, 1.10, 1.06),
        hazard_profile: (9.5, 2, 84.0, 22.0, 0.95),
        enemy_mix: (0.24, 0.28),
        effect_name: "Кровавый натиск",
        effect_desc: "Агрессивные удары с высоким уроном и частыми элитами",
        player_speed_mult: 1.02,
        cooldown_mult: 0.98,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::CrystalAbyss,
            name: "Кристальная бездна",
            grid: Rgba::rgb(24, 44, 62),
            border: Rgba::rgb(56, 189, 248),
            accent: Rgba::rgb(125, 211, 252),
            background: Rgba::rgb(8, 14, 24),
        },
        enemy_scaling: (1.06, 1.02, 1.06),
        hazard_profile: (12.5, 2, 88.0, 19.0, 1.20),
        enemy_mix: (0.14, 0.30),
        effect_name: "Призма осколков",
        effect_desc: "Кристальные взрывы и повышенная мобильность (+2% скорости)",
        player_speed_mult: 1.02,
        cooldown_mult: 1.00,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::StormSpire,
            name: "Грозовой шпиль",
            grid: Rgba::rgb(34, 34, 58),
            border: Rgba::rgb(129, 140, 248),
            accent: Rgba::rgb(165, 180, 252),
            background: Rgba::rgb(10, 12, 22),
        },
        enemy_scaling: (1.12, 1.05, 1.03),
        hazard_profile: (9.0, 3, 72.0, 21.0, 1.00),
        enemy_mix: (0.20, 0.34),
        effect_name: "Разряды бури",
        effect_desc: "Частые молнии каждые 9с и порывы ветра (+3% скорости)",
        player_speed_mult: 1.03,
        cooldown_mult: 0.98,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::ObsidianForge,
            name: "Обсидиановая кузня",
            grid: Rgba::rgb(58, 28, 22),
            border: Rgba::rgb(255, 120, 40),
            accent: Rgba::rgb(255, 180, 100),
            background: Rgba::rgb(18, 10, 8),
        },
        enemy_scaling: (1.15, 0.98, 1.12),
        hazard_profile: (10.5, 2, 95.0, 22.0, 1.10),
        enemy_mix: (0.28, 0.20),
        effect_name: "Магмовые плиты",
        effect_desc: "Тяжёлые танки и раскалённые плиты высокого урона",
        player_speed_mult: 0.98,
        cooldown_mult: 0.97,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::AstralVault,
            name: "Астральный свод",
            grid: Rgba::rgb(28, 24, 58),
            border: Rgba::rgb(167, 139, 250),
            accent: Rgba::rgb(216, 180, 254),
            background: Rgba::rgb(10, 8, 22),
        },
        enemy_scaling: (1.08, 1.12, 1.08),
        hazard_profile: (9.5, 3, 76.0, 18.0, 1.05),
        enemy_mix: (0.12, 0.38),
        effect_name: "Звёздный поток",
        effect_desc: "Тройные астральные импульсы и ускорение КД на 3%",
        player_speed_mult: 1.01,
        cooldown_mult: 0.97,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::SolarBastion,
            name: "Солнечный бастион",
            grid: Rgba::rgb(56, 46, 20),
            border: Rgba::rgb(250, 204, 21),
            accent: Rgba::rgb(254, 240, 138),
            background: Rgba::rgb(18, 14, 6),
        },
        enemy_scaling: (1.16, 1.04, 1.10),
        hazard_profile: (11.0, 2, 90.0, 20.0, 1.15),
        enemy_mix: (0.24, 0.24),
        effect_name: "Солнечная вспышка",
        effect_desc: "Мощные солнечные столпы и плотный строй стражей",
        player_speed_mult: 1.00,
        cooldown_mult: 0.98,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::AbyssalRift,
            name: "Бездонный разлом",
            grid: Rgba::rgb(18, 42, 52),
            border: Rgba::rgb(34, 211, 238),
            accent: Rgba::rgb(165, 243, 252),
            background: Rgba::rgb(6, 14, 18),
        },
        enemy_scaling: (1.10, 1.14, 1.14),
        hazard_profile: (9.0, 3, 82.0, 23.0, 1.00),
        enemy_mix: (0.16, 0.36),
        effect_name: "Давление бездны",
        effect_desc: "Высокий урон зон бездны и стремительные прорывы",
        player_speed_mult: 0.99,
        cooldown_mult: 0.98,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::AetherSpire,
            name: "Эфирный шпиль",
            grid: Rgba::rgb(42, 32, 60),
            border: Rgba::rgb(217, 70, 239),
            accent: Rgba::rgb(240, 171, 252),
            background: Rgba::rgb(14, 10, 24),
        },
        enemy_scaling: (1.04, 1.10, 1.06),
        hazard_profile: (10.0, 2, 80.0, 19.0, 1.10),
        enemy_mix: (0.14, 0.34),
        effect_name: "Эфирный вихрь",
        effect_desc: "Ускоренная перезарядка умений (-4% КД) в центре шпиля",
        player_speed_mult: 1.02,
        cooldown_mult: 0.96,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::CrimsonMarsh,
            name: "Багровая топь",
            grid: Rgba::rgb(48, 24, 26),
            border: Rgba::rgb(244, 63, 94),
            accent: Rgba::rgb(253, 164, 175),
            background: Rgba::rgb(16, 8, 10),
        },
        enemy_scaling: (1.08, 0.96, 1.12),
        hazard_profile: (11.5, 3, 74.0, 20.0, 1.15),
        enemy_mix: (0.22, 0.24),
        effect_name: "Вязкая трясина",
        effect_desc: "Тройные болотные выбросы и снижение скорости на -3%",
        player_speed_mult: 0.97,
        cooldown_mult: 0.99,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::RunicSanctuary,
            name: "Рунное святилище",
            grid: Rgba::rgb(26, 46, 52),
            border: Rgba::rgb(45, 212, 191),
            accent: Rgba::rgb(153, 246, 228),
            background: Rgba::rgb(8, 18, 20),
        },
        enemy_scaling: (1.14, 1.00, 1.08),
        hazard_profile: (12.0, 2, 88.0, 21.0, 1.20),
        enemy_mix: (0.24, 0.22),
        effect_name: "Древние печати",
        effect_desc: "Рунные взрывы большого радиуса и усиление темпа (-3% КД)",
        player_speed_mult: 1.00,
        cooldown_mult: 0.97,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::StarlightGlade,
            name: "Звёздная поляна",
            grid: Rgba::rgb(22, 48, 38),
            border: Rgba::rgb(52, 211, 153),
            accent: Rgba::rgb(167, 243, 208),
            background: Rgba::rgb(8, 18, 14),
        },
        enemy_scaling: (0.98, 1.14, 1.04),
        hazard_profile: (9.5, 3, 70.0, 17.0, 1.05),
        enemy_mix: (0.10, 0.40),
        effect_name: "Лунный ветер",
        effect_desc: "Лёгкость шага (+4% скорости) против стай быстрых врагов",
        player_speed_mult: 1.04,
        cooldown_mult: 1.00,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::ShadowCatacomb,
            name: "Теневые катакомбы",
            grid: Rgba::rgb(32, 26, 42),
            border: Rgba::rgb(148, 163, 184),
            accent: Rgba::rgb(226, 232, 240),
            background: Rgba::rgb(10, 8, 14),
        },
        enemy_scaling: (1.06, 1.12, 1.10),
        hazard_profile: (10.5, 2, 82.0, 22.0, 1.00),
        enemy_mix: (0.16, 0.32),
        effect_name: "Мгла склепа",
        effect_desc: "Быстрые теневые ловушки с коротким предупреждением 1.0с",
        player_speed_mult: 1.01,
        cooldown_mult: 0.99,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::VenomHollow,
            name: "Ядовитая лощина",
            grid: Rgba::rgb(32, 48, 22),
            border: Rgba::rgb(163, 230, 53),
            accent: Rgba::rgb(217, 249, 157),
            background: Rgba::rgb(10, 16, 8),
        },
        enemy_scaling: (1.02, 1.08, 1.14),
        hazard_profile: (9.0, 3, 68.0, 19.0, 1.05),
        enemy_mix: (0.14, 0.36),
        effect_name: "Кислотный туман",
        effect_desc: "Плотные тройные лужи яда каждые 9с",
        player_speed_mult: 0.99,
        cooldown_mult: 0.99,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::IronCitadel,
            name: "Железная цитадель",
            grid: Rgba::rgb(42, 42, 48),
            border: Rgba::rgb(245, 158, 11),
            accent: Rgba::rgb(252, 211, 77),
            background: Rgba::rgb(14, 14, 18),
        },
        enemy_scaling: (1.18, 0.94, 1.12),
        hazard_profile: (13.0, 2, 96.0, 23.0, 1.25),
        enemy_mix: (0.30, 0.18),
        effect_name: "Сейсмоудар пресса",
        effect_desc: "Максимальная доля танков и тяжёлые удары пресса",
        player_speed_mult: 0.98,
        cooldown_mult: 0.98,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::FrostPeak,
            name: "Ледяной пик",
            grid: Rgba::rgb(28, 46, 68),
            border: Rgba::rgb(96, 165, 250),
            accent: Rgba::rgb(191, 219, 254),
            background: Rgba::rgb(8, 14, 24),
        },
        enemy_scaling: (1.12, 0.92, 1.06),
        hazard_profile: (12.5, 2, 92.0, 18.0, 1.30),
        enemy_mix: (0.24, 0.20),
        effect_name: "Горный буран",
        effect_desc: "Морозные глыбы по широкому радиусу и встречный ветер",
        player_speed_mult: 0.97,
        cooldown_mult: 0.99,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::ThunderPlateau,
            name: "Громовое плато",
            grid: Rgba::rgb(36, 36, 64),
            border: Rgba::rgb(99, 102, 241),
            accent: Rgba::rgb(165, 180, 252),
            background: Rgba::rgb(10, 10, 22),
        },
        enemy_scaling: (1.06, 1.16, 1.10),
        hazard_profile: (8.5, 3, 72.0, 20.0, 0.95),
        enemy_mix: (0.14, 0.40),
        effect_name: "Статический заряд",
        effect_desc: "Самый частый цикл молний (8.5с) и ускорение (+3% скорости)",
        player_speed_mult: 1.03,
        cooldown_mult: 0.97,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::AstralNexus,
            name: "Астральный нексус",
            grid: Rgba::rgb(46, 26, 62),
            border: Rgba::rgb(232, 121, 249),
            accent: Rgba::rgb(245, 208, 254),
            background: Rgba::rgb(14, 8, 22),
        },
        enemy_scaling: (1.14, 1.12, 1.14),
        hazard_profile: (10.0, 3, 84.0, 22.0, 1.00),
        enemy_mix: (0.18, 0.34),
        effect_name: "Схождение линий",
        effect_desc: "Мощные разломы нексуса и синергия перезарядки (-4% КД)",
        player_speed_mult: 1.02,
        cooldown_mult: 0.96,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::DawnCitadel,
            name: "Рассветная цитадель",
            grid: Rgba::rgb(52, 42, 22),
            border: Rgba::rgb(251, 191, 36),
            accent: Rgba::rgb(254, 240, 138),
            background: Rgba::rgb(18, 15, 6),
        },
        enemy_scaling: (1.08, 1.06, 1.06),
        hazard_profile: (10.5, 2, 82.0, 19.0, 1.10),
        enemy_mix: (0.18, 0.30),
        effect_name: "Свет зари",
        effect_desc: "Сбалансированная арена с чистой видимостью и +2% скорости",
        player_speed_mult: 1.02,
        cooldown_mult: 0.98,
    },
    BiomeEntry {
        biome: Biome {
            kind: BiomeKind::DuskHollow,
            name: "Сумрачная лощина",
            grid: Rgba::rgb(64, 42, 68),
            border: Rgba::rgb(219, 39, 119),
            accent: Rgba::rgb(249, 168, 212),
            background: Rgba::rgb(16, 8, 18),
        },
        enemy_scaling: (1.06, 1.12, 1.08),
        hazard_profile: (9.5, 3, 74.0, 18.0, 1.05),
        enemy_mix: (0.14, 0.34),
        effect_name: "Охота в сумерках",
        effect_desc: "Стремительные ночные стычки и три зоны сумерек каждые 9.5с",
        player_speed_mult: 1.03,
        cooldown_mult: 0.98,
    },
];

impl Biome {
    /// (enemy HP, enemy speed, enemy damage) multipliers for this region.
    pub fn enemy_scaling(self) -> (f32, f32, f32) {
        BIOME_CATALOG[self.kind.index()].enemy_scaling
    }

    /// (interval seconds, zones per pulse, radius, damage, warning seconds).
    /// Each realm has a distinct arena hazard cadence and footprint.
    pub fn hazard_profile(self) -> (f32, usize, f32, f32, f32) {
        BIOME_CATALOG[self.kind.index()].hazard_profile
    }

    /// (tank chance, runner chance) among ordinary wave spawns.
    pub fn enemy_mix(self) -> (f32, f32) {
        BIOME_CATALOG[self.kind.index()].enemy_mix
    }

    /// (effect_name, effect_description) for HUD and Codex.
    pub fn effect_info(self) -> (&'static str, &'static str) {
        let entry = &BIOME_CATALOG[self.kind.index()];
        (entry.effect_name, entry.effect_desc)
    }

    /// (player_speed_mult, cooldown_mult) subtle regional modifiers.
    pub fn combat_modifiers(self) -> (f32, f32) {
        let entry = &BIOME_CATALOG[self.kind.index()];
        (entry.player_speed_mult, entry.cooldown_mult)
    }
}

pub fn for_wave(wave: u32) -> Biome {
    let idx = ((wave.saturating_sub(1) / 4) as usize) % 24;
    BIOME_CATALOG[idx].biome
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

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
        let mut names = HashSet::new();
        let mut effects = HashSet::new();
        let mut descs = HashSet::new();
        let mut hazards = HashSet::new();
        for (idx, kind) in BiomeKind::ALL.iter().enumerate() {
            let biome = for_wave((idx as u32) * 4 + 1);
            assert_eq!(biome.kind, *kind);
            assert!(
                names.insert(biome.name),
                "duplicate biome name: {}",
                biome.name
            );
            let (eff_name, eff_desc) = biome.effect_info();
            assert!(effects.insert(eff_name), "duplicate effect: {}", eff_name);
            assert!(
                descs.insert(eff_desc),
                "duplicate effect desc: {}",
                eff_desc
            );
            let (hp, speed, damage) = biome.enemy_scaling();
            assert!(hp > 0.8 && speed > 0.8 && damage > 0.8);
            let (interval, count, radius, haz_dmg, warning) = biome.hazard_profile();
            assert!((8.0..=15.0).contains(&interval));
            assert!((1..=3).contains(&count));
            assert!((50.0..=110.0).contains(&radius));
            assert!((10.0..=25.0).contains(&haz_dmg));
            assert!((0.8..=1.6).contains(&warning));
            let key = (
                (interval * 100.0) as u32,
                count,
                radius as u32,
                haz_dmg as u32,
                (warning * 100.0) as u32,
            );
            assert!(
                hazards.insert(key),
                "duplicate hazard profile for {:?}",
                kind
            );
            let (ps, cd) = biome.combat_modifiers();
            assert!((0.94..=1.06).contains(&ps));
            assert!((0.94..=1.06).contains(&cd));
        }
    }

    #[test]
    fn biome_index_roundtrips_with_all_array() {
        for (i, k) in BiomeKind::ALL.iter().enumerate() {
            assert_eq!(k.index(), i);
        }
    }

    #[test]
    fn every_biome_has_valid_enemy_mix_summing_below_one() {
        for (i, _) in BiomeKind::ALL.iter().enumerate() {
            let (tank, runner) = for_wave((i as u32) * 4 + 1).enemy_mix();
            assert!(tank > 0.0 && runner > 0.0);
            assert!(tank + runner <= 0.70);
        }
    }

    #[test]
    fn every_biome_has_distinct_trial_and_secret_room() {
        let mut trial_names = HashSet::new();
        let mut room_names = HashSet::new();
        for kind in BiomeKind::ALL {
            let tr = crate::trials::RealmTrial::for_biome(kind);
            let sr = crate::secret_rooms::SecretRoom::for_biome(kind);
            assert!(trial_names.insert(tr.name), "dup trial: {}", tr.name);
            assert!(room_names.insert(sr.name), "dup room: {}", sr.name);
        }
    }

    #[test]
    fn every_biome_has_valid_arena_event_at_wave_start() {
        for (i, kind) in BiomeKind::ALL.iter().enumerate() {
            let ev = crate::arena_events::for_wave((i as u32) * 4 + 1, *kind);
            assert!(!ev.name.is_empty());
            assert!(!ev.description.is_empty());
        }
    }

    #[test]
    fn every_biome_has_positive_enemy_scaling() {
        for (i, _) in BiomeKind::ALL.iter().enumerate() {
            let (hp, spd, dmg) = for_wave((i as u32) * 4 + 1).enemy_scaling();
            assert!((0.85..=1.30).contains(&hp));
            assert!((0.85..=1.30).contains(&spd));
            assert!((0.85..=1.30).contains(&dmg));
        }
    }

    #[test]
    fn biome_wave_progression_repeats_every_96_waves() {
        for w in 1..=96 {
            assert_eq!(for_wave(w).kind, for_wave(w + 96).kind);
        }
    }

    #[test]
    fn biome_combat_modifiers_stay_balanced_around_one() {
        let mut sum_speed = 0.0;
        let mut sum_cd = 0.0;
        for (i, _) in BiomeKind::ALL.iter().enumerate() {
            let (ps, cd) = for_wave((i as u32) * 4 + 1).combat_modifiers();
            sum_speed += ps;
            sum_cd += cd;
        }
        let avg_speed = sum_speed / 24.0;
        let avg_cd = sum_cd / 24.0;
        assert!((0.98..=1.02).contains(&avg_speed));
        assert!((0.96..=1.01).contains(&avg_cd));
    }

    #[test]
    fn biome_colors_have_non_zero_contrast() {
        for (i, _) in BiomeKind::ALL.iter().enumerate() {
            let b = for_wave((i as u32) * 4 + 1);
            assert_ne!(b.accent.r, b.background.r);
            assert_ne!(b.border.g, b.background.g);
        }
    }
}
