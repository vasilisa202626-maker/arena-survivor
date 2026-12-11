//! Детерминированный headless-бот.
//!
//! Бот читает только публичное состояние [`Game`] и возвращает [`InputState`],
//! поэтому им можно играть без окна: из баланс-харнесса (`balance`), из тестов и
//! из демо-режимов `main.rs`. Всё случайное берётся из переданного [`Rng`] —
//! результат прогона зависит только от `(seed, character, difficulty, meta)`.
//!
//! Поведение:
//! * **движение** — кайтинг: уходит от ближайших врагов спиной (с боковым сносом
//!   к центру арены, чтобы не застревать у стен), подбирает лут, огибает зоны босса
//!   и вражеские снаряды, не выходит за границы арены;
//! * **прицел** — на ближайшего врага;
//! * **карточки** — эволюции, затем улучшение оружия, затем новое оружие, затем
//!   пассивки по весам, иначе золото; плохой пул ревёрится, пока есть заряды.

use crate::characters::CharacterKind;
use crate::game::{
    Choice, Game, InputState, PassiveKind, PickupKind, State, ARENA_HALF, MAX_WEAPONS,
};
use crate::math::Vec2;
use crate::rng::Rng;

/// Карточка со счётом ниже этого порога считается «плохой» (повод для реролла).
const BAD_SCORE: f32 = 6.0;
/// Столько золота (до множителей) даёт пропуск левелапа; меньшее золото берём не стоит.
const SKIP_GOLD: u32 = 15;
/// Отступ от стены арены, в котором бот начинает отталкиваться от неё.
const WALL_MARGIN: f32 = 170.0;
/// Радиус, в котором бот замечает лут.
const LOOT_RANGE: f32 = 620.0;

/// Настройки поведения бота.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BotPolicy {
    /// Дистанция, на которой бот начинает уходить от врагов.
    pub kite_radius: f32,
    /// Брать эволюции в первую очередь и тянуть пассивку к готовому оружию.
    pub prefer_evolutions: bool,
    /// Приоритеты пассивок в порядке [`PassiveKind::ALL`].
    pub passive_weights: [f32; 8],
}

impl BotPolicy {
    /// Веса по умолчанию в порядке `PassiveKind::ALL`:
    /// сила, броня, реген, скорость, область, перезарядка, магнит, удача.
    pub const DEFAULT_WEIGHTS: [f32; 8] = [1.0, 0.9, 0.6, 0.8, 0.8, 0.9, 0.5, 0.3];

    /// Вес пассивки из `passive_weights`.
    pub fn weight(&self, kind: PassiveKind) -> f32 {
        PassiveKind::ALL
            .iter()
            .position(|candidate| *candidate == kind)
            .map(|index| self.passive_weights[index])
            .unwrap_or(0.0)
    }
}

impl Default for BotPolicy {
    fn default() -> BotPolicy {
        BotPolicy {
            kite_radius: 260.0,
            prefer_evolutions: true,
            passive_weights: BotPolicy::DEFAULT_WEIGHTS,
        }
    }
}

/// Бот, принимающий решение на каждый кадр.
#[derive(Debug, Clone)]
pub struct Bot {
    pub policy: BotPolicy,
    /// Фаза блуждания; выбирается из `Rng` при первом решении.
    phase: Option<f32>,
}

impl Default for Bot {
    fn default() -> Bot {
        Bot::new()
    }
}

impl Bot {
    pub fn new() -> Bot {
        Bot::with_policy(BotPolicy::default())
    }

    pub fn with_policy(policy: BotPolicy) -> Bot {
        Bot {
            policy,
            phase: None,
        }
    }

