//! Build synergies: meaningful bonuses for committing to a coherent weapon/passive plan.
//! This module is deliberately derived from the current run only; it never touches save data.

use crate::game::{Passive, PassiveKind, Stats, Weapon, WeaponKind};
use crate::relics::RelicKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildSynergy {
    Frontline,
    Precision,
    Tempest,
    Demolition,
    Ranger,
    Arcane,
    Warden,
    Reaper,
    Collector,
    Arsenal,
    Ascended,
    ChronoMaster,
    Overload,
    Ballistics,
    FrostGuard,
    StormDancer,
    Minefield,
    VanguardCore,
    SniperNest,
    Blitzkrieg,
    PlasmaGrid,
    ShadowBlades,
    VoltSurge,
    IronBastion,
    HyperFocus,
    GrandArsenal,
    TriadMaster,
}

impl BuildSynergy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Frontline => "Передовая",
            Self::Precision => "Точный удар",
            Self::Tempest => "Гроза",
            Self::Demolition => "Подрывник",
            Self::Ranger => "Следопыт",
            Self::Arcane => "Арканум",
            Self::Warden => "Страж",
            Self::Reaper => "Жнец",
            Self::Collector => "Алхимик",
            Self::Arsenal => "Арсенал",
            Self::Ascended => "Вознесение",
            Self::ChronoMaster => "Хрономастер",
            Self::Overload => "Перегрузка",
            Self::Ballistics => "Баллистика",
            Self::FrostGuard => "Ледяной страж",
            Self::StormDancer => "Танец бури",
            Self::Minefield => "Минное поле",
            Self::VanguardCore => "Ядро авангарда",
            Self::SniperNest => "Снайперская позиция",
            Self::Blitzkrieg => "Молниеносный прорыв",
            Self::PlasmaGrid => "Плазменная сеть",
            Self::ShadowBlades => "Клинки теней",
            Self::VoltSurge => "Вольтовый импульс",
            Self::IronBastion => "Железный бастион",
            Self::HyperFocus => "Гиперфокус",
            Self::GrandArsenal => "Великий арсенал",
            Self::TriadMaster => "Мастер триады",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Frontline => "Аура + Орбиты: +12% площади, +1 броня",
            Self::Precision => "Пистолет + Ножи: +8% крит. шанса, +6% мощи",
            Self::Tempest => "Молния + Бумеранг: -8% перезарядки, +10% удачи",
            Self::Demolition => "Мины + Дробовик: +12% площади, +8% мощи",
            Self::Ranger => "Пистолет + Бумеранг + Удача II: +12% крит. шанса",
            Self::Arcane => "Орбиты + Молния + Площадь II: +18% площади",
            Self::Warden => "Аура + Мины + Броня II: +12 HP, +1 броня",
            Self::Reaper => "Ножи + Дробовик + Мощь II: +14% мощи",
            Self::Collector => "Магнит III + Удача III: +15% золота, +20% магнита",
            Self::Arsenal => "5 видов оружия: +8% мощи, -4% перезарядки",
            Self::Ascended => "2 эволюции: +12% мощи, +10% площади",
            Self::ChronoMaster => "Бумеранг + Перезарядка II: -10% перезарядки, +10% крит. шанса",
            Self::Overload => "Молния + Площадь III: +15% площади, +10% мощи",
            Self::Ballistics => "Пистолет + Дробовик + Мощь II: +12% мощи, +6% крита",
            Self::FrostGuard => "Аура + Орбиты + Броня II: +1,5 брони, +16 макс. HP",
            Self::StormDancer => "Ножи + Бумеранг + Скорость II: +16 скорости, +8% крита",
            Self::Minefield => "Мины + Молния + Площадь II: +18% площади, -6% перезарядки",
            Self::VanguardCore => "Аура + Дробовик + Броня II: +1,5 брони, +10% мощи",
            Self::SniperNest => "Пистолет + Мины + Удача II: +10% крита, +12% площади",
            Self::Blitzkrieg => "Бумеранг + Дробовик + Скорость II: +20 скорости, +8% мощи",
            Self::PlasmaGrid => "Орбиты + Мины + Площадь II: +18% площади, +8% мощи",
            Self::ShadowBlades => "Ножи + Аура + Перезарядка II: -8% перезарядки, +10% крита",
            Self::VoltSurge => "Молния + Пистолет + Мощь II: +14% мощи, +8% крита",
            Self::IronBastion => "Броня III + Регенерация III: +2 брони, +0,6 HP/с",
            Self::HyperFocus => "Перезарядка III + Удача III: -10% перезарядки, +12% крита",
            Self::GrandArsenal => "6 видов оружия: +12% мощи, -6% перезарядки",
            Self::TriadMaster => "3 эволюции: +16% мощи, +14% площади",
        }
    }

    fn apply(self, stats: &mut Stats) {
        match self {
            Self::Frontline => {
                stats.area += 0.12;
                stats.armor += 1.0;
            }
            Self::Precision => {
                stats.crit_chance += 0.08;
                stats.might += 0.06;
            }
            Self::Tempest => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.5);
                stats.luck += 0.10;
            }
            Self::Demolition => {
                stats.area += 0.12;
                stats.might += 0.08;
            }
            Self::Ranger => {
                stats.crit_chance += 0.12;
                stats.move_speed += 10.0;
            }
            Self::Arcane => {
                stats.area += 0.18;
                stats.cooldown = (stats.cooldown - 0.06).max(0.5);
            }
            Self::Warden => {
                stats.max_hp += 12.0;
                stats.armor += 1.0;
            }
            Self::Reaper => {
                stats.might += 0.14;
                stats.regen += 0.2;
            }
            Self::Collector => {
                stats.greed += 0.15;
                stats.magnet += 0.20;
            }
            Self::Arsenal => {
                stats.might += 0.08;
                stats.cooldown = (stats.cooldown - 0.04).max(0.5);
            }
            Self::Ascended => {
                stats.might += 0.12;
                stats.area += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ChronoMaster => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
                stats.crit_chance += 0.10;
            }
            Self::Overload => {
                stats.area += 0.15;
                stats.might += 0.10;
            }
            Self::Ballistics => {
                stats.might += 0.12;
                stats.crit_chance += 0.06;
            }
            Self::FrostGuard => {
                stats.armor += 1.5;
                stats.max_hp += 16.0;
            }
            Self::StormDancer => {
                stats.move_speed += 16.0;
                stats.crit_chance += 0.08;
            }
            Self::Minefield => {
                stats.area += 0.18;
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
            }
            Self::VanguardCore => {
                stats.armor += 1.5;
                stats.might += 0.10;
            }
            Self::SniperNest => {
                stats.crit_chance += 0.10;
                stats.area += 0.12;
            }
            Self::Blitzkrieg => {
                stats.move_speed += 20.0;
                stats.might += 0.08;
            }
            Self::PlasmaGrid => {
                stats.area += 0.18;
                stats.might += 0.08;
            }
            Self::ShadowBlades => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.crit_chance += 0.10;
            }
            Self::VoltSurge => {
                stats.might += 0.14;
                stats.crit_chance += 0.08;
            }
            Self::IronBastion => {
                stats.armor += 2.0;
                stats.regen += 0.6;
            }
            Self::HyperFocus => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
                stats.crit_chance += 0.12;
            }
            Self::GrandArsenal => {
                stats.might += 0.12;
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
            }
            Self::TriadMaster => {
                stats.might += 0.16;
                stats.area += 0.14;
            }
        }
        stats.crit_chance = stats.crit_chance.min(0.75);
    }
}

