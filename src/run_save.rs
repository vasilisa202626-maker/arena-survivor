//! Versioned run checkpoint format. Checkpoints are written only at safe wave intermissions.
use std::fs;
use std::path::Path;

use crate::characters::CharacterKind;
use crate::contracts::{ContractKind, RunContract};
use crate::game::{Difficulty, Game, PassiveKind, Pickup, PickupKind, State, WeaponKind};
use crate::gear::GearKind;
use crate::math::Vec2;
use crate::meta::MetaProgress;
use crate::momentum::KillMomentum;
use crate::relics::RelicKind;
use crate::rng::Rng;
use crate::shop::{IntermissionShop, ShopItem, ShopOffer};

pub const RUN_SAVE_VERSION: u32 = 8;

#[derive(Debug, Clone, PartialEq)]
pub struct RunCheckpoint {
    pub version: u32,
    pub character: CharacterKind,
    pub difficulty: Difficulty,
    /// Internal deterministic RNG state, not the original seed.
    pub seed: u64,
    pub wave: u32,
    pub wave_timer: f32,
    pub elite_timer: f32,
    pub endless: bool,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub player_x: f32,
    pub player_y: f32,
    pub elapsed: f32,
    pub kills: u32,
    pub elite_kills: u32,
    pub boss_kills: u32,
    pub secret_room_progress: u32,
    pub secret_room_completed: bool,
    pub secret_room_active: bool,
    pub secret_boss_mask: u8,
    pub damage_dealt: f64,
    pub weapon_damage: [f64; 8],
    pub curse_stacks: u8,
    pub daily_day: Option<u32>,
    pub mutator: crate::game::RunMutator,
    pub damage_taken: f64,
    pub xp_collected: f64,
    pub rerolls: u32,
    pub earned_gold: u64,
    pub gold_collected: u64,
    pub gold_spent: u64,
    pub ability_cooldown: f32,
    pub weapons: Vec<(WeaponKind, u32, bool, bool)>,
    pub passives: Vec<(PassiveKind, u32)>,
    pub relics: Vec<RelicKind>,
    pub gear: Vec<(GearKind, u8)>,
    pub shop_might_bonus: f32,
    pub shop_magnet_bonus: f32,
    pub shop_max_hp_bonus: f32,
    pub shop_cooldown_bonus: f32,
    pub shop_crit_bonus: f32,
    pub shop_armor_bonus: f32,
    pub shop_greed_bonus: f32,
    pub shop_area_bonus: f32,
    pub shop_speed_bonus: f32,
    pub shop_regen_bonus: f32,
    pub shop_luck_bonus: f32,
    pub contract_kind: ContractKind,
    pub contract_progress: f32,
    pub contract_target: f32,
    pub contract_reward: u64,
    pub contract_completed: bool,
    pub momentum_streak: u32,
    pub momentum_best_streak: u32,
    pub momentum_grace: f32,
    pub momentum_overdrive: f32,
    pub momentum_tier: u8,
    pub pickups: Vec<(f32, f32, u8, f32)>,
    pub shop_offers: Vec<(usize, u32)>,
    pub shop_rerolls: u32,
}

impl RunCheckpoint {
    pub fn capture(game: &Game) -> Self {
        Self {
            version: RUN_SAVE_VERSION,
            character: game.character,
            difficulty: game.difficulty,
            seed: game.rng.state(),
            wave: game.wave,
            wave_timer: game.wave_timer,
            elite_timer: game.elite_timer,
            endless: game.endless,
            level: game.level,
            xp: game.xp,
            xp_next: game.xp_next,
            hp: game.player.hp,
            max_hp: game.player.max_hp,
            player_x: game.player.pos.x,
            player_y: game.player.pos.y,
            elapsed: game.elapsed,
            kills: game.kills,
            elite_kills: game.elite_kills,
            boss_kills: game.boss_kills,
            secret_room_progress: game.secret_room.progress,
            secret_room_completed: game.secret_room.completed,
            secret_room_active: game.secret_room.active,
            secret_boss_mask: game.secret_boss_mask,
            damage_dealt: game.damage_dealt,
            weapon_damage: game.weapon_damage,
            curse_stacks: game.curse_stacks,
            daily_day: game.daily_day,
            mutator: game.mutator,
            damage_taken: game.damage_taken,
            xp_collected: game.xp_collected,
            rerolls: game.rerolls,
            earned_gold: game.earned_gold,
            gold_collected: game.gold_collected,
            gold_spent: game.gold_spent,
            ability_cooldown: game.ability_cooldown,
            weapons: game
                .weapons
                .iter()
                .map(|w| (w.kind, w.level, w.evolved, w.evolved_alt))
                .collect(),
            passives: game.passives.iter().map(|p| (p.kind, p.level)).collect(),
            relics: game.relics.clone(),
            gear: game
                .gear
                .iter()
                .enumerate()
                .map(|(index, kind)| (*kind, *game.gear_quality.get(index).unwrap_or(&0)))
                .collect(),
            shop_might_bonus: game.shop_might_bonus,
            shop_magnet_bonus: game.shop_magnet_bonus,
            shop_max_hp_bonus: game.shop_max_hp_bonus,
            shop_cooldown_bonus: game.shop_cooldown_bonus,
            shop_crit_bonus: game.shop_crit_bonus,
            shop_armor_bonus: game.shop_armor_bonus,
            shop_greed_bonus: game.shop_greed_bonus,
            shop_area_bonus: game.shop_area_bonus,
            shop_speed_bonus: game.shop_speed_bonus,
            shop_regen_bonus: game.shop_regen_bonus,
            shop_luck_bonus: game.shop_luck_bonus,
            contract_kind: game.contract.kind,
            contract_progress: game.contract.progress,
            contract_target: game.contract.target,
            contract_reward: game.contract.reward,
            contract_completed: game.contract.completed,
            momentum_streak: game.momentum.streak,
            momentum_best_streak: game.momentum.best_streak,
            momentum_grace: game.momentum.grace,
            momentum_overdrive: game.momentum.overdrive,
            momentum_tier: game.momentum.tier,
            shop_offers: game
                .shop
                .as_ref()
                .map(|shop| {
                    shop.offers
                        .iter()
                        .map(|offer| {
                            (
                                ShopItem::CATALOG
                                    .iter()
                                    .position(|item| *item == offer.item)
                                    .unwrap_or(0),
                                offer.price,
                            )
                        })
                        .collect()
                })
                .unwrap_or_default(),
            shop_rerolls: game.shop.as_ref().map(|shop| shop.rerolls).unwrap_or(0),
            pickups: game
                .pickups
                .iter()
                .map(|pickup| {
                    let (kind, value) = match pickup.kind {
                        PickupKind::Gem { value } => (0, value),
                        PickupKind::Coin { gold } => (1, gold as f32),
                        PickupKind::Medkit { heal } => (2, heal),
                        PickupKind::Magnet => (3, 0.0),
                        PickupKind::Bomb => (4, 0.0),
                        PickupKind::Chest => (5, 0.0),
                    };
                    (pickup.pos.x, pickup.pos.y, kind, value)
                })
                .collect(),
        }
    }