    /// Решение на текущий кадр: движение, прицел, выбор карточки.
    pub fn decide(&mut self, game: &Game, rng: &mut Rng) -> InputState {
        match &game.state {
            State::Paused => InputState {
                toggle_pause: true,
                ..InputState::default()
            },
            State::GameOver | State::Victory => InputState::default(),
            State::LevelUp(choices) => self.decide_level_up(game, choices),
            State::Shop => {
                // «Печать проклятия» — осознанный риск игрока; харнесс-бот её не берёт,
                // иначе базовый замер баланса смещается в сторону самонаказания.
                let buy = game.shop.as_ref().and_then(|shop| {
                    shop.offers.iter().position(|offer| {
                        offer.item != crate::shop::ShopItem::CursePact
                            && game.earned_gold >= offer.price as u64
                    })
                });
                InputState {
                    choose_upgrade: buy,
                    skip: buy.is_none(),
                    ..InputState::default()
                }
            }
            State::Playing => self.decide_playing(game, rng),
        }
    }

    /// Выбор карточки левелапа по индексу (0..3).
    ///
    /// `None` — ни одна карточка не стоит выбора: пул пуст или в нём только
    /// мелкое золото (тогда выгоднее пропуск или реролл).
    pub fn pick_choice(&mut self, game: &Game, choices: &[Choice]) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (index, choice) in choices.iter().enumerate() {
            let score = self.score_choice(game, *choice);
            if best.map(|(_, top)| score > top).unwrap_or(true) {
                best = Some((index, score));
            }
        }
        let (index, _) = best?;
        match choices[index] {
            Choice::Gold(amount) if amount < SKIP_GOLD => None,
            _ => Some(index),
        }
    }

    /// Ценность карточки: чем больше, тем лучше. Порядок «слоёв» по брифу:
    /// эволюция > улучшение оружия > новое оружие > пассивка > золото.
    pub fn score_choice(&self, game: &Game, choice: Choice) -> f32 {
        match choice {
            Choice::Evolve(_) | Choice::EvolveAlt(_) => {
                if self.policy.prefer_evolutions {
                    1000.0
                } else {
                    60.0
                }
            }
            Choice::Relic(_) => {
                // Реликвии редкие и меняют правила забега — берём почти всегда.
                90.0
            }
            Choice::Gear(_, tier) => {
                // Гир даёт статы; качество важнее, но эволюции всё равно выше.
                40.0 + tier as f32 * 8.0
            }
            Choice::Weapon(kind) => match game.weapon(kind) {
                Some(weapon) => 88.0 + weapon.level as f32 * 1.5,
                None => {
                    let owned = game.weapons.len().min(MAX_WEAPONS);
                    if owned < 3 {
                        96.0 - owned as f32 * 3.0
                    } else {
                        66.0 - (owned - 3) as f32 * 5.0
                    }
                }
            },
            Choice::Passive(kind) => {
                let mut score = 12.0 * self.policy.weight(kind);
                let health = game.hp_fraction();
                // Бот раньше переоценивал урон и недобирал защиту. Вес лечения,
                // брони и скорости теперь адаптируется к состоянию забега.
                score += match kind {
                    PassiveKind::Armor => (1.0 - health).max(0.0) * 22.0,
                    PassiveKind::Regen => (1.0 - health).max(0.0) * 25.0,
                    PassiveKind::Haste => {
                        if game.wave >= 5 {
                            5.0
                        } else {
                            0.0
                        }
                    }
                    PassiveKind::Might | PassiveKind::Cooldown => {
                        if health > 0.55 {
                            7.0
                        } else {
                            2.0
                        }
                    }
                    _ => 0.0,
                };
                if self.policy.prefer_evolutions {
                    if self.completes_evolution(game, kind) {
                        // Оружие уже на максимуме и ждёт эту пассивку.
                        score += 150.0;
                    } else if self.pairs_with_owned_weapon(game, kind) {
                        score += 7.0;
                    }
                }
                score
            }
            Choice::Gold(amount) => amount.min(50) as f32 / 50.0,
        }
    }

    fn completes_evolution(&self, game: &Game, kind: PassiveKind) -> bool {
        game.passive_level(kind) < 3
            && game.weapons.iter().any(|weapon| {
                !weapon.evolved && weapon.maxed() && weapon.kind.evolution_passive() == Some(kind)
            })
    }

    fn pairs_with_owned_weapon(&self, game: &Game, kind: PassiveKind) -> bool {
        game.weapons
            .iter()
            .any(|weapon| !weapon.evolved && weapon.kind.evolution_passive() == Some(kind))
    }

    fn decide_level_up(&mut self, game: &Game, choices: &[Choice]) -> InputState {
        let mut input = InputState {
            aim: game.player.pos,
            ..InputState::default()
        };
        match self.pick_choice(game, choices) {
            Some(index) => {
                let weak = self.score_choice(game, choices[index]) < BAD_SCORE;
                if weak && game.rerolls > 0 {
                    input.reroll = true;
                } else {
                    input.choose_upgrade = Some(index);
                }
            }
            None => {
                if game.rerolls > 0 {
                    input.reroll = true;
                } else {
                    input.skip = true;
                }
            }
        }
        input
    }

    /// Радиус кайтинга с поправкой на оружие ближнего боя.
    ///
    /// Политика «держать дистанцию 260 px» не даёт работать орбитам и ауре:
    /// враги не подходят в зону поражения, волна не закрывается и забег
    /// зависает. Поэтому у героев с ближним стартовым оружием (Оракул — орбиты,
    /// Авангард — аура) бот подходит ближе, по фактическому радиусу поражения,
    /// но не меньше 60 px. У остальных героев политика не меняется.
    fn effective_kite_radius(&self, game: &Game) -> f32 {
        let mut radius = self.policy.kite_radius.max(1.0);
        let close_hero = matches!(
            game.character,
            CharacterKind::Oracle | CharacterKind::Vanguard
        );
        if !close_hero {
            return radius;
        }
        if let Some(orbit_radius) = game.orbit_radius() {
            let reach = orbit_radius + 20.0;
            radius = radius.min(reach.max(60.0));
        }
        if let Some(aura) = game.aura_visual_radius() {
            radius = radius.min((aura * 0.85).max(60.0));
        }
        radius
    }

    fn decide_playing(&mut self, game: &Game, rng: &mut Rng) -> InputState {
        let phase = *self
            .phase
            .get_or_insert_with(|| rng.range_f32(0.0, std::f32::consts::TAU));
        let player = game.player.pos;
        let radius = self.effective_kite_radius(game);

        // Угроза: сумма «от врага», ближние врагу весят больше.
        let mut threat = Vec2::ZERO;
        let mut nearest: Option<(Vec2, f32)> = None;
        for (_, enemy) in game.enemies.iter() {
            let distance = enemy.pos.dist(player);
            if distance < radius {
                threat += (player - enemy.pos).normalized() / distance.max(1.0);
            }
            if nearest.map(|(_, best)| distance < best).unwrap_or(true) {
                nearest = Some((enemy.pos, distance));
            }
        }
        let nearest_distance = nearest.map(|(_, distance)| distance).unwrap_or(f32::MAX);
        let urgency = (1.0 - nearest_distance / radius).clamp(0.0, 1.0);

        let mut steer = Vec2::ZERO;

        // 1. Кайтинг: спиной к врагам + снос в сторону центра, чтобы не прижаться к стене.
        let flee = threat.normalized();
        if flee.len_sq() > 0.01 {
            let side = if flee.perp().dot(-player) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            steer += flee * (0.4 + urgency) + flee.perp() * (side * 0.45 * urgency);
        }

        // 2. Лут: когда врагов рядом нет, идём за ценным.
        if let Some(target) = self.best_loot(game) {
            steer += (target - player).normalized() * (0.75 * (1.0 - urgency));
        }

        // 3. Опасные зоны босса и вражеские снаряды.
        for hazard in &game.hazards {
            let distance = hazard.pos.dist(player);
            if distance < hazard.radius + 70.0 {
                steer += (player - hazard.pos).normalized() * 2.5;
            }
        }
        for bullet in &game.enemy_bullets {
            let to_player = player - bullet.pos;
            if to_player.len_sq() < 140.0 * 140.0 && bullet.vel.dot(to_player) > 0.0 {
                let lateral = bullet.vel.perp().normalized();
                let side = if lateral.dot(to_player) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                steer += lateral * side * 1.2;
            }
        }

        // 4. Стены арены.
        steer += wall_push(player);

        // 5. Если делать нечего — неспешно блуждаем (детерминированно от времени).
        if steer.len_sq() < 1e-4 {
            let t = game.elapsed;
            steer =
                Vec2::new((t * 0.9 + phase).sin(), (t * 1.3 + phase).cos()) * 0.8 - player * 0.0004;
        }

        let aim = match nearest {
            Some((position, _)) => position,
            None => {
                let heading = steer.normalized();
                if heading.len_sq() > 0.0 {
                    player + heading * 300.0
                } else {
                    player + Vec2::new(300.0, 0.0)
                }
            }
        };

        let close_enemies = game
            .enemies
            .iter()
            .filter(|(_, enemy)| enemy.pos.dist(player) < 150.0)
            .count();
        let danger = game.hp_fraction() < 0.45 || close_enemies >= 3;

        InputState {
            move_dir: steer,
            aim,
            ability: danger && game.ability_ready(),
            ..InputState::default()
        }
    }

    /// Самый ценный лут поблизости: `ценность / (расстояние + 60)`.
    fn best_loot(&self, game: &Game) -> Option<Vec2> {
        let player = game.player.pos;
        let hp_fraction = game.hp_fraction();
        let crowded = game.enemies.len() > 40;
        let mut best: Option<(Vec2, f32)> = None;
        for pickup in &game.pickups {
            let distance = pickup.pos.dist(player);
            if distance > LOOT_RANGE {
                continue;
            }
            let value = match pickup.kind {
                PickupKind::Gem { .. } => 1.0,
                PickupKind::Coin { .. } => 0.8,
                PickupKind::Medkit { .. } => {
                    if hp_fraction < 0.6 {
                        3.0
                    } else {
                        0.2
                    }
                }
                PickupKind::Magnet => 1.5,
                PickupKind::Bomb => {
                    if crowded {
                        2.5
                    } else {
                        0.5
                    }
                }
                PickupKind::Chest => 4.0,
            };
            let score = value / (distance + 60.0);
            if best.map(|(_, top)| score > top).unwrap_or(true) {
                best = Some((pickup.pos, score));
            }
        }
        best.map(|(position, _)| position)
    }
}