fn owns(weapons: &[Weapon], kind: WeaponKind) -> bool {
    weapons.iter().any(|weapon| weapon.kind == kind)
}

fn passive_level(passives: &[Passive], kind: PassiveKind) -> u32 {
    passives
        .iter()
        .find(|passive| passive.kind == kind)
        .map(|passive| passive.level)
        .unwrap_or(0)
}

/// Returns every active synergy in a stable order so the HUD and stat pipeline agree.
pub fn active(weapons: &[Weapon], passives: &[Passive]) -> Vec<BuildSynergy> {
    let mut result = Vec::with_capacity(11);
    let has = |a, b| owns(weapons, a) && owns(weapons, b);

    if has(WeaponKind::Aura, WeaponKind::Orbit) {
        result.push(BuildSynergy::Frontline);
    }
    if has(WeaponKind::Pistol, WeaponKind::Knife) {
        result.push(BuildSynergy::Precision);
    }
    if has(WeaponKind::Lightning, WeaponKind::Boomerang) {
        result.push(BuildSynergy::Tempest);
    }
    if has(WeaponKind::Mine, WeaponKind::Shotgun) {
        result.push(BuildSynergy::Demolition);
    }
    if has(WeaponKind::Pistol, WeaponKind::Boomerang)
        && passive_level(passives, PassiveKind::Luck) >= 2
    {
        result.push(BuildSynergy::Ranger);
    }
    if has(WeaponKind::Orbit, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Area) >= 2
    {
        result.push(BuildSynergy::Arcane);
    }
    if has(WeaponKind::Aura, WeaponKind::Mine) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::Warden);
    }
    if has(WeaponKind::Knife, WeaponKind::Shotgun)
        && passive_level(passives, PassiveKind::Might) >= 2
    {
        result.push(BuildSynergy::Reaper);
    }
    if passive_level(passives, PassiveKind::Magnet) >= 3
        && passive_level(passives, PassiveKind::Luck) >= 3
    {
        result.push(BuildSynergy::Collector);
    }
    if weapons.len() >= 5 {
        result.push(BuildSynergy::Arsenal);
    }
    if weapons.iter().filter(|weapon| weapon.evolved).count() >= 2 {
        result.push(BuildSynergy::Ascended);
    }
    if owns(weapons, WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Cooldown) >= 2 {
        result.push(BuildSynergy::ChronoMaster);
    }
    if owns(weapons, WeaponKind::Lightning) && passive_level(passives, PassiveKind::Area) >= 3 {
        result.push(BuildSynergy::Overload);
    }
    if has(WeaponKind::Pistol, WeaponKind::Shotgun)
        && passive_level(passives, PassiveKind::Might) >= 2
    {
        result.push(BuildSynergy::Ballistics);
    }
    if has(WeaponKind::Aura, WeaponKind::Orbit) && passive_level(passives, PassiveKind::Armor) >= 2
    {
        result.push(BuildSynergy::FrostGuard);
    }
    if has(WeaponKind::Knife, WeaponKind::Boomerang)
        && passive_level(passives, PassiveKind::Haste) >= 2
    {
        result.push(BuildSynergy::StormDancer);
    }
    if has(WeaponKind::Mine, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Area) >= 2
    {
        result.push(BuildSynergy::Minefield);
    }
    if has(WeaponKind::Aura, WeaponKind::Shotgun)
        && passive_level(passives, PassiveKind::Armor) >= 2
    {
        result.push(BuildSynergy::VanguardCore);
    }
    if has(WeaponKind::Pistol, WeaponKind::Mine) && passive_level(passives, PassiveKind::Luck) >= 2
    {
        result.push(BuildSynergy::SniperNest);
    }
    if has(WeaponKind::Boomerang, WeaponKind::Shotgun)
        && passive_level(passives, PassiveKind::Haste) >= 2
    {
        result.push(BuildSynergy::Blitzkrieg);
    }
    if has(WeaponKind::Orbit, WeaponKind::Mine) && passive_level(passives, PassiveKind::Area) >= 2 {
        result.push(BuildSynergy::PlasmaGrid);
    }
    if has(WeaponKind::Knife, WeaponKind::Aura)
        && passive_level(passives, PassiveKind::Cooldown) >= 2
    {
        result.push(BuildSynergy::ShadowBlades);
    }
    if has(WeaponKind::Lightning, WeaponKind::Pistol)
        && passive_level(passives, PassiveKind::Might) >= 2
    {
        result.push(BuildSynergy::VoltSurge);
    }
    if passive_level(passives, PassiveKind::Armor) >= 3
        && passive_level(passives, PassiveKind::Regen) >= 3
    {
        result.push(BuildSynergy::IronBastion);
    }
    if passive_level(passives, PassiveKind::Cooldown) >= 3
        && passive_level(passives, PassiveKind::Luck) >= 3
    {
        result.push(BuildSynergy::HyperFocus);
    }
    if weapons.len() >= 6 {
        result.push(BuildSynergy::GrandArsenal);
    }
    if weapons.iter().filter(|weapon| weapon.evolved).count() >= 3 {
        result.push(BuildSynergy::TriadMaster);
    }
    result
}