    /// Restore a checkpoint at a safe wave intermission. Combat entities are intentionally
    /// absent because checkpoints are only captured after the boss encounter is cleared.
    pub fn restore(&self, meta: &MetaProgress) -> Game {
        let mut game = Game::new_with_difficulty(self.character, meta, self.difficulty, self.seed);
        game.enemies.clear();
        game.bullets.clear();
        game.enemy_bullets.clear();
        game.hazards.clear();
        game.mines.clear();
        game.pickups = self
            .pickups
            .iter()
            .map(|(x, y, kind, value)| Pickup {
                pos: Vec2::new(*x, *y),
                kind: match *kind {
                    0 => PickupKind::Gem { value: *value },
                    1 => PickupKind::Coin {
                        gold: (*value).max(0.0) as u32,
                    },
                    2 => PickupKind::Medkit { heal: *value },
                    3 => PickupKind::Magnet,
                    4 => PickupKind::Bomb,
                    _ => PickupKind::Chest,
                },
                collected: false,
            })
            .collect();
        game.weapons = self
            .weapons
            .iter()
            .map(|(kind, level, evolved, evolved_alt)| {
                let mut weapon = crate::game::Weapon::new(*kind);
                weapon.level = (*level).clamp(1, WeaponKind::MAX_LEVEL);
                weapon.evolved = *evolved;
                weapon.evolved_alt = *evolved_alt;
                weapon
            })
            .collect();
        game.passives = self
            .passives
            .iter()
            .map(|(kind, level)| crate::game::Passive {
                kind: *kind,
                level: (*level).clamp(1, PassiveKind::MAX_LEVEL),
            })
            .collect();
        game.relics = self
            .relics
            .iter()
            .copied()
            .take(RelicKind::MAX_SLOTS)
            .collect();
        game.gear = self
            .gear
            .iter()
            .take(GearKind::MAX_SLOTS)
            .map(|(kind, _)| *kind)
            .collect();
        game.gear_quality = self
            .gear
            .iter()
            .take(GearKind::MAX_SLOTS)
            .map(|(_, quality)| (*quality).min(3))
            .collect();
        game.shop_might_bonus = self.shop_might_bonus;
        game.shop_magnet_bonus = self.shop_magnet_bonus;
        game.shop_max_hp_bonus = self.shop_max_hp_bonus;
        game.shop_cooldown_bonus = self.shop_cooldown_bonus;
        game.shop_crit_bonus = self.shop_crit_bonus;
        game.shop_armor_bonus = self.shop_armor_bonus;
        game.shop_greed_bonus = self.shop_greed_bonus;
        game.shop_area_bonus = self.shop_area_bonus;
        game.shop_speed_bonus = self.shop_speed_bonus;
        game.shop_regen_bonus = self.shop_regen_bonus;
        game.shop_luck_bonus = self.shop_luck_bonus;
        game.recompute_stats(meta);
        game.wave = self.wave.max(1);
        game.wave_timer = self.wave_timer.max(1.0);
        game.elite_timer = self.elite_timer.max(0.0);
        game.endless = self.endless;
        game.level = self.level.max(1);
        game.xp = self.xp.max(0.0);
        game.xp_next = self.xp_next.max(1.0);
        game.elapsed = self.elapsed.max(0.0);
        game.kills = self.kills;
        game.elite_kills = self.elite_kills;
        game.boss_kills = self.boss_kills;
        game.secret_room =
            crate::secret_rooms::SecretRoom::for_biome(crate::biomes::for_wave(game.wave).kind);
        game.secret_room.progress = self.secret_room_progress.min(game.secret_room.target);
        game.secret_room.completed = self.secret_room_completed;
        game.secret_room.active = self.secret_room_active;
        game.secret_boss_mask = self.secret_boss_mask & 0b11;
        game.damage_dealt = self.damage_dealt;
        game.weapon_damage = self.weapon_damage;
        game.curse_stacks = self.curse_stacks;
        game.daily_day = self.daily_day;
        game.mutator = self.mutator;
        game.damage_taken = self.damage_taken;
        game.xp_collected = self.xp_collected;
        game.rerolls = self.rerolls;
        game.contract = RunContract {
            kind: self.contract_kind,
            progress: self.contract_progress,
            target: self.contract_target,
            reward: self.contract_reward,
            completed: self.contract_completed,
        };
        game.momentum = KillMomentum {
            streak: self.momentum_streak,
            best_streak: self.momentum_best_streak,
            grace: self.momentum_grace,
            overdrive: self.momentum_overdrive,
            tier: self.momentum_tier,
        };
        game.earned_gold = self.earned_gold;
        game.gold_collected = self.gold_collected;
        game.gold_spent = self.gold_spent;
        game.ability_cooldown = self
            .ability_cooldown
            .clamp(0.0, crate::game::ABILITY_COOLDOWN);
        game.player.pos.x = self.player_x;
        game.player.pos.y = self.player_y;
        game.player.hp = self.hp.clamp(1.0, game.player.max_hp);
        game.rng = Rng::new(self.seed);
        let offers = self
            .shop_offers
            .iter()
            .filter_map(|(index, price)| {
                ShopItem::CATALOG
                    .get(*index)
                    .copied()
                    .map(|item| ShopOffer {
                        item,
                        price: *price,
                    })
            })
            .collect();
        game.shop = Some(IntermissionShop {
            offers,
            rerolls: self.shop_rerolls,
            wave: game.wave,
        });
        game.state = State::Shop;
        game
    }

