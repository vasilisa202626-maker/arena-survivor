//! Game rules 2.0 - the survivor-like loop.
//!
//! Pillars taken from the genre (Vampire Survivors, Brotato, Halls of Torment):
//! auto-firing weapons, weapon slots and evolutions, passive items that pair
//! with weapons, level-up cards with rerolls, treasure chests from elites and
//! bosses, boss health bars, permanent gold progression between runs and short
//! repeatable stages with a final boss.

use crate::bosses::{BossArchetype, BossAttack};
use crate::camera::Camera;
use crate::characters::CharacterKind;
use crate::contracts::RunContract;
use crate::ecs::{Entity, Slab};
use crate::floating::FloatTexts;
use crate::gear::{GearKind, ItemRarity};
use crate::math::{clamp, Rect, Rgba, Vec2};
use crate::meta::MetaProgress;
use crate::momentum::KillMomentum;
use crate::particles::{Burst, Particles};
use crate::relics::RelicKind;
use crate::rng::Rng;
use crate::secret_rooms::SecretRoom;
use crate::shop::IntermissionShop;
use crate::spatial::SpatialHash;
use crate::trials::RealmTrial;

/// Half of the playable arena.
pub const ARENA_HALF: Vec2 = Vec2::new(1200.0, 800.0);
pub const PLAYER_RADIUS: f32 = 16.0;
/// Seconds between waves.
pub const WAVE_INTERVAL: f32 = 18.0;
/// Wave at which the final boss appears; killing it wins the run.
pub const WAVES_TO_WIN: u32 = 15;
pub const MAX_WEAPONS: usize = 6;

const BOSS_EVERY_N_WAVES: u32 = 3;
const ELITE_INTERVAL: f32 = 30.0;

/// Кулдаун активной способности (рывок).
pub const ABILITY_COOLDOWN: f32 = 5.0;
const DASH_TIME: f32 = 0.18;
const DASH_SPEED: f32 = 950.0;
const DASH_INVULN: f32 = 0.35;

pub const COLOR_PLAYER: Rgba = Rgba::rgb(94, 234, 212);
pub const COLOR_BULLET: Rgba = Rgba::rgb(253, 224, 71);
pub const COLOR_GEM: Rgba = Rgba::rgb(74, 222, 128);
pub const COLOR_COIN: Rgba = Rgba::rgb(250, 204, 21);
pub const COLOR_CRIT: Rgba = Rgba::rgb(255, 236, 120);

pub fn arena_rect() -> Rect {
    Rect::from_center(Vec2::ZERO, ARENA_HALF)
}

/// Run difficulty ("curse" in genre terms): tougher enemies, better rewards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Normal,
    Cursed,
    Nightmare,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [
        Difficulty::Normal,
        Difficulty::Cursed,
        Difficulty::Nightmare,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Normal => "Обычная",
            Difficulty::Cursed => "Проклятая",
            Difficulty::Nightmare => "Кошмар",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Difficulty::Normal => "стандартные враги и награды",
            Difficulty::Cursed => "+45% HP, +18% скорости и +30% урона врагов, +25% золота",
            Difficulty::Nightmare => "+50% HP и скорости врагов, +50% золота",
        }
    }

    pub fn hp_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.15,
            Difficulty::Cursed => 1.45,
            Difficulty::Nightmare => 2.40,
        }
    }

    pub fn speed_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.10,
            Difficulty::Cursed => 1.08,
            Difficulty::Nightmare => 1.25,
        }
    }

    pub fn damage_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.08,
            Difficulty::Cursed => 1.30,
            Difficulty::Nightmare => 1.90,
        }
    }

    pub fn gold_mult(self) -> f32 {
        match self {
            Difficulty::Normal => 1.0,
            Difficulty::Cursed => 1.25,
            Difficulty::Nightmare => 1.5,
        }
    }

    pub fn from_index(index: usize) -> Difficulty {
        Difficulty::ALL
            .get(index)
            .copied()
            .unwrap_or(Difficulty::Normal)
    }

    pub fn index(self) -> usize {
        match self {
            Difficulty::Normal => 0,
            Difficulty::Cursed => 1,
            Difficulty::Nightmare => 2,
        }
    }
}

/// Derived combat stats: base + character + meta upgrades + passives.
#[derive(Debug, Clone)]
pub struct Stats {
    pub max_hp: f32,
    pub regen: f32,
    pub armor: f32,
    pub move_speed: f32,
    pub might: f32,
    pub area: f32,
    /// Cooldown multiplier: lower is faster.
    pub cooldown: f32,
    pub magnet: f32,
    pub crit_chance: f32,
    pub greed: f32,
    pub growth: f32,
    pub luck: f32,
    /// Permanent meta modifiers used by the intermission economy.
    pub shop_discount: f32,
    pub reroll_discount: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Stats {
            max_hp: 100.0,
            regen: 0.0,
            armor: 0.0,
            move_speed: 230.0,
            might: 1.0,
            area: 1.0,
            cooldown: 1.0,
            magnet: 1.0,
            crit_chance: 0.05,
            greed: 1.0,
            growth: 1.0,
            luck: 1.0,
            shop_discount: 0.0,
            reroll_discount: 0.0,
        }
    }
}

/// Passive items that pair with weapons for evolutions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassiveKind {
    Might,
    Armor,
    Regen,
    Haste,
    Area,
    Cooldown,
    Magnet,
    Luck,
}

impl PassiveKind {
    pub const ALL: [PassiveKind; 8] = [
        PassiveKind::Might,
        PassiveKind::Armor,
        PassiveKind::Regen,
        PassiveKind::Haste,
        PassiveKind::Area,
        PassiveKind::Cooldown,
        PassiveKind::Magnet,
        PassiveKind::Luck,
    ];

    pub const MAX_LEVEL: u32 = 5;

    pub fn name(self) -> &'static str {
        match self {
            PassiveKind::Might => "Мощь",
            PassiveKind::Armor => "Броня",
            PassiveKind::Regen => "Регенерация",
            PassiveKind::Haste => "Скорость",
            PassiveKind::Area => "Площадь",
            PassiveKind::Cooldown => "Перезарядка",
            PassiveKind::Magnet => "Магнит",
            PassiveKind::Luck => "Удача",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PassiveKind::Might => "+8% урона",
            PassiveKind::Armor => "+1 броня",
            PassiveKind::Regen => "+0.4 HP/с",
            PassiveKind::Haste => "+6% скорости",
            PassiveKind::Area => "+10% площади",
            PassiveKind::Cooldown => "-5% перезарядки",
            PassiveKind::Magnet => "+20% радиус сбора",
            PassiveKind::Luck => "+8% удачи",
        }
    }

    pub fn apply(self, level: u32, stats: &mut Stats) {
        let level = level as f32;
        match self {
            PassiveKind::Might => stats.might += 0.08 * level,
            PassiveKind::Armor => stats.armor += level,
            PassiveKind::Regen => stats.regen += 0.4 * level,
            PassiveKind::Haste => stats.move_speed += 14.0 * level,
            PassiveKind::Area => stats.area += 0.10 * level,
            PassiveKind::Cooldown => stats.cooldown = (stats.cooldown - 0.05 * level).max(0.5),
            PassiveKind::Magnet => stats.magnet += 0.20 * level,
            PassiveKind::Luck => stats.luck += 0.08 * level,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Pistol,
    Shotgun,
    Orbit,
    Aura,
    Knife,
    Lightning,
    Boomerang,
    Mine,
}

impl WeaponKind {
    pub const ALL: [WeaponKind; 8] = [
        WeaponKind::Pistol,
        WeaponKind::Shotgun,
        WeaponKind::Orbit,
        WeaponKind::Aura,
        WeaponKind::Knife,
        WeaponKind::Lightning,
        WeaponKind::Boomerang,
        WeaponKind::Mine,
    ];

    pub const MAX_LEVEL: u32 = 8;

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "Пистолет",
            WeaponKind::Shotgun => "Дробовик",
            WeaponKind::Orbit => "Орбиты",
            WeaponKind::Aura => "Аура",
            WeaponKind::Knife => "Ножи",
            WeaponKind::Lightning => "Молния",
            WeaponKind::Boomerang => "Бумеранг",
            WeaponKind::Mine => "Мины",
        }
    }

    pub fn alternate_evolved_name(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "Ионный пронзатель",
            WeaponKind::Shotgun => "Громовой залп",
            WeaponKind::Orbit => "Планетарный разлом",
            WeaponKind::Aura => "Солнечная корона",
            WeaponKind::Knife => "Фантомный шквал",
            WeaponKind::Lightning => "Цепная буря",
            WeaponKind::Boomerang => "Эхо-циклон",
            WeaponKind::Mine => "Сингулярность",
        }
    }

    pub fn evolved_name(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "Рельсотрон",
            WeaponKind::Shotgun => "Шрапнель",
            WeaponKind::Orbit => "Шторм",
            WeaponKind::Aura => "Инферно",
            WeaponKind::Knife => "Вихрь клинков",
            WeaponKind::Lightning => "Гроза",
            WeaponKind::Boomerang => "Циклон",
            WeaponKind::Mine => "Минное поле",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            WeaponKind::Pistol => "самонаводящиеся выстрелы",
            WeaponKind::Shotgun => "веер картечи",
            WeaponKind::Orbit => "орбы кружат вокруг игрока",
            WeaponKind::Aura => "импульс урона вокруг",
            WeaponKind::Knife => "быстрые пробивающие ножи",
            WeaponKind::Lightning => "удары по случайным врагам",
            WeaponKind::Boomerang => "возвращающийся диск",
            WeaponKind::Mine => "взрывные мины под ногами",
        }
    }

    /// Passive required to evolve this weapon.
    pub fn evolution_passive(self) -> Option<PassiveKind> {
        match self {
            WeaponKind::Pistol => Some(PassiveKind::Cooldown),
            WeaponKind::Orbit => Some(PassiveKind::Area),
            WeaponKind::Aura => Some(PassiveKind::Might),
            WeaponKind::Lightning => Some(PassiveKind::Luck),
            WeaponKind::Shotgun => Some(PassiveKind::Area),
            WeaponKind::Knife => Some(PassiveKind::Haste),
            WeaponKind::Boomerang => Some(PassiveKind::Magnet),
            WeaponKind::Mine => Some(PassiveKind::Area),
        }
    }

    pub fn base_cooldown(self) -> f32 {
        match self {
            // Orbit is continuous; the number is only a damage tick interval.
            WeaponKind::Pistol => 0.42,
            WeaponKind::Shotgun => 0.95,
            WeaponKind::Orbit => 0.0,
            WeaponKind::Aura => 0.95,
            WeaponKind::Knife => 0.55,
            WeaponKind::Lightning => 1.6,
            WeaponKind::Boomerang => 1.1,
            WeaponKind::Mine => 1.8,
        }
    }

    pub fn base_damage(self) -> f32 {
        match self {
            WeaponKind::Pistol => 9.0,
            WeaponKind::Shotgun => 6.0,
            WeaponKind::Orbit => 10.0,
            WeaponKind::Aura => 12.0,
            WeaponKind::Knife => 7.0,
            WeaponKind::Lightning => 20.0,
            WeaponKind::Boomerang => 14.0,
            WeaponKind::Mine => 18.0,
        }
    }

    pub fn color(self) -> Rgba {
        match self {
            WeaponKind::Pistol => COLOR_BULLET,
            WeaponKind::Shotgun => Rgba::rgb(251, 146, 60),
            WeaponKind::Orbit => Rgba::rgb(96, 165, 250),
            WeaponKind::Aura => Rgba::rgb(244, 114, 182),
            WeaponKind::Knife => Rgba::rgb(203, 213, 225),
            WeaponKind::Lightning => Rgba::rgb(167, 139, 250),
            WeaponKind::Boomerang => Rgba::rgb(45, 212, 191),
            WeaponKind::Mine => Rgba::rgb(251, 113, 133),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Weapon {
    pub kind: WeaponKind,
    pub level: u32,
    pub evolved: bool,
    pub evolved_alt: bool,
    pub timer: f32,
}

impl Weapon {
    pub fn new(kind: WeaponKind) -> Weapon {
        Weapon {
            kind,
            level: 1,
            evolved: false,
            evolved_alt: false,
            timer: 0.0,
        }
    }

    pub fn display_name(&self) -> &'static str {
        if self.evolved && self.evolved_alt {
            self.kind.alternate_evolved_name()
        } else if self.evolved {
            self.kind.evolved_name()
        } else {
            self.kind.name()
        }
    }

    pub fn maxed(&self) -> bool {
        self.level >= WeaponKind::MAX_LEVEL
    }

    pub fn damage(&self) -> f32 {
        let levels = (self.level.saturating_sub(1)) as f32;
        self.kind.base_damage() * (1.0 + 0.18 * levels) * if self.evolved { 1.8 } else { 1.0 }
    }

    pub fn cooldown(&self) -> f32 {
        let levels = (self.level.saturating_sub(1)) as f32;
        (self.kind.base_cooldown() - 0.02 * levels).max(0.08)
    }
}

/// One option on the level-up screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Weapon(WeaponKind),
    Evolve(WeaponKind),
    EvolveAlt(WeaponKind),
    Passive(PassiveKind),
    Gear(GearKind, u8),
    Gold(u32),
    Relic(RelicKind),
}

impl Choice {
    pub fn title(self) -> String {
        match self {
            Choice::Weapon(kind) => kind.name().to_string(),
            Choice::Evolve(kind) => format!("ЭВОЛЮЦИЯ: {}", kind.evolved_name()),
            Choice::EvolveAlt(kind) => format!("АЛЬТ. ЭВОЛЮЦИЯ: {}", kind.alternate_evolved_name()),
            Choice::Gear(kind, tier) => format!(
                "{}: {}",
                ItemRarity::from_tier(tier).name().to_uppercase(),
                kind.name()
            ),
            Choice::Passive(kind) => kind.name().to_string(),
            Choice::Gold(amount) => format!("+{amount} золота"),
            Choice::Relic(kind) => format!("РЕЛИКВИЯ: {}", kind.name()),
        }
    }

