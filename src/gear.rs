//! Run-only equipment: two slots with distinct stat hooks and build affinities.
use crate::game::{PassiveKind, Stats, WeaponKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ItemRarity {
    Common = 0,
    Rare = 1,
    Epic = 2,
    Legendary = 3,
}
impl ItemRarity {
    pub fn from_tier(tier: u8) -> Self {
        match tier {
            1 => Self::Rare,
            2 => Self::Epic,
            3.. => Self::Legendary,
            _ => Self::Common,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Common => "Обычный",
            Self::Rare => "Редкий",
            Self::Epic => "Эпический",
            Self::Legendary => "Легендарный",
        }
    }
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Common => 1.0,
            Self::Rare => 1.25,
            Self::Epic => 1.6,
            Self::Legendary => 2.1,
        }
    }
    pub fn roll(luck: f32, roll: f32) -> Self {
        let luck_bonus = ((luck - 1.0).max(0.0) * 0.035).min(0.12);
        let legendary = 0.015 + luck_bonus * 0.18;
        let epic = 0.085 + luck_bonus * 0.35;
        let rare = 0.28 + luck_bonus * 0.55;
        if roll < legendary {
            Self::Legendary
        } else if roll < legendary + epic {
            Self::Epic
        } else if roll < legendary + epic + rare {
            Self::Rare
        } else {
            Self::Common
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearKind {
    WarDrum,
    AegisCoil,
    PhaseBoots,
    PrismLens,
    ChronoSpindle,
    GreedEngine,
    CrystalCore,
    StormHarness,
    TemporalOrb,
    BastionPlate,
    VoidRing,
    ThunderGauntlet,
    FrostMantle,
    ObsidianGreaves,
    AetherCrown,
    CrimsonCloak,
    RunicShield,
    GaleGreaves,
    StarlightPendant,
    VenomBracers,
    AstralAstrolabe,
    IronPauldrons,
    SunfireBelt,
    ShadowHood,
    ArcaneCodex,
    TitanGauntlets,
}

impl GearKind {
    pub const ALL: [Self; 26] = [
        Self::WarDrum,
        Self::AegisCoil,
        Self::PhaseBoots,
        Self::PrismLens,
        Self::ChronoSpindle,
        Self::GreedEngine,
        Self::CrystalCore,
        Self::StormHarness,
        Self::TemporalOrb,
        Self::BastionPlate,
        Self::VoidRing,
        Self::ThunderGauntlet,
        Self::FrostMantle,
        Self::ObsidianGreaves,
        Self::AetherCrown,
        Self::CrimsonCloak,
        Self::RunicShield,
        Self::GaleGreaves,
        Self::StarlightPendant,
        Self::VenomBracers,
        Self::AstralAstrolabe,
        Self::IronPauldrons,
        Self::SunfireBelt,
        Self::ShadowHood,
        Self::ArcaneCodex,
        Self::TitanGauntlets,
    ];
    pub const MAX_SLOTS: usize = 2;
    pub fn name(self) -> &'static str {
        match self {
            Self::WarDrum => "Боевой барабан",
            Self::AegisCoil => "Катушка эгиды",
            Self::PhaseBoots => "Фазовые сапоги",
            Self::PrismLens => "Призматическая линза",
            Self::ChronoSpindle => "Хроно-веретено",
            Self::GreedEngine => "Двигатель наживы",
            Self::CrystalCore => "Кристальное ядро",
            Self::StormHarness => "Грозовая перевязь",
            Self::TemporalOrb => "Сфера времени",
            Self::BastionPlate => "Пластина бастиона",
            Self::VoidRing => "Кольцо пустоты",
            Self::ThunderGauntlet => "Грозовая перчатка",
            Self::FrostMantle => "Ледяная мантия",
            Self::ObsidianGreaves => "Обсидиановые поножи",
            Self::AetherCrown => "Корона эфира",
            Self::CrimsonCloak => "Багровый плащ",
            Self::RunicShield => "Рунический щит",
            Self::GaleGreaves => "Поножи шквала",
            Self::StarlightPendant => "Кулон звёзд",
            Self::VenomBracers => "Ядовитые наручи",
            Self::AstralAstrolabe => "Астральная астролябия",
            Self::IronPauldrons => "Железные наплечники",
            Self::SunfireBelt => "Пояс солнечного огня",
            Self::ShadowHood => "Капюшон теней",
            Self::ArcaneCodex => "Тайный кодекс",
            Self::TitanGauntlets => "Перчатки титана",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::WarDrum => "+8% мощи; дробовик и бумеранг получают резонанс",
            Self::AegisCoil => "+1 броня и +10 максимального HP; орбиты и аура усиливают защиту",
            Self::PhaseBoots => "+22 скорости; ножи и бумеранг ускоряют темп",
            Self::PrismLens => "+10% площади и +4% крит. шанса; точное оружие получает крит-бонус",
            Self::ChronoSpindle => {
                "-6% перезарядки; молния с удачей получает дополнительный импульс"
            }
            Self::GreedEngine => "+14% жадности и +6% удачи; магнит усиливает добычу",
            Self::CrystalCore => "+10% площади и +5% крит. шанса; орбиты и аура шире",
            Self::StormHarness => "-7% перезарядки и +12 скорости; молния и пистолет быстрее",
            Self::TemporalOrb => "-5% перезарядки и +8% площади; усиливает бумеранг",
            Self::BastionPlate => "+1,2 брони и +14 максимального HP; усиливает ауру",
            Self::VoidRing => "+12% площади и +6% мощи; усиливает мины",
            Self::ThunderGauntlet => "+8% крит. шанса и -4% перезарядки; усиливает молнию",
            Self::FrostMantle => "+1,0 брони и +0,4 HP/с; усиливает орбиты",
            Self::ObsidianGreaves => "+18 скорости и +8% мощи; усиливает дробовик",
            Self::AetherCrown => "+10% площади и -4% перезарядки",
            Self::CrimsonCloak => "+10% мощи и +0,4 HP/с",
            Self::RunicShield => "+1,5 брони и +12 макс. HP",
            Self::GaleGreaves => "+20 скорости и +5% крита",
            Self::StarlightPendant => "+12% удачи и +15% магнита",
            Self::VenomBracers => "+8% крита и +6% мощи",
            Self::AstralAstrolabe => "-5% перезарядки и +10% удачи",
            Self::IronPauldrons => "+1,8 брони и +16 макс. HP",
            Self::SunfireBelt => "+12% мощи и +8% площади",
            Self::ShadowHood => "+16 скорости и +6% крита",
            Self::ArcaneCodex => "-6% перезарядки и +10% площади",
            Self::TitanGauntlets => "+10% мощи и +1,0 броня",
        }
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|item| *item == self).unwrap_or(0)
    }
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::WarDrum => stats.might += 0.08,
            Self::AegisCoil => {
                stats.armor += 1.0;
                stats.max_hp += 10.0;
            }
            Self::PhaseBoots => stats.move_speed += 22.0,
            Self::PrismLens => {
                stats.area += 0.10;
                stats.crit_chance += 0.04;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06).max(0.45),
            Self::GreedEngine => {
                stats.greed += 0.14;
                stats.luck += 0.06;
            }
            Self::CrystalCore => {
                stats.area += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormHarness => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.move_speed += 12.0;
            }
            Self::TemporalOrb => {
                stats.cooldown = (stats.cooldown - 0.05).max(0.42);
                stats.area += 0.08;
            }
            Self::BastionPlate => {
                stats.armor += 1.2;
                stats.max_hp += 14.0;
            }
            Self::VoidRing => {
                stats.area += 0.12;
                stats.might += 0.06;
            }
            Self::ThunderGauntlet => {
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
            }
            Self::FrostMantle => {
                stats.armor += 1.0;
                stats.regen += 0.4;
            }
            Self::ObsidianGreaves => {
                stats.move_speed += 18.0;
                stats.might += 0.08;
            }
            Self::AetherCrown => {
                let m = 1.0_f32;
                stats.area += 0.10 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCloak => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.regen += 0.4 * m;
            }
            Self::RunicShield => {
                let m = 1.0_f32;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::GaleGreaves => {
                let m = 1.0_f32;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StarlightPendant => {
                let m = 1.0_f32;
                stats.luck += 0.12 * m;
                stats.magnet += 0.15 * m;
            }
            Self::VenomBracers => {
                let m = 1.0_f32;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.06 * m;
            }
            Self::AstralAstrolabe => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.luck += 0.10 * m;
            }
            Self::IronPauldrons => {
                let m = 1.0_f32;
                stats.armor += 1.8 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::SunfireBelt => {
                let m = 1.0_f32;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::ShadowHood => {
                let m = 1.0_f32;
                stats.move_speed += 16.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ArcaneCodex => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::TitanGauntlets => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.armor += 1.0 * m;
            }
        }
    }
    pub fn apply_quality(self, rarity: ItemRarity, stats: &mut Stats) {
        let extra = rarity.multiplier() - 1.0;
        match self {
            Self::WarDrum => stats.might += 0.08 * extra,
            Self::AegisCoil => {
                stats.armor += extra;
                stats.max_hp += 10.0 * extra;
            }
            Self::PhaseBoots => stats.move_speed += 22.0 * extra,
            Self::PrismLens => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.04 * extra;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06 * extra).max(0.40),
            Self::GreedEngine => {
                stats.greed += 0.14 * extra;
                stats.luck += 0.06 * extra;
            }
            Self::CrystalCore => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.05 * extra;
            }
            Self::StormHarness => {
                stats.cooldown = (stats.cooldown - 0.07 * extra).max(0.40);
                stats.move_speed += 12.0 * extra;
            }
            Self::TemporalOrb => {
                stats.cooldown = (stats.cooldown - 0.05 * extra).max(0.40);
                stats.area += 0.08 * extra;
            }
            Self::BastionPlate => {
                stats.armor += 1.2 * extra;
                stats.max_hp += 14.0 * extra;
            }
            Self::VoidRing => {
                stats.area += 0.12 * extra;
                stats.might += 0.06 * extra;
            }
            Self::ThunderGauntlet => {
                stats.crit_chance = (stats.crit_chance + 0.08 * extra).min(0.75);
                stats.cooldown = (stats.cooldown - 0.04 * extra).max(0.40);
            }
            Self::FrostMantle => {
                stats.armor += 1.0 * extra;
                stats.regen += 0.4 * extra;
            }
            Self::ObsidianGreaves => {
                stats.move_speed += 18.0 * extra;
                stats.might += 0.08 * extra;
            }
            Self::AetherCrown => {
                let m = extra;
                stats.area += 0.10 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCloak => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.regen += 0.4 * m;
            }
            Self::RunicShield => {
                let m = extra;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::GaleGreaves => {
                let m = extra;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StarlightPendant => {
                let m = extra;
                stats.luck += 0.12 * m;
                stats.magnet += 0.15 * m;
            }
            Self::VenomBracers => {
                let m = extra;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.06 * m;
            }
            Self::AstralAstrolabe => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.luck += 0.10 * m;
            }
            Self::IronPauldrons => {
                let m = extra;
                stats.armor += 1.8 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::SunfireBelt => {
                let m = extra;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::ShadowHood => {
                let m = extra;
                stats.move_speed += 16.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ArcaneCodex => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::TitanGauntlets => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.armor += 1.0 * m;
            }
        }
    }
}

pub fn apply_gear_set(gear: &[GearKind], stats: &mut Stats) -> Option<&'static str> {
    if gear.len() < 2 {
        return None;
    }
    let has = |kind| gear.contains(&kind);
    if has(GearKind::WarDrum) && has(GearKind::PrismLens) {
        stats.might += 0.08;
        stats.crit_chance += 0.06;
        Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::AegisCoil) && has(GearKind::PhaseBoots) {
        stats.armor += 1.0;
        stats.move_speed += 16.0;
        stats.max_hp += 12.0;
        Some("НЕПРОБИВАЕМЫЙ КОМПЛЕКТ")
    } else if has(GearKind::ChronoSpindle) && has(GearKind::GreedEngine) {
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        stats.greed += 0.12;
        Some("ХРОНО-ЭКОНОМИЧЕСКИЙ КОМПЛЕКТ")
    } else if has(GearKind::CrystalCore) && has(GearKind::StormHarness) {
        stats.might += 0.10;
        stats.area += 0.08;
        stats.cooldown = (stats.cooldown - 0.04).max(0.40);
        Some("БУРЕКРИСТАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::TemporalOrb) && has(GearKind::BastionPlate) {
        stats.might += 0.10;
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ХРОНОБАСТИОНА")
    } else if has(GearKind::VoidRing) && has(GearKind::ThunderGauntlet) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        stats.area += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОЙ ПУСТОТЫ")
    } else if has(GearKind::FrostMantle) && has(GearKind::ObsidianGreaves) {
        stats.armor += 1.5;
        stats.max_hp += 18.0;
        stats.move_speed += 14.0;
        Some("КОМПЛЕКТ ОБСИДИАНОВОГО ЛЬДА")
    } else if has(GearKind::AetherCrown) && has(GearKind::CrimsonCloak) {
        stats.might += 0.10;
        stats.area += 0.10;
        Some("КОМПЛЕКТ БАГРОВОГО ЭФИРА")
    } else if has(GearKind::RunicShield) && has(GearKind::GaleGreaves) {
        stats.armor += 1.5;
        stats.move_speed += 16.0;
        Some("КОМПЛЕКТ РУНИЧЕСКОГО ВИХРЯ")
    } else if has(GearKind::StarlightPendant) && has(GearKind::VenomBracers) {
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        stats.luck += 0.12;
        Some("КОМПЛЕКТ ЗВЁЗДНОГО ЯДА")
    } else if has(GearKind::AstralAstrolabe) && has(GearKind::IronPauldrons) {
        stats.armor += 1.5;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ ЖЕЛЕЗНОЙ ЗВЕЗДЫ")
    } else if has(GearKind::SunfireBelt) && has(GearKind::ShadowHood) {
        stats.might += 0.12;
        stats.move_speed += 14.0;
        Some("КОМПЛЕКТ ТЕНИ И ПЛАМЕНИ")
    } else if has(GearKind::ArcaneCodex) && has(GearKind::TitanGauntlets) {
        stats.might += 0.10;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ ТИТАНОВОЙ АРКАНЫ")
    } else {
        None
    }
}

pub fn apply_gear_affinities(
    gear: &[GearKind],
    weapons: &[WeaponKind],
    passives: &[PassiveKind],
    stats: &mut Stats,
) {
    for item in gear {
        match item {
            GearKind::WarDrum
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Shotgun | WeaponKind::Boomerang)) =>
            {
                stats.might += 0.05
            }
            GearKind::AegisCoil
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.armor += 1.0
            }
            GearKind::PhaseBoots
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Knife | WeaponKind::Boomerang)) =>
            {
                stats.cooldown = (stats.cooldown - 0.04).max(0.42)
            }
            GearKind::PrismLens
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.crit_chance += 0.05
            }
            GearKind::ChronoSpindle
                if weapons.contains(&WeaponKind::Lightning)
                    && passives.contains(&PassiveKind::Luck) =>
            {
                stats.luck += 0.10
            }
            GearKind::GreedEngine if passives.contains(&PassiveKind::Magnet) => stats.greed += 0.10,
            GearKind::CrystalCore
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.area += 0.08
            }
            GearKind::StormHarness
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.move_speed += 10.0
            }
            GearKind::TemporalOrb
                if weapons.contains(&WeaponKind::Boomerang)
                    && passives.contains(&PassiveKind::Cooldown) =>
            {
                stats.cooldown = (stats.cooldown - 0.05).max(0.40)
            }
            GearKind::BastionPlate
                if weapons.contains(&WeaponKind::Aura)
                    && passives.contains(&PassiveKind::Armor) =>
            {
                stats.armor += 1.0
            }
            GearKind::VoidRing if weapons.contains(&WeaponKind::Mine) => stats.area += 0.08,
            GearKind::ThunderGauntlet if weapons.contains(&WeaponKind::Lightning) => {
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75)
            }
            GearKind::FrostMantle if weapons.contains(&WeaponKind::Orbit) => stats.armor += 0.8,
            GearKind::ObsidianGreaves if weapons.contains(&WeaponKind::Shotgun) => {
                stats.might += 0.06
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gear_catalog_is_unique_and_slot_limited() {
        for (index, item) in GearKind::ALL.iter().enumerate() {
            assert!(!GearKind::ALL[index + 1..].contains(item));
        }
        assert_eq!(GearKind::ALL.len(), 26);
        assert_eq!(GearKind::MAX_SLOTS, 2);
    }
    #[test]
    fn gear_affinity_requires_the_matching_build_piece() {
        let mut plain = Stats::default();
        apply_gear_affinities(&[GearKind::WarDrum], &[WeaponKind::Pistol], &[], &mut plain);
        assert_eq!(plain.might, 1.0);
        let mut matched = Stats::default();
        apply_gear_affinities(
            &[GearKind::WarDrum],
            &[WeaponKind::Shotgun],
            &[],
            &mut matched,
        );
        assert!(matched.might > 1.0);
    }
    #[test]
    fn rarity_rolls_and_quality_scale_item_effects() {
        assert_eq!(ItemRarity::roll(1.0, 0.0), ItemRarity::Legendary);
        assert_eq!(ItemRarity::roll(1.0, 0.99), ItemRarity::Common);
        let mut common = Stats::default();
        GearKind::WarDrum.apply(&mut common);
        GearKind::WarDrum.apply_quality(ItemRarity::Common, &mut common);
        let mut legendary = Stats::default();
        GearKind::WarDrum.apply(&mut legendary);
        GearKind::WarDrum.apply_quality(ItemRarity::Legendary, &mut legendary);
        assert!(legendary.might > common.might);
    }

    #[test]
    fn matching_two_piece_gear_set_grants_a_distinct_bonus() {
        let mut stats = Stats::default();
        assert!(apply_gear_set(&[GearKind::WarDrum], &mut stats).is_none());
        let name = apply_gear_set(&[GearKind::WarDrum, GearKind::PrismLens], &mut stats);
        assert_eq!(name, Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ"));
        assert!(stats.crit_chance > Stats::default().crit_chance);
    }
}
