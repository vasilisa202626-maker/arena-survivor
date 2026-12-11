//! Deterministic optional chamber challenges tied to realm transitions.
use crate::biomes::BiomeKind;
use crate::game::EnemyKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretRoom {
    pub name: &'static str,
    pub objective: &'static str,
    pub progress: u32,
    pub target: u32,
    pub reward: u64,
    pub active: bool,
    pub completed: bool,
}

impl SecretRoom {
    pub fn for_biome(biome: BiomeKind) -> Self {
        let (name, objective, target, reward) = match biome {
            BiomeKind::AshenFoundry => ("Тайная кузня", "Победите стражей кузни", 10, 90),
            BiomeKind::VerdantRift => ("Зелёное убежище", "Зачистите скрытое логово", 12, 100),
            BiomeKind::FrozenSanctum => ("Ледяная крипта", "Разбудите и победите стражей", 9, 95),
            BiomeKind::VoidCore => ("Комната разлома", "Стабилизируйте ядро", 14, 120),
            BiomeKind::SunkenArchive => {
                ("Затонувшая сокровищница", "Очистите архивный зал", 11, 115)
            }
            BiomeKind::CrimsonCitadel => ("Зал алой короны", "Победите охрану цитадели", 15, 140),
            BiomeKind::CrystalAbyss => ("Кристальный грот", "Разбейте стражей-кристаллов", 13, 125),
            BiomeKind::StormSpire => ("Зал громов", "Выдержите натиск бури", 14, 130),
            BiomeKind::ObsidianForge => (
                "Плавильня титанов",
                "Разбейте обсидиановых стражей",
                15,
                145,
            ),
            BiomeKind::AstralVault => ("Хранилище звёзд", "Зачистите астральный сейф", 16, 150),
            BiomeKind::SolarBastion => {
                ("Святилище рассвета", "Победите солнечный гарнизон", 15, 148)
            }
            BiomeKind::AbyssalRift => ("Дно разлома", "Одолейте глубинных хищников", 16, 155),
            BiomeKind::AetherSpire => ("Шпиль эфира", "Подавите эфирных часовых", 14, 142),
            BiomeKind::CrimsonMarsh => ("Кровавое болото", "Очистите трясину от элиты", 13, 132),
            BiomeKind::RunicSanctuary => ("Рунная палата", "Сломите руническую охрану", 14, 138),
            BiomeKind::StarlightGlade => ("Роща светил", "Усмирите стражей рощи", 11, 118),
            BiomeKind::ShadowCatacomb => ("Склеп теней", "Зачистите катакомбы", 15, 146),
            BiomeKind::VenomHollow => ("Гнездо яда", "Уничтожьте ядовитый выводок", 13, 134),
            BiomeKind::IronCitadel => ("Стальной бастион", "Прорвите железный заслон", 17, 160),
            BiomeKind::FrostPeak => ("Ледяная вершина", "Одолейте горных стражей", 12, 124),
            BiomeKind::ThunderPlateau => ("Грозовой алтарь", "Победите штормовую гвардию", 15, 152),
            BiomeKind::AstralNexus => ("Сердце нексуса", "Удержите центр схождения", 18, 170),
            BiomeKind::DawnCitadel => ("Цитадель зари", "Разбейте авангард рассвета", 14, 144),
            BiomeKind::DuskHollow => ("Лощина заката", "Истребите ночных охотников", 14, 140),
        };
        Self {
            name,
            objective,
            progress: 0,
            target,
            reward,
            active: true,
            completed: false,
        }
    }

    /// Regular enemies add one point, elites three, bosses six.
    pub fn register_kill(&mut self, kind: EnemyKind) -> bool {
        if !self.active || self.completed {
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
        if self.progress == self.target {
            self.completed = true;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_biomes_have_distinct_room_challenges() {
        let rooms: Vec<_> = BiomeKind::ALL
            .into_iter()
            .map(SecretRoom::for_biome)
            .collect();
        assert_eq!(rooms.len(), 24);
        for (index, room) in rooms.iter().enumerate() {
            assert!(room.target >= 9 && room.reward >= 90);
            assert!(!rooms[index + 1..]
                .iter()
                .any(|other| other.name == room.name));
        }
    }

    #[test]
    fn room_completes_once_and_caps_progress() {
        let mut room = SecretRoom::for_biome(BiomeKind::AshenFoundry);
        let target = room.target;
        assert!(!room.register_kill(EnemyKind::Elite));
        let mut completions = 0;
        for _ in 0..10 {
            if room.register_kill(EnemyKind::Boss) {
                completions += 1;
            }
        }
        assert!(room.completed);
        assert_eq!(completions, 1);
        assert_eq!(room.progress, target);
        assert!(!room.register_kill(EnemyKind::Boss));
    }
}