    pub fn description(self) -> String {
        match self {
            Choice::Weapon(kind) => kind.description().to_string(),
            Choice::Evolve(kind) => format!(
                "{} -> {}: мощь и пробитие",
                kind.name(),
                kind.evolved_name()
            ),
            Choice::EvolveAlt(kind) => format!(
                "{} -> {}: особая специализация",
                kind.name(),
                kind.alternate_evolved_name()
            ),
            Choice::Gear(kind, tier) => format!(
                "{} | качество {}x",
                kind.description(),
                ItemRarity::from_tier(tier).multiplier()
            ),
            Choice::Passive(kind) => kind.description().to_string(),
            Choice::Gold(_) => "потратьте на постоянные улучшения".to_string(),
            Choice::Relic(kind) => kind.description().to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Passive {
    pub kind: PassiveKind,
    pub level: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Chaser,
    Runner,
    Tank,
    Elite,
    Boss,
    EmberHound,
    BriarGuard,
    FrostWisp,
    RiftStalker,
    ArchiveSentinel,
    CrimsonDuelist,
}

impl EnemyKind {
    pub fn radius(self) -> f32 {
        match self {
            EnemyKind::Chaser => 14.0,
            EnemyKind::Runner => 11.0,
            EnemyKind::Tank => 24.0,
            EnemyKind::Elite => 28.0,
            EnemyKind::Boss => 46.0,
            EnemyKind::EmberHound => 13.0,
            EnemyKind::BriarGuard => 25.0,
            EnemyKind::FrostWisp => 10.0,
            EnemyKind::RiftStalker => 16.0,
            EnemyKind::ArchiveSentinel => 22.0,
            EnemyKind::CrimsonDuelist => 12.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            EnemyKind::Chaser => 95.0,
            EnemyKind::Runner => 165.0,
            EnemyKind::Tank => 58.0,
            EnemyKind::Elite => 75.0,
            EnemyKind::Boss => 62.0,
            EnemyKind::EmberHound => 142.0,
            EnemyKind::BriarGuard => 52.0,
            EnemyKind::FrostWisp => 188.0,
            EnemyKind::RiftStalker => 112.0,
            EnemyKind::ArchiveSentinel => 68.0,
            EnemyKind::CrimsonDuelist => 156.0,
        }
    }

    pub fn max_hp(self) -> f32 {
        match self {
            EnemyKind::Chaser => 30.0,
            EnemyKind::Runner => 16.0,
            EnemyKind::Tank => 120.0,
            EnemyKind::Elite => 240.0,
            EnemyKind::Boss => 900.0,
            EnemyKind::EmberHound => 25.0,
            EnemyKind::BriarGuard => 175.0,
            EnemyKind::FrostWisp => 22.0,
            EnemyKind::RiftStalker => 58.0,
            EnemyKind::ArchiveSentinel => 145.0,
            EnemyKind::CrimsonDuelist => 42.0,
        }
    }

    pub fn damage(self) -> f32 {
        match self {
            EnemyKind::Chaser => 9.0,
            EnemyKind::Runner => 6.0,
            EnemyKind::Tank => 16.0,
            EnemyKind::Elite => 20.0,
            EnemyKind::Boss => 28.0,
            EnemyKind::EmberHound => 13.0,
            EnemyKind::BriarGuard => 19.0,
            EnemyKind::FrostWisp => 8.0,
            EnemyKind::RiftStalker => 14.0,
            EnemyKind::ArchiveSentinel => 17.0,
            EnemyKind::CrimsonDuelist => 16.0,
        }
    }

    pub fn xp(self) -> f32 {
        match self {
            EnemyKind::Chaser => 3.0,
            EnemyKind::Runner => 4.0,
            EnemyKind::Tank => 8.0,
            EnemyKind::Elite => 25.0,
            EnemyKind::Boss => 120.0,
            EnemyKind::EmberHound => 5.0,
            EnemyKind::BriarGuard => 11.0,
            EnemyKind::FrostWisp => 6.0,
            EnemyKind::RiftStalker => 7.0,
            EnemyKind::ArchiveSentinel => 10.0,
            EnemyKind::CrimsonDuelist => 8.0,
        }
    }

    pub fn color(self) -> Rgba {
        match self {
            EnemyKind::Chaser => Rgba::rgb(239, 68, 68),
            EnemyKind::Runner => Rgba::rgb(250, 204, 21),
            EnemyKind::Tank => Rgba::rgb(168, 85, 247),
            EnemyKind::Elite => Rgba::rgb(249, 115, 22),
            EnemyKind::Boss => Rgba::rgb(190, 18, 60),
            EnemyKind::EmberHound => Rgba::rgb(249, 115, 22),
            EnemyKind::BriarGuard => Rgba::rgb(34, 197, 94),
            EnemyKind::FrostWisp => Rgba::rgb(125, 211, 252),
            EnemyKind::RiftStalker => Rgba::rgb(192, 132, 252),
            EnemyKind::ArchiveSentinel => Rgba::rgb(103, 232, 249),
            EnemyKind::CrimsonDuelist => Rgba::rgb(251, 113, 133),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Chaser => "chaser",
            EnemyKind::Runner => "runner",
            EnemyKind::Tank => "tank",
            EnemyKind::Elite => "elite",
            EnemyKind::Boss => "boss",
            EnemyKind::EmberHound => "ember_hound",
            EnemyKind::BriarGuard => "briar_guard",
            EnemyKind::FrostWisp => "frost_wisp",
            EnemyKind::RiftStalker => "rift_stalker",
            EnemyKind::ArchiveSentinel => "archive_sentinel",
            EnemyKind::CrimsonDuelist => "crimson_duelist",
        }
    }

    pub fn is_boss(self) -> bool {
        self == EnemyKind::Boss
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMutator {
    Standard,
    GlassCannon,
    GoldRush,
    Turbo,
    Titanic,
    Berserker,
    Swarm,
    ChronoShift,
    Overdrive,
    Fortress,
    Bloodlust,
    GoldenFrenzy,
    HyperSpeed,
    Ironclad,
    AreaMaster,
    CritStorm,
    RegenWave,
    LuckyStrike,
    CollectorRun,
    ApexChallenge,
    SolarisTrialM1,
    VoidbornTrialM2,
    ChronoTrialM3,
    StormTrialM4,
    FrostTrialM5,
    EmberTrialM6,
    VerdantTrialM7,
    ObsidianTrialM8,
    AstralTrialM9,
    AetherTrialM10,
    AbyssalTrialM11,
    RadiantTrialM12,
    RunicTrialM13,
    PrimalTrialM14,
    ApexTrialM15,
    CrimsonTrialM16,
    LunarTrialM17,
    SpectralTrialM18,
    TitanTrialM19,
    NexusTrialM20,
    SolarisTrialM21,
    VoidbornTrialM22,
    ChronoTrialM23,
    StormTrialM24,
    FrostTrialM25,
    EmberTrialM26,
    VerdantTrialM27,
    ObsidianTrialM28,
    AstralTrialM29,
    AetherTrialM30,
    AbyssalTrialM31,
    RadiantTrialM32,
    RunicTrialM33,
    PrimalTrialM34,
    ApexTrialM35,
    CrimsonTrialM36,
    LunarTrialM37,
    SpectralTrialM38,
    TitanTrialM39,
    NexusTrialM40,
}

impl RunMutator {
    pub const ALL: [Self; 60] = [
        Self::Standard,
        Self::GlassCannon,
        Self::GoldRush,
        Self::Turbo,
        Self::Titanic,
        Self::Berserker,
        Self::Swarm,
        Self::ChronoShift,
        Self::Overdrive,
        Self::Fortress,
        Self::Bloodlust,
        Self::GoldenFrenzy,
        Self::HyperSpeed,
        Self::Ironclad,
        Self::AreaMaster,
        Self::CritStorm,
        Self::RegenWave,
        Self::LuckyStrike,
        Self::CollectorRun,
        Self::ApexChallenge,
        Self::SolarisTrialM1,
        Self::VoidbornTrialM2,
        Self::ChronoTrialM3,
        Self::StormTrialM4,
        Self::FrostTrialM5,
        Self::EmberTrialM6,
        Self::VerdantTrialM7,
        Self::ObsidianTrialM8,
        Self::AstralTrialM9,
        Self::AetherTrialM10,
        Self::AbyssalTrialM11,
        Self::RadiantTrialM12,
        Self::RunicTrialM13,
        Self::PrimalTrialM14,
        Self::ApexTrialM15,
        Self::CrimsonTrialM16,
        Self::LunarTrialM17,
        Self::SpectralTrialM18,
        Self::TitanTrialM19,
        Self::NexusTrialM20,
        Self::SolarisTrialM21,
        Self::VoidbornTrialM22,
        Self::ChronoTrialM23,
        Self::StormTrialM24,
        Self::FrostTrialM25,
        Self::EmberTrialM26,
        Self::VerdantTrialM27,
        Self::ObsidianTrialM28,
        Self::AstralTrialM29,
        Self::AetherTrialM30,
        Self::AbyssalTrialM31,
        Self::RadiantTrialM32,
        Self::RunicTrialM33,
        Self::PrimalTrialM34,
        Self::ApexTrialM35,
        Self::CrimsonTrialM36,
        Self::LunarTrialM37,
        Self::SpectralTrialM38,
        Self::TitanTrialM39,
        Self::NexusTrialM40,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "Стандарт",
            Self::GlassCannon => "Стеклянная пушка",
            Self::GoldRush => "Золотая лихорадка",
            Self::Turbo => "Турбо",
            Self::Titanic => "Титаник",
            Self::Berserker => "Берсерк",
            Self::Swarm => "Рой",
            Self::ChronoShift => "Сдвиг времени",
            Self::Overdrive => "Форсаж",
            Self::Fortress => "Крепость",
            Self::Bloodlust => "Жажда крови",
            Self::GoldenFrenzy => "Золотая лихорадка II",
            Self::HyperSpeed => "Гиперскорость",
            Self::Ironclad => "Броненосец",
            Self::AreaMaster => "Колосс области",
            Self::CritStorm => "Шквал критов",
            Self::RegenWave => "Живая регенерация",
            Self::LuckyStrike => "Удачный удар",
            Self::CollectorRun => "Великий сборщик",
            Self::ApexChallenge => "Испытание вершины",
            Self::SolarisTrialM1 => "Солярис режим #1",
            Self::VoidbornTrialM2 => "Пустотный режим #2",
            Self::ChronoTrialM3 => "Хроно режим #3",
            Self::StormTrialM4 => "Грозовой режим #4",
            Self::FrostTrialM5 => "Ледяной режим #5",
            Self::EmberTrialM6 => "Пылающий режим #6",
            Self::VerdantTrialM7 => "Изумрудный режим #7",
            Self::ObsidianTrialM8 => "Обсидиановый режим #8",
            Self::AstralTrialM9 => "Астральный режим #9",
            Self::AetherTrialM10 => "Эфирный режим #10",
            Self::AbyssalTrialM11 => "Бездны режим #11",
            Self::RadiantTrialM12 => "Лучистый режим #12",
            Self::RunicTrialM13 => "Рунический режим #13",
            Self::PrimalTrialM14 => "Первородный режим #14",
            Self::ApexTrialM15 => "Вершинный режим #15",
            Self::CrimsonTrialM16 => "Багровый режим #16",
            Self::LunarTrialM17 => "Лунный режим #17",
            Self::SpectralTrialM18 => "Призрачный режим #18",
            Self::TitanTrialM19 => "Титанический режим #19",
            Self::NexusTrialM20 => "Нексусный режим #20",
            Self::SolarisTrialM21 => "Солярис режим #21",
            Self::VoidbornTrialM22 => "Пустотный режим #22",
            Self::ChronoTrialM23 => "Хроно режим #23",
            Self::StormTrialM24 => "Грозовой режим #24",
            Self::FrostTrialM25 => "Ледяной режим #25",
            Self::EmberTrialM26 => "Пылающий режим #26",
            Self::VerdantTrialM27 => "Изумрудный режим #27",
            Self::ObsidianTrialM28 => "Обсидиановый режим #28",
            Self::AstralTrialM29 => "Астральный режим #29",
            Self::AetherTrialM30 => "Эфирный режим #30",
            Self::AbyssalTrialM31 => "Бездны режим #31",
            Self::RadiantTrialM32 => "Лучистый режим #32",
            Self::RunicTrialM33 => "Рунический режим #33",
            Self::PrimalTrialM34 => "Первородный режим #34",
            Self::ApexTrialM35 => "Вершинный режим #35",
            Self::CrimsonTrialM36 => "Багровый режим #36",
            Self::LunarTrialM37 => "Лунный режим #37",
            Self::SpectralTrialM38 => "Призрачный режим #38",
            Self::TitanTrialM39 => "Титанический режим #39",
            Self::NexusTrialM40 => "Нексусный режим #40",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Standard => "классические правила",
            Self::GlassCannon => "+35% мощи, но -30% макс. HP",
            Self::GoldRush => "+50% золота, но +20% HP врагов",
            Self::Turbo => "+35 скорости, -15% перезарядки, враги +15% быстрее",
            Self::Titanic => "+50 макс. HP и +2,5 брони, но -15 скорости и +15% HP врагов",
            Self::Berserker => "+25% мощи и +12% крита, но -1,5 брони",
            Self::Swarm => "+25% врагов и +25% золота",
            Self::ChronoShift => "-20% перезарядки, но враги +15% быстрее",
            Self::Overdrive => "+20 скорости и -10% перезарядки, но +20% врагов",
            Self::Fortress => "+3 брони и +0,8 HP/с, но -10% мощи",
            Self::Bloodlust => "+30% мощи и +15% крита, но -25% макс. HP",
            Self::GoldenFrenzy => "+80% золота, но +25% HP и +15% скорости врагов",
            Self::HyperSpeed => "+45 скорости, но +20% скорости врагов",
            Self::Ironclad => "+4 брони и +30 макс. HP, но -20 скорости",
            Self::AreaMaster => "+35% площади, но +10% перезарядки",
            Self::CritStorm => "+22% крита и +15% мощи, но -1,5 брони",
            Self::RegenWave => "+1,5 HP/с и +20 макс. HP, но -10% мощи",
            Self::LuckyStrike => "+35% удачи и +15% крита, но +15% HP врагов",
            Self::CollectorRun => "+60% магнита и +40% золота, но +15% врагов",
            Self::ApexChallenge => "+40% мощи и +40% золота, но +30% HP и +15% скорости врагов",
            Self::SolarisTrialM1 => "+20% мощи, но +15% HP врагов",
            Self::VoidbornTrialM2 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::ChronoTrialM3 => "+25 скорости и -10% перезарядки",
            Self::StormTrialM4 => "+30% золота и +20% удачи",
            Self::FrostTrialM5 => "+20% мощи, но +15% HP врагов",
            Self::EmberTrialM6 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::VerdantTrialM7 => "+25 скорости и -10% перезарядки",
            Self::ObsidianTrialM8 => "+30% золота и +20% удачи",
            Self::AstralTrialM9 => "+20% мощи, но +15% HP врагов",
            Self::AetherTrialM10 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::AbyssalTrialM11 => "+25 скорости и -10% перезарядки",
            Self::RadiantTrialM12 => "+30% золота и +20% удачи",
            Self::RunicTrialM13 => "+20% мощи, но +15% HP врагов",
            Self::PrimalTrialM14 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::ApexTrialM15 => "+25 скорости и -10% перезарядки",
            Self::CrimsonTrialM16 => "+30% золота и +20% удачи",
            Self::LunarTrialM17 => "+20% мощи, но +15% HP врагов",
            Self::SpectralTrialM18 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::TitanTrialM19 => "+25 скорости и -10% перезарядки",
            Self::NexusTrialM20 => "+30% золота и +20% удачи",
            Self::SolarisTrialM21 => "+20% мощи, но +15% HP врагов",
            Self::VoidbornTrialM22 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::ChronoTrialM23 => "+25 скорости и -10% перезарядки",
            Self::StormTrialM24 => "+30% золота и +20% удачи",
            Self::FrostTrialM25 => "+20% мощи, но +15% HP врагов",
            Self::EmberTrialM26 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::VerdantTrialM27 => "+25 скорости и -10% перезарядки",
            Self::ObsidianTrialM28 => "+30% золота и +20% удачи",
            Self::AstralTrialM29 => "+20% мощи, но +15% HP врагов",
            Self::AetherTrialM30 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::AbyssalTrialM31 => "+25 скорости и -10% перезарядки",
            Self::RadiantTrialM32 => "+30% золота и +20% удачи",
            Self::RunicTrialM33 => "+20% мощи, но +15% HP врагов",
            Self::PrimalTrialM34 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::ApexTrialM35 => "+25 скорости и -10% перезарядки",
            Self::CrimsonTrialM36 => "+30% золота и +20% удачи",
            Self::LunarTrialM37 => "+20% мощи, но +15% HP врагов",
            Self::SpectralTrialM38 => "+25 макс. HP и +2 брони, но -10 скорости",
            Self::TitanTrialM39 => "+25 скорости и -10% перезарядки",
            Self::NexusTrialM40 => "+30% золота и +20% удачи",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Standard => 0,
            Self::GlassCannon => 1,
            Self::GoldRush => 2,
            Self::Turbo => 3,
            Self::Titanic => 4,
            Self::Berserker => 5,
            Self::Swarm => 6,
            Self::ChronoShift => 7,
            Self::Overdrive => 8,
            Self::Fortress => 9,
            Self::Bloodlust => 10,
            Self::GoldenFrenzy => 11,
            Self::HyperSpeed => 12,
            Self::Ironclad => 13,
            Self::AreaMaster => 14,
            Self::CritStorm => 15,
            Self::RegenWave => 16,
            Self::LuckyStrike => 17,
            Self::CollectorRun => 18,
            Self::ApexChallenge => 19,
            Self::SolarisTrialM1 => 20,
            Self::VoidbornTrialM2 => 21,
            Self::ChronoTrialM3 => 22,
            Self::StormTrialM4 => 23,
            Self::FrostTrialM5 => 24,
            Self::EmberTrialM6 => 25,
            Self::VerdantTrialM7 => 26,
            Self::ObsidianTrialM8 => 27,
            Self::AstralTrialM9 => 28,
            Self::AetherTrialM10 => 29,
            Self::AbyssalTrialM11 => 30,
            Self::RadiantTrialM12 => 31,
            Self::RunicTrialM13 => 32,
            Self::PrimalTrialM14 => 33,
            Self::ApexTrialM15 => 34,
            Self::CrimsonTrialM16 => 35,
            Self::LunarTrialM17 => 36,
            Self::SpectralTrialM18 => 37,
            Self::TitanTrialM19 => 38,
            Self::NexusTrialM20 => 39,
            Self::SolarisTrialM21 => 40,
            Self::VoidbornTrialM22 => 41,
            Self::ChronoTrialM23 => 42,
            Self::StormTrialM24 => 43,
            Self::FrostTrialM25 => 44,
            Self::EmberTrialM26 => 45,
            Self::VerdantTrialM27 => 46,
            Self::ObsidianTrialM28 => 47,
            Self::AstralTrialM29 => 48,
            Self::AetherTrialM30 => 49,
            Self::AbyssalTrialM31 => 50,
            Self::RadiantTrialM32 => 51,
            Self::RunicTrialM33 => 52,
            Self::PrimalTrialM34 => 53,
            Self::ApexTrialM35 => 54,
            Self::CrimsonTrialM36 => 55,
            Self::LunarTrialM37 => 56,
            Self::SpectralTrialM38 => 57,
            Self::TitanTrialM39 => 58,
            Self::NexusTrialM40 => 59,
        }
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Self::Standard)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EliteAffix {
    Swift,
    Bulwark,
    Ravager,
    Crystalline,
    Tempest,
    Vampiric,
    Volatile,
    Arcane,
    Juggernaut,
    Phantom,
    Molten,
    Frostbound,
    Stormborn,
    Voidtouched,
    Colossal,
    Solar,
    Abyssal,
    Runic,
    Venomous,
    Temporal,
    Astral,
    SolarisAffix1,
    VoidbornAffix2,
    ChronoAffix3,
    StormAffix4,
    FrostAffix5,
    EmberAffix6,
    VerdantAffix7,
    ObsidianAffix8,
    AstralAffix9,
    AetherAffix10,
    AbyssalAffix11,
    RadiantAffix12,
    RunicAffix13,
    PrimalAffix14,
    ApexAffix15,
    CrimsonAffix16,
    LunarAffix17,
    SpectralAffix18,
    TitanAffix19,
    NexusAffix20,
    SolarisAffix21,
    VoidbornAffix22,
    ChronoAffix23,
    StormAffix24,
    FrostAffix25,
    EmberAffix26,
    VerdantAffix27,
    ObsidianAffix28,
    AstralAffix29,
    AetherAffix30,
    AbyssalAffix31,
    RadiantAffix32,
    RunicAffix33,
    PrimalAffix34,
    ApexAffix35,
    CrimsonAffix36,
    LunarAffix37,
    SpectralAffix38,
    TitanAffix39,
    NexusAffix40,
}

impl EliteAffix {
    pub fn name(self) -> &'static str {
        match self {
            Self::Swift => "Стремительный",
            Self::Bulwark => "Бронированный",
            Self::Ravager => "Разрушитель",
            Self::Crystalline => "Кристальный",
            Self::Tempest => "Грозовой",
            Self::Vampiric => "Вампирический",
            Self::Volatile => "Нестабильный",
            Self::Arcane => "Тайный",
            Self::Juggernaut => "Неудержимый",
            Self::Phantom => "Фантомный",
            Self::Molten => "Раскалённый",
            Self::Frostbound => "Ледяной",
            Self::Stormborn => "Грозорождённый",
            Self::Voidtouched => "Тронутый пустотой",
            Self::Colossal => "Колоссальный",
            Self::Solar => "Солнечный",
            Self::Abyssal => "Бездны",
            Self::Runic => "Рунический",
            Self::Venomous => "Ядовитый",
            Self::Temporal => "Временной",
            Self::Astral => "Астральный",
            Self::SolarisAffix1 => "Солярис #1",
            Self::VoidbornAffix2 => "Пустотный #2",
            Self::ChronoAffix3 => "Хроно #3",
            Self::StormAffix4 => "Грозовой #4",
            Self::FrostAffix5 => "Ледяной #5",
            Self::EmberAffix6 => "Пылающий #6",
            Self::VerdantAffix7 => "Изумрудный #7",
            Self::ObsidianAffix8 => "Обсидиановый #8",
            Self::AstralAffix9 => "Астральный #9",
            Self::AetherAffix10 => "Эфирный #10",
            Self::AbyssalAffix11 => "Бездны #11",
            Self::RadiantAffix12 => "Лучистый #12",
            Self::RunicAffix13 => "Рунический #13",
            Self::PrimalAffix14 => "Первородный #14",
            Self::ApexAffix15 => "Вершинный #15",
            Self::CrimsonAffix16 => "Багровый #16",
            Self::LunarAffix17 => "Лунный #17",
            Self::SpectralAffix18 => "Призрачный #18",
            Self::TitanAffix19 => "Титанический #19",
            Self::NexusAffix20 => "Нексусный #20",
            Self::SolarisAffix21 => "Солярис #21",
            Self::VoidbornAffix22 => "Пустотный #22",
            Self::ChronoAffix23 => "Хроно #23",
            Self::StormAffix24 => "Грозовой #24",
            Self::FrostAffix25 => "Ледяной #25",
            Self::EmberAffix26 => "Пылающий #26",
            Self::VerdantAffix27 => "Изумрудный #27",
            Self::ObsidianAffix28 => "Обсидиановый #28",
            Self::AstralAffix29 => "Астральный #29",
            Self::AetherAffix30 => "Эфирный #30",
            Self::AbyssalAffix31 => "Бездны #31",
            Self::RadiantAffix32 => "Лучистый #32",
            Self::RunicAffix33 => "Рунический #33",
            Self::PrimalAffix34 => "Первородный #34",
            Self::ApexAffix35 => "Вершинный #35",
            Self::CrimsonAffix36 => "Багровый #36",
            Self::LunarAffix37 => "Лунный #37",
            Self::SpectralAffix38 => "Призрачный #38",
            Self::TitanAffix39 => "Титанический #39",
            Self::NexusAffix40 => "Нексусный #40",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub pos: Vec2,
    pub kind: EnemyKind,
    pub affix: Option<EliteAffix>,
    pub boss_archetype: Option<BossArchetype>,
    pub boss_phase: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub attack_cooldown: f32,
    pub hit_flash: f32,
    /// Bosses go into phase 2 at half health.
    pub enraged: bool,
    // Boss-only state.
    pub charge_cooldown: f32,
    pub charge_time: f32,
    pub charge_dir: Vec2,
    pub summon_timer: f32,
    /// Залп снарядов у босса.
    pub volley_timer: f32,
    /// Опасные зоны босса.
    pub hazard_timer: f32,
    pub special_timer: f32,
}

impl Enemy {
    pub fn new(
        kind: EnemyKind,
        pos: Vec2,
        hp_scale: f32,
        speed_scale: f32,
        damage_scale: f32,
    ) -> Enemy {
        let max_hp = kind.max_hp() * hp_scale;
        Enemy {
            pos,
            kind,
            affix: None,
            boss_archetype: None,
            boss_phase: 1,
            hp: max_hp,
            max_hp,
            speed: kind.speed() * speed_scale,
            damage: kind.damage() * damage_scale,
            attack_cooldown: 0.0,
            hit_flash: 0.0,
            enraged: false,
            charge_cooldown: 2.5,
            charge_time: 0.0,
            charge_dir: Vec2::ZERO,
            summon_timer: 5.0,
            volley_timer: 4.0,
            hazard_timer: 3.0,
            special_timer: 7.0,
        }
    }
}

/// Одно сообщение о произошедшем — рендер/звук реагируют на них.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    Shoot,
    Hit,
    Kill,
    Pickup,
    Coin,
    LevelUp,
    Evolve,
    BossSpawn,
    BossEnrage,
    Hurt,
    Chest,
    Bomb,
    Reroll,
    Dash,
    Wave,
    Victory,
    Defeat,
}

/// Вражеский снаряд (сейчас — залпы босса).
#[derive(Debug, Clone)]
pub struct EnemyBullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub radius: f32,
    pub life: f32,
}

/// Мина, которую ставит оружие «Мины».
#[derive(Debug, Clone)]
pub struct Mine {
    pub pos: Vec2,
    pub radius: f32,
    pub damage: f32,
    /// Секунды до взведения.
    pub arm: f32,
    pub age: f32,
}

/// Телеграфируемая опасная зона босса: предупреждение, затем взрыв.
#[derive(Debug, Clone)]
pub struct Hazard {
    pub pos: Vec2,
    pub radius: f32,
    pub warn: f32,
    pub damage: f32,
}

#[derive(Debug, Clone)]
pub struct BossBeam {
    pub origin: Vec2,
    pub angle: f32,
    pub angular_speed: f32,
    pub length: f32,
    pub width: f32,
    pub warn: f32,
    pub life: f32,
    pub damage: f32,
}

#[derive(Debug, Clone)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub life: f32,
    pub pierce: u32,
    pub radius: f32,
    pub color: Rgba,
    pub hit: Vec<Entity>,
    pub dead: bool,
    /// Летит к цели, затем возвращается к игроку.
    pub boomerang: bool,
    pub source: Option<WeaponKind>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PickupKind {
    Gem { value: f32 },
    Coin { gold: u32 },
    Medkit { heal: f32 },
    Magnet,
    Bomb,
    Chest,
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub pos: Vec2,
    pub kind: PickupKind,
    pub collected: bool,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub invuln: f32,
}

/// One run's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Playing,
    Paused,
    LevelUp(Vec<Choice>),
    Shop,
    GameOver,
    Victory,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub move_dir: Vec2,
    pub aim: Vec2,
    pub choose_upgrade: Option<usize>,
    pub reroll: bool,
    pub skip: bool,
    pub restart: bool,
    pub toggle_pause: bool,
    /// Нажатие активной способности (рывок).
    pub ability: bool,
    /// ЛКМ удерживается: стрелять по курсору, а не по авто-цели.
    pub shoot: bool,
}

type BossTimers = (Entity, f32, f32, f32, f32, f32, f32, Vec2);

pub struct Game {
    pub character: CharacterKind,
    pub difficulty: Difficulty,
    pub player: Player,
    pub stats: Stats,
    pub enemies: Slab<Enemy>,
    pub bullets: Vec<Bullet>,
    pub pickups: Vec<Pickup>,
    pub particles: Particles,
    pub float_texts: FloatTexts,
    pub camera: Camera,
    pub rng: Rng,
    pub spatial: SpatialHash,
    pub weapons: Vec<Weapon>,
    pub passives: Vec<Passive>,
    /// One-time run relics; never written to the meta save.
    pub relics: Vec<RelicKind>,
    pub gear: Vec<GearKind>,
    pub gear_quality: Vec<u8>,
    pub shop: Option<IntermissionShop>,
    pub shop_might_bonus: f32,
    pub shop_magnet_bonus: f32,
    pub shop_max_hp_bonus: f32,
    pub shop_cooldown_bonus: f32,
    pub shop_crit_bonus: f32,
    pub shop_armor_bonus: f32,
    pub shop_greed_bonus: f32,
    pub shop_area_bonus: f32,
    pub shop_speed_bonus: f32,
    pub shop_regen_bonus: f32,
    pub shop_luck_bonus: f32,
    pub wave: u32,
    pub wave_timer: f32,
    pub elite_timer: f32,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub kills: u32,
    pub elapsed: f32,
    pub state: State,
    pub earned_gold: u64,
    pub rerolls: u32,
    pub muzzle_flash: f32,
    pub orbit_angle: f32,
    pub orbit_tick: f32,
    pub boss: Option<Entity>,
    pub final_boss: bool,
    pub endless: bool,
    pub enemy_bullets: Vec<EnemyBullet>,
    pub mines: Vec<Mine>,
    pub hazards: Vec<Hazard>,
    /// Timer for deterministic, biome-specific arena hazard pulses.
    pub biome_hazard_timer: f32,
    pub boss_beams: Vec<BossBeam>,
    pub events: Vec<GameEvent>,
    /// Статистика забега.
    pub damage_dealt: f64,
    pub weapon_damage: [f64; 8],
    pub curse_stacks: u8,
    pub daily_day: Option<u32>,
    pub mutator: RunMutator,
    pub damage_taken: f64,
    pub gold_collected: u64,
    pub xp_collected: f64,
    /// Вспышка экрана при важных событиях.
    pub flash: f32,
    /// Kill-chain state is run-local and deliberately excluded from meta saves.
    pub momentum: KillMomentum,
    /// Optional run objective; never persisted to the meta save.
    pub contract: RunContract,
    /// Current biome challenge; resets on each realm transition.
    pub realm_trial: RealmTrial,
    pub elite_kills: u32,
    pub boss_kills: u32,
    /// Optional chamber challenge for the current realm.
    pub secret_room: SecretRoom,
    /// Bit 0: Eclipse Monarch; bit 1: Abyssal Twins.
    pub secret_boss_mask: u8,
    /// Остаток кулдауна рывка в секундах.
    pub ability_cooldown: f32,
    /// Остаток времени активного рывка.
    pub dash_timer: f32,
    /// Направление рывка.
    pub dash_dir: Vec2,
    /// Сколько золота забега потрачено в магазинах.
    pub gold_spent: u64,
    /// Фактическое направление последнего выстрела (для поворота оружия).
    pub aim_dir: Vec2,
    /// ЛКМ удерживается (для лазера прицела).
    pub shooting: bool,
    /// Постоянное мастерство оружия, скопированное из профиля.
    pub weapon_mastery: [u8; 8],
}

impl Game {
    pub fn new(character: CharacterKind, meta: &MetaProgress, seed: u64) -> Game {
        Game::new_with_difficulty(character, meta, Difficulty::Normal, seed)
    }

    pub fn new_with_difficulty(
        character: CharacterKind,
        meta: &MetaProgress,
        difficulty: Difficulty,
        seed: u64,
    ) -> Game {
        let mut stats = Stats::default();
        meta.apply(&mut stats);
        character.apply(&mut stats);
        crate::hero_traits::HeroTrait::for_character(character).apply(&mut stats);
        stats.luck += difficulty.gold_mult() - 1.0;

        let mut game = Game {
            character,
            difficulty,
            player: Player {
                pos: Vec2::ZERO,
                hp: stats.max_hp,
                max_hp: stats.max_hp,
                invuln: 0.0,
            },
            stats,
            enemies: Slab::new(),
            bullets: Vec::new(),
            pickups: Vec::new(),
            particles: Particles::new(2000),
            float_texts: FloatTexts::new(200),
            camera: Camera::new(Vec2::new(760.0, 430.0)),
            rng: Rng::new(seed),
            spatial: SpatialHash::new(96.0),
            weapons: vec![Weapon::new(character.starting_weapon())],
            passives: Vec::new(),
            relics: Vec::new(),
            gear: Vec::new(),
            gear_quality: Vec::new(),
            shop: None,
            shop_might_bonus: 0.0,
            shop_magnet_bonus: 0.0,
            shop_max_hp_bonus: 0.0,
            shop_cooldown_bonus: 0.0,
            shop_crit_bonus: 0.0,
            shop_armor_bonus: 0.0,
            shop_greed_bonus: 0.0,
            shop_area_bonus: 0.0,
            shop_speed_bonus: 0.0,
            shop_regen_bonus: 0.0,
            shop_luck_bonus: 0.0,
            wave: 0,
            wave_timer: 1.0,
            elite_timer: ELITE_INTERVAL,
            level: 1,
            xp: 0.0,
            xp_next: 25.0,
            kills: 0,
            elapsed: 0.0,
            state: State::Playing,
            earned_gold: 0,
            rerolls: 3,
            muzzle_flash: 0.0,
            orbit_angle: 0.0,
            orbit_tick: 0.0,
            boss: None,
            final_boss: false,
            endless: false,
            enemy_bullets: Vec::new(),
            mines: Vec::new(),
            hazards: Vec::new(),
            biome_hazard_timer: 8.0,
            boss_beams: Vec::new(),
            events: Vec::new(),
            damage_dealt: 0.0,
            weapon_damage: [0.0; 8],
            curse_stacks: 0,
            daily_day: None,
            mutator: RunMutator::Standard,
            damage_taken: 0.0,
            gold_collected: 0,
            xp_collected: 0.0,
            flash: 0.0,
            momentum: KillMomentum::default(),
            contract: RunContract::for_seed(seed),
            realm_trial: RealmTrial::for_biome(crate::biomes::for_wave(1).kind),
            elite_kills: 0,
            boss_kills: 0,
            secret_room: SecretRoom {
                active: false,
                ..SecretRoom::for_biome(crate::biomes::for_wave(1).kind)
            },
            secret_boss_mask: 0,
            ability_cooldown: 0.0,
            dash_timer: 0.0,
            dash_dir: Vec2::new(1.0, 0.0),
            gold_spent: 0,
            aim_dir: Vec2::new(1.0, 0.0),
            shooting: false,
            weapon_mastery: meta.weapon_levels,
        };
        if meta.weapon_level(character.starting_weapon()) >= 5 {
            game.weapons[0].level = 2;
        }
        game.wave = 1;
        game.spawn_wave();
        game.wave_timer = WAVE_INTERVAL;
        game
    }

    pub fn daily_params(day_key: u32) -> (CharacterKind, Difficulty, u64) {
        let mut rng = Rng::new((day_key as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5_5A5A);
        let char_idx = (rng.next_u64() as usize) % CharacterKind::ALL.len();
        let difficulty = if rng.next_u64().is_multiple_of(2) {
            Difficulty::Normal
        } else {
            Difficulty::Cursed
        };
        let seed = rng.next_u64() | 1;
        (CharacterKind::ALL[char_idx], difficulty, seed)
    }

    pub fn new_with_mutator(
        character: CharacterKind,
        meta: &MetaProgress,
        difficulty: Difficulty,
        mutator: RunMutator,
        seed: u64,
    ) -> Self {
        let mut game = Self::new_with_difficulty(character, meta, difficulty, seed);
        game.mutator = mutator;
        game.recompute_stats(meta);
        game.player.hp = game.player.max_hp;
        game
    }

    pub fn new_daily(day_key: u32, meta: &MetaProgress) -> Self {
        let (character, difficulty, seed) = Self::daily_params(day_key);
        let mut game = Self::new_with_difficulty(character, meta, difficulty, seed);
        game.daily_day = Some(day_key);
        game
    }

    // ---------------------------------------------------------------- stats

    pub fn passive_level(&self, kind: PassiveKind) -> u32 {
        self.passives
            .iter()
            .find(|passive| passive.kind == kind)
            .map(|passive| passive.level)
            .unwrap_or(0)
    }

    pub fn has_weapon(&self, kind: WeaponKind) -> bool {
        self.weapons.iter().any(|weapon| weapon.kind == kind)
    }

    pub fn weapon(&self, kind: WeaponKind) -> Option<&Weapon> {
        self.weapons.iter().find(|weapon| weapon.kind == kind)
    }

    fn weapon_mut(&mut self, kind: WeaponKind) -> Option<&mut Weapon> {
        self.weapons.iter_mut().find(|weapon| weapon.kind == kind)
    }

    /// Recompute stats from the base, character, meta levels and passives.
    pub fn recompute_stats(&mut self, meta: &MetaProgress) {
        let mut stats = Stats::default();
        meta.apply(&mut stats);
        self.character.apply(&mut stats);
        crate::hero_traits::HeroTrait::for_character(self.character).apply(&mut stats);
        // boss_kills is already part of the run checkpoint, so mastery survives continue.
        match self.character {
            CharacterKind::Juggernaut => {
                stats.armor += self.boss_kills as f32 * 1.5;
            }
            CharacterKind::Oracle => {
                stats.max_hp += self.boss_kills as f32 * 18.0;
            }
            CharacterKind::Vanguard => {
                stats.armor += self.boss_kills as f32;
            }
            CharacterKind::Engineer => {
                stats.magnet += self.boss_kills as f32 * 0.20;
            }
            CharacterKind::Chronomancer => {
                stats.cooldown = (stats.cooldown - self.boss_kills as f32 * 0.04).max(0.40);
            }
            CharacterKind::Ranger | CharacterKind::Arcanist => {}
        }
        for passive in &self.passives {
            passive.kind.apply(passive.level, &mut stats);
        }
        crate::synergy::apply(&self.weapons, &self.passives, &mut stats);
        for relic in &self.relics {
            relic.apply(&mut stats);
        }
        crate::synergy::apply_relic_resonances(&self.relics, &mut stats);
        for (index, item) in self.gear.iter().enumerate() {
            item.apply(&mut stats);
            item.apply_quality(
                ItemRarity::from_tier(*self.gear_quality.get(index).unwrap_or(&0)),
                &mut stats,
            );
        }
        crate::gear::apply_gear_set(&self.gear, &mut stats);
        let weapon_kinds = self
            .weapons
            .iter()
            .map(|weapon| weapon.kind)
            .collect::<Vec<_>>();
        let passive_kinds = self
            .passives
            .iter()
            .map(|passive| passive.kind)
            .collect::<Vec<_>>();
        crate::gear::apply_gear_affinities(&self.gear, &weapon_kinds, &passive_kinds, &mut stats);
        crate::fusion::apply_fusions(&self.weapons, &mut stats);
        stats.might += self.shop_might_bonus;
        stats.magnet += self.shop_magnet_bonus;
        stats.max_hp += self.shop_max_hp_bonus;
        stats.cooldown = (stats.cooldown - self.shop_cooldown_bonus).max(0.35);
        stats.crit_chance = (stats.crit_chance + self.shop_crit_bonus).min(0.75);
        stats.armor += self.shop_armor_bonus;
        stats.greed += self.shop_greed_bonus;
        stats.area += self.shop_area_bonus;
        stats.move_speed += self.shop_speed_bonus;
        stats.regen += self.shop_regen_bonus;
        stats.luck += self.shop_luck_bonus;
        match self.mutator {
            RunMutator::Standard | RunMutator::GoldRush => {}
            RunMutator::GlassCannon => {
                stats.might += 0.35;
                stats.max_hp = (stats.max_hp * 0.70).max(30.0);
            }
            RunMutator::Turbo => {
                stats.move_speed += 35.0;
                stats.cooldown = (stats.cooldown - 0.15).max(0.35);
            }
            RunMutator::Titanic => {
                stats.max_hp += 50.0;
                stats.armor += 2.5;
                stats.move_speed = (stats.move_speed - 15.0).max(120.0);
            }
            RunMutator::Berserker => {
                stats.might += 0.25;
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.armor = (stats.armor - 1.5).max(0.0);
            }
            RunMutator::Swarm => {
                stats.greed += 0.25;
            }
            RunMutator::ChronoShift => {
                stats.cooldown = (stats.cooldown - 0.20).max(0.35);
            }
            RunMutator::Overdrive => {
                stats.move_speed += 20.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.35);
            }
            RunMutator::Fortress => {
                stats.armor += 3.0;
                stats.regen += 0.8;
                stats.might = (stats.might - 0.10).max(0.5);
            }
            RunMutator::Bloodlust => {
                stats.might += 0.30;
                stats.crit_chance = (stats.crit_chance + 0.15).min(0.75);
                stats.max_hp = (stats.max_hp * 0.75).max(30.0);
            }
            RunMutator::GoldenFrenzy => {}
            RunMutator::HyperSpeed => {
                stats.move_speed += 45.0;
            }
            RunMutator::Ironclad => {
                stats.armor += 4.0;
                stats.max_hp += 30.0;
                stats.move_speed = (stats.move_speed - 20.0).max(120.0);
            }
            RunMutator::AreaMaster => {
                stats.area += 0.35;
                stats.cooldown += 0.10;
            }
            RunMutator::CritStorm => {
                stats.crit_chance = (stats.crit_chance + 0.22).min(0.75);
                stats.might += 0.15;
                stats.armor = (stats.armor - 1.5).max(0.0);
            }
            RunMutator::RegenWave => {
                stats.regen += 1.5;
                stats.max_hp += 20.0;
                stats.might = (stats.might - 0.10).max(0.5);
            }
            RunMutator::LuckyStrike => {
                stats.luck += 0.35;
                stats.crit_chance = (stats.crit_chance + 0.15).min(0.75);
            }
            RunMutator::CollectorRun => {
                stats.magnet += 0.60;
                stats.greed += 0.40;
            }
            RunMutator::ApexChallenge => {
                stats.might += 0.40;
                stats.greed += 0.40;
            }
            RunMutator::SolarisTrialM1 => {
                stats.might += 0.20;
            }
            RunMutator::VoidbornTrialM2 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::ChronoTrialM3 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::StormTrialM4 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::FrostTrialM5 => {
                stats.might += 0.20;
            }
            RunMutator::EmberTrialM6 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::VerdantTrialM7 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::ObsidianTrialM8 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::AstralTrialM9 => {
                stats.might += 0.20;
            }
            RunMutator::AetherTrialM10 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::AbyssalTrialM11 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::RadiantTrialM12 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::RunicTrialM13 => {
                stats.might += 0.20;
            }
            RunMutator::PrimalTrialM14 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::ApexTrialM15 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::CrimsonTrialM16 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::LunarTrialM17 => {
                stats.might += 0.20;
            }
            RunMutator::SpectralTrialM18 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::TitanTrialM19 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::NexusTrialM20 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::SolarisTrialM21 => {
                stats.might += 0.20;
            }
            RunMutator::VoidbornTrialM22 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::ChronoTrialM23 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::StormTrialM24 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::FrostTrialM25 => {
                stats.might += 0.20;
            }
            RunMutator::EmberTrialM26 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::VerdantTrialM27 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::ObsidianTrialM28 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::AstralTrialM29 => {
                stats.might += 0.20;
            }
            RunMutator::AetherTrialM30 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::AbyssalTrialM31 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::RadiantTrialM32 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::RunicTrialM33 => {
                stats.might += 0.20;
            }
            RunMutator::PrimalTrialM34 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::ApexTrialM35 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::CrimsonTrialM36 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
            RunMutator::LunarTrialM37 => {
                stats.might += 0.20;
            }
            RunMutator::SpectralTrialM38 => {
                stats.max_hp += 25.0;
                stats.armor += 2.0;
                stats.move_speed = (stats.move_speed - 10.0).max(120.0);
            }
            RunMutator::TitanTrialM39 => {
                stats.move_speed += 25.0;
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
            }
            RunMutator::NexusTrialM40 => {
                stats.greed += 0.30;
                stats.luck += 0.20;
            }
        }
        let hp_bonus = stats.max_hp - self.stats.max_hp;
        if hp_bonus > 0.0 {
            self.player.hp += hp_bonus;
        }
        self.stats = stats;
        self.player.max_hp = self.stats.max_hp;
        self.player.hp = self.player.hp.min(self.player.max_hp);
    }

    pub fn evolution_ready(&self, kind: WeaponKind) -> bool {
        let Some(weapon) = self.weapon(kind) else {
            return false;
        };
        if weapon.evolved || !weapon.maxed() {
            return false;
        }
        match kind.evolution_passive() {
            Some(passive) => self.passive_level(passive) >= 3,
            None => false,
        }
    }

    // --------------------------------------------------------------- update

    pub fn update(&mut self, dt: f32, input: &InputState, meta: &MetaProgress) {
        self.events.clear();
        match self.state.clone() {
            State::GameOver | State::Victory => {
                // Рестарт/выход после забега обрабатывает main.rs: R ведёт в меню,
                // Enter — новый забег, кнопки на экране итогов кликабельны.
                return;
            }
            State::Paused => {
                if input.toggle_pause {
                    self.state = State::Playing;
                }
                return;
            }
            State::Shop => {
                if input.reroll {
                    if let Some(shop) = self.shop.as_mut() {
                        let cost = shop.reroll_cost(self.stats.reroll_discount);
                        if self.earned_gold >= cost as u64 {
                            self.earned_gold -= cost as u64;
                            self.gold_spent += cost as u64;
                            shop.roll(self.stats.luck, self.stats.shop_discount, &mut self.rng);
                        }
                    }
                }
                if let Some(index) = input.choose_upgrade {
                    if let Some(mut shop) = self.shop.take() {
                        if shop.buy(index, self).is_ok() {
                            self.recompute_stats(meta);
                        }
                        self.shop = Some(shop);
                    }
                }
                if input.skip
                    || self
                        .shop
                        .as_ref()
                        .is_some_and(|shop| shop.offers.is_empty())
                {
                    self.shop = None;
                    self.state = State::Playing;
                    self.wave += 1;
                    self.wave_timer = WAVE_INTERVAL;
                    self.events.push(GameEvent::Wave);
                    self.spawn_wave();
                    if self.wave.is_multiple_of(BOSS_EVERY_N_WAVES) {
                        self.spawn_boss();
                    }
                }
                return;
            }
            State::LevelUp(choices) => {
                if input.reroll && self.rerolls > 0 {
                    self.rerolls -= 1;
                    self.state = State::LevelUp(self.roll_choices(meta));
                    self.events.push(GameEvent::Reroll);
                    return;
                }
                if input.skip {
                    self.earned_gold += self.gold_gain(15.0);
                    self.state = State::Playing;
                    return;
                }
                if let Some(index) = input.choose_upgrade {
                    if index < choices.len() {
                        self.apply_choice(choices[index], meta);
                        self.state = State::Playing;
                    }
                }
                return;
            }
            State::Playing => {}
        }

        if input.toggle_pause {
            self.state = State::Paused;
            return;
        }

        self.elapsed += dt;
        self.momentum.update(dt);
        self.particles.update(dt);
        self.float_texts.update(dt);
        self.camera.shake.update(dt);
        self.muzzle_flash = (self.muzzle_flash - dt * 6.0).max(0.0);
        self.flash = (self.flash - dt * 3.5).max(0.0);
        let orbit_speed = if self.weapon_mastery[WeaponKind::Orbit.index()] >= 3 {
            2.42
        } else {
            2.2
        };
        self.orbit_angle += dt * orbit_speed;
        self.orbit_tick -= dt;

        self.player.hp = (self.player.hp + self.stats.regen * dt).min(self.player.max_hp);
        self.player.invuln = (self.player.invuln - dt).max(0.0);

        self.update_ability(dt, input);
        self.move_player(dt, input);
        self.camera.follow(self.player.pos, dt, 9.0);

        self.rebuild_spatial();
        let hits = self.move_enemies(dt);
        self.apply_hits(hits, meta);
        self.rebuild_spatial();

        self.update_weapons(dt, input, meta);
        self.update_bullets(dt, meta);
        self.update_enemy_bullets(dt);
        self.update_boss_beams(dt);
        self.update_mines(dt, meta);
        self.update_hazards(dt);
        self.update_pickups(dt, meta);
        if self.contract.update(
            self.kills,
            self.elite_kills,
            self.boss_kills,
            self.xp_collected,
            self.elapsed,
            self.has_evolved_weapon(),
            self.earned_gold,
            self.weapons.len(),
            self.wave,
        ) {
            self.earned_gold += self.contract.reward;
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -58.0),
                format!("КОНТРАКТ ВЫПОЛНЕН! +{} золота", self.contract.reward),
                COLOR_CRIT,
                2.0,
                16.0,
            );
            self.camera.shake.add(0.25);
        }
        self.update_director(dt);
        if self.state != State::Playing {
            return;
        }
        self.contact_damage(dt);

        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.state = State::GameOver;
            self.events.push(GameEvent::Defeat);
            self.camera.shake.add(0.9);
            self.particles.spawn_burst(
                self.player.pos,
                Burst::new(
                    30,
                    220.0,
                    4.0,
                    0.8,
                    &[COLOR_PLAYER, Rgba::rgb(255, 255, 255)],
                ),
                &mut self.rng,
            );
        }
    }