    pub fn to_text(&self) -> String {
        let mut out = format!(
            "run_version={}\ncharacter={}\ndifficulty={}\nseed={}\nwave={}\nwave_timer={}\nlevel={}\nxp={}\nxp_next={}\nhp={}\nmax_hp={}\nplayer_x={}\nplayer_y={}\nelapsed={}\nkills={}\nearned_gold={}\ngold_collected={}\nshop_might_bonus={}\nshop_magnet_bonus={}\nshop_max_hp_bonus={}\n",
            RUN_SAVE_VERSION, self.character.index(), self.difficulty.index(), self.seed, self.wave,
            self.wave_timer, self.level, self.xp, self.xp_next, self.hp, self.max_hp,
            self.player_x, self.player_y, self.elapsed, self.kills, self.earned_gold,
            self.gold_collected, self.shop_might_bonus, self.shop_magnet_bonus, self.shop_max_hp_bonus
        );
        if self.curse_stacks > 0 {
            out.push_str(&format!("curse_stacks={}\n", self.curse_stacks));
        }
        if let Some(day) = self.daily_day {
            out.push_str(&format!("daily_day={day}\n"));
        }
        if self.mutator != crate::game::RunMutator::Standard {
            out.push_str(&format!("mutator={}\n", self.mutator.index()));
        }
        for (index, dmg) in self.weapon_damage.iter().enumerate() {
            if *dmg > 0.0 {
                out.push_str(&format!("weapon_dmg_{index}={dmg}\n"));
            }
        }
        out.push_str(&format!("elite_kills={}\nboss_kills={}\nsecret_room_progress={}\nsecret_room_completed={}\nsecret_room_active={}\nsecret_boss_mask={}\ndamage_dealt={}\ndamage_taken={}\nxp_collected={}\nrerolls={}\ncontract_kind={}\ncontract_progress={}\ncontract_target={}\ncontract_reward={}\ncontract_completed={}\nmomentum_streak={}\nmomentum_best_streak={}\nmomentum_grace={}\nmomentum_overdrive={}\nmomentum_tier={}\n", self.elite_kills, self.boss_kills, self.secret_room_progress, u8::from(self.secret_room_completed), u8::from(self.secret_room_active), self.secret_boss_mask & 0b11, self.damage_dealt, self.damage_taken, self.xp_collected, self.rerolls, contract_index(self.contract_kind), self.contract_progress, self.contract_target, self.contract_reward, u8::from(self.contract_completed), self.momentum_streak, self.momentum_best_streak, self.momentum_grace, self.momentum_overdrive, self.momentum_tier));
        out.push_str(&format!(
            "elite_timer={}\nendless={}\ngold_spent={}\nability_cooldown={}\n",
            self.elite_timer,
            u8::from(self.endless),
            self.gold_spent,
            self.ability_cooldown
        ));
        for (kind, level, evolved, evolved_alt) in &self.weapons {
            out.push_str(&format!(
                "weapon={},{},{},{}\n",
                weapon_index(*kind),
                level,
                u8::from(*evolved),
                u8::from(*evolved_alt)
            ));
        }
        for (kind, level) in &self.passives {
            out.push_str(&format!("passive={},{}\n", passive_index(*kind), level));
        }
        if self.shop_cooldown_bonus > 0.0 {
            out.push_str(&format!(
                "shop_cooldown_bonus={}\n",
                self.shop_cooldown_bonus
            ));
        }
        if self.shop_crit_bonus > 0.0 {
            out.push_str(&format!("shop_crit_bonus={}\n", self.shop_crit_bonus));
        }
        if self.shop_armor_bonus > 0.0 {
            out.push_str(&format!("shop_armor_bonus={}\n", self.shop_armor_bonus));
        }
        if self.shop_greed_bonus > 0.0 {
            out.push_str(&format!("shop_greed_bonus={}\n", self.shop_greed_bonus));
        }
        if self.shop_area_bonus > 0.0 {
            out.push_str(&format!("shop_area_bonus={}\n", self.shop_area_bonus));
        }
        if self.shop_speed_bonus > 0.0 {
            out.push_str(&format!("shop_speed_bonus={}\n", self.shop_speed_bonus));
        }
        if self.shop_regen_bonus > 0.0 {
            out.push_str(&format!("shop_regen_bonus={}\n", self.shop_regen_bonus));
        }
        if self.shop_luck_bonus > 0.0 {
            out.push_str(&format!("shop_luck_bonus={}\n", self.shop_luck_bonus));
        }
        out.push_str(&format!("shop_rerolls={}\n", self.shop_rerolls));
        for (index, price) in &self.shop_offers {
            out.push_str(&format!("shop_offer={},{}\n", index, price));
        }
        for relic in &self.relics {
            out.push_str(&format!("relic={}\n", relic_index(*relic)));
        }
        for (item, quality) in &self.gear {
            out.push_str(&format!("gear={},{}\n", item.index(), quality));
        }
        for (x, y, kind, value) in &self.pickups {
            out.push_str(&format!("pickup={},{},{},{}\n", x, y, kind, value));
        }
        out
    }

