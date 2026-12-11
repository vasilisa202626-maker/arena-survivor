//! Intermission shop catalogue and deterministic offer generation.
use crate::game::{Game, Passive, PassiveKind, WeaponKind};
use crate::rng::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopItem {
    Weapon(WeaponKind),
    Medkit,
    Vitality,
    Might,
    Magnet,
    GoldCache,
    RerollToken,
    Passive(PassiveKind),
    CursePact,
    ChronoCell,
    CritLens,
    ArmorPlating,
    GreedCharm,
    AreaAmplifier,
    HasteInjector,
    RegenModule,
    LuckCharm,
    BigMedkit,
    GrandGoldCache,
    DoubleReroll,
    OverchargeCore,
    TitanHeartShop,
    BattleFrenzy,
    MagnetArray,
    ChronoBattery,
    SniperOptics,
    HeavyPlating,
    MerchantSeal,
    ExpansionCore,
    TurboBooster,
    NanoRepair,
    FortuneClover,
    FullRecovery,
    TreasuryBox,
    TripleReroll,
    VanguardKit,
    StormKit,
    SolarisPackV2_1,
    VoidbornPackV2_2,
    ChronoPackV2_3,
    StormPackV2_4,
    FrostPackV2_5,
    EmberPackV2_6,
    VerdantPackV2_7,
    ObsidianPackV2_8,
    AstralPackV2_9,
    AetherPackV2_10,
    AbyssalPackV2_11,
    RadiantPackV2_12,
    RunicPackV2_13,
    PrimalPackV2_14,
    ApexPackV2_15,
    CrimsonPackV2_16,
    LunarPackV2_17,
    SpectralPackV2_18,
    TitanPackV2_19,
    NexusPackV2_20,
    SolarisPackV2_21,
    VoidbornPackV2_22,
    ChronoPackV2_23,
    StormPackV2_24,
    FrostPackV2_25,
    EmberPackV2_26,
    VerdantPackV2_27,
    ObsidianPackV2_28,
    AstralPackV2_29,
    AetherPackV2_30,
    AbyssalPackV2_31,
    RadiantPackV2_32,
    RunicPackV2_33,
    PrimalPackV2_34,
    ApexPackV2_35,
    CrimsonPackV2_36,
    LunarPackV2_37,
    SpectralPackV2_38,
    TitanPackV2_39,
    NexusPackV2_40,
    SolarisPackV2_41,
    VoidbornPackV2_42,
    ChronoPackV2_43,
    StormPackV2_44,
    FrostPackV2_45,
    EmberPackV2_46,
    VerdantPackV2_47,
    ObsidianPackV2_48,
    AstralPackV2_49,
    AetherPackV2_50,
    AbyssalPackV2_51,
    RadiantPackV2_52,
    RunicPackV2_53,
    PrimalPackV2_54,
    ApexPackV2_55,
    CrimsonPackV2_56,
    LunarPackV2_57,
    SpectralPackV2_58,
    TitanPackV2_59,
    NexusPackV2_60,
    SolarisPackV2_61,
    VoidbornPackV2_62,
    ChronoPackV2_63,
    StormPackV2_64,
    FrostPackV2_65,
    EmberPackV2_66,
    VerdantPackV2_67,
    ObsidianPackV2_68,
    AstralPackV2_69,
    AetherPackV2_70,
    AbyssalPackV2_71,
    RadiantPackV2_72,
    RunicPackV2_73,
    PrimalPackV2_74,
    ApexPackV2_75,
    CrimsonPackV2_76,
    LunarPackV2_77,
    SpectralPackV2_78,
    TitanPackV2_79,
    NexusPackV2_80,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopOffer {
    pub item: ShopItem,
    pub price: u32,
}

impl ShopItem {
    pub const CATALOG: [ShopItem; 131] = [
        Self::Weapon(WeaponKind::Pistol),
        Self::Weapon(WeaponKind::Shotgun),
        Self::Weapon(WeaponKind::Orbit),
        Self::Weapon(WeaponKind::Aura),
        Self::Weapon(WeaponKind::Knife),
        Self::Weapon(WeaponKind::Lightning),
        Self::Weapon(WeaponKind::Boomerang),
        Self::Weapon(WeaponKind::Mine),
        Self::Medkit,
        Self::Vitality,
        Self::Might,
        Self::Magnet,
        Self::GoldCache,
        Self::RerollToken,
        Self::Passive(PassiveKind::Might),
        Self::Passive(PassiveKind::Armor),
        Self::Passive(PassiveKind::Regen),
        Self::Passive(PassiveKind::Haste),
        Self::Passive(PassiveKind::Area),
        Self::Passive(PassiveKind::Cooldown),
        Self::Passive(PassiveKind::Magnet),
        Self::Passive(PassiveKind::Luck),
        Self::CursePact,
        Self::ChronoCell,
        Self::CritLens,
        Self::ArmorPlating,
        Self::GreedCharm,
        Self::AreaAmplifier,
        Self::HasteInjector,
        Self::RegenModule,
        Self::LuckCharm,
        Self::BigMedkit,
        Self::GrandGoldCache,
        Self::DoubleReroll,
        Self::OverchargeCore,
        Self::TitanHeartShop,
        Self::BattleFrenzy,
        Self::MagnetArray,
        Self::ChronoBattery,
        Self::SniperOptics,
        Self::HeavyPlating,
        Self::MerchantSeal,
        Self::ExpansionCore,
        Self::TurboBooster,
        Self::NanoRepair,
        Self::FortuneClover,
        Self::FullRecovery,
        Self::TreasuryBox,
        Self::TripleReroll,
        Self::VanguardKit,
        Self::StormKit,
        Self::SolarisPackV2_1,
        Self::VoidbornPackV2_2,
        Self::ChronoPackV2_3,
        Self::StormPackV2_4,
        Self::FrostPackV2_5,
        Self::EmberPackV2_6,
        Self::VerdantPackV2_7,
        Self::ObsidianPackV2_8,
        Self::AstralPackV2_9,
        Self::AetherPackV2_10,
        Self::AbyssalPackV2_11,
        Self::RadiantPackV2_12,
        Self::RunicPackV2_13,
        Self::PrimalPackV2_14,
        Self::ApexPackV2_15,
        Self::CrimsonPackV2_16,
        Self::LunarPackV2_17,
        Self::SpectralPackV2_18,
        Self::TitanPackV2_19,
        Self::NexusPackV2_20,
        Self::SolarisPackV2_21,
        Self::VoidbornPackV2_22,
        Self::ChronoPackV2_23,
        Self::StormPackV2_24,
        Self::FrostPackV2_25,
        Self::EmberPackV2_26,
        Self::VerdantPackV2_27,
        Self::ObsidianPackV2_28,
        Self::AstralPackV2_29,
        Self::AetherPackV2_30,
        Self::AbyssalPackV2_31,
        Self::RadiantPackV2_32,
        Self::RunicPackV2_33,
        Self::PrimalPackV2_34,
        Self::ApexPackV2_35,
        Self::CrimsonPackV2_36,
        Self::LunarPackV2_37,
        Self::SpectralPackV2_38,
        Self::TitanPackV2_39,
        Self::NexusPackV2_40,
        Self::SolarisPackV2_41,
        Self::VoidbornPackV2_42,
        Self::ChronoPackV2_43,
        Self::StormPackV2_44,
        Self::FrostPackV2_45,
        Self::EmberPackV2_46,
        Self::VerdantPackV2_47,
        Self::ObsidianPackV2_48,
        Self::AstralPackV2_49,
        Self::AetherPackV2_50,
        Self::AbyssalPackV2_51,
        Self::RadiantPackV2_52,
        Self::RunicPackV2_53,
        Self::PrimalPackV2_54,
        Self::ApexPackV2_55,
        Self::CrimsonPackV2_56,
        Self::LunarPackV2_57,
        Self::SpectralPackV2_58,
        Self::TitanPackV2_59,
        Self::NexusPackV2_60,
        Self::SolarisPackV2_61,
        Self::VoidbornPackV2_62,
        Self::ChronoPackV2_63,
        Self::StormPackV2_64,
        Self::FrostPackV2_65,
        Self::EmberPackV2_66,
        Self::VerdantPackV2_67,
        Self::ObsidianPackV2_68,
        Self::AstralPackV2_69,
        Self::AetherPackV2_70,
        Self::AbyssalPackV2_71,
        Self::RadiantPackV2_72,
        Self::RunicPackV2_73,
        Self::PrimalPackV2_74,
        Self::ApexPackV2_75,
        Self::CrimsonPackV2_76,
        Self::LunarPackV2_77,
        Self::SpectralPackV2_78,
        Self::TitanPackV2_79,
        Self::NexusPackV2_80,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Weapon(kind) => kind.name(),
            Self::Medkit => "Аптечка",
            Self::Vitality => "Кристалл жизни",
            Self::Might => "Боевой стимулятор",
            Self::Magnet => "Магнитный модуль",
            Self::GoldCache => "Золотой тайник",
            Self::RerollToken => "Жетон переброса",
            Self::Passive(kind) => kind.name(),
            Self::CursePact => "Печать проклятия",
            Self::ChronoCell => "Хроно-модуль",
            Self::CritLens => "Оптический прицел",
            Self::ArmorPlating => "Бронепластина",
            Self::GreedCharm => "Талисман наживы",
            Self::AreaAmplifier => "Усилитель области",
            Self::HasteInjector => "Ускоритель шага",
            Self::RegenModule => "Модуль регенерации",
            Self::LuckCharm => "Талисман удачи",
            Self::BigMedkit => "Полевой госпиталь",
            Self::GrandGoldCache => "Большой тайник",
            Self::DoubleReroll => "Двойной переброс",
            Self::OverchargeCore => "Ядро перегрузки",
            Self::TitanHeartShop => "Сердце титана",
            Self::BattleFrenzy => "Боевой раж",
            Self::MagnetArray => "Магнитная решётка",
            Self::ChronoBattery => "Хроно-батарея",
            Self::SniperOptics => "Снайперская оптика",
            Self::HeavyPlating => "Тяжёлая броня",
            Self::MerchantSeal => "Печать купца",
            Self::ExpansionCore => "Ядро расширения",
            Self::TurboBooster => "Турбо-ускоритель",
            Self::NanoRepair => "Нано-регенерация",
            Self::FortuneClover => "Клевер удачи",
            Self::FullRecovery => "Полное восстановление",
            Self::TreasuryBox => "Королевский сундук",
            Self::TripleReroll => "Тройной переброс",
            Self::VanguardKit => "Набор авангарда",
            Self::StormKit => "Набор бури",
            Self::SolarisPackV2_1 => "Солярис набор #1",
            Self::VoidbornPackV2_2 => "Пустотный набор #2",
            Self::ChronoPackV2_3 => "Хроно набор #3",
            Self::StormPackV2_4 => "Грозовой набор #4",
            Self::FrostPackV2_5 => "Ледяной набор #5",
            Self::EmberPackV2_6 => "Пылающий набор #6",
            Self::VerdantPackV2_7 => "Изумрудный набор #7",
            Self::ObsidianPackV2_8 => "Обсидиановый набор #8",
            Self::AstralPackV2_9 => "Астральный набор #9",
            Self::AetherPackV2_10 => "Эфирный набор #10",
            Self::AbyssalPackV2_11 => "Бездны набор #11",
            Self::RadiantPackV2_12 => "Лучистый набор #12",
            Self::RunicPackV2_13 => "Рунический набор #13",
            Self::PrimalPackV2_14 => "Первородный набор #14",
            Self::ApexPackV2_15 => "Вершинный набор #15",
            Self::CrimsonPackV2_16 => "Багровый набор #16",
            Self::LunarPackV2_17 => "Лунный набор #17",
            Self::SpectralPackV2_18 => "Призрачный набор #18",
            Self::TitanPackV2_19 => "Титанический набор #19",
            Self::NexusPackV2_20 => "Нексусный набор #20",
            Self::SolarisPackV2_21 => "Солярис набор #21",
            Self::VoidbornPackV2_22 => "Пустотный набор #22",
            Self::ChronoPackV2_23 => "Хроно набор #23",
            Self::StormPackV2_24 => "Грозовой набор #24",
            Self::FrostPackV2_25 => "Ледяной набор #25",
            Self::EmberPackV2_26 => "Пылающий набор #26",
            Self::VerdantPackV2_27 => "Изумрудный набор #27",
            Self::ObsidianPackV2_28 => "Обсидиановый набор #28",
            Self::AstralPackV2_29 => "Астральный набор #29",
            Self::AetherPackV2_30 => "Эфирный набор #30",
            Self::AbyssalPackV2_31 => "Бездны набор #31",
            Self::RadiantPackV2_32 => "Лучистый набор #32",
            Self::RunicPackV2_33 => "Рунический набор #33",
            Self::PrimalPackV2_34 => "Первородный набор #34",
            Self::ApexPackV2_35 => "Вершинный набор #35",
            Self::CrimsonPackV2_36 => "Багровый набор #36",
            Self::LunarPackV2_37 => "Лунный набор #37",
            Self::SpectralPackV2_38 => "Призрачный набор #38",
            Self::TitanPackV2_39 => "Титанический набор #39",
            Self::NexusPackV2_40 => "Нексусный набор #40",
            Self::SolarisPackV2_41 => "Солярис набор #41",
            Self::VoidbornPackV2_42 => "Пустотный набор #42",
            Self::ChronoPackV2_43 => "Хроно набор #43",
            Self::StormPackV2_44 => "Грозовой набор #44",
            Self::FrostPackV2_45 => "Ледяной набор #45",
            Self::EmberPackV2_46 => "Пылающий набор #46",
            Self::VerdantPackV2_47 => "Изумрудный набор #47",
            Self::ObsidianPackV2_48 => "Обсидиановый набор #48",
            Self::AstralPackV2_49 => "Астральный набор #49",
            Self::AetherPackV2_50 => "Эфирный набор #50",
            Self::AbyssalPackV2_51 => "Бездны набор #51",
            Self::RadiantPackV2_52 => "Лучистый набор #52",
            Self::RunicPackV2_53 => "Рунический набор #53",
            Self::PrimalPackV2_54 => "Первородный набор #54",
            Self::ApexPackV2_55 => "Вершинный набор #55",
            Self::CrimsonPackV2_56 => "Багровый набор #56",
            Self::LunarPackV2_57 => "Лунный набор #57",
            Self::SpectralPackV2_58 => "Призрачный набор #58",
            Self::TitanPackV2_59 => "Титанический набор #59",
            Self::NexusPackV2_60 => "Нексусный набор #60",
            Self::SolarisPackV2_61 => "Солярис набор #61",
            Self::VoidbornPackV2_62 => "Пустотный набор #62",
            Self::ChronoPackV2_63 => "Хроно набор #63",
            Self::StormPackV2_64 => "Грозовой набор #64",
            Self::FrostPackV2_65 => "Ледяной набор #65",
            Self::EmberPackV2_66 => "Пылающий набор #66",
            Self::VerdantPackV2_67 => "Изумрудный набор #67",
            Self::ObsidianPackV2_68 => "Обсидиановый набор #68",
            Self::AstralPackV2_69 => "Астральный набор #69",
            Self::AetherPackV2_70 => "Эфирный набор #70",
            Self::AbyssalPackV2_71 => "Бездны набор #71",
            Self::RadiantPackV2_72 => "Лучистый набор #72",
            Self::RunicPackV2_73 => "Рунический набор #73",
            Self::PrimalPackV2_74 => "Первородный набор #74",
            Self::ApexPackV2_75 => "Вершинный набор #75",
            Self::CrimsonPackV2_76 => "Багровый набор #76",
            Self::LunarPackV2_77 => "Лунный набор #77",
            Self::SpectralPackV2_78 => "Призрачный набор #78",
            Self::TitanPackV2_79 => "Титанический набор #79",
            Self::NexusPackV2_80 => "Нексусный набор #80",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Weapon(_) => "получить оружие или усилить имеющееся",
            Self::Medkit => "восстановить 40% максимального HP",
            Self::Vitality => "+12 максимального HP и лечение на 12",
            Self::Might => "+8% мощи до конца забега",
            Self::Magnet => "+25% радиуса сбора до конца забега",
            Self::GoldCache => "получить 25 золота текущего забега",
            Self::RerollToken => "+1 реролл карточек улучшения",
            Self::Passive(kind) => kind.description(),
            Self::CursePact => "+1 проклятие (+20% зол., +15% опыта, враги сильнее)",
            Self::ChronoCell => "-4% перезарядки до конца забега",
            Self::CritLens => "+5% шанса крита до конца забега",
            Self::ArmorPlating => "+1 броня до конца забега",
            Self::GreedCharm => "+15% жадности до конца забега",
            Self::AreaAmplifier => "+10% площади до конца забега",
            Self::HasteInjector => "+15 скорости до конца забега",
            Self::RegenModule => "+0,4 HP/с до конца забега",
            Self::LuckCharm => "+12% удачи до конца забега",
            Self::BigMedkit => "восстановить 75% максимального HP",
            Self::GrandGoldCache => "получить 60 золота текущего забега",
            Self::DoubleReroll => "+2 реролла карточек улучшения",
            Self::OverchargeCore => "+12% мощи и +4% крита до конца забега",
            Self::TitanHeartShop => "+24 макс. HP и лечение на 24",
            Self::BattleFrenzy => "+15% мощи до конца забега",
            Self::MagnetArray => "+40% радиуса сбора до конца забега",
            Self::ChronoBattery => "-7% перезарядки до конца забега",
            Self::SniperOptics => "+8% шанса крита до конца забега",
            Self::HeavyPlating => "+2 брони до конца забега",
            Self::MerchantSeal => "+25% жадности до конца забега",
            Self::ExpansionCore => "+16% площади до конца забега",
            Self::TurboBooster => "+25 скорости до конца забега",
            Self::NanoRepair => "+0,7 HP/с до конца забега",
            Self::FortuneClover => "+20% удачи до конца забега",
            Self::FullRecovery => "восстановить 100% максимального HP",
            Self::TreasuryBox => "получить 100 золота текущего забега",
            Self::TripleReroll => "+3 реролла карточек улучшения",
            Self::VanguardKit => "+1,5 брони и +16 макс. HP",
            Self::StormKit => "+10% мощи и -5% перезарядки",
            Self::SolarisPackV2_1 => "+8% мощи и +4% крита",
            Self::VoidbornPackV2_2 => "+14 макс. HP и +1 брони",
            Self::ChronoPackV2_3 => "+12 скорости и -4% перезарядки",
            Self::StormPackV2_4 => "+10% площади и +10% удачи",
            Self::FrostPackV2_5 => "+8% мощи и +4% крита",
            Self::EmberPackV2_6 => "+14 макс. HP и +1 брони",
            Self::VerdantPackV2_7 => "+12 скорости и -4% перезарядки",
            Self::ObsidianPackV2_8 => "+10% площади и +10% удачи",
            Self::AstralPackV2_9 => "+8% мощи и +4% крита",
            Self::AetherPackV2_10 => "+14 макс. HP и +1 брони",
            Self::AbyssalPackV2_11 => "+12 скорости и -4% перезарядки",
            Self::RadiantPackV2_12 => "+10% площади и +10% удачи",
            Self::RunicPackV2_13 => "+8% мощи и +4% крита",
            Self::PrimalPackV2_14 => "+14 макс. HP и +1 брони",
            Self::ApexPackV2_15 => "+12 скорости и -4% перезарядки",
            Self::CrimsonPackV2_16 => "+10% площади и +10% удачи",
            Self::LunarPackV2_17 => "+8% мощи и +4% крита",
            Self::SpectralPackV2_18 => "+14 макс. HP и +1 брони",
            Self::TitanPackV2_19 => "+12 скорости и -4% перезарядки",
            Self::NexusPackV2_20 => "+10% площади и +10% удачи",
            Self::SolarisPackV2_21 => "+8% мощи и +4% крита",
            Self::VoidbornPackV2_22 => "+14 макс. HP и +1 брони",
            Self::ChronoPackV2_23 => "+12 скорости и -4% перезарядки",
            Self::StormPackV2_24 => "+10% площади и +10% удачи",
            Self::FrostPackV2_25 => "+8% мощи и +4% крита",
            Self::EmberPackV2_26 => "+14 макс. HP и +1 брони",
            Self::VerdantPackV2_27 => "+12 скорости и -4% перезарядки",
            Self::ObsidianPackV2_28 => "+10% площади и +10% удачи",
            Self::AstralPackV2_29 => "+8% мощи и +4% крита",
            Self::AetherPackV2_30 => "+14 макс. HP и +1 брони",
            Self::AbyssalPackV2_31 => "+12 скорости и -4% перезарядки",
            Self::RadiantPackV2_32 => "+10% площади и +10% удачи",
            Self::RunicPackV2_33 => "+8% мощи и +4% крита",
            Self::PrimalPackV2_34 => "+14 макс. HP и +1 брони",
            Self::ApexPackV2_35 => "+12 скорости и -4% перезарядки",
            Self::CrimsonPackV2_36 => "+10% площади и +10% удачи",
            Self::LunarPackV2_37 => "+8% мощи и +4% крита",
            Self::SpectralPackV2_38 => "+14 макс. HP и +1 брони",
            Self::TitanPackV2_39 => "+12 скорости и -4% перезарядки",
            Self::NexusPackV2_40 => "+10% площади и +10% удачи",
            Self::SolarisPackV2_41 => "+8% мощи и +4% крита",
            Self::VoidbornPackV2_42 => "+14 макс. HP и +1 брони",
            Self::ChronoPackV2_43 => "+12 скорости и -4% перезарядки",
            Self::StormPackV2_44 => "+10% площади и +10% удачи",
            Self::FrostPackV2_45 => "+8% мощи и +4% крита",
            Self::EmberPackV2_46 => "+14 макс. HP и +1 брони",
            Self::VerdantPackV2_47 => "+12 скорости и -4% перезарядки",
            Self::ObsidianPackV2_48 => "+10% площади и +10% удачи",
            Self::AstralPackV2_49 => "+8% мощи и +4% крита",
            Self::AetherPackV2_50 => "+14 макс. HP и +1 брони",
            Self::AbyssalPackV2_51 => "+12 скорости и -4% перезарядки",
            Self::RadiantPackV2_52 => "+10% площади и +10% удачи",
            Self::RunicPackV2_53 => "+8% мощи и +4% крита",
            Self::PrimalPackV2_54 => "+14 макс. HP и +1 брони",
            Self::ApexPackV2_55 => "+12 скорости и -4% перезарядки",
            Self::CrimsonPackV2_56 => "+10% площади и +10% удачи",
            Self::LunarPackV2_57 => "+8% мощи и +4% крита",
            Self::SpectralPackV2_58 => "+14 макс. HP и +1 брони",
            Self::TitanPackV2_59 => "+12 скорости и -4% перезарядки",
            Self::NexusPackV2_60 => "+10% площади и +10% удачи",
            Self::SolarisPackV2_61 => "+8% мощи и +4% крита",
            Self::VoidbornPackV2_62 => "+14 макс. HP и +1 брони",
            Self::ChronoPackV2_63 => "+12 скорости и -4% перезарядки",
            Self::StormPackV2_64 => "+10% площади и +10% удачи",
            Self::FrostPackV2_65 => "+8% мощи и +4% крита",
            Self::EmberPackV2_66 => "+14 макс. HP и +1 брони",
            Self::VerdantPackV2_67 => "+12 скорости и -4% перезарядки",
            Self::ObsidianPackV2_68 => "+10% площади и +10% удачи",
            Self::AstralPackV2_69 => "+8% мощи и +4% крита",
            Self::AetherPackV2_70 => "+14 макс. HP и +1 брони",
            Self::AbyssalPackV2_71 => "+12 скорости и -4% перезарядки",
            Self::RadiantPackV2_72 => "+10% площади и +10% удачи",
            Self::RunicPackV2_73 => "+8% мощи и +4% крита",
            Self::PrimalPackV2_74 => "+14 макс. HP и +1 брони",
            Self::ApexPackV2_75 => "+12 скорости и -4% перезарядки",
            Self::CrimsonPackV2_76 => "+10% площади и +10% удачи",
            Self::LunarPackV2_77 => "+8% мощи и +4% крита",
            Self::SpectralPackV2_78 => "+14 макс. HP и +1 брони",
            Self::TitanPackV2_79 => "+12 скорости и -4% перезарядки",
            Self::NexusPackV2_80 => "+10% площади и +10% удачи",
        }
    }

    pub fn base_price(self) -> u32 {
        match self {
            Self::Weapon(_) => 48,
            Self::Medkit => 24,
            Self::Vitality => 42,
            Self::Might => 46,
            Self::Magnet => 34,
            Self::GoldCache => 18,
            Self::RerollToken => 30,
            Self::Passive(PassiveKind::Armor) => 44,
            Self::Passive(PassiveKind::Regen) => 48,
            Self::Passive(PassiveKind::Cooldown) => 54,
            Self::Passive(PassiveKind::Might) => 52,
            Self::Passive(PassiveKind::Haste) => 42,
            Self::Passive(PassiveKind::Area) => 40,
            Self::Passive(PassiveKind::Magnet) => 36,
            Self::Passive(PassiveKind::Luck) => 46,
            Self::CursePact => 12,
            Self::ChronoCell => 50,
            Self::CritLens => 44,
            Self::ArmorPlating => 48,
            Self::GreedCharm => 42,
            Self::AreaAmplifier => 46,
            Self::HasteInjector => 40,
            Self::RegenModule => 48,
            Self::LuckCharm => 42,
            Self::BigMedkit => 44,
            Self::GrandGoldCache => 38,
            Self::DoubleReroll => 52,
            Self::OverchargeCore => 64,
            Self::TitanHeartShop => 60,
            Self::BattleFrenzy => 66,
            Self::MagnetArray => 50,
            Self::ChronoBattery => 72,
            Self::SniperOptics => 64,
            Self::HeavyPlating => 74,
            Self::MerchantSeal => 58,
            Self::ExpansionCore => 62,
            Self::TurboBooster => 56,
            Self::NanoRepair => 68,
            Self::FortuneClover => 56,
            Self::FullRecovery => 64,
            Self::TreasuryBox => 60,
            Self::TripleReroll => 70,
            Self::VanguardKit => 76,
            Self::StormKit => 78,
            Self::SolarisPackV2_1 => 55,
            Self::VoidbornPackV2_2 => 60,
            Self::ChronoPackV2_3 => 65,
            Self::StormPackV2_4 => 70,
            Self::FrostPackV2_5 => 75,
            Self::EmberPackV2_6 => 80,
            Self::VerdantPackV2_7 => 85,
            Self::ObsidianPackV2_8 => 90,
            Self::AstralPackV2_9 => 95,
            Self::AetherPackV2_10 => 100,
            Self::AbyssalPackV2_11 => 105,
            Self::RadiantPackV2_12 => 110,
            Self::RunicPackV2_13 => 55,
            Self::PrimalPackV2_14 => 60,
            Self::ApexPackV2_15 => 65,
            Self::CrimsonPackV2_16 => 70,
            Self::LunarPackV2_17 => 75,
            Self::SpectralPackV2_18 => 80,
            Self::TitanPackV2_19 => 85,
            Self::NexusPackV2_20 => 90,
            Self::SolarisPackV2_21 => 95,
            Self::VoidbornPackV2_22 => 100,
            Self::ChronoPackV2_23 => 105,
            Self::StormPackV2_24 => 110,
            Self::FrostPackV2_25 => 55,
            Self::EmberPackV2_26 => 60,
            Self::VerdantPackV2_27 => 65,
            Self::ObsidianPackV2_28 => 70,
            Self::AstralPackV2_29 => 75,
            Self::AetherPackV2_30 => 80,
            Self::AbyssalPackV2_31 => 85,
            Self::RadiantPackV2_32 => 90,
            Self::RunicPackV2_33 => 95,
            Self::PrimalPackV2_34 => 100,
            Self::ApexPackV2_35 => 105,
            Self::CrimsonPackV2_36 => 110,
            Self::LunarPackV2_37 => 55,
            Self::SpectralPackV2_38 => 60,
            Self::TitanPackV2_39 => 65,
            Self::NexusPackV2_40 => 70,
            Self::SolarisPackV2_41 => 75,
            Self::VoidbornPackV2_42 => 80,
            Self::ChronoPackV2_43 => 85,
            Self::StormPackV2_44 => 90,
            Self::FrostPackV2_45 => 95,
            Self::EmberPackV2_46 => 100,
            Self::VerdantPackV2_47 => 105,
            Self::ObsidianPackV2_48 => 110,
            Self::AstralPackV2_49 => 55,
            Self::AetherPackV2_50 => 60,
            Self::AbyssalPackV2_51 => 65,
            Self::RadiantPackV2_52 => 70,
            Self::RunicPackV2_53 => 75,
            Self::PrimalPackV2_54 => 80,
            Self::ApexPackV2_55 => 85,
            Self::CrimsonPackV2_56 => 90,
            Self::LunarPackV2_57 => 95,
            Self::SpectralPackV2_58 => 100,
            Self::TitanPackV2_59 => 105,
            Self::NexusPackV2_60 => 110,
            Self::SolarisPackV2_61 => 55,
            Self::VoidbornPackV2_62 => 60,
            Self::ChronoPackV2_63 => 65,
            Self::StormPackV2_64 => 70,
            Self::FrostPackV2_65 => 75,
            Self::EmberPackV2_66 => 80,
            Self::VerdantPackV2_67 => 85,
            Self::ObsidianPackV2_68 => 90,
            Self::AstralPackV2_69 => 95,
            Self::AetherPackV2_70 => 100,
            Self::AbyssalPackV2_71 => 105,
            Self::RadiantPackV2_72 => 110,
            Self::RunicPackV2_73 => 55,
            Self::PrimalPackV2_74 => 60,
            Self::ApexPackV2_75 => 65,
            Self::CrimsonPackV2_76 => 70,
            Self::LunarPackV2_77 => 75,
            Self::SpectralPackV2_78 => 80,
            Self::TitanPackV2_79 => 85,
            Self::NexusPackV2_80 => 90,
        }
    }
}