    fn rebuild_spatial(&mut self) {
        self.spatial.clear();
        for (entity, enemy) in self.enemies.iter() {
            self.spatial.insert(enemy.pos, entity);
        }
    }

    fn move_player(&mut self, dt: f32, input: &InputState) {
        let speed = self.stats.move_speed.max(60.0);
        self.player.pos += input.move_dir.normalized() * speed * dt;
        if self.dash_timer > 0.0 {
            self.player.pos += self.dash_dir * DASH_SPEED * dt;
        }
        self.player.pos = arena_rect().clamp_point(self.player.pos, PLAYER_RADIUS);
    }

    /// Активная способность: короткий рывок с неуязвимостью.
    fn update_ability(&mut self, dt: f32, input: &InputState) {
        self.ability_cooldown = (self.ability_cooldown - dt).max(0.0);
        self.dash_timer = (self.dash_timer - dt).max(0.0);
        if !input.ability || self.ability_cooldown > 0.0 {
            return;
        }
        let dir = input.move_dir.normalized();
        let mut dash_dir = if dir.len_sq() > 0.01 {
            dir
        } else {
            (input.aim - self.player.pos).normalized()
        };
        if dash_dir.len_sq() < 0.01 {
            dash_dir = Vec2::new(1.0, 0.0);
        }
        self.dash_dir = dash_dir;
        self.dash_timer = DASH_TIME;
        self.ability_cooldown = ABILITY_COOLDOWN;
        self.player.invuln = self.player.invuln.max(DASH_INVULN);
        self.events.push(GameEvent::Dash);
        self.camera.shake.add(0.15);
        self.particles.spawn_burst(
            self.player.pos,
            Burst::new(
                8,
                180.0,
                2.0,
                0.25,
                &[COLOR_PLAYER, Rgba::rgb(255, 255, 255)],
            ),
            &mut self.rng,
        );
    }

    /// Множитель урона от постоянного мастерства оружия (+4% за уровень).
    pub fn weapon_mastery_mult(&self, kind: WeaponKind) -> f32 {
        1.0 + self.weapon_mastery[kind.index()] as f32 * 0.04
    }

    /// Готов ли рывок (для HUD).
    pub fn ability_ready(&self) -> bool {
        self.ability_cooldown <= 0.0
    }

    /// Прогресс кулдауна: 1.0 — готов, 0.0 — только что использован.
    pub fn ability_progress(&self) -> f32 {
        if ABILITY_COOLDOWN <= 0.0 {
            return 1.0;
        }
        1.0 - (self.ability_cooldown / ABILITY_COOLDOWN).clamp(0.0, 1.0)
    }

