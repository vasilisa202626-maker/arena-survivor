//! Run-only equipment: two slots with distinct stat hooks and build affinities.
use crate::characters::CharacterKind;
use crate::game::{PassiveKind, Stats, WeaponKind};
use crate::meta::MetaProgress;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ItemRarity {
    Common = 0,
    Rare = 1,
    Epic = 2,
    Legendary = 3,
}
impl ItemRarity {
    pub fn from_tier(tier: u8) -> Self {
        match tier {
            1 => Self::Rare,
            2 => Self::Epic,
            3.. => Self::Legendary,
            _ => Self::Common,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Common => "Обычный",
            Self::Rare => "Редкий",
            Self::Epic => "Эпический",
            Self::Legendary => "Легендарный",
        }
    }
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Common => 1.0,
            Self::Rare => 1.25,
            Self::Epic => 1.6,
            Self::Legendary => 2.1,
        }
    }
    pub fn roll(luck: f32, roll: f32) -> Self {
        let luck_bonus = ((luck - 1.0).max(0.0) * 0.035).min(0.12);
        let legendary = 0.015 + luck_bonus * 0.18;
        let epic = 0.085 + luck_bonus * 0.35;
        let rare = 0.28 + luck_bonus * 0.55;
        if roll < legendary {
            Self::Legendary
        } else if roll < legendary + epic {
            Self::Epic
        } else if roll < legendary + epic + rare {
            Self::Rare
        } else {
            Self::Common
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearKind {
    WarDrum,
    AegisCoil,
    PhaseBoots,
    PrismLens,
    ChronoSpindle,
    GreedEngine,
    CrystalCore,
    StormHarness,
    TemporalOrb,
    BastionPlate,
    VoidRing,
    ThunderGauntlet,
    FrostMantle,
    ObsidianGreaves,
    AetherCrown,
    CrimsonCloak,
    RunicShield,
    GaleGreaves,
    StarlightPendant,
    VenomBracers,
    AstralAstrolabe,
    IronPauldrons,
    SunfireBelt,
    ShadowHood,
    ArcaneCodex,
    TitanGauntlets,
    DawnBlade,
    GlacierHelm,
    TempestBoots,
    VoidAmulet,
    GoldenCrown,
    EmeraldCloak,
    SolarPauldrons,
    AbyssalHelm,
    MagnetGloves,
    StarlightMantle,
    ArcaneOrb,
    FrostAmulet,
    ThunderBelt,
    AstralCrown,
}

impl GearKind {
    pub const ALL: [Self; 40] = [
        Self::WarDrum,
        Self::AegisCoil,
        Self::PhaseBoots,
        Self::PrismLens,
        Self::ChronoSpindle,
        Self::GreedEngine,
        Self::CrystalCore,
        Self::StormHarness,
        Self::TemporalOrb,
        Self::BastionPlate,
        Self::VoidRing,
        Self::ThunderGauntlet,
        Self::FrostMantle,
        Self::ObsidianGreaves,
        Self::AetherCrown,
        Self::CrimsonCloak,
        Self::RunicShield,
        Self::GaleGreaves,
        Self::StarlightPendant,
        Self::VenomBracers,
        Self::AstralAstrolabe,
        Self::IronPauldrons,
        Self::SunfireBelt,
        Self::ShadowHood,
        Self::ArcaneCodex,
        Self::TitanGauntlets,
        Self::DawnBlade,
        Self::GlacierHelm,
        Self::TempestBoots,
        Self::VoidAmulet,
        Self::GoldenCrown,
        Self::EmeraldCloak,
        Self::SolarPauldrons,
        Self::AbyssalHelm,
        Self::MagnetGloves,
        Self::StarlightMantle,
        Self::ArcaneOrb,
        Self::FrostAmulet,
        Self::ThunderBelt,
        Self::AstralCrown,
    ];
    pub const MAX_SLOTS: usize = 2;
    pub fn name(self) -> &'static str {
        match self {
            Self::WarDrum => "Боевой барабан",
            Self::AegisCoil => "Катушка эгиды",
            Self::PhaseBoots => "Фазовые сапоги",
            Self::PrismLens => "Призматическая линза",
            Self::ChronoSpindle => "Хроно-веретено",
            Self::GreedEngine => "Двигатель наживы",
            Self::CrystalCore => "Кристальное ядро",
            Self::StormHarness => "Грозовая перевязь",
            Self::TemporalOrb => "Сфера времени",
            Self::BastionPlate => "Пластина бастиона",
            Self::VoidRing => "Кольцо пустоты",
            Self::ThunderGauntlet => "Грозовая перчатка",
            Self::FrostMantle => "Ледяная мантия",
            Self::ObsidianGreaves => "Обсидиановые поножи",
            Self::AetherCrown => "Корона эфира",
            Self::CrimsonCloak => "Багровый плащ",
            Self::RunicShield => "Рунический щит",
            Self::GaleGreaves => "Поножи шквала",
            Self::StarlightPendant => "Кулон звёзд",
            Self::VenomBracers => "Ядовитые наручи",
            Self::AstralAstrolabe => "Астральная астролябия",
            Self::IronPauldrons => "Железные наплечники",
            Self::SunfireBelt => "Пояс солнечного огня",
            Self::ShadowHood => "Капюшон теней",
            Self::ArcaneCodex => "Тайный кодекс",
            Self::TitanGauntlets => "Перчатки титана",
            Self::DawnBlade => "Клинок рассвета",
            Self::GlacierHelm => "Шлем ледника",
            Self::TempestBoots => "Сапоги бури",
            Self::VoidAmulet => "Амулет пустоты",
            Self::GoldenCrown => "Золотая корона",
            Self::EmeraldCloak => "Изумрудный плащ",
            Self::SolarPauldrons => "Солнечные наплечники",
            Self::AbyssalHelm => "Шлем бездны",
            Self::MagnetGloves => "Магнитные перчатки",
            Self::StarlightMantle => "Звёздная мантия",
            Self::ArcaneOrb => "Сфера арканы",
            Self::FrostAmulet => "Ледяной амулет",
            Self::ThunderBelt => "Грозовой пояс",
            Self::AstralCrown => "Астральная корона",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::WarDrum => "+8% мощи; дробовик и бумеранг получают резонанс",
            Self::AegisCoil => "+1 броня и +10 максимального HP; орбиты и аура усиливают защиту",
            Self::PhaseBoots => "+22 скорости; ножи и бумеранг ускоряют темп",
            Self::PrismLens => "+10% площади и +4% крит. шанса; точное оружие получает крит-бонус",
            Self::ChronoSpindle => {
                "-6% перезарядки; молния с удачей получает дополнительный импульс"
            }
            Self::GreedEngine => "+14% жадности и +6% удачи; магнит усиливает добычу",
            Self::CrystalCore => "+10% площади и +5% крит. шанса; орбиты и аура шире",
            Self::StormHarness => "-7% перезарядки и +12 скорости; молния и пистолет быстрее",
            Self::TemporalOrb => "-5% перезарядки и +8% площади; усиливает бумеранг",
            Self::BastionPlate => "+1,2 брони и +14 максимального HP; усиливает ауру",
            Self::VoidRing => "+12% площади и +6% мощи; усиливает мины",
            Self::ThunderGauntlet => "+8% крит. шанса и -4% перезарядки; усиливает молнию",
            Self::FrostMantle => "+1,0 брони и +0,4 HP/с; усиливает орбиты",
            Self::ObsidianGreaves => "+18 скорости и +8% мощи; усиливает дробовик",
            Self::AetherCrown => "+10% площади и -4% перезарядки",
            Self::CrimsonCloak => "+10% мощи и +0,4 HP/с",
            Self::RunicShield => "+1,5 брони и +12 макс. HP",
            Self::GaleGreaves => "+20 скорости и +5% крита",
            Self::StarlightPendant => "+12% удачи и +15% магнита",
            Self::VenomBracers => "+8% крита и +6% мощи",
            Self::AstralAstrolabe => "-5% перезарядки и +10% удачи",
            Self::IronPauldrons => "+1,8 брони и +16 макс. HP",
            Self::SunfireBelt => "+12% мощи и +8% площади",
            Self::ShadowHood => "+16 скорости и +6% крита",
            Self::ArcaneCodex => "-6% перезарядки и +10% площади",
            Self::TitanGauntlets => "+10% мощи и +1,0 броня",
            Self::DawnBlade => "+10% мощи и +5% крита",
            Self::GlacierHelm => "+1,8 брони и +0,4 HP/с",
            Self::TempestBoots => "+22 скорости и -4% перезарядки",
            Self::VoidAmulet => "+14% площади и +8% удачи",
            Self::GoldenCrown => "+18% жадности и +10% удачи",
            Self::EmeraldCloak => "+0,7 HP/с и +20% магнита",
            Self::SolarPauldrons => "+12% мощи и +12% жадности",
            Self::AbyssalHelm => "+14% площади и +7% крита",
            Self::MagnetGloves => "+30% магнита и +10% жадности",
            Self::StarlightMantle => "+12% удачи и +8% крита",
            Self::ArcaneOrb => "-6% перезарядки и +0,5 HP/с",
            Self::FrostAmulet => "+14% площади и +1,2 брони",
            Self::ThunderBelt => "-6% перезарядки и +10% мощи",
            Self::AstralCrown => "+22 макс. HP и -5% перезарядки",
        }
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|item| *item == self).unwrap_or(0)
    }
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::WarDrum => stats.might += 0.08,
            Self::AegisCoil => {
                stats.armor += 1.0;
                stats.max_hp += 10.0;
            }
            Self::PhaseBoots => stats.move_speed += 22.0,
            Self::PrismLens => {
                stats.area += 0.10;
                stats.crit_chance += 0.04;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06).max(0.45),
            Self::GreedEngine => {
                stats.greed += 0.14;
                stats.luck += 0.06;
            }
            Self::CrystalCore => {
                stats.area += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormHarness => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.move_speed += 12.0;
            }
            Self::TemporalOrb => {
                stats.cooldown = (stats.cooldown - 0.05).max(0.42);
                stats.area += 0.08;
            }
            Self::BastionPlate => {
                stats.armor += 1.2;
                stats.max_hp += 14.0;
            }
            Self::VoidRing => {
                stats.area += 0.12;
                stats.might += 0.06;
            }
            Self::ThunderGauntlet => {
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
            }
            Self::FrostMantle => {
                stats.armor += 1.0;
                stats.regen += 0.4;
            }
            Self::ObsidianGreaves => {
                stats.move_speed += 18.0;
                stats.might += 0.08;
            }
            Self::AetherCrown => {
                let m = 1.0_f32;
                stats.area += 0.10 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCloak => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.regen += 0.4 * m;
            }
            Self::RunicShield => {
                let m = 1.0_f32;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::GaleGreaves => {
                let m = 1.0_f32;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StarlightPendant => {
                let m = 1.0_f32;
                stats.luck += 0.12 * m;
                stats.magnet += 0.15 * m;
            }
            Self::VenomBracers => {
                let m = 1.0_f32;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.06 * m;
            }
            Self::AstralAstrolabe => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.luck += 0.10 * m;
            }
            Self::IronPauldrons => {
                let m = 1.0_f32;
                stats.armor += 1.8 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::SunfireBelt => {
                let m = 1.0_f32;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::ShadowHood => {
                let m = 1.0_f32;
                stats.move_speed += 16.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ArcaneCodex => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::TitanGauntlets => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.armor += 1.0 * m;
            }
            Self::DawnBlade => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::GlacierHelm => {
                let m = 1.0_f32;
                stats.armor += 1.8 * m;
                stats.regen += 0.4 * m;
            }
            Self::TempestBoots => {
                let m = 1.0_f32;
                stats.move_speed += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidAmulet => {
                let m = 1.0_f32;
                stats.area += 0.14 * m;
                stats.luck += 0.08 * m;
            }
            Self::GoldenCrown => {
                let m = 1.0_f32;
                stats.greed += 0.18 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmeraldCloak => {
                let m = 1.0_f32;
                stats.regen += 0.7 * m;
                stats.magnet += 0.20 * m;
            }
            Self::SolarPauldrons => {
                let m = 1.0_f32;
                stats.might += 0.12 * m;
                stats.greed += 0.12 * m;
            }
            Self::AbyssalHelm => {
                let m = 1.0_f32;
                stats.area += 0.14 * m;
                stats.crit_chance = (stats.crit_chance + 0.07 * m).min(0.75);
            }
            Self::MagnetGloves => {
                let m = 1.0_f32;
                stats.magnet += 0.30 * m;
                stats.greed += 0.10 * m;
            }
            Self::StarlightMantle => {
                let m = 1.0_f32;
                stats.luck += 0.12 * m;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
            }
            Self::ArcaneOrb => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.regen += 0.5 * m;
            }
            Self::FrostAmulet => {
                let m = 1.0_f32;
                stats.area += 0.14 * m;
                stats.armor += 1.2 * m;
            }
            Self::ThunderBelt => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.might += 0.10 * m;
            }
            Self::AstralCrown => {
                let m = 1.0_f32;
                stats.max_hp += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
            }
        }
    }
    pub fn apply_quality(self, rarity: ItemRarity, stats: &mut Stats) {
        let extra = rarity.multiplier() - 1.0;
        match self {
            Self::WarDrum => stats.might += 0.08 * extra,
            Self::AegisCoil => {
                stats.armor += extra;
                stats.max_hp += 10.0 * extra;
            }
            Self::PhaseBoots => stats.move_speed += 22.0 * extra,
            Self::PrismLens => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.04 * extra;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06 * extra).max(0.40),
            Self::GreedEngine => {
                stats.greed += 0.14 * extra;
                stats.luck += 0.06 * extra;
            }
            Self::CrystalCore => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.05 * extra;
            }
            Self::StormHarness => {
                stats.cooldown = (stats.cooldown - 0.07 * extra).max(0.40);
                stats.move_speed += 12.0 * extra;
            }
            Self::TemporalOrb => {
                stats.cooldown = (stats.cooldown - 0.05 * extra).max(0.40);
                stats.area += 0.08 * extra;
            }
            Self::BastionPlate => {
                stats.armor += 1.2 * extra;
                stats.max_hp += 14.0 * extra;
            }
            Self::VoidRing => {
                stats.area += 0.12 * extra;
                stats.might += 0.06 * extra;
            }
            Self::ThunderGauntlet => {
                stats.crit_chance = (stats.crit_chance + 0.08 * extra).min(0.75);
                stats.cooldown = (stats.cooldown - 0.04 * extra).max(0.40);
            }
            Self::FrostMantle => {
                stats.armor += 1.0 * extra;
                stats.regen += 0.4 * extra;
            }
            Self::ObsidianGreaves => {
                stats.move_speed += 18.0 * extra;
                stats.might += 0.08 * extra;
            }
            Self::AetherCrown => {
                let m = extra;
                stats.area += 0.10 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCloak => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.regen += 0.4 * m;
            }
            Self::RunicShield => {
                let m = extra;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::GaleGreaves => {
                let m = extra;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StarlightPendant => {
                let m = extra;
                stats.luck += 0.12 * m;
                stats.magnet += 0.15 * m;
            }
            Self::VenomBracers => {
                let m = extra;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.06 * m;
            }
            Self::AstralAstrolabe => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.luck += 0.10 * m;
            }
            Self::IronPauldrons => {
                let m = extra;
                stats.armor += 1.8 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::SunfireBelt => {
                let m = extra;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::ShadowHood => {
                let m = extra;
                stats.move_speed += 16.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ArcaneCodex => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::TitanGauntlets => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.armor += 1.0 * m;
            }
            Self::DawnBlade => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::GlacierHelm => {
                let m = extra;
                stats.armor += 1.8 * m;
                stats.regen += 0.4 * m;
            }
            Self::TempestBoots => {
                let m = extra;
                stats.move_speed += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidAmulet => {
                let m = extra;
                stats.area += 0.14 * m;
                stats.luck += 0.08 * m;
            }
            Self::GoldenCrown => {
                let m = extra;
                stats.greed += 0.18 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmeraldCloak => {
                let m = extra;
                stats.regen += 0.7 * m;
                stats.magnet += 0.20 * m;
            }
            Self::SolarPauldrons => {
                let m = extra;
                stats.might += 0.12 * m;
                stats.greed += 0.12 * m;
            }
            Self::AbyssalHelm => {
                let m = extra;
                stats.area += 0.14 * m;
                stats.crit_chance = (stats.crit_chance + 0.07 * m).min(0.75);
            }
            Self::MagnetGloves => {
                let m = extra;
                stats.magnet += 0.30 * m;
                stats.greed += 0.10 * m;
            }
            Self::StarlightMantle => {
                let m = extra;
                stats.luck += 0.12 * m;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
            }
            Self::ArcaneOrb => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.regen += 0.5 * m;
            }
            Self::FrostAmulet => {
                let m = extra;
                stats.area += 0.14 * m;
                stats.armor += 1.2 * m;
            }
            Self::ThunderBelt => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.might += 0.10 * m;
            }
            Self::AstralCrown => {
                let m = extra;
                stats.max_hp += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
            }
        }
    }
}

/// Three independent starter-build presets. Stored outside campaign/run saves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearLoadoutPresets {
    presets: [GearLoadout; 3],
}

impl Default for GearLoadoutPresets {
    fn default() -> Self {
        Self {
            presets: std::array::from_fn(|_| GearLoadout::default()),
        }
    }
}

impl GearLoadoutPresets {
    pub const COUNT: usize = 3;

    pub fn get(&self, index: usize) -> Option<&GearLoadout> {
        self.presets.get(index)
    }

    pub fn save_preset(&mut self, index: usize, loadout: &GearLoadout) -> Result<(), String> {
        let Some(preset) = self.presets.get_mut(index) else {
            return Err("Неизвестный пресет экипировки".to_string());
        };
        *preset = *loadout;
        Ok(())
    }

    pub fn to_text(&self) -> String {
        let mut text = String::from("loadout_presets_version=1\n");
        for (index, preset) in self.presets.iter().enumerate() {
            for (slot, gear) in preset.slots.iter().enumerate() {
                if let Some(item) = gear {
                    text.push_str(&format!("preset_{index}_slot_{slot}={}\n", item.index()));
                }
            }
        }
        text
    }

    pub fn from_text(text: &str, discovered_mask: u64) -> Self {
        let mut presets = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some(rest) = key.trim().strip_prefix("preset_") else {
                continue;
            };
            let Some((preset_text, slot_text)) = rest.split_once("_slot_") else {
                continue;
            };
            let (Ok(preset_index), Ok(slot_index)) =
                (preset_text.parse::<usize>(), slot_text.parse::<usize>())
            else {
                continue;
            };
            let Some(item) = value
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(GearKind::from_index)
            else {
                continue;
            };
            if let Some(preset) = presets.presets.get_mut(preset_index) {
                let _ = preset.set(slot_index, Some(item), discovered_mask);
            }
        }
        presets
    }

    pub fn load(path: &std::path::Path, discovered_mask: u64) -> Self {
        std::fs::read_to_string(path)
            .map(|text| Self::from_text(&text, discovered_mask))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let temporary = path.with_extension("txt.tmp");
        std::fs::write(&temporary, self.to_text())?;
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        std::fs::rename(temporary, path)
    }
}