    pub fn from_text(text: &str) -> Result<Self, String> {
        let mut fields = std::collections::BTreeMap::new();
        let mut weapons = Vec::new();
        let mut passives = Vec::new();
        let mut relic_indices: Vec<usize> = Vec::new();
        let mut gear_indices: Vec<(usize, u8)> = Vec::new();
        let mut pickups = Vec::new();
        let mut raw_shop_offers: Vec<(usize, u32)> = Vec::new();
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key {
                    "weapon" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() >= 3 {
                            let index: usize = parts[0].parse().map_err(|_| "Оружие: индекс")?;
                            let kind = *WeaponKind::ALL
                                .get(index)
                                .ok_or("Оружие: неизвестный тип")?;
                            let level = parts[1].parse().map_err(|_| "Оружие: уровень")?;
                            let evolved = parts[2].parse::<u8>().unwrap_or(0) != 0;
                            let evolved_alt = parts
                                .get(3)
                                .and_then(|part| part.parse::<u8>().ok())
                                .unwrap_or(0)
                                != 0;
                            weapons.push((kind, level, evolved, evolved_alt));
                        }
                    }
                    "passive" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() >= 2 {
                            let index: usize = parts[0].parse().map_err(|_| "Пассивка: индекс")?;
                            let kind = *PassiveKind::ALL
                                .get(index)
                                .ok_or("Пассивка: неизвестный тип")?;
                            let level = parts[1].parse().map_err(|_| "Пассивка: уровень")?;
                            passives.push((kind, level));
                        }
                    }
                    "relic" => {
                        let index: usize = value.parse().map_err(|_| "Реликвия: индекс")?;
                        relic_indices.push(index);
                    }
                    "gear" => {
                        let parts: Vec<_> = value.split(',').collect();
                        let index: usize = parts[0].parse().map_err(|_| "Экипировка: индекс")?;
                        let quality = parts
                            .get(1)
                            .and_then(|part| part.parse::<u8>().ok())
                            .unwrap_or(0)
                            .min(3);
                        gear_indices.push((index, quality));
                    }
                    "shop_offer" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() == 2 {
                            raw_shop_offers.push((
                                parts[0].parse().map_err(|_| "Магазин: индекс")?,
                                parts[1].parse().map_err(|_| "Магазин: цена")?,
                            ));
                        }
                    }
                    "pickup" => {
                        let parts: Vec<_> = value.split(',').collect();
                        if parts.len() == 4 {
                            pickups.push((
                                parts[0].parse().map_err(|_| "Пикап: X")?,
                                parts[1].parse().map_err(|_| "Пикап: Y")?,
                                parts[2].parse().map_err(|_| "Пикап: тип")?,
                                parts[3].parse().map_err(|_| "Пикап: значение")?,
                            ));
                        }
                    }
                    _ => {
                        fields.insert(key, value);
                    }
                }
            }
        }
        let number = |key: &'static str| -> Result<f32, String> {
            fields
                .get(key)
                .ok_or_else(|| format!("Нет поля {key}"))?
                .parse()
                .map_err(|_| format!("Некорректное поле {key}"))
        };
        let float64 = |key: &'static str| -> Result<f64, String> {
            fields
                .get(key)
                .ok_or_else(|| format!("Нет поля {key}"))?
                .parse()
                .map_err(|_| format!("Некорректное поле {key}"))
        };
        let int = |key: &'static str| -> Result<u64, String> {
            fields
                .get(key)
                .ok_or_else(|| format!("Нет поля {key}"))?
                .parse()
                .map_err(|_| format!("Некорректное поле {key}"))
        };
        let optional_int = |key: &'static str| -> u64 {
            fields.get(key).and_then(|v| v.parse().ok()).unwrap_or(0)
        };
        let optional_number = |key: &'static str| -> f32 {
            fields
                .get(key)
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or(0.0)
        };
        let version = int("run_version")? as u32;
        if version > RUN_SAVE_VERSION {
            return Err("Сохранение забега создано более новой версией".to_string());
        }
        let relics = relic_indices
            .into_iter()
            .map(|index| decode_relic_index(version, index))
            .collect::<Result<Vec<_>, _>>()?;
        let gear = gear_indices
            .into_iter()
            .map(|(index, quality)| Ok((decode_gear_index(version, index)?, quality)))
            .collect::<Result<Vec<_>, String>>()?;
        let shop_offers = raw_shop_offers
            .into_iter()
            .map(|(index, price)| Ok((decode_shop_offer_index(version, index)?, price)))
            .collect::<Result<Vec<_>, String>>()?;
        let char_index = int("character")? as usize;
        let character = *CharacterKind::ALL
            .get(char_index)
            .ok_or("Неизвестный персонаж")?;
        let difficulty = Difficulty::from_index(int("difficulty")? as usize);
        Ok(Self {
            version,
            character,
            difficulty,
            seed: int("seed")?,
            wave: int("wave")? as u32,
            wave_timer: number("wave_timer")?,
            elite_timer: number("elite_timer")?,
            endless: int("endless")? != 0,
            level: int("level")? as u32,
            xp: number("xp")?,
            xp_next: number("xp_next")?,
            hp: number("hp")?,
            max_hp: number("max_hp")?,
            player_x: number("player_x")?,
            player_y: number("player_y")?,
            elapsed: number("elapsed")?,
            kills: int("kills")? as u32,
            elite_kills: int("elite_kills")? as u32,
            boss_kills: int("boss_kills")? as u32,
            secret_room_progress: fields
                .get("secret_room_progress")
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
            secret_room_completed: fields
                .get("secret_room_completed")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(0)
                != 0,
            secret_room_active: fields
                .get("secret_room_active")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(0)
                != 0,
            secret_boss_mask: fields
                .get("secret_boss_mask")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(0)
                & 0b11,
            damage_dealt: float64("damage_dealt")?,
            curse_stacks: fields
                .get("curse_stacks")
                .and_then(|value| value.parse::<u8>().ok())
                .unwrap_or(0)
                .min(5),
            daily_day: fields
                .get("daily_day")
                .and_then(|value| value.parse::<u32>().ok()),
            mutator: crate::game::RunMutator::from_index(
                fields
                    .get("mutator")
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or(0),
            ),
            weapon_damage: std::array::from_fn(|index| {
                let key = format!("weapon_dmg_{index}");
                fields
                    .get(key.as_str())
                    .and_then(|value| value.parse::<f64>().ok())
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .unwrap_or(0.0)
            }),
            damage_taken: float64("damage_taken")?,
            xp_collected: float64("xp_collected")?,
            rerolls: int("rerolls")? as u32,
            earned_gold: int("earned_gold")?,
            gold_collected: int("gold_collected")?,
            gold_spent: optional_int("gold_spent"),
            ability_cooldown: optional_number("ability_cooldown").max(0.0),
            weapons,
            passives,
            relics,
            gear,
            shop_might_bonus: number("shop_might_bonus")?,
            shop_magnet_bonus: number("shop_magnet_bonus")?,
            shop_max_hp_bonus: number("shop_max_hp_bonus")?,
            shop_cooldown_bonus: optional_number("shop_cooldown_bonus").max(0.0),
            shop_crit_bonus: optional_number("shop_crit_bonus").max(0.0),
            shop_armor_bonus: optional_number("shop_armor_bonus").max(0.0),
            shop_greed_bonus: optional_number("shop_greed_bonus").max(0.0),
            shop_area_bonus: optional_number("shop_area_bonus").max(0.0),
            shop_speed_bonus: optional_number("shop_speed_bonus").max(0.0),
            shop_regen_bonus: optional_number("shop_regen_bonus").max(0.0),
            shop_luck_bonus: optional_number("shop_luck_bonus").max(0.0),
            contract_kind: contract_from_index(int("contract_kind")? as usize)?,
            contract_progress: number("contract_progress")?,
            contract_target: number("contract_target")?,
            contract_reward: int("contract_reward")?,
            contract_completed: int("contract_completed")? != 0,
            momentum_streak: int("momentum_streak")? as u32,
            momentum_best_streak: int("momentum_best_streak")? as u32,
            momentum_grace: number("momentum_grace")?,
            momentum_overdrive: number("momentum_overdrive")?,
            momentum_tier: int("momentum_tier")? as u8,
            pickups,
            shop_offers,
            shop_rerolls: int("shop_rerolls")? as u32,
        })
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        if path.exists() {
            fs::copy(path, path.with_extension("bak"))?;
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, self.to_text())?;
        if path.exists() {
            fs::remove_file(path)?;
        }
        fs::rename(temp, path)
    }

    pub fn load(path: &Path) -> Option<Self> {
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(checkpoint) = Self::from_text(&text) {
                return Some(checkpoint);
            }
        }
        fs::read_to_string(path.with_extension("bak"))
            .ok()
            .and_then(|text| Self::from_text(&text).ok())
    }

    pub fn clear(path: &Path) {
        let _ = fs::remove_file(path);
        let _ = fs::remove_file(path.with_extension("bak"));
    }
}