    /// Move enemies and return contact damage dealt to the player this frame.
    fn move_enemies(&mut self, dt: f32) -> Vec<Hit> {
        let player_pos = self.player.pos;
        let mut updates: Vec<(Entity, Vec2)> = Vec::with_capacity(self.enemies.len());
        let mut hits = Vec::new();
        let mut neighbours: Vec<Entity> = Vec::new();

        for (entity, enemy) in self.enemies.iter() {
            let to_player = player_pos - enemy.pos;
            let dir = to_player.normalized();
            let mut speed = enemy.speed;
            if enemy.affix == Some(EliteAffix::Swift) {
                speed *= 1.30;
            }
            if enemy.kind.is_boss() && enemy.enraged {
                speed *= 1.35;
            }

            // Bosses periodically charge in a straight line.
            if enemy.kind.is_boss() && enemy.charge_time > 0.0 {
                speed = enemy.speed * if enemy.enraged { 5.0 } else { 4.0 };
            }

            let mut pos = if enemy.kind.is_boss() && enemy.charge_time > 0.0 {
                enemy.pos + enemy.charge_dir * speed * dt
            } else {
                enemy.pos + dir * speed * dt
            };

            self.spatial
                .query_into(pos, enemy.kind.radius() * 1.5, &mut neighbours);
            let mut push = Vec2::ZERO;
            for other in neighbours.iter().copied() {
                if other == entity {
                    continue;
                }
                if let Some(other_enemy) = self.enemies.get(other) {
                    let delta = pos - other_enemy.pos;
                    let distance = delta.len();
                    let min_distance = enemy.kind.radius() + other_enemy.kind.radius();
                    if distance > 1e-3 && distance < min_distance {
                        push += delta.normalized() * ((min_distance - distance) * 2.0);
                    }
                }
            }
            pos += push.clamped(120.0) * dt;
            pos = arena_rect().clamp_point(pos, enemy.kind.radius());
            updates.push((entity, pos));
        }

        for (entity, pos) in updates {
            if let Some(enemy) = self.enemies.get_mut(entity) {
                enemy.pos = pos;
            }
        }

        // Advance boss timers separately to keep the borrow simple.
        let mut boss_updates: Vec<BossTimers> = Vec::new();
        let mut spawned: Vec<Enemy> = Vec::new();
        let mut volleys: Vec<EnemyBullet> = Vec::new();
        let mut beams: Vec<BossBeam> = Vec::new();
        for (entity, enemy) in self.enemies.iter() {
            if !enemy.kind.is_boss() {
                continue;
            }
            let mut charge_cooldown = enemy.charge_cooldown - dt;
            let mut charge_time = (enemy.charge_time - dt).max(0.0);
            let mut summon_timer = enemy.summon_timer - dt;
            let mut volley_timer = enemy.volley_timer - dt;
            let mut hazard_timer = enemy.hazard_timer - dt;
            let mut special_timer = enemy.special_timer - dt;
            let mut new_charge_dir = enemy.charge_dir;
            let boss_profile = enemy.boss_archetype.unwrap_or(BossArchetype::Warden);
            let phase_plan = boss_profile.phase_plan(enemy.boss_phase);
            let phase_attacks = phase_plan.attacks;
            let attack_warning = phase_plan.warning_seconds as f32 / 1000.0;
            let can_charge = phase_attacks.contains(&BossAttack::Charge);
            let can_summon = phase_attacks.contains(&BossAttack::Summon);
            let can_volley = phase_attacks.contains(&BossAttack::Volley);
            let can_hazard = phase_attacks.contains(&BossAttack::GroundRupture)
                || phase_attacks.contains(&BossAttack::Minefield);
            let can_beam = phase_attacks.contains(&BossAttack::BeamSweep);
            if can_charge && charge_cooldown <= 0.0 && charge_time <= 0.0 {
                new_charge_dir = (player_pos - enemy.pos).normalized();
                charge_time = 0.55;
                charge_cooldown = if enemy.enraged { 2.1 } else { 3.2 };
                hits.push(Hit {
                    entity,
                    damage: 0.0,
                    pos: enemy.pos,
                    crit: false,
                    shake: true,
                    source: None,
                });
            }
            if can_summon && summon_timer <= 0.0 {
                summon_timer = if enemy.enraged { 3.0 } else { 5.0 };
                let adds = if enemy.boss_archetype == Some(BossArchetype::Devourer) {
                    if enemy.enraged {
                        6
                    } else {
                        3
                    }
                } else if enemy.enraged {
                    4
                } else {
                    2
                };
                for _ in 0..adds {
                    let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
                    let pos =
                        arena_rect().clamp_point(enemy.pos + Vec2::from_angle(angle) * 70.0, 20.0);
                    let add_kind = if enemy.boss_archetype == Some(BossArchetype::Devourer) {
                        EnemyKind::Tank
                    } else {
                        EnemyKind::Runner
                    };
                    spawned.push(Enemy::new(add_kind, pos, 1.2, 1.0, 1.0));
                }
            }
            // Залп: кольцо снарядов + один прицельный в игрока.
            if can_volley && volley_timer <= 0.0 {
                volley_timer = if enemy.enraged { 2.4 } else { 3.8 };
                let damage = 10.0 * self.difficulty.damage_mult() * (1.0 + self.wave as f32 * 0.01);
                let speed = if enemy.enraged { 250.0 } else { 215.0 };
                if enemy.boss_archetype == Some(BossArchetype::Ravager) {
                    let aim = player_pos - enemy.pos;
                    let base_angle = aim.y.atan2(aim.x);
                    // The two missing central trajectories leave a readable escape lane.
                    for index in 0..9 {
                        if index == 3 || index == 4 {
                            continue;
                        }
                        let angle = base_angle + (index as f32 - 4.0) * 0.14;
                        volleys.push(EnemyBullet {
                            pos: enemy.pos,
                            vel: Vec2::from_angle(angle) * (speed + 35.0),
                            damage: damage * 0.9,
                            radius: 7.0,
                            life: 4.0,
                        });
                    }
                } else {
                    let count = if enemy.enraged { 14 } else { 10 };
                    for index in 0..count {
                        let angle = index as f32 * std::f32::consts::TAU / count as f32;
                        volleys.push(EnemyBullet {
                            pos: enemy.pos,
                            vel: Vec2::from_angle(angle) * speed,
                            damage,
                            radius: 7.0,
                            life: 4.0,
                        });
                    }
                    let aimed = (player_pos - enemy.pos).normalized() * (speed + 40.0);
                    volleys.push(EnemyBullet {
                        pos: enemy.pos,
                        vel: aimed,
                        damage: damage * 1.2,
                        radius: 8.0,
                        life: 4.0,
                    });
                }
            }
            if can_hazard && hazard_timer <= 0.0 {
                hazard_timer = if enemy.enraged { 3.2 } else { 4.8 };
                if enemy.boss_archetype == Some(BossArchetype::Warden) {
                    self.hazards.push(Hazard {
                        pos: enemy.pos,
                        radius: if enemy.boss_phase >= 3 { 220.0 } else { 176.0 },
                        warn: attack_warning,
                        damage: (22.0 + self.wave as f32 * 0.35) * self.difficulty.damage_mult(),
                    });
                } else if matches!(
                    enemy.boss_archetype,
                    Some(
                        BossArchetype::Broodmother
                            | BossArchetype::Devourer
                            | BossArchetype::CrystalWeaver
                    )
                ) {
                    let spread = if enemy.boss_archetype == Some(BossArchetype::Devourer) {
                        if enemy.boss_phase >= 3 {
                            158.0
                        } else {
                            132.0
                        }
                    } else if enemy.boss_phase >= 3 {
                        118.0
                    } else {
                        96.0
                    };
                    for (dx, dy) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        self.hazards.push(Hazard {
                            pos: arena_rect().clamp_point(
                                player_pos + Vec2::new(dx * spread, dy * spread),
                                84.0,
                            ),
                            radius: if enemy.boss_phase >= 3 { 62.0 } else { 54.0 },
                            warn: attack_warning,
                            damage: 15.0 * self.difficulty.damage_mult(),
                        });
                    }
                } else {
                    let count = if enemy.enraged { 3 } else { 2 };
                    for _ in 0..count {
                        let offset =
                            Vec2::from_angle(self.rng.range_f32(0.0, std::f32::consts::TAU))
                                * self.rng.range_f32(20.0, 140.0);
                        self.hazards.push(Hazard {
                            pos: player_pos + offset,
                            radius: if enemy.enraged { 90.0 } else { 75.0 },
                            warn: attack_warning,
                            damage: 18.0 * self.difficulty.damage_mult(),
                        });
                    }
                }
                self.events.push(GameEvent::Bomb);
                self.camera.shake.add(0.2);
            }
            if can_beam && special_timer <= 0.0 {
                let phase_factor = if enemy.boss_phase >= 3 {
                    0.78
                } else if enemy.boss_phase == 2 {
                    0.90
                } else {
                    1.0
                };
                special_timer = if enemy.boss_phase >= 3 {
                    5.2
                } else if enemy.boss_phase == 2 {
                    6.8
                } else {
                    8.5
                };
                let aim = player_pos - enemy.pos;
                beams.push(BossBeam {
                    origin: enemy.pos,
                    angle: aim.y.atan2(aim.x),
                    angular_speed: if matches!(
                        enemy.boss_archetype,
                        Some(BossArchetype::Stormcaller | BossArchetype::TempestArchon)
                    ) {
                        -1.55 * phase_factor
                    } else if enemy.boss_archetype == Some(BossArchetype::Harbinger) {
                        -1.05 * phase_factor
                    } else {
                        0.82 * phase_factor
                    },
                    length: 1700.0,
                    width: if enemy.boss_archetype == Some(BossArchetype::Harbinger) {
                        54.0
                    } else if matches!(
                        enemy.boss_archetype,
                        Some(BossArchetype::Stormcaller | BossArchetype::TempestArchon)
                    ) {
                        34.0
                    } else {
                        42.0
                    },
                    warn: attack_warning,
                    life: if enemy.boss_phase >= 3 { 2.8 } else { 2.2 },
                    damage: (17.0 + self.wave as f32 * 0.45) * self.difficulty.damage_mult(),
                });
            }
            boss_updates.push((
                entity,
                charge_cooldown,
                charge_time,
                summon_timer,
                volley_timer,
                hazard_timer,
                special_timer,
                new_charge_dir,
            ));
        }
        for (
            entity,
            charge_cooldown,
            charge_time,
            summon_timer,
            volley_timer,
            hazard_timer,
            special_timer,
            charge_dir,
        ) in boss_updates
        {
            if let Some(boss) = self.enemies.get_mut(entity) {
                boss.charge_cooldown = charge_cooldown;
                boss.charge_time = charge_time;
                boss.summon_timer = summon_timer;
                boss.volley_timer = volley_timer;
                boss.hazard_timer = hazard_timer;
                boss.special_timer = special_timer;
                boss.charge_dir = charge_dir;
            }
        }
        for bullet in volleys {
            if self.enemy_bullets.len() < 200 {
                self.enemy_bullets.push(bullet);
            }
        }
        self.boss_beams.extend(beams);
        for enemy in spawned {
            if self.enemies.len() < 400 {
                self.enemies.insert(enemy);
            }
        }