/// Отталкивание от границ арены: растёт линейно внутри `WALL_MARGIN`.
fn wall_push(player: Vec2) -> Vec2 {
    let edge = |position: f32, half: f32| -> f32 {
        let from_max = ((position - (half - WALL_MARGIN)) / WALL_MARGIN).clamp(0.0, 1.0);
        let from_min = ((-position - (half - WALL_MARGIN)) / WALL_MARGIN).clamp(0.0, 1.0);
        (from_min - from_max) * 1.6
    };
    Vec2::new(edge(player.x, ARENA_HALF.x), edge(player.y, ARENA_HALF.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characters::CharacterKind;
    use crate::game::{arena_rect, Enemy, EnemyKind, Passive, Pickup, WeaponKind};
    use crate::meta::MetaProgress;

    fn new_game(seed: u64) -> Game {
        Game::new(CharacterKind::Ranger, &MetaProgress::default(), seed)
    }

    fn quiet_game(seed: u64) -> Game {
        let mut game = new_game(seed);
        game.enemies.clear();
        game.pickups.clear();
        game.hazards.clear();
        game.enemy_bullets.clear();
        game
    }

    fn decide(game: &Game) -> InputState {
        Bot::new().decide(game, &mut Rng::new(7))
    }

    #[test]
    fn bot_picks_evolution_when_available() {
        let mut game = new_game(1);
        game.weapons[0].level = WeaponKind::MAX_LEVEL;
        game.passives.push(Passive {
            kind: PassiveKind::Cooldown,
            level: 3,
        });
        assert!(game.evolution_ready(WeaponKind::Pistol));
        game.state = State::LevelUp(vec![
            Choice::Passive(PassiveKind::Might),
            Choice::Evolve(WeaponKind::Pistol),
            Choice::Weapon(WeaponKind::Knife),
        ]);
        let input = decide(&game);
        assert_eq!(input.choose_upgrade, Some(1));
        assert!(!input.reroll && !input.skip);
    }

    #[test]
    fn bot_prefers_weapon_upgrade_over_passive_and_gold() {
        let mut game = new_game(2);
        game.state = State::LevelUp(vec![
            Choice::Gold(50),
            Choice::Passive(PassiveKind::Might),
            Choice::Weapon(WeaponKind::Pistol),
        ]);
        assert_eq!(decide(&game).choose_upgrade, Some(2));
    }

    #[test]
    fn bot_takes_passive_that_completes_a_ready_weapon() {
        let mut game = new_game(3);
        game.weapons[0].level = WeaponKind::MAX_LEVEL;
        game.state = State::LevelUp(vec![
            Choice::Weapon(WeaponKind::Knife),
            Choice::Passive(PassiveKind::Cooldown),
            Choice::Passive(PassiveKind::Luck),
        ]);
        // Пистолет на максимуме ждёт «Перезарядку» для эволюции.
        assert_eq!(decide(&game).choose_upgrade, Some(1));
    }

    #[test]
    fn bot_follows_passive_weights() {
        let mut game = new_game(4);
        game.state = State::LevelUp(vec![
            Choice::Passive(PassiveKind::Luck),
            Choice::Passive(PassiveKind::Regen),
            Choice::Passive(PassiveKind::Magnet),
        ]);
        let mut weights = [0.0; 8];
        weights[PassiveKind::ALL
            .iter()
            .position(|kind| *kind == PassiveKind::Magnet)
            .unwrap()] = 1.0;
        let mut bot = Bot::with_policy(BotPolicy {
            passive_weights: weights,
            prefer_evolutions: false,
            ..BotPolicy::default()
        });
        let input = bot.decide(&game, &mut Rng::new(1));
        assert_eq!(input.choose_upgrade, Some(2));
    }

    #[test]
    fn bot_rerolls() {
        let mut game = new_game(5);
        assert!(game.rerolls > 0);
        game.state = State::LevelUp(vec![Choice::Gold(5), Choice::Gold(5), Choice::Gold(5)]);
        let input = decide(&game);
        assert!(input.reroll);
        assert_eq!(input.choose_upgrade, None);
        assert!(!input.skip);
    }

    #[test]
    fn bot_skips_when_no_good_choice() {
        let mut game = new_game(6);
        game.rerolls = 0;
        game.state = State::LevelUp(vec![Choice::Gold(5), Choice::Gold(5), Choice::Gold(5)]);
        let input = decide(&game);
        assert!(input.skip);
        assert_eq!(input.choose_upgrade, None);
        assert!(!input.reroll);
    }

    #[test]
    fn bot_takes_big_gold_instead_of_skipping() {
        let mut game = new_game(7);
        game.rerolls = 0;
        game.state = State::LevelUp(vec![Choice::Gold(50)]);
        let input = decide(&game);
        assert_eq!(input.choose_upgrade, Some(0));
        assert!(!input.skip);
    }

    #[test]
    fn bot_rerolls_a_weak_pool_only_while_charges_remain() {
        let mut game = new_game(8);
        game.state = State::LevelUp(vec![Choice::Passive(PassiveKind::Luck)]);
        assert!(decide(&game).reroll);
        game.rerolls = 0;
        let input = decide(&game);
        assert_eq!(input.choose_upgrade, Some(0));
        assert!(!input.reroll);
    }

    #[test]
    fn bot_unpauses_and_ignores_finished_runs() {
        let mut game = new_game(9);
        game.state = State::Paused;
        assert!(decide(&game).toggle_pause);
        game.state = State::GameOver;
        let input = decide(&game);
        assert!(!input.restart && !input.toggle_pause);
    }

    #[test]
    fn bot_moves_away_from_nearest_enemy() {
        let mut game = quiet_game(10);
        game.enemies.insert(Enemy::new(
            EnemyKind::Chaser,
            Vec2::new(100.0, 0.0),
            1.0,
            1.0,
            1.0,
        ));
        let input = decide(&game);
        assert!(input.move_dir.x < 0.0, "move_dir = {:?}", input.move_dir);
        assert!(input.aim.x > 0.0, "aim = {:?}", input.aim);
    }

    #[test]
    fn bot_aims_at_the_nearest_enemy() {
        let mut game = quiet_game(11);
        let far = Vec2::new(0.0, 400.0);
        let near = Vec2::new(-150.0, 0.0);
        game.enemies
            .insert(Enemy::new(EnemyKind::Chaser, far, 1.0, 1.0, 1.0));
        game.enemies
            .insert(Enemy::new(EnemyKind::Chaser, near, 1.0, 1.0, 1.0));
        assert_eq!(decide(&game).aim, near);
    }

    #[test]
    fn bot_collects_loot_when_the_coast_is_clear() {
        let mut game = quiet_game(12);
        game.pickups.push(Pickup {
            pos: Vec2::new(300.0, 0.0),
            kind: PickupKind::Gem { value: 5.0 },
            collected: false,
        });
        let input = decide(&game);
        assert!(input.move_dir.x > 0.0, "move_dir = {:?}", input.move_dir);
    }

    #[test]
    fn bot_is_pushed_off_the_wall() {
        let mut game = quiet_game(13);
        game.player.pos = Vec2::new(ARENA_HALF.x - 10.0, 0.0);
        assert!(decide(&game).move_dir.x < 0.0);
        game.player.pos = Vec2::new(0.0, -ARENA_HALF.y + 10.0);
        assert!(decide(&game).move_dir.y > 0.0);
    }

    #[test]
    fn bot_steps_out_of_a_boss_hazard() {
        let mut game = quiet_game(14);
        game.hazards.push(crate::game::Hazard {
            pos: Vec2::new(-20.0, 0.0),
            radius: 90.0,
            warn: 1.0,
            damage: 30.0,
        });
        let input = decide(&game);
        assert!(input.move_dir.x > 0.0, "move_dir = {:?}", input.move_dir);
    }

    #[test]
    fn bot_never_leaves_the_arena_and_keeps_moving() {
        let mut game = new_game(15);
        let meta = MetaProgress::default();
        let mut bot = Bot::new();
        let mut rng = Rng::new(15);
        let rect = arena_rect();
        let mut travelled = 0.0;
        let mut last = game.player.pos;
        for _ in 0..3_600 {
            let input = bot.decide(&game, &mut rng);
            game.update(1.0 / 60.0, &input, &meta);
            assert!(rect.contains_point(game.player.pos));
            travelled += game.player.pos.dist(last);
            last = game.player.pos;
            if matches!(game.state, State::GameOver | State::Victory) {
                break;
            }
        }
        assert!(travelled > 200.0, "bot barely moved: {travelled}");
    }

    /// Игрок, стоящий на месте, должен умирать заметно раньше кайтящего бота.
    #[test]
    fn kiting_bot_outlives_an_idle_player() {
        fn survival(seed: u64, idle: bool) -> f32 {
            let meta = MetaProgress::default();
            let mut game = Game::new(CharacterKind::Ranger, &meta, seed);
            let mut bot = Bot::new();
            let mut rng = Rng::new(seed);
            for _ in 0..60 * 90 {
                if matches!(game.state, State::GameOver | State::Victory) {
                    break;
                }
                let mut input = bot.decide(&game, &mut rng);
                if idle {
                    input.move_dir = Vec2::ZERO;
                }
                game.update(1.0 / 60.0, &input, &meta);
            }
            game.elapsed
        }
        let seeds = 1..=4u64;
        let active: f32 = seeds.clone().map(|seed| survival(seed, false)).sum();
        let idle: f32 = seeds.map(|seed| survival(seed, true)).sum();
        assert!(active > idle * 2.0, "active {active} vs idle {idle}");
    }

    #[test]
    fn same_inputs_give_same_decisions() {
        let game = new_game(16);
        let a = Bot::new().decide(&game, &mut Rng::new(99));
        let b = Bot::new().decide(&game, &mut Rng::new(99));
        assert_eq!(a.move_dir, b.move_dir);
        assert_eq!(a.aim, b.aim);
    }

    #[test]
    fn bot_adapts_passive_choices_to_low_health() {
        let mut game = quiet_game(44);
        game.player.hp = game.player.max_hp * 0.25;
        let bot = Bot::new();
        let armor = bot.score_choice(&game, Choice::Passive(PassiveKind::Armor));
        let might = bot.score_choice(&game, Choice::Passive(PassiveKind::Might));
        assert!(armor > might);
    }

    #[test]
    fn bot_builds_a_broader_arsenal_before_overstacking_one_weapon() {
        let game = quiet_game(45);
        let bot = Bot::new();
        let new_weapon = bot.score_choice(&game, Choice::Weapon(WeaponKind::Knife));
        let passive = bot.score_choice(&game, Choice::Passive(PassiveKind::Might));
        assert!(new_weapon > passive);
    }

    #[test]
    fn bot_dashes_when_surrounded_or_low_health() {
        let mut game = Game::new(
            crate::characters::CharacterKind::Ranger,
            &crate::meta::MetaProgress::default(),
            77,
        );
        game.enemies.clear();
        for index in 0..3 {
            game.enemies.insert(crate::game::Enemy::new(
                crate::game::EnemyKind::Chaser,
                Vec2::new(20.0 + index as f32 * 5.0, 0.0),
                1.0,
                1.0,
                1.0,
            ));
        }
        game.player.hp = game.player.max_hp * 0.3;
        let mut bot = Bot::new();
        let mut rng = Rng::new(1);
        let input = bot.decide(&game, &mut rng);
        assert!(input.ability, "бот должен использовать рывок в опасности");
    }

    #[test]
    fn bot_does_not_voluntarily_buy_curse_pact() {
        use crate::shop::{IntermissionShop, ShopItem, ShopOffer};
        let mut game = Game::new(
            crate::characters::CharacterKind::Ranger,
            &crate::meta::MetaProgress::default(),
            31,
        );
        game.earned_gold = 100;
        game.state = State::Shop;
        game.shop = Some(IntermissionShop {
            offers: vec![
                ShopOffer {
                    item: ShopItem::CursePact,
                    price: 1,
                },
                ShopOffer {
                    item: ShopItem::Medkit,
                    price: 1,
                },
            ],
            rerolls: 0,
            wave: 2,
        });
        let mut bot = Bot::new();
        let mut rng = Rng::new(1);
        let input = bot.decide(&game, &mut rng);
        assert_eq!(
            input.choose_upgrade,
            Some(1),
            "берём аптечку, а не проклятие"
        );
    }

    #[test]
    fn bot_skips_shop_with_only_curses() {
        use crate::shop::{IntermissionShop, ShopItem, ShopOffer};
        let mut game = Game::new(
            crate::characters::CharacterKind::Ranger,
            &crate::meta::MetaProgress::default(),
            32,
        );
        game.earned_gold = 100;
        game.state = State::Shop;
        game.shop = Some(IntermissionShop {
            offers: vec![ShopOffer {
                item: ShopItem::CursePact,
                price: 1,
            }],
            rerolls: 0,
            wave: 2,
        });
        let mut bot = Bot::new();
        let mut rng = Rng::new(1);
        let input = bot.decide(&game, &mut rng);
        assert_eq!(input.choose_upgrade, None);
        assert!(input.skip);
    }
}