fn contract_index(kind: ContractKind) -> usize {
    match kind {
        ContractKind::Exterminator => 0,
        ContractKind::EliteHunter => 1,
        ContractKind::BossBreaker => 2,
        ContractKind::Quartermaster => 3,
        ContractKind::Evolutionist => 4,
        ContractKind::Endurance => 5,
        ContractKind::GoldHoarder => 6,
        ContractKind::WeaponCollector => 7,
        ContractKind::ApexSlayer => 8,
        ContractKind::GrandHoarder => 9,
        ContractKind::Slayer250 => 10,
        ContractKind::BossDominator => 11,
        ContractKind::XpHarvest => 12,
        ContractKind::LongRun => 13,
        ContractKind::FullArsenal => 14,
        ContractKind::EliteBane => 15,
        ContractKind::GoldBaron => 16,
        ContractKind::Slayer500 => 17,
        ContractKind::Slayer750 => 18,
        ContractKind::Slayer1000 => 19,
        ContractKind::EliteSlayer15 => 20,
        ContractKind::EliteSlayer25 => 21,
        ContractKind::BossSlayer6 => 22,
        ContractKind::BossSlayer8 => 23,
        ContractKind::XpMaster1200 => 24,
        ContractKind::XpMaster2000 => 25,
        ContractKind::Survival420 => 26,
        ContractKind::Survival600 => 27,
        ContractKind::GoldTycoon800 => 28,
        ContractKind::GoldTycoon1200 => 29,
        ContractKind::Arsenal5 => 30,
        ContractKind::Arsenal7 => 31,
        ContractKind::Arsenal8 => 32,
        ContractKind::BossSlayer10 => 33,
        ContractKind::SlayerV2_1 => 34,
        ContractKind::GoldV2_2 => 35,
        ContractKind::WaveV2_3 => 36,
        ContractKind::BossV2_4 => 37,
        ContractKind::SlayerV2_5 => 38,
        ContractKind::GoldV2_6 => 39,
        ContractKind::WaveV2_7 => 40,
        ContractKind::BossV2_8 => 41,
        ContractKind::SlayerV2_9 => 42,
        ContractKind::GoldV2_10 => 43,
        ContractKind::WaveV2_11 => 44,
        ContractKind::BossV2_12 => 45,
        ContractKind::SlayerV2_13 => 46,
        ContractKind::GoldV2_14 => 47,
        ContractKind::WaveV2_15 => 48,
        ContractKind::BossV2_16 => 49,
        ContractKind::SlayerV2_17 => 50,
        ContractKind::GoldV2_18 => 51,
        ContractKind::WaveV2_19 => 52,
        ContractKind::BossV2_20 => 53,
        ContractKind::SlayerV2_21 => 54,
        ContractKind::GoldV2_22 => 55,
        ContractKind::WaveV2_23 => 56,
        ContractKind::BossV2_24 => 57,
        ContractKind::SlayerV2_25 => 58,
        ContractKind::GoldV2_26 => 59,
        ContractKind::WaveV2_27 => 60,
        ContractKind::BossV2_28 => 61,
        ContractKind::SlayerV2_29 => 62,
        ContractKind::GoldV2_30 => 63,
        ContractKind::WaveV2_31 => 64,
        ContractKind::BossV2_32 => 65,
        ContractKind::SlayerV2_33 => 66,
        ContractKind::GoldV2_34 => 67,
        ContractKind::WaveV2_35 => 68,
        ContractKind::BossV2_36 => 69,
        ContractKind::SlayerV2_37 => 70,
        ContractKind::GoldV2_38 => 71,
        ContractKind::WaveV2_39 => 72,
        ContractKind::BossV2_40 => 73,
        ContractKind::SlayerV2_41 => 74,
        ContractKind::GoldV2_42 => 75,
        ContractKind::WaveV2_43 => 76,
        ContractKind::BossV2_44 => 77,
        ContractKind::SlayerV2_45 => 78,
        ContractKind::GoldV2_46 => 79,
        ContractKind::WaveV2_47 => 80,
        ContractKind::BossV2_48 => 81,
        ContractKind::SlayerV2_49 => 82,
        ContractKind::GoldV2_50 => 83,
        ContractKind::WaveV2_51 => 84,
        ContractKind::BossV2_52 => 85,
        ContractKind::SlayerV2_53 => 86,
        ContractKind::GoldV2_54 => 87,
        ContractKind::WaveV2_55 => 88,
        ContractKind::BossV2_56 => 89,
        ContractKind::SlayerV2_57 => 90,
        ContractKind::GoldV2_58 => 91,
        ContractKind::WaveV2_59 => 92,
        ContractKind::BossV2_60 => 93,
        ContractKind::SlayerV2_61 => 94,
        ContractKind::GoldV2_62 => 95,
        ContractKind::WaveV2_63 => 96,
        ContractKind::BossV2_64 => 97,
        ContractKind::SlayerV2_65 => 98,
        ContractKind::GoldV2_66 => 99,
        ContractKind::WaveV2_67 => 100,
        ContractKind::BossV2_68 => 101,
        ContractKind::SlayerV2_69 => 102,
        ContractKind::GoldV2_70 => 103,
        ContractKind::WaveV2_71 => 104,
        ContractKind::BossV2_72 => 105,
        ContractKind::SlayerV2_73 => 106,
        ContractKind::GoldV2_74 => 107,
        ContractKind::WaveV2_75 => 108,
        ContractKind::BossV2_76 => 109,
        ContractKind::SlayerV2_77 => 110,
        ContractKind::GoldV2_78 => 111,
        ContractKind::WaveV2_79 => 112,
        ContractKind::BossV2_80 => 113,
    }
}
fn contract_from_index(index: usize) -> Result<ContractKind, String> {
    match index {
        0 => Ok(ContractKind::Exterminator),
        1 => Ok(ContractKind::EliteHunter),
        2 => Ok(ContractKind::BossBreaker),
        3 => Ok(ContractKind::Quartermaster),
        4 => Ok(ContractKind::Evolutionist),
        5 => Ok(ContractKind::Endurance),
        6 => Ok(ContractKind::GoldHoarder),
        7 => Ok(ContractKind::WeaponCollector),
        8 => Ok(ContractKind::ApexSlayer),
        9 => Ok(ContractKind::GrandHoarder),
        10 => Ok(ContractKind::Slayer250),
        11 => Ok(ContractKind::BossDominator),
        12 => Ok(ContractKind::XpHarvest),
        13 => Ok(ContractKind::LongRun),
        14 => Ok(ContractKind::FullArsenal),
        15 => Ok(ContractKind::EliteBane),
        16 => Ok(ContractKind::GoldBaron),
        17 => Ok(ContractKind::Slayer500),
        18 => Ok(ContractKind::Slayer750),
        19 => Ok(ContractKind::Slayer1000),
        20 => Ok(ContractKind::EliteSlayer15),
        21 => Ok(ContractKind::EliteSlayer25),
        22 => Ok(ContractKind::BossSlayer6),
        23 => Ok(ContractKind::BossSlayer8),
        24 => Ok(ContractKind::XpMaster1200),
        25 => Ok(ContractKind::XpMaster2000),
        26 => Ok(ContractKind::Survival420),
        27 => Ok(ContractKind::Survival600),
        28 => Ok(ContractKind::GoldTycoon800),
        29 => Ok(ContractKind::GoldTycoon1200),
        30 => Ok(ContractKind::Arsenal5),
        31 => Ok(ContractKind::Arsenal7),
        32 => Ok(ContractKind::Arsenal8),
        33 => Ok(ContractKind::BossSlayer10),
        34 => Ok(ContractKind::SlayerV2_1),
        35 => Ok(ContractKind::GoldV2_2),
        36 => Ok(ContractKind::WaveV2_3),
        37 => Ok(ContractKind::BossV2_4),
        38 => Ok(ContractKind::SlayerV2_5),
        39 => Ok(ContractKind::GoldV2_6),
        40 => Ok(ContractKind::WaveV2_7),
        41 => Ok(ContractKind::BossV2_8),
        42 => Ok(ContractKind::SlayerV2_9),
        43 => Ok(ContractKind::GoldV2_10),
        44 => Ok(ContractKind::WaveV2_11),
        45 => Ok(ContractKind::BossV2_12),
        46 => Ok(ContractKind::SlayerV2_13),
        47 => Ok(ContractKind::GoldV2_14),
        48 => Ok(ContractKind::WaveV2_15),
        49 => Ok(ContractKind::BossV2_16),
        50 => Ok(ContractKind::SlayerV2_17),
        51 => Ok(ContractKind::GoldV2_18),
        52 => Ok(ContractKind::WaveV2_19),
        53 => Ok(ContractKind::BossV2_20),
        54 => Ok(ContractKind::SlayerV2_21),
        55 => Ok(ContractKind::GoldV2_22),
        56 => Ok(ContractKind::WaveV2_23),
        57 => Ok(ContractKind::BossV2_24),
        58 => Ok(ContractKind::SlayerV2_25),
        59 => Ok(ContractKind::GoldV2_26),
        60 => Ok(ContractKind::WaveV2_27),
        61 => Ok(ContractKind::BossV2_28),
        62 => Ok(ContractKind::SlayerV2_29),
        63 => Ok(ContractKind::GoldV2_30),
        64 => Ok(ContractKind::WaveV2_31),
        65 => Ok(ContractKind::BossV2_32),
        66 => Ok(ContractKind::SlayerV2_33),
        67 => Ok(ContractKind::GoldV2_34),
        68 => Ok(ContractKind::WaveV2_35),
        69 => Ok(ContractKind::BossV2_36),
        70 => Ok(ContractKind::SlayerV2_37),
        71 => Ok(ContractKind::GoldV2_38),
        72 => Ok(ContractKind::WaveV2_39),
        73 => Ok(ContractKind::BossV2_40),
        74 => Ok(ContractKind::SlayerV2_41),
        75 => Ok(ContractKind::GoldV2_42),
        76 => Ok(ContractKind::WaveV2_43),
        77 => Ok(ContractKind::BossV2_44),
        78 => Ok(ContractKind::SlayerV2_45),
        79 => Ok(ContractKind::GoldV2_46),
        80 => Ok(ContractKind::WaveV2_47),
        81 => Ok(ContractKind::BossV2_48),
        82 => Ok(ContractKind::SlayerV2_49),
        83 => Ok(ContractKind::GoldV2_50),
        84 => Ok(ContractKind::WaveV2_51),
        85 => Ok(ContractKind::BossV2_52),
        86 => Ok(ContractKind::SlayerV2_53),
        87 => Ok(ContractKind::GoldV2_54),
        88 => Ok(ContractKind::WaveV2_55),
        89 => Ok(ContractKind::BossV2_56),
        90 => Ok(ContractKind::SlayerV2_57),
        91 => Ok(ContractKind::GoldV2_58),
        92 => Ok(ContractKind::WaveV2_59),
        93 => Ok(ContractKind::BossV2_60),
        94 => Ok(ContractKind::SlayerV2_61),
        95 => Ok(ContractKind::GoldV2_62),
        96 => Ok(ContractKind::WaveV2_63),
        97 => Ok(ContractKind::BossV2_64),
        98 => Ok(ContractKind::SlayerV2_65),
        99 => Ok(ContractKind::GoldV2_66),
        100 => Ok(ContractKind::WaveV2_67),
        101 => Ok(ContractKind::BossV2_68),
        102 => Ok(ContractKind::SlayerV2_69),
        103 => Ok(ContractKind::GoldV2_70),
        104 => Ok(ContractKind::WaveV2_71),
        105 => Ok(ContractKind::BossV2_72),
        106 => Ok(ContractKind::SlayerV2_73),
        107 => Ok(ContractKind::GoldV2_74),
        108 => Ok(ContractKind::WaveV2_75),
        109 => Ok(ContractKind::BossV2_76),
        110 => Ok(ContractKind::SlayerV2_77),
        111 => Ok(ContractKind::GoldV2_78),
        112 => Ok(ContractKind::WaveV2_79),
        113 => Ok(ContractKind::BossV2_80),
        _ => Err("Неизвестный контракт".to_string()),
    }
}
fn weapon_index(kind: WeaponKind) -> usize {
    WeaponKind::ALL
        .iter()
        .position(|item| *item == kind)
        .unwrap_or(0)
}
fn passive_index(kind: PassiveKind) -> usize {
    PassiveKind::ALL
        .iter()
        .position(|item| *item == kind)
        .unwrap_or(0)
}
const V5_RELIC_MIGRATION: [u8; 366] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 16, 24,
    19, 25, 26, 27, 28, 12, 29, 30, 31, 32, 33, 34, 35, 22, 17, 36, 37, 27, 38, 39, 1, 40, 18, 41,
    16, 42, 17, 27, 7, 43, 8, 13, 30, 44, 45, 22, 46, 26, 41, 47, 27, 12, 17, 26, 41, 27, 12, 17,
    26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12,
    17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27,
    12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41,
    27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26,
    41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17,
    26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12,
    17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27,
    12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41,
    27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26,
    41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17,
    26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12,
    17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27, 12, 17, 26, 41, 27,
    12, 17, 26, 41,
];

