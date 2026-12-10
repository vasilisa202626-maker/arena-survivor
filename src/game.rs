//! Game rules: the player, waves, bullets, pickups and upgrades.
//!
//! Nothing here touches a window — the renderer (`main.rs`) only reads this
//! state. That split is what makes `cargo test` run the whole simulation.

use crate::camera::Camera;
use crate::ecs::{Entity, Slab};
use crate::math::{clamp, Rect, Rgba, Vec2};
use crate::particles::{Burst, Particles};
use crate::rng::Rng;
use crate::spatial::SpatialHash;

/// Half of the playable arena.
pub const ARENA_HALF: Vec2 = Vec2::new(1200.0, 800.0);
pub const PLAYER_RADIUS: f32 = 16.0;
const PLAYER_MAX_HP: f32 = 100.0;
const PLAYER_SPEED: f32 = 230.0;
const FIRE_INTERVAL: f32 = 0.35;
const BULLET_SPEED: f32 = 780.0;
const BULLET_LIFE: f32 = 1.1;
const BULLET_RADIUS: f32 = 4.0;
const BASE_DAMAGE: f32 = 10.0;
const INVULN_TIME: f32 = 0.45;

pub const COLOR_PLAYER: Rgba = Rgba::rgb(94, 234, 212);
pub const COLOR_BULLET: Rgba = Rgba::rgb(253, 224, 71);
pub const COLOR_GEM: Rgba = Rgba::rgb(74, 222, 128);

pub fn arena_rect() -> Rect {
    Rect::from_center(Vec2::ZERO, ARENA_HALF)
}

