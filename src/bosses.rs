//! Boss roster: 30 distinct archetypes with declarative 3-phase plans, unique mechanics, and telegraphs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossArchetype {
    Warden,
    Ravager,
    Artillerist,
    Broodmother,
    Stormcaller,
    Devourer,
    Harbinger,
    EclipseMonarch,
    AbyssalTwin,
    CrystalWeaver,
    TempestArchon,
    ObsidianTitan,
    AstralWeaver,
    SolarSeraph,
    AbyssalLeviathan,
    AetherArchmage,
    MarshHydra,
    RunicGolem,
    StarlightWisp,
    ShadowStalker,
    VenomQueen,
    IronColossus,
    FrostMonarch,
    ThunderDrake,
    NexusOverlord,
    DawnHerald,
    DuskReaper,
    MagmaBehemoth,
    GlacierWarden,
    TempestEmpress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossMechanic {
    ShockwaveRing,
    MinefieldGrid,
    SummonSwarm,
    BarricadeWall,
    BlinkAmbush,
    VortexSweep,
    HazardZones,
    AegisBarrier,
    MirrorVolley,
    GravityCrush,
}

impl BossMechanic {
    pub fn name(self) -> &'static str {
        match self {
            Self::ShockwaveRing => "Ударное кольцо",
            Self::MinefieldGrid => "Минная сетка",
            Self::SummonSwarm => "Призыв роя",
            Self::BarricadeWall => "Линия барьера",
            Self::BlinkAmbush => "Теневой скачок",
            Self::VortexSweep => "Вращающийся луч",
            Self::HazardZones => "Зоны разлома",
            Self::AegisBarrier => "Таранный щит",
            Self::MirrorVolley => "Веерный залп",
            Self::GravityCrush => "Гравитационный импульс",
        }
    }

    pub fn telegraph_hint(self) -> &'static str {
        match self {
            Self::ShockwaveRing => "Кольцо снарядов от босса после предупреждения",
            Self::MinefieldGrid => "Мины вокруг цели с таймером детонации",
            Self::SummonSwarm => "Волна миньонов по краям арены",
            Self::BarricadeWall => "Полоса заградительных зон по линии",
            Self::BlinkAmbush => "Телепорт к позиции игрока с зоной удара",
            Self::VortexSweep => "Поворотный луч с фазой предупреждения",
            Self::HazardZones => "Серия зон разлома под ногами",
            Self::AegisBarrier => "Ускоренный таран после прицеливания",
            Self::MirrorVolley => "Плотный залп с расширением в фазах",
            Self::GravityCrush => "Стягивающий импульс к центру разлома",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossProfile {
    pub archetype: BossArchetype,
    pub name: &'static str,
    pub title: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub phase_two_at: f32,
    pub phase_three_at: f32,
    pub mechanic: BossMechanic,
    pub mechanic_hint: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BossAttack {
    Charge,
    Volley,
    GroundRupture,
    Summon,
    BeamSweep,
    Minefield,
    BlinkStrike,
    NovaRing,
    Barricade,
    GravityPulse,
}

impl BossAttack {
    pub fn base_damage(self) -> f32 {
        match self {
            Self::Charge => 18.0,
            Self::Volley => 10.0,
            Self::GroundRupture => 20.0,
            Self::Summon => 8.0,
            Self::BeamSweep => 17.0,
            Self::Minefield => 15.0,
            Self::BlinkStrike => 19.0,
            Self::NovaRing => 12.0,
            Self::Barricade => 16.0,
            Self::GravityPulse => 14.0,
        }
    }

    pub fn has_telegraph(self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasePlan {
    pub phase: u8,
    pub attacks: &'static [BossAttack],
    pub warning_seconds: u16,
}

#[derive(Debug, Clone, Copy)]
struct BossEntry {
    profile: BossProfile,
    p1: &'static [BossAttack],
    p2: &'static [BossAttack],
    p3: &'static [BossAttack],
    warnings: [u16; 3],
}

use BossAttack::*;

const BOSS_CATALOG: [BossEntry; 30] = [
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::Warden,
            name: "Хранитель пепла",
            title: "Страж кузни",
            hp: 1.00,
            speed: 1.00,
            damage: 1.00,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::AegisBarrier,
            mechanic_hint: "Раскалённый таран с разломами под собой и заграждением на 3 фазе",
        },
        p1: &[Charge, GroundRupture],
        p2: &[Charge, GroundRupture, Volley],
        p3: &[Charge, GroundRupture, Volley, Barricade],
        warnings: [1250, 980, 740],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::Ravager,
            name: "Терзатель лозы",
            title: "Охотник разлома",
            hp: 0.94,
            speed: 1.15,
            damage: 1.05,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::BlinkAmbush,
            mechanic_hint: "Быстрые рывки с веером снарядов и засадой на 3 фазе",
        },
        p1: &[Charge, Volley],
        p2: &[Charge, Volley, Minefield],
        p3: &[Charge, Volley, Minefield, BlinkStrike],
        warnings: [1180, 920, 700],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::Artillerist,
            name: "Архивный канонир",
            title: "Осадный механизм",
            hp: 1.08,
            speed: 0.90,
            damage: 1.12,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::BarricadeWall,
            mechanic_hint: "Дальний обстрел с вращающимся лучом и стеной залпов",
        },
        p1: &[Volley, BeamSweep],
        p2: &[Volley, BeamSweep, Barricade],
        p3: &[Volley, BeamSweep, Barricade, NovaRing],
        warnings: [1300, 1020, 780],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::Broodmother,
            name: "Мать роя",
            title: "Владычица гнезда",
            hp: 1.14,
            speed: 0.92,
            damage: 0.95,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::SummonSwarm,
            mechanic_hint: "Непрерывный призыв стаи и минные кольца вокруг цели",
        },
        p1: &[Summon, Minefield],
        p2: &[Summon, Minefield, GravityPulse],
        p3: &[Summon, Minefield, GravityPulse, NovaRing],
        warnings: [1280, 1000, 760],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::Stormcaller,
            name: "Зов бури",
            title: "Вестник вьюги",
            hp: 1.04,
            speed: 1.06,
            damage: 1.08,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::VortexSweep,
            mechanic_hint: "Ускоренный ледяной луч с кольцом осколков",
        },
        p1: &[BeamSweep, Volley],
        p2: &[BeamSweep, Volley, NovaRing],
        p3: &[BeamSweep, Volley, NovaRing, Minefield],
        warnings: [1220, 950, 720],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::Devourer,
            name: "Пожиратель ядра",
            title: "Пасть пустоты",
            hp: 1.24,
            speed: 0.88,
            damage: 1.16,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::GravityCrush,
            mechanic_hint: "Притяжение пустоты в центр серии минных разломов",
        },
        p1: &[Summon, GravityPulse],
        p2: &[Summon, GravityPulse, Minefield],
        p3: &[Summon, GravityPulse, Minefield, GroundRupture],
        warnings: [1320, 1040, 800],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::Harbinger,
            name: "Предвестник финала",
            title: "Каратель цитадели",
            hp: 1.32,
            speed: 1.08,
            damage: 1.22,
            phase_two_at: 0.66,
            phase_three_at: 0.32,
            mechanic: BossMechanic::VortexSweep,
            mechanic_hint: "Тяжёлый широкий луч, призыв элиты и алые разломы",
        },
        p1: &[BeamSweep, GroundRupture],
        p2: &[BeamSweep, GroundRupture, Summon],
        p3: &[BeamSweep, GroundRupture, Summon, NovaRing],
        warnings: [1260, 960, 720],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::EclipseMonarch,
            name: "Монарх Затмения",
            title: "Тайный владыка волны 24",
            hp: 1.48,
            speed: 1.12,
            damage: 1.28,
            phase_two_at: 0.68,
            phase_three_at: 0.35,
            mechanic: BossMechanic::BlinkAmbush,
            mechanic_hint: "Скачки затмения, вращающийся луч и залпы по кругу",
        },
        p1: &[BeamSweep, BlinkStrike],
        p2: &[BeamSweep, BlinkStrike, Volley],
        p3: &[BeamSweep, BlinkStrike, Volley, NovaRing],
        warnings: [1160, 900, 680],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::AbyssalTwin,
            name: "Близнец Бездны",
            title: "Тайный владыка волны 30",
            hp: 1.62,
            speed: 1.16,
            damage: 1.32,
            phase_two_at: 0.68,
            phase_three_at: 0.35,
            mechanic: BossMechanic::GravityCrush,
            mechanic_hint: "Двойное давление: гравитационная воронка, мины и таран",
        },
        p1: &[GravityPulse, Volley],
        p2: &[GravityPulse, Volley, Summon],
        p3: &[GravityPulse, Volley, Summon, BlinkStrike],
        warnings: [1140, 880, 660],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::CrystalWeaver,
            name: "Ткач кристаллов",
            title: "Голос призмы",
            hp: 1.16,
            speed: 1.04,
            damage: 1.14,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::MinefieldGrid,
            mechanic_hint: "Кристальные кластеры под ногами и призматические залпы",
        },
        p1: &[Minefield, Volley],
        p2: &[Minefield, Volley, Summon],
        p3: &[Minefield, Volley, Summon, Barricade],
        warnings: [1240, 960, 740],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::TempestArchon,
            name: "Архонт шторма",
            title: "Владыка шпиля",
            hp: 1.20,
            speed: 1.14,
            damage: 1.18,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::ShockwaveRing,
            mechanic_hint: "Сверхбыстрый грозовой луч с кольцевым разрядом",
        },
        p1: &[BeamSweep, NovaRing],
        p2: &[BeamSweep, NovaRing, Charge],
        p3: &[BeamSweep, NovaRing, Charge, Volley],
        warnings: [1180, 910, 690],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::ObsidianTitan,
            name: "Обсидиановый титан",
            title: "Молот глубин",
            hp: 1.38,
            speed: 0.85,
            damage: 1.24,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::HazardZones,
            mechanic_hint: "Массивные сейсмические разломы и барьеры лавы",
        },
        p1: &[GroundRupture, Barricade],
        p2: &[GroundRupture, Barricade, Charge],
        p3: &[GroundRupture, Barricade, Charge, GravityPulse],
        warnings: [1360, 1080, 840],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::AstralWeaver,
            name: "Астральный ткач",
            title: "Хранитель свода",
            hp: 1.12,
            speed: 1.10,
            damage: 1.15,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::MirrorVolley,
            mechanic_hint: "Астральные залпы в сочетании со скачками и лучом",
        },
        p1: &[Volley, BlinkStrike],
        p2: &[Volley, BlinkStrike, BeamSweep],
        p3: &[Volley, BlinkStrike, BeamSweep, GravityPulse],
        warnings: [1200, 940, 720],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::SolarSeraph,
            name: "Солнечный серафим",
            title: "Клинок зари",
            hp: 1.18,
            speed: 1.18,
            damage: 1.20,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::ShockwaveRing,
            mechanic_hint: "Солнечные кольца и ослепляющие огненные лучи",
        },
        p1: &[NovaRing, Charge],
        p2: &[NovaRing, Charge, BeamSweep],
        p3: &[NovaRing, Charge, BeamSweep, Barricade],
        warnings: [1190, 930, 710],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::AbyssalLeviathan,
            name: "Левиафан бездны",
            title: "Властитель глубин",
            hp: 1.42,
            speed: 0.90,
            damage: 1.26,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::GravityCrush,
            mechanic_hint: "Глубинная воронка с призывом и разломами дна",
        },
        p1: &[GravityPulse, GroundRupture],
        p2: &[GravityPulse, GroundRupture, Summon],
        p3: &[GravityPulse, GroundRupture, Summon, BeamSweep],
        warnings: [1340, 1050, 820],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::AetherArchmage,
            name: "Архимаг эфира",
            title: "Мастер шпиля",
            hp: 1.05,
            speed: 1.12,
            damage: 1.22,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::BlinkAmbush,
            mechanic_hint: "Телепорты сквозь арену с минами и эфирным кольцом",
        },
        p1: &[BlinkStrike, Minefield],
        p2: &[BlinkStrike, Minefield, NovaRing],
        p3: &[BlinkStrike, Minefield, NovaRing, BeamSweep],
        warnings: [1180, 920, 700],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::MarshHydra,
            name: "Болотная гидра",
            title: "Чудовище топи",
            hp: 1.30,
            speed: 0.95,
            damage: 1.18,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::HazardZones,
            mechanic_hint: "Ядовитые лужи и призыв порождений трясины",
        },
        p1: &[GroundRupture, Summon],
        p2: &[GroundRupture, Summon, Volley],
        p3: &[GroundRupture, Summon, Volley, Minefield],
        warnings: [1290, 1010, 770],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::RunicGolem,
            name: "Рунный голем",
            title: "Каменный страж",
            hp: 1.45,
            speed: 0.80,
            damage: 1.28,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::BarricadeWall,
            mechanic_hint: "Рунные стены-ловушки и сокрушительные тараны",
        },
        p1: &[Barricade, Charge],
        p2: &[Barricade, Charge, Minefield],
        p3: &[Barricade, Charge, Minefield, GroundRupture],
        warnings: [1380, 1090, 850],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::StarlightWisp,
            name: "Звёздный дух",
            title: "Огонь рощи",
            hp: 0.96,
            speed: 1.25,
            damage: 1.10,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::MirrorVolley,
            mechanic_hint: "Молниеносные скачки и звёздные кольца снарядов",
        },
        p1: &[BlinkStrike, NovaRing],
        p2: &[BlinkStrike, NovaRing, Volley],
        p3: &[BlinkStrike, NovaRing, Volley, GravityPulse],
        warnings: [1150, 890, 670],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::ShadowStalker,
            name: "Теневой охотник",
            title: "Клинок катакомб",
            hp: 1.02,
            speed: 1.22,
            damage: 1.20,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::BlinkAmbush,
            mechanic_hint: "Двойные рывки из тени и внезапные удары в спину",
        },
        p1: &[Charge, BlinkStrike],
        p2: &[Charge, BlinkStrike, Barricade],
        p3: &[Charge, BlinkStrike, Barricade, Volley],
        warnings: [1160, 900, 680],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::VenomQueen,
            name: "Королева яда",
            title: "Хозяйка лощины",
            hp: 1.15,
            speed: 1.05,
            damage: 1.16,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::MinefieldGrid,
            mechanic_hint: "Токсичная минная сетка и рой кислотных тварей",
        },
        p1: &[Minefield, Summon],
        p2: &[Minefield, Summon, Barricade],
        p3: &[Minefield, Summon, Barricade, Volley],
        warnings: [1250, 980, 750],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::IronColossus,
            name: "Железный колосс",
            title: "Титановый щит",
            hp: 1.50,
            speed: 0.82,
            damage: 1.30,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::AegisBarrier,
            mechanic_hint: "Тяжёлый стальной натиск с баррикадами и кольцом ударной волны",
        },
        p1: &[Charge, Barricade],
        p2: &[Charge, Barricade, NovaRing],
        p3: &[Charge, Barricade, NovaRing, GroundRupture],
        warnings: [1350, 1060, 830],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::FrostMonarch,
            name: "Ледяной монарх",
            title: "Король пика",
            hp: 1.25,
            speed: 1.00,
            damage: 1.20,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::BarricadeWall,
            mechanic_hint: "Ледяные стены с лучом холода и гравитационным сжатием",
        },
        p1: &[Barricade, BeamSweep],
        p2: &[Barricade, BeamSweep, GravityPulse],
        p3: &[Barricade, BeamSweep, GravityPulse, Minefield],
        warnings: [1260, 990, 760],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::ThunderDrake,
            name: "Грозовой дракон",
            title: "Ярость плато",
            hp: 1.28,
            speed: 1.15,
            damage: 1.24,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::ShockwaveRing,
            mechanic_hint: "Молниевые кольца, пикирующий таран и разряды по арене",
        },
        p1: &[NovaRing, Charge],
        p2: &[NovaRing, Charge, Minefield],
        p3: &[NovaRing, Charge, Minefield, BeamSweep],
        warnings: [1200, 940, 710],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::NexusOverlord,
            name: "Владыка нексуса",
            title: "Сердце астрала",
            hp: 1.40,
            speed: 1.08,
            damage: 1.28,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::GravityCrush,
            mechanic_hint: "Сингулярный импульс и пространственные разломы с лучом",
        },
        p1: &[GravityPulse, BeamSweep],
        p2: &[GravityPulse, BeamSweep, BlinkStrike],
        p3: &[GravityPulse, BeamSweep, BlinkStrike, Summon],
        warnings: [1220, 950, 730],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::DawnHerald,
            name: "Вестник рассвета",
            title: "Заря цитадели",
            hp: 1.16,
            speed: 1.12,
            damage: 1.16,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::MirrorVolley,
            mechanic_hint: "Рассветный залп и золотые кольца с призывом стражей",
        },
        p1: &[Volley, NovaRing],
        p2: &[Volley, NovaRing, Summon],
        p3: &[Volley, NovaRing, Summon, GroundRupture],
        warnings: [1230, 960, 740],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::DuskReaper,
            name: "Жнец заката",
            title: "Тень лощины",
            hp: 1.12,
            speed: 1.18,
            damage: 1.22,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::BlinkAmbush,
            mechanic_hint: "Жатва из мглы: телепорты, разломы и смертельный таран",
        },
        p1: &[BlinkStrike, GroundRupture],
        p2: &[BlinkStrike, GroundRupture, Charge],
        p3: &[BlinkStrike, GroundRupture, Charge, NovaRing],
        warnings: [1170, 910, 690],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::MagmaBehemoth,
            name: "Магмовый бегемот",
            title: "Титан кальдеры",
            hp: 1.46,
            speed: 0.88,
            damage: 1.30,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::HazardZones,
            mechanic_hint: "Вулканические извержения под целью и огненный залп",
        },
        p1: &[GroundRupture, Minefield],
        p2: &[GroundRupture, Minefield, Volley],
        p3: &[GroundRupture, Minefield, Volley, NovaRing],
        warnings: [1310, 1030, 790],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::GlacierWarden,
            name: "Ледяной страж",
            title: "Колосс разлома",
            hp: 1.36,
            speed: 0.92,
            damage: 1.22,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::AegisBarrier,
            mechanic_hint: "Ледяной таран с барикадами и замораживающим импульсом",
        },
        p1: &[Charge, GravityPulse],
        p2: &[Charge, GravityPulse, Barricade],
        p3: &[Charge, GravityPulse, Barricade, BeamSweep],
        warnings: [1300, 1020, 780],
    },
    BossEntry {
        profile: BossProfile {
            archetype: BossArchetype::TempestEmpress,
            name: "Императрица бурь",
            title: "Повелительница атолла",
            hp: 1.32,
            speed: 1.26,
            damage: 1.28,
            phase_two_at: 0.66,
            phase_three_at: 0.30,
            mechanic: BossMechanic::VortexSweep,
            mechanic_hint: "Штормовой луч, мины-вихри и молниеносные скачки",
        },
        p1: &[BeamSweep, Minefield],
        p2: &[BeamSweep, Minefield, BlinkStrike],
        p3: &[BeamSweep, Minefield, BlinkStrike, NovaRing],
        warnings: [1160, 900, 680],
    },
];