fn decode_relic_index(version: u32, index: usize) -> Result<RelicKind, String> {
    let mapped = if version <= 5 {
        *V5_RELIC_MIGRATION
            .get(index)
            .ok_or("Реликвия: неизвестный индекс v5")? as usize
    } else {
        index
    };
    RelicKind::ALL
        .get(mapped)
        .copied()
        .ok_or_else(|| "Реликвия: неизвестный тип".to_string())
}

const V6_GEAR_MIGRATION: [u8; 356] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 16, 22, 27, 28, 29, 30, 19, 31, 24, 21, 23, 20, 32, 33, 27, 28, 26, 34, 35, 21, 15, 17, 36,
    25, 37, 38, 29, 32, 39, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28, 29, 5, 26, 21, 28,
    29, 5, 26, 21, 28, 29, 5,
];

fn decode_gear_index(version: u32, index: usize) -> Result<GearKind, String> {
    let mapped = if version <= 6 {
        *V6_GEAR_MIGRATION
            .get(index)
            .ok_or("Экипировка: неизвестный индекс v6")? as usize
    } else {
        index
    };
    GearKind::from_index(mapped).ok_or_else(|| "Экипировка: неизвестный тип".to_string())
}

const V7_SHOP_MIGRATION: [u8; 131] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 38,
    39, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39,
    27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39,
    27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39, 27, 34, 38, 39,
    27, 34, 38, 39, 27, 34, 38, 39, 27,
];

