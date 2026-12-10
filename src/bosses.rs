//! Boss roster: readable archetypes with distinct combat profiles and phase plans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossArchetype { Warden, Ravager, Artillerist, Broodmother, Harbinger }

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
pub enum BossAttack { Charge, Volley, GroundRupture, Summon, BeamSweep, Minefield }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasePlan { pub phase: u8, pub attacks: &'static [BossAttack], pub warning_seconds: u16 }

const WARDEN: &[BossAttack] = &[BossAttack::Charge, BossAttack::GroundRupture];
const RAVAGER: &[BossAttack] = &[BossAttack::Charge, BossAttack::Volley];
const ARTILLERIST: &[BossAttack] = &[BossAttack::Volley, BossAttack::BeamSweep];
const BROODMOTHER: &[BossAttack] = &[BossAttack::Summon, BossAttack::Minefield];
const HARBINGER: &[BossAttack] = &[BossAttack::BeamSweep, BossAttack::GroundRupture, BossAttack::Summon];

impl BossArchetype {
    pub const ALL: [Self; 5] = [Self::Warden, Self::Ravager, Self::Artillerist, Self::Broodmother, Self::Harbinger];

    pub fn profile(self) -> BossProfile {
        match self {
            Self::Warden => BossProfile { archetype:self, name:"Страж бастиона", title:"Тяжёлый танк", hp:1.55, speed:0.78, damage:1.25, phase_two_at:0.66, phase_three_at:0.28 },
            Self::Ravager => BossProfile { archetype:self, name:"Кровавый гонитель", title:"Агрессивный дуэлянт", hp:0.88, speed:1.48, damage:1.15, phase_two_at:0.70, phase_three_at:0.30 },
            Self::Artillerist => BossProfile { archetype:self, name:"Орудие пустоты", title:"Дальний обстрел", hp:1.08, speed:0.90, damage:1.10, phase_two_at:0.62, phase_three_at:0.25 },
            Self::Broodmother => BossProfile { archetype:self, name:"Матриарх выводка", title:"Призыватель", hp:1.22, speed:0.82, damage:0.95, phase_two_at:0.68, phase_three_at:0.32 },
            Self::Harbinger => BossProfile { archetype:self, name:"Предвестник конца", title:"Финальный экзамен", hp:1.35, speed:1.05, damage:1.35, phase_two_at:0.72, phase_three_at:0.38 },
        }
    }

    pub fn for_wave(wave: u32) -> Self {
        if wave >= 15 { Self::Harbinger } else { Self::ALL[((wave / 3).saturating_sub(1) as usize) % 4] }
    }

    pub fn phase_plan(self, phase: u8) -> PhasePlan {
        let attacks = match self {
            Self::Warden => WARDEN, Self::Ravager => RAVAGER, Self::Artillerist => ARTILLERIST,
            Self::Broodmother => BROODMOTHER, Self::Harbinger => HARBINGER,
        };
        PhasePlan { phase: phase.clamp(1, 3), attacks, warning_seconds: if phase >= 3 { 1000 } else { 1200 } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boss_roster_has_five_distinct_profiles() {
        for (i, boss) in BossArchetype::ALL.iter().enumerate() {
            assert!(!BossArchetype::ALL[i+1..].contains(boss));
            assert!(!boss.profile().name.is_empty());
        }
    }
    #[test]
    fn final_boss_is_a_distinct_archetype() {
        assert_eq!(BossArchetype::for_wave(15), BossArchetype::Harbinger);
        assert_ne!(BossArchetype::for_wave(3), BossArchetype::for_wave(6));
    }
}