/// What kind of enemy is chasing the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Chaser,
    Runner,
    Tank,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 3] = [EnemyKind::Chaser, EnemyKind::Runner, EnemyKind::Tank];

    pub fn radius(self) -> f32 {
        match self {
            EnemyKind::Chaser => 14.0,
            EnemyKind::Runner => 11.0,
            EnemyKind::Tank => 24.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            EnemyKind::Chaser => 95.0,
            EnemyKind::Runner => 165.0,
            EnemyKind::Tank => 58.0,
        }
    }

    pub fn max_hp(self) -> f32 {
        match self {
            EnemyKind::Chaser => 30.0,
            EnemyKind::Runner => 16.0,
            EnemyKind::Tank => 120.0,
        }
    }

    pub fn damage(self) -> f32 {
        match self {
            EnemyKind::Chaser => 9.0,
            EnemyKind::Runner => 6.0,
            EnemyKind::Tank => 16.0,
        }
    }

    pub fn xp(self) -> f32 {
        match self {
            EnemyKind::Chaser => 3.0,
            EnemyKind::Runner => 4.0,
            EnemyKind::Tank => 8.0,
        }
    }

    pub fn color(self) -> Rgba {
        match self {
            EnemyKind::Chaser => Rgba::rgb(239, 68, 68),
            EnemyKind::Runner => Rgba::rgb(250, 204, 21),
            EnemyKind::Tank => Rgba::rgb(168, 85, 247),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Chaser => "chaser",
            EnemyKind::Runner => "runner",
            EnemyKind::Tank => "tank",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub pos: Vec2,
    pub kind: EnemyKind,
    pub hp: f32,
    pub max_hp: f32,
    /// Delay before this enemy can hit the player again.
    pub attack_cooldown: f32,
    /// White flash timer after being hit.
    pub hit_flash: f32,
}

#[derive(Debug, Clone)]
pub struct Bullet {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub life: f32,
    /// Extra enemies this bullet can still pass through.
    pub pierce: u32,
    pub radius: f32,
    /// Enemies already hit, so one bullet never damages the same target twice.
    pub hit: Vec<Entity>,
    pub dead: bool,
}

#[derive(Debug, Clone)]
pub struct Gem {
    pub pos: Vec2,
    pub value: f32,
    pub collected: bool,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub invuln: f32,
    pub fire_timer: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeKind {
    Damage,
    FireRate,
    Multishot,
    Speed,
    MaxHp,
    Pickup,
    Pierce,
}

impl UpgradeKind {
    pub const ALL: [UpgradeKind; 7] = [
        UpgradeKind::Damage,
        UpgradeKind::FireRate,
        UpgradeKind::Multishot,
        UpgradeKind::Speed,
        UpgradeKind::MaxHp,
        UpgradeKind::Pickup,
        UpgradeKind::Pierce,
    ];

    pub fn title(self) -> &'static str {
        match self {
            UpgradeKind::Damage => "Heavy rounds",
            UpgradeKind::FireRate => "Rapid fire",
            UpgradeKind::Multishot => "Split shot",
            UpgradeKind::Speed => "Light feet",
            UpgradeKind::MaxHp => "Reinforced",
            UpgradeKind::Pickup => "Magnet",
            UpgradeKind::Pierce => "Piercing",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            UpgradeKind::Damage => "+25% bullet damage",
            UpgradeKind::FireRate => "+20% fire rate",
            UpgradeKind::Multishot => "+1 projectile",
            UpgradeKind::Speed => "+12% move speed",
            UpgradeKind::MaxHp => "+25 max HP, heal 25",
            UpgradeKind::Pickup => "+40% pickup radius",
            UpgradeKind::Pierce => "+1 pierce",
        }
    }

    pub fn apply(self, upgrades: &mut Upgrades, player: &mut Player) {
        match self {
            UpgradeKind::Damage => upgrades.damage_mult += 0.25,
            UpgradeKind::FireRate => upgrades.fire_rate_mult += 0.2,
            UpgradeKind::Multishot => upgrades.projectile_count += 1,
            UpgradeKind::Speed => upgrades.speed_mult += 0.12,
            UpgradeKind::MaxHp => {
                upgrades.bonus_hp += 25.0;
                player.max_hp += 25.0;
                player.hp = (player.hp + 25.0).min(player.max_hp);
            }
            UpgradeKind::Pickup => upgrades.pickup_mult += 0.4,
            UpgradeKind::Pierce => upgrades.pierce += 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Upgrades {
    pub damage_mult: f32,
    pub fire_rate_mult: f32,
    pub projectile_count: u32,
    pub speed_mult: f32,
    pub pickup_mult: f32,
    pub pierce: u32,
    pub bonus_hp: f32,
}

impl Default for Upgrades {
    fn default() -> Self {
        Upgrades {
            damage_mult: 1.0,
            fire_rate_mult: 1.0,
            projectile_count: 1,
            speed_mult: 1.0,
            pickup_mult: 1.0,
            pierce: 0,
            bonus_hp: 0.0,
        }
    }
}

/// What the simulation is doing right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Playing,
    Paused,
    /// Presenting three upgrade cards; the game waits for a choice.
    LevelUp([UpgradeKind; 3]),
    GameOver,
}

/// One frame of player intent, built by the renderer from keyboard and mouse.
#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub move_dir: Vec2,
    /// Aim point in world coordinates.
    pub aim: Vec2,
    /// `Some(index)` when the player pressed 1/2/3 on a level-up screen.
    pub choose_upgrade: Option<usize>,
    pub restart: bool,
    pub toggle_pause: bool,
}

pub struct Game {
    pub player: Player,
    pub enemies: Slab<Enemy>,
    pub bullets: Vec<Bullet>,
    pub gems: Vec<Gem>,
    pub particles: Particles,
    pub camera: Camera,
    pub rng: Rng,
    pub spatial: SpatialHash,
    pub wave: u32,
    pub wave_timer: f32,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub kills: u32,
    pub elapsed: f32,
    pub state: State,
    pub upgrades: Upgrades,
    pub muzzle_flash: f32,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let mut game = Game {
            player: Player {
                pos: Vec2::ZERO,
                hp: PLAYER_MAX_HP,
                max_hp: PLAYER_MAX_HP,
                invuln: 0.0,
                fire_timer: 0.0,
            },
            enemies: Slab::new(),
            bullets: Vec::new(),
            gems: Vec::new(),
            particles: Particles::new(1500),
            camera: Camera::new(Vec2::new(820.0, 460.0)),
            rng: Rng::new(seed),
            spatial: SpatialHash::new(96.0),
            wave: 0,
            wave_timer: 2.0,
            level: 1,
            xp: 0.0,
            xp_next: 20.0,
            kills: 0,
            elapsed: 0.0,
            state: State::Playing,
            upgrades: Upgrades::default(),
            muzzle_flash: 0.0,
        };
        game.wave = 1;
        game.spawn_wave();
        game
    }

    /// Advance the simulation by one fixed step.
    pub fn update(&mut self, dt: f32, input: &InputState) {
        match self.state.clone() {
            State::GameOver => {
                if input.restart {
                    let seed = self.rng.next_u64();
                    *self = Game::new(seed);
                }
                return;
            }
            State::Paused => {
                if input.toggle_pause {
                    self.state = State::Playing;
                }
                return;
            }
            State::LevelUp(choices) => {
                if let Some(index) = input.choose_upgrade {
                    if index < choices.len() {
                        let kind = choices[index];
                        kind.apply(&mut self.upgrades, &mut self.player);
                        self.state = State::Playing;
                    }
                }
                return;
            }
            State::Playing => {}
        }

        if input.toggle_pause {
            self.state = State::Paused;
            return;
        }

        self.elapsed += dt;
        self.particles.update(dt);
        self.camera.shake.update(dt);
        self.muzzle_flash = (self.muzzle_flash - dt * 6.0).max(0.0);

        self.move_player(dt, input);
        self.camera.follow(self.player.pos, dt, 9.0);

        // Broad phase before movement, so enemies can push each other apart.
        self.rebuild_spatial();
        self.move_enemies(dt);
        self.rebuild_spatial();

        self.shoot(dt, input);
        self.update_bullets(dt);
        self.reap_enemies();
        self.update_gems(dt);
        if !matches!(self.state, State::Playing) {
            // A level-up screen pauses the fight for this frame.
            return;
        }
        self.update_waves(dt);
        self.contact_damage(dt);

        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.state = State::GameOver;
            self.camera.shake.add(0.9);
            self.particles.spawn_burst(
                self.player.pos,
                Burst::new(
                    30,
                    220.0,
                    4.0,
                    0.8,
                    &[COLOR_PLAYER, Rgba::rgb(255, 255, 255)],
                ),
                &mut self.rng,
            );
        }
    }

    fn rebuild_spatial(&mut self) {
        self.spatial.clear();
        for (entity, enemy) in self.enemies.iter() {
            self.spatial.insert(enemy.pos, entity);
        }
    }

    fn move_player(&mut self, dt: f32, input: &InputState) {
        let speed = PLAYER_SPEED * self.upgrades.speed_mult;
        self.player.pos += input.move_dir.normalized() * speed * dt;
        self.player.pos = arena_rect().clamp_point(self.player.pos, PLAYER_RADIUS);
        self.player.invuln = (self.player.invuln - dt).max(0.0);
    }

    fn move_enemies(&mut self, dt: f32) {
        let player_pos = self.player.pos;
        let mut updates: Vec<(Entity, Vec2)> = Vec::with_capacity(self.enemies.len());
        let mut neighbours: Vec<Entity> = Vec::new();

        for (entity, enemy) in self.enemies.iter() {
            let dir = (player_pos - enemy.pos).normalized();
            let mut pos = enemy.pos + dir * enemy.kind.speed() * dt;

            // Keep the crowd from collapsing into one dot.
            self.spatial
                .query_into(pos, enemy.kind.radius() * 1.6, &mut neighbours);
            let mut push = Vec2::ZERO;
            for other in neighbours.iter().copied() {
                if other == entity {
                    continue;
                }
                if let Some(other_enemy) = self.enemies.get(other) {
                    let delta = pos - other_enemy.pos;
                    let distance = delta.len();
                    let min_distance = enemy.kind.radius() + other_enemy.kind.radius();
                    if distance > 1e-3 && distance < min_distance {
                        push += delta.normalized() * ((min_distance - distance) * 2.2);
                    }
                }
            }
            pos += push.clamped(120.0) * dt;
            pos = arena_rect().clamp_point(pos, enemy.kind.radius());
            updates.push((entity, pos));
        }

        for (entity, pos) in updates {
            if let Some(enemy) = self.enemies.get_mut(entity) {
                enemy.pos = pos;
            }
        }
    }

    fn shoot(&mut self, dt: f32, input: &InputState) {
        self.player.fire_timer -= dt;
        if self.player.fire_timer > 0.0 {
            return;
        }
        let aim_dir = (input.aim - self.player.pos).normalized();
        let aim_dir = if aim_dir.len_sq() < 1e-6 {
            Vec2::new(1.0, 0.0)
        } else {
            aim_dir
        };
        self.player.fire_timer = FIRE_INTERVAL / self.upgrades.fire_rate_mult;
        self.muzzle_flash = 1.0;

        let count = self.upgrades.projectile_count.max(1);
        let spread = 0.10;
        for index in 0..count {
            let offset = (index as f32 - (count.saturating_sub(1)) as f32 / 2.0) * spread;
            let dir = aim_dir.rotated(offset);
            self.bullets.push(Bullet {
                pos: self.player.pos + dir * (PLAYER_RADIUS + 6.0),
                vel: dir * BULLET_SPEED,
                damage: BASE_DAMAGE * self.upgrades.damage_mult,
                life: BULLET_LIFE,
                pierce: self.upgrades.pierce,
                radius: BULLET_RADIUS,
                hit: Vec::new(),
                dead: false,
            });
        }
        self.particles.spawn_burst(
            self.player.pos + aim_dir * 20.0,
            Burst::new(3, 90.0, 2.0, 0.15, &[COLOR_BULLET]),
            &mut self.rng,
        );
    }

    fn update_bullets(&mut self, dt: f32) {
        let arena = arena_rect();
        for index in 0..self.bullets.len() {
            let bullet = &mut self.bullets[index];
            bullet.life -= dt;
            bullet.pos += bullet.vel * dt;
            if bullet.life <= 0.0
                || bullet.pos.x < arena.min.x - 200.0
                || bullet.pos.x > arena.max.x + 200.0
                || bullet.pos.y < arena.min.y - 200.0
                || bullet.pos.y > arena.max.y + 200.0
            {
                bullet.dead = true;
                continue;
            }

            let candidates = self.spatial.query(bullet.pos, bullet.radius + 26.0);
            for entity in candidates {
                if bullet.hit.contains(&entity) {
                    continue;
                }
                let damage = bullet.damage;
                let Some(enemy) = self.enemies.get_mut(entity) else {
                    continue;
                };
                if bullet.pos.dist(enemy.pos) > bullet.radius + enemy.kind.radius() {
                    continue;
                }
                enemy.hp -= damage;
                enemy.hit_flash = 0.12;
                bullet.hit.push(entity);
                let hit_pos = enemy.pos;
                let color = enemy.kind.color();
                if bullet.pierce == 0 {
                    bullet.dead = true;
                } else {
                    bullet.pierce -= 1;
                }
                self.particles.spawn_burst(
                    hit_pos,
                    Burst::new(4, 140.0, 2.2, 0.22, &[color, Rgba::rgb(255, 255, 255)]),
                    &mut self.rng,
                );
                if bullet.dead {
                    break;
                }
            }
        }
        self.bullets.retain(|bullet| !bullet.dead);
    }

    fn reap_enemies(&mut self) {
        let mut dead: Vec<(Entity, Vec2, EnemyKind)> = Vec::new();
        for (entity, enemy) in self.enemies.iter() {
            if enemy.hp <= 0.0 {
                dead.push((entity, enemy.pos, enemy.kind));
            }
        }
        for (entity, pos, kind) in dead {
            self.enemies.remove(entity);
            self.kills += 1;
            self.gems.push(Gem {
                pos,
                value: kind.xp(),
                collected: false,
            });
            self.particles.spawn_burst(
                pos,
                Burst::new(
                    12,
                    170.0,
                    3.0,
                    0.45,
                    &[kind.color(), Rgba::rgb(255, 255, 255)],
                ),
                &mut self.rng,
            );
        }
    }

    fn update_gems(&mut self, dt: f32) {
        let pickup_radius = 140.0 * self.upgrades.pickup_mult;
        let mut gained = 0.0;
        for index in 0..self.gems.len() {
            let to_player = self.player.pos - self.gems[index].pos;
            let distance = to_player.len();
            if distance < pickup_radius && distance > 1e-3 {
                let step = (320.0 * dt).min(distance);
                self.gems[index].pos += to_player.normalized() * step;
            }
            if distance < PLAYER_RADIUS + 8.0 {
                gained += self.gems[index].value;
                self.gems[index].collected = true;
            }
        }
        self.gems.retain(|gem| !gem.collected);
        if gained > 0.0 {
            self.xp += gained;
            if self.xp >= self.xp_next {
                self.level_up();
            }
        }
    }

    fn level_up(&mut self) {
        self.xp -= self.xp_next;
        self.xp = self.xp.max(0.0);
        self.xp_next = self.xp_next * 1.32 + 4.0;
        self.level += 1;
        self.state = State::LevelUp(self.roll_choices());
    }

    fn roll_choices(&mut self) -> [UpgradeKind; 3] {
        let mut pool = UpgradeKind::ALL;
        self.rng.shuffle(&mut pool);
        [pool[0], pool[1], pool[2]]
    }

    fn update_waves(&mut self, dt: f32) {
        self.wave_timer -= dt;
        if self.wave_timer <= 0.0 {
            self.wave += 1;
            self.spawn_wave();
            self.wave_timer = (14.0 - self.wave as f32 * 0.6).max(6.0);
        }
    }

    fn spawn_wave(&mut self) {
        let count = (4 + self.wave * 2).min(40) as usize;
        let hp_scale = 1.0 + (self.wave.saturating_sub(1)) as f32 * 0.12;
        for _ in 0..count {
            let angle = self.rng.range_f32(0.0, std::f32::consts::TAU);
            let distance = self.rng.range_f32(560.0, 900.0);
            let pos = arena_rect()
                .clamp_point(self.player.pos + Vec2::from_angle(angle) * distance, 30.0);
            let kind = if self.wave >= 4 && self.rng.chance(0.15) {
                EnemyKind::Tank
            } else if self.wave >= 2 && self.rng.chance(0.3) {
                EnemyKind::Runner
            } else {
                EnemyKind::Chaser
            };
            let max_hp = kind.max_hp() * hp_scale;
            self.enemies.insert(Enemy {
                pos,
                kind,
                hp: max_hp,
                max_hp,
                attack_cooldown: 0.0,
                hit_flash: 0.0,
            });
        }
    }

    fn contact_damage(&mut self, dt: f32) {
        for enemy in self.enemies.values_mut() {
            enemy.attack_cooldown = (enemy.attack_cooldown - dt).max(0.0);
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
        }

        if self.player.invuln > 0.0 {
            return;
        }

        let mut attacker = None;
        for (entity, enemy) in self.enemies.iter() {
            let touch_distance = PLAYER_RADIUS + enemy.kind.radius();
            if enemy.attack_cooldown <= 0.0 && self.player.pos.dist(enemy.pos) < touch_distance {
                attacker = Some((entity, enemy.kind.damage()));
                break;
            }
        }

        let Some((entity, damage)) = attacker else {
            return;
        };
        if let Some(enemy) = self.enemies.get_mut(entity) {
            enemy.attack_cooldown = 1.2;
        }
        self.player.hp -= damage;
        self.player.invuln = INVULN_TIME;
        self.camera.shake.add(0.55);
        let pos = self.player.pos;
        self.particles.spawn_burst(
            pos,
            Burst::new(8, 150.0, 2.5, 0.35, &[Rgba::rgb(239, 68, 68)]),
            &mut self.rng,
        );
    }

    /// Convenience for the HUD: distance the player can still move before the
    /// arena edge stops them.
    pub fn hp_fraction(&self) -> f32 {
        if self.player.max_hp <= 0.0 {
            0.0
        } else {
            clamp(self.player.hp / self.player.max_hp, 0.0, 1.0)
        }
    }

    pub fn xp_fraction(&self) -> f32 {
        if self.xp_next <= 0.0 {
            0.0
        } else {
            clamp(self.xp / self.xp_next, 0.0, 1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle_input() -> InputState {
        InputState {
            move_dir: Vec2::ZERO,
            // Aim straight down so stray bullets never hit the test enemy at +X.
            aim: Vec2::new(0.0, 9999.0),
            choose_upgrade: None,
            restart: false,
            toggle_pause: false,
        }
    }

    #[test]
    fn new_game_is_playing_with_full_hp_and_first_wave() {
        let game = Game::new(1);
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.player.hp, PLAYER_MAX_HP);
        assert_eq!(game.wave, 1);
        assert!(game.enemies.len() >= 6, "first wave should spawn enemies");
    }

    #[test]
    fn enemies_chase_the_player() {
        let mut game = Game::new(2);
        game.enemies.clear();
        let far = Vec2::new(500.0, 0.0);
        let entity = game.enemies.insert(Enemy {
            pos: far,
            kind: EnemyKind::Chaser,
            hp: 30.0,
            max_hp: 30.0,
            attack_cooldown: 0.0,
            hit_flash: 0.0,
        });
        let before = game.enemies.get(entity).unwrap().pos.dist(Vec2::ZERO);
        for _ in 0..60 {
            game.update(1.0 / 60.0, &idle_input());
        }
        let after = game.enemies.get(entity).unwrap().pos.dist(Vec2::ZERO);
        assert!(
            after < before,
            "enemy should move towards the player: {before} -> {after}"
        );
    }

    #[test]
    fn bullet_kills_enemy_and_drops_a_gem() {
        let mut game = Game::new(3);
        game.enemies.clear();
        let near = Vec2::new(60.0, 0.0);
        game.enemies.insert(Enemy {
            pos: near,
            kind: EnemyKind::Chaser,
            hp: 5.0,
            max_hp: 30.0,
            attack_cooldown: 0.0,
            hit_flash: 0.0,
        });
        game.rebuild_spatial();
        game.bullets.push(Bullet {
            pos: near,
            vel: Vec2::ZERO,
            damage: 10.0,
            life: 1.0,
            pierce: 0,
            radius: BULLET_RADIUS,
            hit: Vec::new(),
            dead: false,
        });
        game.update_bullets(1.0 / 60.0);
        game.reap_enemies();
        assert_eq!(game.kills, 1);
        assert!(game.enemies.is_empty());
        assert_eq!(game.gems.len(), 1);
        assert_eq!(game.gems[0].value, EnemyKind::Chaser.xp());
    }

    #[test]
    fn collecting_xp_triggers_level_up_with_three_choices() {
        let mut game = Game::new(4);
        game.enemies.clear();
        game.xp = game.xp_next - 1.0;
        game.gems.push(Gem {
            pos: game.player.pos,
            value: 10.0,
            collected: false,
        });
        game.update(1.0 / 60.0, &idle_input());
        match game.state {
            State::LevelUp(choices) => {
                assert_eq!(choices.len(), 3);
                assert_ne!(choices[0], choices[1]);
                assert_ne!(choices[1], choices[2]);
                assert_ne!(choices[0], choices[2]);
            }
            other => panic!("expected level up, got {other:?}"),
        }
        assert_eq!(game.level, 2);
    }

    #[test]
    fn choosing_upgrade_resumes_and_applies_bonus() {
        let mut game = Game::new(5);
        let before = game.upgrades.damage_mult;
        game.state = State::LevelUp([UpgradeKind::Damage, UpgradeKind::Speed, UpgradeKind::MaxHp]);
        let input = InputState {
            choose_upgrade: Some(0),
            ..idle_input()
        };
        game.update(1.0 / 60.0, &input);
        assert_eq!(game.state, State::Playing);
        assert!(game.upgrades.damage_mult > before);
    }

    #[test]
    fn player_death_switches_to_game_over_and_restart_works() {
        let mut game = Game::new(6);
        game.player.hp = 0.5;
        game.player.invuln = 0.0;
        game.enemies.clear();
        game.enemies.insert(Enemy {
            pos: game.player.pos,
            kind: EnemyKind::Chaser,
            hp: 30.0,
            max_hp: 30.0,
            attack_cooldown: 0.0,
            hit_flash: 0.0,
        });
        game.update(1.0 / 60.0, &idle_input());
        assert_eq!(game.state, State::GameOver);

        let restart = InputState {
            restart: true,
            ..idle_input()
        };
        game.update(1.0 / 60.0, &restart);
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.player.hp, PLAYER_MAX_HP);
    }

    #[test]
    fn waves_escalate_over_time() {
        let mut game = Game::new(7);
        let wave_before = game.wave;
        let enemies_before = game.enemies.len();
        game.wave_timer = 0.001;
        game.update(1.0 / 60.0, &idle_input());
        assert!(game.wave > wave_before);
        assert!(game.enemies.len() > enemies_before);
    }

    #[test]
    fn pause_stops_simulation() {
        let mut game = Game::new(8);
        let elapsed = game.elapsed;
        let pause = InputState {
            toggle_pause: true,
            ..idle_input()
        };
        game.update(1.0 / 60.0, &pause);
        assert_eq!(game.state, State::Paused);
        game.update(1.0 / 60.0, &idle_input());
        assert_eq!(game.elapsed, elapsed, "paused game must not advance");

        game.update(1.0 / 60.0, &pause);
        assert_eq!(game.state, State::Playing);
    }

    #[test]
    fn player_stays_inside_arena() {
        let mut game = Game::new(9);
        game.enemies.clear();
        let run = InputState {
            move_dir: Vec2::new(10.0, 10.0),
            ..idle_input()
        };
        for _ in 0..600 {
            game.update(1.0 / 60.0, &run);
        }
        assert!(arena_rect().contains_point(game.player.pos));
        assert!(!game.player.pos.x.is_nan());
        assert!(!game.player.pos.y.is_nan());
    }
}
