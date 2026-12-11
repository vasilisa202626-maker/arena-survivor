//! Deterministic arena events. Each wave gets one readable combat modifier.
//!
//! Events are derived from the wave number and biome, so they do not consume
//! simulation RNG and require no save-file migration.

use crate::biomes::BiomeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaEventKind {
    Ashfall,
    Overgrowth,
    Whiteout,
    VoidSurge,
    BloodTide,
    IronRain,
    EchoStorm,
    GoldenHunt,
    CrystalResonance,
    StormFront,
    ObsidianEruption,
    AstralAlignment,
    SolarFlare,
    Frostbite,
    AetherMist,
    CrimsonMoon,
    GravityWell,
    ThunderSquall,
    IronPhalanx,
    ShadowSwarm,
    Starfall,
    TitanMarch,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArenaEvent {
    pub kind: ArenaEventKind,
    pub name: &'static str,
    pub description: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub count: f32,
    pub tank_delta: f32,
    pub runner_delta: f32,
    pub elite_interval: f32,
}

impl ArenaEvent {
    pub fn profile(kind: ArenaEventKind) -> Self {
        let (name, description, hp, speed, damage, count, tank_delta, runner_delta, elite_interval) =
            match kind {
                ArenaEventKind::Ashfall => (
                    "ПЕПЕЛЬНЫЙ ШТОРМ",
                    "Больше врагов, повышенная стойкость",
                    1.08,
                    0.96,
                    1.05,
                    1.10,
                    0.04,
                    -0.02,
                    1.0,
                ),
                ArenaEventKind::Overgrowth => (
                    "БУЙНЫЙ РОСТ",
                    "Быстрые стаи, меньше бронированных врагов",
                    0.94,
                    1.12,
                    1.0,
                    1.12,
                    -0.04,
                    0.08,
                    1.0,
                ),
                ArenaEventKind::Whiteout => (
                    "БЕЛАЯ МГЛА",
                    "Медленные, но крепкие противники",
                    1.10,
                    0.88,
                    0.92,
                    0.96,
                    0.05,
                    -0.04,
                    1.08,
                ),
                ArenaEventKind::VoidSurge => (
                    "ВСПЛЕСК ПУСТОТЫ",
                    "Все противники опаснее",
                    1.08,
                    1.08,
                    1.08,
                    1.04,
                    0.0,
                    0.02,
                    0.92,
                ),
                ArenaEventKind::BloodTide => (
                    "КРОВАВЫЙ ПРИЛИВ",
                    "Быстрые и многочисленные стаи",
                    0.96,
                    1.14,
                    1.10,
                    1.18,
                    -0.03,
                    0.08,
                    0.88,
                ),
                ArenaEventKind::IronRain => (
                    "ЖЕЛЕЗНЫЙ ДОЖДЬ",
                    "Больше тяжёлых противников",
                    1.18,
                    0.92,
                    1.08,
                    0.96,
                    0.12,
                    -0.08,
                    1.05,
                ),
                ArenaEventKind::EchoStorm => (
                    "ЭХО-ШТОРМ",
                    "Увеличенная численность волн",
                    0.92,
                    1.05,
                    1.0,
                    1.20,
                    -0.02,
                    0.05,
                    0.90,
                ),
                ArenaEventKind::GoldenHunt => (
                    "ЗОЛОТАЯ ОХОТА",
                    "Элита появляется чаще",
                    1.0,
                    1.0,
                    0.95,
                    1.0,
                    0.0,
                    0.0,
                    0.68,
                ),
                ArenaEventKind::CrystalResonance => (
                    "КРИСТАЛЬНЫЙ РЕЗОНАНС",
                    "Крепкие и быстрые враги, меньше танков",
                    1.12,
                    1.08,
                    1.02,
                    0.98,
                    -0.05,
                    0.04,
                    0.92,
                ),
                ArenaEventKind::StormFront => (
                    "ГРОЗОВОЙ ФРОНТ",
                    "Стремительные волны и частая элита",
                    0.94,
                    1.16,
                    1.06,
                    1.14,
                    -0.04,
                    0.08,
                    0.78,
                ),
                ArenaEventKind::ObsidianEruption => (
                    "ОБСИДИАНОВЫЙ ВЫБРОС",
                    "Больше бронированных танков и выше урон",
                    1.14,
                    0.94,
                    1.10,
                    0.96,
                    0.10,
                    -0.04,
                    0.95,
                ),
                ArenaEventKind::AstralAlignment => (
                    "АСТРАЛЬНОЕ СХОЖДЕНИЕ",
                    "Ускоренные волны и частая элита",
                    1.02,
                    1.12,
                    1.04,
                    1.12,
                    -0.02,
                    0.06,
                    0.75,
                ),
                ArenaEventKind::SolarFlare => (
                    "СОЛНЕЧНАЯ ВСПЫШКА",
                    "Повышенный урон и скорость врагов",
                    1.04,
                    1.12,
                    1.10,
                    1.04,
                    0.0,
                    0.04,
                    0.90,
                ),
                ArenaEventKind::Frostbite => (
                    "ОБМОРОЖЕНИЕ",
                    "Медленные, но очень стойкие враги",
                    1.16,
                    0.88,
                    0.96,
                    0.96,
                    0.08,
                    -0.04,
                    1.05,
                ),
                ArenaEventKind::AetherMist => (
                    "ЭФИРНЫЙ ТУМАН",
                    "Больше врагов и частая элита",
                    0.96,
                    1.08,
                    1.02,
                    1.14,
                    -0.02,
                    0.05,
                    0.80,
                ),
                ArenaEventKind::CrimsonMoon => (
                    "БАГРОВАЯ ЛУНА",
                    "Агрессивные и живучие стаи",
                    1.10,
                    1.10,
                    1.12,
                    1.08,
                    0.02,
                    0.04,
                    0.82,
                ),
                ArenaEventKind::GravityWell => (
                    "ГРАВИТАЦИОННАЯ ЯМА",
                    "Больше тяжёлых танков на арене",
                    1.18,
                    0.90,
                    1.06,
                    0.94,
                    0.12,
                    -0.06,
                    1.00,
                ),
                ArenaEventKind::ThunderSquall => (
                    "ГРОЗОВОЙ ШКВАЛ",
                    "Сверхбыстрые волны врагов",
                    0.92,
                    1.18,
                    1.05,
                    1.12,
                    -0.04,
                    0.10,
                    0.86,
                ),
                ArenaEventKind::IronPhalanx => (
                    "ЖЕЛЕЗНАЯ ФАЛАНГА",
                    "Плотный строй бронированных врагов",
                    1.16,
                    0.94,
                    1.08,
                    1.02,
                    0.10,
                    -0.04,
                    0.96,
                ),
                ArenaEventKind::ShadowSwarm => (
                    "ТЕНЕВОЙ РОЙ",
                    "Многочисленные быстрые противники",
                    0.90,
                    1.16,
                    1.02,
                    1.20,
                    -0.05,
                    0.10,
                    0.88,
                ),
                ArenaEventKind::Starfall => (
                    "ЗВЕЗДОПАД",
                    "Элитные отряды появляются заметно чаще",
                    1.04,
                    1.06,
                    1.06,
                    1.04,
                    0.02,
                    0.02,
                    0.66,
                ),
                ArenaEventKind::TitanMarch => (
                    "МАРШ ТИТАНОВ",
                    "Мощные, но немногочисленные враги",
                    1.20,
                    0.92,
                    1.12,
                    0.90,
                    0.12,
                    -0.04,
                    0.92,
                ),
            };
        Self {
            kind,
            name,
            description,
            hp,
            speed,
            damage,
            count,
            tank_delta,
            runner_delta,
            elite_interval,
        }
    }
}

/// The event cycle is offset by biome so adjacent regions feel distinct.
pub fn for_wave(wave: u32, biome: BiomeKind) -> ArenaEvent {
    let biome_offset = match biome {
        BiomeKind::AshenFoundry => 0,
        BiomeKind::VerdantRift => 2,
        BiomeKind::FrozenSanctum => 4,
        BiomeKind::VoidCore => 6,
        BiomeKind::SunkenArchive => 1,
        BiomeKind::CrimsonCitadel => 5,
        BiomeKind::CrystalAbyss => 7,
        BiomeKind::StormSpire => 3,
        BiomeKind::ObsidianForge => 8,
        BiomeKind::AstralVault => 9,
        BiomeKind::SolarBastion => 10,
        BiomeKind::AbyssalRift => 11,
        BiomeKind::AetherSpire => 12,
        BiomeKind::CrimsonMarsh => 13,
        BiomeKind::RunicSanctuary => 14,
        BiomeKind::StarlightGlade => 15,
        BiomeKind::ShadowCatacomb => 16,
        BiomeKind::VenomHollow => 17,
        BiomeKind::IronCitadel => 18,
        BiomeKind::FrostPeak => 19,
        BiomeKind::ThunderPlateau => 20,
        BiomeKind::AstralNexus => 21,
    };
    let index = (wave.saturating_sub(1) as usize + biome_offset) % 22;
    let kind = match index {
        0 => ArenaEventKind::Ashfall,
        1 => ArenaEventKind::Overgrowth,
        2 => ArenaEventKind::Whiteout,
        3 => ArenaEventKind::VoidSurge,
        4 => ArenaEventKind::BloodTide,
        5 => ArenaEventKind::IronRain,
        6 => ArenaEventKind::EchoStorm,
        7 => ArenaEventKind::GoldenHunt,
        8 => ArenaEventKind::CrystalResonance,
        9 => ArenaEventKind::StormFront,
        10 => ArenaEventKind::ObsidianEruption,
        11 => ArenaEventKind::AstralAlignment,
        12 => ArenaEventKind::SolarFlare,
        13 => ArenaEventKind::Frostbite,
        14 => ArenaEventKind::AetherMist,
        15 => ArenaEventKind::CrimsonMoon,
        16 => ArenaEventKind::GravityWell,
        17 => ArenaEventKind::ThunderSquall,
        18 => ArenaEventKind::IronPhalanx,
        19 => ArenaEventKind::ShadowSwarm,
        20 => ArenaEventKind::Starfall,
        _ => ArenaEventKind::TitanMarch,
    };
    ArenaEvent::profile(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_has_valid_combat_multipliers() {
        let kinds = [
            ArenaEventKind::Ashfall,
            ArenaEventKind::Overgrowth,
            ArenaEventKind::Whiteout,
            ArenaEventKind::VoidSurge,
            ArenaEventKind::BloodTide,
            ArenaEventKind::IronRain,
            ArenaEventKind::EchoStorm,
            ArenaEventKind::GoldenHunt,
            ArenaEventKind::CrystalResonance,
            ArenaEventKind::StormFront,
            ArenaEventKind::ObsidianEruption,
            ArenaEventKind::AstralAlignment,
            ArenaEventKind::SolarFlare,
            ArenaEventKind::Frostbite,
            ArenaEventKind::AetherMist,
            ArenaEventKind::CrimsonMoon,
            ArenaEventKind::GravityWell,
            ArenaEventKind::ThunderSquall,
            ArenaEventKind::IronPhalanx,
            ArenaEventKind::ShadowSwarm,
            ArenaEventKind::Starfall,
            ArenaEventKind::TitanMarch,
        ];
        for kind in kinds {
            let event = ArenaEvent::profile(kind);
            assert!(event.hp > 0.0 && event.speed > 0.0 && event.damage > 0.0);
            assert!(event.count > 0.0 && event.elite_interval > 0.0);
            assert!(!event.name.is_empty() && !event.description.is_empty());
        }
    }

    #[test]
    fn event_selection_is_deterministic_and_covers_the_roster() {
        let first = BiomeKind::AshenFoundry;
        let kinds: Vec<_> = (1..=22).map(|wave| for_wave(wave, first).kind).collect();
        assert_eq!(kinds.len(), 22);
        for (index, kind) in kinds.iter().enumerate() {
            assert!(!kinds[index + 1..].contains(kind));
        }
        assert_eq!(for_wave(5, first).kind, for_wave(5, first).kind);
        assert_ne!(
            for_wave(1, first).kind,
            for_wave(1, BiomeKind::VerdantRift).kind
        );
    }

    #[test]
    fn modifiers_stay_inside_safe_bounds() {
        for kind in [
            ArenaEventKind::Ashfall,
            ArenaEventKind::Overgrowth,
            ArenaEventKind::Whiteout,
            ArenaEventKind::VoidSurge,
            ArenaEventKind::BloodTide,
            ArenaEventKind::IronRain,
            ArenaEventKind::EchoStorm,
            ArenaEventKind::GoldenHunt,
            ArenaEventKind::CrystalResonance,
            ArenaEventKind::StormFront,
            ArenaEventKind::ObsidianEruption,
            ArenaEventKind::AstralAlignment,
            ArenaEventKind::SolarFlare,
            ArenaEventKind::Frostbite,
            ArenaEventKind::AetherMist,
            ArenaEventKind::CrimsonMoon,
            ArenaEventKind::GravityWell,
            ArenaEventKind::ThunderSquall,
            ArenaEventKind::IronPhalanx,
            ArenaEventKind::ShadowSwarm,
            ArenaEventKind::Starfall,
            ArenaEventKind::TitanMarch,
        ] {
            let event = ArenaEvent::profile(kind);
            assert!((0.85..=1.25).contains(&event.hp));
            assert!((0.85..=1.25).contains(&event.speed));
            assert!((0.85..=1.25).contains(&event.damage));
            assert!((0.85..=1.25).contains(&event.count));
            assert!((0.5..=1.2).contains(&event.elite_interval));
        }
    }
}