/// Two-slot starter equipment stored independently from the player's game saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GearLoadout {
    pub slots: [Option<GearKind>; GearKind::MAX_SLOTS],
}

impl GearLoadout {
    pub fn set(
        &mut self,
        slot: usize,
        gear: Option<GearKind>,
        discovered_mask: u64,
    ) -> Result<(), String> {
        if slot >= self.slots.len() {
            return Err("Неизвестный слот экипировки".to_string());
        }
        if let Some(item) = gear {
            if discovered_mask & (1_u64 << item.index()) == 0 {
                return Err("Сначала найди этот предмет в забеге".to_string());
            }
            if self
                .slots
                .iter()
                .enumerate()
                .any(|(index, equipped)| index != slot && *equipped == Some(item))
            {
                return Err("Этот предмет уже надет в другом слоте".to_string());
            }
        }
        self.slots[slot] = gear;
        Ok(())
    }

    pub fn to_text(self) -> String {
        let mut text = String::from("loadout_version=1\n");
        for (slot, gear) in self.slots.iter().enumerate() {
            if let Some(item) = gear {
                text.push_str(&format!("slot_{slot}={}\n", item.index()));
            }
        }
        text
    }

    pub fn from_text(text: &str, discovered_mask: u64) -> Self {
        let mut loadout = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some(slot) = key
                .trim()
                .strip_prefix("slot_")
                .and_then(|suffix| suffix.parse::<usize>().ok())
            else {
                continue;
            };
            let gear = value
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(GearKind::from_index);
            if let Some(item) = gear {
                let _ = loadout.set(slot, Some(item), discovered_mask);
            }
        }
        loadout
    }

    pub fn load(path: &std::path::Path, discovered_mask: u64) -> Self {
        std::fs::read_to_string(path)
            .map(|text| Self::from_text(&text, discovered_mask))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let temporary = path.with_extension("txt.tmp");
        std::fs::write(&temporary, self.to_text())?;
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        std::fs::rename(temporary, path)
    }
}