/// Apply the build bonuses after character, meta and passive stats are calculated.
pub fn apply(weapons: &[Weapon], passives: &[Passive], stats: &mut Stats) {
    for synergy in active(weapons, passives) {
        synergy.apply(stats);
    }
}

/// A second layer of buildcraft: specific relic pairs resonate when carried together.
/// Resonances are derived from the run's relic inventory and are never serialized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelicResonance {
    Bloodfire,
    Colossus,
    Timefracture,
    GoldenAge,
    LeviathanOath,
    BloodMoonRitual,
    PrismaticStorm,
    ArcaneChronology,
    EternalAegis,
    ChronoParadox,
    VoidStorm,
    ObsidianFrost,
    AbyssalPrism,
    TempestCore,
    AetherBlood,
    RunicGale,
    StarVenom,
    AstralIron,
    SolarShadow,
    ArcaneTitan,
    VoidAether,
    ThunderGale,
    FrostStar,
    ObsidianIron,
    SolarSunfire,
    ChronoArcane,
}

impl RelicResonance {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bloodfire => "Кровавое пламя",
            Self::Colossus => "Титанический бастион",
            Self::Timefracture => "Разлом времени",
            Self::GoldenAge => "Золотой век",
            Self::LeviathanOath => "Клятва левиафана",
            Self::BloodMoonRitual => "Ритуал кровавой луны",
            Self::PrismaticStorm => "Призматическая буря",
            Self::ArcaneChronology => "Хроника арканы",
            Self::EternalAegis => "Вечная эгида",
            Self::ChronoParadox => "Парадокс времени",
            Self::VoidStorm => "Буря пустоты",
            Self::ObsidianFrost => "Обсидиановый лёд",
            Self::AbyssalPrism => "Призма бездны",
            Self::TempestCore => "Ядро бури",
            Self::AetherBlood => "Эфирная кровь",
            Self::RunicGale => "Рунический шквал",
            Self::StarVenom => "Звёздный яд",
            Self::AstralIron => "Астральное железо",
            Self::SolarShadow => "Солнечная тень",
            Self::ArcaneTitan => "Титановая аркана",
            Self::VoidAether => "Эфирная пустота",
            Self::ThunderGale => "Грозовой шквал",
            Self::FrostStar => "Звёздный мороз",
            Self::ObsidianIron => "Обсидиановая броня",
            Self::SolarSunfire => "Солнечное пламя",
            Self::ChronoArcane => "Хроно-аркана",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Bloodfire => "+8% мощи, +0.5 HP/с, +10 максимального HP",
            Self::Colossus => "+1 броня, +18 максимального HP, +8% скорости",
            Self::Timefracture => "-7% перезарядки, +12% площади",
            Self::GoldenAge => "+18% жадности, +10% удачи, +4% мощи",
            Self::LeviathanOath => "+1 броня, +20 максимального HP, +8% площади",
            Self::BloodMoonRitual => "+8% крит. шанса, +8% мощи, +0.4 HP/с",
            Self::PrismaticStorm => "+12% мощи, -8% перезарядки, +8% крит. шанса",
            Self::ArcaneChronology => "-8% перезарядки, +12% удачи, +12% площади",
            Self::EternalAegis => "+2 брони, +25 макс. HP, +0,6 HP/с",
            Self::ChronoParadox => "-10% перезарядки, +14% удачи, +10 скорости",
            Self::VoidStorm => "+14% мощи, +14% площади, +8% крита",
            Self::ObsidianFrost => "+2 брони, +12% мощи, +12% площади",
            Self::AbyssalPrism => "+20% площади, -6% перезарядки, +10% мощи",
            Self::TempestCore => "-10% перезарядки, +12% крита, +16 скорости",
            Self::AetherBlood => "+12% мощи, +12% площади, +0,4 HP/с",
            Self::RunicGale => "+2 брони, +20 скорости, -4% перезарядки",
            Self::StarVenom => "+12% крита, +14% удачи, +8% мощи",
            Self::AstralIron => "+25 макс. HP, +1,5 брони, +20% магнита",
            Self::SolarShadow => "+14% мощи, +16 скорости, +8% крита",
            Self::ArcaneTitan => "-8% перезарядки, +20 макс. HP, +1 броня",
            Self::VoidAether => "+20% площади, +10% мощи, +6% крита",
            Self::ThunderGale => "+24 скорости, -8% перезарядки, +8% крита",
            Self::FrostStar => "+1,5 брони, +16% площади, +10% удачи",
            Self::ObsidianIron => "+2 брони, +20 макс. HP, +12% мощи",
            Self::SolarSunfire => "+16% мощи, +1,5 брони, +0,5 HP/с",
            Self::ChronoArcane => "-12% перезарядки, +15% удачи",
        }
    }

    fn apply(self, stats: &mut Stats) {
        match self {
            Self::Bloodfire => {
                stats.might += 0.08;
                stats.regen += 0.5;
                stats.max_hp += 10.0;
            }
            Self::Colossus => {
                stats.armor += 1.0;
                stats.max_hp += 18.0;
                stats.move_speed += 18.0;
            }
            Self::Timefracture => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.area += 0.12;
            }
            Self::GoldenAge => {
                stats.greed += 0.18;
                stats.luck += 0.10;
                stats.might += 0.04;
            }
            Self::LeviathanOath => {
                stats.armor += 1.0;
                stats.max_hp += 20.0;
                stats.area += 0.08;
            }
            Self::BloodMoonRitual => {
                stats.crit_chance += 0.08;
                stats.might += 0.08;
                stats.regen += 0.4;
            }
            Self::PrismaticStorm => {
                stats.might += 0.12;
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
            }
            Self::ArcaneChronology => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.luck += 0.12;
                stats.area += 0.12;
            }
            Self::EternalAegis => {
                stats.armor += 2.0;
                stats.max_hp += 25.0;
                stats.regen += 0.6;
            }
            Self::ChronoParadox => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.40);
                stats.luck += 0.14;
                stats.move_speed += 10.0;
            }
            Self::VoidStorm => {
                stats.might += 0.14;
                stats.area += 0.14;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
            }
            Self::ObsidianFrost => {
                stats.armor += 2.0;
                stats.might += 0.12;
                stats.area += 0.12;
            }
            Self::AbyssalPrism => {
                stats.area += 0.20;
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.might += 0.10;
            }
            Self::TempestCore => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.40);
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.move_speed += 16.0;
            }
            Self::AetherBlood => {
                stats.might += 0.12;
                stats.area += 0.12;
                stats.regen += 0.4;
            }
            Self::RunicGale => {
                stats.armor += 2.0;
                stats.move_speed += 20.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
            }
            Self::StarVenom => {
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.luck += 0.14;
                stats.might += 0.08;
            }
            Self::AstralIron => {
                stats.max_hp += 25.0;
                stats.armor += 1.5;
                stats.magnet += 0.20;
            }
            Self::SolarShadow => {
                stats.might += 0.14;
                stats.move_speed += 16.0;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
            }
            Self::ArcaneTitan => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.max_hp += 20.0;
                stats.armor += 1.0;
            }
            Self::VoidAether => {
                stats.area += 0.20;
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
            }
            Self::ThunderGale => {
                stats.move_speed += 24.0;
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
            }
            Self::FrostStar => {
                stats.armor += 1.5;
                stats.area += 0.16;
                stats.luck += 0.10;
            }
            Self::ObsidianIron => {
                stats.armor += 2.0;
                stats.max_hp += 20.0;
                stats.might += 0.12;
            }
            Self::SolarSunfire => {
                stats.might += 0.16;
                stats.armor += 1.5;
                stats.regen += 0.5;
            }
            Self::ChronoArcane => {
                stats.cooldown = (stats.cooldown - 0.12).max(0.40);
                stats.luck += 0.15;
            }
        }
    }
}