impl ShopOffer {
    pub fn for_wave(item: ShopItem, wave: u32, discount: f32) -> Self {
        let inflation = 1.0 + wave.saturating_sub(1) as f32 * 0.075;
        let price = (item.base_price() as f32 * inflation * (1.0 - discount.clamp(0.0, 0.35)))
            .round()
            .max(1.0) as u32;
        Self { item, price }
    }
}

#[derive(Debug, Clone)]
pub struct IntermissionShop {
    pub offers: Vec<ShopOffer>,
    pub rerolls: u32,
    pub wave: u32,
}

impl IntermissionShop {
    pub const SLOTS: usize = 4;

    pub fn new(wave: u32, luck: f32, discount: f32, rng: &mut Rng) -> Self {
        let mut shop = Self {
            offers: Vec::new(),
            rerolls: 0,
            wave,
        };
        shop.roll(luck, discount, rng);
        shop.rerolls = 0;
        shop
    }

    pub fn reroll_cost(&self, discount: f32) -> u32 {
        let step = ((self.wave as f32 * 0.35).floor() as u32).max(2);
        let base = (self.wave / 2 + step).saturating_add(step.saturating_mul(self.rerolls));
        ((base as f32) * (1.0 - discount.clamp(0.0, 0.45)))
            .ceil()
            .max(1.0) as u32
    }