        hits
    }

    // -------------------------------------------------------------- weapons

    fn update_weapons(&mut self, dt: f32, input: &InputState, meta: &MetaProgress) {
        let cursor_dir = {
            let direction = (input.aim - self.player.pos).normalized();
            if direction.len_sq() < 1e-6 {
                Vec2::new(1.0, 0.0)
            } else {
                direction
            }
        };
        // ЛКМ — ручной огонь по курсору; без ЛКМ оружие само выбирает ближайшую цель.
        self.shooting = input.shoot;
        let auto_target = if input.shoot {
            None
        } else {
            self.nearest_enemy(self.player.pos, 820.0)
        };
        let aim_dir = match auto_target.and_then(|target| self.enemies.get(target)) {
            Some(enemy) if enemy.pos.dist_sq(self.player.pos) > 1e-4 => {
                (enemy.pos - self.player.pos).normalized()
            }
            _ => cursor_dir,
        };
        self.aim_dir = aim_dir;

        let mut hits: Vec<Hit> = Vec::new();
        let mut new_bullets: Vec<Bullet> = Vec::new();
        let fusions = crate::fusion::active_fusions(&self.weapons);
        let storm_circuit = fusions.contains(&crate::fusion::FusionKind::StormCircuit);
        let siege_engine = fusions.contains(&crate::fusion::FusionKind::SiegeEngine);
        let solar_bastion = fusions.contains(&crate::fusion::FusionKind::SolarBastion);
        let phantom_protocol = fusions.contains(&crate::fusion::FusionKind::PhantomProtocol);

        for weapon_index in 0..self.weapons.len() {
            let kind = self.weapons[weapon_index].kind;
            let evolved = self.weapons[weapon_index].evolved;
            let evolved_alt = self.weapons[weapon_index].evolved_alt;
            let level = self.weapons[weapon_index].level;
            let damage = self.weapons[weapon_index].damage()
                * self.stats.might
                * self.momentum.damage_multiplier()
                * self.weapon_mastery_mult(kind);
            let cooldown = (self.weapons[weapon_index].cooldown()
                * self.stats.cooldown
                * self.momentum.cooldown_multiplier())
            .max(0.05);
            self.weapons[weapon_index].timer -= dt;
            if self.weapons[weapon_index].timer > 0.0 {
                continue;
            }
            self.weapons[weapon_index].timer = cooldown;

            match kind {
                WeaponKind::Pistol => {
                    if let Some(target) = auto_target {
                        let pos = self
                            .enemies
                            .get(target)
                            .map(|enemy| enemy.pos)
                            .unwrap_or_default();
                        let dir = (pos - self.player.pos).normalized();
                        let crit = self.rng.chance(self.stats.crit_chance);
                        let damage = if crit { damage * 2.0 } else { damage };
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 6.0),
                            vel: dir * (evolved_speed(evolved, 900.0, 780.0)),
                            damage,
                            life: 1.2,
                            pierce: (if evolved_alt {
                                7
                            } else if evolved {
                                3
                            } else {
                                0
                            }) + if storm_circuit { 2 } else { 0 }
                                + if self.weapon_mastery[kind.index()] >= 3 {
                                    1
                                } else {
                                    0
                                },
                            radius: if evolved { 6.0 } else { 4.0 },
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                            source: Some(kind),
                        });
                        self.muzzle_flash = 1.0;
                    } else {
                        // No target: shoot where the player aims.
                        let crit = self.rng.chance(self.stats.crit_chance);
                        let damage = if crit { damage * 2.0 } else { damage };
                        new_bullets.push(Bullet {
                            pos: self.player.pos + aim_dir * (PLAYER_RADIUS + 6.0),
                            vel: aim_dir * 780.0,
                            damage,
                            life: 1.0,
                            pierce: 0,
                            radius: 4.0,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                            source: Some(kind),
                        });
                        self.muzzle_flash = 1.0;
                    }
                }
                WeaponKind::Shotgun => {
                    let count = 3
                        + level / 2
                        + if evolved { 3 } else { 0 }
                        + if evolved_alt { 2 } else { 0 }
                        + if siege_engine { 2 } else { 0 }
                        + if self.weapon_mastery[kind.index()] >= 3 {
                            1
                        } else {
                            0
                        };
                    let spread = if evolved_alt { 0.68 } else { 0.45 };
                    let crit = self.rng.chance(self.stats.crit_chance);
                    let damage = if crit { damage * 2.0 } else { damage };
                    for index in 0..count {
                        let offset = (index as f32 - (count - 1) as f32 / 2.0)
                            * (spread / count as f32)
                            * 3.0;
                        let dir = aim_dir.rotated(offset);
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 4.0),
                            vel: dir * 640.0,
                            damage,
                            life: 0.55,
                            pierce: 0,
                            radius: 4.5,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                            source: Some(kind),
                        });
                    }
                    self.muzzle_flash = 1.0;
                }
                WeaponKind::Knife => {
                    let count = 2
                        + level / 3
                        + if evolved_alt { 3 } else { 0 }
                        + if phantom_protocol { 2 } else { 0 };
                    for index in 0..count {
                        let offset = (index as f32 - (count - 1) as f32 / 2.0) * 0.08;
                        let dir = aim_dir.rotated(offset);
                        let crit = self.rng.chance(self.stats.crit_chance);
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 4.0),
                            vel: dir * 980.0,
                            damage: if crit { damage * 2.0 } else { damage },
                            life: 0.9,
                            pierce: 2
                                + level / 4
                                + if evolved { 3 } else { 0 }
                                + if evolved_alt { 2 } else { 0 }
                                + if self.weapon_mastery[kind.index()] >= 3 {
                                    1
                                } else {
                                    0
                                },
                            radius: 5.0,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: false,
                            source: Some(kind),
                        });
                    }
                }
                WeaponKind::Boomerang => {
                    let count = (if evolved { 3 } else { 1 } + level / 5)
                        + if evolved_alt { 2 } else { 0 }
                        + if phantom_protocol { 1 } else { 0 };
                    let crit = self.rng.chance(self.stats.crit_chance);
                    let damage = if crit { damage * 2.0 } else { damage };
                    for index in 0..count {
                        let offset = (index as f32 - (count - 1) as f32 / 2.0) * 0.35;
                        let dir = aim_dir.rotated(offset);
                        new_bullets.push(Bullet {
                            pos: self.player.pos + dir * (PLAYER_RADIUS + 6.0),
                            vel: dir * 560.0,
                            damage,
                            life: 1.7,
                            pierce: 6
                                + level / 2
                                + if evolved { 4 } else { 0 }
                                + if self.weapon_mastery[kind.index()] >= 3 {
                                    1
                                } else {
                                    0
                                },
                            radius: 8.0,
                            color: kind.color(),
                            hit: Vec::new(),
                            dead: false,
                            boomerang: true,
                            source: Some(kind),
                        });
                    }
                }
                WeaponKind::Mine => {
                    let count = if evolved { 2 } else { 1 } + level / 6;
                    let radius = (60.0
                        + level as f32 * 4.0
                        + if evolved { 30.0 } else { 0.0 }
                        + if evolved_alt { 42.0 } else { 0.0 }
                        + if siege_engine { 38.0 } else { 0.0 })
                        * self.stats.area
                        * if self.weapon_mastery[kind.index()] >= 3 {
                            1.15
                        } else {
                            1.0
                        };
                    let blast = damage
                        * if siege_engine {
                            1.18
                        } else if evolved_alt {
                            1.75
                        } else if evolved {
                            1.4
                        } else {
                            1.0
                        };
                    for _ in 0..count {
                        if self.mines.len() < 14 {
                            self.mines.push(Mine {
                                pos: self.player.pos,
                                radius,
                                damage: blast,
                                arm: 0.35,
                                age: 0.0,
                            });
                        }
                    }
                }
                WeaponKind::Aura => {
                    let radius = (aura_radius(level, evolved)
                        + if evolved_alt { 42.0 } else { 0.0 }
                        + if solar_bastion { 32.0 } else { 0.0 })
                        * self.stats.area
                        * if self.weapon_mastery[kind.index()] >= 3 {
                            1.12
                        } else {
                            1.0
                        };
                    let crit = self.rng.chance(self.stats.crit_chance);
                    let damage = if crit { damage * 2.0 } else { damage };
                    for (entity, enemy) in self.enemies.iter() {
                        if enemy.pos.dist(self.player.pos) <= radius + enemy.kind.radius() {
                            hits.push(Hit {
                                entity,
                                damage,
                                pos: enemy.pos,
                                crit,
                                shake: false,
                                source: Some(WeaponKind::Aura),
                            });
                        }
                    }
                }
                WeaponKind::Lightning => {
                    let strikes = 1
                        + level / 2
                        + if evolved { 2 } else { 0 }
                        + if evolved_alt { 3 } else { 0 }
                        + if storm_circuit { 2 } else { 0 }
                        + if self.weapon_mastery[kind.index()] >= 3 {
                            1
                        } else {
                            0
                        };
                    let mut targets: Vec<Entity> = Vec::new();
                    for (entity, enemy) in self.enemies.iter() {
                        if enemy.pos.dist(self.player.pos) <= 520.0 {
                            targets.push(entity);
                        }
                    }
                    self.rng.shuffle(&mut targets);
                    targets.truncate(strikes as usize);
                    for entity in targets {
                        if let Some(enemy) = self.enemies.get(entity) {
                            let crit = self.rng.chance(self.stats.crit_chance);
                            let strike_damage = if crit { damage * 2.0 } else { damage };
                            hits.push(Hit {
                                entity,
                                damage: strike_damage,
                                pos: enemy.pos,
                                crit,
                                shake: false,
                                source: Some(WeaponKind::Lightning),
                            });
                            self.particles.spawn_burst(
                                enemy.pos,
                                Burst::new(6, 220.0, 2.0, 0.3, &[kind.color()]),
                                &mut self.rng,
                            );
                        }
                    }
                }
                WeaponKind::Orbit => {}
            }
        }

        // Orbit weapon damages in ticks, independent of its (unused) cooldown.
        if self
            .weapons
            .iter()
            .any(|weapon| weapon.kind == WeaponKind::Orbit)
            && self.orbit_tick <= 0.0
        {
            self.orbit_tick = 0.20;
            let level = self
                .weapon(WeaponKind::Orbit)
                .map(|weapon| weapon.level)
                .unwrap_or(1);
            let evolved = self
                .weapon(WeaponKind::Orbit)
                .map(|weapon| weapon.evolved)
                .unwrap_or(false);
            let damage = self
                .weapon(WeaponKind::Orbit)
                .map(|weapon| weapon.damage())
                .unwrap_or(8.0)
                * self.stats.might
                * self.momentum.damage_multiplier();
            let radius = self.orbit_radius().unwrap_or(70.0 * self.stats.area);
            let count = orbit_count(level, evolved)
                + if self
                    .weapon(WeaponKind::Orbit)
                    .map(|w| w.evolved_alt)
                    .unwrap_or(false)
                {
                    2
                } else {
                    0
                }
                + if solar_bastion { 1 } else { 0 };
            for index in 0..count {
                let angle = self.orbit_angle + index as f32 * std::f32::consts::TAU / count as f32;
                let orb_pos = self.player.pos + Vec2::from_angle(angle) * radius;
                for (entity, enemy) in self.enemies.iter() {
                    if enemy.pos.dist(orb_pos) <= 14.0 + enemy.kind.radius() {
                        let crit = self.rng.chance(self.stats.crit_chance);
                        hits.push(Hit {
                            entity,
                            damage: if crit { damage * 2.0 } else { damage },
                            pos: enemy.pos,
                            crit,
                            shake: false,
                            source: Some(WeaponKind::Orbit),
                        });
                    }
                }
            }
        }

        self.apply_hits(hits, meta);
        if !new_bullets.is_empty() {
            self.events.push(GameEvent::Shoot);
        }
        for bullet in new_bullets {
            if self.bullets.len() < 600 {
                self.bullets.push(bullet);
            }
        }
    }

    fn nearest_enemy(&self, point: Vec2, max_range: f32) -> Option<Entity> {
        let mut best: Option<(Entity, f32)> = None;
        for (entity, enemy) in self.enemies.iter() {
            let distance = point.dist(enemy.pos);
            if distance <= max_range && best.map(|(_, best)| distance < best).unwrap_or(true) {
                best = Some((entity, distance));
            }
        }
        best.map(|(entity, _)| entity)
    }

    // -------------------------------------------------------------- bullets

    fn update_bullets(&mut self, dt: f32, meta: &MetaProgress) {
        let arena = arena_rect();
        let mut hits: Vec<Hit> = Vec::new();
        for index in 0..self.bullets.len() {
            let bullet = &mut self.bullets[index];
            bullet.life -= dt;
            bullet.pos += bullet.vel * dt;
            if bullet.boomerang && bullet.life < 0.9 {
                let home = self.player.pos - bullet.pos;
                if home.len() < 24.0 {
                    bullet.dead = true;
                    continue;
                }
                bullet.vel = home.normalized() * 640.0;
            }
            if bullet.life <= 0.0
                || bullet.pos.x < arena.min.x - 250.0
                || bullet.pos.x > arena.max.x + 250.0
                || bullet.pos.y < arena.min.y - 250.0
                || bullet.pos.y > arena.max.y + 250.0
            {
                bullet.dead = true;
                continue;
            }
            let candidates = self.spatial.query(bullet.pos, bullet.radius + 40.0);
            for entity in candidates {
                if bullet.hit.contains(&entity) {
                    continue;
                }
                let damage = bullet.damage;
                let Some(enemy) = self.enemies.get_mut(entity) else {
                    continue;
                };
                let enemy_radius = enemy.kind.radius();
                let enemy_pos = enemy.pos;
                if bullet.pos.dist(enemy_pos) > bullet.radius + enemy_radius {
                    continue;
                }
                let crit = false; // crit decided when the shot was created
                bullet.hit.push(entity);
                hits.push(Hit {
                    entity,
                    damage,
                    pos: enemy_pos,
                    crit,
                    shake: false,
                    source: bullet.source,
                });
                if bullet.pierce == 0 {
                    bullet.dead = true;
                } else {
                    bullet.pierce -= 1;
                }
                if bullet.dead {
                    break;
                }
            }
        }
        self.bullets.retain(|bullet| !bullet.dead);
        self.apply_hits(hits, meta);
    }

    /// Полёт вражеских снарядов и урон игроку.
    fn update_enemy_bullets(&mut self, dt: f32) {
        for bullet in &mut self.enemy_bullets {
            bullet.life -= dt;
            bullet.pos += bullet.vel * dt;
        }

        let arena = arena_rect();
        let player_pos = self.player.pos;
        let invuln = self.player.invuln;
        let armor = self.stats.armor;
        let mut damage_taken = 0.0f32;
        self.enemy_bullets.retain(|bullet| {
            if bullet.life <= 0.0
                || bullet.pos.x < arena.min.x - 200.0
                || bullet.pos.x > arena.max.x + 200.0
                || bullet.pos.y < arena.min.y - 200.0
                || bullet.pos.y > arena.max.y + 200.0
            {
                return false;
            }
            if invuln <= 0.0 && bullet.pos.dist(player_pos) < bullet.radius + PLAYER_RADIUS {
                damage_taken = (bullet.damage - armor).max(1.0);
                return false;
            }
            true
        });

        if damage_taken > 0.0 {
            self.player.hp -= damage_taken;
            self.player.invuln = 0.45;
            self.damage_taken += damage_taken as f64;
            self.flash = 0.5;
            self.events.push(GameEvent::Hurt);
            self.camera.shake.add(0.45);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -24.0),
                format!("-{:.0}", damage_taken),
                Rgba::rgb(248, 113, 113),
                0.8,
                35.0,
            );
            self.particles.spawn_burst(
                self.player.pos,
                Burst::new(6, 140.0, 2.0, 0.3, &[Rgba::rgb(239, 68, 68)]),
                &mut self.rng,
            );
        }
    }

    fn update_boss_beams(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let invuln = self.player.invuln;
        let armor = self.stats.armor;
        let mut damage_taken = 0.0f32;
        self.boss_beams.retain_mut(|beam| {
            if beam.warn > 0.0 {
                beam.warn = (beam.warn - dt).max(0.0);
                return true;
            }
            beam.angle += beam.angular_speed * dt;
            beam.life -= dt;
            if invuln <= 0.0 {
                let dx = player_pos.x - beam.origin.x;
                let dy = player_pos.y - beam.origin.y;
                let along = dx * beam.angle.cos() + dy * beam.angle.sin();
                let across = -dx * beam.angle.sin() + dy * beam.angle.cos();
                if (0.0..=beam.length).contains(&along)
                    && across.abs() <= beam.width * 0.5 + PLAYER_RADIUS
                {
                    damage_taken = (beam.damage - armor).max(1.0);
                }
            }
            beam.life > 0.0
        });
        if damage_taken > 0.0 {
            self.player.hp -= damage_taken;
            self.player.invuln = 0.48;
            self.damage_taken += damage_taken as f64;
            self.flash = 0.42;
            self.events.push(GameEvent::Hurt);
            self.camera.shake.add(0.35);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -24.0),
                format!("-{:.0}", damage_taken),
                Rgba::rgb(248, 113, 113),
                0.8,
                35.0,
            );
        }
    }

    // --------------------------------------------------------------- damage

    fn apply_hits(&mut self, hits: Vec<Hit>, meta: &MetaProgress) {
        let mut dead: Vec<(Entity, Vec2, EnemyKind)> = Vec::new();
        let mut enraged: Vec<(Vec2, u8)> = Vec::new();
        for hit in hits {
            if hit.damage <= 0.0 {
                if hit.shake {
                    self.camera.shake.add(0.3);
                }
                continue;
            }
            let Some(enemy) = self.enemies.get_mut(hit.entity) else {
                continue;
            };
            let actual_damage = if matches!(
                enemy.affix,
                Some(EliteAffix::Bulwark | EliteAffix::Crystalline)
            ) {
                hit.damage * 0.78
            } else {
                hit.damage
            };
            enemy.hp -= actual_damage;
            self.damage_dealt += actual_damage as f64;
            if let Some(source) = hit.source {
                self.weapon_damage[source.index()] += actual_damage as f64;
            }
            enemy.hit_flash = 0.1;
            let impact = hit.pos;
            let kind = enemy.kind;
            let damage = actual_damage;
            let crit = hit.crit;
            if enemy.kind.is_boss() {
                let profile = enemy
                    .boss_archetype
                    .unwrap_or(BossArchetype::Warden)
                    .profile();
                let hp_fraction = enemy.hp / enemy.max_hp;
                if enemy.boss_phase == 1 && hp_fraction <= profile.phase_two_at {
                    enemy.boss_phase = 2;
                    enemy.enraged = true;
                    enraged.push((enemy.pos, enemy.boss_phase));
                } else if enemy.boss_phase == 2 && hp_fraction <= profile.phase_three_at {
                    enemy.boss_phase = 3;
                    enemy.speed *= 1.18;
                    enemy.damage *= 1.15;
                    enraged.push((enemy.pos, enemy.boss_phase));
                }
            }
            self.events.push(GameEvent::Hit);
            self.float_texts.spawn(
                impact + Vec2::new(0.0, -12.0),
                format!("{:.0}", damage),
                if crit {
                    COLOR_CRIT
                } else {
                    Rgba::rgb(255, 255, 255)
                },
                if crit { 0.7 } else { 0.5 },
                if crit { 55.0 } else { 40.0 },
            );
            self.particles.spawn_burst(
                impact,
                Burst::new(if crit { 6 } else { 3 }, 130.0, 2.0, 0.18, &[kind.color()]),
                &mut self.rng,
            );
            if enemy.hp <= 0.0 {
                dead.push((hit.entity, enemy.pos, kind));
            }
            let _ = meta;
        }
        for (position, phase) in enraged {
            self.events.push(GameEvent::BossEnrage);
            self.flash = 0.55;
            self.camera.shake.add(0.7);
            self.float_texts.spawn(
                position + Vec2::new(0.0, -60.0),
                if phase >= 3 {
                    "ФАЗА 3: КАТАКЛИЗМ"
                } else {
                    "ФАЗА 2: ЯРОСТЬ"
                },
                Rgba::rgb(255, 120, 120),
                1.6,
                14.0,
            );
            self.particles.spawn_burst(
                position,
                Burst::new(24, 260.0, 3.5, 0.6, &[Rgba::rgb(248, 113, 113)]),
                &mut self.rng,
            );
        }
        for (entity, pos, kind) in dead {
            self.kill_enemy(entity, pos, kind);
        }
    }

    fn kill_enemy(&mut self, entity: Entity, pos: Vec2, kind: EnemyKind) {
        self.enemies.remove(entity);
        self.kills += 1;
        if self.realm_trial.register_kill(kind) {
            self.earned_gold += self.realm_trial.reward;
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -58.0),
                format!("ИСПЫТАНИЕ ПРОЙДЕНО: +{} ЗОЛОТА", self.realm_trial.reward),
                COLOR_CRIT,
                2.2,
                16.0,
            );
            self.camera.shake.add(0.3);
        }
        if self.secret_room.register_kill(kind) {
            self.earned_gold += self.secret_room.reward;
            self.pickups.push(Pickup {
                pos,
                kind: PickupKind::Chest,
                collected: false,
            });
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -78.0),
                format!(
                    "{} ПРОЙДЕНА: +{} ЗОЛОТА",
                    self.secret_room.name.to_uppercase(),
                    self.secret_room.reward
                ),
                COLOR_CRIT,
                2.4,
                17.0,
            );
            self.camera.shake.add(0.45);
        }
        if kind == EnemyKind::Elite {
            self.elite_kills += 1;
        }
        if kind == EnemyKind::Boss {
            self.boss_kills += 1;
            match BossArchetype::for_wave(self.wave) {
                BossArchetype::EclipseMonarch => self.secret_boss_mask |= 1,
                BossArchetype::AbyssalTwin => self.secret_boss_mask |= 2,
                _ => {}
            }
            // Every boss victory advances the hero's signature mastery.
            let reward_text = match self.character {
                CharacterKind::Ranger => {
                    self.player.hp =
                        (self.player.hp + self.player.max_hp * 0.20).min(self.player.max_hp);
                    "ОСОБЕННОСТЬ: ЛЕЧЕНИЕ +20% HP"
                }
                CharacterKind::Juggernaut => {
                    self.stats.armor += 1.5;
                    "ОСОБЕННОСТЬ: +1,5 БРОНИ"
                }
                CharacterKind::Oracle => {
                    self.stats.max_hp += 18.0;
                    self.player.max_hp += 18.0;
                    self.player.hp =
                        (self.player.hp + self.player.max_hp * 0.18).min(self.player.max_hp);
                    "ОСОБЕННОСТЬ: +18 HP И ЛЕЧЕНИЕ"
                }
                CharacterKind::Arcanist => {
                    let bonus = self.gold_gain(25.0);
                    self.earned_gold += bonus;
                    "ОСОБЕННОСТЬ: +25 ЗОЛОТА"
                }
                CharacterKind::Vanguard => {
                    self.stats.armor += 1.0;
                    self.player.hp =
                        (self.player.hp + self.player.max_hp * 0.10).min(self.player.max_hp);
                    "ОСОБЕННОСТЬ: +1 БРОНЯ И ЛЕЧЕНИЕ"
                }
                CharacterKind::Engineer => {
                    self.stats.magnet += 0.20;
                    "ОСОБЕННОСТЬ: +20% МАГНИТА"
                }
                CharacterKind::Chronomancer => {
                    self.stats.cooldown = (self.stats.cooldown - 0.04).max(0.40);
                    "ОСОБЕННОСТЬ: -4% ПЕРЕЗАРЯДКИ"
                }
            };
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -76.0),
                reward_text,
                COLOR_CRIT,
                2.0,
                12.0,
            );
        }
        self.events.push(GameEvent::Kill);
        if self.momentum.on_kill() {
            let label = self.momentum.label().unwrap_or("РАЗГОН");
            self.float_texts.spawn(
                pos + Vec2::new(0.0, -48.0),
                format!("{}!", label),
                COLOR_CRIT,
                1.1,
                24.0,
            );
            self.camera.shake.add(0.12);
        }
        self.pickups.push(Pickup {
            pos,
            kind: PickupKind::Gem { value: kind.xp() },
            collected: false,
        });
        if self.rng.chance(0.22 + 0.05 * self.stats.luck) {
            self.pickups.push(Pickup {
                pos: pos + Vec2::new(14.0, 0.0),
                kind: PickupKind::Coin { gold: 3 },
                collected: false,
            });
        }
        self.particles.spawn_burst(
            pos,
            Burst::new(
                12,
                180.0,
                3.0,
                0.4,
                &[kind.color(), Rgba::rgb(255, 255, 255)],
            ),
            &mut self.rng,
        );

        match kind {
            EnemyKind::Boss => {
                self.boss = None;
                self.boss_beams.clear();
                self.camera.shake.add(0.8);
                if self.final_boss {
                    self.state = State::Victory;
                    self.events.push(GameEvent::Victory);
                    let final_bounty = match self.difficulty {
                        Difficulty::Normal => 0.0,
                        Difficulty::Cursed => 50.0,
                        Difficulty::Nightmare => 120.0,
                    };
                    self.earned_gold += self.gold_gain(150.0 + final_bounty);
                } else {
                    self.pickups.push(Pickup {
                        pos: pos + Vec2::new(30.0, 0.0),
                        kind: PickupKind::Chest,
                        collected: false,
                    });
                    let difficulty_bounty = match self.difficulty {
                        Difficulty::Normal => 0.0,
                        Difficulty::Cursed => 20.0,
                        Difficulty::Nightmare => 55.0,
                    };
                    self.earned_gold += self.gold_gain(40.0 + difficulty_bounty);
                    self.enemies.clear();
                    self.bullets.clear();
                    self.enemy_bullets.clear();
                    self.hazards.clear();
                    self.mines.clear();
                    self.shop = Some(IntermissionShop::new(
                        self.wave,
                        self.stats.luck,
                        self.stats.shop_discount,
                        &mut self.rng,
                    ));
                    self.state = State::Shop;
                    self.float_texts.spawn(
                        self.player.pos + Vec2::new(0.0, -70.0),
                        "АРЕНА ЗАЧИЩЕНА: МАГАЗИН",
                        COLOR_CRIT,
                        2.0,
                        12.0,
                    );
                }
            }
            EnemyKind::Elite => {
                self.pickups.push(Pickup {
                    pos: pos + Vec2::new(24.0, 0.0),
                    kind: PickupKind::Chest,
                    collected: false,
                });
            }
            _ => {}
        }
    }

    fn contact_damage(&mut self, dt: f32) {
        for enemy in self.enemies.values_mut() {
            enemy.attack_cooldown = (enemy.attack_cooldown - dt).max(0.0);
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
        }
        if self.player.invuln > 0.0 {
            return;
        }
        let mut attacker = None;
        for (entity, enemy) in self.enemies.iter() {
            let touch_distance = PLAYER_RADIUS + enemy.kind.radius();
            if enemy.attack_cooldown <= 0.0 && self.player.pos.dist(enemy.pos) < touch_distance {
                attacker = Some((entity, enemy.damage));
                break;
            }
        }
        let Some((entity, damage)) = attacker else {
            return;
        };
        let damage = (damage - self.stats.armor).max(1.0);
        if let Some(enemy) = self.enemies.get_mut(entity) {
            enemy.attack_cooldown = 1.1;
        }
        self.player.hp -= damage;
        self.player.invuln = 0.45;
        self.damage_taken += damage as f64;
        self.flash = 0.5;
        self.events.push(GameEvent::Hurt);
        self.camera.shake.add(0.5);
        self.float_texts.spawn(
            self.player.pos + Vec2::new(0.0, -24.0),
            format!("-{:.0}", damage),
            Rgba::rgb(248, 113, 113),
            0.8,
            35.0,
        );
        self.particles.spawn_burst(
            self.player.pos,
            Burst::new(8, 150.0, 2.5, 0.3, &[Rgba::rgb(239, 68, 68)]),
            &mut self.rng,
        );
    }

    // -------------------------------------------------------------- pickups

    fn update_mines(&mut self, dt: f32, meta: &MetaProgress) {
        let mut survivors: Vec<Mine> = Vec::new();
        let mut hits: Vec<Hit> = Vec::new();
        let mut explosions: Vec<Vec2> = Vec::new();

        for mut mine in self.mines.drain(..) {
            mine.arm = (mine.arm - dt).max(0.0);
            mine.age += dt;
            let mut explode = mine.age >= 8.0;
            if mine.arm <= 0.0 {
                for (entity, enemy) in self.enemies.iter() {
                    if enemy.pos.dist(mine.pos) <= mine.radius + enemy.kind.radius() {
                        hits.push(Hit {
                            entity,
                            damage: mine.damage,
                            pos: enemy.pos,
                            crit: false,
                            shake: false,
                            source: Some(WeaponKind::Mine),
                        });
                        explode = true;
                    }
                }
            }
            if explode {
                explosions.push(mine.pos);
            } else {
                survivors.push(mine);
            }
        }
        self.mines = survivors;

        for position in explosions {
            self.events.push(GameEvent::Bomb);
            self.camera.shake.add(0.25);
            self.particles.spawn_burst(
                position,
                Burst::new(
                    10,
                    190.0,
                    3.0,
                    0.35,
                    &[Rgba::rgb(251, 113, 133), Rgba::rgb(255, 255, 255)],
                ),
                &mut self.rng,
            );
        }
        self.apply_hits(hits, meta);
    }

    fn update_hazards(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let invuln = self.player.invuln;
        let armor = self.stats.armor;
        let mut damage_taken = 0.0f32;
        let mut survivors: Vec<Hazard> = Vec::new();

        for mut hazard in self.hazards.drain(..) {
            hazard.warn -= dt;
            if hazard.warn > 0.0 {
                survivors.push(hazard);
                continue;
            }
            if invuln <= 0.0 && player_pos.dist(hazard.pos) <= hazard.radius + PLAYER_RADIUS {
                damage_taken = (hazard.damage - armor).max(1.0);
            }
            self.camera.shake.add(0.3);
            self.particles.spawn_burst(
                hazard.pos,
                Burst::new(
                    14,
                    220.0,
                    3.5,
                    0.4,
                    &[Rgba::rgb(248, 113, 113), Rgba::rgb(255, 200, 120)],
                ),
                &mut self.rng,
            );
        }
        self.hazards = survivors;

        if damage_taken > 0.0 {
            self.player.hp -= damage_taken;
            self.player.invuln = 0.45;
            self.damage_taken += damage_taken as f64;
            self.flash = 0.45;
            self.events.push(GameEvent::Hurt);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -24.0),
                format!("-{:.0}", damage_taken),
                Rgba::rgb(248, 113, 113),
                0.8,
                35.0,
            );
        }
    }

    fn update_pickups(&mut self, dt: f32, meta: &MetaProgress) {
        let pickup_range = 150.0 * self.stats.magnet;
        let player = self.player.pos;
        let gold_mult = self.stats.greed * self.difficulty.gold_mult();
        let mut gained_xp = 0.0;
        let mut gained_gold: u64 = 0;
        let mut effects: Vec<PickupKind> = Vec::new();

        for index in 0..self.pickups.len() {
            let pickup_pos = self.pickups[index].pos;
            let kind = self.pickups[index].kind;
            let to_player = player - pickup_pos;
            let distance = to_player.len();

            let attracted = match kind {
                PickupKind::Gem { .. } | PickupKind::Coin { .. } => distance < pickup_range,
                _ => false,
            };
            if attracted && distance > 1e-3 {
                let step = (420.0 * dt).min(distance);
                self.pickups[index].pos += to_player.normalized() * step;
            }

            if distance < PLAYER_RADIUS + 12.0 {
                self.pickups[index].collected = true;
                match kind {
                    PickupKind::Gem { value } => {
                        let curse_xp = 1.0 + self.curse_stacks as f32 * 0.15;
                        gained_xp += value * self.stats.growth * curse_xp;
                        self.events.push(GameEvent::Pickup);
                    }
                    PickupKind::Coin { gold } => {
                        gained_gold += (gold as f32 * gold_mult).round() as u64;
                        self.events.push(GameEvent::Coin);
                    }
                    other => effects.push(other),
                }
            }
        }
        self.pickups.retain(|pickup| !pickup.collected);

        for effect in effects {
            self.apply_pickup_effect(effect, meta);
        }

        self.gold_collected += gained_gold;
        self.xp_collected += gained_xp as f64;

        if gained_gold > 0 {
            self.earned_gold += gained_gold;
            self.float_texts.spawn(
                player + Vec2::new(0.0, -28.0),
                format!("+{gained_gold} золота"),
                COLOR_COIN,
                0.7,
                40.0,
            );
        }
        if gained_xp > 0.0 {
            self.xp += gained_xp;
            if self.xp >= self.xp_next {
                self.level_up(meta);
            }
        }
    }

    fn apply_pickup_effect(&mut self, kind: PickupKind, meta: &MetaProgress) {
        match kind {
            PickupKind::Medkit { heal } => {
                self.player.hp = (self.player.hp + heal).min(self.player.max_hp);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -30.0),
                    format!("+{heal:.0} HP"),
                    Rgba::rgb(74, 222, 128),
                    0.8,
                    35.0,
                );
            }
            PickupKind::Magnet => {
                let mut pulled: Vec<PickupKind> = Vec::new();
                for pickup in &self.pickups {
                    if matches!(pickup.kind, PickupKind::Gem { .. }) {
                        pulled.push(pickup.kind);
                    }
                }
                let mut magnet_xp = 0.0;
                let curse_xp = 1.0 + self.curse_stacks as f32 * 0.15;
                for gem in pulled {
                    if let PickupKind::Gem { value } = gem {
                        magnet_xp += value * self.stats.growth * curse_xp;
                    }
                }
                self.xp += magnet_xp;
                self.xp_collected += magnet_xp as f64;
                self.pickups
                    .retain(|pickup| !matches!(pickup.kind, PickupKind::Gem { .. }));
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -30.0),
                    "МАГНИТ",
                    Rgba::rgb(96, 165, 250),
                    0.9,
                    30.0,
                );
                if self.xp >= self.xp_next {
                    self.level_up(meta);
                }
            }
            PickupKind::Bomb => {
                let mut hits = Vec::new();
                for (entity, enemy) in self.enemies.iter() {
                    hits.push(Hit {
                        entity,
                        damage: 60.0 * self.stats.might,
                        pos: enemy.pos,
                        crit: false,
                        shake: false,
                        source: None,
                    });
                }
                self.enemy_bullets.clear();
                self.events.push(GameEvent::Bomb);
                self.camera.shake.add(0.7);
                self.apply_hits(hits, meta);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -30.0),
                    "БУМ",
                    Rgba::rgb(251, 146, 60),
                    0.9,
                    30.0,
                );
            }
            PickupKind::Chest => {
                self.events.push(GameEvent::Chest);
                self.open_chest(meta);
            }
            PickupKind::Gem { .. } | PickupKind::Coin { .. } => {}
        }
    }

    fn open_chest(&mut self, meta: &MetaProgress) {
        let roll = self.rng.next_f32();
        if roll < 0.45 {
            // Upgrade a random weapon that is not maxed yet.
            let candidates: Vec<WeaponKind> = self
                .weapons
                .iter()
                .filter(|weapon| !weapon.maxed())
                .map(|weapon| weapon.kind)
                .collect();
            if let Some(kind) = self.rng.pick(&candidates).copied() {
                if let Some(weapon) = self.weapon_mut(kind) {
                    weapon.level += 1;
                }
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -34.0),
                    format!("{} +1", kind.name()),
                    COLOR_COIN,
                    1.0,
                    30.0,
                );
                return;
            }
        }
        if roll < 0.7 {
            let candidates: Vec<PassiveKind> = PassiveKind::ALL
                .into_iter()
                .filter(|kind| self.passive_level(*kind) < PassiveKind::MAX_LEVEL)
                .collect();
            if let Some(kind) = self.rng.pick(&candidates).copied() {
                self.add_passive(kind);
                self.recompute_stats(meta);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -34.0),
                    format!("{} +1", kind.name()),
                    COLOR_COIN,
                    1.0,
                    30.0,
                );
                return;
            }
        }
        let gold = (25.0 + self.rng.range_f32(0.0, 30.0)) * self.stats.greed;
        self.earned_gold += (gold * self.difficulty.gold_mult()).round() as u64;
        self.float_texts.spawn(
            self.player.pos + Vec2::new(0.0, -34.0),
            format!("+{:.0} золота", gold),
            COLOR_COIN,
            1.0,
            30.0,
        );
    }

    // ------------------------------------------------------- progression

    fn add_passive(&mut self, kind: PassiveKind) {
        if let Some(passive) = self
            .passives
            .iter_mut()
            .find(|passive| passive.kind == kind)
        {
            passive.level = (passive.level + 1).min(PassiveKind::MAX_LEVEL);
        } else {
            self.passives.push(Passive { kind, level: 1 });
        }
    }

    fn level_up(&mut self, meta: &MetaProgress) {
        while self.xp >= self.xp_next {
            self.xp -= self.xp_next;
            self.xp_next = self.xp_next * 1.22 + 3.0;
            self.level += 1;
        }
        let choices = self.roll_choices(meta);
        self.events.push(GameEvent::LevelUp);
        self.state = State::LevelUp(choices);
    }

    fn roll_choices(&mut self, _meta: &MetaProgress) -> Vec<Choice> {
        let mut pool: Vec<Choice> = Vec::new();

        // Evolutions first: they are the build-defining picks.
        for weapon in &self.weapons {
            if self.evolution_ready(weapon.kind) {
                pool.push(Choice::Evolve(weapon.kind));
                pool.push(Choice::EvolveAlt(weapon.kind));
            }
        }
        // Upgrades for owned weapons, then new weapons while slots remain.
        for weapon in &self.weapons {
            if !weapon.evolved && !weapon.maxed() {
                pool.push(Choice::Weapon(weapon.kind));
            }
        }
        if self.weapons.len() < MAX_WEAPONS {
            for kind in WeaponKind::ALL {
                if !self.has_weapon(kind) {
                    pool.push(Choice::Weapon(kind));
                }
            }
        }
        // Relics are deliberately rare: at most one candidate is offered per level-up.
        // This keeps them exciting without crowding out core weapon/passive decisions.
        if self.relics.len() < RelicKind::MAX_SLOTS && self.rng.next_f32() < 0.18 {
            let mut available = RelicKind::ALL.to_vec();
            available.retain(|kind| !self.relics.contains(kind));
            self.rng.shuffle(&mut available);
            if let Some(kind) = available.first() {
                pool.push(Choice::Relic(*kind));
            }
        }
        // Rare run equipment; no duplicates and only two slots.
        if self.gear.len() < GearKind::MAX_SLOTS && self.rng.next_f32() < 0.16 {
            let mut available = GearKind::ALL.to_vec();
            available.retain(|kind| !self.gear.contains(kind));
            self.rng.shuffle(&mut available);
            if let Some(kind) = available.first() {
                let rarity = ItemRarity::roll(self.stats.luck, self.rng.next_f32()) as u8;
                pool.push(Choice::Gear(*kind, rarity));
            }
        }
        // Passives.
        for kind in PassiveKind::ALL {
            if self.passive_level(kind) < PassiveKind::MAX_LEVEL {
                pool.push(Choice::Passive(kind));
            }
        }
        if pool.is_empty() {
            pool.push(Choice::Gold(50));
        }

        self.rng.shuffle(&mut pool);
        pool.truncate(3);
        pool
    }

    fn apply_choice(&mut self, choice: Choice, meta: &MetaProgress) {
        let previous_fusions = self.active_fusions();
        let previous_gear_set = self.active_gear_set_name();
        match choice {
            Choice::Weapon(kind) => {
                if let Some(weapon) = self.weapon_mut(kind) {
                    weapon.level = (weapon.level + 1).min(WeaponKind::MAX_LEVEL);
                } else {
                    self.weapons.push(Weapon::new(kind));
                }
            }
            Choice::Evolve(kind) | Choice::EvolveAlt(kind) => {
                let alternate = matches!(choice, Choice::EvolveAlt(_));
                if let Some(weapon) = self.weapon_mut(kind) {
                    weapon.evolved = true;
                    weapon.evolved_alt = alternate;
                    weapon.level = WeaponKind::MAX_LEVEL;
                }
                self.events.push(GameEvent::Evolve);
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -36.0),
                    format!(
                        "{}!",
                        if alternate {
                            kind.alternate_evolved_name()
                        } else {
                            kind.evolved_name()
                        }
                    ),
                    COLOR_CRIT,
                    1.4,
                    25.0,
                );
            }
            Choice::Passive(kind) => self.add_passive(kind),
            Choice::Gear(kind, tier) => {
                if self.gear.len() < GearKind::MAX_SLOTS && !self.gear.contains(&kind) {
                    self.gear.push(kind);
                    self.gear_quality.push(tier.min(3));
                }
            }
            Choice::Relic(kind) => {
                if self.relics.len() < RelicKind::MAX_SLOTS && !self.relics.contains(&kind) {
                    self.relics.push(kind);
                }
            }
            Choice::Gold(amount) => self.earned_gold += amount as u64,
        }
        for fusion in self
            .active_fusions()
            .into_iter()
            .filter(|fusion| !previous_fusions.contains(fusion))
        {
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -72.0),
                format!("СЛИЯНИЕ: {}", fusion.name()),
                COLOR_CRIT,
                2.0,
                14.0,
            );
            self.camera.shake.add(0.35);
        }
        if previous_gear_set.is_none() {
            if let Some(name) = self.active_gear_set_name() {
                self.float_texts.spawn(
                    self.player.pos + Vec2::new(0.0, -92.0),
                    format!("КОМПЛЕКТ: {}", name),
                    Rgba::rgb(255, 205, 90),
                    2.0,
                    12.0,
                );
            }
        }
        self.recompute_stats(meta);
    }

    // ---------------------------------------------------------- director

    fn update_director(&mut self, dt: f32) {
        self.wave_timer -= dt;
        let can_advance = self.wave < WAVES_TO_WIN || self.endless;
        // A shop is a real intermission: never open it while a boss is still alive.
        if self.state == State::Playing
            && self.wave_timer <= 0.0
            && can_advance
            && self.boss.is_none()
            && self.enemies.is_empty()
        {
            self.bullets.clear();
            self.enemy_bullets.clear();
            self.hazards.clear();
            self.mines.clear();
            self.shop = Some(IntermissionShop::new(
                self.wave,
                self.stats.luck,
                self.stats.shop_discount,
                &mut self.rng,
            ));
            self.state = State::Shop;
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -70.0),
                "ВОЛНА ЗАВЕРШЕНА: МАГАЗИН",
                COLOR_CRIT,
                1.8,
                10.0,
            );
            return;
        }
        if self.wave_timer > 0.0 {
            let biome = crate::biomes::for_wave(self.wave);
            let event = crate::arena_events::for_wave(self.wave, biome.kind);
            self.biome_hazard_timer -= dt;
            if self.biome_hazard_timer <= 0.0 && self.hazards.len() < 8 {
                let (interval, count, radius, damage, warning) = biome.hazard_profile();
                self.biome_hazard_timer = interval;
                for index in 0..count {
                    let angle = self.rng.range_f32(0.0, std::f32::consts::TAU)
                        + index as f32 * std::f32::consts::TAU / count as f32;
                    let distance = self.rng.range_f32(110.0, 300.0);
                    let pos = arena_rect()
                        .clamp_point(self.player.pos + Vec2::from_angle(angle) * distance, radius);
                    self.hazards.push(Hazard {
                        pos,
                        radius,
                        warn: warning,
                        damage: damage * self.difficulty.damage_mult(),
                    });
                }
            }
            self.elite_timer -= dt;
            if self.elite_timer <= 0.0 {
                self.elite_timer = ELITE_INTERVAL * event.elite_interval;
                if self.elapsed > 20.0 {
                    self.spawn_elite();
                }
            }
        }
    }

    fn spawn_position(&mut self) -> Vec2 {
        let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
        let distance = self.rng.range_f32(540.0, 880.0);
        arena_rect().clamp_point(self.player.pos + Vec2::from_angle(angle) * distance, 30.0)
    }

    fn spawn_wave(&mut self) {
        if self.enemies.len() > 300 {
            return;
        }
        let wave = self.wave.max(1);
        let biome = crate::biomes::for_wave(wave);
        let (biome_hp, biome_speed, biome_damage) = biome.enemy_scaling();
        let event = crate::arena_events::for_wave(wave, biome.kind);
        let (base_tank_chance, base_runner_chance) = biome.enemy_mix();
        let tank_chance = (base_tank_chance + event.tank_delta).clamp(0.03, 0.65);
        let runner_chance =
            (base_runner_chance + event.runner_delta).clamp(0.03, (1.0 - tank_chance).max(0.03));
        let mutator_hp = match self.mutator {
            RunMutator::GoldRush => 1.20,
            RunMutator::Titanic => 1.15,
            RunMutator::GoldenFrenzy => 1.25,
            RunMutator::LuckyStrike => 1.15,
            RunMutator::ApexChallenge => 1.30,
            RunMutator::SolarisTrialM1 => 1.15,
            RunMutator::FrostTrialM5 => 1.15,
            RunMutator::AstralTrialM9 => 1.15,
            RunMutator::RunicTrialM13 => 1.15,
            RunMutator::LunarTrialM17 => 1.15,
            RunMutator::SolarisTrialM21 => 1.15,
            RunMutator::FrostTrialM25 => 1.15,
            RunMutator::AstralTrialM29 => 1.15,
            RunMutator::RunicTrialM33 => 1.15,
            RunMutator::LunarTrialM37 => 1.15,
            _ => 1.0,
        };
        let mutator_speed = if matches!(
            self.mutator,
            RunMutator::Turbo
                | RunMutator::ChronoShift
                | RunMutator::GoldenFrenzy
                | RunMutator::ApexChallenge
                | RunMutator::ChronoTrialM3
                | RunMutator::VerdantTrialM7
                | RunMutator::AbyssalTrialM11
                | RunMutator::ApexTrialM15
                | RunMutator::TitanTrialM19
                | RunMutator::ChronoTrialM23
                | RunMutator::VerdantTrialM27
                | RunMutator::AbyssalTrialM31
                | RunMutator::ApexTrialM35
                | RunMutator::TitanTrialM39
        ) {
            1.15
        } else if self.mutator == RunMutator::HyperSpeed {
            1.20
        } else {
            1.0
        };
        let curse_hp = (1.0 + self.curse_stacks as f32 * 0.12) * mutator_hp;
        let curse_speed = (1.0 + self.curse_stacks as f32 * 0.05) * mutator_speed;
        let curse_count = 1.0 + self.curse_stacks as f32 * 0.15;
        let base_count = 4_u32.saturating_add(wave.saturating_mul(2));
        let mutator_count = match self.mutator {
            RunMutator::Swarm => 1.25,
            RunMutator::Overdrive => 1.20,
            RunMutator::CollectorRun => 1.15,
            _ => 1.0,
        };
        let count = (base_count as f32 * event.count * curse_count * mutator_count)
            .round()
            .clamp(4.0, 52.0) as usize;
        let hp_scale = wave_hp_scale(wave, self.difficulty) * biome_hp * event.hp * curse_hp;
        let speed_scale = (1.0 + (wave.saturating_sub(1)) as f32 * 0.02)
            * self.difficulty.speed_mult()
            * biome_speed
            * event.speed
            * curse_speed;
        let damage_scale = wave_damage_scale(wave, self.difficulty) * biome_damage * event.damage;
        // A hidden cache may appear when entering a new realm (waves 5, 9, 13...).
        // Its position and appearance are driven by the run seed.
        if wave > 1 && (wave - 1).is_multiple_of(4) && self.rng.next_f32() < 0.35 {
            let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
            let cache_pos =
                arena_rect().clamp_point(self.player.pos + Vec2::from_angle(angle) * 190.0, 18.0);
            self.pickups.push(Pickup {
                pos: cache_pos,
                kind: PickupKind::Chest,
                collected: false,
            });
            self.float_texts.spawn(
                cache_pos + Vec2::new(0.0, -30.0),
                "ТАЙНЫЙ СХРОН",
                COLOR_COIN,
                1.8,
                12.0,
            );
        }
        self.biome_hazard_timer = biome.hazard_profile().0 * 0.65;
        if wave > 1 && (wave - 1).is_multiple_of(4) {
            self.secret_room = SecretRoom::for_biome(biome.kind);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -122.0),
                format!(
                    "ОТКРЫТА {}: {}",
                    self.secret_room.name, self.secret_room.objective
                ),
                biome.accent,
                2.4,
                13.0,
            );
            self.realm_trial = RealmTrial::for_biome(biome.kind);
            self.float_texts.spawn(
                self.player.pos + Vec2::new(0.0, -92.0),
                format!("НОВОЕ ИСПЫТАНИЕ: {}", self.realm_trial.name),
                biome.accent,
                2.0,
                13.0,
            );
        }
        for _ in 0..count {
            let pos = self.spawn_position();
            let roll = self.rng.next_f32();
            let biome_special = match biome.kind {
                crate::biomes::BiomeKind::AshenFoundry => EnemyKind::EmberHound,
                crate::biomes::BiomeKind::VerdantRift => EnemyKind::BriarGuard,
                crate::biomes::BiomeKind::FrozenSanctum => EnemyKind::FrostWisp,
                crate::biomes::BiomeKind::VoidCore => EnemyKind::RiftStalker,
                crate::biomes::BiomeKind::SunkenArchive => EnemyKind::ArchiveSentinel,
                crate::biomes::BiomeKind::CrimsonCitadel => EnemyKind::CrimsonDuelist,
                crate::biomes::BiomeKind::CrystalAbyss => EnemyKind::FrostWisp,
                crate::biomes::BiomeKind::StormSpire => EnemyKind::RiftStalker,
                _ => match (wave as usize / 4) % 6 {
                    0 => EnemyKind::EmberHound,
                    1 => EnemyKind::BriarGuard,
                    2 => EnemyKind::FrostWisp,
                    3 => EnemyKind::RiftStalker,
                    4 => EnemyKind::ArchiveSentinel,
                    _ => EnemyKind::CrimsonDuelist,
                },
            };
            let special_chance = if wave >= 3 { 0.14 } else { 0.0 };
            let tank_chance_end = special_chance + if wave >= 4 { tank_chance } else { 0.0 };
            let runner_chance_end = tank_chance_end + if wave >= 2 { runner_chance } else { 0.0 };
            let kind = if roll < special_chance {
                biome_special
            } else if wave >= 4 && roll < tank_chance_end {
                EnemyKind::Tank
            } else if wave >= 2 && roll < runner_chance_end {
                EnemyKind::Runner
            } else {
                EnemyKind::Chaser
            };
            self.enemies
                .insert(Enemy::new(kind, pos, hp_scale, speed_scale, damage_scale));
        }
    }

    fn spawn_elite(&mut self) {
        let pos = self.spawn_position();
        let wave_scale = (1.0 + self.wave as f32 * 0.2) * self.difficulty.hp_mult();
        let mut elite = Enemy::new(
            EnemyKind::Elite,
            pos,
            wave_scale,
            self.difficulty.speed_mult(),
            (1.0 + self.wave as f32 * 0.04) * self.difficulty.damage_mult(),
        );
        let biome_kind = crate::biomes::for_wave(self.wave.max(1)).kind;
        let roll = self.rng.next_u64() % 61;
        let affix = if biome_kind == crate::biomes::BiomeKind::CrystalAbyss && roll < 2 {
            EliteAffix::Crystalline
        } else if biome_kind == crate::biomes::BiomeKind::StormSpire && roll < 2 {
            EliteAffix::Tempest
        } else {
            match roll {
                0 => EliteAffix::Swift,
                1 => EliteAffix::Bulwark,
                2 => EliteAffix::Ravager,
                3 => EliteAffix::Crystalline,
                4 => EliteAffix::Tempest,
                5 => EliteAffix::Vampiric,
                6 => EliteAffix::Volatile,
                7 => EliteAffix::Arcane,
                8 => EliteAffix::Juggernaut,
                9 => EliteAffix::Phantom,
                10 => EliteAffix::Molten,
                11 => EliteAffix::Frostbound,
                12 => EliteAffix::Stormborn,
                13 => EliteAffix::Voidtouched,
                14 => EliteAffix::Colossal,
                15 => EliteAffix::Solar,
                16 => EliteAffix::Abyssal,
                17 => EliteAffix::Runic,
                18 => EliteAffix::Venomous,
                19 => EliteAffix::Temporal,
                20 => EliteAffix::Astral,
                21 => EliteAffix::SolarisAffix1,
                22 => EliteAffix::VoidbornAffix2,
                23 => EliteAffix::ChronoAffix3,
                24 => EliteAffix::StormAffix4,
                25 => EliteAffix::FrostAffix5,
                26 => EliteAffix::EmberAffix6,
                27 => EliteAffix::VerdantAffix7,
                28 => EliteAffix::ObsidianAffix8,
                29 => EliteAffix::AstralAffix9,
                30 => EliteAffix::AetherAffix10,
                31 => EliteAffix::AbyssalAffix11,
                32 => EliteAffix::RadiantAffix12,
                33 => EliteAffix::RunicAffix13,
                34 => EliteAffix::PrimalAffix14,
                35 => EliteAffix::ApexAffix15,
                36 => EliteAffix::CrimsonAffix16,
                37 => EliteAffix::LunarAffix17,
                38 => EliteAffix::SpectralAffix18,
                39 => EliteAffix::TitanAffix19,
                40 => EliteAffix::NexusAffix20,
                41 => EliteAffix::SolarisAffix21,
                42 => EliteAffix::VoidbornAffix22,
                43 => EliteAffix::ChronoAffix23,
                44 => EliteAffix::StormAffix24,
                45 => EliteAffix::FrostAffix25,
                46 => EliteAffix::EmberAffix26,
                47 => EliteAffix::VerdantAffix27,
                48 => EliteAffix::ObsidianAffix28,
                49 => EliteAffix::AstralAffix29,
                50 => EliteAffix::AetherAffix30,
                51 => EliteAffix::AbyssalAffix31,
                52 => EliteAffix::RadiantAffix32,
                53 => EliteAffix::RunicAffix33,
                54 => EliteAffix::PrimalAffix34,
                55 => EliteAffix::ApexAffix35,
                56 => EliteAffix::CrimsonAffix36,
                57 => EliteAffix::LunarAffix37,
                58 => EliteAffix::SpectralAffix38,
                59 => EliteAffix::TitanAffix39,
                _ => EliteAffix::NexusAffix40,
            }
        };
        elite.affix = Some(affix);
        match affix {
            EliteAffix::Swift => elite.speed *= 1.30,
            EliteAffix::Bulwark => {
                elite.hp *= 1.35;
                elite.max_hp *= 1.35;
            }
            EliteAffix::Ravager => elite.damage *= 1.25,
            EliteAffix::Crystalline => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
            }
            EliteAffix::Tempest => {
                elite.speed *= 1.22;
                elite.damage *= 1.15;
            }
            EliteAffix::Vampiric => {
                elite.hp *= 1.15;
                elite.max_hp *= 1.15;
                elite.damage *= 1.15;
            }
            EliteAffix::Volatile => {
                elite.speed *= 1.18;
                elite.damage *= 1.10;
            }
            EliteAffix::Arcane => {
                elite.hp *= 1.20;
                elite.max_hp *= 1.20;
                elite.speed *= 1.15;
            }
            EliteAffix::Juggernaut => {
                elite.hp *= 1.45;
                elite.max_hp *= 1.45;
                elite.damage *= 1.15;
            }
            EliteAffix::Phantom => elite.speed *= 1.28,
            EliteAffix::Molten => elite.damage *= 1.28,
            EliteAffix::Frostbound => {
                elite.hp *= 1.30;
                elite.max_hp *= 1.30;
            }
            EliteAffix::Stormborn => {
                elite.speed *= 1.20;
                elite.damage *= 1.12;
            }
            EliteAffix::Voidtouched => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.18;
            }
            EliteAffix::Colossal => {
                elite.hp *= 1.55;
                elite.max_hp *= 1.55;
                elite.damage *= 1.20;
            }
            EliteAffix::Solar => {
                elite.damage *= 1.30;
            }
            EliteAffix::Abyssal => {
                elite.hp *= 1.40;
                elite.max_hp *= 1.40;
                elite.damage *= 1.20;
            }
            EliteAffix::Runic => {
                elite.hp *= 1.35;
                elite.max_hp *= 1.35;
            }
            EliteAffix::Venomous => {
                elite.speed *= 1.20;
                elite.damage *= 1.20;
            }
            EliteAffix::Temporal => {
                elite.speed *= 1.32;
            }
            EliteAffix::Astral => {
                elite.hp *= 1.30;
                elite.max_hp *= 1.30;
                elite.speed *= 1.18;
                elite.damage *= 1.18;
            }
            EliteAffix::SolarisAffix1 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::VoidbornAffix2 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::ChronoAffix3 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::StormAffix4 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::FrostAffix5 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::EmberAffix6 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::VerdantAffix7 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::ObsidianAffix8 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::AstralAffix9 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::AetherAffix10 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::AbyssalAffix11 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::RadiantAffix12 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::RunicAffix13 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::PrimalAffix14 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::ApexAffix15 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::CrimsonAffix16 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::LunarAffix17 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::SpectralAffix18 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::TitanAffix19 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::NexusAffix20 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::SolarisAffix21 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::VoidbornAffix22 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::ChronoAffix23 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::StormAffix24 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::FrostAffix25 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::EmberAffix26 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::VerdantAffix27 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::ObsidianAffix28 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::AstralAffix29 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::AetherAffix30 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::AbyssalAffix31 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::RadiantAffix32 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::RunicAffix33 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::PrimalAffix34 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::ApexAffix35 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::CrimsonAffix36 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::LunarAffix37 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::SpectralAffix38 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::TitanAffix39 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
            EliteAffix::NexusAffix40 => {
                elite.hp *= 1.25;
                elite.max_hp *= 1.25;
                elite.damage *= 1.15;
            }
        }
        self.enemies.insert(elite);
        self.float_texts.spawn(
            pos + Vec2::new(0.0, -40.0),
            format!("ЭЛИТА: {}", affix.name()),
            Rgba::rgb(249, 115, 22),
            1.6,
            12.0,
        );
    }

    fn spawn_boss(&mut self) {
        let pos = self.spawn_position();
        let wave_scale = boss_hp_scale(self.wave, self.difficulty);
        let archetype = if matches!(self.wave, 24 | 30) {
            BossArchetype::for_wave(self.wave)
        } else {
            BossArchetype::for_biome(crate::biomes::for_wave(self.wave).kind)
        };
        let profile = archetype.profile();
        let mut boss = Enemy::new(
            EnemyKind::Boss,
            pos,
            wave_scale * profile.hp,
            self.difficulty.speed_mult() * profile.speed,
            (1.0 + self.wave as f32 * 0.03) * self.difficulty.damage_mult() * profile.damage,
        );
        boss.boss_archetype = Some(archetype);
        boss.volley_timer = match archetype {
            BossArchetype::Artillerist
            | BossArchetype::Stormcaller
            | BossArchetype::Harbinger
            | BossArchetype::EclipseMonarch
            | BossArchetype::AbyssalTwin
            | BossArchetype::CrystalWeaver
            | BossArchetype::TempestArchon
            | BossArchetype::AstralWeaver
            | BossArchetype::SolarSeraph
            | BossArchetype::AetherArchmage
            | BossArchetype::FrostMonarch => 2.4,
            _ => 4.0,
        };
        boss.summon_timer = match archetype {
            BossArchetype::Broodmother
            | BossArchetype::Devourer
            | BossArchetype::Harbinger
            | BossArchetype::AbyssalTwin
            | BossArchetype::CrystalWeaver
            | BossArchetype::ObsidianTitan
            | BossArchetype::AbyssalLeviathan
            | BossArchetype::MarshHydra
            | BossArchetype::VenomQueen
            | BossArchetype::NexusOverlord => 3.2,
            _ => 5.0,
        };
        boss.hazard_timer = match archetype {
            BossArchetype::Warden | BossArchetype::Devourer => 2.5,
            BossArchetype::Harbinger => 1.8,
            BossArchetype::Stormcaller
            | BossArchetype::EclipseMonarch
            | BossArchetype::TempestArchon
            | BossArchetype::AstralWeaver
            | BossArchetype::SolarSeraph
            | BossArchetype::StarlightWisp
            | BossArchetype::ThunderDrake => 2.1,
            _ => 3.0,
        };
        let entity = self.enemies.insert(boss);
        self.boss = Some(entity);
        self.events.push(GameEvent::BossSpawn);
        if self.wave == WAVES_TO_WIN {
            self.final_boss = true;
        }
        self.camera.shake.add(0.6);
        self.flash = 0.4;
        self.float_texts.spawn(
            pos + Vec2::new(0.0, -70.0),
            profile.name,
            Rgba::rgb(248, 113, 113),
            2.2,
            8.0,
        );
    }

    // ------------------------------------------------------------- helpers

    pub fn active_synergies(&self) -> Vec<crate::synergy::BuildSynergy> {
        crate::synergy::active(&self.weapons, &self.passives)
    }

    pub fn active_relic_resonances(&self) -> Vec<crate::synergy::RelicResonance> {
        crate::synergy::active_relic_resonances(&self.relics)
    }

    pub fn hp_fraction(&self) -> f32 {
        if self.player.max_hp <= 0.0 {
            0.0
        } else {
            clamp(self.player.hp / self.player.max_hp, 0.0, 1.0)
        }
    }

    pub fn xp_fraction(&self) -> f32 {
        if self.xp_next <= 0.0 {
            0.0
        } else {
            clamp(self.xp / self.xp_next, 0.0, 1.0)
        }
    }

    pub fn boss_hp_fraction(&self) -> Option<f32> {
        let entity = self.boss?;
        let enemy = self.enemies.get(entity)?;
        Some(clamp(enemy.hp / enemy.max_hp, 0.0, 1.0))
    }

    pub fn time_left(&self) -> f32 {
        let total = WAVES_TO_WIN as f32 * WAVE_INTERVAL;
        (total - self.elapsed).max(0.0)
    }

    pub fn gold_earned(&self) -> u64 {
        self.earned_gold
    }

    /// Есть ли хотя бы одно эволюционировавшее оружие (для достижений).
    pub fn active_fusions(&self) -> Vec<crate::fusion::FusionKind> {
        crate::fusion::active_fusions(&self.weapons)
    }

    pub fn active_gear_set_name(&self) -> Option<&'static str> {
        let mut stats = self.stats.clone();
        crate::gear::apply_gear_set(&self.gear, &mut stats)
    }

    pub fn has_evolved_weapon(&self) -> bool {
        self.weapons.iter().any(|weapon| weapon.evolved)
    }

    /// После победы можно продолжить бесконечно: волны идут дальше, боссы
    /// возвращаются каждые три волны.
    pub fn continue_endless(&mut self) {
        if self.state != State::Victory {
            return;
        }
        self.endless = true;
        self.final_boss = false;
        self.state = State::Playing;
        self.wave_timer = WAVE_INTERVAL;
        self.camera.shake.add(0.5);
        self.float_texts.spawn(
            self.player.pos + Vec2::new(0.0, -48.0),
            "БЕСКОНЕЧНЫЙ РЕЖИМ",
            COLOR_CRIT,
            2.0,
            10.0,
        );
    }

    /// Gold from one source, including greed and the difficulty bonus.
    fn gold_gain(&self, base: f32) -> u64 {
        let curse_gold = 1.0 + self.curse_stacks as f32 * 0.20;
        let mutator_gold = match self.mutator {
            RunMutator::GoldRush => 1.50,
            RunMutator::GoldenFrenzy => 1.80,
            RunMutator::StormTrialM4 => 1.30,
            RunMutator::ObsidianTrialM8 => 1.30,
            RunMutator::RadiantTrialM12 => 1.30,
            RunMutator::CrimsonTrialM16 => 1.30,
            RunMutator::NexusTrialM20 => 1.30,
            RunMutator::StormTrialM24 => 1.30,
            RunMutator::ObsidianTrialM28 => 1.30,
            RunMutator::RadiantTrialM32 => 1.30,
            RunMutator::CrimsonTrialM36 => 1.30,
            RunMutator::NexusTrialM40 => 1.30,
            _ => 1.0,
        };
        (base * self.stats.greed * self.difficulty.gold_mult() * curse_gold * mutator_gold).round()
            as u64
    }

    /// Actual world-space radius used by both orbit damage and rendering.
    /// Includes alternate evolution and the Solar Bastion fusion bonus.
    pub fn orbit_radius(&self) -> Option<f32> {
        let weapon = self.weapon(WeaponKind::Orbit)?;
        let solar_bastion = crate::fusion::active_fusions(&self.weapons)
            .contains(&crate::fusion::FusionKind::SolarBastion);
        Some(
            (70.0
                + if weapon.evolved_alt { 24.0 } else { 0.0 }
                + if solar_bastion { 20.0 } else { 0.0 })
                * self.stats.area,
        )
    }

    /// World positions of the orbiting orbs, for the renderer.
    pub fn orbit_positions(&self) -> Vec<Vec2> {
        let Some(weapon) = self.weapon(WeaponKind::Orbit) else {
            return Vec::new();
        };
        let solar_bastion = crate::fusion::active_fusions(&self.weapons)
            .contains(&crate::fusion::FusionKind::SolarBastion);
        let count = orbit_count(weapon.level, weapon.evolved)
            + if weapon.evolved_alt { 2 } else { 0 }
            + if solar_bastion { 1 } else { 0 };
        let radius = self.orbit_radius().unwrap_or(70.0 * self.stats.area);
        (0..count)
            .map(|index| {
                let angle = self.orbit_angle + index as f32 * std::f32::consts::TAU / count as f32;
                self.player.pos + Vec2::from_angle(angle) * radius
            })
            .collect()
    }

    /// Radius of the aura pulse, when the Aura weapon is owned.
    pub fn aura_visual_radius(&self) -> Option<f32> {
        let weapon = self.weapon(WeaponKind::Aura)?;
        Some(aura_radius(weapon.level, weapon.evolved) * self.stats.area)
    }
}

