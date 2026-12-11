//! Short, biome-bound trials. Progress is run-local and deterministic.
use crate::biomes::BiomeKind;
use crate::game::EnemyKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealmTrial {
    pub name: &'static str,
    pub description: &'static str,
    pub progress: u32,
    pub target: u32,
    pub reward: u64,
    pub completed: bool,
}

impl RealmTrial {
    pub fn for_biome(biome: BiomeKind) -> Self {
        let (name, description, target, reward) = match biome {
            BiomeKind::AshenFoundry => ("Испытание кузни", "Наберите 24 очка охоты", 24, 65),
            BiomeKind::VerdantRift => ("Зачистка разлома", "Наберите 28 очков охоты", 28, 75),
            BiomeKind::FrozenSanctum => ("Стойкость святилища", "Наберите 22 очка охоты", 22, 70),
            BiomeKind::VoidCore => ("Охота в пустоте", "Наберите 30 очков охоты", 30, 90),
            BiomeKind::SunkenArchive => ("Архивный дозор", "Наберите 26 очков охоты", 26, 85),
            BiomeKind::CrimsonCitadel => ("Кровавый поход", "Наберите 32 очка охоты", 32, 100),
            BiomeKind::CrystalAbyss => ("Эхо бездны", "Наберите 29 очков охоты", 29, 95),
            BiomeKind::StormSpire => ("Гроза шпиля", "Наберите 33 очка охоты", 33, 105),
            BiomeKind::ObsidianForge => ("Жар обсидиана", "Наберите 34 очка охоты", 34, 110),
            BiomeKind::AstralVault => ("Астральный дозор", "Наберите 35 очков охоты", 35, 115),
            BiomeKind::SolarBastion => ("Солнечный рубеж", "Наберите 36 очков охоты", 36, 120),
            BiomeKind::AbyssalRift => ("Глубинная охота", "Наберите 37 очков охоты", 37, 125),
            BiomeKind::AetherSpire => ("Эфирный натиск", "Наберите 38 очков охоты", 38, 130),
            BiomeKind::CrimsonMarsh => ("Багровая топь", "Наберите 31 очко охоты", 31, 102),
            BiomeKind::RunicSanctuary => ("Рунный обет", "Наберите 32 очка охоты", 32, 108),
            BiomeKind::StarlightGlade => ("Звёздная поляна", "Наберите 27 очков охоты", 27, 88),
            BiomeKind::ShadowCatacomb => ("Теневой лабиринт", "Наберите 34 очка охоты", 34, 112),
            BiomeKind::VenomHollow => ("Ядовитое ущелье", "Наберите 30 очков охоты", 30, 98),
            BiomeKind::IronCitadel => ("Железная осада", "Наберите 39 очков охоты", 39, 135),
            BiomeKind::FrostPeak => ("Хребет бурана", "Наберите 25 очков охоты", 25, 82),
            BiomeKind::ThunderPlateau => ("Громовое плато", "Наберите 36 очков охоты", 36, 122),
            BiomeKind::AstralNexus => ("Схождение узлов", "Наберите 40 очков охоты", 40, 140),
            BiomeKind::DawnCitadel => ("Рассветный марш", "Наберите 35 очков охоты", 35, 118),
            BiomeKind::DuskHollow => ("Сумеречный рейд", "Наберите 33 очка охоты", 33, 114),
        };
        Self {
            name,
            description,
            progress: 0,
            target,
            reward,
            completed: false,
        }
    }

    /// Regular enemy = 1, elite = 3, boss = 6 trial points.
    /// Returns true only once, on the frame the trial is completed.
    pub fn register_kill(&mut self, kind: EnemyKind) -> bool {
        if self.completed {
            return false;
        }
        let points = match kind {
            EnemyKind::Chaser
            | EnemyKind::Runner
            | EnemyKind::Tank
            | EnemyKind::EmberHound
            | EnemyKind::BriarGuard
            | EnemyKind::FrostWisp
            | EnemyKind::RiftStalker
            | EnemyKind::ArchiveSentinel
            | EnemyKind::CrimsonDuelist => 1,
            EnemyKind::Elite => 3,
            EnemyKind::Boss => 6,
        };
        self.progress = self.progress.saturating_add(points).min(self.target);
        if self.progress >= self.target {
            self.completed = true;
            true
        } else {
            false
        }
    }

    pub fn fraction(self) -> f32 {
        self.progress as f32 / self.target.max(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_realm_has_a_distinct_trial_and_reward() {
        let trials: Vec<_> = BiomeKind::ALL
            .into_iter()
            .map(RealmTrial::for_biome)
            .collect();
        assert_eq!(trials.len(), 24);
        for (index, trial) in trials.iter().enumerate() {
            assert!(!trial.name.is_empty() && !trial.description.is_empty());
            assert!(trial.target >= 20 && trial.reward >= 60);
            assert!(!trials[index + 1..]
                .iter()
                .any(|other| other.name == trial.name));
        }
    }

    #[test]
    fn elite_and_boss_kills_advance_trials_faster_and_reward_once() {
        let mut trial = RealmTrial::for_biome(BiomeKind::AshenFoundry);
        let target = trial.target;
        assert!(target >= 20, "цель испытания задаётся профилем биома");
        assert!(!trial.register_kill(EnemyKind::Elite));
        assert_eq!(trial.progress, 3);
        let mut completions = 0;
        for _ in 0..10 {
            if trial.register_kill(EnemyKind::Boss) {
                completions += 1;
            }
        }
        assert!(trial.completed);
        assert_eq!(completions, 1);
        assert_eq!(trial.progress, target);
        assert!(!trial.register_kill(EnemyKind::Boss));
    }
}
