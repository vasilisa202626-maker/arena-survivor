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
    ResonanceV2_1,
    ResonanceV2_2,
    ResonanceV2_3,
    ResonanceV2_4,
    ResonanceV2_5,
    ResonanceV2_6,
    ResonanceV2_7,
    ResonanceV2_8,
    ResonanceV2_9,
    ResonanceV2_10,
    ResonanceV2_11,
    ResonanceV2_12,
    ResonanceV2_13,
    ResonanceV2_14,
    ResonanceV2_15,
    ResonanceV2_16,
    ResonanceV2_17,
    ResonanceV2_18,
    ResonanceV2_19,
    ResonanceV2_20,
    ResonanceV2_21,
    ResonanceV2_22,
    ResonanceV2_23,
    ResonanceV2_24,
    ResonanceV2_25,
    ResonanceV2_26,
    ResonanceV2_27,
    ResonanceV2_28,
    ResonanceV2_29,
    ResonanceV2_30,
    ResonanceV2_31,
    ResonanceV2_32,
    ResonanceV2_33,
    ResonanceV2_34,
    ResonanceV2_35,
    ResonanceV2_36,
    ResonanceV2_37,
    ResonanceV2_38,
    ResonanceV2_39,
    ResonanceV2_40,
    ResonanceV2_41,
    ResonanceV2_42,
    ResonanceV2_43,
    ResonanceV2_44,
    ResonanceV2_45,
    ResonanceV2_46,
    ResonanceV2_47,
    ResonanceV2_48,
    ResonanceV2_49,
    ResonanceV2_50,
    ResonanceV2_51,
    ResonanceV2_52,
    ResonanceV2_53,
    ResonanceV2_54,
    ResonanceV2_55,
    ResonanceV2_56,
    ResonanceV2_57,
    ResonanceV2_58,
    ResonanceV2_59,
    ResonanceV2_60,
    ResonanceV2_61,
    ResonanceV2_62,
    ResonanceV2_63,
    ResonanceV2_64,
    ResonanceV2_65,
    ResonanceV2_66,
    ResonanceV2_67,
    ResonanceV2_68,
    ResonanceV2_69,
    ResonanceV2_70,
    ResonanceV2_71,
    ResonanceV2_72,
    ResonanceV2_73,
    ResonanceV2_74,
    ResonanceV2_75,
    ResonanceV2_76,
    ResonanceV2_77,
    ResonanceV2_78,
    ResonanceV2_79,
    ResonanceV2_80,
    ResonanceV2_81,
    ResonanceV2_82,
    ResonanceV2_83,
    ResonanceV2_84,
    ResonanceV2_85,
    ResonanceV2_86,
    ResonanceV2_87,
    ResonanceV2_88,
    ResonanceV2_89,
    ResonanceV2_90,
    ResonanceV2_91,
    ResonanceV2_92,
    ResonanceV2_93,
    ResonanceV2_94,
    ResonanceV2_95,
    ResonanceV2_96,
    ResonanceV2_97,
    ResonanceV2_98,
    ResonanceV2_99,
    ResonanceV2_100,
    ResonanceV2_101,
    ResonanceV2_102,
    ResonanceV2_103,
    ResonanceV2_104,
    ResonanceV2_105,
    ResonanceV2_106,
    ResonanceV2_107,
    ResonanceV2_108,
    ResonanceV2_109,
    ResonanceV2_110,
    ResonanceV2_111,
    ResonanceV2_112,
    ResonanceV2_113,
    ResonanceV2_114,
    ResonanceV2_115,
    ResonanceV2_116,
    ResonanceV2_117,
    ResonanceV2_118,
    ResonanceV2_119,
    ResonanceV2_120,
    ResonanceV2_121,
    ResonanceV2_122,
    ResonanceV2_123,
    ResonanceV2_124,
    ResonanceV2_125,
    ResonanceV2_126,
    ResonanceV2_127,
    ResonanceV2_128,
    ResonanceV2_129,
    ResonanceV2_130,
    ResonanceV2_131,
    ResonanceV2_132,
    ResonanceV2_133,
    ResonanceV2_134,
    ResonanceV2_135,
    ResonanceV2_136,
    ResonanceV2_137,
    ResonanceV2_138,
    ResonanceV2_139,
    ResonanceV2_140,
    ResonanceV2_141,
    ResonanceV2_142,
    ResonanceV2_143,
    ResonanceV2_144,
    ResonanceV2_145,
    ResonanceV2_146,
    ResonanceV2_147,
    ResonanceV2_148,
    ResonanceV2_149,
    ResonanceV2_150,
    ResonanceV2_151,
    ResonanceV2_152,
    ResonanceV2_153,
    ResonanceV2_154,
    ResonanceV2_155,
    ResonanceV2_156,
    ResonanceV2_157,
    ResonanceV2_158,
    ResonanceV2_159,
    ResonanceV2_160,
    ResonanceV2_161,
    ResonanceV2_162,
    ResonanceV2_163,
    ResonanceV2_164,
    ResonanceV2_165,
    ResonanceV2_166,
    ResonanceV2_167,
    ResonanceV2_168,
    ResonanceV2_169,
    ResonanceV2_170,
    ResonanceV2_171,
    ResonanceV2_172,
    ResonanceV2_173,
    ResonanceV2_174,
    ResonanceV2_175,
    ResonanceV2_176,
    ResonanceV2_177,
    ResonanceV2_178,
    ResonanceV2_179,
    ResonanceV2_180,
    ResonanceV2_181,
    ResonanceV2_182,
    ResonanceV2_183,
    ResonanceV2_184,
    ResonanceV2_185,
    ResonanceV2_186,
    ResonanceV2_187,
    ResonanceV2_188,
    ResonanceV2_189,
    ResonanceV2_190,
    ResonanceV2_191,
    ResonanceV2_192,
    ResonanceV2_193,
    ResonanceV2_194,
    ResonanceV2_195,
    ResonanceV2_196,
    ResonanceV2_197,
    ResonanceV2_198,
    ResonanceV2_199,
    ResonanceV2_200,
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
            Self::ResonanceV2_1 => "Солярис резонанс #1",
            Self::ResonanceV2_2 => "Пустотный резонанс #2",
            Self::ResonanceV2_3 => "Хроно резонанс #3",
            Self::ResonanceV2_4 => "Грозовой резонанс #4",
            Self::ResonanceV2_5 => "Ледяной резонанс #5",
            Self::ResonanceV2_6 => "Пылающий резонанс #6",
            Self::ResonanceV2_7 => "Изумрудный резонанс #7",
            Self::ResonanceV2_8 => "Обсидиановый резонанс #8",
            Self::ResonanceV2_9 => "Астральный резонанс #9",
            Self::ResonanceV2_10 => "Эфирный резонанс #10",
            Self::ResonanceV2_11 => "Бездны резонанс #11",
            Self::ResonanceV2_12 => "Лучистый резонанс #12",
            Self::ResonanceV2_13 => "Рунический резонанс #13",
            Self::ResonanceV2_14 => "Первородный резонанс #14",
            Self::ResonanceV2_15 => "Вершинный резонанс #15",
            Self::ResonanceV2_16 => "Багровый резонанс #16",
            Self::ResonanceV2_17 => "Лунный резонанс #17",
            Self::ResonanceV2_18 => "Призрачный резонанс #18",
            Self::ResonanceV2_19 => "Титанический резонанс #19",
            Self::ResonanceV2_20 => "Нексусный резонанс #20",
            Self::ResonanceV2_21 => "Солярис резонанс #21",
            Self::ResonanceV2_22 => "Пустотный резонанс #22",
            Self::ResonanceV2_23 => "Хроно резонанс #23",
            Self::ResonanceV2_24 => "Грозовой резонанс #24",
            Self::ResonanceV2_25 => "Ледяной резонанс #25",
            Self::ResonanceV2_26 => "Пылающий резонанс #26",
            Self::ResonanceV2_27 => "Изумрудный резонанс #27",
            Self::ResonanceV2_28 => "Обсидиановый резонанс #28",
            Self::ResonanceV2_29 => "Астральный резонанс #29",
            Self::ResonanceV2_30 => "Эфирный резонанс #30",
            Self::ResonanceV2_31 => "Бездны резонанс #31",
            Self::ResonanceV2_32 => "Лучистый резонанс #32",
            Self::ResonanceV2_33 => "Рунический резонанс #33",
            Self::ResonanceV2_34 => "Первородный резонанс #34",
            Self::ResonanceV2_35 => "Вершинный резонанс #35",
            Self::ResonanceV2_36 => "Багровый резонанс #36",
            Self::ResonanceV2_37 => "Лунный резонанс #37",
            Self::ResonanceV2_38 => "Призрачный резонанс #38",
            Self::ResonanceV2_39 => "Титанический резонанс #39",
            Self::ResonanceV2_40 => "Нексусный резонанс #40",
            Self::ResonanceV2_41 => "Солярис резонанс #41",
            Self::ResonanceV2_42 => "Пустотный резонанс #42",
            Self::ResonanceV2_43 => "Хроно резонанс #43",
            Self::ResonanceV2_44 => "Грозовой резонанс #44",
            Self::ResonanceV2_45 => "Ледяной резонанс #45",
            Self::ResonanceV2_46 => "Пылающий резонанс #46",
            Self::ResonanceV2_47 => "Изумрудный резонанс #47",
            Self::ResonanceV2_48 => "Обсидиановый резонанс #48",
            Self::ResonanceV2_49 => "Астральный резонанс #49",
            Self::ResonanceV2_50 => "Эфирный резонанс #50",
            Self::ResonanceV2_51 => "Бездны резонанс #51",
            Self::ResonanceV2_52 => "Лучистый резонанс #52",
            Self::ResonanceV2_53 => "Рунический резонанс #53",
            Self::ResonanceV2_54 => "Первородный резонанс #54",
            Self::ResonanceV2_55 => "Вершинный резонанс #55",
            Self::ResonanceV2_56 => "Багровый резонанс #56",
            Self::ResonanceV2_57 => "Лунный резонанс #57",
            Self::ResonanceV2_58 => "Призрачный резонанс #58",
            Self::ResonanceV2_59 => "Титанический резонанс #59",
            Self::ResonanceV2_60 => "Нексусный резонанс #60",
            Self::ResonanceV2_61 => "Солярис резонанс #61",
            Self::ResonanceV2_62 => "Пустотный резонанс #62",
            Self::ResonanceV2_63 => "Хроно резонанс #63",
            Self::ResonanceV2_64 => "Грозовой резонанс #64",
            Self::ResonanceV2_65 => "Ледяной резонанс #65",
            Self::ResonanceV2_66 => "Пылающий резонанс #66",
            Self::ResonanceV2_67 => "Изумрудный резонанс #67",
            Self::ResonanceV2_68 => "Обсидиановый резонанс #68",
            Self::ResonanceV2_69 => "Астральный резонанс #69",
            Self::ResonanceV2_70 => "Эфирный резонанс #70",
            Self::ResonanceV2_71 => "Бездны резонанс #71",
            Self::ResonanceV2_72 => "Лучистый резонанс #72",
            Self::ResonanceV2_73 => "Рунический резонанс #73",
            Self::ResonanceV2_74 => "Первородный резонанс #74",
            Self::ResonanceV2_75 => "Вершинный резонанс #75",
            Self::ResonanceV2_76 => "Багровый резонанс #76",
            Self::ResonanceV2_77 => "Лунный резонанс #77",
            Self::ResonanceV2_78 => "Призрачный резонанс #78",
            Self::ResonanceV2_79 => "Титанический резонанс #79",
            Self::ResonanceV2_80 => "Нексусный резонанс #80",
            Self::ResonanceV2_81 => "Солярис резонанс #81",
            Self::ResonanceV2_82 => "Пустотный резонанс #82",
            Self::ResonanceV2_83 => "Хроно резонанс #83",
            Self::ResonanceV2_84 => "Грозовой резонанс #84",
            Self::ResonanceV2_85 => "Ледяной резонанс #85",
            Self::ResonanceV2_86 => "Пылающий резонанс #86",
            Self::ResonanceV2_87 => "Изумрудный резонанс #87",
            Self::ResonanceV2_88 => "Обсидиановый резонанс #88",
            Self::ResonanceV2_89 => "Астральный резонанс #89",
            Self::ResonanceV2_90 => "Эфирный резонанс #90",
            Self::ResonanceV2_91 => "Бездны резонанс #91",
            Self::ResonanceV2_92 => "Лучистый резонанс #92",
            Self::ResonanceV2_93 => "Рунический резонанс #93",
            Self::ResonanceV2_94 => "Первородный резонанс #94",
            Self::ResonanceV2_95 => "Вершинный резонанс #95",
            Self::ResonanceV2_96 => "Багровый резонанс #96",
            Self::ResonanceV2_97 => "Лунный резонанс #97",
            Self::ResonanceV2_98 => "Призрачный резонанс #98",
            Self::ResonanceV2_99 => "Титанический резонанс #99",
            Self::ResonanceV2_100 => "Нексусный резонанс #100",
            Self::ResonanceV2_101 => "Солярис резонанс #101",
            Self::ResonanceV2_102 => "Пустотный резонанс #102",
            Self::ResonanceV2_103 => "Хроно резонанс #103",
            Self::ResonanceV2_104 => "Грозовой резонанс #104",
            Self::ResonanceV2_105 => "Ледяной резонанс #105",
            Self::ResonanceV2_106 => "Пылающий резонанс #106",
            Self::ResonanceV2_107 => "Изумрудный резонанс #107",
            Self::ResonanceV2_108 => "Обсидиановый резонанс #108",
            Self::ResonanceV2_109 => "Астральный резонанс #109",
            Self::ResonanceV2_110 => "Эфирный резонанс #110",
            Self::ResonanceV2_111 => "Бездны резонанс #111",
            Self::ResonanceV2_112 => "Лучистый резонанс #112",
            Self::ResonanceV2_113 => "Рунический резонанс #113",
            Self::ResonanceV2_114 => "Первородный резонанс #114",
            Self::ResonanceV2_115 => "Вершинный резонанс #115",
            Self::ResonanceV2_116 => "Багровый резонанс #116",
            Self::ResonanceV2_117 => "Лунный резонанс #117",
            Self::ResonanceV2_118 => "Призрачный резонанс #118",
            Self::ResonanceV2_119 => "Титанический резонанс #119",
            Self::ResonanceV2_120 => "Нексусный резонанс #120",
            Self::ResonanceV2_121 => "Солярис резонанс #121",
            Self::ResonanceV2_122 => "Пустотный резонанс #122",
            Self::ResonanceV2_123 => "Хроно резонанс #123",
            Self::ResonanceV2_124 => "Грозовой резонанс #124",
            Self::ResonanceV2_125 => "Ледяной резонанс #125",
            Self::ResonanceV2_126 => "Пылающий резонанс #126",
            Self::ResonanceV2_127 => "Изумрудный резонанс #127",
            Self::ResonanceV2_128 => "Обсидиановый резонанс #128",
            Self::ResonanceV2_129 => "Астральный резонанс #129",
            Self::ResonanceV2_130 => "Эфирный резонанс #130",
            Self::ResonanceV2_131 => "Бездны резонанс #131",
            Self::ResonanceV2_132 => "Лучистый резонанс #132",
            Self::ResonanceV2_133 => "Рунический резонанс #133",
            Self::ResonanceV2_134 => "Первородный резонанс #134",
            Self::ResonanceV2_135 => "Вершинный резонанс #135",
            Self::ResonanceV2_136 => "Багровый резонанс #136",
            Self::ResonanceV2_137 => "Лунный резонанс #137",
            Self::ResonanceV2_138 => "Призрачный резонанс #138",
            Self::ResonanceV2_139 => "Титанический резонанс #139",
            Self::ResonanceV2_140 => "Нексусный резонанс #140",
            Self::ResonanceV2_141 => "Солярис резонанс #141",
            Self::ResonanceV2_142 => "Пустотный резонанс #142",
            Self::ResonanceV2_143 => "Хроно резонанс #143",
            Self::ResonanceV2_144 => "Грозовой резонанс #144",
            Self::ResonanceV2_145 => "Ледяной резонанс #145",
            Self::ResonanceV2_146 => "Пылающий резонанс #146",
            Self::ResonanceV2_147 => "Изумрудный резонанс #147",
            Self::ResonanceV2_148 => "Обсидиановый резонанс #148",
            Self::ResonanceV2_149 => "Астральный резонанс #149",
            Self::ResonanceV2_150 => "Эфирный резонанс #150",
            Self::ResonanceV2_151 => "Бездны резонанс #151",
            Self::ResonanceV2_152 => "Лучистый резонанс #152",
            Self::ResonanceV2_153 => "Рунический резонанс #153",
            Self::ResonanceV2_154 => "Первородный резонанс #154",
            Self::ResonanceV2_155 => "Вершинный резонанс #155",
            Self::ResonanceV2_156 => "Багровый резонанс #156",
            Self::ResonanceV2_157 => "Лунный резонанс #157",
            Self::ResonanceV2_158 => "Призрачный резонанс #158",
            Self::ResonanceV2_159 => "Титанический резонанс #159",
            Self::ResonanceV2_160 => "Нексусный резонанс #160",
            Self::ResonanceV2_161 => "Солярис резонанс #161",
            Self::ResonanceV2_162 => "Пустотный резонанс #162",
            Self::ResonanceV2_163 => "Хроно резонанс #163",
            Self::ResonanceV2_164 => "Грозовой резонанс #164",
            Self::ResonanceV2_165 => "Ледяной резонанс #165",
            Self::ResonanceV2_166 => "Пылающий резонанс #166",
            Self::ResonanceV2_167 => "Изумрудный резонанс #167",
            Self::ResonanceV2_168 => "Обсидиановый резонанс #168",
            Self::ResonanceV2_169 => "Астральный резонанс #169",
            Self::ResonanceV2_170 => "Эфирный резонанс #170",
            Self::ResonanceV2_171 => "Бездны резонанс #171",
            Self::ResonanceV2_172 => "Лучистый резонанс #172",
            Self::ResonanceV2_173 => "Рунический резонанс #173",
            Self::ResonanceV2_174 => "Первородный резонанс #174",
            Self::ResonanceV2_175 => "Вершинный резонанс #175",
            Self::ResonanceV2_176 => "Багровый резонанс #176",
            Self::ResonanceV2_177 => "Лунный резонанс #177",
            Self::ResonanceV2_178 => "Призрачный резонанс #178",
            Self::ResonanceV2_179 => "Титанический резонанс #179",
            Self::ResonanceV2_180 => "Нексусный резонанс #180",
            Self::ResonanceV2_181 => "Солярис резонанс #181",
            Self::ResonanceV2_182 => "Пустотный резонанс #182",
            Self::ResonanceV2_183 => "Хроно резонанс #183",
            Self::ResonanceV2_184 => "Грозовой резонанс #184",
            Self::ResonanceV2_185 => "Ледяной резонанс #185",
            Self::ResonanceV2_186 => "Пылающий резонанс #186",
            Self::ResonanceV2_187 => "Изумрудный резонанс #187",
            Self::ResonanceV2_188 => "Обсидиановый резонанс #188",
            Self::ResonanceV2_189 => "Астральный резонанс #189",
            Self::ResonanceV2_190 => "Эфирный резонанс #190",
            Self::ResonanceV2_191 => "Бездны резонанс #191",
            Self::ResonanceV2_192 => "Лучистый резонанс #192",
            Self::ResonanceV2_193 => "Рунический резонанс #193",
            Self::ResonanceV2_194 => "Первородный резонанс #194",
            Self::ResonanceV2_195 => "Вершинный резонанс #195",
            Self::ResonanceV2_196 => "Багровый резонанс #196",
            Self::ResonanceV2_197 => "Лунный резонанс #197",
            Self::ResonanceV2_198 => "Призрачный резонанс #198",
            Self::ResonanceV2_199 => "Титанический резонанс #199",
            Self::ResonanceV2_200 => "Нексусный резонанс #200",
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
            Self::ResonanceV2_1 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_2 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_3 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_4 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_5 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_6 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_7 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_8 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_9 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_10 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_11 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_12 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_13 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_14 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_15 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_16 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_17 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_18 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_19 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_20 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_21 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_22 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_23 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_24 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_25 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_26 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_27 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_28 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_29 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_30 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_31 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_32 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_33 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_34 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_35 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_36 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_37 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_38 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_39 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_40 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_41 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_42 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_43 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_44 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_45 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_46 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_47 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_48 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_49 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_50 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_51 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_52 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_53 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_54 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_55 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_56 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_57 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_58 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_59 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_60 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_61 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_62 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_63 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_64 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_65 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_66 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_67 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_68 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_69 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_70 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_71 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_72 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_73 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_74 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_75 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_76 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_77 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_78 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_79 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_80 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_81 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_82 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_83 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_84 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_85 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_86 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_87 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_88 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_89 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_90 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_91 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_92 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_93 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_94 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_95 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_96 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_97 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_98 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_99 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_100 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_101 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_102 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_103 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_104 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_105 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_106 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_107 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_108 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_109 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_110 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_111 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_112 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_113 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_114 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_115 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_116 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_117 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_118 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_119 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_120 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_121 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_122 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_123 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_124 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_125 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_126 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_127 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_128 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_129 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_130 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_131 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_132 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_133 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_134 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_135 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_136 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_137 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_138 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_139 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_140 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_141 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_142 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_143 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_144 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_145 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_146 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_147 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_148 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_149 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_150 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_151 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_152 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_153 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_154 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_155 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_156 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_157 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_158 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_159 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_160 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_161 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_162 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_163 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_164 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_165 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_166 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_167 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_168 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_169 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_170 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_171 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_172 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_173 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_174 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_175 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_176 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_177 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_178 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_179 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_180 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_181 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_182 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_183 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_184 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_185 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_186 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_187 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_188 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_189 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_190 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_191 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_192 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_193 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_194 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_195 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_196 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_197 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_198 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_199 => "+10% мощи, +12 макс. HP, +5% крита",
            Self::ResonanceV2_200 => "+10% мощи, +12 макс. HP, +5% крита",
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
            Self::ResonanceV2_1 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_2 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_3 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_4 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_5 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_6 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_7 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_8 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_9 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_10 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_11 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_12 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_13 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_14 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_15 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_16 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_17 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_18 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_19 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_20 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_21 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_22 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_23 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_24 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_25 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_26 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_27 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_28 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_29 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_30 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_31 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_32 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_33 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_34 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_35 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_36 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_37 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_38 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_39 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_40 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_41 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_42 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_43 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_44 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_45 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_46 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_47 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_48 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_49 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_50 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_51 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_52 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_53 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_54 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_55 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_56 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_57 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_58 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_59 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_60 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_61 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_62 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_63 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_64 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_65 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_66 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_67 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_68 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_69 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_70 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_71 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_72 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_73 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_74 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_75 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_76 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_77 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_78 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_79 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_80 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_81 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_82 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_83 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_84 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_85 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_86 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_87 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_88 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_89 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_90 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_91 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_92 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_93 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_94 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_95 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_96 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_97 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_98 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_99 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_100 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_101 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_102 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_103 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_104 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_105 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_106 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_107 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_108 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_109 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_110 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_111 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_112 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_113 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_114 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_115 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_116 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_117 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_118 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_119 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_120 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_121 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_122 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_123 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_124 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_125 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_126 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_127 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_128 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_129 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_130 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_131 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_132 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_133 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_134 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_135 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_136 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_137 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_138 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_139 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_140 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_141 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_142 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_143 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_144 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_145 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_146 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_147 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_148 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_149 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_150 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_151 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_152 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_153 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_154 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_155 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_156 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_157 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_158 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_159 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_160 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_161 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_162 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_163 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_164 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_165 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_166 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_167 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_168 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_169 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_170 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_171 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_172 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_173 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_174 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_175 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_176 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_177 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_178 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_179 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_180 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_181 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_182 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_183 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_184 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_185 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_186 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_187 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_188 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_189 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_190 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_191 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_192 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_193 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_194 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_195 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_196 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_197 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_198 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_199 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
            }
            Self::ResonanceV2_200 => {
                stats.might += 0.10;
                stats.max_hp += 12.0;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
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
    if has(RelicKind::DawnPrism) && has(RelicKind::DuskSigil) {
        result.push(RelicResonance::TwilightBalance);
    }
    if has(RelicKind::MagmaHeart) && has(RelicKind::GlacierShard) {
        result.push(RelicResonance::ElementalClash);
    }
    if has(RelicKind::TempestBell) && has(RelicKind::VoidKey) {
        result.push(RelicResonance::StormVoid);
    }
    if has(RelicKind::GoldenIdol) && has(RelicKind::BloodRuby) {
        result.push(RelicResonance::CrimsonGreed);
    }
    if has(RelicKind::EmeraldLeaf) && has(RelicKind::SapphireEye) {
        result.push(RelicResonance::GemstoneHarmony);
    }
    if has(RelicKind::IronBuckler) && has(RelicKind::ZephyrPlume) {
        result.push(RelicResonance::WindShield);
    }
    if has(RelicKind::ChronoHourglass) && has(RelicKind::SolarCrown) {
        result.push(RelicResonance::SolarChrono);
    }
    if has(RelicKind::AbyssalPearl) && has(RelicKind::RunicStone) {
        result.push(RelicResonance::AbyssalRunes);
    }
    if has(RelicKind::SparkCoil) && has(RelicKind::VenomFang) {
        result.push(RelicResonance::VenomSpark);
    }
    if has(RelicKind::MagnetCore) && has(RelicKind::StarlightShard) {
        result.push(RelicResonance::StarMagnet);
    }
    if has(RelicKind::TitanSigil) && has(RelicKind::PhoenixFeather) {
        result.push(RelicResonance::ImmortalTitan);
    }
    if has(RelicKind::ShadowOrb) && has(RelicKind::ArcaneChalice) {
        result.push(RelicResonance::ShadowArcana);
    }
    if has(RelicKind::ObsidianRing) && has(RelicKind::FrostSigil) {
        result.push(RelicResonance::ObsidianFrost2);
    }
    if has(RelicKind::ThunderCore) && has(RelicKind::AetherCrown) {
        result.push(RelicResonance::ThunderAether);
    }
    if has(RelicKind::SolarScarab) && has(RelicKind::AstralHeart) {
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
    if has(RelicKind::GlacierShard) && has(RelicKind::FrostSigil) {
        result.push(RelicResonance::GlacierFrost);
    }
    if has(RelicKind::TempestBell) && has(RelicKind::ThunderCore) {
        result.push(RelicResonance::TempestThunder);
    }
    if has(RelicKind::GoldScarab) && has(RelicKind::SolarScarab) {
        result.push(RelicResonance::GoldScarabSolar);
    }
    if has(RelicKind::BloodRuby) && has(RelicKind::BloodChalice) {
        result.push(RelicResonance::BloodTwin);
    }
    if has(RelicKind::EmeraldLeaf) && has(RelicKind::PhoenixFeather) {
        result.push(RelicResonance::EmeraldPhoenix);
    }
    if has(RelicKind::SapphireEye) && has(RelicKind::AetherCrown) {
        result.push(RelicResonance::SapphireAether);
    }
    if has(RelicKind::IronBuckler) && has(RelicKind::TitanSigil) {
        result.push(RelicResonance::IronTitan2);
    }
    if has(RelicKind::ZephyrPlume) && has(RelicKind::ShadowOrb) {
        result.push(RelicResonance::ZephyrShadow);
    }
    if has(RelicKind::ChronoHourglass) && has(RelicKind::ChronoGear) {
        result.push(RelicResonance::ChronoTwin);
    }
    if has(RelicKind::AbyssalPearl) && has(RelicKind::AstralHeart) {
        result.push(RelicResonance::AbyssalAstral);
    }
    if has(RelicKind::RunicStone) && has(RelicKind::BastionSigil) {
        result.push(RelicResonance::RunicBastion);
    }
    if has(RelicKind::StarlightShard) && has(RelicKind::EchoCrown) {
        result.push(RelicResonance::StarlightEcho);
    }
    if has(RelicKind::SolarisSigilV2) && has(RelicKind::SolarisCoreV2) {
        result.push(RelicResonance::ResonanceV2_1);
    }
    if has(RelicKind::SolarisTotemV2) && has(RelicKind::SolarisReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_2);
    }
    if has(RelicKind::SolarisTalismanV2) && has(RelicKind::SolarisBeaconV2) {
        result.push(RelicResonance::ResonanceV2_3);
    }
    if has(RelicKind::SolarisMirrorV2) && has(RelicKind::SolarisCompassV2) {
        result.push(RelicResonance::ResonanceV2_4);
    }
    if has(RelicKind::SolarisSealV2) && has(RelicKind::SolarisIdolV2) {
        result.push(RelicResonance::ResonanceV2_5);
    }
    if has(RelicKind::VoidbornSigilV2) && has(RelicKind::VoidbornCoreV2) {
        result.push(RelicResonance::ResonanceV2_6);
    }
    if has(RelicKind::VoidbornTotemV2) && has(RelicKind::VoidbornReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_7);
    }
    if has(RelicKind::VoidbornTalismanV2) && has(RelicKind::VoidbornBeaconV2) {
        result.push(RelicResonance::ResonanceV2_8);
    }
    if has(RelicKind::VoidbornMirrorV2) && has(RelicKind::VoidbornCompassV2) {
        result.push(RelicResonance::ResonanceV2_9);
    }
    if has(RelicKind::VoidbornSealV2) && has(RelicKind::VoidbornIdolV2) {
        result.push(RelicResonance::ResonanceV2_10);
    }
    if has(RelicKind::ChronoSigilV2) && has(RelicKind::ChronoCoreV2) {
        result.push(RelicResonance::ResonanceV2_11);
    }
    if has(RelicKind::ChronoTotemV2) && has(RelicKind::ChronoReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_12);
    }
    if has(RelicKind::ChronoTalismanV2) && has(RelicKind::ChronoBeaconV2) {
        result.push(RelicResonance::ResonanceV2_13);
    }
    if has(RelicKind::ChronoMirrorV2) && has(RelicKind::ChronoCompassV2) {
        result.push(RelicResonance::ResonanceV2_14);
    }
    if has(RelicKind::ChronoSealV2) && has(RelicKind::ChronoIdolV2) {
        result.push(RelicResonance::ResonanceV2_15);
    }
    if has(RelicKind::StormSigilV2) && has(RelicKind::StormCoreV2) {
        result.push(RelicResonance::ResonanceV2_16);
    }
    if has(RelicKind::StormTotemV2) && has(RelicKind::StormReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_17);
    }
    if has(RelicKind::StormTalismanV2) && has(RelicKind::StormBeaconV2) {
        result.push(RelicResonance::ResonanceV2_18);
    }
    if has(RelicKind::StormMirrorV2) && has(RelicKind::StormCompassV2) {
        result.push(RelicResonance::ResonanceV2_19);
    }
    if has(RelicKind::StormSealV2) && has(RelicKind::StormIdolV2) {
        result.push(RelicResonance::ResonanceV2_20);
    }
    if has(RelicKind::FrostSigilV2) && has(RelicKind::FrostCoreV2) {
        result.push(RelicResonance::ResonanceV2_21);
    }
    if has(RelicKind::FrostTotemV2) && has(RelicKind::FrostReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_22);
    }
    if has(RelicKind::FrostTalismanV2) && has(RelicKind::FrostBeaconV2) {
        result.push(RelicResonance::ResonanceV2_23);
    }
    if has(RelicKind::FrostMirrorV2) && has(RelicKind::FrostCompassV2) {
        result.push(RelicResonance::ResonanceV2_24);
    }
    if has(RelicKind::FrostSealV2) && has(RelicKind::FrostIdolV2) {
        result.push(RelicResonance::ResonanceV2_25);
    }
    if has(RelicKind::EmberSigilV2) && has(RelicKind::EmberCoreV2) {
        result.push(RelicResonance::ResonanceV2_26);
    }
    if has(RelicKind::EmberTotemV2) && has(RelicKind::EmberReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_27);
    }
    if has(RelicKind::EmberTalismanV2) && has(RelicKind::EmberBeaconV2) {
        result.push(RelicResonance::ResonanceV2_28);
    }
    if has(RelicKind::EmberMirrorV2) && has(RelicKind::EmberCompassV2) {
        result.push(RelicResonance::ResonanceV2_29);
    }
    if has(RelicKind::EmberSealV2) && has(RelicKind::EmberIdolV2) {
        result.push(RelicResonance::ResonanceV2_30);
    }
    if has(RelicKind::VerdantSigilV2) && has(RelicKind::VerdantCoreV2) {
        result.push(RelicResonance::ResonanceV2_31);
    }
    if has(RelicKind::VerdantTotemV2) && has(RelicKind::VerdantReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_32);
    }
    if has(RelicKind::VerdantTalismanV2) && has(RelicKind::VerdantBeaconV2) {
        result.push(RelicResonance::ResonanceV2_33);
    }
    if has(RelicKind::VerdantMirrorV2) && has(RelicKind::VerdantCompassV2) {
        result.push(RelicResonance::ResonanceV2_34);
    }
    if has(RelicKind::VerdantSealV2) && has(RelicKind::VerdantIdolV2) {
        result.push(RelicResonance::ResonanceV2_35);
    }
    if has(RelicKind::ObsidianSigilV2) && has(RelicKind::ObsidianCoreV2) {
        result.push(RelicResonance::ResonanceV2_36);
    }
    if has(RelicKind::ObsidianTotemV2) && has(RelicKind::ObsidianReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_37);
    }
    if has(RelicKind::ObsidianTalismanV2) && has(RelicKind::ObsidianBeaconV2) {
        result.push(RelicResonance::ResonanceV2_38);
    }
    if has(RelicKind::ObsidianMirrorV2) && has(RelicKind::ObsidianCompassV2) {
        result.push(RelicResonance::ResonanceV2_39);
    }
    if has(RelicKind::ObsidianSealV2) && has(RelicKind::ObsidianIdolV2) {
        result.push(RelicResonance::ResonanceV2_40);
    }
    if has(RelicKind::AstralSigilV2) && has(RelicKind::AstralCoreV2) {
        result.push(RelicResonance::ResonanceV2_41);
    }
    if has(RelicKind::AstralTotemV2) && has(RelicKind::AstralReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_42);
    }
    if has(RelicKind::AstralTalismanV2) && has(RelicKind::AstralBeaconV2) {
        result.push(RelicResonance::ResonanceV2_43);
    }
    if has(RelicKind::AstralMirrorV2) && has(RelicKind::AstralCompassV2) {
        result.push(RelicResonance::ResonanceV2_44);
    }
    if has(RelicKind::AstralSealV2) && has(RelicKind::AstralIdolV2) {
        result.push(RelicResonance::ResonanceV2_45);
    }
    if has(RelicKind::AetherSigilV2) && has(RelicKind::AetherCoreV2) {
        result.push(RelicResonance::ResonanceV2_46);
    }
    if has(RelicKind::AetherTotemV2) && has(RelicKind::AetherReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_47);
    }
    if has(RelicKind::AetherTalismanV2) && has(RelicKind::AetherBeaconV2) {
        result.push(RelicResonance::ResonanceV2_48);
    }
    if has(RelicKind::AetherMirrorV2) && has(RelicKind::AetherCompassV2) {
        result.push(RelicResonance::ResonanceV2_49);
    }
    if has(RelicKind::AetherSealV2) && has(RelicKind::AetherIdolV2) {
        result.push(RelicResonance::ResonanceV2_50);
    }
    if has(RelicKind::AbyssalSigilV2) && has(RelicKind::AbyssalCoreV2) {
        result.push(RelicResonance::ResonanceV2_51);
    }
    if has(RelicKind::AbyssalTotemV2) && has(RelicKind::AbyssalReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_52);
    }
    if has(RelicKind::AbyssalTalismanV2) && has(RelicKind::AbyssalBeaconV2) {
        result.push(RelicResonance::ResonanceV2_53);
    }
    if has(RelicKind::AbyssalMirrorV2) && has(RelicKind::AbyssalCompassV2) {
        result.push(RelicResonance::ResonanceV2_54);
    }
    if has(RelicKind::AbyssalSealV2) && has(RelicKind::AbyssalIdolV2) {
        result.push(RelicResonance::ResonanceV2_55);
    }
    if has(RelicKind::RadiantSigilV2) && has(RelicKind::RadiantCoreV2) {
        result.push(RelicResonance::ResonanceV2_56);
    }
    if has(RelicKind::RadiantTotemV2) && has(RelicKind::RadiantReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_57);
    }
    if has(RelicKind::RadiantTalismanV2) && has(RelicKind::RadiantBeaconV2) {
        result.push(RelicResonance::ResonanceV2_58);
    }
    if has(RelicKind::RadiantMirrorV2) && has(RelicKind::RadiantCompassV2) {
        result.push(RelicResonance::ResonanceV2_59);
    }
    if has(RelicKind::RadiantSealV2) && has(RelicKind::RadiantIdolV2) {
        result.push(RelicResonance::ResonanceV2_60);
    }
    if has(RelicKind::RunicSigilV2) && has(RelicKind::RunicCoreV2) {
        result.push(RelicResonance::ResonanceV2_61);
    }
    if has(RelicKind::RunicTotemV2) && has(RelicKind::RunicReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_62);
    }
    if has(RelicKind::RunicTalismanV2) && has(RelicKind::RunicBeaconV2) {
        result.push(RelicResonance::ResonanceV2_63);
    }
    if has(RelicKind::RunicMirrorV2) && has(RelicKind::RunicCompassV2) {
        result.push(RelicResonance::ResonanceV2_64);
    }
    if has(RelicKind::RunicSealV2) && has(RelicKind::RunicIdolV2) {
        result.push(RelicResonance::ResonanceV2_65);
    }
    if has(RelicKind::PrimalSigilV2) && has(RelicKind::PrimalCoreV2) {
        result.push(RelicResonance::ResonanceV2_66);
    }
    if has(RelicKind::PrimalTotemV2) && has(RelicKind::PrimalReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_67);
    }
    if has(RelicKind::PrimalTalismanV2) && has(RelicKind::PrimalBeaconV2) {
        result.push(RelicResonance::ResonanceV2_68);
    }
    if has(RelicKind::PrimalMirrorV2) && has(RelicKind::PrimalCompassV2) {
        result.push(RelicResonance::ResonanceV2_69);
    }
    if has(RelicKind::PrimalSealV2) && has(RelicKind::PrimalIdolV2) {
        result.push(RelicResonance::ResonanceV2_70);
    }
    if has(RelicKind::ApexSigilV2) && has(RelicKind::ApexCoreV2) {
        result.push(RelicResonance::ResonanceV2_71);
    }
    if has(RelicKind::ApexTotemV2) && has(RelicKind::ApexReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_72);
    }
    if has(RelicKind::ApexTalismanV2) && has(RelicKind::ApexBeaconV2) {
        result.push(RelicResonance::ResonanceV2_73);
    }
    if has(RelicKind::ApexMirrorV2) && has(RelicKind::ApexCompassV2) {
        result.push(RelicResonance::ResonanceV2_74);
    }
    if has(RelicKind::ApexSealV2) && has(RelicKind::ApexIdolV2) {
        result.push(RelicResonance::ResonanceV2_75);
    }
    if has(RelicKind::CrimsonSigilV2) && has(RelicKind::CrimsonCoreV2) {
        result.push(RelicResonance::ResonanceV2_76);
    }
    if has(RelicKind::CrimsonTotemV2) && has(RelicKind::CrimsonReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_77);
    }
    if has(RelicKind::CrimsonTalismanV2) && has(RelicKind::CrimsonBeaconV2) {
        result.push(RelicResonance::ResonanceV2_78);
    }
    if has(RelicKind::CrimsonMirrorV2) && has(RelicKind::CrimsonCompassV2) {
        result.push(RelicResonance::ResonanceV2_79);
    }
    if has(RelicKind::CrimsonSealV2) && has(RelicKind::CrimsonIdolV2) {
        result.push(RelicResonance::ResonanceV2_80);
    }
    if has(RelicKind::LunarSigilV2) && has(RelicKind::LunarCoreV2) {
        result.push(RelicResonance::ResonanceV2_81);
    }
    if has(RelicKind::LunarTotemV2) && has(RelicKind::LunarReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_82);
    }
    if has(RelicKind::LunarTalismanV2) && has(RelicKind::LunarBeaconV2) {
        result.push(RelicResonance::ResonanceV2_83);
    }
    if has(RelicKind::LunarMirrorV2) && has(RelicKind::LunarCompassV2) {
        result.push(RelicResonance::ResonanceV2_84);
    }
    if has(RelicKind::LunarSealV2) && has(RelicKind::LunarIdolV2) {
        result.push(RelicResonance::ResonanceV2_85);
    }
    if has(RelicKind::SpectralSigilV2) && has(RelicKind::SpectralCoreV2) {
        result.push(RelicResonance::ResonanceV2_86);
    }
    if has(RelicKind::SpectralTotemV2) && has(RelicKind::SpectralReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_87);
    }
    if has(RelicKind::SpectralTalismanV2) && has(RelicKind::SpectralBeaconV2) {
        result.push(RelicResonance::ResonanceV2_88);
    }
    if has(RelicKind::SpectralMirrorV2) && has(RelicKind::SpectralCompassV2) {
        result.push(RelicResonance::ResonanceV2_89);
    }
    if has(RelicKind::SpectralSealV2) && has(RelicKind::SpectralIdolV2) {
        result.push(RelicResonance::ResonanceV2_90);
    }
    if has(RelicKind::TitanSigilV2) && has(RelicKind::TitanCoreV2) {
        result.push(RelicResonance::ResonanceV2_91);
    }
    if has(RelicKind::TitanTotemV2) && has(RelicKind::TitanReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_92);
    }
    if has(RelicKind::TitanTalismanV2) && has(RelicKind::TitanBeaconV2) {
        result.push(RelicResonance::ResonanceV2_93);
    }
    if has(RelicKind::TitanMirrorV2) && has(RelicKind::TitanCompassV2) {
        result.push(RelicResonance::ResonanceV2_94);
    }
    if has(RelicKind::TitanSealV2) && has(RelicKind::TitanIdolV2) {
        result.push(RelicResonance::ResonanceV2_95);
    }
    if has(RelicKind::NexusSigilV2) && has(RelicKind::NexusCoreV2) {
        result.push(RelicResonance::ResonanceV2_96);
    }
    if has(RelicKind::NexusTotemV2) && has(RelicKind::NexusReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_97);
    }
    if has(RelicKind::NexusTalismanV2) && has(RelicKind::NexusBeaconV2) {
        result.push(RelicResonance::ResonanceV2_98);
    }
    if has(RelicKind::NexusMirrorV2) && has(RelicKind::NexusCompassV2) {
        result.push(RelicResonance::ResonanceV2_99);
    }
    if has(RelicKind::NexusSealV2) && has(RelicKind::NexusIdolV2) {
        result.push(RelicResonance::ResonanceV2_100);
    }
    if has(RelicKind::SolarisSigilV2) && has(RelicKind::SolarisCoreV2) {
        result.push(RelicResonance::ResonanceV2_101);
    }
    if has(RelicKind::SolarisTotemV2) && has(RelicKind::SolarisReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_102);
    }
    if has(RelicKind::SolarisTalismanV2) && has(RelicKind::SolarisBeaconV2) {
        result.push(RelicResonance::ResonanceV2_103);
    }
    if has(RelicKind::SolarisMirrorV2) && has(RelicKind::SolarisCompassV2) {
        result.push(RelicResonance::ResonanceV2_104);
    }
    if has(RelicKind::SolarisSealV2) && has(RelicKind::SolarisIdolV2) {
        result.push(RelicResonance::ResonanceV2_105);
    }
    if has(RelicKind::VoidbornSigilV2) && has(RelicKind::VoidbornCoreV2) {
        result.push(RelicResonance::ResonanceV2_106);
    }
    if has(RelicKind::VoidbornTotemV2) && has(RelicKind::VoidbornReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_107);
    }
    if has(RelicKind::VoidbornTalismanV2) && has(RelicKind::VoidbornBeaconV2) {
        result.push(RelicResonance::ResonanceV2_108);
    }
    if has(RelicKind::VoidbornMirrorV2) && has(RelicKind::VoidbornCompassV2) {
        result.push(RelicResonance::ResonanceV2_109);
    }
    if has(RelicKind::VoidbornSealV2) && has(RelicKind::VoidbornIdolV2) {
        result.push(RelicResonance::ResonanceV2_110);
    }
    if has(RelicKind::ChronoSigilV2) && has(RelicKind::ChronoCoreV2) {
        result.push(RelicResonance::ResonanceV2_111);
    }
    if has(RelicKind::ChronoTotemV2) && has(RelicKind::ChronoReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_112);
    }
    if has(RelicKind::ChronoTalismanV2) && has(RelicKind::ChronoBeaconV2) {
        result.push(RelicResonance::ResonanceV2_113);
    }
    if has(RelicKind::ChronoMirrorV2) && has(RelicKind::ChronoCompassV2) {
        result.push(RelicResonance::ResonanceV2_114);
    }
    if has(RelicKind::ChronoSealV2) && has(RelicKind::ChronoIdolV2) {
        result.push(RelicResonance::ResonanceV2_115);
    }
    if has(RelicKind::StormSigilV2) && has(RelicKind::StormCoreV2) {
        result.push(RelicResonance::ResonanceV2_116);
    }
    if has(RelicKind::StormTotemV2) && has(RelicKind::StormReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_117);
    }
    if has(RelicKind::StormTalismanV2) && has(RelicKind::StormBeaconV2) {
        result.push(RelicResonance::ResonanceV2_118);
    }
    if has(RelicKind::StormMirrorV2) && has(RelicKind::StormCompassV2) {
        result.push(RelicResonance::ResonanceV2_119);
    }
    if has(RelicKind::StormSealV2) && has(RelicKind::StormIdolV2) {
        result.push(RelicResonance::ResonanceV2_120);
    }
    if has(RelicKind::FrostSigilV2) && has(RelicKind::FrostCoreV2) {
        result.push(RelicResonance::ResonanceV2_121);
    }
    if has(RelicKind::FrostTotemV2) && has(RelicKind::FrostReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_122);
    }
    if has(RelicKind::FrostTalismanV2) && has(RelicKind::FrostBeaconV2) {
        result.push(RelicResonance::ResonanceV2_123);
    }
    if has(RelicKind::FrostMirrorV2) && has(RelicKind::FrostCompassV2) {
        result.push(RelicResonance::ResonanceV2_124);
    }
    if has(RelicKind::FrostSealV2) && has(RelicKind::FrostIdolV2) {
        result.push(RelicResonance::ResonanceV2_125);
    }
    if has(RelicKind::EmberSigilV2) && has(RelicKind::EmberCoreV2) {
        result.push(RelicResonance::ResonanceV2_126);
    }
    if has(RelicKind::EmberTotemV2) && has(RelicKind::EmberReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_127);
    }
    if has(RelicKind::EmberTalismanV2) && has(RelicKind::EmberBeaconV2) {
        result.push(RelicResonance::ResonanceV2_128);
    }
    if has(RelicKind::EmberMirrorV2) && has(RelicKind::EmberCompassV2) {
        result.push(RelicResonance::ResonanceV2_129);
    }
    if has(RelicKind::EmberSealV2) && has(RelicKind::EmberIdolV2) {
        result.push(RelicResonance::ResonanceV2_130);
    }
    if has(RelicKind::VerdantSigilV2) && has(RelicKind::VerdantCoreV2) {
        result.push(RelicResonance::ResonanceV2_131);
    }
    if has(RelicKind::VerdantTotemV2) && has(RelicKind::VerdantReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_132);
    }
    if has(RelicKind::VerdantTalismanV2) && has(RelicKind::VerdantBeaconV2) {
        result.push(RelicResonance::ResonanceV2_133);
    }
    if has(RelicKind::VerdantMirrorV2) && has(RelicKind::VerdantCompassV2) {
        result.push(RelicResonance::ResonanceV2_134);
    }
    if has(RelicKind::VerdantSealV2) && has(RelicKind::VerdantIdolV2) {
        result.push(RelicResonance::ResonanceV2_135);
    }
    if has(RelicKind::ObsidianSigilV2) && has(RelicKind::ObsidianCoreV2) {
        result.push(RelicResonance::ResonanceV2_136);
    }
    if has(RelicKind::ObsidianTotemV2) && has(RelicKind::ObsidianReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_137);
    }
    if has(RelicKind::ObsidianTalismanV2) && has(RelicKind::ObsidianBeaconV2) {
        result.push(RelicResonance::ResonanceV2_138);
    }
    if has(RelicKind::ObsidianMirrorV2) && has(RelicKind::ObsidianCompassV2) {
        result.push(RelicResonance::ResonanceV2_139);
    }
    if has(RelicKind::ObsidianSealV2) && has(RelicKind::ObsidianIdolV2) {
        result.push(RelicResonance::ResonanceV2_140);
    }
    if has(RelicKind::AstralSigilV2) && has(RelicKind::AstralCoreV2) {
        result.push(RelicResonance::ResonanceV2_141);
    }
    if has(RelicKind::AstralTotemV2) && has(RelicKind::AstralReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_142);
    }
    if has(RelicKind::AstralTalismanV2) && has(RelicKind::AstralBeaconV2) {
        result.push(RelicResonance::ResonanceV2_143);
    }
    if has(RelicKind::AstralMirrorV2) && has(RelicKind::AstralCompassV2) {
        result.push(RelicResonance::ResonanceV2_144);
    }
    if has(RelicKind::AstralSealV2) && has(RelicKind::AstralIdolV2) {
        result.push(RelicResonance::ResonanceV2_145);
    }
    if has(RelicKind::AetherSigilV2) && has(RelicKind::AetherCoreV2) {
        result.push(RelicResonance::ResonanceV2_146);
    }
    if has(RelicKind::AetherTotemV2) && has(RelicKind::AetherReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_147);
    }
    if has(RelicKind::AetherTalismanV2) && has(RelicKind::AetherBeaconV2) {
        result.push(RelicResonance::ResonanceV2_148);
    }
    if has(RelicKind::AetherMirrorV2) && has(RelicKind::AetherCompassV2) {
        result.push(RelicResonance::ResonanceV2_149);
    }
    if has(RelicKind::AetherSealV2) && has(RelicKind::AetherIdolV2) {
        result.push(RelicResonance::ResonanceV2_150);
    }
    if has(RelicKind::AbyssalSigilV2) && has(RelicKind::AbyssalCoreV2) {
        result.push(RelicResonance::ResonanceV2_151);
    }
    if has(RelicKind::AbyssalTotemV2) && has(RelicKind::AbyssalReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_152);
    }
    if has(RelicKind::AbyssalTalismanV2) && has(RelicKind::AbyssalBeaconV2) {
        result.push(RelicResonance::ResonanceV2_153);
    }
    if has(RelicKind::AbyssalMirrorV2) && has(RelicKind::AbyssalCompassV2) {
        result.push(RelicResonance::ResonanceV2_154);
    }
    if has(RelicKind::AbyssalSealV2) && has(RelicKind::AbyssalIdolV2) {
        result.push(RelicResonance::ResonanceV2_155);
    }
    if has(RelicKind::RadiantSigilV2) && has(RelicKind::RadiantCoreV2) {
        result.push(RelicResonance::ResonanceV2_156);
    }
    if has(RelicKind::RadiantTotemV2) && has(RelicKind::RadiantReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_157);
    }
    if has(RelicKind::RadiantTalismanV2) && has(RelicKind::RadiantBeaconV2) {
        result.push(RelicResonance::ResonanceV2_158);
    }
    if has(RelicKind::RadiantMirrorV2) && has(RelicKind::RadiantCompassV2) {
        result.push(RelicResonance::ResonanceV2_159);
    }
    if has(RelicKind::RadiantSealV2) && has(RelicKind::RadiantIdolV2) {
        result.push(RelicResonance::ResonanceV2_160);
    }
    if has(RelicKind::RunicSigilV2) && has(RelicKind::RunicCoreV2) {
        result.push(RelicResonance::ResonanceV2_161);
    }
    if has(RelicKind::RunicTotemV2) && has(RelicKind::RunicReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_162);
    }
    if has(RelicKind::RunicTalismanV2) && has(RelicKind::RunicBeaconV2) {
        result.push(RelicResonance::ResonanceV2_163);
    }
    if has(RelicKind::RunicMirrorV2) && has(RelicKind::RunicCompassV2) {
        result.push(RelicResonance::ResonanceV2_164);
    }
    if has(RelicKind::RunicSealV2) && has(RelicKind::RunicIdolV2) {
        result.push(RelicResonance::ResonanceV2_165);
    }
    if has(RelicKind::PrimalSigilV2) && has(RelicKind::PrimalCoreV2) {
        result.push(RelicResonance::ResonanceV2_166);
    }
    if has(RelicKind::PrimalTotemV2) && has(RelicKind::PrimalReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_167);
    }
    if has(RelicKind::PrimalTalismanV2) && has(RelicKind::PrimalBeaconV2) {
        result.push(RelicResonance::ResonanceV2_168);
    }
    if has(RelicKind::PrimalMirrorV2) && has(RelicKind::PrimalCompassV2) {
        result.push(RelicResonance::ResonanceV2_169);
    }
    if has(RelicKind::PrimalSealV2) && has(RelicKind::PrimalIdolV2) {
        result.push(RelicResonance::ResonanceV2_170);
    }
    if has(RelicKind::ApexSigilV2) && has(RelicKind::ApexCoreV2) {
        result.push(RelicResonance::ResonanceV2_171);
    }
    if has(RelicKind::ApexTotemV2) && has(RelicKind::ApexReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_172);
    }
    if has(RelicKind::ApexTalismanV2) && has(RelicKind::ApexBeaconV2) {
        result.push(RelicResonance::ResonanceV2_173);
    }
    if has(RelicKind::ApexMirrorV2) && has(RelicKind::ApexCompassV2) {
        result.push(RelicResonance::ResonanceV2_174);
    }
    if has(RelicKind::ApexSealV2) && has(RelicKind::ApexIdolV2) {
        result.push(RelicResonance::ResonanceV2_175);
    }
    if has(RelicKind::CrimsonSigilV2) && has(RelicKind::CrimsonCoreV2) {
        result.push(RelicResonance::ResonanceV2_176);
    }
    if has(RelicKind::CrimsonTotemV2) && has(RelicKind::CrimsonReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_177);
    }
    if has(RelicKind::CrimsonTalismanV2) && has(RelicKind::CrimsonBeaconV2) {
        result.push(RelicResonance::ResonanceV2_178);
    }
    if has(RelicKind::CrimsonMirrorV2) && has(RelicKind::CrimsonCompassV2) {
        result.push(RelicResonance::ResonanceV2_179);
    }
    if has(RelicKind::CrimsonSealV2) && has(RelicKind::CrimsonIdolV2) {
        result.push(RelicResonance::ResonanceV2_180);
    }
    if has(RelicKind::LunarSigilV2) && has(RelicKind::LunarCoreV2) {
        result.push(RelicResonance::ResonanceV2_181);
    }
    if has(RelicKind::LunarTotemV2) && has(RelicKind::LunarReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_182);
    }
    if has(RelicKind::LunarTalismanV2) && has(RelicKind::LunarBeaconV2) {
        result.push(RelicResonance::ResonanceV2_183);
    }
    if has(RelicKind::LunarMirrorV2) && has(RelicKind::LunarCompassV2) {
        result.push(RelicResonance::ResonanceV2_184);
    }
    if has(RelicKind::LunarSealV2) && has(RelicKind::LunarIdolV2) {
        result.push(RelicResonance::ResonanceV2_185);
    }
    if has(RelicKind::SpectralSigilV2) && has(RelicKind::SpectralCoreV2) {
        result.push(RelicResonance::ResonanceV2_186);
    }
    if has(RelicKind::SpectralTotemV2) && has(RelicKind::SpectralReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_187);
    }
    if has(RelicKind::SpectralTalismanV2) && has(RelicKind::SpectralBeaconV2) {
        result.push(RelicResonance::ResonanceV2_188);
    }
    if has(RelicKind::SpectralMirrorV2) && has(RelicKind::SpectralCompassV2) {
        result.push(RelicResonance::ResonanceV2_189);
    }
    if has(RelicKind::SpectralSealV2) && has(RelicKind::SpectralIdolV2) {
        result.push(RelicResonance::ResonanceV2_190);
    }
    if has(RelicKind::TitanSigilV2) && has(RelicKind::TitanCoreV2) {
        result.push(RelicResonance::ResonanceV2_191);
    }
    if has(RelicKind::TitanTotemV2) && has(RelicKind::TitanReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_192);
    }
    if has(RelicKind::TitanTalismanV2) && has(RelicKind::TitanBeaconV2) {
        result.push(RelicResonance::ResonanceV2_193);
    }
    if has(RelicKind::TitanMirrorV2) && has(RelicKind::TitanCompassV2) {
        result.push(RelicResonance::ResonanceV2_194);
    }
    if has(RelicKind::TitanSealV2) && has(RelicKind::TitanIdolV2) {
        result.push(RelicResonance::ResonanceV2_195);
    }
    if has(RelicKind::NexusSigilV2) && has(RelicKind::NexusCoreV2) {
        result.push(RelicResonance::ResonanceV2_196);
    }
    if has(RelicKind::NexusTotemV2) && has(RelicKind::NexusReliquaryV2) {
        result.push(RelicResonance::ResonanceV2_197);
    }
    if has(RelicKind::NexusTalismanV2) && has(RelicKind::NexusBeaconV2) {
        result.push(RelicResonance::ResonanceV2_198);
    }
    if has(RelicKind::NexusMirrorV2) && has(RelicKind::NexusCompassV2) {
        result.push(RelicResonance::ResonanceV2_199);
    }
    if has(RelicKind::NexusSealV2) && has(RelicKind::NexusIdolV2) {
        result.push(RelicResonance::ResonanceV2_200);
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