#[cfg(test)]
mod orbit_radius_tests {
    use super::*;

    fn game_with_orbit(level: u32, evolved: bool, evolved_alt: bool) -> Game {
        let mut game = Game::new(CharacterKind::Oracle, &MetaProgress::default(), 901);
        let weapon = game.weapon_mut(WeaponKind::Orbit).unwrap();
        weapon.level = level;
        weapon.evolved = evolved;
        weapon.evolved_alt = evolved_alt;
        game
    }

    #[test]
    fn orbit_visual_radius_matches_shared_radius_at_levels_and_evolutions() {
        for level in [1, 4, 8] {
            for (evolved, evolved_alt, expected) in [
                (false, false, 70.0),
                (true, false, 70.0),
                (true, true, 94.0),
            ] {
                let game = game_with_orbit(level, evolved, evolved_alt);
                let radius = game.orbit_radius().expect("Oracle starts with Orbit");
                assert!((radius - expected * game.stats.area).abs() < 1e-4);
                let positions = game.orbit_positions();
                assert!(!positions.is_empty());
                for position in positions {
                    assert!((position.dist(game.player.pos) - radius).abs() < 1e-3);
                }
            }
        }
    }

    #[test]
    fn solar_bastion_extends_orbit_radius_and_adds_an_orb() {
        let mut game = game_with_orbit(4, true, false);
        let mut aura = Weapon::new(WeaponKind::Aura);
        aura.evolved = true;
        game.weapons.push(aura);

        let expected = 90.0 * game.stats.area;
        let radius = game.orbit_radius().expect("Orbit is owned");
        assert!((radius - expected).abs() < 1e-4);

        let positions = game.orbit_positions();
        assert_eq!(positions.len(), orbit_count(4, true) as usize + 1);
        for position in positions {
            assert!((position.dist(game.player.pos) - radius).abs() < 1e-3);
        }
    }
}