pub fn active_relic_resonances(relics: &[RelicKind]) -> Vec<RelicResonance> {
    let has = |kind| relics.contains(&kind);
    let mut result = Vec::with_capacity(6);
    if has(RelicKind::EmberCore) && has(RelicKind::BloodChalice) {
        result.push(RelicResonance::Bloodfire);
    }
    if has(RelicKind::BastionSigil) && has(RelicKind::TitanHeart) {
        result.push(RelicResonance::Colossus);
    }
    if has(RelicKind::ChronoGear) && has(RelicKind::VoidPrism) {
        result.push(RelicResonance::Timefracture);
    }
    if has(RelicKind::FortuneDie) && has(RelicKind::GoldScarab) {
        result.push(RelicResonance::GoldenAge);
    }
    if has(RelicKind::LeviathanScale) && has(RelicKind::RiftCompass) {
        result.push(RelicResonance::LeviathanOath);
    }
    if has(RelicKind::PhoenixAsh) && has(RelicKind::BloodMoonIdol) {
        result.push(RelicResonance::BloodMoonRitual);
    }
    if has(RelicKind::PrismaticShard) && has(RelicKind::StormCapacitor) {
        result.push(RelicResonance::PrismaticStorm);
    }
    if has(RelicKind::ChronoGear) && has(RelicKind::PrismaticShard) {
        result.push(RelicResonance::ArcaneChronology);
    }
    if has(RelicKind::SolarAegis) && has(RelicKind::BastionSigil) {
        result.push(RelicResonance::EternalAegis);
    }
    if has(RelicKind::ChronoPendulum) && has(RelicKind::ChronoGear) {
        result.push(RelicResonance::ChronoParadox);
    }
    if has(RelicKind::VoidHeart) && has(RelicKind::ThunderEmblem) {
        result.push(RelicResonance::VoidStorm);
    }
    if has(RelicKind::FrostCrystal) && has(RelicKind::ObsidianShard) {
        result.push(RelicResonance::ObsidianFrost);
    }
    if has(RelicKind::VoidHeart) && has(RelicKind::VoidPrism) {
        result.push(RelicResonance::AbyssalPrism);
    }
    if has(RelicKind::ThunderEmblem) && has(RelicKind::StormCapacitor) {
        result.push(RelicResonance::TempestCore);
    }
    if has(RelicKind::AetherLens) && has(RelicKind::CrimsonFang) {
        result.push(RelicResonance::AetherBlood);
    }
    if has(RelicKind::RunicPlate) && has(RelicKind::GaleBoots) {
        result.push(RelicResonance::RunicGale);
    }
    if has(RelicKind::StarlightOrb) && has(RelicKind::VenomVial) {
        result.push(RelicResonance::StarVenom);
    }
    if has(RelicKind::AstralCompass) && has(RelicKind::IronHeart) {
        result.push(RelicResonance::AstralIron);
    }
    if has(RelicKind::SunfireCore) && has(RelicKind::ShadowCloak) {
        result.push(RelicResonance::SolarShadow);
    }
    if has(RelicKind::ArcaneTome) && has(RelicKind::TitanCrest) {
        result.push(RelicResonance::ArcaneTitan);
    }
    if has(RelicKind::VoidHeart) && has(RelicKind::AetherLens) {
        result.push(RelicResonance::VoidAether);
    }
    if has(RelicKind::ThunderEmblem) && has(RelicKind::GaleBoots) {
        result.push(RelicResonance::ThunderGale);
    }
    if has(RelicKind::FrostCrystal) && has(RelicKind::StarlightOrb) {
        result.push(RelicResonance::FrostStar);
    }
    if has(RelicKind::ObsidianShard) && has(RelicKind::IronHeart) {
        result.push(RelicResonance::ObsidianIron);
    }
    if has(RelicKind::SolarAegis) && has(RelicKind::SunfireCore) {
        result.push(RelicResonance::SolarSunfire);
    }
    if has(RelicKind::ChronoPendulum) && has(RelicKind::ArcaneTome) {
        result.push(RelicResonance::ChronoArcane);
    }
    result
}

