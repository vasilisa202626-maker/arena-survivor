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
            BiomeKind::ObsidianForge => ("Обсидиановая ковка", "Наберите 34 очка охоты", 34, 110),
            BiomeKind::AstralVault => ("Звёздный дозор", "Наберите 35 очков охоты", 35, 115),
            BiomeKind::SolarBastion => ("Солнечный рубеж", "Наберите 36 очков охоты", 36, 120),
            BiomeKind::AbyssalRift => ("Разлом бездны", "Наберите 37 очков охоты", 37, 125),
            BiomeKind::AetherSpire => ("Шпиль эфира", "Наберите 38 очков охоты", 38, 130),
            BiomeKind::CrimsonMarsh => ("Багровая топь", "Наберите 39 очков охоты", 39, 135),
            BiomeKind::RunicSanctuary => {
                ("Руническое святилище", "Наберите 40 очков охоты", 40, 140)
            }
            BiomeKind::StarlightGlade => ("Звёздная поляна", "Наберите 41 очко охоты", 41, 150),
            BiomeKind::ShadowCatacomb => ("Катакомбы теней", "Наберите 42 очка охоты", 42, 160),
            BiomeKind::VenomHollow => ("Ядовитая низина", "Наберите 43 очка охоты", 43, 170),
            BiomeKind::IronCitadel => ("Железная цитадель", "Наберите 44 очка охоты", 44, 180),
            BiomeKind::FrostPeak => ("Морозный пик", "Наберите 45 очков охоты", 45, 190),
            BiomeKind::ThunderPlateau => ("Громовое плато", "Наберите 46 очков охоты", 46, 200),
            BiomeKind::AstralNexus => ("Астральный нексус", "Наберите 47 очков охоты", 47, 210),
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
        let trials: Vec<_> = [
            BiomeKind::AshenFoundry,
            BiomeKind::VerdantRift,
            BiomeKind::FrozenSanctum,
            BiomeKind::VoidCore,
            BiomeKind::SunkenArchive,
            BiomeKind::CrimsonCitadel,
        ]
        .into_iter()
        .map(RealmTrial::for_biome)
        .collect();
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

    #[test]
    fn every_biome_has_a_distinct_trial() {
        use crate::biomes::{for_wave, BiomeKind};
        let mut names = Vec::new();
        let mut kinds = Vec::new();
        for index in 0..22u32 {
            let biome = for_wave(1 + index * 4);
            let trial = RealmTrial::for_biome(biome.kind);
            assert!(trial.target >= 20, "цель испытания не меньше 20");
            assert!(trial.reward >= 60, "награда должна быть ощутимой");
            names.push(trial.name);
            kinds.push(biome.kind);
        }
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 22, "у всех биомов своё имя испытания");
        assert!(kinds.contains(&BiomeKind::AstralNexus));
    }
}