struct Hit {
    entity: Entity,
    damage: f32,
    pos: Vec2,
    crit: bool,
    shake: bool,
    source: Option<WeaponKind>,
}

fn evolved_speed(evolved: bool, evolved_value: f32, base: f32) -> f32 {
    if evolved {
        evolved_value
    } else {
        base
    }
}

/// Балансные множители волн. Плавнее растёт HP и медленнее растёт урон,
/// чтобы кривая сложности не создавала резкий скачок на волнах 6–8.
fn wave_hp_scale(wave: u32, difficulty: Difficulty) -> f32 {
    // Плавнее растёт здоровье обычных врагов: ранний DPS-чек не должен
    // превращаться в стену на 6–8 волнах, но поздние волны остаются плотными.
    (1.0 + wave.saturating_sub(1) as f32 * 0.095) * difficulty.hp_mult()
}

fn wave_damage_scale(wave: u32, difficulty: Difficulty) -> f32 {
    // Урон растёт медленнее HP, чтобы ошибка позиционирования была наказуема,
    // но не стирала героя за один контакт после нескольких минут игры.
    (1.0 + wave as f32 * 0.025) * difficulty.damage_mult()
}

fn boss_hp_scale(wave: u32, difficulty: Difficulty) -> f32 {
    // Босс должен быть проверкой билда, а не затяжным DPS-губителем.
    (1.0 + wave as f32 * 0.17) * difficulty.hp_mult()
}

fn orbit_count(level: u32, evolved: bool) -> u32 {
    (1 + level / 3 + if evolved { 2 } else { 0 }).max(1)
}