pub fn apply_relic_resonances(relics: &[RelicKind], stats: &mut Stats) {
    for resonance in active_relic_resonances(relics) {
        resonance.apply(stats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Weapon;

    #[test]
    fn relic_resonance_requires_both_matching_relics() {
        let relics = [RelicKind::EmberCore, RelicKind::BloodChalice];
        assert_eq!(
            active_relic_resonances(&relics),
            vec![RelicResonance::Bloodfire]
        );
        assert!(active_relic_resonances(&[RelicKind::EmberCore]).is_empty());
    }

    #[test]
    fn new_relic_pairs_unlock_their_resonances() {
        assert_eq!(
            active_relic_resonances(&[RelicKind::LeviathanScale, RelicKind::RiftCompass]),
            vec![RelicResonance::LeviathanOath]
        );
        assert_eq!(
            active_relic_resonances(&[RelicKind::PhoenixAsh, RelicKind::BloodMoonIdol]),
            vec![RelicResonance::BloodMoonRitual]
        );
    }

    #[test]
    fn relic_resonance_applies_stats_without_mutating_inventory() {
        let relics = [RelicKind::FortuneDie, RelicKind::GoldScarab];
        let mut stats = Stats::default();
        apply_relic_resonances(&relics, &mut stats);
        assert!(stats.greed > 1.0);
        assert!(stats.luck > 1.0);
        assert_eq!(relics.len(), 2);
    }

    #[test]
    fn precision_synergy_requires_both_weapons() {
        let weapons = vec![
            Weapon::new(WeaponKind::Pistol),
            Weapon::new(WeaponKind::Knife),
        ];
        assert!(active(&weapons, &[]).contains(&BuildSynergy::Precision));
    }

    #[test]
    fn collector_requires_both_passives_at_threshold() {
        let passives = vec![
            Passive {
                kind: PassiveKind::Magnet,
                level: 3,
            },
            Passive {
                kind: PassiveKind::Luck,
                level: 3,
            },
        ];
        assert!(active(&[], &passives).contains(&BuildSynergy::Collector));
    }

    #[test]
    fn bonuses_are_applied_without_changing_base_build() {
        let weapons = vec![
            Weapon::new(WeaponKind::Pistol),
            Weapon::new(WeaponKind::Knife),
        ];
        let mut stats = Stats::default();
        apply(&weapons, &[], &mut stats);
        assert!(stats.might > 1.0);
        assert!(stats.crit_chance > 0.05);
    }

    #[test]
    fn v524_synergies_and_resonances_activate() {
        let weapons = vec![Weapon::new(WeaponKind::Boomerang)];
        let passives = vec![Passive {
            kind: PassiveKind::Cooldown,
            level: 2,
        }];
        assert!(active(&weapons, &passives).contains(&BuildSynergy::ChronoMaster));
        let relics = [RelicKind::PrismaticShard, RelicKind::StormCapacitor];
        assert_eq!(
            active_relic_resonances(&relics),
            vec![RelicResonance::PrismaticStorm]
        );
    }
}
