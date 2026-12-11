//! Boss roster: readable archetypes with distinct combat profiles and phase plans.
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossAttack {
    Charge,
    Volley,
    GroundRupture,
    Summon,
    BeamSweep,
    Minefield,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasePlan {
    pub phase: u8,
    pub attacks: &'static [BossAttack],
    pub warning_seconds: u16,
}

const WARDEN: &[BossAttack] = &[BossAttack::Charge, BossAttack::GroundRupture];
const RAVAGER: &[BossAttack] = &[BossAttack::Charge, BossAttack::Volley];
const ARTILLERIST: &[BossAttack] = &[BossAttack::Volley, BossAttack::BeamSweep];
const BROODMOTHER: &[BossAttack] = &[BossAttack::Summon, BossAttack::Minefield];
const HARBINGER: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::GroundRupture,
    BossAttack::Summon,
];
const STORMCALLER: &[BossAttack] = &[BossAttack::BeamSweep, BossAttack::Volley];
const DEVOURER: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::GroundRupture,
];
const WARDEN_PHASE_TWO: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::GroundRupture,
    BossAttack::Volley,
];
const RAVAGER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::Volley,
    BossAttack::Minefield,
];
const STORMCALLER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::Volley,
    BossAttack::Minefield,
];
const DEVOURER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::GroundRupture,
    BossAttack::Volley,
];
const HARBINGER_PHASE_TWO: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::GroundRupture,
    BossAttack::Summon,
    BossAttack::Volley,
];
const ABYSSAL_PHASE_TWO: &[BossAttack] = &[
    BossAttack::GroundRupture,
    BossAttack::Volley,
    BossAttack::Summon,
    BossAttack::BeamSweep,
];
const WARDEN_FINAL: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::GroundRupture,
    BossAttack::Minefield,
];
const RAVAGER_FINAL: &[BossAttack] = &[
    BossAttack::Charge,
    BossAttack::Volley,
    BossAttack::GroundRupture,
];
const ARTILLERIST_FINAL: &[BossAttack] = &[
    BossAttack::Volley,
    BossAttack::BeamSweep,
    BossAttack::Minefield,
];
const BROODMOTHER_FINAL: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::BeamSweep,
];
const HARBINGER_FINAL: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::GroundRupture,
    BossAttack::Summon,
    BossAttack::Minefield,
];
const STORMCALLER_FINAL: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::Volley,
    BossAttack::GroundRupture,
];
const DEVOURER_FINAL: &[BossAttack] = &[
    BossAttack::Summon,
    BossAttack::Minefield,
    BossAttack::GroundRupture,
    BossAttack::BeamSweep,
];
const ECLIPSE_FINAL: &[BossAttack] = &[
    BossAttack::BeamSweep,
    BossAttack::Charge,
    BossAttack::Minefield,
    BossAttack::Summon,
];
const ABYSSAL_FINAL: &[BossAttack] = &[
    BossAttack::GroundRupture,
    BossAttack::Volley,
    BossAttack::Summon,
    BossAttack::BeamSweep,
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

    pub fn profile(self) -> BossProfile {
        match self {
            Self::Warden => BossProfile {
                archetype: self,
                name: "Страж бастиона",
                title: "Тяжёлый танк",
                hp: 1.55,
                speed: 0.78,
                damage: 1.25,
                phase_two_at: 0.66,
                phase_three_at: 0.28,
            },
            Self::Ravager => BossProfile {
                archetype: self,
                name: "Кровавый гонитель",
                title: "Агрессивный дуэлянт",
                hp: 0.88,
                speed: 1.48,
                damage: 1.15,
                phase_two_at: 0.70,
                phase_three_at: 0.30,
            },
            Self::Artillerist => BossProfile {
                archetype: self,
                name: "Орудие пустоты",
                title: "Дальний обстрел",
                hp: 1.08,
                speed: 0.90,
                damage: 1.10,
                phase_two_at: 0.62,
                phase_three_at: 0.25,
            },
            Self::Broodmother => BossProfile {
                archetype: self,
                name: "Матриарх выводка",
                title: "Призыватель",
                hp: 1.22,
                speed: 0.82,
                damage: 0.95,
                phase_two_at: 0.68,
                phase_three_at: 0.32,
            },
            Self::Stormcaller => BossProfile {
                archetype: self,
                name: "Громовержец",
                title: "Повелитель разрядов",
                hp: 1.12,
                speed: 1.08,
                damage: 1.22,
                phase_two_at: 0.64,
                phase_three_at: 0.27,
            },
            Self::Devourer => BossProfile {
                archetype: self,
                name: "Пожиратель бастиона",
                title: "Живой катаклизм",
                hp: 1.62,
                speed: 0.72,
                damage: 1.42,
                phase_two_at: 0.68,
                phase_three_at: 0.30,
            },
            Self::Harbinger => BossProfile {
                archetype: self,
                name: "Предвестник конца",
                title: "Финальный экзамен",
                hp: 1.35,
                speed: 1.05,
                damage: 1.35,
                phase_two_at: 0.72,
                phase_three_at: 0.38,
            },
            Self::EclipseMonarch => BossProfile {
                archetype: self,
                name: "Монарх затмения",
                title: "Тайный владыка архива",
                hp: 1.82,
                speed: 1.12,
                damage: 1.38,
                phase_two_at: 0.72,
                phase_three_at: 0.34,
            },
            Self::AbyssalTwin => BossProfile {
                archetype: self,
                name: "Близнецы бездны",
                title: "Тайная стража цитадели",
                hp: 2.05,
                speed: 0.96,
                damage: 1.48,
                phase_two_at: 0.68,
                phase_three_at: 0.32,
            },
            Self::CrystalWeaver => BossProfile {
                archetype: self,
                name: "Кристальный ткач",
                title: "Страж кристальной бездны",
                hp: 1.32,
                speed: 1.05,
                damage: 1.18,
                phase_two_at: 0.65,
                phase_three_at: 0.28,
            },
            Self::TempestArchon => BossProfile {
                archetype: self,
                name: "Архонт бури",
                title: "Повелитель грозового шпиля",
                hp: 1.28,
                speed: 1.18,
                damage: 1.22,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::ObsidianTitan => BossProfile {
                archetype: self,
                name: "Обсидиановый титан",
                title: "Колосс обсидиановой кузни",
                hp: 1.72,
                speed: 0.84,
                damage: 1.38,
                phase_two_at: 0.68,
                phase_three_at: 0.30,
            },
            Self::AstralWeaver => BossProfile {
                archetype: self,
                name: "Астральный прядильщик",
                title: "Хранитель астрального чертога",
                hp: 1.36,
                speed: 1.14,
                damage: 1.26,
                phase_two_at: 0.64,
                phase_three_at: 0.28,
            },
            Self::SolarSeraph => BossProfile {
                archetype: self,
                name: "Солнечный серафим",
                title: "Страж солнечного бастиона",
                hp: 1.54,
                speed: 1.06,
                damage: 1.32,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::AbyssalLeviathan => BossProfile {
                archetype: self,
                name: "Левиафан бездны",
                title: "Ужас разлома бездны",
                hp: 1.88,
                speed: 0.92,
                damage: 1.44,
                phase_two_at: 0.70,
                phase_three_at: 0.32,
            },
            Self::AetherArchmage => BossProfile {
                archetype: self,
                name: "Эфирный архимаг",
                title: "Владыка эфирного шпиля",
                hp: 1.38,
                speed: 1.12,
                damage: 1.24,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::MarshHydra => BossProfile {
                archetype: self,
                name: "Гидра багровой топи",
                title: "Тварь болот",
                hp: 1.66,
                speed: 0.88,
                damage: 1.3,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::RunicGolem => BossProfile {
                archetype: self,
                name: "Рунический голем",
                title: "Страж святилища",
                hp: 1.78,
                speed: 0.8,
                damage: 1.34,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::StarlightWisp => BossProfile {
                archetype: self,
                name: "Звёздный дух",
                title: "Хранитель поляны",
                hp: 1.26,
                speed: 1.24,
                damage: 1.2,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::ShadowStalker => BossProfile {
                archetype: self,
                name: "Теневой преследователь",
                title: "Охотник катакомб",
                hp: 1.3,
                speed: 1.32,
                damage: 1.28,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::VenomQueen => BossProfile {
                archetype: self,
                name: "Королева яда",
                title: "Матриарх лощины",
                hp: 1.44,
                speed: 1.04,
                damage: 1.24,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::IronColossus => BossProfile {
                archetype: self,
                name: "Железный колосс",
                title: "Оплот цитадели",
                hp: 1.85,
                speed: 0.76,
                damage: 1.4,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::FrostMonarch => BossProfile {
                archetype: self,
                name: "Ледяной монарх",
                title: "Повелитель вершины",
                hp: 1.56,
                speed: 0.92,
                damage: 1.26,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::ThunderDrake => BossProfile {
                archetype: self,
                name: "Грозовой дрейк",
                title: "Дракон плато",
                hp: 1.42,
                speed: 1.18,
                damage: 1.32,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::NexusOverlord => BossProfile {
                archetype: self,
                name: "Владыка нексуса",
                title: "Архитектор пустоты",
                hp: 1.74,
                speed: 1.08,
                damage: 1.42,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::DawnHerald => BossProfile {
                archetype: self,
                name: "Вестник рассвета",
                title: "Страж цитадели рассвета",
                hp: 1.48,
                speed: 1.08,
                damage: 1.28,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::DuskReaper => BossProfile {
                archetype: self,
                name: "Жнец заката",
                title: "Тень сумрачной лощины",
                hp: 1.36,
                speed: 1.24,
                damage: 1.3,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::MagmaBehemoth => BossProfile {
                archetype: self,
                name: "Магматический бегемот",
                title: "Чудовище кальдеры",
                hp: 1.76,
                speed: 0.86,
                damage: 1.38,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::GlacierWarden => BossProfile {
                archetype: self,
                name: "Страж ледника",
                title: "Ледяной бастион",
                hp: 1.84,
                speed: 0.78,
                damage: 1.26,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
            Self::TempestEmpress => BossProfile {
                archetype: self,
                name: "Императрица бурь",
                title: "Повелительница атолла",
                hp: 1.32,
                speed: 1.26,
                damage: 1.28,
                phase_two_at: 0.66,
                phase_three_at: 0.30,
            },
        }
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

    pub fn phase_plan(self, phase: u8) -> PhasePlan {
        let phase = phase.clamp(1, 3);
        let attacks = if phase == 3 {
            match self {
                Self::Warden => WARDEN_FINAL,
                Self::Ravager => RAVAGER_FINAL,
                Self::Artillerist => ARTILLERIST_FINAL,
                Self::Broodmother => BROODMOTHER_FINAL,
                Self::Stormcaller => STORMCALLER_FINAL,
                Self::Devourer => DEVOURER_FINAL,
                Self::Harbinger => HARBINGER_FINAL,
                Self::EclipseMonarch => ECLIPSE_FINAL,
                Self::AbyssalTwin => ABYSSAL_FINAL,
                Self::CrystalWeaver => ECLIPSE_FINAL,
                Self::TempestArchon => STORMCALLER_FINAL,
                Self::ObsidianTitan => DEVOURER_FINAL,
                Self::AstralWeaver => ECLIPSE_FINAL,
                Self::SolarSeraph => HARBINGER_FINAL,
                Self::AbyssalLeviathan => ABYSSAL_FINAL,
                Self::AetherArchmage => HARBINGER_FINAL,
                Self::MarshHydra => DEVOURER_FINAL,
                Self::RunicGolem => WARDEN_FINAL,
                Self::StarlightWisp => STORMCALLER_FINAL,
                Self::ShadowStalker => RAVAGER_FINAL,
                Self::VenomQueen => BROODMOTHER_FINAL,
                Self::IronColossus => WARDEN_FINAL,
                Self::FrostMonarch => ECLIPSE_FINAL,
                Self::ThunderDrake => STORMCALLER_FINAL,
                Self::NexusOverlord => ABYSSAL_FINAL,
                Self::DawnHerald => HARBINGER_FINAL,
                Self::DuskReaper => RAVAGER_FINAL,
                Self::MagmaBehemoth => DEVOURER_FINAL,
                Self::GlacierWarden => WARDEN_FINAL,
                Self::TempestEmpress => STORMCALLER_FINAL,
            }
        } else if phase == 2 {
            match self {
                Self::Warden => WARDEN_PHASE_TWO,
                Self::Ravager => RAVAGER_PHASE_TWO,
                Self::Artillerist => ARTILLERIST_FINAL,
                Self::Broodmother => BROODMOTHER_FINAL,
                Self::Stormcaller => STORMCALLER_PHASE_TWO,
                Self::Devourer => DEVOURER_PHASE_TWO,
                Self::Harbinger => HARBINGER_PHASE_TWO,
                Self::EclipseMonarch => ECLIPSE_FINAL,
                Self::AbyssalTwin => ABYSSAL_PHASE_TWO,
                Self::CrystalWeaver => BROODMOTHER_FINAL,
                Self::TempestArchon => STORMCALLER_PHASE_TWO,
                Self::ObsidianTitan => WARDEN_PHASE_TWO,
                Self::AstralWeaver => HARBINGER_PHASE_TWO,
                Self::SolarSeraph => STORMCALLER_PHASE_TWO,
                Self::AbyssalLeviathan => DEVOURER_PHASE_TWO,
                Self::AetherArchmage => HARBINGER_PHASE_TWO,
                Self::MarshHydra => BROODMOTHER_FINAL,
                Self::RunicGolem => WARDEN_PHASE_TWO,
                Self::StarlightWisp => STORMCALLER_PHASE_TWO,
                Self::ShadowStalker => RAVAGER_PHASE_TWO,
                Self::VenomQueen => BROODMOTHER_FINAL,
                Self::IronColossus => WARDEN_PHASE_TWO,
                Self::FrostMonarch => WARDEN_PHASE_TWO,
                Self::ThunderDrake => STORMCALLER_PHASE_TWO,
                Self::NexusOverlord => HARBINGER_PHASE_TWO,
                Self::DawnHerald => HARBINGER_PHASE_TWO,
                Self::DuskReaper => RAVAGER_PHASE_TWO,
                Self::MagmaBehemoth => DEVOURER_PHASE_TWO,
                Self::GlacierWarden => WARDEN_PHASE_TWO,
                Self::TempestEmpress => STORMCALLER_PHASE_TWO,
            }
        } else {
            match self {
                Self::Warden => WARDEN,
                Self::Ravager => RAVAGER,
                Self::Artillerist => ARTILLERIST,
                Self::Broodmother => BROODMOTHER,
                Self::Stormcaller => STORMCALLER,
                Self::Devourer => DEVOURER,
                Self::Harbinger => HARBINGER,
                Self::EclipseMonarch => HARBINGER,
                Self::AbyssalTwin => DEVOURER,
                Self::CrystalWeaver => ARTILLERIST,
                Self::TempestArchon => STORMCALLER,
                Self::ObsidianTitan => WARDEN,
                Self::AstralWeaver => ARTILLERIST,
                Self::SolarSeraph => STORMCALLER,
                Self::AbyssalLeviathan => DEVOURER,
                Self::AetherArchmage => ARTILLERIST,
                Self::MarshHydra => DEVOURER,
                Self::RunicGolem => WARDEN,
                Self::StarlightWisp => STORMCALLER,
                Self::ShadowStalker => RAVAGER,
                Self::VenomQueen => BROODMOTHER,
                Self::IronColossus => WARDEN,
                Self::FrostMonarch => ARTILLERIST,
                Self::ThunderDrake => STORMCALLER,
                Self::NexusOverlord => HARBINGER,
                Self::DawnHerald => HARBINGER,
                Self::DuskReaper => RAVAGER,
                Self::MagmaBehemoth => DEVOURER,
                Self::GlacierWarden => WARDEN,
                Self::TempestEmpress => STORMCALLER,
            }
        };
        PhasePlan {
            phase,
            attacks,
            warning_seconds: if phase >= 3 {
                850
            } else if phase == 2 {
                1050
            } else {
                1200
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boss_roster_has_nine_distinct_profiles() {
        for (i, boss) in BossArchetype::ALL.iter().enumerate() {
            assert!(!BossArchetype::ALL[i + 1..].contains(boss));
            assert!(!boss.profile().name.is_empty());
        }
    }
    #[test]
    fn final_phase_adds_a_distinct_attack_and_shortens_warnings() {
        for boss in BossArchetype::ALL {
            let phase_one = boss.phase_plan(1);
            let phase_three = boss.phase_plan(3);
            assert!(phase_three.attacks.len() > phase_one.attacks.len());
            assert!(phase_three.warning_seconds < phase_one.warning_seconds);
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
        use crate::biomes::BiomeKind::*;
        for biome in [
            AshenFoundry,
            VerdantRift,
            FrozenSanctum,
            VoidCore,
            SunkenArchive,
            CrimsonCitadel,
        ] {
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
        let mut names = std::collections::HashSet::new();
        assert_eq!(BossArchetype::ALL.len(), 30);
        for boss in BossArchetype::ALL {
            assert!(names.insert(boss.profile().name), "duplicate boss name");
        }
    }
}