impl BossArchetype {
    pub const ALL: [Self; 30] = [
        Self::Warden,
        Self::Ravager,
        Self::Artillerist,
        Self::Broodmother,
        Self::Stormcaller,
        Self::Devourer,
        Self::Harbinger,
        Self::EclipseMonarch,
        Self::AbyssalTwin,
        Self::CrystalWeaver,
        Self::TempestArchon,
        Self::ObsidianTitan,
        Self::AstralWeaver,
        Self::SolarSeraph,
        Self::AbyssalLeviathan,
        Self::AetherArchmage,
        Self::MarshHydra,
        Self::RunicGolem,
        Self::StarlightWisp,
        Self::ShadowStalker,
        Self::VenomQueen,
        Self::IronColossus,
        Self::FrostMonarch,
        Self::ThunderDrake,
        Self::NexusOverlord,
        Self::DawnHerald,
        Self::DuskReaper,
        Self::MagmaBehemoth,
        Self::GlacierWarden,
        Self::TempestEmpress,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|b| *b == self).unwrap_or(0)
    }

    pub fn profile(self) -> BossProfile {
        BOSS_CATALOG[self.index()].profile
    }

    /// Selects the signature guardian for the biome in which the boss wave begins.
    /// Secret bosses keep their dedicated wave slots and are selected separately.
    pub fn for_biome(biome: crate::biomes::BiomeKind) -> Self {
        match biome {
            crate::biomes::BiomeKind::AshenFoundry => Self::Warden,
            crate::biomes::BiomeKind::VerdantRift => Self::Ravager,
            crate::biomes::BiomeKind::FrozenSanctum => Self::Stormcaller,
            crate::biomes::BiomeKind::VoidCore => Self::Devourer,
            crate::biomes::BiomeKind::SunkenArchive => Self::Artillerist,
            crate::biomes::BiomeKind::CrimsonCitadel => Self::Harbinger,
            crate::biomes::BiomeKind::CrystalAbyss => Self::CrystalWeaver,
            crate::biomes::BiomeKind::StormSpire => Self::TempestArchon,
            crate::biomes::BiomeKind::ObsidianForge => Self::ObsidianTitan,
            crate::biomes::BiomeKind::AstralVault => Self::AstralWeaver,
            crate::biomes::BiomeKind::SolarBastion => Self::SolarSeraph,
            crate::biomes::BiomeKind::AbyssalRift => Self::AbyssalLeviathan,
            crate::biomes::BiomeKind::AetherSpire => Self::AetherArchmage,
            crate::biomes::BiomeKind::CrimsonMarsh => Self::MarshHydra,
            crate::biomes::BiomeKind::RunicSanctuary => Self::RunicGolem,
            crate::biomes::BiomeKind::StarlightGlade => Self::StarlightWisp,
            crate::biomes::BiomeKind::ShadowCatacomb => Self::ShadowStalker,
            crate::biomes::BiomeKind::VenomHollow => Self::VenomQueen,
            crate::biomes::BiomeKind::IronCitadel => Self::IronColossus,
            crate::biomes::BiomeKind::FrostPeak => Self::FrostMonarch,
            crate::biomes::BiomeKind::ThunderPlateau => Self::ThunderDrake,
            crate::biomes::BiomeKind::AstralNexus => Self::NexusOverlord,
            crate::biomes::BiomeKind::DawnCitadel => Self::DawnHerald,
            crate::biomes::BiomeKind::DuskHollow => Self::DuskReaper,
        }
    }

    pub fn for_wave(wave: u32) -> Self {
        match wave {
            3 => Self::Warden,
            6 => Self::Ravager,
            9 => Self::Stormcaller,
            12 => Self::Devourer,
            15 => Self::Harbinger,
            24 => Self::EclipseMonarch,
            30 => Self::AbyssalTwin,
            wave if wave >= 18 => {
                let roster = [
                    Self::Artillerist,
                    Self::Broodmother,
                    Self::Stormcaller,
                    Self::Devourer,
                ];
                roster[((wave - 18) / 3) as usize % roster.len()]
            }
            _ => Self::Warden,
        }
    }

    /// Второй страж биома: выходит на волнах, кратных 12, чтобы в забег попадали
    /// все 30 боссов, а не только 24 стража + 2 тайных.
    pub fn rival_for_biome(biome: crate::biomes::BiomeKind) -> Option<Self> {
        use crate::biomes::BiomeKind;
        match biome {
            BiomeKind::FrozenSanctum => Some(Self::GlacierWarden),
            BiomeKind::ObsidianForge => Some(Self::MagmaBehemoth),
            BiomeKind::RunicSanctuary => Some(Self::Broodmother),
            BiomeKind::ThunderPlateau => Some(Self::TempestEmpress),
            _ => None,
        }
    }

    /// Босс на волне: тайные — 24/30, на волнах ×12 — второй страж биома,
    /// иначе обычный страж биома.
    pub fn encounter(wave: u32) -> Self {
        if matches!(wave, 24 | 30) {
            return Self::for_wave(wave);
        }
        // Storm Spire всегда попадает на волну 30, занятую тайным боссом.
        // Его страж выходит «глашатаем бури» на дублирующей волне 48
        // (AbyssalLeviathan при этом остаётся доступен на 45).
        if wave.is_multiple_of(48) {
            return Self::TempestArchon;
        }
        let biome = crate::biomes::for_wave(wave).kind;
        if wave > 0 && wave.is_multiple_of(12) {
            if let Some(rival) = Self::rival_for_biome(biome) {
                return rival;
            }
        }
        Self::for_biome(biome)
    }

    /// Следующая фаза по HP: не перескакивает через фазу даже при огромном уроне.
    pub fn phase_for(self, hp_fraction: f32, current: u8) -> u8 {
        let profile = self.profile();
        let target = if hp_fraction <= profile.phase_three_at {
            3
        } else if hp_fraction <= profile.phase_two_at {
            2
        } else {
            1
        };
        if target > current {
            (current + 1).min(3)
        } else {
            current
        }
    }

    pub fn phase_plan(self, phase: u8) -> PhasePlan {
        let entry = &BOSS_CATALOG[self.index()];
        let phase = phase.clamp(1, 3);
        let (attacks, warning_seconds) = match phase {
            1 => (entry.p1, entry.warnings[0]),
            2 => (entry.p2, entry.warnings[1]),
            _ => (entry.p3, entry.warnings[2]),
        };
        PhasePlan {
            phase,
            attacks,
            warning_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn boss_roster_has_thirty_distinct_profiles() {
        assert_eq!(BossArchetype::ALL.len(), 30);
        let mut names = HashSet::new();
        let mut titles = HashSet::new();
        let mut hints = HashSet::new();
        for (i, boss) in BossArchetype::ALL.iter().enumerate() {
            assert!(!BossArchetype::ALL[i + 1..].contains(boss));
            let profile = boss.profile();
            assert!(!profile.name.is_empty());
            assert!(
                names.insert(profile.name),
                "duplicate name: {}",
                profile.name
            );
            assert!(
                titles.insert(profile.title),
                "duplicate title: {}",
                profile.title
            );
            assert!(
                hints.insert(profile.mechanic_hint),
                "duplicate hint: {}",
                profile.mechanic_hint
            );
        }
    }

    #[test]
    fn all_30_bosses_have_unique_three_phase_progressions_and_telegraphs() {
        let mut signatures = HashSet::new();
        for boss in BossArchetype::ALL {
            let p1 = boss.phase_plan(1);
            let p2 = boss.phase_plan(2);
            let p3 = boss.phase_plan(3);
            assert!(p2.attacks.len() > p1.attacks.len(), "{:?} p2", boss);
            assert!(p3.attacks.len() > p2.attacks.len(), "{:?} p3", boss);
            assert!(p2.warning_seconds < p1.warning_seconds, "{:?} warn2", boss);
            assert!(p3.warning_seconds < p2.warning_seconds, "{:?} warn3", boss);
            for atk in p1.attacks.iter().chain(p2.attacks).chain(p3.attacks) {
                assert!(atk.base_damage() > 0.0);
                assert!(atk.has_telegraph());
            }
            assert!(
                signatures.insert((p1.attacks, p2.attacks, p3.attacks)),
                "duplicate phase progression for {:?}",
                boss
            );
        }
    }

    #[test]
    fn final_boss_is_a_distinct_archetype() {
        assert_eq!(BossArchetype::for_wave(15), BossArchetype::Harbinger);
        assert_eq!(BossArchetype::for_wave(9), BossArchetype::Stormcaller);
        assert_eq!(BossArchetype::for_wave(12), BossArchetype::Devourer);
        assert_eq!(BossArchetype::for_wave(18), BossArchetype::Artillerist);
        assert_eq!(BossArchetype::for_wave(21), BossArchetype::Broodmother);
        assert_eq!(BossArchetype::for_wave(24), BossArchetype::EclipseMonarch);
        assert_eq!(BossArchetype::for_wave(30), BossArchetype::AbyssalTwin);
        assert_ne!(BossArchetype::for_wave(3), BossArchetype::for_wave(6));
    }

    #[test]
    fn six_biomes_have_six_distinct_signature_guardians() {
        use crate::biomes::BiomeKind::*;
        let guardians = [
            BossArchetype::for_biome(AshenFoundry),
            BossArchetype::for_biome(VerdantRift),
            BossArchetype::for_biome(FrozenSanctum),
            BossArchetype::for_biome(VoidCore),
            BossArchetype::for_biome(SunkenArchive),
            BossArchetype::for_biome(CrimsonCitadel),
        ];
        for (index, guardian) in guardians.iter().enumerate() {
            assert!(!guardians[index + 1..].contains(guardian));
        }
    }

    #[test]
    fn phase_two_escalates_each_biome_guardian() {
        for biome in crate::biomes::BiomeKind::ALL {
            let boss = BossArchetype::for_biome(biome);
            assert!(boss.phase_plan(2).attacks.len() > boss.phase_plan(1).attacks.len());
            assert!(boss.phase_plan(3).warning_seconds < boss.phase_plan(2).warning_seconds);
        }
    }

    #[test]
    fn every_known_biome_maps_to_a_regular_guardian() {
        use crate::biomes::BiomeKind;
        let mut guardians = Vec::with_capacity(BiomeKind::ALL.len());
        for biome in BiomeKind::ALL {
            let guardian = BossArchetype::for_biome(biome);
            assert!(
                !matches!(
                    guardian,
                    BossArchetype::EclipseMonarch | BossArchetype::AbyssalTwin
                ),
                "обычная босс-волна не должна выбирать тайного босса"
            );
            assert!(!guardians.contains(&guardian), "duplicate biome guardian");
            guardians.push(guardian);
        }
        assert_eq!(guardians.len(), 24);
    }

    #[test]
    fn all_10_boss_mechanics_have_non_empty_names_and_hints() {
        let mechs = [
            BossMechanic::ShockwaveRing,
            BossMechanic::MinefieldGrid,
            BossMechanic::SummonSwarm,
            BossMechanic::BarricadeWall,
            BossMechanic::BlinkAmbush,
            BossMechanic::VortexSweep,
            BossMechanic::HazardZones,
            BossMechanic::AegisBarrier,
            BossMechanic::MirrorVolley,
            BossMechanic::GravityCrush,
        ];
        let mut names = HashSet::new();
        for m in mechs {
            assert!(!m.name().is_empty());
            assert!(!m.telegraph_hint().is_empty());
            assert!(names.insert(m.name()));
        }
    }

    #[test]
    fn every_boss_mechanic_is_used_by_at_least_one_boss() {
        let mut used = HashSet::new();
        for b in BossArchetype::ALL {
            used.insert(b.profile().mechanic as u8);
        }
        assert_eq!(used.len(), 10);
    }

    #[test]
    fn every_boss_phase_thresholds_are_ordered_and_bounded() {
        for b in BossArchetype::ALL {
            let p = b.profile();
            assert!((0.25..=0.45).contains(&p.phase_three_at));
            assert!((0.60..=0.75).contains(&p.phase_two_at));
            assert!(p.phase_three_at < p.phase_two_at);
        }
    }

    #[test]
    fn boss_wave_schedule_is_deterministic_and_covers_secret_slots() {
        assert_eq!(BossArchetype::for_wave(24), BossArchetype::EclipseMonarch);
        assert_eq!(BossArchetype::for_wave(30), BossArchetype::AbyssalTwin);
        assert_eq!(BossArchetype::for_wave(18), BossArchetype::for_wave(18));
    }

    #[test]
    fn boss_index_roundtrips_with_all_array() {
        for (i, b) in BossArchetype::ALL.iter().enumerate() {
            assert_eq!(b.index(), i);
        }
    }

    #[test]
    fn boss_profile_stat_multipliers_stay_in_safe_range() {
        for b in BossArchetype::ALL {
            let p = b.profile();
            assert!((0.80..=1.80).contains(&p.hp));
            assert!((0.75..=1.40).contains(&p.speed));
            assert!((0.85..=1.50).contains(&p.damage));
        }
    }

    #[test]
    fn phase_plan_clamps_out_of_range_phase_numbers() {
        let b = BossArchetype::Warden;
        assert_eq!(b.phase_plan(0), b.phase_plan(1));
        assert_eq!(b.phase_plan(9), b.phase_plan(3));
    }

    #[test]
    fn all_boss_attacks_have_positive_damage_and_telegraph() {
        for atk in [
            BossAttack::Charge,
            BossAttack::Volley,
            BossAttack::GroundRupture,
            BossAttack::Summon,
            BossAttack::BeamSweep,
            BossAttack::Minefield,
            BossAttack::BlinkStrike,
            BossAttack::NovaRing,
            BossAttack::Barricade,
            BossAttack::GravityPulse,
        ] {
            assert!(atk.base_damage() > 0.0);
            assert!(atk.has_telegraph());
        }
    }

    #[test]
    fn second_guardians_make_all_thirty_bosses_reachable() {
        use std::collections::HashSet;
        let mut seen = HashSet::new();
        for wave in (3..=96).step_by(3) {
            seen.insert(BossArchetype::encounter(wave).index());
        }
        assert_eq!(seen.len(), 30, "недостижимые боссы: {}", 30 - seen.len());
    }

    #[test]
    fn second_guardians_are_distinct_from_biome_guardians() {
        use crate::biomes::BiomeKind;
        use std::collections::HashSet;
        let guardians: HashSet<_> = BiomeKind::ALL
            .iter()
            .map(|biome| BossArchetype::for_biome(*biome).index())
            .collect();
        let mut rivals = HashSet::new();
        for biome in BiomeKind::ALL {
            if let Some(rival) = BossArchetype::rival_for_biome(biome) {
                assert!(!guardians.contains(&rival.index()));
                assert!(rivals.insert(rival.index()));
            }
        }
        assert_eq!(rivals.len(), 4);
    }

    #[test]
    fn normal_run_meets_five_different_bosses() {
        use std::collections::HashSet;
        let run: Vec<_> = [3, 6, 9, 12, 15]
            .iter()
            .map(|wave| BossArchetype::encounter(*wave))
            .collect();
        let unique: HashSet<_> = run.iter().map(|boss| boss.index()).collect();
        assert_eq!(unique.len(), 5, "босс повторился: {run:?}");
        assert_eq!(run[3], BossArchetype::GlacierWarden);
        assert_eq!(
            run[4],
            BossArchetype::for_biome(crate::biomes::for_wave(15).kind)
        );
    }

    #[test]
    fn phase_transition_never_skips_a_phase() {
        for boss in BossArchetype::ALL {
            let profile = boss.profile();
            assert_eq!(boss.phase_for(1.0, 1), 1);
            assert_eq!(boss.phase_for(profile.phase_two_at, 1), 2);
            assert_eq!(boss.phase_for(profile.phase_three_at, 2), 3);
            assert_eq!(boss.phase_for(0.0, 1), 2, "нельзя перескочить в 3");
            assert_eq!(boss.phase_for(0.0, 2), 3);
            assert_eq!(boss.phase_for(1.0, 3), 3);
        }
    }
}