pub fn apply_gear_set(gear: &[GearKind], stats: &mut Stats) -> Option<&'static str> {
    if gear.len() < 2 {
        return None;
    }
    let has = |kind| gear.contains(&kind);
    if has(GearKind::WarDrum) && has(GearKind::PrismLens) {
        stats.might += 0.08;
        stats.crit_chance += 0.06;
        Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::AegisCoil) && has(GearKind::PhaseBoots) {
        stats.armor += 1.0;
        stats.move_speed += 16.0;
        stats.max_hp += 12.0;
        Some("НЕПРОБИВАЕМЫЙ КОМПЛЕКТ")
    } else if has(GearKind::ChronoSpindle) && has(GearKind::GreedEngine) {
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        stats.greed += 0.12;
        Some("ХРОНО-ЭКОНОМИЧЕСКИЙ КОМПЛЕКТ")
    } else if has(GearKind::CrystalCore) && has(GearKind::StormHarness) {
        stats.might += 0.10;
        stats.area += 0.08;
        stats.cooldown = (stats.cooldown - 0.04).max(0.40);
        Some("БУРЕКРИСТАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::TemporalOrb) && has(GearKind::BastionPlate) {
        stats.might += 0.10;
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ХРОНОБАСТИОНА")
    } else if has(GearKind::VoidRing) && has(GearKind::ThunderGauntlet) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        stats.area += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОЙ ПУСТОТЫ")
    } else if has(GearKind::FrostMantle) && has(GearKind::ObsidianGreaves) {
        stats.armor += 1.5;
        stats.max_hp += 18.0;
        stats.move_speed += 14.0;
        Some("КОМПЛЕКТ ОБСИДИАНОВОГО ЛЬДА")
    } else if has(GearKind::AetherCrown) && has(GearKind::CrimsonCloak) {
        stats.might += 0.10;
        stats.area += 0.10;
        Some("КОМПЛЕКТ БАГРОВОГО ЭФИРА")
    } else if has(GearKind::RunicShield) && has(GearKind::GaleGreaves) {
        stats.armor += 1.5;
        stats.move_speed += 16.0;
        Some("КОМПЛЕКТ РУНИЧЕСКОГО ВИХРЯ")
    } else if has(GearKind::StarlightPendant) && has(GearKind::VenomBracers) {
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        stats.luck += 0.12;
        Some("КОМПЛЕКТ ЗВЁЗДНОГО ЯДА")
    } else if has(GearKind::AstralAstrolabe) && has(GearKind::IronPauldrons) {
        stats.armor += 1.5;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ ЖЕЛЕЗНОЙ ЗВЕЗДЫ")
    } else if has(GearKind::SunfireBelt) && has(GearKind::ShadowHood) {
        stats.might += 0.12;
        stats.move_speed += 14.0;
        Some("КОМПЛЕКТ ТЕНИ И ПЛАМЕНИ")
    } else if has(GearKind::ArcaneCodex) && has(GearKind::TitanGauntlets) {
        stats.might += 0.10;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ ТИТАНОВОЙ АРКАНЫ")
    } else if has(GearKind::DawnBlade) && has(GearKind::RunicShield) {
        stats.might += 0.10;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ СУМЕРЕЧНОГО РАССВЕТА")
    } else if has(GearKind::SunfireBelt) && has(GearKind::GlacierHelm) {
        stats.might += 0.12;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛЬДА И МАГМЫ")
    } else if has(GearKind::TempestBoots) && has(GearKind::VoidAmulet) {
        stats.move_speed += 18.0;
        stats.area += 0.12;
        Some("КОМПЛЕКТ БУРИ И ПУСТОТЫ")
    } else if has(GearKind::GoldenCrown) && has(GearKind::VenomBracers) {
        stats.greed += 0.20;
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        Some("КОМПЛЕКТ КРОВАВОГО ЗОЛОТА")
    } else if has(GearKind::EmeraldCloak) && has(GearKind::ArcaneCodex) {
        stats.regen += 0.6;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ САПФИРОВОГО ЛИСТА")
    } else if has(GearKind::IronPauldrons) && has(GearKind::ShadowHood) {
        stats.armor += 1.5;
        stats.move_speed += 18.0;
        Some("КОМПЛЕКТ СТАЛЬНОГО ВЕТРА")
    } else if has(GearKind::AstralAstrolabe) && has(GearKind::SolarPauldrons) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.might += 0.10;
        Some("КОМПЛЕКТ СОЛНЕЧНОГО ВРЕМЕНИ")
    } else if has(GearKind::AbyssalHelm) && has(GearKind::GlacierHelm) {
        stats.area += 0.14;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ РУН БЕЗДНЫ")
    } else if has(GearKind::TempestBoots) && has(GearKind::DawnBlade) {
        stats.move_speed += 16.0;
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        Some("КОМПЛЕКТ ИСКРОВОГО ЯДА")
    } else if has(GearKind::MagnetGloves) && has(GearKind::StarlightMantle) {
        stats.magnet += 0.25;
        stats.luck += 0.12;
        Some("КОМПЛЕКТ ЗВЁЗДНОГО ПРИТЯЖЕНИЯ")
    } else if has(GearKind::IronPauldrons) && has(GearKind::CrimsonCloak) {
        stats.max_hp += 25.0;
        stats.regen += 0.7;
        Some("КОМПЛЕКТ БЕССМЕРТНОГО ТИТАНА")
    } else if has(GearKind::GaleGreaves) && has(GearKind::ArcaneOrb) {
        stats.move_speed += 16.0;
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        Some("КОМПЛЕКТ ТЕНЕВОЙ АРКАНЫ")
    } else if has(GearKind::TitanGauntlets) && has(GearKind::FrostAmulet) {
        stats.might += 0.12;
        stats.area += 0.12;
        Some("КОМПЛЕКТ ЛЕДЯНОГО ОБСИДИАНА")
    } else if has(GearKind::ThunderBelt) && has(GearKind::VoidAmulet) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОГО ЭФИРА")
    } else if has(GearKind::SolarPauldrons) && has(GearKind::AstralCrown) {
        stats.greed += 0.18;
        stats.max_hp += 20.0;
        Some("КОМПЛЕКТ АСТРАЛЬНОГО СОЛНЦА")
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearSetPreview {
    pub name: &'static str,
    pub effects: String,
}

/// Returns the exact two-piece bonus for the currently equipped pair.
/// This is a read-only preview: it never changes the run or any save file.
pub fn gear_set_preview(gear: &[GearKind]) -> Option<GearSetPreview> {
    let mut preview = Stats::default();
    let name = apply_gear_set(gear, &mut preview)?;
    let base = Stats::default();
    let mut effects = Vec::new();
    let percent = |value: f32| format!("{:+.0}%", value * 100.0);
    if (preview.might - base.might).abs() > f32::EPSILON {
        effects.push(format!("{} мощи", percent(preview.might - base.might)));
    }
    if (preview.crit_chance - base.crit_chance).abs() > f32::EPSILON {
        effects.push(format!(
            "{} крит. шанса",
            percent(preview.crit_chance - base.crit_chance)
        ));
    }
    if (preview.armor - base.armor).abs() > f32::EPSILON {
        effects.push(format!("{:+.1} брони", preview.armor - base.armor));
    }
    if (preview.max_hp - base.max_hp).abs() > f32::EPSILON {
        effects.push(format!("{:+.0} макс. HP", preview.max_hp - base.max_hp));
    }
    if (preview.move_speed - base.move_speed).abs() > f32::EPSILON {
        effects.push(format!(
            "{:+.0} скорости",
            preview.move_speed - base.move_speed
        ));
    }
    if (preview.cooldown - base.cooldown).abs() > f32::EPSILON {
        effects.push(format!(
            "{} перезарядки",
            percent(base.cooldown - preview.cooldown)
        ));
    }
    if (preview.greed - base.greed).abs() > f32::EPSILON {
        effects.push(format!("{} золота", percent(preview.greed - base.greed)));
    }
    if (preview.area - base.area).abs() > f32::EPSILON {
        effects.push(format!("{} площади", percent(preview.area - base.area)));
    }
    if (preview.regen - base.regen).abs() > f32::EPSILON {
        effects.push(format!("{:+.1} HP/с", preview.regen - base.regen));
    }
    if (preview.magnet - base.magnet).abs() > f32::EPSILON {
        effects.push(format!("{} магнита", percent(preview.magnet - base.magnet)));
    }
    if (preview.luck - base.luck).abs() > f32::EPSILON {
        effects.push(format!("{} удачи", percent(preview.luck - base.luck)));
    }
    Some(GearSetPreview {
        name,
        effects: effects.join(" · "),
    })
}


/// Side-by-side start-of-run stats with and without the selected starter gear.
/// Mirrors Game::recompute_stats for the initial hero, meta upgrades and starting
/// weapon; future passives, relics, boss rewards and in-run upgrades are excluded.
#[derive(Debug, Clone)]
pub struct LoadoutStatPreview {
    pub base: Stats,
    pub equipped: Stats,
    pub set_name: Option<&'static str>,
}

pub fn loadout_stat_preview(
    character: CharacterKind,
    meta: &MetaProgress,
    loadout: &GearLoadout,
) -> LoadoutStatPreview {
    let mut base = Stats::default();
    meta.apply(&mut base);
    character.apply(&mut base);
    crate::hero_traits::HeroTrait::for_character(character).apply(&mut base);

    let mut equipped = base.clone();
    let items: Vec<GearKind> = loadout.slots.iter().flatten().copied().collect();
    for item in &items {
        item.apply(&mut equipped);
    }
    let set_name = apply_gear_set(&items, &mut equipped);
    apply_gear_affinities(
        &items,
        &[character.starting_weapon()],
        &[],
        &mut equipped,
    );

    LoadoutStatPreview {
        base,
        equipped,
        set_name,
    }
}

/// Returns a reason when a gear item activates a real affinity for the hero's
/// starting weapon. This is a read-only recommendation; it does not alter balance.
pub fn gear_recommendation(weapon: WeaponKind, item: GearKind) -> Option<&'static str> {
    match (weapon, item) {
        (WeaponKind::Pistol, GearKind::PrismLens) => Some("Пистолет: +5% крит. шанса"),
        (WeaponKind::Pistol, GearKind::StormHarness) => Some("Пистолет: +10 скорости"),
        (WeaponKind::Shotgun, GearKind::WarDrum) => Some("Дробовик: +5% мощи"),
        (WeaponKind::Shotgun, GearKind::ObsidianGreaves) => Some("Дробовик: +6% мощи"),
        (WeaponKind::Orbit, GearKind::AegisCoil) => Some("Орбиты: +1 броня"),
        (WeaponKind::Orbit, GearKind::CrystalCore) => Some("Орбиты: +8% площади"),
        (WeaponKind::Orbit, GearKind::FrostMantle) => Some("Орбиты: +0,8 брони"),
        (WeaponKind::Lightning, GearKind::PrismLens) => Some("Молния: +5% крит. шанса"),
        (WeaponKind::Lightning, GearKind::ChronoSpindle) => {
            Some("Молния + пассивка «Удача»: +10% удачи")
        }
        (WeaponKind::Lightning, GearKind::StormHarness) => Some("Молния: +10 скорости"),
        (WeaponKind::Lightning, GearKind::ThunderGauntlet) => Some("Молния: +5% крит. шанса"),
        (WeaponKind::Aura, GearKind::AegisCoil) => Some("Аура: +1 броня"),
        (WeaponKind::Aura, GearKind::CrystalCore) => Some("Аура: +8% площади"),
        (WeaponKind::Aura, GearKind::BastionPlate) => Some("Аура + пассивка «Броня»: +1 броня"),
        (WeaponKind::Mine, GearKind::VoidRing) => Some("Мины: +8% площади"),
        (WeaponKind::Boomerang, GearKind::WarDrum) => Some("Бумеранг: +5% мощи"),
        (WeaponKind::Boomerang, GearKind::PhaseBoots) => Some("Бумеранг: -4% перезарядки"),
        (WeaponKind::Boomerang, GearKind::TemporalOrb) => {
            Some("Бумеранг + пассивка «Перезарядка»: -5% перезарядки")
        }
        _ => None,
    }
}