    pub fn roll(&mut self, luck: f32, discount: f32, rng: &mut Rng) {
        let mut pool = ShopItem::CATALOG.to_vec();
        rng.shuffle(&mut pool);
        self.offers.clear();
        for item in pool.into_iter().take(Self::SLOTS) {
            let luck_bias = (luck.max(0.0) * 0.03).min(0.15);
            let mut offer = ShopOffer::for_wave(item, self.wave, discount);
            if matches!(item, ShopItem::Weapon(_)) && self.wave >= 4 {
                offer.price = ((offer.price as f32) * (1.0 - luck_bias)).round().max(1.0) as u32;
            }
            self.offers.push(offer);
        }
        self.rerolls = self.rerolls.saturating_add(1);
    }

    pub fn buy(&mut self, index: usize, game: &mut Game) -> Result<ShopItem, String> {
        let offer = *self
            .offers
            .get(index)
            .ok_or_else(|| "Такого товара нет".to_string())?;
        if game.earned_gold < offer.price as u64 {
            return Err(format!("Нужно {} золота", offer.price));
        }
        game.earned_gold -= offer.price as u64;
        match offer.item {
            ShopItem::Weapon(kind) => {
                if let Some(weapon) = game.weapons.iter_mut().find(|weapon| weapon.kind == kind) {
                    if weapon.level >= WeaponKind::MAX_LEVEL {
                        game.earned_gold += offer.price as u64;
                        return Err("Оружие уже максимального уровня".to_string());
                    }
                    weapon.level += 1;
                } else if game.weapons.len() < crate::game::MAX_WEAPONS {
                    game.weapons.push(crate::game::Weapon::new(kind));
                } else {
                    game.earned_gold += offer.price as u64;
                    return Err("Все слоты оружия заняты".to_string());
                }
            }
            ShopItem::Medkit => {
                game.player.hp =
                    (game.player.hp + game.player.max_hp * 0.40).min(game.player.max_hp);
            }
            ShopItem::Vitality => {
                game.shop_max_hp_bonus += 12.0;
            }
            ShopItem::Might => game.shop_might_bonus += 0.08,
            ShopItem::Magnet => game.shop_magnet_bonus += 0.25,
            ShopItem::GoldCache => game.earned_gold += 25,
            ShopItem::RerollToken => game.rerolls = game.rerolls.saturating_add(1),
            ShopItem::Passive(kind) => {
                if let Some(passive) = game
                    .passives
                    .iter_mut()
                    .find(|passive| passive.kind == kind)
                {
                    if passive.level >= PassiveKind::MAX_LEVEL {
                        game.earned_gold += offer.price as u64;
                        return Err("Пассивка уже максимального уровня".to_string());
                    }
                    passive.level += 1;
                } else {
                    game.passives.push(Passive { kind, level: 1 });
                }
            }
            ShopItem::CursePact => {
                if game.curse_stacks >= 5 {
                    game.earned_gold += offer.price as u64;
                    return Err("Максимум 5 стаков проклятия".to_string());
                }
                game.curse_stacks += 1;
            }
            ShopItem::ChronoCell => game.shop_cooldown_bonus += 0.04,
            ShopItem::CritLens => game.shop_crit_bonus += 0.05,
            ShopItem::ArmorPlating => game.shop_armor_bonus += 1.0,
            ShopItem::GreedCharm => game.shop_greed_bonus += 0.15,
            ShopItem::AreaAmplifier => game.shop_area_bonus += 0.10,
            ShopItem::HasteInjector => game.shop_speed_bonus += 15.0,
            ShopItem::RegenModule => game.shop_regen_bonus += 0.4,
            ShopItem::LuckCharm => game.shop_luck_bonus += 0.12,
            ShopItem::BigMedkit => {
                game.player.hp =
                    (game.player.hp + game.player.max_hp * 0.75).min(game.player.max_hp)
            }
            ShopItem::GrandGoldCache => game.earned_gold += 60,
            ShopItem::DoubleReroll => game.rerolls = game.rerolls.saturating_add(2),
            ShopItem::OverchargeCore => {
                game.shop_might_bonus += 0.12;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::TitanHeartShop => game.shop_max_hp_bonus += 24.0,
            ShopItem::BattleFrenzy => game.shop_might_bonus += 0.15,
            ShopItem::MagnetArray => game.shop_magnet_bonus += 0.40,
            ShopItem::ChronoBattery => game.shop_cooldown_bonus += 0.07,
            ShopItem::SniperOptics => game.shop_crit_bonus += 0.08,
            ShopItem::HeavyPlating => game.shop_armor_bonus += 2.0,
            ShopItem::MerchantSeal => game.shop_greed_bonus += 0.25,
            ShopItem::ExpansionCore => game.shop_area_bonus += 0.16,
            ShopItem::TurboBooster => game.shop_speed_bonus += 25.0,
            ShopItem::NanoRepair => game.shop_regen_bonus += 0.7,
            ShopItem::FortuneClover => game.shop_luck_bonus += 0.20,
            ShopItem::FullRecovery => game.player.hp = game.player.max_hp,
            ShopItem::TreasuryBox => game.earned_gold += 100,
            ShopItem::TripleReroll => game.rerolls = game.rerolls.saturating_add(3),
            ShopItem::VanguardKit => {
                game.shop_armor_bonus += 1.5;
                game.shop_max_hp_bonus += 16.0;
            }
            ShopItem::StormKit => {
                game.shop_might_bonus += 0.10;
                game.shop_cooldown_bonus += 0.05;
            }
            ShopItem::SolarisPackV2_1 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::VoidbornPackV2_2 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ChronoPackV2_3 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::StormPackV2_4 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::FrostPackV2_5 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::EmberPackV2_6 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::VerdantPackV2_7 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::ObsidianPackV2_8 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::AstralPackV2_9 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::AetherPackV2_10 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::AbyssalPackV2_11 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::RadiantPackV2_12 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::RunicPackV2_13 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::PrimalPackV2_14 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ApexPackV2_15 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::CrimsonPackV2_16 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::LunarPackV2_17 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::SpectralPackV2_18 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::TitanPackV2_19 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::NexusPackV2_20 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::SolarisPackV2_21 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::VoidbornPackV2_22 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ChronoPackV2_23 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::StormPackV2_24 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::FrostPackV2_25 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::EmberPackV2_26 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::VerdantPackV2_27 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::ObsidianPackV2_28 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::AstralPackV2_29 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::AetherPackV2_30 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::AbyssalPackV2_31 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::RadiantPackV2_32 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::RunicPackV2_33 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::PrimalPackV2_34 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ApexPackV2_35 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::CrimsonPackV2_36 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::LunarPackV2_37 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::SpectralPackV2_38 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::TitanPackV2_39 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::NexusPackV2_40 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::SolarisPackV2_41 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::VoidbornPackV2_42 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ChronoPackV2_43 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::StormPackV2_44 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::FrostPackV2_45 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::EmberPackV2_46 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::VerdantPackV2_47 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::ObsidianPackV2_48 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::AstralPackV2_49 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::AetherPackV2_50 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::AbyssalPackV2_51 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::RadiantPackV2_52 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::RunicPackV2_53 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::PrimalPackV2_54 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ApexPackV2_55 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::CrimsonPackV2_56 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::LunarPackV2_57 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::SpectralPackV2_58 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::TitanPackV2_59 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::NexusPackV2_60 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::SolarisPackV2_61 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::VoidbornPackV2_62 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ChronoPackV2_63 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::StormPackV2_64 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::FrostPackV2_65 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::EmberPackV2_66 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::VerdantPackV2_67 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::ObsidianPackV2_68 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::AstralPackV2_69 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::AetherPackV2_70 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::AbyssalPackV2_71 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::RadiantPackV2_72 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::RunicPackV2_73 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::PrimalPackV2_74 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::ApexPackV2_75 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::CrimsonPackV2_76 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
            ShopItem::LunarPackV2_77 => {
                game.shop_might_bonus += 0.08;
                game.shop_crit_bonus += 0.04;
            }
            ShopItem::SpectralPackV2_78 => {
                game.shop_max_hp_bonus += 14.0;
                game.shop_armor_bonus += 1.0;
            }
            ShopItem::TitanPackV2_79 => {
                game.shop_speed_bonus += 12.0;
                game.shop_cooldown_bonus += 0.04;
            }
            ShopItem::NexusPackV2_80 => {
                game.shop_area_bonus += 0.10;
                game.shop_luck_bonus += 0.10;
            }
        }
        self.offers.remove(index);
        game.gold_spent += offer.price as u64;
        Ok(offer.item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shop_has_four_distinct_offers_and_wave_inflation() {
        let mut rng = Rng::new(44);
        let shop = IntermissionShop::new(1, 0.0, 0.0, &mut rng);
        assert_eq!(shop.offers.len(), 4);
        for (i, offer) in shop.offers.iter().enumerate() {
            assert!(!shop.offers[i + 1..]
                .iter()
                .any(|other| other.item == offer.item));
        }
        assert!(
            ShopOffer::for_wave(ShopItem::Medkit, 8, 0.0).price
                > ShopOffer::for_wave(ShopItem::Medkit, 1, 0.0).price
        );
    }

    #[test]
    fn passive_upgrades_are_part_of_the_catalog_without_shifting_legacy_items() {
        assert_eq!(ShopItem::CATALOG[0], ShopItem::Weapon(WeaponKind::Pistol));
        assert_eq!(ShopItem::CATALOG[13], ShopItem::RerollToken);
        assert_eq!(ShopItem::CATALOG.len(), 131);
        assert!(ShopItem::CATALOG[14..22]
            .iter()
            .all(|item| matches!(item, ShopItem::Passive(_))));
    }

    #[test]
    fn discount_never_makes_an_offer_free() {
        assert!(ShopOffer::for_wave(ShopItem::Might, 1, 9.0).price >= 1);
    }

    #[test]
    fn purchasing_records_spent_gold() {
        let mut game = Game::new(
            crate::characters::CharacterKind::Ranger,
            &crate::meta::MetaProgress::default(),
            9,
        );
        game.earned_gold = 10_000;
        let mut shop =
            IntermissionShop::new(1, game.stats.luck, game.stats.shop_discount, &mut game.rng);
        assert!(!shop.offers.is_empty());
        let price = shop.offers[0].price;
        shop.buy(0, &mut game).expect("покупка в магазине");
        assert_eq!(game.gold_spent, price as u64);
    }
}