fn aura_radius(level: u32, evolved: bool) -> f32 {
    (70.0 + level as f32 * 8.0 + if evolved { 60.0 } else { 0.0 }).max(60.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle_input() -> InputState {
        InputState {
            move_dir: Vec2::ZERO,
            aim: Vec2::new(0.0, 9999.0),
            choose_upgrade: None,
            reroll: false,
            skip: false,
            restart: false,
            toggle_pause: false,
            ability: false,
            shoot: false,
        }
    }

    fn new_game(character: CharacterKind, seed: u64) -> Game {
        Game::new(character, &MetaProgress::default(), seed)
    }

    #[test]
    fn secret_room_completion_awards_gold_and_a_chest_once() {
        let mut game = new_game(CharacterKind::Ranger, 700);
        game.secret_room = SecretRoom {
            target: 1,
            active: true,
            ..SecretRoom::for_biome(crate::biomes::BiomeKind::AshenFoundry)
        };
        let gold_before = game.earned_gold;
        let chest_before = game
            .pickups
            .iter()
            .filter(|pickup| pickup.kind == PickupKind::Chest)
            .count();
        let enemy = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(100.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.kill_enemy(enemy, Vec2::ZERO, EnemyKind::Chaser);
        assert!(game.secret_room.completed);
        assert_eq!(game.earned_gold, gold_before + game.secret_room.reward);
        assert_eq!(
            game.pickups
                .iter()
                .filter(|pickup| pickup.kind == PickupKind::Chest)
                .count(),
            chest_before + 1
        );
    }

    #[test]
    fn secret_boss_victory_sets_the_correct_permanent_trophy_bit() {
        let mut game = new_game(CharacterKind::Ranger, 701);
        game.wave = 24;
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.kill_enemy(boss, Vec2::ZERO, EnemyKind::Boss);
        assert_eq!(game.secret_boss_mask, 1);
    }

    #[test]
    fn hero_signature_boss_rewards_are_applied() {
        let mut ranger = new_game(CharacterKind::Ranger, 701);
        ranger.player.hp -= 40.0;
        let ranger_entity = ranger.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            100.0,
            1.0,
            1.0,
        ));
        let ranger_hp = ranger.player.hp;
        ranger.kill_enemy(ranger_entity, Vec2::ZERO, EnemyKind::Boss);
        assert!(ranger.player.hp > ranger_hp);

        let mut juggernaut = new_game(CharacterKind::Juggernaut, 702);
        let armor = juggernaut.stats.armor;
        let boss = juggernaut.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            100.0,
            1.0,
            1.0,
        ));
        juggernaut.kill_enemy(boss, Vec2::ZERO, EnemyKind::Boss);
        assert!(juggernaut.stats.armor >= armor + 1.49);
        let rewarded_armor = juggernaut.stats.armor;
        juggernaut.recompute_stats(&MetaProgress::default());
        assert!(juggernaut.stats.armor >= rewarded_armor - 0.001);

        let mut arcanist = new_game(CharacterKind::Arcanist, 703);
        let gold = arcanist.earned_gold;
        let boss = arcanist.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            100.0,
            1.0,
            1.0,
        ));
        arcanist.kill_enemy(boss, Vec2::ZERO, EnemyKind::Boss);
        assert!(arcanist.earned_gold >= gold + 25);
    }

    #[test]
    fn new_game_starts_with_character_weapon_and_wave() {
        let game = new_game(CharacterKind::Oracle, 1);
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.wave, 1);
        assert!(game.has_weapon(WeaponKind::Orbit));
        assert_eq!(game.weapons.len(), 1);
        assert!(game.enemies.len() >= 6);
        assert_eq!(game.player.hp, game.stats.max_hp);
    }

    #[test]
    fn meta_upgrades_apply_to_run() {
        use crate::meta::{MetaProgress, MetaUpgrade};
        let mut meta = MetaProgress::default();
        meta.levels[MetaUpgrade::Might.index()] = 3;
        let game = Game::new(CharacterKind::Ranger, &meta, 2);
        assert!(game.stats.might > 1.14, "3 levels of Might = +15%");
    }

    #[test]
    fn enemies_chase_the_player() {
        let mut game = new_game(CharacterKind::Ranger, 3);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(500.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let before = game.enemies.get(entity).unwrap().pos.dist(Vec2::ZERO);
        for _ in 0..60 {
            game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        }
        let after = game.enemies.get(entity).unwrap().pos.dist(Vec2::ZERO);
        assert!(after < before, "enemy should approach: {before} -> {after}");
    }

    #[test]
    fn bullet_kills_enemy_and_drops_gem() {
        let mut game = new_game(CharacterKind::Ranger, 4);
        game.enemies.clear();
        let pos = Vec2::new(60.0, 0.0);
        game.enemies
            .insert(Enemy::new(EnemyKind::Chaser, pos, 1.0, 1.0, 1.0));
        game.rebuild_spatial();
        game.bullets.push(Bullet {
            pos,
            vel: Vec2::ZERO,
            damage: 40.0,
            life: 1.0,
            pierce: 0,
            radius: 4.0,
            color: COLOR_BULLET,
            hit: Vec::new(),
            dead: false,
            boomerang: false,
            source: Some(WeaponKind::Pistol),
        });
        game.update_bullets(1.0 / 60.0, &MetaProgress::default());
        assert_eq!(game.kills, 1);
        assert!(game.enemies.is_empty());
        assert!(game
            .pickups
            .iter()
            .any(|pickup| matches!(pickup.kind, PickupKind::Gem { .. })));
    }

    #[test]
    fn xp_triggers_level_up_with_three_distinct_choices() {
        let mut game = new_game(CharacterKind::Ranger, 5);
        game.enemies.clear();
        game.xp = game.xp_next - 1.0;
        game.pickups.push(Pickup {
            pos: game.player.pos,
            kind: PickupKind::Gem { value: 10.0 },
            collected: false,
        });
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        match &game.state {
            State::LevelUp(choices) => {
                assert_eq!(choices.len(), 3);
                assert_ne!(choices[0], choices[1]);
                assert_ne!(choices[1], choices[2]);
            }
            other => panic!("expected level up, got {other:?}"),
        }
    }

    #[test]
    fn choosing_weapon_upgrade_levels_it() {
        let mut game = new_game(CharacterKind::Ranger, 6);
        game.state = State::LevelUp(vec![Choice::Weapon(WeaponKind::Pistol)]);
        let input = InputState {
            choose_upgrade: Some(0),
            ..idle_input()
        };
        game.update(1.0 / 60.0, &input, &MetaProgress::default());
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.weapon(WeaponKind::Pistol).unwrap().level, 2);
    }

    #[test]
    fn new_weapon_choice_uses_free_slot() {
        let mut game = new_game(CharacterKind::Ranger, 7);
        game.state = State::LevelUp(vec![Choice::Weapon(WeaponKind::Knife)]);
        let input = InputState {
            choose_upgrade: Some(0),
            ..idle_input()
        };
        game.update(1.0 / 60.0, &input, &MetaProgress::default());
        assert!(game.has_weapon(WeaponKind::Knife));
        assert_eq!(game.weapons.len(), 2);
    }

    #[test]
    fn passive_choice_changes_stats() {
        let mut game = new_game(CharacterKind::Ranger, 8);
        let before = game.stats.might;
        game.state = State::LevelUp(vec![Choice::Passive(PassiveKind::Might)]);
        let input = InputState {
            choose_upgrade: Some(0),
            ..idle_input()
        };
        game.update(1.0 / 60.0, &input, &MetaProgress::default());
        assert!(game.stats.might > before);
        assert_eq!(game.passive_level(PassiveKind::Might), 1);
    }

    #[test]
    fn evolution_needs_max_weapon_and_passive() {
        let mut game = new_game(CharacterKind::Ranger, 9);
        assert!(!game.evolution_ready(WeaponKind::Pistol));
        game.weapon_mut(WeaponKind::Pistol).unwrap().level = WeaponKind::MAX_LEVEL;
        assert!(!game.evolution_ready(WeaponKind::Pistol), "passive missing");
        game.add_passive(PassiveKind::Cooldown);
        assert!(!game.evolution_ready(WeaponKind::Pistol), "passive too low");
        game.add_passive(PassiveKind::Cooldown);
        game.add_passive(PassiveKind::Cooldown);
        assert!(game.evolution_ready(WeaponKind::Pistol));
    }

    #[test]
    fn evolving_changes_weapon_and_boosts_damage() {
        let mut game = new_game(CharacterKind::Ranger, 10);
        game.weapon_mut(WeaponKind::Pistol).unwrap().level = WeaponKind::MAX_LEVEL;
        for _ in 0..3 {
            game.add_passive(PassiveKind::Cooldown);
        }
        let before = game.weapon(WeaponKind::Pistol).unwrap().damage();
        game.apply_choice(Choice::Evolve(WeaponKind::Pistol), &MetaProgress::default());
        let weapon = game.weapon(WeaponKind::Pistol).unwrap();
        assert!(weapon.evolved);
        assert_eq!(weapon.display_name(), "Рельсотрон");
        assert!(weapon.damage() > before);
    }

    #[test]
    fn alternate_evolution_is_distinct_and_persistable() {
        let mut game = new_game(CharacterKind::Ranger, 101);
        game.weapon_mut(WeaponKind::Pistol).unwrap().level = WeaponKind::MAX_LEVEL;
        for _ in 0..3 {
            game.add_passive(PassiveKind::Cooldown);
        }
        game.apply_choice(
            Choice::EvolveAlt(WeaponKind::Pistol),
            &MetaProgress::default(),
        );
        let weapon = game.weapon(WeaponKind::Pistol).unwrap();
        assert!(weapon.evolved && weapon.evolved_alt);
        assert_eq!(weapon.display_name(), "Ионный пронзатель");
    }

    #[test]
    fn gear_choice_applies_stats_and_respects_two_slots() {
        let mut game = new_game(CharacterKind::Ranger, 102);
        let before = game.stats.might;
        game.apply_choice(Choice::Gear(GearKind::WarDrum, 0), &MetaProgress::default());
        assert!(game.stats.might > before);
        assert_eq!(game.gear.len(), 1);
        assert_eq!(game.gear_quality, vec![0]);
    }

    #[test]
    fn reroll_consumes_a_charge_and_skips_give_gold() {
        let mut game = new_game(CharacterKind::Ranger, 11);
        game.state = State::LevelUp(vec![Choice::Gold(5)]);
        let rerolls = game.rerolls;
        game.update(
            1.0 / 60.0,
            &InputState {
                reroll: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.rerolls, rerolls - 1);
        assert!(matches!(game.state, State::LevelUp(_)));

        let gold = game.earned_gold;
        game.update(
            1.0 / 60.0,
            &InputState {
                skip: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.state, State::Playing);
        assert!(game.earned_gold > gold);
    }

    #[test]
    fn boss_spawns_on_third_wave_and_has_health_bar() {
        let mut game = new_game(CharacterKind::Ranger, 12);
        // В 5.4 между волнами открывается магазин: сначала чистим арену и
        // закрываем интермедию, только потом начинается следующая волна.
        game.enemies.clear();
        game.wave = 2;
        game.wave_timer = 0.001;
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        assert_eq!(game.state, State::Shop);
        game.update(
            1.0 / 60.0,
            &InputState {
                skip: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.wave, 3);
        assert!(game.boss.is_some());
        assert!(game.boss_hp_fraction().is_some());
    }

    #[test]
    fn killing_elite_drops_a_chest() {
        let mut game = new_game(CharacterKind::Ranger, 13);
        game.enemies.clear();
        let elite = game.enemies.insert(Enemy::new(
            EnemyKind::Elite,
            Vec2::new(80.0, 0.0),
            0.01,
            1.0,
            1.0,
        ));
        let position = game.enemies.get(elite).unwrap().pos;
        game.kill_enemy(elite, position, EnemyKind::Elite);
        assert!(game
            .pickups
            .iter()
            .any(|pickup| pickup.kind == PickupKind::Chest));
    }

    #[test]
    fn coin_and_medkit_pickups_apply_effects() {
        let mut game = new_game(CharacterKind::Ranger, 14);
        game.player.hp = 40.0;
        game.pickups.push(Pickup {
            pos: game.player.pos,
            kind: PickupKind::Coin { gold: 5 },
            collected: false,
        });
        game.pickups.push(Pickup {
            pos: game.player.pos,
            kind: PickupKind::Medkit { heal: 20.0 },
            collected: false,
        });
        game.update_pickups(1.0 / 60.0, &MetaProgress::default());
        assert!(game.earned_gold >= 5);
        assert!(game.player.hp > 40.0);
    }

    #[test]
    fn magnet_collects_all_gems() {
        let mut game = new_game(CharacterKind::Ranger, 15);
        game.xp = 0.0;
        for index in 0..5 {
            game.pickups.push(Pickup {
                pos: Vec2::new(index as f32 * 40.0, 0.0),
                kind: PickupKind::Gem { value: 3.0 },
                collected: false,
            });
        }
        game.apply_pickup_effect(PickupKind::Magnet, &MetaProgress::default());
        assert!(game
            .pickups
            .iter()
            .all(|pickup| !matches!(pickup.kind, PickupKind::Gem { .. })));
    }

    #[test]
    fn armor_reduces_contact_damage() {
        let mut game = new_game(CharacterKind::Juggernaut, 16);
        game.stats.armor = 10.0;
        game.enemies.clear();
        game.player.hp = 100.0;
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        game.contact_damage(1.0 / 60.0);
        assert!(game.player.hp >= 92.0, "armor should eat most of 9 damage");
    }

    #[test]
    fn final_boss_death_wins_the_run() {
        let mut game = new_game(CharacterKind::Ranger, 17);
        game.enemies.clear();
        game.wave = WAVES_TO_WIN;
        game.final_boss = true;
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            0.001,
            1.0,
            1.0,
        ));
        game.boss = Some(entity);
        let position = game.enemies.get(entity).unwrap().pos;
        game.kill_enemy(entity, position, EnemyKind::Boss);
        assert_eq!(game.state, State::Victory);
    }

    #[test]
    fn player_death_from_contact_sets_game_over() {
        let mut game = new_game(CharacterKind::Ranger, 18);
        game.enemies.clear();
        game.player.hp = 1.0;
        game.player.invuln = 0.0;
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        game.contact_damage(1.0 / 60.0);
        assert!(game.player.hp <= 0.0);
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        assert_eq!(game.state, State::GameOver);
    }

    #[test]
    fn regen_heals_over_time() {
        let mut game = new_game(CharacterKind::Oracle, 19);
        game.enemies.clear();
        game.player.hp = 50.0;
        game.stats.regen = 2.0;
        for _ in 0..60 {
            game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        }
        assert!(game.player.hp > 50.0);
    }

    #[test]
    fn pause_freezes_the_run() {
        let mut game = new_game(CharacterKind::Ranger, 20);
        let elapsed = game.elapsed;
        let pause = InputState {
            toggle_pause: true,
            ..idle_input()
        };
        game.update(1.0 / 60.0, &pause, &MetaProgress::default());
        assert_eq!(game.state, State::Paused);
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        assert_eq!(game.elapsed, elapsed);
        game.update(1.0 / 60.0, &pause, &MetaProgress::default());
        assert_eq!(game.state, State::Playing);
    }

    #[test]
    fn nightmare_difficulty_scales_enemies_and_rewards() {
        let meta = MetaProgress::default();
        let normal =
            Game::new_with_difficulty(CharacterKind::Ranger, &meta, Difficulty::Normal, 30);
        let nightmare =
            Game::new_with_difficulty(CharacterKind::Ranger, &meta, Difficulty::Nightmare, 30);
        let normal_hp: f32 = normal.enemies.iter().map(|(_, enemy)| enemy.max_hp).sum();
        let nightmare_hp: f32 = nightmare
            .enemies
            .iter()
            .map(|(_, enemy)| enemy.max_hp)
            .sum();
        assert!(
            nightmare_hp > normal_hp * 1.3,
            "кошмар должен усилить врагов: {normal_hp} -> {nightmare_hp}"
        );
        assert!(nightmare.difficulty.gold_mult() > 1.0);
    }

    #[test]
    fn boss_enrages_at_half_health() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 31);
        game.enemies.clear();
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(100.0, 0.0),
            0.1,
            1.0,
            1.0,
        ));
        game.boss = Some(boss);
        let total = game.enemies.get(boss).unwrap().max_hp;
        game.apply_hits(
            vec![Hit {
                entity: boss,
                damage: total * 0.6,
                pos: Vec2::new(100.0, 0.0),
                crit: false,
                shake: false,
                source: None,
            }],
            &MetaProgress::default(),
        );
        assert!(game.enemies.get(boss).unwrap().enraged);
    }

    #[test]
    fn shotgun_and_knife_evolve_with_their_passives() {
        let mut game = Game::new(CharacterKind::Juggernaut, &MetaProgress::default(), 32);
        game.weapon_mut(WeaponKind::Shotgun).unwrap().level = WeaponKind::MAX_LEVEL;
        assert!(!game.evolution_ready(WeaponKind::Shotgun));
        for _ in 0..3 {
            game.add_passive(PassiveKind::Area);
        }
        assert!(game.evolution_ready(WeaponKind::Shotgun));

        game.weapons.push(Weapon::new(WeaponKind::Knife));
        game.weapon_mut(WeaponKind::Knife).unwrap().level = WeaponKind::MAX_LEVEL;
        assert!(!game.evolution_ready(WeaponKind::Knife));
        for _ in 0..3 {
            game.add_passive(PassiveKind::Haste);
        }
        assert!(game.evolution_ready(WeaponKind::Knife));
    }

    #[test]
    fn boss_fires_volleys_of_enemy_bullets() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 40);
        game.enemies.clear();
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(200.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.boss = Some(boss);
        // Залп есть только у архетипов с Volley в плане фазы (5.8+).
        game.enemies.get_mut(boss).unwrap().boss_archetype = Some(BossArchetype::Artillerist);
        game.enemies.get_mut(boss).unwrap().volley_timer = 0.0;
        game.rebuild_spatial();
        game.move_enemies(1.0 / 60.0);
        assert!(
            game.enemy_bullets.len() >= 10,
            "залп босса: {}",
            game.enemy_bullets.len()
        );
    }

    #[test]
    fn enemy_bullets_damage_the_player() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 41);
        game.enemies.clear();
        game.player.invuln = 0.0;
        let hp_before = game.player.hp;
        game.enemy_bullets.push(EnemyBullet {
            pos: game.player.pos,
            vel: Vec2::ZERO,
            damage: 12.0,
            radius: 7.0,
            life: 1.0,
        });
        game.update_enemy_bullets(1.0 / 60.0);
        assert!(game.player.hp < hp_before);
        assert!(game.enemy_bullets.is_empty());
        assert!(game.events.contains(&GameEvent::Hurt));
    }

    #[test]
    fn bomb_clears_enemy_bullets() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 42);
        game.enemies.clear();
        game.enemy_bullets.push(EnemyBullet {
            pos: Vec2::new(200.0, 0.0),
            vel: Vec2::ZERO,
            damage: 10.0,
            radius: 7.0,
            life: 2.0,
        });
        game.apply_pickup_effect(PickupKind::Bomb, &MetaProgress::default());
        assert!(game.enemy_bullets.is_empty());
        assert!(game.events.contains(&GameEvent::Bomb));
    }

    #[test]
    fn endless_mode_keeps_spawning_after_victory() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 43);
        game.enemies.clear();
        game.wave = WAVES_TO_WIN;
        game.state = State::Victory;
        game.continue_endless();
        assert_eq!(game.state, State::Playing);
        assert!(game.endless);
        game.wave_timer = 0.001;
        game.update(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        // После победы волна тоже закрывается магазином, а не прыгает сразу.
        assert_eq!(game.state, State::Shop);
        game.update(
            1.0 / 60.0,
            &InputState {
                skip: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.wave > WAVES_TO_WIN);
        assert!(game.events.contains(&GameEvent::Wave));
    }

    #[test]
    fn kills_emit_events_for_sound() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 44);
        game.enemies.clear();
        game.events.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(50.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let position = game.enemies.get(entity).unwrap().pos;
        game.kill_enemy(entity, position, EnemyKind::Chaser);
        assert!(game.events.contains(&GameEvent::Kill));
    }

    #[test]
    fn boomerang_returns_to_the_player() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 50);
        game.enemies.clear();
        game.bullets.push(Bullet {
            pos: game.player.pos + Vec2::new(200.0, 0.0),
            vel: Vec2::new(600.0, 0.0),
            damage: 10.0,
            life: 0.85,
            pierce: 3,
            radius: 8.0,
            color: COLOR_BULLET,
            hit: Vec::new(),
            dead: false,
            boomerang: true,
            source: Some(WeaponKind::Boomerang),
        });
        game.update_bullets(1.0 / 60.0, &MetaProgress::default());
        assert!(
            game.bullets[0].vel.x < 0.0,
            "бумеранг должен развернуться к игроку"
        );
    }

    #[test]
    fn mine_explodes_near_enemy() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 51);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(40.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.mines.push(Mine {
            pos: Vec2::new(40.0, 0.0),
            radius: 60.0,
            damage: 100.0,
            arm: 0.0,
            age: 0.0,
        });
        game.update_mines(1.0 / 60.0, &MetaProgress::default());
        assert!(game.mines.is_empty());
        assert!(game.enemies.get(entity).is_none(), "враг погиб от взрыва");
        assert!(game.events.contains(&GameEvent::Bomb));
    }

    #[test]
    fn hazard_explosion_damages_player() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 52);
        game.enemies.clear();
        game.player.invuln = 0.0;
        let hp_before = game.player.hp;
        game.hazards.push(Hazard {
            pos: game.player.pos,
            radius: 80.0,
            warn: 0.0,
            damage: 20.0,
        });
        game.update_hazards(0.02);
        assert!(game.player.hp < hp_before);
        assert!(game.hazards.is_empty());
        assert!(game.damage_taken > 0.0);
    }

    #[test]
    fn boss_spawns_telegraphed_hazards() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 53);
        game.enemies.clear();
        let boss = game.enemies.insert(Enemy::new(
            EnemyKind::Boss,
            Vec2::new(150.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.boss = Some(boss);
        game.enemies.get_mut(boss).unwrap().hazard_timer = 0.0;
        game.rebuild_spatial();
        game.move_enemies(0.1);
        assert!(!game.hazards.is_empty(), "босс оставляет опасные зоны");
    }

    #[test]
    fn realm_trial_rewards_are_added_once() {
        let mut game = new_game(CharacterKind::Ranger, 540);
        game.realm_trial.progress = game.realm_trial.target - 1;
        let gold_before = game.earned_gold;
        let entity = game
            .enemies
            .iter()
            .next()
            .map(|(entity, _)| entity)
            .unwrap();
        let pos = game.enemies.get(entity).unwrap().pos;
        game.kill_enemy(entity, pos, EnemyKind::Chaser);
        assert!(game.realm_trial.completed);
        assert_eq!(game.earned_gold, gold_before + game.realm_trial.reward);
        let gold_after = game.earned_gold;
        assert!(!game.realm_trial.register_kill(EnemyKind::Boss));
        assert_eq!(game.earned_gold, gold_after);
    }

    #[test]
    fn biome_hazards_are_scheduled_with_realm_specific_profiles() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 54);
        game.wave = 1;
        game.wave_timer = 10.0;
        game.biome_hazard_timer = 0.01;
        game.update_director(0.02);
        assert!(!game.hazards.is_empty());
        assert!(game.hazards.iter().all(|hazard| hazard.warn > 0.0));
        assert!(game.hazards.iter().all(|hazard| hazard.radius >= 50.0));
    }

    #[test]
    fn arena_event_modifies_wave_spawn_profile() {
        let mut game = new_game(CharacterKind::Ranger, 912);
        game.wave = 5;
        game.enemies.clear();
        game.spawn_wave();
        assert_eq!(game.enemies.len(), 17);
        let event =
            crate::arena_events::for_wave(game.wave, crate::biomes::for_wave(game.wave).kind);
        assert!(event.count > 0.0);
        assert!(!event.name.is_empty());
    }

    #[test]
    fn wave_scaling_is_smoother_than_the_previous_curve() {
        let hp_mult = Difficulty::Normal.hp_mult();
        let damage_mult = Difficulty::Normal.damage_mult();
        let hp = wave_hp_scale(9, Difficulty::Normal);
        let damage = wave_damage_scale(9, Difficulty::Normal);
        let boss = boss_hp_scale(9, Difficulty::Normal);
        assert!((hp - 1.76 * hp_mult).abs() < 1e-5);
        assert!((damage - 1.225 * damage_mult).abs() < 1e-5);
        assert!((boss - 2.53 * hp_mult).abs() < 1e-5);
        assert!(hp < (1.0 + 8.0 * 0.12) * hp_mult);
        assert!(damage < (1.0 + 9.0 * 0.03) * damage_mult);
        assert!(boss < (1.0 + 9.0 * 0.20) * hp_mult);
    }

    #[test]
    fn orbit_weapon_hits_enemy_on_orbit_path() {
        let mut game = new_game(CharacterKind::Oracle, 55);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos + Vec2::new(70.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let before = game.enemies.get(entity).unwrap().hp;
        game.update_weapons(1.0 / 60.0, &idle_input(), &MetaProgress::default());
        let after = game.enemies.get(entity).unwrap().hp;
        assert!(after < before, "орбита должна наносить урон по траектории");
    }

    #[test]
    fn level_up_curve_gives_more_frequent_early_upgrades() {
        let mut game = new_game(CharacterKind::Ranger, 56);
        game.xp = game.xp_next;
        game.level_up(&MetaProgress::default());
        assert!((game.xp_next - 33.5).abs() < 1e-5);
        assert_eq!(game.level, 2);
    }

    #[test]
    fn run_stats_track_damage() {
        let mut game = Game::new(CharacterKind::Ranger, &MetaProgress::default(), 54);
        game.enemies.clear();
        let entity = game.enemies.insert(Enemy::new(
            EnemyKind::Tank,
            Vec2::new(60.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.apply_hits(
            vec![Hit {
                entity,
                damage: 7.0,
                pos: Vec2::new(60.0, 0.0),
                crit: false,
                shake: false,
                source: None,
            }],
            &MetaProgress::default(),
        );
        assert!((game.damage_dealt - 7.0).abs() < 1e-6);
    }

    #[test]
    fn biome_special_enemies_have_distinct_profiles() {
        let kinds = [
            EnemyKind::EmberHound,
            EnemyKind::BriarGuard,
            EnemyKind::FrostWisp,
            EnemyKind::RiftStalker,
            EnemyKind::ArchiveSentinel,
            EnemyKind::CrimsonDuelist,
        ];
        for (index, kind) in kinds.iter().enumerate() {
            assert!(kind.radius() > 0.0);
            assert!(kind.speed() > 0.0);
            assert!(kind.max_hp() > 0.0);
            assert!(kind.damage() > 0.0);
            assert!(!kind.is_boss());
            assert!(!kinds[index + 1..].contains(kind));
        }
        assert!(EnemyKind::FrostWisp.speed() > EnemyKind::BriarGuard.speed());
        assert!(EnemyKind::BriarGuard.max_hp() > EnemyKind::EmberHound.max_hp());
    }

    #[test]
    fn dash_uses_cooldown_grants_invulnerability_and_moves() {
        let mut game = new_game(CharacterKind::Ranger, 71);
        game.enemies.clear();
        game.player.invuln = 0.0;
        let before = game.player.pos;
        game.update(
            1.0 / 60.0,
            &InputState {
                move_dir: Vec2::new(1.0, 0.0),
                aim: game.player.pos + Vec2::new(100.0, 0.0),
                ability: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.events.contains(&GameEvent::Dash));
        assert!(game.ability_cooldown > 0.0);
        assert!(game.dash_timer > 0.0);
        assert!(game.player.invuln > 0.0);
        assert!(game.player.pos.x > before.x);

        let cooldown = game.ability_cooldown;
        game.update(
            1.0 / 60.0,
            &InputState {
                ability: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(
            game.ability_cooldown <= cooldown,
            "повторное нажатие не должно сбрасывать кулдаун"
        );

        game.ability_cooldown = 0.05;
        game.update(0.5, &idle_input(), &MetaProgress::default());
        assert!(game.ability_ready());
        assert!((game.ability_progress() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ability_is_ignored_outside_playing() {
        let mut game = new_game(CharacterKind::Ranger, 73);
        game.state = State::Paused;
        let before = (game.ability_cooldown, game.dash_timer);
        game.update(
            1.0 / 60.0,
            &InputState {
                ability: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!((game.ability_cooldown, game.dash_timer), before);
    }

    #[test]
    fn dash_invulnerability_blocks_contact_damage() {
        let meta = MetaProgress::default();
        let mut hurt = new_game(CharacterKind::Ranger, 74);
        hurt.enemies.clear();
        let entity = hurt.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            hurt.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        hurt.enemies.get_mut(entity).unwrap().attack_cooldown = 0.0;
        hurt.player.invuln = 0.0;
        let hp = hurt.player.hp;
        hurt.contact_damage(1.0 / 60.0);
        assert!(
            hurt.player.hp < hp,
            "контрольный случай: урон должен проходить"
        );

        let mut safe = new_game(CharacterKind::Ranger, 74);
        safe.enemies.clear();
        let entity = safe.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            safe.player.pos,
            1.0,
            1.0,
            1.0,
        ));
        safe.enemies.get_mut(entity).unwrap().attack_cooldown = 0.0;
        safe.player.invuln = 0.5;
        let hp = safe.player.hp;
        safe.contact_damage(1.0 / 60.0);
        assert!((safe.player.hp - hp).abs() < 1e-4, "рывок должен защитить");
        let _ = meta;
    }

    #[test]
    fn shop_reroll_is_counted_as_spent_gold() {
        let mut game = new_game(CharacterKind::Ranger, 75);
        game.earned_gold = 10_000;
        let shop =
            IntermissionShop::new(1, game.stats.luck, game.stats.shop_discount, &mut game.rng);
        let cost = shop.reroll_cost(game.stats.reroll_discount);
        game.shop = Some(shop);
        game.state = State::Shop;
        let before = game.earned_gold;
        game.update(
            1.0 / 60.0,
            &InputState {
                reroll: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert_eq!(game.gold_spent, cost as u64);
        assert_eq!(game.earned_gold, before - cost as u64);
    }

    #[test]
    fn left_mouse_aims_at_cursor_instead_of_auto_target() {
        let mut game = new_game(CharacterKind::Ranger, 91);
        game.enemies.clear();
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos + Vec2::new(300.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.weapons[0].timer = 0.0;
        game.update(
            1.0 / 60.0,
            &InputState {
                aim: game.player.pos + Vec2::new(-200.0, 0.0),
                shoot: true,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.aim_dir.x < -0.9, "при ЛКМ оружие смотрит по курсору");
        assert!(
            game.bullets.iter().any(|bullet| bullet.vel.x < 0.0),
            "выстрел уходит в сторону курсора"
        );
    }

    #[test]
    fn without_left_mouse_weapon_auto_targets_nearest_enemy() {
        let mut game = new_game(CharacterKind::Ranger, 92);
        game.enemies.clear();
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            game.player.pos + Vec2::new(300.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        game.weapons[0].timer = 0.0;
        game.update(
            1.0 / 60.0,
            &InputState {
                aim: game.player.pos + Vec2::new(-200.0, 0.0),
                shoot: false,
                ..idle_input()
            },
            &MetaProgress::default(),
        );
        assert!(game.aim_dir.x > 0.9, "без ЛКМ работает авто-цель");
    }

    #[test]
    fn weapon_mastery_boosts_damage_multiplier() {
        let meta = MetaProgress {
            weapon_levels: {
                let mut levels = [0u8; 8];
                levels[0] = 5;
                levels
            },
            ..Default::default()
        };
        let game = Game::new_with_difficulty(CharacterKind::Ranger, &meta, Difficulty::Normal, 93);
        assert!((game.weapon_mastery_mult(WeaponKind::Pistol) - 1.2).abs() < 1e-6);
        assert!((game.weapon_mastery_mult(WeaponKind::Shotgun) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn restart_input_is_ignored_on_game_over() {
        let meta = MetaProgress::default();
        let mut game = new_game(CharacterKind::Ranger, 101);
        game.state = State::GameOver;
        let wave = game.wave;
        game.update(
            1.0 / 60.0,
            &InputState {
                restart: true,
                ..idle_input()
            },
            &meta,
        );
        assert!(matches!(game.state, State::GameOver));
        assert_eq!(game.wave, wave, "R обрабатывает main: выход в меню");
    }
}