pub fn apply_gear_affinities(
    gear: &[GearKind],
    weapons: &[WeaponKind],
    passives: &[PassiveKind],
    stats: &mut Stats,
) {
    for item in gear {
        match item {
            GearKind::WarDrum
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Shotgun | WeaponKind::Boomerang)) =>
            {
                stats.might += 0.05
            }
            GearKind::AegisCoil
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.armor += 1.0
            }
            GearKind::PhaseBoots
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Knife | WeaponKind::Boomerang)) =>
            {
                stats.cooldown = (stats.cooldown - 0.04).max(0.42)
            }
            GearKind::PrismLens
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.crit_chance += 0.05
            }
            GearKind::ChronoSpindle
                if weapons.contains(&WeaponKind::Lightning)
                    && passives.contains(&PassiveKind::Luck) =>
            {
                stats.luck += 0.10
            }
            GearKind::GreedEngine if passives.contains(&PassiveKind::Magnet) => stats.greed += 0.10,
            GearKind::CrystalCore
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.area += 0.08
            }
            GearKind::StormHarness
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.move_speed += 10.0
            }
            GearKind::TemporalOrb
                if weapons.contains(&WeaponKind::Boomerang)
                    && passives.contains(&PassiveKind::Cooldown) =>
            {
                stats.cooldown = (stats.cooldown - 0.05).max(0.40)
            }
            GearKind::BastionPlate
                if weapons.contains(&WeaponKind::Aura)
                    && passives.contains(&PassiveKind::Armor) =>
            {
                stats.armor += 1.0
            }
            GearKind::VoidRing if weapons.contains(&WeaponKind::Mine) => stats.area += 0.08,
            GearKind::ThunderGauntlet if weapons.contains(&WeaponKind::Lightning) => {
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75)
            }
            GearKind::FrostMantle if weapons.contains(&WeaponKind::Orbit) => stats.armor += 0.8,
            GearKind::ObsidianGreaves if weapons.contains(&WeaponKind::Shotgun) => {
                stats.might += 0.06
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gear_catalog_is_unique_and_slot_limited() {
        for (index, item) in GearKind::ALL.iter().enumerate() {
            assert!(!GearKind::ALL[index + 1..].contains(item));
        }
        assert_eq!(GearKind::ALL.len(), 40);
        assert_eq!(GearKind::MAX_SLOTS, 2);
    }
    #[test]
    fn starter_loadout_is_validated_and_serialized_separately() {
        let mut loadout = GearLoadout::default();
        assert!(loadout.set(0, Some(GearKind::WarDrum), 0).is_err());
        let discovered =
            (1_u64 << GearKind::WarDrum.index()) | (1_u64 << GearKind::PrismLens.index());
        loadout.set(0, Some(GearKind::WarDrum), discovered).unwrap();
        loadout
            .set(1, Some(GearKind::PrismLens), discovered)
            .unwrap();
        assert!(loadout.set(1, Some(GearKind::WarDrum), discovered).is_err());
        let restored = GearLoadout::from_text(&loadout.to_text(), discovered);
        assert_eq!(restored, loadout);
        assert_eq!(
            GearLoadout::from_text(&loadout.to_text(), 0),
            GearLoadout::default()
        );
    }

    #[test]
    fn starter_loadout_sidecar_roundtrips_without_touching_game_saves() {
        let directory =
            std::env::temp_dir().join(format!("arena-loadout-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("loadout.txt");
        let discovered =
            (1_u64 << GearKind::WarDrum.index()) | (1_u64 << GearKind::PrismLens.index());
        let mut loadout = GearLoadout::default();
        loadout.set(0, Some(GearKind::WarDrum), discovered).unwrap();
        loadout.save(&path).unwrap();
        assert_eq!(GearLoadout::load(&path, discovered), loadout);
        assert!(!directory.join("save.txt").exists());
        assert!(!directory.join("run.txt").exists());
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn loadout_preview_includes_character_trait_meta_and_weapon_affinity() {
        let mut meta = MetaProgress::default();
        meta.levels[crate::meta::MetaUpgrade::MaxHp.index()] = 2;
        let loadout = GearLoadout {
            slots: [Some(GearKind::PrismLens), None],
        };

        let preview = loadout_stat_preview(CharacterKind::Ranger, &meta, &loadout);

        assert!((preview.base.max_hp - 120.0).abs() < 0.001);
        assert!((preview.base.crit_chance - 0.06).abs() < 0.001);
        assert!((preview.equipped.crit_chance - 0.15).abs() < 0.001);
        assert!((preview.equipped.area - 1.10).abs() < 0.001);
        assert_eq!(preview.set_name, None);
    }

    #[test]
    fn loadout_preview_includes_exact_pair_set_bonus_without_mutating_base() {
        let loadout = GearLoadout {
            slots: [Some(GearKind::WarDrum), Some(GearKind::PrismLens)],
        };

        let preview = loadout_stat_preview(
            CharacterKind::Ranger,
            &MetaProgress::default(),
            &loadout,
        );

        assert_eq!(preview.set_name, Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ"));
        assert!((preview.base.might - 1.0).abs() < 0.001);
        assert!((preview.equipped.might - 1.16).abs() < 0.001);
        assert!((preview.base.crit_chance - 0.06).abs() < 0.001);
        assert!((preview.equipped.crit_chance - 0.21).abs() < 0.001);
    }

    #[test]
    fn empty_loadout_preview_matches_hero_start_stats() {
        for character in CharacterKind::ALL {
            let preview = loadout_stat_preview(
                character,
                &MetaProgress::default(),
                &GearLoadout::default(),
            );
            assert!((preview.base.max_hp - preview.equipped.max_hp).abs() < 0.001);
            assert!((preview.base.armor - preview.equipped.armor).abs() < 0.001);
            assert!((preview.base.might - preview.equipped.might).abs() < 0.001);
            assert_eq!(preview.set_name, None);
        }
    }

    #[test]
    fn every_hero_starting_weapon_has_a_real_gear_recommendation() {
        let cases = [
            (WeaponKind::Pistol, GearKind::PrismLens),
            (WeaponKind::Shotgun, GearKind::WarDrum),
            (WeaponKind::Orbit, GearKind::AegisCoil),
            (WeaponKind::Lightning, GearKind::ThunderGauntlet),
            (WeaponKind::Aura, GearKind::CrystalCore),
            (WeaponKind::Mine, GearKind::VoidRing),
            (WeaponKind::Boomerang, GearKind::PhaseBoots),
        ];
        for (weapon, item) in cases {
            assert!(
                gear_recommendation(weapon, item).is_some(),
                "missing recommendation for {weapon:?} and {item:?}"
            );
        }
        assert_eq!(
            gear_recommendation(WeaponKind::Pistol, GearKind::WarDrum),
            None
        );
    }

    #[test]
    fn gear_affinity_requires_the_matching_build_piece() {
        let mut plain = Stats::default();
        apply_gear_affinities(&[GearKind::WarDrum], &[WeaponKind::Pistol], &[], &mut plain);
        assert_eq!(plain.might, 1.0);
        let mut matched = Stats::default();
        apply_gear_affinities(
            &[GearKind::WarDrum],
            &[WeaponKind::Shotgun],
            &[],
            &mut matched,
        );
        assert!(matched.might > 1.0);
    }
    #[test]
    fn rarity_rolls_and_quality_scale_item_effects() {
        assert_eq!(ItemRarity::roll(1.0, 0.0), ItemRarity::Legendary);
        assert_eq!(ItemRarity::roll(1.0, 0.99), ItemRarity::Common);
        let mut common = Stats::default();
        GearKind::WarDrum.apply(&mut common);
        GearKind::WarDrum.apply_quality(ItemRarity::Common, &mut common);
        let mut legendary = Stats::default();
        GearKind::WarDrum.apply(&mut legendary);
        GearKind::WarDrum.apply_quality(ItemRarity::Legendary, &mut legendary);
        assert!(legendary.might > common.might);
    }

    #[test]
    fn loadout_presets_roundtrip_and_filter_locked_items() {
        let discovered =
            (1_u64 << GearKind::WarDrum.index()) | (1_u64 << GearKind::PrismLens.index());
        let mut first = GearLoadout::default();
        first.set(0, Some(GearKind::WarDrum), discovered).unwrap();
        first.set(1, Some(GearKind::PrismLens), discovered).unwrap();
        let mut presets = GearLoadoutPresets::default();
        presets.save_preset(0, &first).unwrap();
        assert!(presets
            .save_preset(GearLoadoutPresets::COUNT, &first)
            .is_err());
        let restored = GearLoadoutPresets::from_text(&presets.to_text(), discovered);
        assert_eq!(restored.get(0), Some(&first));
        assert_eq!(restored.get(1), Some(&GearLoadout::default()));
        let locked = GearLoadoutPresets::from_text(&presets.to_text(), 0);
        assert_eq!(locked.get(0), Some(&GearLoadout::default()));
    }

    #[test]
    fn gear_set_preview_reports_the_exact_active_bonus_without_mutating_input() {
        assert!(gear_set_preview(&[GearKind::WarDrum]).is_none());
        assert!(gear_set_preview(&[]).is_none());
        let preview = gear_set_preview(&[GearKind::WarDrum, GearKind::PrismLens]).unwrap();
        assert_eq!(preview.name, "АРСЕНАЛЬНЫЙ КОМПЛЕКТ");
        assert!(preview.effects.contains("+8% мощи"));
        assert!(preview.effects.contains("+6% крит. шанса"));
        let reverse = gear_set_preview(&[GearKind::PrismLens, GearKind::WarDrum]).unwrap();
        assert_eq!(reverse, preview);
    }

    #[test]
    fn matching_two_piece_gear_set_grants_a_distinct_bonus() {
        let mut stats = Stats::default();
        assert!(apply_gear_set(&[GearKind::WarDrum], &mut stats).is_none());
        let name = apply_gear_set(&[GearKind::WarDrum, GearKind::PrismLens], &mut stats);
        assert_eq!(name, Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ"));
        assert!(stats.crit_chance > Stats::default().crit_chance);
    }
}
