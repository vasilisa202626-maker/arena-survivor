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
    DualPistol,
    HeavyShotgun,
    OrbitBastion,
    SolarAura,
    PhantomKnife,
    StormCaller,
    CycloneReturn,
    BlastMaster,
    KineticCore,
    SiegeWall,
    StaticField,
    RazorWind,
    ArcanePulse,
    ShockTactics,
    ThunderShot,
    MagneticStorm,
    FortressHeart,
    SupremeCrit,
    SevenArms,
    AscendedQuad,
    SolarisTactic1,
    VoidbornTactic2,
    ChronoTactic3,
    StormTactic4,
    FrostTactic5,
    EmberTactic6,
    VerdantTactic7,
    ObsidianTactic8,
    AstralTactic9,
    AetherTactic10,
    AbyssalTactic11,
    RadiantTactic12,
    RunicTactic13,
    PrimalTactic14,
    ApexTactic15,
    CrimsonTactic16,
    LunarTactic17,
    SpectralTactic18,
    TitanTactic19,
    NexusTactic20,
    SolarisTactic21,
    VoidbornTactic22,
    ChronoTactic23,
    StormTactic24,
    FrostTactic25,
    EmberTactic26,
    VerdantTactic27,
    ObsidianTactic28,
    AstralTactic29,
    AetherTactic30,
    AbyssalTactic31,
    RadiantTactic32,
    RunicTactic33,
    PrimalTactic34,
    ApexTactic35,
    CrimsonTactic36,
    LunarTactic37,
    SpectralTactic38,
    TitanTactic39,
    NexusTactic40,
    SolarisTactic41,
    VoidbornTactic42,
    ChronoTactic43,
    StormTactic44,
    FrostTactic45,
    EmberTactic46,
    VerdantTactic47,
    ObsidianTactic48,
    AstralTactic49,
    AetherTactic50,
    AbyssalTactic51,
    RadiantTactic52,
    RunicTactic53,
    PrimalTactic54,
    ApexTactic55,
    CrimsonTactic56,
    LunarTactic57,
    SpectralTactic58,
    TitanTactic59,
    NexusTactic60,
    SolarisTactic61,
    VoidbornTactic62,
    ChronoTactic63,
    StormTactic64,
    FrostTactic65,
    EmberTactic66,
    VerdantTactic67,
    ObsidianTactic68,
    AstralTactic69,
    AetherTactic70,
    AbyssalTactic71,
    RadiantTactic72,
    RunicTactic73,
    PrimalTactic74,
    ApexTactic75,
    CrimsonTactic76,
    LunarTactic77,
    SpectralTactic78,
    TitanTactic79,
    NexusTactic80,
    SolarisTactic81,
    VoidbornTactic82,
    ChronoTactic83,
    StormTactic84,
    FrostTactic85,
    EmberTactic86,
    VerdantTactic87,
    ObsidianTactic88,
    AstralTactic89,
    AetherTactic90,
    AbyssalTactic91,
    RadiantTactic92,
    RunicTactic93,
    PrimalTactic94,
    ApexTactic95,
    CrimsonTactic96,
    LunarTactic97,
    SpectralTactic98,
    TitanTactic99,
    NexusTactic100,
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
            Self::DualPistol => "Двойной калибр",
            Self::HeavyShotgun => "Тяжёлый картечник",
            Self::OrbitBastion => "Орбитальный оплот",
            Self::SolarAura => "Солнечная аура",
            Self::PhantomKnife => "Призрачный клинок",
            Self::StormCaller => "Призыватель бури",
            Self::CycloneReturn => "Возврат циклона",
            Self::BlastMaster => "Мастер подрыва",
            Self::KineticCore => "Кинетическое ядро",
            Self::SiegeWall => "Осадная стена",
            Self::StaticField => "Статическое поле",
            Self::RazorWind => "Бритвенный ветер",
            Self::ArcanePulse => "Тайный импульс",
            Self::ShockTactics => "Шоковая тактика",
            Self::ThunderShot => "Грозовой залп",
            Self::MagneticStorm => "Магнитная буря",
            Self::FortressHeart => "Сердце крепости",
            Self::SupremeCrit => "Абсолютный крит",
            Self::SevenArms => "Семь клинков",
            Self::AscendedQuad => "Квадро-вознесение",
            Self::SolarisTactic1 => "Солярис тактика #1",
            Self::VoidbornTactic2 => "Пустотный тактика #2",
            Self::ChronoTactic3 => "Хроно тактика #3",
            Self::StormTactic4 => "Грозовой тактика #4",
            Self::FrostTactic5 => "Ледяной тактика #5",
            Self::EmberTactic6 => "Пылающий тактика #6",
            Self::VerdantTactic7 => "Изумрудный тактика #7",
            Self::ObsidianTactic8 => "Обсидиановый тактика #8",
            Self::AstralTactic9 => "Астральный тактика #9",
            Self::AetherTactic10 => "Эфирный тактика #10",
            Self::AbyssalTactic11 => "Бездны тактика #11",
            Self::RadiantTactic12 => "Лучистый тактика #12",
            Self::RunicTactic13 => "Рунический тактика #13",
            Self::PrimalTactic14 => "Первородный тактика #14",
            Self::ApexTactic15 => "Вершинный тактика #15",
            Self::CrimsonTactic16 => "Багровый тактика #16",
            Self::LunarTactic17 => "Лунный тактика #17",
            Self::SpectralTactic18 => "Призрачный тактика #18",
            Self::TitanTactic19 => "Титанический тактика #19",
            Self::NexusTactic20 => "Нексусный тактика #20",
            Self::SolarisTactic21 => "Солярис тактика #21",
            Self::VoidbornTactic22 => "Пустотный тактика #22",
            Self::ChronoTactic23 => "Хроно тактика #23",
            Self::StormTactic24 => "Грозовой тактика #24",
            Self::FrostTactic25 => "Ледяной тактика #25",
            Self::EmberTactic26 => "Пылающий тактика #26",
            Self::VerdantTactic27 => "Изумрудный тактика #27",
            Self::ObsidianTactic28 => "Обсидиановый тактика #28",
            Self::AstralTactic29 => "Астральный тактика #29",
            Self::AetherTactic30 => "Эфирный тактика #30",
            Self::AbyssalTactic31 => "Бездны тактика #31",
            Self::RadiantTactic32 => "Лучистый тактика #32",
            Self::RunicTactic33 => "Рунический тактика #33",
            Self::PrimalTactic34 => "Первородный тактика #34",
            Self::ApexTactic35 => "Вершинный тактика #35",
            Self::CrimsonTactic36 => "Багровый тактика #36",
            Self::LunarTactic37 => "Лунный тактика #37",
            Self::SpectralTactic38 => "Призрачный тактика #38",
            Self::TitanTactic39 => "Титанический тактика #39",
            Self::NexusTactic40 => "Нексусный тактика #40",
            Self::SolarisTactic41 => "Солярис тактика #41",
            Self::VoidbornTactic42 => "Пустотный тактика #42",
            Self::ChronoTactic43 => "Хроно тактика #43",
            Self::StormTactic44 => "Грозовой тактика #44",
            Self::FrostTactic45 => "Ледяной тактика #45",
            Self::EmberTactic46 => "Пылающий тактика #46",
            Self::VerdantTactic47 => "Изумрудный тактика #47",
            Self::ObsidianTactic48 => "Обсидиановый тактика #48",
            Self::AstralTactic49 => "Астральный тактика #49",
            Self::AetherTactic50 => "Эфирный тактика #50",
            Self::AbyssalTactic51 => "Бездны тактика #51",
            Self::RadiantTactic52 => "Лучистый тактика #52",
            Self::RunicTactic53 => "Рунический тактика #53",
            Self::PrimalTactic54 => "Первородный тактика #54",
            Self::ApexTactic55 => "Вершинный тактика #55",
            Self::CrimsonTactic56 => "Багровый тактика #56",
            Self::LunarTactic57 => "Лунный тактика #57",
            Self::SpectralTactic58 => "Призрачный тактика #58",
            Self::TitanTactic59 => "Титанический тактика #59",
            Self::NexusTactic60 => "Нексусный тактика #60",
            Self::SolarisTactic61 => "Солярис тактика #61",
            Self::VoidbornTactic62 => "Пустотный тактика #62",
            Self::ChronoTactic63 => "Хроно тактика #63",
            Self::StormTactic64 => "Грозовой тактика #64",
            Self::FrostTactic65 => "Ледяной тактика #65",
            Self::EmberTactic66 => "Пылающий тактика #66",
            Self::VerdantTactic67 => "Изумрудный тактика #67",
            Self::ObsidianTactic68 => "Обсидиановый тактика #68",
            Self::AstralTactic69 => "Астральный тактика #69",
            Self::AetherTactic70 => "Эфирный тактика #70",
            Self::AbyssalTactic71 => "Бездны тактика #71",
            Self::RadiantTactic72 => "Лучистый тактика #72",
            Self::RunicTactic73 => "Рунический тактика #73",
            Self::PrimalTactic74 => "Первородный тактика #74",
            Self::ApexTactic75 => "Вершинный тактика #75",
            Self::CrimsonTactic76 => "Багровый тактика #76",
            Self::LunarTactic77 => "Лунный тактика #77",
            Self::SpectralTactic78 => "Призрачный тактика #78",
            Self::TitanTactic79 => "Титанический тактика #79",
            Self::NexusTactic80 => "Нексусный тактика #80",
            Self::SolarisTactic81 => "Солярис тактика #81",
            Self::VoidbornTactic82 => "Пустотный тактика #82",
            Self::ChronoTactic83 => "Хроно тактика #83",
            Self::StormTactic84 => "Грозовой тактика #84",
            Self::FrostTactic85 => "Ледяной тактика #85",
            Self::EmberTactic86 => "Пылающий тактика #86",
            Self::VerdantTactic87 => "Изумрудный тактика #87",
            Self::ObsidianTactic88 => "Обсидиановый тактика #88",
            Self::AstralTactic89 => "Астральный тактика #89",
            Self::AetherTactic90 => "Эфирный тактика #90",
            Self::AbyssalTactic91 => "Бездны тактика #91",
            Self::RadiantTactic92 => "Лучистый тактика #92",
            Self::RunicTactic93 => "Рунический тактика #93",
            Self::PrimalTactic94 => "Первородный тактика #94",
            Self::ApexTactic95 => "Вершинный тактика #95",
            Self::CrimsonTactic96 => "Багровый тактика #96",
            Self::LunarTactic97 => "Лунный тактика #97",
            Self::SpectralTactic98 => "Призрачный тактика #98",
            Self::TitanTactic99 => "Титанический тактика #99",
            Self::NexusTactic100 => "Нексусный тактика #100",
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
            Self::DualPistol => "Пистолет + Удача III: +12% крита, +10% мощи",
            Self::HeavyShotgun => "Дробовик + Мощь III: +16% мощи, +10% площади",
            Self::OrbitBastion => "Орбиты + Броня III: +2 брони, +16 макс. HP",
            Self::SolarAura => "Аура + Регенерация III: +0,8 HP/с, +15% площади",
            Self::PhantomKnife => "Ножи + Скорость III: +24 скорости, +10% крита",
            Self::StormCaller => "Молния + Перезарядка III: -10% перезарядки, +12% мощи",
            Self::CycloneReturn => "Бумеранг + Магнит III: +30% магнита, +12% площади",
            Self::BlastMaster => "Мины + Площадь III: +22% площади, +12% мощи",
            Self::KineticCore => "Пистолет + Бумеранг + Скорость II: +18 скорости, +8% крита",
            Self::SiegeWall => "Дробовик + Орбиты + Броня II: +1,5 брони, +12% мощи",
            Self::StaticField => "Аура + Молния + Площадь II: +18% площади, +10% мощи",
            Self::RazorWind => "Ножи + Мины + Удача II: +10% крита, +12% удачи",
            Self::ArcanePulse => {
                "Орбиты + Бумеранг + Перезарядка II: -8% перезарядки, +12% площади"
            }
            Self::ShockTactics => "Пистолет + Аура + Регенерация II: +0,6 HP/с, +10% мощи",
            Self::ThunderShot => "Дробовик + Молния + Мощь II: +14% мощи, +8% крита",
            Self::MagneticStorm => "Молния + Мины + Магнит II: +25% магнита, +14% площади",
            Self::FortressHeart => "Броня IV + Регенерация IV: +2,5 брони, +25 макс. HP",
            Self::SupremeCrit => "Мощь IV + Удача IV: +15% крита, +15% мощи",
            Self::SevenArms => "7 видов оружия: +15% мощи, -8% перезарядки",
            Self::AscendedQuad => "4 эволюции: +20% мощи, +18% площади",
            Self::SolarisTactic1 => "Pistol + Might 2+: +10% мощи, +5% крита",
            Self::VoidbornTactic2 => "Whip + Regen 3+: +10% мощи, +5% крита",
            Self::ChronoTactic3 => "Garlic + Speed 4+: +10% мощи, +5% крита",
            Self::StormTactic4 => "Orb + Greed 5+: +10% мощи, +5% крита",
            Self::FrostTactic5 => "Wand + MaxHp 2+: +10% мощи, +5% крита",
            Self::EmberTactic6 => "Shotgun + Area 3+: +10% мощи, +5% крита",
            Self::VerdantTactic7 => "Katana + Luck 4+: +10% мощи, +5% крита",
            Self::ObsidianTactic8 => "Boomerang + Armor 5+: +10% мощи, +5% крита",
            Self::AstralTactic9 => "Pistol + Cooldown 2+: +10% мощи, +5% крита",
            Self::AetherTactic10 => "Whip + Magnet 3+: +10% мощи, +5% крита",
            Self::AbyssalTactic11 => "Garlic + Might 4+: +10% мощи, +5% крита",
            Self::RadiantTactic12 => "Orb + Regen 5+: +10% мощи, +5% крита",
            Self::RunicTactic13 => "Wand + Speed 2+: +10% мощи, +5% крита",
            Self::PrimalTactic14 => "Shotgun + Greed 3+: +10% мощи, +5% крита",
            Self::ApexTactic15 => "Katana + MaxHp 4+: +10% мощи, +5% крита",
            Self::CrimsonTactic16 => "Boomerang + Area 5+: +10% мощи, +5% крита",
            Self::LunarTactic17 => "Pistol + Luck 2+: +10% мощи, +5% крита",
            Self::SpectralTactic18 => "Whip + Armor 3+: +10% мощи, +5% крита",
            Self::TitanTactic19 => "Garlic + Cooldown 4+: +10% мощи, +5% крита",
            Self::NexusTactic20 => "Orb + Magnet 5+: +10% мощи, +5% крита",
            Self::SolarisTactic21 => "Wand + Might 2+: +10% мощи, +5% крита",
            Self::VoidbornTactic22 => "Shotgun + Regen 3+: +10% мощи, +5% крита",
            Self::ChronoTactic23 => "Katana + Speed 4+: +10% мощи, +5% крита",
            Self::StormTactic24 => "Boomerang + Greed 5+: +10% мощи, +5% крита",
            Self::FrostTactic25 => "Pistol + MaxHp 2+: +10% мощи, +5% крита",
            Self::EmberTactic26 => "Whip + Area 3+: +10% мощи, +5% крита",
            Self::VerdantTactic27 => "Garlic + Luck 4+: +10% мощи, +5% крита",
            Self::ObsidianTactic28 => "Orb + Armor 5+: +10% мощи, +5% крита",
            Self::AstralTactic29 => "Wand + Cooldown 2+: +10% мощи, +5% крита",
            Self::AetherTactic30 => "Shotgun + Magnet 3+: +10% мощи, +5% крита",
            Self::AbyssalTactic31 => "Katana + Might 4+: +10% мощи, +5% крита",
            Self::RadiantTactic32 => "Boomerang + Regen 5+: +10% мощи, +5% крита",
            Self::RunicTactic33 => "Pistol + Speed 2+: +10% мощи, +5% крита",
            Self::PrimalTactic34 => "Whip + Greed 3+: +10% мощи, +5% крита",
            Self::ApexTactic35 => "Garlic + MaxHp 4+: +10% мощи, +5% крита",
            Self::CrimsonTactic36 => "Orb + Area 5+: +10% мощи, +5% крита",
            Self::LunarTactic37 => "Wand + Luck 2+: +10% мощи, +5% крита",
            Self::SpectralTactic38 => "Shotgun + Armor 3+: +10% мощи, +5% крита",
            Self::TitanTactic39 => "Katana + Cooldown 4+: +10% мощи, +5% крита",
            Self::NexusTactic40 => "Boomerang + Magnet 5+: +10% мощи, +5% крита",
            Self::SolarisTactic41 => "Pistol + Might 2+: +10% мощи, +5% крита",
            Self::VoidbornTactic42 => "Whip + Regen 3+: +10% мощи, +5% крита",
            Self::ChronoTactic43 => "Garlic + Speed 4+: +10% мощи, +5% крита",
            Self::StormTactic44 => "Orb + Greed 5+: +10% мощи, +5% крита",
            Self::FrostTactic45 => "Wand + MaxHp 2+: +10% мощи, +5% крита",
            Self::EmberTactic46 => "Shotgun + Area 3+: +10% мощи, +5% крита",
            Self::VerdantTactic47 => "Katana + Luck 4+: +10% мощи, +5% крита",
            Self::ObsidianTactic48 => "Boomerang + Armor 5+: +10% мощи, +5% крита",
            Self::AstralTactic49 => "Pistol + Cooldown 2+: +10% мощи, +5% крита",
            Self::AetherTactic50 => "Whip + Magnet 3+: +10% мощи, +5% крита",
            Self::AbyssalTactic51 => "Garlic + Might 4+: +10% мощи, +5% крита",
            Self::RadiantTactic52 => "Orb + Regen 5+: +10% мощи, +5% крита",
            Self::RunicTactic53 => "Wand + Speed 2+: +10% мощи, +5% крита",
            Self::PrimalTactic54 => "Shotgun + Greed 3+: +10% мощи, +5% крита",
            Self::ApexTactic55 => "Katana + MaxHp 4+: +10% мощи, +5% крита",
            Self::CrimsonTactic56 => "Boomerang + Area 5+: +10% мощи, +5% крита",
            Self::LunarTactic57 => "Pistol + Luck 2+: +10% мощи, +5% крита",
            Self::SpectralTactic58 => "Whip + Armor 3+: +10% мощи, +5% крита",
            Self::TitanTactic59 => "Garlic + Cooldown 4+: +10% мощи, +5% крита",
            Self::NexusTactic60 => "Orb + Magnet 5+: +10% мощи, +5% крита",
            Self::SolarisTactic61 => "Wand + Might 2+: +10% мощи, +5% крита",
            Self::VoidbornTactic62 => "Shotgun + Regen 3+: +10% мощи, +5% крита",
            Self::ChronoTactic63 => "Katana + Speed 4+: +10% мощи, +5% крита",
            Self::StormTactic64 => "Boomerang + Greed 5+: +10% мощи, +5% крита",
            Self::FrostTactic65 => "Pistol + MaxHp 2+: +10% мощи, +5% крита",
            Self::EmberTactic66 => "Whip + Area 3+: +10% мощи, +5% крита",
            Self::VerdantTactic67 => "Garlic + Luck 4+: +10% мощи, +5% крита",
            Self::ObsidianTactic68 => "Orb + Armor 5+: +10% мощи, +5% крита",
            Self::AstralTactic69 => "Wand + Cooldown 2+: +10% мощи, +5% крита",
            Self::AetherTactic70 => "Shotgun + Magnet 3+: +10% мощи, +5% крита",
            Self::AbyssalTactic71 => "Katana + Might 4+: +10% мощи, +5% крита",
            Self::RadiantTactic72 => "Boomerang + Regen 5+: +10% мощи, +5% крита",
            Self::RunicTactic73 => "Pistol + Speed 2+: +10% мощи, +5% крита",
            Self::PrimalTactic74 => "Whip + Greed 3+: +10% мощи, +5% крита",
            Self::ApexTactic75 => "Garlic + MaxHp 4+: +10% мощи, +5% крита",
            Self::CrimsonTactic76 => "Orb + Area 5+: +10% мощи, +5% крита",
            Self::LunarTactic77 => "Wand + Luck 2+: +10% мощи, +5% крита",
            Self::SpectralTactic78 => "Shotgun + Armor 3+: +10% мощи, +5% крита",
            Self::TitanTactic79 => "Katana + Cooldown 4+: +10% мощи, +5% крита",
            Self::NexusTactic80 => "Boomerang + Magnet 5+: +10% мощи, +5% крита",
            Self::SolarisTactic81 => "Pistol + Might 2+: +10% мощи, +5% крита",
            Self::VoidbornTactic82 => "Whip + Regen 3+: +10% мощи, +5% крита",
            Self::ChronoTactic83 => "Garlic + Speed 4+: +10% мощи, +5% крита",
            Self::StormTactic84 => "Orb + Greed 5+: +10% мощи, +5% крита",
            Self::FrostTactic85 => "Wand + MaxHp 2+: +10% мощи, +5% крита",
            Self::EmberTactic86 => "Shotgun + Area 3+: +10% мощи, +5% крита",
            Self::VerdantTactic87 => "Katana + Luck 4+: +10% мощи, +5% крита",
            Self::ObsidianTactic88 => "Boomerang + Armor 5+: +10% мощи, +5% крита",
            Self::AstralTactic89 => "Pistol + Cooldown 2+: +10% мощи, +5% крита",
            Self::AetherTactic90 => "Whip + Magnet 3+: +10% мощи, +5% крита",
            Self::AbyssalTactic91 => "Garlic + Might 4+: +10% мощи, +5% крита",
            Self::RadiantTactic92 => "Orb + Regen 5+: +10% мощи, +5% крита",
            Self::RunicTactic93 => "Wand + Speed 2+: +10% мощи, +5% крита",
            Self::PrimalTactic94 => "Shotgun + Greed 3+: +10% мощи, +5% крита",
            Self::ApexTactic95 => "Katana + MaxHp 4+: +10% мощи, +5% крита",
            Self::CrimsonTactic96 => "Boomerang + Area 5+: +10% мощи, +5% крита",
            Self::LunarTactic97 => "Pistol + Luck 2+: +10% мощи, +5% крита",
            Self::SpectralTactic98 => "Whip + Armor 3+: +10% мощи, +5% крита",
            Self::TitanTactic99 => "Garlic + Cooldown 4+: +10% мощи, +5% крита",
            Self::NexusTactic100 => "Orb + Magnet 5+: +10% мощи, +5% крита",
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
            Self::DualPistol => {
                stats.crit_chance += 0.12;
                stats.might += 0.10;
            }
            Self::HeavyShotgun => {
                stats.might += 0.16;
                stats.area += 0.10;
            }
            Self::OrbitBastion => {
                stats.armor += 2.0;
                stats.max_hp += 16.0;
            }
            Self::SolarAura => {
                stats.regen += 0.8;
                stats.area += 0.15;
            }
            Self::PhantomKnife => {
                stats.move_speed += 24.0;
                stats.crit_chance += 0.10;
            }
            Self::StormCaller => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.42);
                stats.might += 0.12;
            }
            Self::CycloneReturn => {
                stats.magnet += 0.30;
                stats.area += 0.12;
            }
            Self::BlastMaster => {
                stats.area += 0.22;
                stats.might += 0.12;
            }
            Self::KineticCore => {
                stats.move_speed += 18.0;
                stats.crit_chance += 0.08;
            }
            Self::SiegeWall => {
                stats.armor += 1.5;
                stats.might += 0.12;
            }
            Self::StaticField => {
                stats.area += 0.18;
                stats.might += 0.10;
            }
            Self::RazorWind => {
                stats.crit_chance += 0.10;
                stats.luck += 0.12;
            }
            Self::ArcanePulse => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.area += 0.12;
            }
            Self::ShockTactics => {
                stats.regen += 0.6;
                stats.might += 0.10;
            }
            Self::ThunderShot => {
                stats.might += 0.14;
                stats.crit_chance += 0.08;
            }
            Self::MagneticStorm => {
                stats.magnet += 0.25;
                stats.area += 0.14;
            }
            Self::FortressHeart => {
                stats.armor += 2.5;
                stats.max_hp += 25.0;
            }
            Self::SupremeCrit => {
                stats.crit_chance += 0.15;
                stats.might += 0.15;
            }
            Self::SevenArms => {
                stats.might += 0.15;
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
            }
            Self::AscendedQuad => {
                stats.might += 0.20;
                stats.area += 0.18;
            }
            Self::SolarisTactic1 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VoidbornTactic2 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ChronoTactic3 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormTactic4 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::FrostTactic5 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::EmberTactic6 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VerdantTactic7 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ObsidianTactic8 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AstralTactic9 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AetherTactic10 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AbyssalTactic11 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RadiantTactic12 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RunicTactic13 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::PrimalTactic14 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ApexTactic15 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::CrimsonTactic16 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::LunarTactic17 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SpectralTactic18 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::TitanTactic19 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::NexusTactic20 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SolarisTactic21 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VoidbornTactic22 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ChronoTactic23 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormTactic24 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::FrostTactic25 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::EmberTactic26 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VerdantTactic27 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ObsidianTactic28 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AstralTactic29 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AetherTactic30 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AbyssalTactic31 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RadiantTactic32 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RunicTactic33 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::PrimalTactic34 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ApexTactic35 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::CrimsonTactic36 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::LunarTactic37 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SpectralTactic38 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::TitanTactic39 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::NexusTactic40 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SolarisTactic41 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VoidbornTactic42 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ChronoTactic43 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormTactic44 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::FrostTactic45 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::EmberTactic46 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VerdantTactic47 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ObsidianTactic48 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AstralTactic49 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AetherTactic50 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AbyssalTactic51 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RadiantTactic52 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RunicTactic53 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::PrimalTactic54 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ApexTactic55 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::CrimsonTactic56 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::LunarTactic57 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SpectralTactic58 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::TitanTactic59 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::NexusTactic60 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SolarisTactic61 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VoidbornTactic62 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ChronoTactic63 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormTactic64 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::FrostTactic65 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::EmberTactic66 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VerdantTactic67 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ObsidianTactic68 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AstralTactic69 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AetherTactic70 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AbyssalTactic71 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RadiantTactic72 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RunicTactic73 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::PrimalTactic74 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ApexTactic75 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::CrimsonTactic76 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::LunarTactic77 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SpectralTactic78 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::TitanTactic79 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::NexusTactic80 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SolarisTactic81 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VoidbornTactic82 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ChronoTactic83 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormTactic84 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::FrostTactic85 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::EmberTactic86 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::VerdantTactic87 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ObsidianTactic88 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AstralTactic89 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AetherTactic90 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::AbyssalTactic91 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RadiantTactic92 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::RunicTactic93 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::PrimalTactic94 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::ApexTactic95 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::CrimsonTactic96 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::LunarTactic97 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::SpectralTactic98 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::TitanTactic99 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::NexusTactic100 => {
                stats.might += 0.10;
                stats.crit_chance += 0.05;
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
    let has_w = |w: WeaponKind| owns(weapons, w);

    if has(WeaponKind::Aura, WeaponKind::Lightning) {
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
    if has(WeaponKind::Lightning, WeaponKind::Lightning)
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
    if has(WeaponKind::Aura, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Armor) >= 2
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
    if has(WeaponKind::Lightning, WeaponKind::Mine)
        && passive_level(passives, PassiveKind::Area) >= 2
    {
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
    if owns(weapons, WeaponKind::Pistol) && passive_level(passives, PassiveKind::Luck) >= 3 {
        result.push(BuildSynergy::DualPistol);
    }
    if owns(weapons, WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Might) >= 3 {
        result.push(BuildSynergy::HeavyShotgun);
    }
    if owns(weapons, WeaponKind::Lightning) && passive_level(passives, PassiveKind::Armor) >= 3 {
        result.push(BuildSynergy::OrbitBastion);
    }
    if owns(weapons, WeaponKind::Aura) && passive_level(passives, PassiveKind::Regen) >= 3 {
        result.push(BuildSynergy::SolarAura);
    }
    if owns(weapons, WeaponKind::Knife) && passive_level(passives, PassiveKind::Haste) >= 3 {
        result.push(BuildSynergy::PhantomKnife);
    }
    if owns(weapons, WeaponKind::Lightning) && passive_level(passives, PassiveKind::Cooldown) >= 3 {
        result.push(BuildSynergy::StormCaller);
    }
    if owns(weapons, WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Magnet) >= 3 {
        result.push(BuildSynergy::CycloneReturn);
    }
    if owns(weapons, WeaponKind::Mine) && passive_level(passives, PassiveKind::Area) >= 3 {
        result.push(BuildSynergy::BlastMaster);
    }
    if has(WeaponKind::Pistol, WeaponKind::Boomerang)
        && passive_level(passives, PassiveKind::Haste) >= 2
    {
        result.push(BuildSynergy::KineticCore);
    }
    if has(WeaponKind::Shotgun, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Armor) >= 2
    {
        result.push(BuildSynergy::SiegeWall);
    }
    if has(WeaponKind::Aura, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Area) >= 2
    {
        result.push(BuildSynergy::StaticField);
    }
    if has(WeaponKind::Knife, WeaponKind::Mine) && passive_level(passives, PassiveKind::Luck) >= 2 {
        result.push(BuildSynergy::RazorWind);
    }
    if has(WeaponKind::Lightning, WeaponKind::Boomerang)
        && passive_level(passives, PassiveKind::Cooldown) >= 2
    {
        result.push(BuildSynergy::ArcanePulse);
    }
    if has(WeaponKind::Pistol, WeaponKind::Aura) && passive_level(passives, PassiveKind::Regen) >= 2
    {
        result.push(BuildSynergy::ShockTactics);
    }
    if has(WeaponKind::Shotgun, WeaponKind::Lightning)
        && passive_level(passives, PassiveKind::Might) >= 2
    {
        result.push(BuildSynergy::ThunderShot);
    }
    if has(WeaponKind::Lightning, WeaponKind::Mine)
        && passive_level(passives, PassiveKind::Magnet) >= 2
    {
        result.push(BuildSynergy::MagneticStorm);
    }
    if passive_level(passives, PassiveKind::Armor) >= 4
        && passive_level(passives, PassiveKind::Regen) >= 4
    {
        result.push(BuildSynergy::FortressHeart);
    }
    if passive_level(passives, PassiveKind::Might) >= 4
        && passive_level(passives, PassiveKind::Luck) >= 4
    {
        result.push(BuildSynergy::SupremeCrit);
    }
    if weapons.len() >= 7 {
        result.push(BuildSynergy::SevenArms);
    }
    if weapons.iter().filter(|weapon| weapon.evolved).count() >= 4 {
        result.push(BuildSynergy::AscendedQuad);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Might) >= 2 {
        result.push(BuildSynergy::SolarisTactic1);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Regen) >= 3 {
        result.push(BuildSynergy::VoidbornTactic2);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Haste) >= 4 {
        result.push(BuildSynergy::ChronoTactic3);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Luck) >= 5 {
        result.push(BuildSynergy::StormTactic4);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::FrostTactic5);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Area) >= 3 {
        result.push(BuildSynergy::EmberTactic6);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Luck) >= 4 {
        result.push(BuildSynergy::VerdantTactic7);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Armor) >= 5 {
        result.push(BuildSynergy::ObsidianTactic8);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Cooldown) >= 2 {
        result.push(BuildSynergy::AstralTactic9);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Magnet) >= 3 {
        result.push(BuildSynergy::AetherTactic10);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Might) >= 4 {
        result.push(BuildSynergy::AbyssalTactic11);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Regen) >= 5 {
        result.push(BuildSynergy::RadiantTactic12);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Haste) >= 2 {
        result.push(BuildSynergy::RunicTactic13);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Luck) >= 3 {
        result.push(BuildSynergy::PrimalTactic14);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Armor) >= 4 {
        result.push(BuildSynergy::ApexTactic15);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Area) >= 5 {
        result.push(BuildSynergy::CrimsonTactic16);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Luck) >= 2 {
        result.push(BuildSynergy::LunarTactic17);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Armor) >= 3 {
        result.push(BuildSynergy::SpectralTactic18);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Cooldown) >= 4 {
        result.push(BuildSynergy::TitanTactic19);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Magnet) >= 5 {
        result.push(BuildSynergy::NexusTactic20);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Might) >= 2 {
        result.push(BuildSynergy::SolarisTactic21);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Regen) >= 3 {
        result.push(BuildSynergy::VoidbornTactic22);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Haste) >= 4 {
        result.push(BuildSynergy::ChronoTactic23);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Luck) >= 5 {
        result.push(BuildSynergy::StormTactic24);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::FrostTactic25);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Area) >= 3 {
        result.push(BuildSynergy::EmberTactic26);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Luck) >= 4 {
        result.push(BuildSynergy::VerdantTactic27);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Armor) >= 5 {
        result.push(BuildSynergy::ObsidianTactic28);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Cooldown) >= 2 {
        result.push(BuildSynergy::AstralTactic29);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Magnet) >= 3 {
        result.push(BuildSynergy::AetherTactic30);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Might) >= 4 {
        result.push(BuildSynergy::AbyssalTactic31);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Regen) >= 5 {
        result.push(BuildSynergy::RadiantTactic32);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Haste) >= 2 {
        result.push(BuildSynergy::RunicTactic33);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Luck) >= 3 {
        result.push(BuildSynergy::PrimalTactic34);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Armor) >= 4 {
        result.push(BuildSynergy::ApexTactic35);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Area) >= 5 {
        result.push(BuildSynergy::CrimsonTactic36);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Luck) >= 2 {
        result.push(BuildSynergy::LunarTactic37);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Armor) >= 3 {
        result.push(BuildSynergy::SpectralTactic38);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Cooldown) >= 4 {
        result.push(BuildSynergy::TitanTactic39);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Magnet) >= 5 {
        result.push(BuildSynergy::NexusTactic40);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Might) >= 2 {
        result.push(BuildSynergy::SolarisTactic41);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Regen) >= 3 {
        result.push(BuildSynergy::VoidbornTactic42);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Haste) >= 4 {
        result.push(BuildSynergy::ChronoTactic43);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Luck) >= 5 {
        result.push(BuildSynergy::StormTactic44);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::FrostTactic45);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Area) >= 3 {
        result.push(BuildSynergy::EmberTactic46);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Luck) >= 4 {
        result.push(BuildSynergy::VerdantTactic47);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Armor) >= 5 {
        result.push(BuildSynergy::ObsidianTactic48);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Cooldown) >= 2 {
        result.push(BuildSynergy::AstralTactic49);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Magnet) >= 3 {
        result.push(BuildSynergy::AetherTactic50);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Might) >= 4 {
        result.push(BuildSynergy::AbyssalTactic51);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Regen) >= 5 {
        result.push(BuildSynergy::RadiantTactic52);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Haste) >= 2 {
        result.push(BuildSynergy::RunicTactic53);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Luck) >= 3 {
        result.push(BuildSynergy::PrimalTactic54);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Armor) >= 4 {
        result.push(BuildSynergy::ApexTactic55);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Area) >= 5 {
        result.push(BuildSynergy::CrimsonTactic56);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Luck) >= 2 {
        result.push(BuildSynergy::LunarTactic57);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Armor) >= 3 {
        result.push(BuildSynergy::SpectralTactic58);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Cooldown) >= 4 {
        result.push(BuildSynergy::TitanTactic59);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Magnet) >= 5 {
        result.push(BuildSynergy::NexusTactic60);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Might) >= 2 {
        result.push(BuildSynergy::SolarisTactic61);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Regen) >= 3 {
        result.push(BuildSynergy::VoidbornTactic62);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Haste) >= 4 {
        result.push(BuildSynergy::ChronoTactic63);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Luck) >= 5 {
        result.push(BuildSynergy::StormTactic64);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::FrostTactic65);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Area) >= 3 {
        result.push(BuildSynergy::EmberTactic66);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Luck) >= 4 {
        result.push(BuildSynergy::VerdantTactic67);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Armor) >= 5 {
        result.push(BuildSynergy::ObsidianTactic68);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Cooldown) >= 2 {
        result.push(BuildSynergy::AstralTactic69);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Magnet) >= 3 {
        result.push(BuildSynergy::AetherTactic70);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Might) >= 4 {
        result.push(BuildSynergy::AbyssalTactic71);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Regen) >= 5 {
        result.push(BuildSynergy::RadiantTactic72);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Haste) >= 2 {
        result.push(BuildSynergy::RunicTactic73);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Luck) >= 3 {
        result.push(BuildSynergy::PrimalTactic74);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Armor) >= 4 {
        result.push(BuildSynergy::ApexTactic75);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Area) >= 5 {
        result.push(BuildSynergy::CrimsonTactic76);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Luck) >= 2 {
        result.push(BuildSynergy::LunarTactic77);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Armor) >= 3 {
        result.push(BuildSynergy::SpectralTactic78);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Cooldown) >= 4 {
        result.push(BuildSynergy::TitanTactic79);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Magnet) >= 5 {
        result.push(BuildSynergy::NexusTactic80);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Might) >= 2 {
        result.push(BuildSynergy::SolarisTactic81);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Regen) >= 3 {
        result.push(BuildSynergy::VoidbornTactic82);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Haste) >= 4 {
        result.push(BuildSynergy::ChronoTactic83);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Luck) >= 5 {
        result.push(BuildSynergy::StormTactic84);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Armor) >= 2 {
        result.push(BuildSynergy::FrostTactic85);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Area) >= 3 {
        result.push(BuildSynergy::EmberTactic86);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Luck) >= 4 {
        result.push(BuildSynergy::VerdantTactic87);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Armor) >= 5 {
        result.push(BuildSynergy::ObsidianTactic88);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Cooldown) >= 2 {
        result.push(BuildSynergy::AstralTactic89);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Magnet) >= 3 {
        result.push(BuildSynergy::AetherTactic90);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Might) >= 4 {
        result.push(BuildSynergy::AbyssalTactic91);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Regen) >= 5 {
        result.push(BuildSynergy::RadiantTactic92);
    }
    if has_w(WeaponKind::Knife) && passive_level(passives, PassiveKind::Haste) >= 2 {
        result.push(BuildSynergy::RunicTactic93);
    }
    if has_w(WeaponKind::Shotgun) && passive_level(passives, PassiveKind::Luck) >= 3 {
        result.push(BuildSynergy::PrimalTactic94);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Armor) >= 4 {
        result.push(BuildSynergy::ApexTactic95);
    }
    if has_w(WeaponKind::Boomerang) && passive_level(passives, PassiveKind::Area) >= 5 {
        result.push(BuildSynergy::CrimsonTactic96);
    }
    if has_w(WeaponKind::Pistol) && passive_level(passives, PassiveKind::Luck) >= 2 {
        result.push(BuildSynergy::LunarTactic97);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Armor) >= 3 {
        result.push(BuildSynergy::SpectralTactic98);
    }
    if has_w(WeaponKind::Aura) && passive_level(passives, PassiveKind::Cooldown) >= 4 {
        result.push(BuildSynergy::TitanTactic99);
    }
    if has_w(WeaponKind::Lightning) && passive_level(passives, PassiveKind::Magnet) >= 5 {
        result.push(BuildSynergy::NexusTactic100);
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
    TwilightBalance,
    ElementalClash,
    StormVoid,
    CrimsonGreed,
    GemstoneHarmony,
    WindShield,
    SolarChrono,
    AbyssalRunes,
    VenomSpark,
    StarMagnet,
    ImmortalTitan,
    ShadowArcana,
    ObsidianFrost2,
    ThunderAether,
    SolarAstral,
    DawnSolar,
    DuskVoid,
    MagmaObsidian,
    GlacierFrost,
    TempestThunder,
    GoldScarabSolar,
    BloodTwin,
    EmeraldPhoenix,
    SapphireAether,
    IronTitan2,
    ZephyrShadow,
    ChronoTwin,
    AbyssalAstral,
    RunicBastion,
    StarlightEcho,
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
            Self::TwilightBalance => "Баланс сумерек",
            Self::ElementalClash => "Столкновение стихий",
            Self::StormVoid => "Шторм пустоты",
            Self::CrimsonGreed => "Кровавая алчность",
            Self::GemstoneHarmony => "Гармония самоцветов",
            Self::WindShield => "Щит ветра",
            Self::SolarChrono => "Солнечный хронометр",
            Self::AbyssalRunes => "Руны бездны",
            Self::VenomSpark => "Ядовитая искра",
            Self::StarMagnet => "Звёздный магнит",
            Self::ImmortalTitan => "Бессмертный титан",
            Self::ShadowArcana => "Теневая аркана",
            Self::ObsidianFrost2 => "Ледяной обсидиан II",
            Self::ThunderAether => "Грозовой эфир",
            Self::SolarAstral => "Астральное солнце",
            Self::DawnSolar => "Рассветное солнце",
            Self::DuskVoid => "Закатная пустота",
            Self::MagmaObsidian => "Магматический обсидиан",
            Self::GlacierFrost => "Вечный ледник",
            Self::TempestThunder => "Сердце грозы",
            Self::GoldScarabSolar => "Двойной скарабей",
            Self::BloodTwin => "Двойная кровь",
            Self::EmeraldPhoenix => "Вечное возрождение",
            Self::SapphireAether => "Эфирный сапфир",
            Self::IronTitan2 => "Титановая крепость",
            Self::ZephyrShadow => "Тень ветра",
            Self::ChronoTwin => "Двойные часы",
            Self::AbyssalAstral => "Астральная бездна",
            Self::RunicBastion => "Рунический бастион",
            Self::StarlightEcho => "Звёздное эхо",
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
            Self::TwilightBalance => "+12% мощи, +1,5 брони, +8% крита",
            Self::ElementalClash => "+16% мощи, +2 брони, +14% площади",
            Self::StormVoid => "-8% перезарядки, +18% площади, +14 скорости",
            Self::CrimsonGreed => "+22% жадности, +12% крита, +10% мощи",
            Self::GemstoneHarmony => "+0,8 HP/с, -6% перезарядки, +14% площади",
            Self::WindShield => "+2 брони, +24 скорости, +16 макс. HP",
            Self::SolarChrono => "-9% перезарядки, +14% мощи, +12% жадности",
            Self::AbyssalRunes => "+16% площади, +1,8 брони, +8% крита",
            Self::VenomSpark => "-7% перезарядки, +14% мощи, +12 скорости",
            Self::StarMagnet => "+35% магнита, +14% удачи, +10% крита",
            Self::ImmortalTitan => "+30 макс. HP, +1,5 брони, +1,0 HP/с",
            Self::ShadowArcana => "+16 скорости, -8% перезарядки, +10% крита",
            Self::ObsidianFrost2 => "+14% мощи, +2 брони, +14% площади",
            Self::ThunderAether => "-8% перезарядки, +14% площади, +12% удачи",
            Self::SolarAstral => "+24% жадности, +24 макс. HP, -6% перезарядки",
            Self::DawnSolar => "+16% мощи, +12% удачи, +12% жадности",
            Self::DuskVoid => "+18% площади, +1,5 брони, +10% крита",
            Self::MagmaObsidian => "+20% мощи, +1 броня, +0,6 HP/с",
            Self::GlacierFrost => "+2,5 брони, +18% площади",
            Self::TempestThunder => "-10% перезарядки, +18 скорости, +10% мощи",
            Self::GoldScarabSolar => "+35% жадности, +10% удачи, +8% мощи",
            Self::BloodTwin => "+14% крита, +12% мощи, +0,5 HP/с",
            Self::EmeraldPhoenix => "+1,4 HP/с, +20% магнита, +8% мощи",
            Self::SapphireAether => "-8% перезарядки, +16% площади, +10% удачи",
            Self::IronTitan2 => "+40 макс. HP, +2,5 брони",
            Self::ZephyrShadow => "+32 скорости, +12% крита",
            Self::ChronoTwin => "-12% перезарядки, +14% удачи",
            Self::AbyssalAstral => "+18% площади, +24 макс. HP, +8% крита",
            Self::RunicBastion => "+2,5 брони, +0,8 HP/с, +10 макс. HP",
            Self::StarlightEcho => "+16% удачи, +14% крита, +6% мощи",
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
            Self::TwilightBalance => {
                stats.might += 0.12;
                stats.armor += 1.5;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
            }
            Self::ElementalClash => {
                stats.might += 0.16;
                stats.armor += 2.0;
                stats.area += 0.14;
            }
            Self::StormVoid => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.area += 0.18;
                stats.move_speed += 14.0;
            }
            Self::CrimsonGreed => {
                stats.greed += 0.22;
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.might += 0.10;
            }
            Self::GemstoneHarmony => {
                stats.regen += 0.8;
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.area += 0.14;
            }
            Self::WindShield => {
                stats.armor += 2.0;
                stats.move_speed += 24.0;
                stats.max_hp += 16.0;
            }
            Self::SolarChrono => {
                stats.cooldown = (stats.cooldown - 0.09).max(0.42);
                stats.might += 0.14;
                stats.greed += 0.12;
            }
            Self::AbyssalRunes => {
                stats.area += 0.16;
                stats.armor += 1.8;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
            }
            Self::VenomSpark => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.might += 0.14;
                stats.move_speed += 12.0;
            }
            Self::StarMagnet => {
                stats.magnet += 0.35;
                stats.luck += 0.14;
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
            }
            Self::ImmortalTitan => {
                stats.max_hp += 30.0;
                stats.armor += 1.5;
                stats.regen += 1.0;
            }
            Self::ShadowArcana => {
                stats.move_speed += 16.0;
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
            }
            Self::ObsidianFrost2 => {
                stats.might += 0.14;
                stats.armor += 2.0;
                stats.area += 0.14;
            }
            Self::ThunderAether => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.area += 0.14;
                stats.luck += 0.12;
            }
            Self::SolarAstral => {
                stats.greed += 0.24;
                stats.max_hp += 24.0;
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
            }
            Self::DawnSolar => {
                stats.might += 0.16;
                stats.luck += 0.12;
                stats.greed += 0.12;
            }
            Self::DuskVoid => {
                stats.area += 0.18;
                stats.armor += 1.5;
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
            }
            Self::MagmaObsidian => {
                stats.might += 0.20;
                stats.armor += 1.0;
                stats.regen += 0.6;
            }
            Self::GlacierFrost => {
                stats.armor += 2.5;
                stats.area += 0.18;
            }
            Self::TempestThunder => {
                stats.cooldown = (stats.cooldown - 0.10).max(0.40);
                stats.move_speed += 18.0;
                stats.might += 0.10;
            }
            Self::GoldScarabSolar => {
                stats.greed += 0.35;
                stats.luck += 0.10;
                stats.might += 0.08;
            }
            Self::BloodTwin => {
                stats.crit_chance = (stats.crit_chance + 0.14).min(0.75);
                stats.might += 0.12;
                stats.regen += 0.5;
            }
            Self::EmeraldPhoenix => {
                stats.regen += 1.4;
                stats.magnet += 0.20;
                stats.might += 0.08;
            }
            Self::SapphireAether => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.area += 0.16;
                stats.luck += 0.10;
            }
            Self::IronTitan2 => {
                stats.max_hp += 40.0;
                stats.armor += 2.5;
            }
            Self::ZephyrShadow => {
                stats.move_speed += 32.0;
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
            }
            Self::ChronoTwin => {
                stats.cooldown = (stats.cooldown - 0.12).max(0.40);
                stats.luck += 0.14;
            }
            Self::AbyssalAstral => {
                stats.area += 0.18;
                stats.max_hp += 24.0;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
            }
            Self::RunicBastion => {
                stats.armor += 2.5;
                stats.regen += 0.8;
                stats.max_hp += 10.0;
            }
            Self::StarlightEcho => {
                stats.luck += 0.16;
                stats.crit_chance = (stats.crit_chance + 0.14).min(0.75);
                stats.might += 0.06;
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
    if has(RelicKind::PrismaticShard) && has(RelicKind::CrimsonFang) {
        result.push(RelicResonance::AetherBlood);
    }
    if has(RelicKind::SolarAegis) && has(RelicKind::GaleBoots) {
        result.push(RelicResonance::RunicGale);
    }
    if has(RelicKind::StarlightOrb) && has(RelicKind::VenomVial) {
        result.push(RelicResonance::StarVenom);
    }
    if has(RelicKind::AstralCompass) && has(RelicKind::LeviathanScale) {
        result.push(RelicResonance::AstralIron);
    }
    if has(RelicKind::SunfireCore) && has(RelicKind::ShadowCloak) {
        result.push(RelicResonance::SolarShadow);
    }
    if has(RelicKind::ArcaneTome) && has(RelicKind::TitanCrest) {
        result.push(RelicResonance::ArcaneTitan);
    }
    if has(RelicKind::VoidHeart) && has(RelicKind::PrismaticShard) {
        result.push(RelicResonance::VoidAether);
    }
    if has(RelicKind::ThunderEmblem) && has(RelicKind::GaleBoots) {
        result.push(RelicResonance::ThunderGale);
    }
    if has(RelicKind::FrostCrystal) && has(RelicKind::StarlightOrb) {
        result.push(RelicResonance::FrostStar);
    }
    if has(RelicKind::ObsidianShard) && has(RelicKind::LeviathanScale) {
        result.push(RelicResonance::ObsidianIron);
    }
    if has(RelicKind::SolarAegis) && has(RelicKind::SunfireCore) {
        result.push(RelicResonance::SolarSunfire);
    }
    if has(RelicKind::ChronoPendulum) && has(RelicKind::ArcaneTome) {
        result.push(RelicResonance::ChronoArcane);
    }
    if has(RelicKind::DawnPrism) && has(RelicKind::DuskSigil) {
        result.push(RelicResonance::TwilightBalance);
    }
    if has(RelicKind::MagmaHeart) && has(RelicKind::FrostCrystal) {
        result.push(RelicResonance::ElementalClash);
    }
    if has(RelicKind::StormCapacitor) && has(RelicKind::VoidKey) {
        result.push(RelicResonance::StormVoid);
    }
    if has(RelicKind::GoldenIdol) && has(RelicKind::VenomVial) {
        result.push(RelicResonance::CrimsonGreed);
    }
    if has(RelicKind::EmeraldLeaf) && has(RelicKind::SapphireEye) {
        result.push(RelicResonance::GemstoneHarmony);
    }
    if has(RelicKind::BastionSigil) && has(RelicKind::ZephyrPlume) {
        result.push(RelicResonance::WindShield);
    }
    if has(RelicKind::ChronoPendulum) && has(RelicKind::SolarCrown) {
        result.push(RelicResonance::SolarChrono);
    }
    if has(RelicKind::PrismaticShard) && has(RelicKind::RunicStone) {
        result.push(RelicResonance::AbyssalRunes);
    }
    if has(RelicKind::StormCapacitor) && has(RelicKind::VenomVial) {
        result.push(RelicResonance::VenomSpark);
    }
    if has(RelicKind::CollectorsBell) && has(RelicKind::StarlightShard) {
        result.push(RelicResonance::StarMagnet);
    }
    if has(RelicKind::TitanHeart) && has(RelicKind::PhoenixAsh) {
        result.push(RelicResonance::ImmortalTitan);
    }
    if has(RelicKind::ShadowCloak) && has(RelicKind::ArcaneChalice) {
        result.push(RelicResonance::ShadowArcana);
    }
    if has(RelicKind::ObsidianRing) && has(RelicKind::FrostCrystal) {
        result.push(RelicResonance::ObsidianFrost2);
    }
    if has(RelicKind::ThunderCore) && has(RelicKind::StarlightOrb) {
        result.push(RelicResonance::ThunderAether);
    }
    if has(RelicKind::SolarCrown) && has(RelicKind::AstralHeart) {
        result.push(RelicResonance::SolarAstral);
    }
    if has(RelicKind::DawnPrism) && has(RelicKind::SolarCrown) {
        result.push(RelicResonance::DawnSolar);
    }
    if has(RelicKind::DuskSigil) && has(RelicKind::VoidKey) {
        result.push(RelicResonance::DuskVoid);
    }
    if has(RelicKind::MagmaHeart) && has(RelicKind::ObsidianRing) {
        result.push(RelicResonance::MagmaObsidian);
    }
    if has(RelicKind::StormCapacitor) && has(RelicKind::ThunderCore) {
        result.push(RelicResonance::TempestThunder);
    }
    if has(RelicKind::GoldScarab) && has(RelicKind::SolarCrown) {
        result.push(RelicResonance::GoldScarabSolar);
    }
    if has(RelicKind::VenomVial) && has(RelicKind::BloodChalice) {
        result.push(RelicResonance::BloodTwin);
    }
    if has(RelicKind::EmeraldLeaf) && has(RelicKind::PhoenixAsh) {
        result.push(RelicResonance::EmeraldPhoenix);
    }
    if has(RelicKind::SapphireEye) && has(RelicKind::StarlightOrb) {
        result.push(RelicResonance::SapphireAether);
    }
    if has(RelicKind::ZephyrPlume) && has(RelicKind::ShadowCloak) {
        result.push(RelicResonance::ZephyrShadow);
    }
    if has(RelicKind::PrismaticShard) && has(RelicKind::AstralHeart) {
        result.push(RelicResonance::AbyssalAstral);
    }
    if has(RelicKind::RunicStone) && has(RelicKind::BastionSigil) {
        result.push(RelicResonance::RunicBastion);
    }
    if has(RelicKind::StarlightShard) && has(RelicKind::EchoCrown) {
        result.push(RelicResonance::StarlightEcho);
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