fn decode_shop_offer_index(version: u32, index: usize) -> Result<usize, String> {
    let mapped = if version <= 7 {
        *V7_SHOP_MIGRATION
            .get(index)
            .ok_or("Магазин: неизвестный индекс v7")? as usize
    } else {
        index
    };
    if mapped < ShopItem::CATALOG.len() {
        Ok(mapped)
    } else {
        Err("Магазин: неизвестный товар".to_string())
    }
}

fn relic_index(kind: RelicKind) -> usize {
    RelicKind::ALL
        .iter()
        .position(|item| *item == kind)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_two_checkpoint_migrates_without_losing_legacy_weapon_state() {
        let legacy = "run_version=2\ncharacter=0\ndifficulty=0\nseed=7\nwave=3\nwave_timer=4\nlevel=4\nxp=2\nxp_next=30\nhp=80\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=40\nkills=12\nearned_gold=9\ngold_collected=5\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\nelite_kills=1\nboss_kills=0\ndamage_dealt=120\ndamage_taken=20\nxp_collected=40\nrerolls=1\ncontract_kind=0\ncontract_progress=0\ncontract_target=2\ncontract_reward=50\ncontract_completed=0\nmomentum_streak=2\nmomentum_best_streak=4\nmomentum_grace=1\nmomentum_overdrive=0\nmomentum_tier=0\nelite_timer=10\nendless=0\nshop_rerolls=0\nweapon=0,8,1\n";
        let restored = RunCheckpoint::from_text(legacy).expect("v2 checkpoint remains readable");
        assert!(restored.gear.is_empty());
        assert_eq!(restored.weapons, vec![(WeaponKind::Pistol, 8, true, false)]);

        let legacy_v3 = legacy
            .replace("run_version=2", "run_version=3")
            .replace("weapon=0,8,1\n", "weapon=0,8,1,1\ngear=0\n");
        let restored_v3 =
            RunCheckpoint::from_text(&legacy_v3).expect("v3 checkpoint remains readable");
        assert_eq!(restored_v3.gear, vec![(GearKind::WarDrum, 0)]);
        assert_eq!(
            restored_v3.weapons,
            vec![(WeaponKind::Pistol, 8, true, true)]
        );
    }

    #[test]
    fn checkpoint_roundtrip_preserves_build_and_progress() {
        let checkpoint = RunCheckpoint {
            version: RUN_SAVE_VERSION,
            character: CharacterKind::Ranger,
            difficulty: Difficulty::Cursed,
            seed: 99,
            wave: 7,
            wave_timer: 3.5,
            elite_timer: 2.0,
            endless: true,
            level: 8,
            xp: 12.0,
            xp_next: 45.0,
            hp: 72.0,
            max_hp: 110.0,
            player_x: 12.0,
            player_y: -7.0,
            elapsed: 123.0,
            kills: 77,
            elite_kills: 2,
            boss_kills: 1,
            secret_room_progress: 8,
            secret_room_completed: false,
            secret_room_active: true,
            secret_boss_mask: 1,
            damage_dealt: 1200.0,
            weapon_damage: [0.0; 8],
            curse_stacks: 0,
            daily_day: None,
            mutator: crate::game::RunMutator::Standard,
            damage_taken: 80.0,
            xp_collected: 330.0,
            rerolls: 2,
            earned_gold: 28,
            gold_collected: 10,
            gold_spent: 7,
            ability_cooldown: 1.25,
            weapons: vec![(WeaponKind::Pistol, 5, true, true)],
            passives: vec![(PassiveKind::Might, 3)],
            relics: vec![RelicKind::EmberCore],
            gear: vec![(GearKind::WarDrum, 3)],
            shop_might_bonus: 0.08,
            shop_magnet_bonus: 0.0,
            shop_max_hp_bonus: 12.0,
            shop_cooldown_bonus: 0.04,
            shop_crit_bonus: 0.05,
            shop_armor_bonus: 1.0,
            shop_greed_bonus: 0.15,
            shop_area_bonus: 0.10,
            shop_speed_bonus: 15.0,
            shop_regen_bonus: 0.4,
            shop_luck_bonus: 0.12,
            contract_kind: ContractKind::BossBreaker,
            contract_progress: 1.0,
            contract_target: 2.0,
            contract_reward: 110,
            contract_completed: false,
            momentum_streak: 12,
            momentum_best_streak: 24,
            momentum_grace: 3.0,
            momentum_overdrive: 5.0,
            momentum_tier: 2,
            pickups: vec![(3.0, 4.0, 0, 5.0)],
            shop_offers: vec![(0, 45), (8, 24)],
            shop_rerolls: 2,
        };
        let restored = RunCheckpoint::from_text(&checkpoint.to_text()).unwrap();
        assert_eq!(restored, checkpoint);
    }

    #[test]
    fn unsupported_future_checkpoint_is_rejected() {
        let text = "run_version=99\ncharacter=0\ndifficulty=0\nseed=1\nwave=1\nwave_timer=1\nlevel=1\nxp=0\nxp_next=25\nhp=100\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=0\nkills=0\nearned_gold=0\ngold_collected=0\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\n";
        assert!(RunCheckpoint::from_text(text).is_err());
    }

    #[test]
    fn optional_run_stats_are_defaulted_for_legacy_and_garbage() {
        let legacy = "run_version=2\ncharacter=0\ndifficulty=0\nseed=7\nwave=3\nwave_timer=4\nlevel=4\nxp=2\nxp_next=30\nhp=80\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=40\nkills=12\nearned_gold=9\ngold_collected=5\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\nelite_kills=1\nboss_kills=0\ndamage_dealt=120\ndamage_taken=20\nxp_collected=40\nrerolls=1\ncontract_kind=0\ncontract_progress=0\ncontract_target=2\ncontract_reward=50\ncontract_completed=0\nmomentum_streak=2\nmomentum_best_streak=4\nmomentum_grace=1\nmomentum_overdrive=0\nmomentum_tier=0\nelite_timer=10\nendless=0\nshop_rerolls=0\nweapon=0,8,1\n";
        let restored = RunCheckpoint::from_text(legacy).expect("старый файл читается");
        assert_eq!(restored.gold_spent, 0);
        assert_eq!(restored.ability_cooldown, 0.0);

        let garbage = legacy.replace("run_version=2", "run_version=5").replace(
            "shop_rerolls=0\n",
            "shop_rerolls=0\ngold_spent=abc\nability_cooldown=NaN\n",
        );
        let restored = RunCheckpoint::from_text(&garbage).expect("мусор не ломает чтение");
        assert_eq!(restored.gold_spent, 0);
        assert_eq!(restored.ability_cooldown, 0.0);
    }
    #[test]
    fn v5_run_save_relic_indices_migrate_safely() {
        let v5_save = "run_version=5\ncharacter=0\ndifficulty=0\nseed=7\nwave=3\nwave_timer=4\nlevel=4\nxp=2\nxp_next=30\nhp=80\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=40\nkills=12\nearned_gold=9\ngold_collected=5\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\nelite_kills=1\nboss_kills=0\ndamage_dealt=120\ndamage_taken=20\nxp_collected=40\nrerolls=1\ncontract_kind=0\ncontract_progress=0\ncontract_target=2\ncontract_reward=50\ncontract_completed=0\nmomentum_streak=2\nmomentum_best_streak=4\nmomentum_grace=1\nmomentum_overdrive=0\nmomentum_tier=0\nelite_timer=10\nendless=0\nshop_rerolls=0\nweapon=0,8,1\nrelic=0\nrelic=24\nrelic=66\nrelic=365\n";
        let restored = RunCheckpoint::from_text(v5_save).expect("v5 сейв должен мигрировать");
        assert_eq!(
            restored.relics,
            vec![
                RelicKind::EmberCore,
                RelicKind::PrismaticShard,
                RelicKind::VenomVial,
                RelicKind::SolarCrown,
            ]
        );
    }

    #[test]
    fn v6_run_save_gear_indices_migrate_safely() {
        let v6_save = "run_version=6\ncharacter=0\ndifficulty=0\nseed=7\nwave=3\nwave_timer=4\nlevel=4\nxp=2\nxp_next=30\nhp=80\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=40\nkills=12\nearned_gold=9\ngold_collected=5\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\nelite_kills=1\nboss_kills=0\ndamage_dealt=120\ndamage_taken=20\nxp_collected=40\nrerolls=1\ncontract_kind=0\ncontract_progress=0\ncontract_target=2\ncontract_reward=50\ncontract_completed=0\nmomentum_streak=2\nmomentum_best_streak=4\nmomentum_grace=1\nmomentum_overdrive=0\nmomentum_tier=0\nelite_timer=10\nendless=0\nshop_rerolls=0\nweapon=0,8,1\ngear=0,2\ngear=27,1\ngear=56,3\ngear=355,0\n";
        let restored = RunCheckpoint::from_text(v6_save).expect("v6 сейв должен мигрировать");
        assert_eq!(
            restored.gear,
            vec![
                (GearKind::WarDrum, 2),
                (GearKind::RunicShield, 1),
                (GearKind::DawnBlade, 3),
                (GearKind::GreedEngine, 0),
            ]
        );
    }
}

