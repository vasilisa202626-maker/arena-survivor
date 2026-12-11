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
    VanguardKit,
    StormKit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopOffer {
    pub item: ShopItem,
    pub price: u32,
}

impl ShopItem {
    pub const CATALOG: [ShopItem; 40] = [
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
        Self::VanguardKit,
        Self::StormKit,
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
            Self::VanguardKit => "Набор авангарда",
            Self::StormKit => "Набор бури",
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
            Self::VanguardKit => "+1,5 брони и +16 макс. HP",
            Self::StormKit => "+10% мощи и -5% перезарядки",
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
            Self::VanguardKit => 76,
            Self::StormKit => 78,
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
            ShopItem::VanguardKit => {
                game.shop_armor_bonus += 1.5;
                game.shop_max_hp_bonus += 16.0;
            }
            ShopItem::StormKit => {
                game.shop_might_bonus += 0.10;
                game.shop_cooldown_bonus += 0.05;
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
        assert_eq!(ShopItem::CATALOG.len(), 40);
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
