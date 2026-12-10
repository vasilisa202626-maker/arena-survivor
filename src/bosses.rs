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
    pub const ALL: [Self; 9] = [
        Self::Warden,
        Self::Ravager,
        Self::Artillerist,
        Self::Broodmother,
        Self::Stormcaller,
        Self::Devourer,
        Self::Harbinger,
        Self::EclipseMonarch,
        Self::AbyssalTwin,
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
}