#[cfg(test)]
mod p0_2_3_shop_migration_tests {
    use super::*;

    #[test]
    fn v7_run_save_shop_offer_indices_migrate_safely() {
        let v7_save = "run_version=7\ncharacter=0\ndifficulty=0\nseed=7\nwave=3\nwave_timer=4\nlevel=4\nxp=2\nxp_next=30\nhp=80\nmax_hp=100\nplayer_x=0\nplayer_y=0\nelapsed=40\nkills=12\nearned_gold=9\ngold_collected=5\nshop_might_bonus=0\nshop_magnet_bonus=0\nshop_max_hp_bonus=0\nelite_kills=1\nboss_kills=0\ndamage_dealt=120\ndamage_taken=20\nxp_collected=40\nrerolls=1\ncontract_kind=0\ncontract_progress=0\ncontract_target=2\ncontract_reward=50\ncontract_completed=0\nmomentum_streak=2\nmomentum_best_streak=4\nmomentum_grace=1\nmomentum_overdrive=0\nmomentum_tier=0\nelite_timer=10\nendless=0\nshop_rerolls=0\nweapon=0,8,1\nshop_offer=0,25\nshop_offer=38,72\nshop_offer=51,60\nshop_offer=130,60\n";
        let restored = RunCheckpoint::from_text(v7_save).expect("v7 сейв должен мигрировать");
        assert_eq!(
            restored.shop_offers,
            vec![(0, 25), (23, 72), (34, 60), (27, 60)]
        );
    }
}
