//! Рендер, меню и платформенная обвязка — единственный файл, знающий macroquad.
//!
//! Экраны: главное меню входа, профиль игрока, выбор героя, мастерская,
//! забег, итоги. Симуляция шагается фиксированным шагом 60 Гц и рисуется каждый кадр.

use arena::biomes;
use arena::bot::Bot;
use arena::characters::CharacterKind;
use arena::codex::{self, CodexTab};
use arena::game::{
    Choice, Difficulty, EliteAffix, Enemy, EnemyKind, Game, GameEvent, InputState, PickupKind,
    RunMutator, State, Stats, Weapon, WeaponKind, ARENA_HALF, COLOR_COIN, COLOR_GEM, COLOR_PLAYER,
    PLAYER_RADIUS, WAVES_TO_WIN,
};
use arena::gear::{GearKind, ItemRarity};
use arena::math::{Rgba, Vec2};
use arena::menu;
use arena::meta::{Achievement, MetaProgress, MetaUpgrade, WEAPON_MAX_LEVEL};
use arena::profile::{ProfileSummary, TROPHY_NAMES};
use arena::rng::Rng;
use arena::run_save::RunCheckpoint;
use arena::time::FixedTimestep;
use arena::tutorial::TutorialState;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude as mq;
use macroquad::text::{load_ttf_font_from_bytes, set_default_font};
use std::io::Write;

const STEP: f32 = 1.0 / 60.0;

fn window_conf() -> mq::Conf {
    let fullscreen = std::env::var("ARENA_FULLSCREEN")
        .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE"))
        .unwrap_or(false);
    let capture_mode = std::env::var("ARENA_CAPTURE_PATH").is_ok();
    let window_width = std::env::var("ARENA_WINDOW_WIDTH")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(1920)
        .clamp(640, 7680);
    let window_height = std::env::var("ARENA_WINDOW_HEIGHT")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(1080)
        .clamp(480, 4320);
    mq::Conf {
        window_title: "Arena Survivor 8.0.0: V8 Final".to_owned(),
        // Обычный режим — 1920x1080; capture/perf могут запросить 2560/3840.
        window_width,
        window_height,
        fullscreen,
        // Для точного framebuffer-захвата нужен физический размер, без DPI-масштаба.
        high_dpi: !capture_mode,
        window_resizable: !fullscreen && !capture_mode,
        ..Default::default()
    }
}

fn offscreen_size() -> Option<(u32, u32)> {
    let width = std::env::var("ARENA_OFFSCREEN_WIDTH")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())?;
    let height = std::env::var("ARENA_OFFSCREEN_HEIGHT")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())?;
    Some((width.clamp(640, 7680), height.clamp(480, 4320)))
}

/// Все звуки загружаются из процедурных WAV-байтов при старте.
#[derive(Default)]
struct SoundBank {
    shoot: Option<Sound>,
    hit: Option<Sound>,
    kill: Option<Sound>,
    pickup: Option<Sound>,
    coin: Option<Sound>,
    level_up: Option<Sound>,
    evolve: Option<Sound>,
    hurt: Option<Sound>,
    boss: Option<Sound>,
    phase_two: Option<Sound>,
    chest: Option<Sound>,
    bomb: Option<Sound>,
    reroll: Option<Sound>,
    dash: Option<Sound>,
    victory: Option<Sound>,
    game_over: Option<Sound>,
    music: Option<Sound>,
}

#[derive(Default)]
struct SoundCooldowns {
    shoot: f32,
    hit: f32,
    kill: f32,
    pickup: f32,
    coin: f32,
}

impl SoundBank {
    async fn load() -> SoundBank {
        SoundBank {
            shoot: load_sound_from_bytes(&arena::audio::shoot()).await.ok(),
            hit: load_sound_from_bytes(&arena::audio::hit()).await.ok(),
            kill: load_sound_from_bytes(&arena::audio::kill()).await.ok(),
            pickup: load_sound_from_bytes(&arena::audio::pickup()).await.ok(),
            coin: load_sound_from_bytes(&arena::audio::coin()).await.ok(),
            level_up: load_sound_from_bytes(&arena::audio::level_up()).await.ok(),
            evolve: load_sound_from_bytes(&arena::audio::evolve()).await.ok(),
            hurt: load_sound_from_bytes(&arena::audio::hurt()).await.ok(),
            boss: load_sound_from_bytes(&arena::audio::boss()).await.ok(),
            phase_two: load_sound_from_bytes(&arena::audio::phase_two()).await.ok(),
            chest: load_sound_from_bytes(&arena::audio::chest()).await.ok(),
            bomb: load_sound_from_bytes(&arena::audio::bomb()).await.ok(),
            reroll: load_sound_from_bytes(&arena::audio::reroll()).await.ok(),
            dash: load_sound_from_bytes(&arena::audio::dash()).await.ok(),
            victory: load_sound_from_bytes(&arena::audio::victory()).await.ok(),
            game_over: load_sound_from_bytes(&arena::audio::game_over()).await.ok(),
            music: load_sound_from_bytes(&arena::audio::music()).await.ok(),
        }
    }

    fn play(&self, sound: Option<&Sound>, muted: bool, volume: f32) {
        if muted {
            return;
        }
        if let Some(sound) = sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    /// Реакция на игровые события; частые звуки придушены кулдаунами.
    fn handle(&self, event: GameEvent, muted: bool, cooldowns: &mut SoundCooldowns) {
        match event {
            GameEvent::Shoot if cooldowns.shoot <= 0.0 => {
                self.play(self.shoot.as_ref(), muted, 0.35);
                cooldowns.shoot = 0.06;
            }
            GameEvent::Hit if cooldowns.hit <= 0.0 => {
                self.play(self.hit.as_ref(), muted, 0.30);
                cooldowns.hit = 0.03;
            }
            GameEvent::Kill if cooldowns.kill <= 0.0 => {
                self.play(self.kill.as_ref(), muted, 0.35);
                cooldowns.kill = 0.06;
            }
            GameEvent::Pickup if cooldowns.pickup <= 0.0 => {
                self.play(self.pickup.as_ref(), muted, 0.30);
                cooldowns.pickup = 0.04;
            }
            GameEvent::Coin if cooldowns.coin <= 0.0 => {
                self.play(self.coin.as_ref(), muted, 0.35);
                cooldowns.coin = 0.05;
            }
            GameEvent::LevelUp => self.play(self.level_up.as_ref(), muted, 0.6),
            GameEvent::Evolve => self.play(self.evolve.as_ref(), muted, 0.7),
            GameEvent::Hurt => self.play(self.hurt.as_ref(), muted, 0.6),
            GameEvent::BossSpawn => self.play(self.boss.as_ref(), muted, 0.7),
            GameEvent::BossEnrage => self.play(self.phase_two.as_ref(), muted, 0.7),
            GameEvent::Chest => self.play(self.chest.as_ref(), muted, 0.6),
            GameEvent::Bomb => self.play(self.bomb.as_ref(), muted, 0.7),
            GameEvent::Reroll => self.play(self.reroll.as_ref(), muted, 0.5),
            GameEvent::Dash => self.play(self.dash.as_ref(), muted, 0.5),
            GameEvent::Victory => self.play(self.victory.as_ref(), muted, 0.8),
            GameEvent::Defeat => self.play(self.game_over.as_ref(), muted, 0.8),
            _ => {}
        }
    }

    fn start_music(&self, muted: bool, music_on: bool) {
        if muted || !music_on {
            return;
        }
        if let Some(music) = &self.music {
            play_sound(
                music,
                PlaySoundParams {
                    looped: true,
                    volume: 0.28,
                },
            );
        }
    }

    fn stop_music(&self) {
        if let Some(music) = &self.music {
            stop_sound(music);
        }
    }

    fn restart_music(&self, muted: bool, music_on: bool) {
        self.stop_music();
        self.start_music(muted, music_on);
    }

    fn tick(&self, dt: f32, cooldowns: &mut SoundCooldowns) {
        let _ = self;
        cooldowns.shoot = (cooldowns.shoot - dt).max(0.0);
        cooldowns.hit = (cooldowns.hit - dt).max(0.0);
        cooldowns.kill = (cooldowns.kill - dt).max(0.0);
        cooldowns.pickup = (cooldowns.pickup - dt).max(0.0);
        cooldowns.coin = (cooldowns.coin - dt).max(0.0);
    }
}

/// Ставим системный шрифт с кириллицей вместо ASCII-шрифта macroquad.
fn install_cyrillic_font() {
    let candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
                set_default_font(font);
                return;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuOrigin {
    Main,
    Title,
}

enum Screen {
    MainMenu {
        selected: usize,
    },
    Title {
        selected: usize,
        difficulty: Difficulty,
    },
    MetaShop {
        message: String,
        origin: MenuOrigin,
    },
    Profile {
        origin: MenuOrigin,
    },
    Loadout {
        selected: usize,
        slot: usize,
        page: usize,
        gear_cursor: usize,
        difficulty: Difficulty,
        origin: MenuOrigin,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeaveTarget {
    Menu,
    Profile,
}

#[macroquad::main(window_conf)]
async fn main() {
    install_cyrillic_font();

    let save_path = MetaProgress::default_path();
    let run_save_path = save_path
        .as_ref()
        .map(|path| path.with_file_name("run.txt"));
    let mut checkpoint = run_save_path
        .as_ref()
        .and_then(|path| RunCheckpoint::load(path));
    let mut checkpoint_saved_wave: Option<u32> = None;
    let mut meta = save_path
        .as_ref()
        .map(|path| MetaProgress::load(path))
        .unwrap_or_default();
    let mut saved_difficulty = Difficulty::from_index(meta.difficulty as usize);
    let mut saved_mutator = RunMutator::Standard;

    let mut screen = Screen::MainMenu { selected: 0 };
    let mut run: Option<Game> = None;
    let mut run_banked = false;
    let mut clock = FixedTimestep::new(STEP as f64, 5);
    let mut last = mq::get_time();
    let bank = SoundBank::load().await;
    let mut muted = meta.muted;
    let mut visual_quality = arena::visual::Quality::from_index(meta.visual_quality as usize);
    let mut run_target: Option<(u32, u32, mq::RenderTarget)> = None;
    let offscreen = offscreen_size();
    let offscreen_target = offscreen.map(|(width, height)| {
        let target = mq::render_target(width, height);
        target.texture.set_filter(mq::FilterMode::Linear);
        (width, height, target)
    });
    let mut cooldowns = SoundCooldowns::default();
    let mut toasts: Vec<(String, f32)> = Vec::new();
    let mut fullscreen = false;
    let mut profiler_on = false;
    let mut profile_tab: usize = 0;
    let mut tutorial = TutorialState::new(meta.tutorial_seen);
    let mut codex_tab = CodexTab::ALL[0];
    let mut codex_selected: usize = 0;
    let mut codex_scroll: usize = 0;
    // Разовые нажатия копятся до первого шага симуляции: на 144 Гц в большинстве
    // кадров 0 шагов, и нажатие иначе просто терялось.
    let mut pending_edges = InputState::default();
    let mut profiler_update_ms = 0.0f32;
    let mut profiler_draw_ms = 0.0f32;
    let demo_mode = parse_demo();
    let perf_mode = demo_mode.as_deref() == Some("perf");
    let mut perf_elapsed = 0.0f32;
    let mut perf_bucket_elapsed = 0.0f32;
    let mut perf_bucket_min = f32::INFINITY;
    let mut perf_bucket_max = 0.0f32;
    let mut perf_bucket_frames = 0u32;
    let mut perf_log = if perf_mode {
        let path =
            std::env::var("ARENA_PERF_LOG").unwrap_or_else(|_| "arena-performance.csv".to_string());
        std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(path)
            .ok()
    } else {
        None
    };
    if let Some(log) = perf_log.as_mut() {
        let _ = writeln!(
            log,
            "elapsed_seconds,bucket_seconds,frame_count,fps_avg,fps_min,fps_max,frame_ms_avg,update_ms,draw_ms,enemies,bosses,quality,width,height"
        );
    }
    let capture_path = std::env::var("ARENA_CAPTURE_PATH").ok();
    let capture_delay: u32 = std::env::var("ARENA_CAPTURE_DELAY")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(75)
        .max(1);
    let mut captured = false;
    let mut capture_frames = 0u32;
    let mut music_on = true;
    let mut frozen_demo = false;
    bank.start_music(muted, music_on);

    // Демо-режим для скриншотов и QA: сразу открывает нужный экран.
    if let Some(demo) = demo_mode.clone() {
        match demo.as_str() {
            "menu" => {
                screen = Screen::MainMenu { selected: 0 };
            }
            "profile" => {
                meta.gold = 480;
                meta.levels = [2, 1, 3, 0, 1, 0, 2, 1, 0, 0];
                meta.records.best_wave = 9;
                meta.records.best_kills = 137;
                meta.records.best_level = 7;
                meta.records.runs = 5;
                meta.achievements[Achievement::Wave10.index()] = true;
                meta.achievements[Achievement::Kills100.index()] = true;
                meta.secret_boss_mask = 0b01;
                screen = Screen::Profile {
                    origin: MenuOrigin::Main,
                };
            }
            "title" => {
                screen = Screen::Title {
                    selected: 0,
                    difficulty: saved_difficulty,
                };
            }
            "loadout" => {
                screen = Screen::Loadout {
                    selected: 0,
                    slot: 0,
                    page: 0,
                    gear_cursor: 0,
                    difficulty: saved_difficulty,
                    origin: MenuOrigin::Title,
                };
            }
            "perf" => {
                let mut game = Game::new_with_difficulty(
                    CharacterKind::ALL[0],
                    &meta,
                    Difficulty::Normal,
                    0x8_0F1_A11,
                );
                game.wave = 48;
                game.wave_timer = 3600.0;
                game.player.hp = 1_000_000.0;
                game.player.max_hp = 1_000_000.0;
                let kinds = [
                    EnemyKind::Chaser,
                    EnemyKind::Runner,
                    EnemyKind::Tank,
                    EnemyKind::Elite,
                    EnemyKind::EmberHound,
                    EnemyKind::BriarGuard,
                    EnemyKind::FrostWisp,
                    EnemyKind::RiftStalker,
                    EnemyKind::ArchiveSentinel,
                    EnemyKind::CrimsonDuelist,
                ];
                for index in 0..110 {
                    let angle = index as f32 * std::f32::consts::TAU / 110.0;
                    let radius = 220.0 + (index % 5) as f32 * 34.0;
                    let position = Vec2::new(angle.cos() * radius, angle.sin() * radius);
                    let kind = kinds[index % kinds.len()];
                    let mut enemy = Enemy::new(kind, position, 1.0, 0.15, 1.0);
                    enemy.hp = 1_000_000.0;
                    enemy.max_hp = 1_000_000.0;
                    game.enemies.insert(enemy);
                }
                let boss_id = game.enemies.insert(Enemy::new(
                    EnemyKind::Boss,
                    Vec2::new(0.0, -380.0),
                    1.0,
                    0.0,
                    1.0,
                ));
                if let Some(boss) = game.enemies.get_mut(boss_id) {
                    boss.boss_archetype = Some(arena::bosses::BossArchetype::ALL[0]);
                    boss.boss_phase = 3;
                    boss.enraged = true;
                    boss.hp = 1_000_000.0;
                    boss.max_hp = 1_000_000.0;
                }
                game.boss = Some(boss_id);
                game.final_boss = true;
                run = Some(game);
                run_banked = true;
                visual_quality = arena::visual::Quality::Ultra;
                meta.visual_quality = visual_quality.index() as u8;
            }
            "curse" => {
                let character = CharacterKind::ALL[0];
                let mut game =
                    Game::new_with_difficulty(character, &meta, Difficulty::Cursed, 20261212);
                game.curse_stacks = 3;
                simulate(&mut game, &meta, "run");
                run = Some(game);
                run_banked = true;
            }
            "crystal" | "storm" => {
                let character = CharacterKind::ALL[0];
                let mut game =
                    Game::new_with_difficulty(character, &meta, Difficulty::Normal, 20261211);
                game.wave = if demo == "crystal" { 25 } else { 29 };
                game.wave_timer = 60.0;
                let biome = biomes::for_wave(game.wave);
                game.realm_trial = arena::trials::RealmTrial::for_biome(biome.kind);
                game.secret_room = arena::secret_rooms::SecretRoom::for_biome(biome.kind);
                simulate(&mut game, &meta, "run");
                run = Some(game);
                run_banked = true;
            }
            "meta" => {
                meta.gold = 480;
                meta.levels = [2, 1, 3, 0, 1, 0, 2, 1, 0, 0];
                meta.records.best_wave = 9;
                meta.records.best_kills = 137;
                meta.achievements[Achievement::Wave10.index()] = true;
                meta.achievements[Achievement::Kills100.index()] = true;
                screen = Screen::MetaShop {
                    message: "демо-магазин".to_string(),
                    origin: MenuOrigin::Title,
                };
            }
            "weapons" => {
                let character = CharacterKind::ALL[0];
                let mut game =
                    Game::new_with_difficulty(character, &meta, Difficulty::Cursed, 20261210);
                for kind in WeaponKind::ALL {
                    if let Some(weapon) = game.weapons.iter_mut().find(|weapon| weapon.kind == kind)
                    {
                        weapon.level = 5;
                    } else {
                        let mut weapon = Weapon::new(kind);
                        weapon.level = 5;
                        game.weapons.push(weapon);
                    }
                }
                simulate(&mut game, &meta, "run");
                run = Some(game);
                run_banked = true;
            }
            "run" | "levelup" | "boss" | "bossfight" | "hazard" | "gameover" | "victory"
            | "pause" | "endless" => {
                let character = CharacterKind::ALL[0];
                let mut game =
                    Game::new_with_difficulty(character, &meta, Difficulty::Cursed, 20261210);
                simulate(&mut game, &meta, demo.as_str());
                // Кадр с зонами босса должен «замереть»: иначе они взорвутся до захвата.
                frozen_demo = demo == "hazard";
                match demo.as_str() {
                    "pause" => game.state = State::Paused,
                    "victory" | "endless" => {
                        // Демо-кадр: показываем экран победы с правдоподобной статистикой.
                        game.state = State::Victory;
                        game.wave = WAVES_TO_WIN;
                        game.kills = 428;
                        game.elapsed = 297.0;
                        game.level = 12;
                        game.earned_gold = 342;
                        game.boss = None;
                        if demo == "endless" {
                            game.continue_endless();
                            game.player.hp = game.player.max_hp;
                            game.wave_timer = 0.1;
                            simulate(&mut game, &meta, "run");
                            game.state = State::Playing;
                            game.enemies.clear();
                            game.enemy_bullets.clear();
                            game.player.hp = game.player.max_hp;
                        }
                    }
                    _ => {}
                }
                run = Some(game);
                run_banked = true;
            }
            _ => {}
        }
    }

    loop {
        let now = mq::get_time();
        let frame_dt = (now - last).max(0.0);
        last = now;
        let window_size = mq::vec2(mq::screen_width(), mq::screen_height());
        // Логический дизайн всегда 1920x1080; offscreen target может быть 1440p/4K.
        // Camera2D растягивает логические координаты на весь target, поэтому
        // текст и вектор растеризуются в физическом разрешении без апскейла.
        let screen_size = if offscreen.is_some() {
            mq::vec2(1920.0, 1080.0)
        } else {
            window_size
        };
        let target_size = offscreen
            .map(|(width, height)| mq::vec2(width as f32, height as f32))
            .unwrap_or(window_size);
        if visual_quality.render_scale() < 0.999 && offscreen.is_none() {
            let width = (screen_size.x * visual_quality.render_scale())
                .round()
                .max(1.0) as u32;
            let height = (screen_size.y * visual_quality.render_scale())
                .round()
                .max(1.0) as u32;
            let recreate = run_target.as_ref().is_none_or(|(current_w, current_h, _)| {
                *current_w != width || *current_h != height
            });
            if recreate {
                let target = mq::render_target(width, height);
                target.texture.set_filter(mq::FilterMode::Linear);
                run_target = Some((width, height, target));
            }
        } else {
            run_target = None;
        }
        let frame_start = mq::get_time();
        // Забег, начатый в этом кадре (пробелом на титуле), не получает то же нажатие как рывок.
        let had_run = run.is_some();

        if mq::is_key_pressed(mq::KeyCode::F11) {
            fullscreen = !fullscreen;
            mq::set_fullscreen(fullscreen);
        }
        if mq::is_key_pressed(mq::KeyCode::F3) {
            profiler_on = !profiler_on;
        }
        if mq::is_key_pressed(mq::KeyCode::F6) {
            visual_quality = arena::visual::Quality::from_index((visual_quality.index() + 1) % 4);
            meta.visual_quality = visual_quality.index() as u8;
            save_meta(&meta, save_path.as_deref());
            toasts.push((format!("Качество графики: {}", visual_quality.label()), 2.0));
        }
        if mq::is_key_pressed(mq::KeyCode::N) {
            music_on = !music_on;
            bank.restart_music(muted, music_on);
            toasts.push((
                if music_on {
                    "Музыка включена".to_string()
                } else {
                    "Музыка выключена".to_string()
                },
                1.5,
            ));
        }
        if mq::is_key_pressed(mq::KeyCode::M) {
            muted = !muted;
            meta.muted = muted;
            save_meta(&meta, save_path.as_deref());
            bank.restart_music(muted, music_on);
            toasts.push((
                if muted {
                    "Звук выключен".to_string()
                } else {
                    "Звук включён".to_string()
                },
                1.5,
            ));
        }
        let frame_dt_f32 = frame_dt as f32;
        for toast in &mut toasts {
            toast.1 -= frame_dt_f32;
        }
        toasts.retain(|toast| toast.1 > 0.0);
        bank.tick(frame_dt_f32, &mut cooldowns);

        let mut next_screen: Option<Screen> = None;
        match &mut screen {
            Screen::MainMenu { selected } => {
                if mq::is_key_pressed(mq::KeyCode::Up) || mq::is_key_pressed(mq::KeyCode::W) {
                    *selected = menu::step_selection(*selected, -1, menu::MAIN_MENU_OPTIONS.len());
                }
                if mq::is_key_pressed(mq::KeyCode::Down) || mq::is_key_pressed(mq::KeyCode::S) {
                    *selected = menu::step_selection(*selected, 1, menu::MAIN_MENU_OPTIONS.len());
                }
                for (index, key) in [
                    mq::KeyCode::Key1,
                    mq::KeyCode::Key2,
                    mq::KeyCode::Key3,
                    mq::KeyCode::Key4,
                ]
                .iter()
                .enumerate()
                {
                    if mq::is_key_pressed(*key) {
                        *selected = index;
                    }
                }
                let mut activate = pressed_enter();
                if let Some(pointer) = pointer_click() {
                    for (index, rect) in main_menu_rects(screen_size).iter().enumerate() {
                        if rect.contains(pointer) {
                            *selected = index;
                            activate = true;
                        }
                    }
                }
                if activate {
                    match *selected {
                        0 => {
                            screen = Screen::Title {
                                selected: 0,
                                difficulty: saved_difficulty,
                            };
                        }
                        1 => {
                            screen = Screen::Profile {
                                origin: MenuOrigin::Main,
                            };
                        }
                        2 => {
                            screen = Screen::MetaShop {
                                message: String::new(),
                                origin: MenuOrigin::Main,
                            };
                        }
                        _ => {
                            save_meta(&meta, save_path.as_deref());
                            break;
                        }
                    }
                }
            }
            Screen::Title {
                selected,
                difficulty,
            } => {
                if mq::is_key_pressed(mq::KeyCode::Escape) {
                    screen = Screen::MainMenu { selected: 0 };
                } else {
                    if let Some(digit) = pressed_digit() {
                        if digit < CharacterKind::ALL.len()
                            && CharacterKind::ALL[digit].is_unlocked(&meta)
                        {
                            *selected = digit;
                        }
                    }
                    if mq::is_key_pressed(mq::KeyCode::Q) {
                        *difficulty = Difficulty::from_index(
                            (difficulty.index() + Difficulty::ALL.len() - 1)
                                % Difficulty::ALL.len(),
                        );
                        saved_difficulty = *difficulty;
                        meta.difficulty = difficulty.index() as u8;
                        save_meta(&meta, save_path.as_deref());
                    }
                    if mq::is_key_pressed(mq::KeyCode::E) {
                        *difficulty = Difficulty::from_index(
                            (difficulty.index() + 1) % Difficulty::ALL.len(),
                        );
                        saved_difficulty = *difficulty;
                        meta.difficulty = difficulty.index() as u8;
                        save_meta(&meta, save_path.as_deref());
                    }
                    if mq::is_key_pressed(mq::KeyCode::V) {
                        saved_mutator = RunMutator::from_index(
                            (saved_mutator.index() + 1) % RunMutator::ALL.len(),
                        );
                    }
                    if mq::is_key_pressed(mq::KeyCode::D) && run.is_none() {
                        run = Some(Game::new_daily(current_utc_day_key(), &meta));
                        run_banked = false;
                        checkpoint = None;
                        checkpoint_saved_wave = None;
                        if let Some(path) = run_save_path.as_ref() {
                            RunCheckpoint::clear(path);
                        }
                    }
                    if mq::is_key_pressed(mq::KeyCode::C) {
                        if let Some(saved) = checkpoint.take() {
                            run = Some(saved.restore(&meta));
                            run_banked = false;
                            checkpoint_saved_wave = None;
                        }
                    }
                    let mut clicked_action: Option<usize> = None;
                    if let Some(pointer) = pointer_click() {
                        for (index, rect) in hero_card_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer)
                                && CharacterKind::ALL[index].is_unlocked(&meta)
                            {
                                *selected = index;
                            }
                        }
                        for (index, rect) in title_action_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                clicked_action = Some(index);
                            }
                        }
                    }
                    match clicked_action {
                        Some(0) if run.is_none() => {
                            let character = CharacterKind::ALL[*selected];
                            run = Some(Game::new_with_mutator(
                                character,
                                &meta,
                                *difficulty,
                                saved_mutator,
                                next_seed(),
                            ));
                            run_banked = false;
                            checkpoint = None;
                            checkpoint_saved_wave = None;
                            if let Some(path) = run_save_path.as_ref() {
                                RunCheckpoint::clear(path);
                            }
                        }
                        Some(1) if run.is_none() => {
                            run = Some(Game::new_daily(current_utc_day_key(), &meta));
                            run_banked = false;
                            checkpoint = None;
                            checkpoint_saved_wave = None;
                            if let Some(path) = run_save_path.as_ref() {
                                RunCheckpoint::clear(path);
                            }
                        }
                        Some(2) => {
                            next_screen = Some(Screen::Profile {
                                origin: MenuOrigin::Title,
                            });
                        }
                        Some(3) => {
                            next_screen = Some(Screen::MetaShop {
                                message: String::new(),
                                origin: MenuOrigin::Title,
                            });
                        }
                        Some(4) => {
                            next_screen = Some(Screen::Loadout {
                                selected: *selected,
                                slot: 0,
                                page: 0,
                                gear_cursor: 0,
                                difficulty: *difficulty,
                                origin: MenuOrigin::Title,
                            });
                        }
                        Some(5) => {
                            next_screen = Some(Screen::MainMenu { selected: 0 });
                        }
                        _ => {}
                    }
                    if mq::is_key_pressed(mq::KeyCode::P) {
                        screen = Screen::Profile {
                            origin: MenuOrigin::Title,
                        };
                    } else if mq::is_key_pressed(mq::KeyCode::Tab) {
                        screen = Screen::MetaShop {
                            message: String::new(),
                            origin: MenuOrigin::Title,
                        };
                    } else if pressed_enter() && run.is_none() && next_screen.is_none() {
                        let character = CharacterKind::ALL[*selected];
                        run = Some(Game::new_with_mutator(
                            character,
                            &meta,
                            *difficulty,
                            saved_mutator,
                            next_seed(),
                        ));
                        run_banked = false;
                        checkpoint = None;
                        checkpoint_saved_wave = None;
                        if let Some(path) = run_save_path.as_ref() {
                            RunCheckpoint::clear(path);
                        }
                    }
                }
            }
            Screen::Loadout {
                selected,
                slot,
                page,
                gear_cursor,
                difficulty,
                origin,
            } => {
                if mq::is_key_pressed(mq::KeyCode::Escape) {
                    screen = match *origin {
                        MenuOrigin::Main => Screen::MainMenu { selected: 1 },
                        MenuOrigin::Title => Screen::Title {
                            selected: *selected,
                            difficulty: *difficulty,
                        },
                    };
                } else {
                    if let Some(digit) = pressed_digit() {
                        if digit < CharacterKind::ALL.len() {
                            *selected = digit;
                        }
                    }
                    if mq::is_key_pressed(mq::KeyCode::Q) {
                        *slot = 0;
                    }
                    if mq::is_key_pressed(mq::KeyCode::E) {
                        *slot = 1;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Tab) {
                        *page = (*page + 1) % 2;
                        *gear_cursor = 0;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Left) {
                        *gear_cursor = (*gear_cursor + 19) % 20;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Right) {
                        *gear_cursor = (*gear_cursor + 1) % 20;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Up) {
                        *gear_cursor = (*gear_cursor + 16) % 20;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Down) {
                        *gear_cursor = (*gear_cursor + 4) % 20;
                    }
                    let character = CharacterKind::ALL[*selected];
                    if mq::is_key_pressed(mq::KeyCode::Backspace) {
                        match meta.set_loadout_slot(character, *slot, None) {
                            Ok(()) => save_meta(&meta, save_path.as_deref()),
                            Err(error) => toasts.push((error.to_string(), 2.0)),
                        }
                    }
                    if pressed_enter() {
                        let item = GearKind::ALL[*page * 20 + *gear_cursor];
                        match meta.set_loadout_slot(character, *slot, Some(item)) {
                            Ok(()) => {
                                save_meta(&meta, save_path.as_deref());
                                toasts.push((format!("Надето: {}", item.name()), 1.8));
                            }
                            Err(error) => toasts.push((error.to_string(), 2.0)),
                        }
                    }
                    let mouse = mq::mouse_position();
                    let hover_point = Vec2::new(mouse.0, mouse.1);
                    if let Some(index) = loadout_hero_rects(screen_size)
                        .iter()
                        .position(|rect| rect.contains((hover_point.x, hover_point.y)))
                    {
                        *selected = index;
                    }
                    if let Some(index) = loadout_slot_rects(screen_size)
                        .iter()
                        .position(|rect| rect.contains((hover_point.x, hover_point.y)))
                    {
                        *slot = index;
                    }
                    if let Some(index) = loadout_gear_rects(screen_size)
                        .iter()
                        .position(|rect| rect.contains((hover_point.x, hover_point.y)))
                    {
                        *gear_cursor = index;
                    }
                    let mut start_requested = mq::is_key_pressed(mq::KeyCode::F);
                    if let Some(pointer) = pointer_click() {
                        if loadout_start_rect(screen_size).contains(pointer) {
                            start_requested = true;
                        } else {
                            for (index, rect) in loadout_hero_rects(screen_size).iter().enumerate()
                            {
                                if rect.contains(pointer) {
                                    *selected = index;
                                }
                            }
                            for (index, rect) in loadout_slot_rects(screen_size).iter().enumerate()
                            {
                                if rect.contains(pointer) {
                                    *slot = index;
                                }
                            }
                            for (index, rect) in loadout_gear_rects(screen_size).iter().enumerate()
                            {
                                if rect.contains(pointer) {
                                    *gear_cursor = index;
                                    let hero = CharacterKind::ALL[*selected];
                                    let item = GearKind::ALL[*page * 20 + index];
                                    match meta.set_loadout_slot(hero, *slot, Some(item)) {
                                        Ok(()) => {
                                            save_meta(&meta, save_path.as_deref());
                                            toasts.push((format!("Надето: {}", item.name()), 1.8));
                                        }
                                        Err(error) => toasts.push((error.to_string(), 2.0)),
                                    }
                                }
                            }
                        }
                    }
                    if start_requested {
                        let hero = CharacterKind::ALL[*selected];
                        if hero.is_unlocked(&meta) {
                            run = Some(Game::new_with_mutator(
                                hero,
                                &meta,
                                *difficulty,
                                saved_mutator,
                                next_seed(),
                            ));
                            run_banked = false;
                            checkpoint = None;
                            checkpoint_saved_wave = None;
                            if let Some(path) = run_save_path.as_ref() {
                                RunCheckpoint::clear(path);
                            }
                        } else {
                            toasts.push(("этот герой ещё не открыт".to_string(), 2.0));
                        }
                    }
                }
            }
            Screen::MetaShop { message, origin } => {
                if let Some(pointer) = pointer_click() {
                    for (index, rect) in meta_shop_row_rects(screen_size).iter().enumerate() {
                        if rect.contains(pointer) {
                            let upgrade = MetaUpgrade::ALL[index];
                            *message = match meta.buy(upgrade) {
                                Ok(()) => {
                                    save_meta(&meta, save_path.as_deref());
                                    format!("{} улучшена!", upgrade.name())
                                }
                                Err(error) => error,
                            };
                        }
                    }
                }
                if let Some(digit) = pressed_digit() {
                    if digit < MetaUpgrade::ALL.len() {
                        let upgrade = MetaUpgrade::ALL[digit];
                        *message = match meta.buy(upgrade) {
                            Ok(()) => {
                                save_meta(&meta, save_path.as_deref());
                                format!("{} улучшена!", upgrade.name())
                            }
                            Err(error) => error,
                        };
                    }
                }
                if mq::is_key_pressed(mq::KeyCode::Tab)
                    || mq::is_key_pressed(mq::KeyCode::Escape)
                    || pressed_enter()
                {
                    screen = match *origin {
                        MenuOrigin::Main => Screen::MainMenu { selected: 2 },
                        MenuOrigin::Title => Screen::Title {
                            selected: 0,
                            difficulty: saved_difficulty,
                        },
                    };
                }
            }
            Screen::Profile { origin } => {
                if mq::is_key_pressed(mq::KeyCode::C) {
                    profile_tab = 1 - profile_tab;
                }
                if profile_tab == 1 {
                    let entries_len = codex_tab.total_count();
                    if mq::is_key_pressed(mq::KeyCode::Q) || mq::is_key_pressed(mq::KeyCode::Left) {
                        let idx = (codex_tab.index() + 3) % 4;
                        codex_tab = CodexTab::ALL[idx];
                        codex_selected = 0;
                        codex_scroll = 0;
                    } else if mq::is_key_pressed(mq::KeyCode::E)
                        || mq::is_key_pressed(mq::KeyCode::Right)
                    {
                        let idx = (codex_tab.index() + 1) % 4;
                        codex_tab = CodexTab::ALL[idx];
                        codex_selected = 0;
                        codex_scroll = 0;
                    } else if mq::is_key_pressed(mq::KeyCode::Up)
                        || mq::is_key_pressed(mq::KeyCode::W)
                    {
                        codex_selected = codex_selected.saturating_sub(1);
                        if codex_selected < codex_scroll {
                            codex_scroll = codex_selected;
                        }
                    } else if mq::is_key_pressed(mq::KeyCode::Down)
                        || mq::is_key_pressed(mq::KeyCode::S)
                    {
                        if codex_selected + 1 < entries_len {
                            codex_selected += 1;
                        }
                        if codex_selected >= codex_scroll + 10 {
                            codex_scroll = codex_selected.saturating_sub(9);
                        }
                    }
                }
                if let Some(pointer) = pointer_click() {
                    let pointer_pos = mq::vec2(pointer.0, pointer.1);
                    let right_x = screen_size.x * 0.52;
                    let right_w = screen_size.x * 0.42;
                    let top = screen_size.y * 0.13;
                    let tab_w = (right_w - 44.0) * 0.5;
                    let tab0 = mq::Rect::new(right_x + 18.0, top + 8.0, tab_w, 24.0);
                    let tab1 = mq::Rect::new(right_x + 26.0 + tab_w, top + 8.0, tab_w, 24.0);
                    let (back, shop) = profile_action_rects(screen_size);
                    if tab0.contains(pointer_pos) {
                        profile_tab = 0;
                    } else if tab1.contains(pointer_pos) {
                        profile_tab = 1;
                    } else if profile_tab == 1 {
                        let sub_w = (right_w - 36.0 - 18.0) / 4.0;
                        for (idx, tab) in CodexTab::ALL.iter().enumerate() {
                            let sub_r = mq::Rect::new(
                                right_x + 18.0 + idx as f32 * (sub_w + 6.0),
                                top + 40.0,
                                sub_w,
                                22.0,
                            );
                            if sub_r.contains(pointer_pos) {
                                codex_tab = *tab;
                                codex_selected = 0;
                                codex_scroll = 0;
                            }
                        }
                        let entries_len = codex_tab.total_count();
                        for row in 0..10 {
                            let idx = codex_scroll + row;
                            if idx >= entries_len {
                                break;
                            }
                            let row_r = mq::Rect::new(
                                right_x + 18.0,
                                top + 72.0 + row as f32 * 24.0,
                                right_w - 36.0,
                                22.0,
                            );
                            if row_r.contains(pointer_pos) {
                                codex_selected = idx;
                            }
                        }
                    } else if back.contains(pointer) {
                        next_screen = Some(match *origin {
                            MenuOrigin::Main => Screen::MainMenu { selected: 1 },
                            MenuOrigin::Title => Screen::Title {
                                selected: 0,
                                difficulty: saved_difficulty,
                            },
                        });
                    } else if shop.contains(pointer) {
                        next_screen = Some(Screen::MetaShop {
                            message: String::new(),
                            origin: MenuOrigin::Main,
                        });
                    } else {
                        for (index, rect) in profile_weapon_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                let kind = WeaponKind::ALL[index];
                                match meta.upgrade_weapon(kind) {
                                    Ok(()) => {
                                        save_meta(&meta, save_path.as_deref());
                                        toasts.push((
                                            format!(
                                                "{}: мастерство {}/{}",
                                                kind.name(),
                                                meta.weapon_level(kind),
                                                WEAPON_MAX_LEVEL
                                            ),
                                            2.5,
                                        ));
                                    }
                                    Err(error) => toasts.push((error, 2.8)),
                                }
                            }
                        }
                    }
                }
                if let Some(digit) = pressed_digit() {
                    if digit < WeaponKind::ALL.len() {
                        let kind = WeaponKind::ALL[digit];
                        match meta.upgrade_weapon(kind) {
                            Ok(()) => {
                                save_meta(&meta, save_path.as_deref());
                                toasts.push((
                                    format!(
                                        "{}: мастерство {}/{}",
                                        kind.name(),
                                        meta.weapon_level(kind),
                                        WEAPON_MAX_LEVEL
                                    ),
                                    2.5,
                                ));
                            }
                            Err(error) => toasts.push((error, 2.8)),
                        }
                    }
                }
                if mq::is_key_pressed(mq::KeyCode::Escape) || pressed_enter() {
                    screen = match *origin {
                        MenuOrigin::Main => Screen::MainMenu { selected: 1 },
                        MenuOrigin::Title => Screen::Title {
                            selected: 0,
                            difficulty: saved_difficulty,
                        },
                    };
                } else if mq::is_key_pressed(mq::KeyCode::Tab) {
                    screen = Screen::MetaShop {
                        message: String::new(),
                        origin: MenuOrigin::Main,
                    };
                }
            }
        }

        if let Some(next) = next_screen {
            screen = next;
        }

        let mut leave_run: Option<(usize, Difficulty, LeaveTarget)> = None;
        let mut restart_run: Option<(CharacterKind, Difficulty)> = None;
        if let Some(game) = run.as_mut() {
            let input = read_run_input(game, screen_size);
            if had_run && !frozen_demo {
                pending_edges = merge_edges(pending_edges, &input);
            } else {
                pending_edges = InputState::default();
            }
            let steps = if frozen_demo {
                0
            } else {
                clock.advance(frame_dt)
            };
            let mut events: Vec<GameEvent> = Vec::new();
            for step in 0..steps {
                // Разовые нажатия получает только первый шаг кадра, иначе при 2+ шагах
                // «пауза» включилась бы и тут же выключилась.
                let step_input = if step == 0 {
                    InputState {
                        move_dir: input.move_dir,
                        aim: input.aim,
                        ..pending_edges
                    }
                } else {
                    InputState {
                        move_dir: input.move_dir,
                        aim: input.aim,
                        ..InputState::default()
                    }
                };
                game.update(STEP, &step_input, &meta);
                events.extend(game.events.iter().copied());
            }
            if steps > 0 {
                pending_edges = InputState::default();
            }
            for event in events {
                bank.handle(event, muted, &mut cooldowns);
            }
            if matches!(game.state, State::Playing) && !tutorial.is_done() {
                let moved = input.move_dir.len_sq() > 0.01;
                let aimed = input.shoot || input.aim.len_sq() > 0.01;
                let dashed = input.ability || game.dash_timer > 0.0;
                let paused = input.toggle_pause || mq::is_key_pressed(mq::KeyCode::Escape);
                let skip = mq::is_key_pressed(mq::KeyCode::F1);
                if tutorial.update(frame_dt as f32, moved, aimed, dashed, paused, skip) {
                    meta.tutorial_seen = true;
                    save_meta(&meta, save_path.as_deref());
                }
            }

            if matches!(game.state, State::Shop) {
                if checkpoint_saved_wave != Some(game.wave)
                    || input.choose_upgrade.is_some()
                    || input.reroll
                {
                    let saved = RunCheckpoint::capture(game);
                    if let Some(path) = run_save_path.as_ref() {
                        let _ = saved.save(path);
                    }
                    checkpoint = Some(saved);
                    checkpoint_saved_wave = Some(game.wave);
                }
            } else if checkpoint_saved_wave.is_some() {
                if let Some(path) = run_save_path.as_ref() {
                    RunCheckpoint::clear(path);
                }
                checkpoint = None;
                checkpoint_saved_wave = None;
            }

            if matches!(game.state, State::Paused) {
                let pause_buttons = pause_action_rects(screen_size);
                let pointer = pointer_click();
                let clicked = |index: usize| {
                    pointer
                        .map(|position| pause_buttons[index].contains(position))
                        .unwrap_or(false)
                };
                if mq::is_key_pressed(mq::KeyCode::R) || clicked(1) {
                    restart_run = Some((game.character, game.difficulty));
                }
                if clicked(0) {
                    game.state = State::Playing;
                }
                let leave_to = if mq::is_key_pressed(mq::KeyCode::Q) || clicked(2) {
                    Some(LeaveTarget::Profile)
                } else if mq::is_key_pressed(mq::KeyCode::E) || clicked(3) {
                    Some(LeaveTarget::Menu)
                } else {
                    None
                };
                if let Some(target) = leave_to {
                    meta.gold += game.gold_earned();
                    let trophies = meta.unlock_secret_bosses(game.secret_boss_mask);
                    if trophies > 0 {
                        toasts.push((
                            format!("ТАЙНЫЕ ТРОФЕИ: открыто {} постоянных бонуса", trophies),
                            4.5,
                        ));
                    }
                    save_meta(&meta, save_path.as_deref());
                    run_banked = true;
                    leave_run = Some((game.character.index(), game.difficulty, target));
                }
            }
            if matches!(game.state, State::Victory) && mq::is_key_pressed(mq::KeyCode::C) {
                game.continue_endless();
            }

            let finished = matches!(game.state, State::GameOver | State::Victory);
            if finished && !run_banked {
                if let Some(path) = run_save_path.as_ref() {
                    RunCheckpoint::clear(path);
                }
                checkpoint = None;
                checkpoint_saved_wave = None;
                meta.gold += game.gold_earned();
                let trophies = meta.unlock_secret_bosses(game.secret_boss_mask);
                if trophies > 0 {
                    toasts.push((
                        format!("ТАЙНЫЕ ТРОФЕИ: открыто {} постоянных бонуса", trophies),
                        4.5,
                    ));
                }
                meta.records.consider(
                    game.wave,
                    game.kills,
                    game.elapsed as u32,
                    game.level,
                    game.gold_earned(),
                );
                meta.record_weapon_damage(&game.weapon_damage);
                for w in 1..=game.wave.max(1) {
                    meta.discover_biome(biomes::for_wave(w).kind);
                }
                for w in (3..=game.wave).step_by(3) {
                    let boss = if matches!(w, 24 | 30) {
                        arena::bosses::BossArchetype::for_wave(w)
                    } else {
                        arena::bosses::BossArchetype::for_biome(biomes::for_wave(w).kind)
                    };
                    meta.discover_boss(boss);
                }
                for &relic in &game.relics {
                    meta.discover_relic(relic);
                }
                for &gear in &game.gear {
                    meta.discover_gear(gear);
                }
                if let Some(day) = game.daily_day {
                    let daily_bonus =
                        meta.complete_daily(day, game.wave, matches!(game.state, State::Victory));
                    if daily_bonus > 0 {
                        toasts.push((format!("ЕЖЕДНЕВНЫЙ ЗАБЕГ: +{} золота", daily_bonus), 4.5));
                    }
                }
                let victory = matches!(game.state, State::Victory);
                let newly = meta.evaluate_achievements(
                    victory,
                    game.wave,
                    game.kills,
                    game.has_evolved_weapon(),
                    game.boss_kills,
                    game.relics.len(),
                );
                for achievement in newly {
                    toasts.push((format!("Достижение: {}", achievement.name()), 4.0));
                }
                let long_term = meta.evaluate_long_term_achievements(
                    victory,
                    game.difficulty.index() as u8,
                    game.boss_kills,
                    game.active_fusions().len(),
                    game.gear_quality.iter().any(|quality| *quality >= 3),
                );
                for achievement in long_term {
                    toasts.push((format!("ДОЛГОСРОЧНАЯ ЦЕЛЬ: {}", achievement.name()), 4.5));
                }
                let endgame = meta.evaluate_endgame_achievements(&arena::meta::EndgameStats {
                    victory,
                    wave: game.wave,
                    mutator_active: game.mutator != RunMutator::Standard,
                    is_chronomancer: game.character == CharacterKind::Chronomancer,
                    relic_count: game.relics.len(),
                    kills: game.kills,
                    boss_kills: game.boss_kills,
                });
                for achievement in endgame {
                    toasts.push((format!("ЭНДШПИЛЬ: {}", achievement.name()), 4.5));
                }
                save_meta(&meta, save_path.as_deref());
                run_banked = true;
            }
            if finished {
                if let Some(pointer) = pointer_click() {
                    let (menu, profile, again) = end_action_rects(screen_size);
                    if menu.contains(pointer) {
                        leave_run =
                            Some((game.character.index(), game.difficulty, LeaveTarget::Menu));
                    } else if profile.contains(pointer) {
                        leave_run = Some((
                            game.character.index(),
                            game.difficulty,
                            LeaveTarget::Profile,
                        ));
                    } else if again.contains(pointer) {
                        restart_run = Some((game.character, game.difficulty));
                    }
                }
            }
            if finished && leave_run.is_none() && restart_run.is_none() {
                if mq::is_key_pressed(mq::KeyCode::R) {
                    leave_run = Some((game.character.index(), game.difficulty, LeaveTarget::Menu));
                } else if mq::is_key_pressed(mq::KeyCode::P) {
                    leave_run = Some((
                        game.character.index(),
                        game.difficulty,
                        LeaveTarget::Profile,
                    ));
                } else if pressed_enter() {
                    restart_run = Some((game.character, game.difficulty));
                }
            }
        }
        if let Some((character, difficulty)) = restart_run {
            run = Some(Game::new_with_difficulty(
                character,
                &meta,
                difficulty,
                next_seed(),
            ));
            run_banked = false;
            cooldowns = SoundCooldowns::default();
        }
        if let Some((character_index, difficulty, target)) = leave_run {
            run = None;
            saved_difficulty = difficulty;
            screen = match target {
                LeaveTarget::Menu => Screen::MainMenu { selected: 0 },
                LeaveTarget::Profile => Screen::Profile {
                    origin: MenuOrigin::Main,
                },
            };
            let _ = character_index;
        }

        let update_elapsed = ((mq::get_time() - frame_start) * 1000.0) as f32;
        profiler_update_ms = profiler_update_ms * 0.9 + update_elapsed * 0.1;
        let draw_start = mq::get_time();

        if let Some(game) = run.as_ref() {
            let draw_target = offscreen_target
                .as_ref()
                .map(|(_, _, target)| target)
                .or_else(|| run_target.as_ref().map(|(_, _, target)| target));
            draw_run(game, screen_size, muted, visual_quality, draw_target);
            if matches!(game.state, State::Playing) && !tutorial.is_done() {
                let box_w = (screen_size.x * 0.56).min(640.0);
                let bx = (screen_size.x - box_w) * 0.5;
                let by = screen_size.y - 84.0;
                mq::draw_rectangle(bx, by, box_w, 54.0, mq::Color::new(0.06, 0.09, 0.14, 0.90));
                mq::draw_rectangle_lines(
                    bx,
                    by,
                    box_w,
                    54.0,
                    1.5,
                    mq::Color::new(0.35, 0.92, 0.82, 0.85),
                );
                draw_text_clipped(
                    tutorial.title(),
                    bx + 16.0,
                    by + 20.0,
                    14.0,
                    mq::Color::new(0.42, 0.95, 0.85, 1.0),
                    box_w - 32.0,
                );
                draw_text_clipped(
                    tutorial.hint(),
                    bx + 16.0,
                    by + 40.0,
                    13.0,
                    mq::Color::new(0.86, 0.90, 0.96, 1.0),
                    box_w - 32.0,
                );
            }
        } else if let Some((_, _, target)) = offscreen_target.as_ref() {
            let mut camera = mq::Camera2D::from_display_rect(mq::Rect::new(
                0.0,
                0.0,
                screen_size.x,
                screen_size.y,
            ));
            camera.render_target = Some(target.clone());
            mq::set_camera(&camera);
            mq::clear_background(mq::Color::new(0.02, 0.03, 0.06, 1.0));
            draw_ui_screen(
                &screen,
                &meta,
                saved_mutator,
                profile_tab,
                codex_tab,
                codex_selected,
                codex_scroll,
                screen_size,
            );
            draw_toasts(&toasts, screen_size);
            mq::set_default_camera();
        } else {
            draw_ui_screen(
                &screen,
                &meta,
                saved_mutator,
                profile_tab,
                codex_tab,
                codex_selected,
                codex_scroll,
                screen_size,
            );
        }
        if offscreen_target.is_none() {
            draw_toasts(&toasts, screen_size);
        }
        let draw_elapsed = ((mq::get_time() - draw_start) * 1000.0) as f32;
        profiler_draw_ms = profiler_draw_ms * 0.9 + draw_elapsed * 0.1;
        if profiler_on {
            draw_profiler(
                screen_size,
                frame_dt,
                profiler_update_ms,
                profiler_draw_ms,
                run.as_ref(),
            );
        }

        if perf_mode {
            let frame_fps = if frame_dt > 0.0 {
                (1.0 / frame_dt) as f32
            } else {
                0.0
            };
            perf_elapsed += frame_dt as f32;
            perf_bucket_elapsed += frame_dt as f32;
            perf_bucket_min = perf_bucket_min.min(frame_fps);
            perf_bucket_max = perf_bucket_max.max(frame_fps);
            perf_bucket_frames += 1;
            if perf_bucket_elapsed >= 1.0 {
                let average_fps =
                    perf_bucket_frames as f64 / perf_bucket_elapsed.max(f32::EPSILON) as f64;
                let frame_ms =
                    perf_bucket_elapsed as f64 * 1000.0 / perf_bucket_frames.max(1) as f64;
                let enemy_count = run.as_ref().map(|game| game.enemies.len()).unwrap_or(0);
                let boss_count = run
                    .as_ref()
                    .map(|game| {
                        game.enemies
                            .iter()
                            .filter(|(_, enemy)| enemy.kind == EnemyKind::Boss)
                            .count()
                    })
                    .unwrap_or(0);
                if let Some(log) = perf_log.as_mut() {
                    let _ = writeln!(
                        log,
                        "{:.1},{:.4},{},{:.2},{:.2},{:.2},{:.3},{:.3},{:.3},{},{},{},{:.0},{:.0}",
                        perf_elapsed,
                        perf_bucket_elapsed,
                        perf_bucket_frames,
                        average_fps,
                        perf_bucket_min,
                        perf_bucket_max,
                        frame_ms,
                        profiler_update_ms,
                        profiler_draw_ms,
                        enemy_count,
                        boss_count,
                        visual_quality.label(),
                        target_size.x,
                        target_size.y,
                    );
                    let _ = log.flush();
                }
                perf_bucket_elapsed = 0.0;
                perf_bucket_min = f32::INFINITY;
                perf_bucket_max = 0.0;
                perf_bucket_frames = 0;
            }
        }

        if let Some(path) = capture_path.as_deref() {
            capture_frames = capture_frames.saturating_add(1);
            if !captured && capture_frames >= capture_delay {
                if let Some((_, _, target)) = offscreen_target.as_ref() {
                    let image = target.texture.get_texture_data();
                    if let Some(parent) = std::path::Path::new(path).parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    image.export_png(path);
                    println!(
                        "captured {} ({}x{}) offscreen",
                        path, image.width, image.height
                    );
                    captured = true;
                } else {
                    let image = mq::get_screen_data();
                    if let Some(parent) = std::path::Path::new(path).parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    image.export_png(path);
                    println!(
                        "captured {} ({}x{}) window",
                        path, image.width, image.height
                    );
                    captured = true;
                }
            }
        }
        if captured {
            break;
        }
        mq::next_frame().await;
    }
}

// ------------------------------------------------------------------ helpers

fn pressed_digit() -> Option<usize> {
    const DIGITS: [mq::KeyCode; 10] = [
        mq::KeyCode::Key1,
        mq::KeyCode::Key2,
        mq::KeyCode::Key3,
        mq::KeyCode::Key4,
        mq::KeyCode::Key5,
        mq::KeyCode::Key6,
        mq::KeyCode::Key7,
        mq::KeyCode::Key8,
        mq::KeyCode::Key9,
        mq::KeyCode::Key0,
    ];
    DIGITS.iter().position(|key| mq::is_key_pressed(*key))
}

fn pressed_enter() -> bool {
    mq::is_key_pressed(mq::KeyCode::Enter) || mq::is_key_pressed(mq::KeyCode::Space)
}

fn next_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0xDEAD_BEEF)
}

fn save_meta(meta: &MetaProgress, path: Option<&std::path::Path>) {
    if let Some(path) = path {
        let _ = meta.save(path);
    }
}

/// `--demo run|levelup|boss|gameover|victory|meta` открывает готовый экран.
fn parse_demo() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    let index = args.iter().position(|arg| arg == "--demo")?;
    args.get(index + 1).cloned()
}

/// Гоняем симуляцию синтетическим вводом до нужной ситуации.
fn simulate(game: &mut Game, meta: &MetaProgress, target: &str) {
    let max_steps = match target {
        "run" => 420,
        "levelup" | "gameover" => 9_000,
        "boss" | "bossfight" => 6_000,
        "hazard" => 8_000,
        "victory" | "endless" => 300,
        _ => 300,
    };
    let mut boss_step: Option<usize> = None;
    // Тот же детерминированный бот, что гоняет баланс-харнесс (`arena::bot`).
    let mut bot = Bot::new();
    let mut bot_rng = Rng::new(0xDE30_B075);
    for step in 0..max_steps {
        let t = step as f32 * STEP;
        let mut input = bot.decide(game, &mut bot_rng);
        if target == "gameover" {
            // Для экрана поражения бот не должен уворачиваться: блуждаем и стреляем по кругу.
            input.move_dir = Vec2::new((t * 1.1).sin(), (t * 1.7).cos()) * 0.8;
            input.aim =
                game.player.pos + Vec2::new((t * 2.3).cos() * 320.0, (t * 2.3).sin() * 320.0);
        }
        if target == "levelup" {
            // Для экрана левелапа карточки не выбираем: останавливаемся на самом экране.
            input.choose_upgrade = None;
            input.reroll = false;
            input.skip = false;
        }
        game.update(STEP, &input, meta);
        match target {
            "levelup" if matches!(game.state, State::LevelUp(_)) => break,
            "boss" if game.boss.is_some() => break,
            "bossfight" | "hazard" => {
                if game.boss.is_some() {
                    if boss_step.is_none() {
                        boss_step = Some(step);
                    }
                    if step > boss_step.unwrap_or(0) + 200 {
                        // Для `hazard` ждём именно кадр с телеграфом зоны, а не «через N шагов».
                        let hazard_ready = target != "hazard" || !game.hazards.is_empty();
                        let safety = target != "hazard" || step > boss_step.unwrap_or(0) + 900;
                        if hazard_ready || safety {
                            break;
                        }
                    }
                }
            }
            "gameover" if matches!(game.state, State::GameOver) => break,
            "victory" if matches!(game.state, State::Victory) => break,
            "endless" if matches!(game.state, State::Victory) => break,
            _ => {}
        }
        if matches!(game.state, State::GameOver | State::Victory)
            && target != "gameover"
            && target != "victory"
            && target != "endless"
        {
            break;
        }
    }
}

fn to_math(v: mq::Vec2) -> Vec2 {
    Vec2::new(v.x, v.y)
}

fn screen_pos(camera: &arena::camera::Camera, world: Vec2, screen: Vec2) -> Vec2 {
    camera.world_to_screen(world, screen)
}

fn color(rgba: Rgba) -> mq::Color {
    mq::Color::new(
        rgba.r as f32 / 255.0,
        rgba.g as f32 / 255.0,
        rgba.b as f32 / 255.0,
        rgba.a as f32 / 255.0,
    )
}

fn color_alpha(rgba: Rgba, alpha: f32) -> mq::Color {
    mq::Color::new(
        rgba.r as f32 / 255.0,
        rgba.g as f32 / 255.0,
        rgba.b as f32 / 255.0,
        alpha.clamp(0.0, 1.0),
    )
}

fn text_center(text: &str, y: f32, size: f32, color: mq::Color, screen: mq::Vec2) {
    let measured = mq::measure_text(text, None, size as u16, 1.0);
    mq::draw_text(text, (screen.x - measured.width) / 2.0, y, size, color);
}

fn merge_edges(pending: InputState, input: &InputState) -> InputState {
    InputState {
        choose_upgrade: input.choose_upgrade.or(pending.choose_upgrade),
        reroll: pending.reroll || input.reroll,
        skip: pending.skip || input.skip,
        restart: pending.restart || input.restart,
        toggle_pause: pending.toggle_pause || input.toggle_pause,
        ability: pending.ability || input.ability,
        ..InputState::default()
    }
}

fn read_run_input(game: &Game, screen: mq::Vec2) -> InputState {
    let mut move_dir = Vec2::ZERO;
    if mq::is_key_down(mq::KeyCode::A) || mq::is_key_down(mq::KeyCode::Left) {
        move_dir.x -= 1.0;
    }
    if mq::is_key_down(mq::KeyCode::D) || mq::is_key_down(mq::KeyCode::Right) {
        move_dir.x += 1.0;
    }
    if mq::is_key_down(mq::KeyCode::W) || mq::is_key_down(mq::KeyCode::Up) {
        move_dir.y -= 1.0;
    }
    if mq::is_key_down(mq::KeyCode::S) || mq::is_key_down(mq::KeyCode::Down) {
        move_dir.y += 1.0;
    }

    let mouse = mq::vec2(mq::mouse_position().0, mq::mouse_position().1);
    let aim = game.camera.screen_to_world(to_math(mouse), to_math(screen));

    let mut choose_upgrade = None;
    if mq::is_key_pressed(mq::KeyCode::Key1) {
        choose_upgrade = Some(0);
    }
    if mq::is_key_pressed(mq::KeyCode::Key2) {
        choose_upgrade = Some(1);
    }
    if mq::is_key_pressed(mq::KeyCode::Key3) {
        choose_upgrade = Some(2);
    }
    if mq::is_key_pressed(mq::KeyCode::Key4) {
        choose_upgrade = Some(3);
    }
    if choose_upgrade.is_none() {
        if let Some(pointer) = pointer_click() {
            match &game.state {
                State::LevelUp(choices) => {
                    for (index, rect) in level_up_card_rects(screen, choices.len())
                        .iter()
                        .enumerate()
                    {
                        if rect.contains(pointer) {
                            choose_upgrade = Some(index);
                            break;
                        }
                    }
                }
                State::Shop => {
                    if let Some(shop) = &game.shop {
                        for (index, rect) in intermission_shop_card_rects(screen, shop.offers.len())
                            .iter()
                            .enumerate()
                        {
                            if rect.contains(pointer) {
                                choose_upgrade = Some(index);
                                break;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    InputState {
        move_dir,
        aim,
        choose_upgrade,
        reroll: mq::is_key_pressed(mq::KeyCode::R),
        skip: mq::is_key_pressed(mq::KeyCode::S),
        restart: mq::is_key_pressed(mq::KeyCode::R),
        toggle_pause: mq::is_key_pressed(mq::KeyCode::Escape) || mq::is_key_pressed(mq::KeyCode::P),
        ability: mq::is_key_pressed(mq::KeyCode::Space),
        shoot: mq::is_mouse_button_down(mq::MouseButton::Left),
    }
}

// -------------------------------------------------------------- титул/мета

// ---------------------------------------------------------- меню и профиль

fn panel(x: f32, y: f32, w: f32, h: f32, accent: mq::Color) {
    // Layered enamel plate: shadow, recessed face, double bevel and corner rivets.
    mq::draw_rectangle(x + 4.0, y + 6.0, w, h, fade(mq::BLACK, 0.62));
    draw_vertical_gradient(
        x,
        y,
        w,
        h,
        mq::Color::new(0.105, 0.135, 0.185, 0.985),
        mq::Color::new(0.020, 0.031, 0.055, 0.985),
    );
    mq::draw_rectangle(
        x + 5.0,
        y + 5.0,
        w - 10.0,
        h - 10.0,
        fade(mq::Color::new(0.12, 0.16, 0.21, 1.0), 0.22),
    );
    mq::draw_rectangle_lines(x, y, w, h, 2.0, mq::Color::new(0.34, 0.43, 0.52, 0.92));
    mq::draw_rectangle_lines(
        x + 4.0,
        y + 4.0,
        w - 8.0,
        h - 8.0,
        1.0,
        fade(mq::WHITE, 0.10),
    );
    mq::draw_rectangle(
        x + 12.0,
        y + 1.0,
        (w - 24.0).max(0.0),
        2.0,
        fade(accent, 0.88),
    );
    mq::draw_rectangle(
        x + 12.0,
        y + 4.0,
        (w - 24.0).max(0.0),
        1.0,
        fade(mq::WHITE, 0.10),
    );
    for (corner_x, corner_y) in [
        (x + 10.0, y + 10.0),
        (x + w - 10.0, y + 10.0),
        (x + 10.0, y + h - 10.0),
        (x + w - 10.0, y + h - 10.0),
    ] {
        mq::draw_circle(corner_x, corner_y, 2.6, fade(accent, 0.72));
        mq::draw_circle(corner_x - 0.5, corner_y - 0.5, 0.8, fade(mq::WHITE, 0.65));
    }
}

fn progress_bar(x: f32, y: f32, width: f32, height: f32, fraction: f32, fill: mq::Color) {
    mq::draw_rectangle(x, y, width, height, mq::Color::new(0.12, 0.15, 0.20, 1.0));
    let clamped = fraction.clamp(0.0, 1.0);
    mq::draw_rectangle(x, y, width * clamped, height, fill);
    mq::draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.0,
        mq::Color::new(0.30, 0.38, 0.48, 1.0),
    );
}

fn main_menu_rects(screen: mq::Vec2) -> [UiRect; 4] {
    let scale = ui_scale(screen);
    let card_x = screen.x * 0.075;
    let card_w = 430.0 * scale;
    let button_h = 58.0 * scale;
    let gap = 12.0 * scale;
    let buttons_y = screen.y * 0.36;
    std::array::from_fn(|index| UiRect {
        x: card_x,
        y: buttons_y + 16.0 + index as f32 * (button_h + gap),
        w: card_w,
        h: button_h,
    })
}

fn ui_scale(screen: mq::Vec2) -> f32 {
    (screen.x / 1920.0).min(screen.y / 1080.0).clamp(0.65, 2.0)
}

fn hero_card_size(screen: mq::Vec2) -> (f32, f32, f32) {
    let scale = ui_scale(screen);
    (205.0 * scale, 168.0 * scale, 12.0 * scale)
}

fn hero_card_rects(screen: mq::Vec2) -> [UiRect; 7] {
    let (card_width, card_height, gap) = hero_card_size(screen);
    let start_y = screen.y * 0.17;
    std::array::from_fn(|index| {
        let col = index % 4;
        let row = index / 4;
        let row_count = if row == 0 { 4.0 } else { 3.0 };
        let total = card_width * row_count + gap * (row_count - 1.0);
        let start_x = (screen.x - total) / 2.0;
        UiRect {
            x: start_x + col as f32 * (card_width + gap),
            y: start_y + row as f32 * (card_height + 10.0 * ui_scale(screen)),
            w: card_width,
            h: card_height,
        }
    })
}

fn title_action_rects(screen: mq::Vec2) -> [UiRect; 6] {
    let scale = ui_scale(screen);
    let width = 132.0 * scale;
    let height = 38.0 * scale;
    let gap = 10.0 * scale;
    let total = width * 6.0 + gap * 5.0;
    let x = (screen.x - total) / 2.0;
    // Anchor controls to the two-row hero grid so the 4K composition does not
    // inherit a huge empty gap from a fixed percentage of the desktop height.
    let (_, card_height, _) = hero_card_size(screen);
    let y = screen.y * 0.17 + (card_height + 10.0 * scale) * 2.0 + 145.0 * scale;
    std::array::from_fn(|index| UiRect {
        x: x + index as f32 * (width + gap),
        y,
        w: width,
        h: height,
    })
}

fn draw_gear_preview(kind: GearKind, center: Vec2, size: f32, time: f32) {
    let index = kind.index();
    let family = index % 10;
    let generation = index / 10;
    let pulse = (time * 2.0 + index as f32 * 0.31).sin() * 0.5 + 0.5;
    let hue = kind.index() as f32;
    let tint = mq::Color::new(
        0.42 + (hue * 0.73).sin().abs() * 0.50,
        0.40 + (hue * 1.17).sin().abs() * 0.52,
        0.56 + (hue * 1.61).sin().abs() * 0.40,
        1.0,
    );
    let dark = shade(tint, 0.42, 1.0);
    let bright = shade(tint, 1.42, 1.0);
    // Each of the forty relics has a stable silhouette family, four authored
    // material/ornament generations, and its own index-driven engraving.
    glow(center, size * 1.45, fade(tint, 0.08 + pulse * 0.05), 2);
    draw_art_plate(
        center,
        size * 0.82,
        if generation.is_multiple_of(2) { 6 } else { 8 },
        time * 0.035,
        dark,
        bright,
    );
    match family {
        0 => {
            // drum / sun disk
            mq::draw_ellipse(center.x, center.y, size * 1.05, size * 0.60, 0.0, tint);
            mq::draw_ellipse_lines(
                center.x,
                center.y,
                size * 1.05,
                size * 0.60,
                0.0,
                2.0,
                bright,
            );
            for k in 0..(3 + generation) {
                let a = k as f32 * std::f32::consts::TAU / (3 + generation) as f32;
                let p = center + Vec2::from_angle(a) * size * 0.48;
                mq::draw_circle(p.x, p.y, size * 0.07, bright);
            }
        }
        1 => {
            // shield / aegis
            draw_triangle(
                center + Vec2::new(0.0, -size * 0.72),
                center + Vec2::new(size * 0.62, -size * 0.35),
                center + Vec2::new(size * 0.48, size * 0.48),
                tint,
            );
            draw_triangle(
                center + Vec2::new(0.0, -size * 0.35),
                center + Vec2::new(size * 0.48, size * 0.48),
                center + Vec2::new(0.0, size * 0.78),
                dark,
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.50,
                center.x,
                center.y + size * 0.58,
                2.0,
                bright,
            );
        }
        2 => {
            // boots / greaves
            for side in [-1.0f32, 1.0] {
                let p = center + Vec2::new(side * size * 0.28, 0.0);
                mq::draw_ellipse(p.x, p.y, size * 0.34, size * 0.72, side * 0.18, tint);
                mq::draw_rectangle(
                    p.x - size * 0.19,
                    p.y + size * 0.25,
                    size * 0.38,
                    size * 0.18,
                    dark,
                );
                mq::draw_line(
                    p.x - size * 0.12,
                    p.y - size * 0.34,
                    p.x + size * 0.12,
                    p.y - size * 0.34,
                    2.0,
                    bright,
                );
            }
        }
        3 => {
            // lens / astrolabe
            for k in 0..4 {
                mq::draw_circle_lines(
                    center.x,
                    center.y,
                    size * (0.22 + k as f32 * 0.15),
                    1.3,
                    fade(bright, 0.9 - k as f32 * 0.14),
                );
            }
            mq::draw_poly(center.x, center.y, 6, size * 0.28, time * 0.1, tint);
            mq::draw_circle(center.x, center.y, size * 0.09, mq::WHITE);
        }
        4 => {
            // spindle / codex
            draw_art_segment(
                center + Vec2::new(0.0, -size * 0.72),
                center + Vec2::new(0.0, size * 0.72),
                size * 0.14,
                tint,
                bright,
            );
            for side in [-1.0f32, 1.0] {
                draw_art_plate(
                    center + Vec2::new(side * size * 0.26, 0.0),
                    size * 0.22,
                    4,
                    side * 0.3,
                    dark,
                    bright,
                );
            }
            mq::draw_line(
                center.x - size * 0.38,
                center.y - size * 0.34,
                center.x + size * 0.38,
                center.y - size * 0.34,
                1.5,
                bright,
            );
        }
        5 => {
            // engine / gear
            mq::draw_poly(center.x, center.y, 8, size * 0.62, time * 0.08, tint);
            mq::draw_circle(center.x, center.y, size * 0.28, dark);
            mq::draw_circle_lines(center.x, center.y, size * 0.22, 2.0, bright);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let p = center + Vec2::from_angle(a) * size * 0.72;
                mq::draw_rectangle(
                    p.x - size * 0.07,
                    p.y - size * 0.07,
                    size * 0.14,
                    size * 0.14,
                    bright,
                );
            }
        }
        6 => {
            // crystal / blade
            draw_triangle(
                center + Vec2::new(0.0, -size * 0.78),
                center + Vec2::new(size * 0.34, 0.0),
                center + Vec2::new(-size * 0.34, 0.0),
                bright,
            );
            draw_triangle(
                center + Vec2::new(-size * 0.34, 0.0),
                center + Vec2::new(size * 0.34, 0.0),
                center + Vec2::new(0.0, size * 0.72),
                tint,
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.62,
                center.x,
                center.y + size * 0.55,
                1.5,
                mq::WHITE,
            );
        }
        7 => {
            // harness / cloak
            mq::draw_ellipse(center.x, center.y, size * 0.76, size * 0.90, 0.0, dark);
            for side in [-1.0f32, 1.0] {
                mq::draw_line(
                    center.x + side * size * 0.34,
                    center.y - size * 0.58,
                    center.x - side * size * 0.22,
                    center.y + size * 0.58,
                    size * 0.11,
                    tint,
                );
            }
            mq::draw_circle(center.x, center.y, size * 0.18, bright);
        }
        8 => {
            // orb / amulet
            mq::draw_circle(center.x, center.y, size * 0.44, dark);
            mq::draw_circle(center.x, center.y, size * 0.32, tint);
            mq::draw_circle(
                center.x - size * 0.10,
                center.y - size * 0.12,
                size * 0.12,
                fade(mq::WHITE, 0.76),
            );
            mq::draw_circle_lines(center.x, center.y, size * 0.58, 2.0, bright);
            for side in [-1.0f32, 1.0] {
                mq::draw_poly(
                    center.x + side * size * 0.62,
                    center.y,
                    3,
                    size * 0.15,
                    side * 0.5,
                    bright,
                );
            }
        }
        _ => {
            // crown / pauldrons
            draw_triangle(
                center + Vec2::new(-size * 0.66, size * 0.40),
                center + Vec2::new(-size * 0.42, -size * 0.52),
                center + Vec2::new(0.0, size * 0.18),
                tint,
            );
            draw_triangle(
                center + Vec2::new(0.0, size * 0.18),
                center + Vec2::new(size * 0.42, -size * 0.52),
                center + Vec2::new(size * 0.66, size * 0.40),
                bright,
            );
            mq::draw_line(
                center.x - size * 0.58,
                center.y + size * 0.42,
                center.x + size * 0.58,
                center.y + size * 0.42,
                3.0,
                dark,
            );
        }
    }
    for k in 0..(1 + generation) {
        let a = time * 0.16 + k as f32 * std::f32::consts::TAU / (1 + generation) as f32;
        let p = center + Vec2::from_angle(a) * size * 0.98;
        mq::draw_circle(p.x, p.y, size * 0.035, fade(bright, 0.8));
    }
}
fn loadout_hero_rects(screen: mq::Vec2) -> [UiRect; 7] {
    let scale = ui_scale(screen);
    let left = screen.x * 0.04;
    let gap = 10.0 * scale;
    let total_width = screen.x * 0.92;
    let width = (total_width - gap * 6.0) / 7.0;
    let y = screen.y * 0.135;
    std::array::from_fn(|index| UiRect {
        x: left + index as f32 * (width + gap),
        y,
        w: width,
        h: 48.0 * scale,
    })
}

fn loadout_slot_rects(screen: mq::Vec2) -> [UiRect; 2] {
    let scale = ui_scale(screen);
    let x = screen.x * 0.055 + 16.0 * scale;
    let width = screen.x * 0.22 - 32.0 * scale;
    let height = 52.0 * scale;
    let y = screen.y * 0.39;
    [
        UiRect {
            x,
            y,
            w: width,
            h: height,
        },
        UiRect {
            x,
            y: y + height + 12.0 * scale,
            w: width,
            h: height,
        },
    ]
}

fn loadout_start_rect(screen: mq::Vec2) -> UiRect {
    let scale = ui_scale(screen);
    let width = 270.0 * scale;
    let height = 42.0 * scale;
    UiRect {
        x: (screen.x - width) * 0.5,
        y: screen.y * 0.845,
        w: width,
        h: height,
    }
}

fn loadout_gear_rects(screen: mq::Vec2) -> [UiRect; 20] {
    let scale = ui_scale(screen);
    let left = screen.x * 0.31;
    let top = screen.y * 0.235;
    let width = screen.x * 0.65;
    let height = screen.y * 0.56;
    let gap_x = 10.0 * scale;
    let gap_y = 10.0 * scale;
    let card_width = (width - gap_x * 3.0) / 4.0;
    let card_height = (height - gap_y * 4.0) / 5.0;
    std::array::from_fn(|index| {
        let col = index % 4;
        let row = index / 4;
        UiRect {
            x: left + col as f32 * (card_width + gap_x),
            y: top + row as f32 * (card_height + gap_y),
            w: card_width,
            h: card_height,
        }
    })
}

fn loadout_stats(
    meta: &MetaProgress,
    character: CharacterKind,
    items: [Option<GearKind>; 2],
) -> Stats {
    let mut stats = Stats::default();
    meta.apply(&mut stats);
    character.apply(&mut stats);
    arena::hero_traits::HeroTrait::for_character(character).apply(&mut stats);
    let equipped: Vec<GearKind> = items.into_iter().flatten().collect();
    for item in &equipped {
        item.apply(&mut stats);
        item.apply_quality(ItemRarity::Common, &mut stats);
    }
    arena::gear::apply_gear_set(&equipped, &mut stats);
    let weapons = [character.starting_weapon()];
    arena::gear::apply_gear_affinities(&equipped, &weapons, &[], &mut stats);
    stats
}

fn profile_action_rects(screen: mq::Vec2) -> (UiRect, UiRect) {
    let scale = ui_scale(screen);
    let width = 132.0 * scale;
    let height = 28.0 * scale;
    let back = UiRect {
        x: screen.x * 0.52 + screen.x * 0.42 - width - 18.0,
        y: screen.y * 0.13 - 4.0,
        w: width,
        h: height,
    };
    let shop = UiRect {
        x: back.x - width - 12.0,
        y: back.y,
        w: width,
        h: height,
    };
    (back, shop)
}

fn profile_weapon_rects(screen: mq::Vec2) -> [UiRect; 8] {
    let scale = ui_scale(screen);
    let left_x = screen.x * 0.06;
    let left_w = screen.x * 0.42;
    let top = screen.y * 0.13;
    let summary_h = 258.0 * scale;
    let trophy_y = top + summary_h + 16.0 * scale;
    let arms_y = trophy_y + 76.0 * scale + 16.0 * scale;
    let arms_h = (screen.y - 60.0 * scale - arms_y).max(130.0 * scale);
    let column_w = (left_w - 36.0 * scale) / 2.0;
    let row_height = ((arms_h - 44.0 * scale) / 4.0).clamp(18.0 * scale, 30.0 * scale);
    std::array::from_fn(|index| {
        let col = index % 2;
        let row = index / 2;
        UiRect {
            x: left_x + 12.0 * scale + col as f32 * column_w,
            y: arms_y + 36.0 * scale + row as f32 * row_height,
            w: column_w - 6.0 * scale,
            h: row_height - 2.0 * scale,
        }
    })
}

fn draw_menu_background(screen: mq::Vec2, time: f32) {
    mq::clear_background(mq::Color::new(0.025, 0.035, 0.055, 1.0));
    // Мягкий вертикальный градиент.
    let bands = 14;
    for band in 0..bands {
        let fraction = band as f32 / bands as f32;
        mq::draw_rectangle(
            0.0,
            screen.y * fraction,
            screen.x,
            screen.y / bands as f32 + 1.0,
            mq::Color::new(0.03 + 0.02 * fraction, 0.05 + 0.03 * fraction, 0.09, 1.0),
        );
    }
    draw_background_stars(screen);
    // Арена-эмблема из концентрических окружностей и лучей.
    let cx = screen.x * 0.76;
    let cy = screen.y * 0.42;
    let pulse = 1.0 + (time * 1.2).sin() * 0.02;
    for (index, radius) in [70.0f32, 130.0, 200.0, 290.0].iter().enumerate() {
        let alpha = 0.24 - index as f32 * 0.045;
        mq::draw_circle_lines(
            cx,
            cy,
            radius * pulse,
            1.5,
            mq::Color::new(0.25, 0.75, 0.72, alpha.max(0.05)),
        );
    }
    for spoke in 0..8 {
        let angle = spoke as f32 * std::f32::consts::TAU / 8.0 + time * 0.15;
        let direction = Vec2::from_angle(angle);
        mq::draw_line(
            cx + direction.x * 72.0,
            cy + direction.y * 72.0,
            cx + direction.x * 196.0,
            cy + direction.y * 196.0,
            1.0,
            mq::Color::new(0.25, 0.65, 0.65, 0.16),
        );
    }
    mq::draw_circle(cx, cy, 4.0, mq::Color::new(0.45, 0.95, 0.85, 0.7));
}

fn draw_main_menu(meta: &MetaProgress, selected: usize, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let time = mq::get_time() as f32;
    draw_menu_background(screen, time);
    let summary = ProfileSummary::from_meta(meta);
    let accent = mq::Color::new(0.35, 0.92, 0.82, 1.0);

    mq::draw_text(
        "ARENA SURVIVOR",
        screen.x * 0.075,
        screen.y * 0.17,
        58.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "ВХОД В ПРОФИЛЬ",
        screen.x * 0.078,
        screen.y * 0.17 + 34.0 * scale,
        20.0 * scale,
        accent,
    );
    mq::draw_text(
        "процедурная арена • шесть героев • бесконечные волны",
        screen.x * 0.078,
        screen.y * 0.17 + 60.0 * scale,
        15.0 * scale,
        mq::Color::new(0.55, 0.64, 0.74, 1.0),
    );

    let card_x = screen.x * 0.075;
    let card_w = 430.0 * scale;
    let button_h = 58.0 * scale;
    let gap = 12.0 * scale;
    let buttons_y = screen.y * 0.36;
    let button_rects = main_menu_rects(screen);
    panel(
        card_x - 16.0 * scale,
        buttons_y - 20.0 * scale,
        card_w + 32.0 * scale,
        button_h * 4.0 + gap * 3.0 + 40.0 * scale,
        mq::Color::new(0.25, 0.35, 0.42, 1.0),
    );
    mq::draw_text(
        "ГЛАВНОЕ МЕНЮ",
        card_x,
        buttons_y - 4.0 * scale,
        14.0 * scale,
        mq::Color::new(0.62, 0.72, 0.80, 1.0),
    );

    for (index, option) in menu::MAIN_MENU_OPTIONS.iter().enumerate() {
        let y = button_rects[index].y;
        let hot = pointer_hover(button_rects[index]);
        let active = index == selected;
        let fill = if active || hot {
            mq::Color::new(0.10, 0.24, 0.26, 1.0)
        } else {
            mq::Color::new(0.07, 0.10, 0.14, 1.0)
        };
        mq::draw_rectangle(card_x, y, card_w, button_h, fill);
        mq::draw_rectangle_lines(
            card_x,
            y,
            card_w,
            button_h,
            if active { 2.5 * scale } else { 1.2 * scale },
            if active {
                accent
            } else {
                mq::Color::new(0.22, 0.28, 0.34, 1.0)
            },
        );
        if active {
            mq::draw_rectangle(card_x, y, 6.0 * scale, button_h, accent);
            let pulse = (time * 3.0).sin() * 0.5 + 0.5;
            mq::draw_rectangle_lines(
                card_x - 3.0 * scale,
                y - 3.0 * scale,
                card_w + 6.0 * scale,
                button_h + 6.0 * scale,
                1.5 * scale,
                fade(accent, 0.18 + pulse * 0.16),
            );
        }
        mq::draw_text(
            format!("{}", index + 1),
            card_x + 20.0 * scale,
            y + button_h * 0.5 + 7.0 * scale,
            18.0 * scale,
            if active {
                accent
            } else {
                mq::Color::new(0.45, 0.52, 0.60, 1.0)
            },
        );
        mq::draw_text(
            *option,
            card_x + 58.0 * scale,
            y + button_h * 0.5 + 8.0 * scale,
            24.0 * scale,
            if active {
                mq::WHITE
            } else {
                mq::Color::new(0.70, 0.76, 0.84, 1.0)
            },
        );
        if *option == "ВЫХОД" {
            mq::draw_text(
                "закрыть игру",
                card_x + card_w - 132.0 * scale,
                y + button_h * 0.5 + 6.0 * scale,
                13.0 * scale,
                mq::Color::new(0.55, 0.58, 0.64, 1.0),
            );
        }
    }

    // Мини-карточка профиля справа.
    let info_x = screen.x * 0.56;
    let info_y = screen.y * 0.26;
    let info_w = screen.x * 0.36;
    panel(
        info_x,
        info_y,
        info_w,
        250.0 * scale,
        mq::Color::new(0.30, 0.42, 0.50, 1.0),
    );
    mq::draw_text(
        "ПРОФИЛЬ ИГРОКА",
        info_x + 20.0,
        info_y + 32.0,
        18.0,
        mq::Color::new(0.75, 0.85, 0.92, 1.0),
    );
    mq::draw_text(
        format!("золото: {}", summary.gold),
        info_x + 20.0,
        info_y + 62.0,
        17.0,
        color(COLOR_COIN),
    );
    mq::draw_text(
        format!("забегов: {}", summary.runs),
        info_x + 20.0,
        info_y + 88.0,
        15.0,
        mq::Color::new(0.70, 0.78, 0.86, 1.0),
    );
    mq::draw_text(
        format!(
            "рекорд: волна {} | убийств {}",
            summary.best_wave, summary.best_kills
        ),
        info_x + 20.0,
        info_y + 112.0,
        15.0,
        mq::Color::new(0.70, 0.78, 0.86, 1.0),
    );
    mq::draw_text(
        format!(
            "достижения: {}/{}",
            summary.achievements, summary.achievements_total
        ),
        info_x + 20.0,
        info_y + 142.0,
        15.0,
        mq::Color::new(0.72, 0.86, 0.80, 1.0),
    );
    progress_bar(
        info_x + 20.0,
        info_y + 152.0,
        info_w - 40.0,
        10.0,
        summary.achievement_percent() as f32 / 100.0,
        mq::Color::new(0.35, 0.86, 0.72, 1.0),
    );
    mq::draw_text(
        format!(
            "герои: {}/{} | трофеи: {}/2",
            summary.heroes, summary.heroes_total, summary.trophies
        ),
        info_x + 20.0,
        info_y + 190.0,
        15.0,
        mq::Color::new(0.72, 0.78, 0.90, 1.0),
    );
    mq::draw_text(
        format!("версия {}", env!("CARGO_PKG_VERSION")),
        info_x + 20.0,
        info_y + 222.0,
        13.0,
        mq::Color::new(0.45, 0.52, 0.60, 1.0),
    );

    mq::draw_text(
        "W/S или 1-4 — выбор | ENTER — войти | M — звук | F11 — полный экран",
        screen.x * 0.075,
        screen.y - 26.0,
        15.0,
        mq::Color::new(0.48, 0.56, 0.66, 1.0),
    );
}

fn draw_weapon_glyph(kind: WeaponKind, center: Vec2, size: f32, tint: mq::Color) {
    match kind {
        WeaponKind::Pistol => {
            mq::draw_line(
                center.x - size * 0.5,
                center.y,
                center.x + size * 0.55,
                center.y,
                3.0,
                tint,
            );
            mq::draw_rectangle(
                center.x - size * 0.5,
                center.y - size * 0.28,
                size * 0.34,
                size * 0.56,
                tint,
            );
        }
        WeaponKind::Shotgun => {
            for offset in [-0.18f32, 0.18] {
                mq::draw_line(
                    center.x - size * 0.5,
                    center.y + size * offset,
                    center.x + size * 0.6,
                    center.y + size * offset,
                    2.6,
                    tint,
                );
            }
        }
        WeaponKind::Orbit => {
            mq::draw_circle_lines(center.x, center.y, size * 0.5, 1.8, tint);
            for angle in [0.0f32, 2.1, 4.2] {
                mq::draw_circle(
                    center.x + angle.cos() * size * 0.5,
                    center.y + angle.sin() * size * 0.5,
                    size * 0.17,
                    tint,
                );
            }
        }
        WeaponKind::Aura => {
            mq::draw_circle_lines(center.x, center.y, size * 0.55, 2.2, tint);
            mq::draw_circle_lines(center.x, center.y, size * 0.30, 1.5, tint);
        }
        WeaponKind::Knife => {
            for offset in [-0.22f32, 0.22] {
                mq::draw_triangle(
                    mq::vec2(center.x + size * 0.62, center.y + size * offset),
                    mq::vec2(
                        center.x - size * 0.15,
                        center.y + size * offset - size * 0.18,
                    ),
                    mq::vec2(
                        center.x - size * 0.15,
                        center.y + size * offset + size * 0.18,
                    ),
                    tint,
                );
            }
        }
        WeaponKind::Lightning => {
            let points = [
                (0.55, -0.35),
                (0.12, -0.05),
                (0.32, 0.02),
                (-0.12, 0.38),
                (-0.02, 0.10),
                (-0.45, 0.06),
            ];
            for pair in points.windows(2) {
                mq::draw_line(
                    center.x + pair[0].0 * size,
                    center.y + pair[0].1 * size,
                    center.x + pair[1].0 * size,
                    center.y + pair[1].1 * size,
                    2.5,
                    tint,
                );
            }
        }
        WeaponKind::Boomerang => {
            mq::draw_line(
                center.x - size * 0.42,
                center.y + size * 0.30,
                center.x,
                center.y - size * 0.42,
                3.0,
                tint,
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.42,
                center.x + size * 0.42,
                center.y + size * 0.30,
                3.0,
                tint,
            );
        }
        WeaponKind::Mine => {
            mq::draw_rectangle(
                center.x - size * 0.38,
                center.y - size * 0.38,
                size * 0.76,
                size * 0.76,
                tint,
            );
            mq::draw_circle(
                center.x,
                center.y,
                size * 0.15,
                mq::Color::new(1.0, 0.4, 0.3, 1.0),
            );
        }
    }
}

fn draw_hero_icon(character: CharacterKind, center: Vec2, size: f32, time: f32) {
    let accent = color(character.starting_weapon().color());
    mq::draw_circle(
        center.x,
        center.y,
        size * 0.68,
        mq::Color::new(0.025, 0.038, 0.065, 0.98),
    );
    mq::draw_circle_lines(center.x, center.y, size * 0.68, 2.0, fade(accent, 0.84));
    let pose = arena::visual::hero_animation(character, arena::visual::HeroAction::Idle, time);
    let _ = draw_hero_model_v9(
        center,
        Vec2::new(0.0, -1.0),
        size * 0.48,
        accent,
        color(COLOR_PLAYER),
        time,
        arena::visual::HeroAction::Idle,
        pose,
        1.0,
        character,
    );
}
fn draw_profile(
    meta: &MetaProgress,
    profile_tab: usize,
    codex_tab: CodexTab,
    codex_selected: usize,
    codex_scroll: usize,
    screen: mq::Vec2,
) {
    let scale = ui_scale(screen);
    let time = mq::get_time() as f32;
    draw_menu_background(screen, time);
    let summary = ProfileSummary::from_meta(meta);
    let left_x = screen.x * 0.06;
    let left_w = screen.x * 0.42;
    let top = screen.y * 0.13;

    mq::draw_text(
        "ПРОФИЛЬ ИГРОКА",
        left_x,
        screen.y * 0.09,
        38.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        format!("локальный профиль • версия {}", env!("CARGO_PKG_VERSION")),
        left_x + 2.0 * scale,
        screen.y * 0.09 + 22.0 * scale,
        14.0 * scale,
        mq::Color::new(0.52, 0.62, 0.72, 1.0),
    );
    let profile_actions = profile_action_rects(screen);
    draw_action_button(
        profile_actions.1,
        "МАСТЕРСКАЯ",
        mq::Color::new(0.95, 0.78, 0.40, 1.0),
        false,
    );
    draw_action_button(
        profile_actions.0,
        "НАЗАД",
        mq::Color::new(0.35, 0.92, 0.82, 1.0),
        false,
    );

    // Сводка.
    let summary_h = 258.0 * scale;
    panel(
        left_x,
        top,
        left_w,
        summary_h,
        mq::Color::new(0.30, 0.42, 0.50, 1.0),
    );
    mq::draw_text(
        "СВОДКА",
        left_x + 18.0 * scale,
        top + 26.0 * scale,
        15.0 * scale,
        mq::Color::new(0.75, 0.85, 0.92, 1.0),
    );
    let rows = [
        ("золото", format!("{}", summary.gold)),
        ("забегов", format!("{}", summary.runs)),
        ("лучшая волна", format!("{}", summary.best_wave)),
        ("лучшие убийства", format!("{}", summary.best_kills)),
        ("лучший уровень", format!("{}", summary.best_level)),
        (
            "лучшее время",
            format!(
                "{}:{:02}",
                summary.best_seconds / 60,
                summary.best_seconds % 60
            ),
        ),
        (
            "героев открыто",
            format!("{}/{}", summary.heroes, summary.heroes_total),
        ),
        (
            "достижения",
            format!(
                "{}/{} ({}%)",
                summary.achievements,
                summary.achievements_total,
                summary.achievement_percent()
            ),
        ),
        (
            "биомы открыто",
            format!("{}/24", summary.biomes_reached.min(24)),
        ),
        (
            "ежедневный рекорд",
            if summary.best_daily_wave > 0 {
                if summary.daily_streak > 0 {
                    format!(
                        "волна {} (серия {})",
                        summary.best_daily_wave, summary.daily_streak
                    )
                } else {
                    format!("волна {}", summary.best_daily_wave)
                }
            } else {
                "—".to_string()
            },
        ),
    ];
    for (index, (label, value)) in rows.iter().enumerate() {
        let y = top + 44.0 * scale + index as f32 * 20.0 * scale;
        mq::draw_text(
            *label,
            left_x + 18.0 * scale,
            y,
            14.0 * scale,
            mq::Color::new(0.58, 0.66, 0.76, 1.0),
        );
        let size = mq::measure_text(value, None, (15.0 * scale) as u16, 1.0);
        mq::draw_text(
            value,
            left_x + left_w - size.width - 18.0 * scale,
            y,
            15.0 * scale,
            mq::WHITE,
        );
    }
    mq::draw_text(
        summary.next_goal(),
        left_x + 18.0 * scale,
        top + summary_h - 18.0 * scale,
        13.0 * scale,
        mq::Color::new(0.90, 0.78, 0.40, 1.0),
    );

    // Трофеи.
    let trophy_y = top + summary_h + 16.0 * scale;
    panel(
        left_x,
        trophy_y,
        left_w,
        76.0 * scale,
        mq::Color::new(0.34, 0.32, 0.48, 1.0),
    );
    mq::draw_text(
        "ТРОФЕИ ТАЙНЫХ БОССОВ",
        left_x + 18.0 * scale,
        trophy_y + 22.0 * scale,
        13.0 * scale,
        mq::Color::new(0.78, 0.74, 0.92, 1.0),
    );
    for (index, name) in TROPHY_NAMES.iter().enumerate() {
        let unlocked = summary.has_trophy(index);
        let tint = if unlocked {
            mq::Color::new(1.0, 0.82, 0.35, 1.0)
        } else {
            mq::Color::new(0.42, 0.46, 0.54, 1.0)
        };
        mq::draw_text(
            if unlocked { "[x]" } else { "[ ]" },
            left_x + 18.0 * scale,
            trophy_y + 44.0 * scale + index as f32 * 22.0 * scale,
            14.0 * scale,
            tint,
        );
        mq::draw_text(
            *name,
            left_x + 56.0 * scale,
            trophy_y + 44.0 * scale + index as f32 * 22.0 * scale,
            14.0 * scale,
            tint,
        );
    }

    // Арсенал: постоянная прокачка оружия.
    let arms_y = trophy_y + 76.0 * scale + 16.0 * scale;
    let arms_h = (screen.y - 60.0 * scale - arms_y).max(130.0 * scale);
    panel(
        left_x,
        arms_y,
        left_w,
        arms_h,
        mq::Color::new(0.40, 0.36, 0.26, 1.0),
    );
    mq::draw_text(
        "АРСЕНАЛ",
        left_x + 18.0 * scale,
        arms_y + 22.0 * scale,
        14.0 * scale,
        mq::Color::new(0.95, 0.84, 0.60, 1.0),
    );
    let gold_text = format!("золото: {}", meta.gold);
    let gold_size = mq::measure_text(&gold_text, None, (14.0 * scale) as u16, 1.0);
    mq::draw_text(
        &gold_text,
        left_x + left_w - gold_size.width - 18.0 * scale,
        arms_y + 22.0 * scale,
        14.0 * scale,
        color(COLOR_COIN),
    );
    progress_bar(
        left_x + 18.0 * scale,
        arms_y + 30.0 * scale,
        left_w - 36.0 * scale,
        6.0 * scale,
        summary.weapon_percent() as f32 / 100.0,
        mq::Color::new(0.95, 0.74, 0.30, 1.0),
    );
    let column_w = (left_w - 36.0 * scale) / 2.0;
    for (index, kind) in WeaponKind::ALL.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = left_x + 18.0 * scale + col as f32 * column_w;
        let row_height = ((arms_h - 44.0 * scale) / 4.0).clamp(18.0 * scale, 30.0 * scale);
        let y = arms_y + 40.0 * scale + row as f32 * row_height;
        let level = meta.weapon_level(*kind);
        let tint = color(kind.color());
        mq::draw_circle(
            x + 8.0 * scale,
            y + 8.0 * scale,
            8.0 * scale,
            shade(tint, 1.0, 0.30),
        );
        draw_weapon_glyph(
            *kind,
            Vec2::new(x + 8.0 * scale, y + 8.0 * scale),
            16.0 * scale,
            tint,
        );
        mq::draw_text(
            format!("{}. {}", index + 1, kind.name()),
            x + 22.0 * scale,
            y + 8.0 * scale,
            11.5 * scale,
            mq::Color::new(0.80, 0.84, 0.90, 1.0),
        );
        let perk_tag = if level >= 5 {
            " [П+С]"
        } else if level >= 3 {
            " [П]"
        } else {
            ""
        };
        let level_text = format!("{level}/{}{perk_tag}", WEAPON_MAX_LEVEL);
        let level_size = mq::measure_text(&level_text, None, (12.0 * scale) as u16, 1.0);
        mq::draw_text(
            &level_text,
            x + column_w - level_size.width - 46.0 * scale,
            y + 8.0 * scale,
            11.5 * scale,
            if level > 0 {
                mq::Color::new(1.0, 0.86, 0.40, 1.0)
            } else {
                mq::Color::new(0.48, 0.52, 0.60, 1.0)
            },
        );
        if let Some(cost) = meta.weapon_upgrade_cost(*kind) {
            let cost_text = cost.to_string();
            let cost_size = mq::measure_text(&cost_text, None, (12.0 * scale) as u16, 1.0);
            let affordable = meta.gold >= cost;
            mq::draw_text(
                &cost_text,
                x + column_w - cost_size.width - 8.0 * scale,
                y + 8.0 * scale,
                11.5 * scale,
                if affordable {
                    color(COLOR_COIN)
                } else {
                    mq::Color::new(0.42, 0.46, 0.52, 1.0)
                },
            );
        } else {
            let max_size = mq::measure_text("MAX", None, (12.0 * scale) as u16, 1.0);
            mq::draw_text(
                "MAX",
                x + column_w - max_size.width - 8.0 * scale,
                y + 8.0 * scale,
                11.5 * scale,
                mq::Color::new(0.55, 0.85, 0.60, 1.0),
            );
        }
    }

    // Правая колонка: достижения и мастерская.
    let right_x = screen.x * 0.52;
    let right_w = screen.x * 0.42;
    let right_h = (screen.y - 44.0 * scale - top).max(420.0 * scale);
    panel(
        right_x,
        top,
        right_w,
        right_h,
        mq::Color::new(0.30, 0.44, 0.40, 1.0),
    );
    let tab_w = (right_w - 44.0 * scale) * 0.5;
    for (idx, label) in ["ДОСТИЖЕНИЯ", "КОДЕКС"].iter().enumerate() {
        let tx = right_x + 18.0 * scale + idx as f32 * (tab_w + 8.0 * scale);
        let active = profile_tab == idx;
        mq::draw_rectangle(
            tx,
            top + 8.0 * scale,
            tab_w,
            24.0 * scale,
            if active {
                mq::Color::new(0.18, 0.34, 0.36, 0.95)
            } else {
                mq::Color::new(0.10, 0.14, 0.20, 0.85)
            },
        );
        mq::draw_rectangle_lines(
            tx,
            top + 8.0 * scale,
            tab_w,
            24.0 * scale,
            1.4 * scale,
            if active {
                mq::Color::new(0.42, 0.92, 0.82, 0.95)
            } else {
                mq::Color::new(0.28, 0.36, 0.44, 0.70)
            },
        );
        mq::draw_text(
            label,
            tx + 12.0 * scale,
            top + 25.0 * scale,
            13.0 * scale,
            if active {
                mq::WHITE
            } else {
                mq::Color::new(0.62, 0.70, 0.78, 1.0)
            },
        );
    }
    if profile_tab == 1 {
        let (cb, cbo, cr, cg) = meta.codex_counts();
        let sub_w = (right_w - 36.0 * scale - 18.0 * scale) / 4.0;
        let discovered_counts = [cb, cbo, cr, cg];
        for (idx, tab) in CodexTab::ALL.iter().enumerate() {
            let sx = right_x + 18.0 * scale + idx as f32 * (sub_w + 6.0 * scale);
            let active = codex_tab == *tab;
            mq::draw_rectangle(
                sx,
                top + 40.0 * scale,
                sub_w,
                22.0 * scale,
                if active {
                    mq::Color::new(0.20, 0.28, 0.40, 0.95)
                } else {
                    mq::Color::new(0.08, 0.11, 0.16, 0.85)
                },
            );
            let short = match tab {
                CodexTab::Biomes => format!("Биомы {}/24", discovered_counts[0]),
                CodexTab::Bosses => format!("Боссы {}/30", discovered_counts[1]),
                CodexTab::Relics => format!("Рел. {}/48", discovered_counts[2]),
                CodexTab::Gear => format!("Снар. {}/40", discovered_counts[3]),
            };
            draw_text_clipped(
                &short,
                sx + 6.0 * scale,
                top + 55.0 * scale,
                11.0 * scale,
                if active {
                    mq::WHITE
                } else {
                    mq::Color::new(0.65, 0.72, 0.80, 1.0)
                },
                sub_w - 10.0 * scale,
            );
        }
        let entries = codex::entries_for_tab(codex_tab, meta);
        let sel = codex_selected.min(entries.len().saturating_sub(1));
        for row in 0..10 {
            let idx = codex_scroll + row;
            if idx >= entries.len() {
                break;
            }
            let entry = &entries[idx];
            let ry = top + 72.0 * scale + row as f32 * 24.0 * scale;
            let is_sel = idx == sel;
            if is_sel {
                mq::draw_rectangle(
                    right_x + 18.0 * scale,
                    ry,
                    right_w - 36.0 * scale,
                    22.0 * scale,
                    mq::Color::new(0.18, 0.30, 0.38, 0.85),
                );
            }
            let marker = if entry.discovered { "[x]" } else { "[ ]" };
            let tint = if entry.discovered {
                mq::Color::new(0.75, 0.96, 0.84, 1.0)
            } else {
                mq::Color::new(0.55, 0.62, 0.70, 1.0)
            };
            draw_text_clipped(
                &format!("{} {} — {}", marker, entry.title, entry.subtitle),
                right_x + 24.0 * scale,
                ry + 15.0 * scale,
                12.0 * scale,
                tint,
                right_w - 48.0 * scale,
            );
        }
        if let Some(entry) = entries.get(sel) {
            let box_y = top + right_h - 110.0 * scale;
            mq::draw_rectangle(
                right_x + 18.0 * scale,
                box_y,
                right_w - 36.0 * scale,
                96.0 * scale,
                mq::Color::new(0.08, 0.11, 0.16, 0.92),
            );
            draw_text_clipped(
                entry.title,
                right_x + 26.0 * scale,
                box_y + 20.0 * scale,
                14.0 * scale,
                mq::Color::new(0.95, 0.88, 0.55, 1.0),
                right_w - 52.0,
            );
            draw_text_clipped(
                &entry.subtitle,
                right_x + 26.0 * scale,
                box_y + 40.0 * scale,
                12.0 * scale,
                mq::Color::new(0.80, 0.88, 0.95, 1.0),
                right_w - 52.0,
            );
            draw_text_clipped(
                &entry.detail,
                right_x + 26.0 * scale,
                box_y + 60.0 * scale,
                11.5 * scale,
                mq::Color::new(0.70, 0.78, 0.86, 1.0),
                right_w - 52.0,
            );
            draw_text_clipped(
                &format!("Источник: {}", entry.source),
                right_x + 26.0 * scale,
                box_y + 80.0 * scale,
                11.0 * scale,
                mq::Color::new(0.56, 0.74, 0.68, 1.0),
                right_w - 52.0,
            );
        }
        return;
    }
    progress_bar(
        right_x + 18.0 * scale,
        top + 34.0 * scale,
        right_w - 36.0 * scale,
        6.0 * scale,
        summary.achievement_percent() as f32 / 100.0,
        mq::Color::new(0.35, 0.86, 0.72, 1.0),
    );
    for (index, achievement) in Achievement::ALL.iter().enumerate() {
        let col = index % 4;
        let row = index / 4;
        let x = right_x + 12.0 * scale + col as f32 * ((right_w - 24.0 * scale) / 4.0);
        let y = top + 52.0 * scale + row as f32 * 14.5 * scale;
        let unlocked = meta.unlocked(*achievement);
        let tint = if unlocked {
            mq::Color::new(0.72, 0.95, 0.84, 1.0)
        } else {
            mq::Color::new(0.44, 0.50, 0.58, 1.0)
        };
        mq::draw_text(
            if unlocked { "[x]" } else { "[ ]" },
            x,
            y,
            10.5 * scale,
            tint,
        );
        draw_text_clipped(
            achievement.name(),
            x + 22.0 * scale,
            y,
            10.0 * scale,
            tint,
            (right_w - 24.0 * scale) / 4.0 - 26.0 * scale,
        );
    }
    mq::draw_text(
        "МАСТЕРСКАЯ",
        right_x + 18.0 * scale,
        top + right_h - 118.0 * scale,
        14.0 * scale,
        mq::Color::new(0.90, 0.84, 0.66, 1.0),
    );
    progress_bar(
        right_x + 18.0 * scale,
        top + right_h - 108.0 * scale,
        right_w - 36.0 * scale,
        6.0 * scale,
        summary.upgrade_percent() as f32 / 100.0,
        mq::Color::new(0.95, 0.74, 0.30, 1.0),
    );
    for (index, upgrade) in MetaUpgrade::ALL.iter().enumerate() {
        let col = index % 5;
        let row = index / 5;
        let x = right_x + 18.0 * scale + col as f32 * ((right_w - 36.0 * scale) / 5.0);
        let y = top + right_h - 76.0 * scale + row as f32 * 38.0 * scale;
        let level = meta.level(*upgrade);
        mq::draw_text(
            format!("{}", level),
            x,
            y,
            15.0 * scale,
            if level > 0 {
                mq::Color::new(1.0, 0.86, 0.40, 1.0)
            } else {
                mq::Color::new(0.46, 0.50, 0.58, 1.0)
            },
        );
        mq::draw_text(
            upgrade.name(),
            x,
            y + 17.0 * scale,
            10.0 * scale,
            mq::Color::new(0.62, 0.68, 0.76, 1.0),
        );
    }

    mq::draw_text(
        "1-8 — улучшить оружие | ESC — назад | TAB — мастерская | M — звук",
        left_x,
        screen.y - 22.0,
        14.0,
        mq::Color::new(0.48, 0.56, 0.66, 1.0),
    );
}

fn draw_text_clipped(text: &str, x: f32, y: f32, size: f32, color: mq::Color, max_width: f32) {
    let width = mq::measure_text(text, None, size as u16, 1.0).width;
    if width <= max_width {
        mq::draw_text(text, x, y, size, color);
        return;
    }
    let mut clipped = String::new();
    for character in text.chars() {
        let mut probe = clipped.clone();
        probe.push(character);
        if mq::measure_text(format!("{probe}..."), None, size as u16, 1.0).width > max_width {
            break;
        }
        clipped.push(character);
    }
    clipped.push_str("...");
    mq::draw_text(&clipped, x, y, size, color);
}

fn current_utc_day_key() -> u32 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (secs / 86_400) as u32
}

fn draw_title(
    meta: &MetaProgress,
    selected: usize,
    difficulty: Difficulty,
    mutator: RunMutator,
    screen: mq::Vec2,
) {
    let scale = ui_scale(screen);
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);
    text_center(
        "ARENA SURVIVOR: DOMINION",
        screen.y * 0.085,
        48.0 * scale,
        mq::WHITE,
        screen,
    );
    text_center(
        "выбери героя | собери билд | покори арену",
        screen.y * 0.085 + 32.0 * scale,
        20.0 * scale,
        mq::Color::new(0.55, 0.65, 0.75, 1.0),
        screen,
    );

    let (card_width, card_height, _) = hero_card_size(screen);
    let card_rects = hero_card_rects(screen);

    for (index, character) in CharacterKind::ALL.iter().enumerate() {
        let rect = card_rects[index];
        let x = rect.x;
        let y = rect.y;
        let active = index == selected;
        let unlocked = character.is_unlocked(meta);
        let border = if !unlocked {
            mq::Color::new(0.30, 0.32, 0.38, 1.0)
        } else if active {
            mq::Color::new(0.30, 0.85, 0.80, 1.0)
        } else {
            mq::Color::new(0.20, 0.24, 0.30, 1.0)
        };
        mq::draw_rectangle(
            x,
            y,
            card_width,
            card_height,
            mq::Color::new(0.08, 0.10, 0.15, 1.0),
        );
        mq::draw_rectangle_lines(
            x,
            y,
            card_width,
            card_height,
            if active { 3.0 * scale } else { 1.5 * scale },
            border,
        );
        if active {
            let pulse = (mq::get_time() as f32 * 3.0).sin() * 0.5 + 0.5;
            mq::draw_rectangle_lines(
                x - 4.0 * scale,
                y - 4.0 * scale,
                card_width + 8.0 * scale,
                card_height + 8.0 * scale,
                1.0 * scale,
                fade(border, 0.18 + pulse * 0.18),
            );
            glow(
                Vec2::new(x + card_width * 0.5, y + card_height * 0.5),
                card_width * 0.45,
                fade(border, 0.05),
                3,
            );
        }
        draw_hero_icon(
            *character,
            Vec2::new(x + card_width - 30.0 * scale, y + 24.0 * scale),
            26.0 * scale,
            mq::get_time() as f32 + index as f32,
        );
        mq::draw_text(
            format!("{}", index + 1),
            x + 12.0 * scale,
            y + 26.0 * scale,
            20.0 * scale,
            border,
        );
        mq::draw_text(
            character.name(),
            x + 42.0 * scale,
            y + 26.0 * scale,
            20.0 * scale,
            if unlocked { mq::WHITE } else { border },
        );
        draw_text_clipped(
            character.tagline(),
            x + 12.0 * scale,
            y + 48.0 * scale,
            14.0 * scale,
            mq::Color::new(0.62, 0.70, 0.80, 1.0),
            card_width - 64.0 * scale,
        );
        mq::draw_text(
            format!("старт: {}", character.starting_weapon().name()),
            x + 12.0 * scale,
            y + 70.0 * scale,
            15.0 * scale,
            color(character.starting_weapon().color()),
        );
        let mut stats = Stats::default();
        character.apply(&mut stats);
        arena::hero_traits::HeroTrait::for_character(*character).apply(&mut stats);
        mq::draw_text(
            format!(
                "HP {:.0} | броня {:.0} | мощь {:.0}%",
                stats.max_hp,
                stats.armor,
                stats.might * 100.0
            ),
            x + 12.0 * scale,
            y + 93.0 * scale,
            13.0 * scale,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );
        let signature = arena::hero_traits::HeroTrait::for_character(*character);
        mq::draw_text(
            signature.name,
            x + 12.0 * scale,
            y + 115.0 * scale,
            13.0 * scale,
            mq::Color::new(0.40, 0.88, 0.78, 1.0),
        );
        draw_text_clipped(
            signature.description,
            x + 12.0 * scale,
            y + 133.0 * scale,
            11.0 * scale,
            mq::Color::new(0.62, 0.70, 0.80, 1.0),
            card_width - 24.0 * scale,
        );
        if !unlocked {
            let requirement = match character {
                CharacterKind::Arcanist => "открытие: волна 10",
                CharacterKind::Vanguard => "открытие: победа",
                CharacterKind::Engineer => "открытие: 3 реликвии",
                CharacterKind::Chronomancer => "открытие: 3 босса",
                _ => "",
            };
            draw_text_clipped(
                requirement,
                x + 12.0 * scale,
                y + 151.0 * scale,
                12.0 * scale,
                mq::Color::new(0.95, 0.68, 0.35, 1.0),
                card_width - 24.0 * scale,
            );
        }
    }

    let start_y = screen.y * 0.17;
    let diff_y = start_y + card_height * 2.0 + 32.0 * scale;
    let diff_color = match difficulty {
        Difficulty::Normal => mq::Color::new(0.30, 0.85, 0.80, 1.0),
        Difficulty::Cursed => mq::Color::new(0.98, 0.75, 0.30, 1.0),
        Difficulty::Nightmare => mq::Color::new(0.95, 0.35, 0.35, 1.0),
    };
    text_center(
        &format!(
            "сложность: {} (Q / E) - {} | режим (V): {} ({})",
            difficulty.name(),
            difficulty.description(),
            mutator.name(),
            mutator.description()
        ),
        diff_y,
        16.0 * scale,
        diff_color,
        screen,
    );
    let day = current_utc_day_key();
    let (daily_hero, daily_diff, _) = Game::daily_params(day);
    let daily_status = if meta.last_daily_day == day {
        "награда получена"
    } else {
        "+150 зол. за победу"
    };
    text_center(
        &format!(
            "D — ежедневный забег: {}, {}, {}",
            daily_hero.name(),
            daily_diff.name(),
            daily_status
        ),
        diff_y + 28.0 * scale,
        16.0 * scale,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!(
            "золото: {} | достижения: {}/{}",
            meta.gold,
            meta.unlocked_count(),
            Achievement::ALL.len()
        ),
        diff_y + 52.0 * scale,
        16.0 * scale,
        color(COLOR_COIN),
        screen,
    );
    if meta.records.runs > 0 {
        text_center(
            &format!(
                "рекорд: волна {} | убийств {} | забегов {}",
                meta.records.best_wave, meta.records.best_kills, meta.records.runs
            ),
            diff_y + 75.0 * scale,
            14.0 * scale,
            mq::Color::new(0.62, 0.68, 0.78, 1.0),
            screen,
        );
    }
    text_center(
        "долгие цели: слияния • легендарные находки • Кошмар • 10 забегов",
        diff_y + 96.0 * scale,
        12.0 * scale,
        mq::Color::new(0.72, 0.62, 0.88, 1.0),
        screen,
    );
    let actions = title_action_rects(screen);
    let labels = [
        "ИГРАТЬ",
        "ЕЖЕДНЕВНО",
        "ПРОФИЛЬ",
        "МАСТЕРСКАЯ",
        "ЭКИПИРОВКА",
        "НАЗАД",
    ];
    let tints = [
        mq::Color::new(0.35, 0.92, 0.82, 1.0),
        mq::Color::new(0.98, 0.62, 0.35, 1.0),
        mq::Color::new(0.55, 0.80, 1.0, 1.0),
        mq::Color::new(0.95, 0.78, 0.40, 1.0),
        mq::Color::new(0.55, 0.78, 1.0, 1.0),
        mq::Color::new(0.70, 0.72, 0.80, 1.0),
    ];
    for (index, label) in labels.iter().enumerate() {
        draw_action_button(actions[index], label, tints[index], false);
    }
    text_center(
        "1-7 / клик — герой | Enter — старт | C — продолжить | Esc — назад",
        actions[0].y + actions[0].h + 22.0 * scale,
        11.0 * scale,
        mq::Color::new(0.45, 0.52, 0.62, 1.0),
        screen,
    );
}

fn draw_loadout(
    meta: &MetaProgress,
    selected: usize,
    slot: usize,
    page: usize,
    gear_cursor: usize,
    screen: mq::Vec2,
) {
    let scale = ui_scale(screen);
    draw_menu_background(screen, mq::get_time() as f32);
    text_center(
        "АРСЕНАЛ ГЕРОЕВ",
        screen.y * 0.075,
        40.0 * scale,
        mq::WHITE,
        screen,
    );
    text_center(
        "Предбоевой комплект сохраняется отдельно для каждого героя",
        screen.y * 0.075 + 30.0 * scale,
        16.0 * scale,
        mq::Color::new(0.56, 0.68, 0.80, 1.0),
        screen,
    );

    for (index, character) in CharacterKind::ALL.iter().enumerate() {
        let rect = loadout_hero_rects(screen)[index];
        let active = index == selected;
        let unlocked = character.is_unlocked(meta);
        let accent = color(character.starting_weapon().color());
        mq::draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active {
                mq::Color::new(0.10, 0.22, 0.24, 0.98)
            } else {
                mq::Color::new(0.05, 0.08, 0.13, 0.96)
            },
        );
        mq::draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.5 * scale } else { 1.0 * scale },
            if unlocked {
                if active {
                    accent
                } else {
                    mq::Color::new(0.22, 0.31, 0.40, 1.0)
                }
            } else {
                mq::Color::new(0.32, 0.34, 0.38, 1.0)
            },
        );
        draw_text_clipped(
            character.name(),
            rect.x + 8.0 * scale,
            rect.y + rect.h * 0.62,
            15.0 * scale,
            if unlocked {
                mq::WHITE
            } else {
                mq::Color::new(0.46, 0.48, 0.54, 1.0)
            },
            rect.w - 16.0 * scale,
        );
    }

    let character = CharacterKind::ALL[selected.min(CharacterKind::ALL.len() - 1)];
    let panel_x = screen.x * 0.04;
    let panel_y = screen.y * 0.225;
    let panel_w = screen.x * 0.25;
    let panel_h = screen.y * 0.59;
    panel(
        panel_x,
        panel_y,
        panel_w,
        panel_h,
        color(character.starting_weapon().color()),
    );
    let slots = meta.loadout(character);
    let preview_time = mq::get_time() as f32;
    let hero_center = Vec2::new(panel_x + panel_w * 0.5, panel_y + 58.0 * scale);
    draw_hero_icon(character, hero_center, 50.0 * scale, preview_time);
    for (index, item) in slots.iter().enumerate() {
        if let Some(item) = item {
            let offset = if index == 0 { -44.0 } else { 44.0 };
            draw_gear_preview(
                *item,
                hero_center + Vec2::new(offset * scale, -7.0 * scale),
                13.0 * scale,
                preview_time + index as f32 * 0.7,
            );
        }
    }
    let hero_name_size = mq::measure_text(character.name(), None, (21.0 * scale) as u16, 1.0);
    mq::draw_text(
        character.name(),
        panel_x + (panel_w - hero_name_size.width) * 0.5,
        panel_y + 112.0 * scale,
        21.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "СЛОТЫ ЭКИПИРОВКИ",
        panel_x + 18.0 * scale,
        panel_y + 148.0 * scale,
        14.0 * scale,
        mq::Color::new(0.58, 0.72, 0.84, 1.0),
    );
    let slot_rects = loadout_slot_rects(screen);
    for index in 0..2 {
        let rect = slot_rects[index];
        let active = index == slot;
        mq::draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active {
                mq::Color::new(0.10, 0.22, 0.24, 0.98)
            } else {
                mq::Color::new(0.045, 0.07, 0.11, 0.98)
            },
        );
        mq::draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.5 * scale } else { 1.0 * scale },
            if active {
                mq::Color::new(0.35, 0.92, 0.82, 1.0)
            } else {
                mq::Color::new(0.28, 0.36, 0.46, 1.0)
            },
        );
        let label = slots[index].map(GearKind::name).unwrap_or("пусто");
        draw_text_clipped(
            &format!("{}: {}", index + 1, label),
            rect.x + 10.0 * scale,
            rect.y + rect.h * 0.60,
            14.0 * scale,
            mq::WHITE,
            rect.w - 20.0 * scale,
        );
    }

    let equipped = loadout_stats(meta, character, slots);
    let candidate_index = page * 20 + gear_cursor.min(19);
    let candidate = GearKind::ALL
        .get(candidate_index)
        .copied()
        .filter(|item| meta.is_gear_discovered(*item));
    let mut preview_slots = slots;
    if let Some(item) = candidate {
        preview_slots[slot.min(1)] = Some(item);
    }
    let preview = loadout_stats(meta, character, preview_slots);
    let stat_rows = [
        ("Здоровье", equipped.max_hp, preview.max_hp),
        ("Броня", equipped.armor, preview.armor),
        ("Скорость", equipped.move_speed, preview.move_speed),
        ("Мощь", equipped.might * 100.0, preview.might * 100.0),
        ("Площадь", equipped.area * 100.0, preview.area * 100.0),
        (
            "Крит. шанс",
            equipped.crit_chance * 100.0,
            preview.crit_chance * 100.0,
        ),
    ];
    let stats_y = panel_y + panel_h - 138.0 * scale;
    mq::draw_text(
        "СТАТЫ / СРАВНЕНИЕ",
        panel_x + 18.0 * scale,
        stats_y,
        14.0 * scale,
        mq::Color::new(0.58, 0.72, 0.84, 1.0),
    );
    for (row, (label, current, next)) in stat_rows.iter().enumerate() {
        let delta = next - current;
        let sign = if delta > 0.01 { "+" } else { "" };
        let value = if delta.abs() < 0.01 {
            format!("{current:.0}")
        } else {
            format!("{current:.0}  ->  {next:.0} ({sign}{delta:.0})")
        };
        mq::draw_text(
            format!("{label}: {value}"),
            panel_x + 18.0 * scale,
            stats_y + (22.0 + row as f32 * 17.0) * scale,
            12.0 * scale,
            if delta > 0.01 {
                mq::Color::new(0.42, 0.94, 0.72, 1.0)
            } else if delta < -0.01 {
                mq::Color::new(1.0, 0.62, 0.48, 1.0)
            } else {
                mq::Color::new(0.74, 0.80, 0.88, 1.0)
            },
        );
    }

    let grid = loadout_gear_rects(screen);
    mq::draw_text(
        format!(
            "КАТАЛОГ СНАРЯЖЕНИЯ  |  СТРАНИЦА {}/2  |  ЯЧЕЙКА {}",
            page + 1,
            slot + 1
        ),
        screen.x * 0.31,
        screen.y * 0.205,
        16.0 * scale,
        mq::Color::new(0.70, 0.82, 0.92, 1.0),
    );
    for (index, rect) in grid.iter().enumerate() {
        let gear_index = page * 20 + index;
        let item = GearKind::ALL[gear_index];
        let active = index == gear_cursor;
        let is_equipped = slots.contains(&Some(item));
        let unlocked = meta.is_gear_discovered(item);
        let card_fill = if !unlocked {
            mq::Color::new(0.035, 0.045, 0.065, 0.96)
        } else if is_equipped {
            mq::Color::new(0.08, 0.17, 0.16, 0.98)
        } else if active {
            mq::Color::new(0.10, 0.19, 0.25, 0.98)
        } else {
            mq::Color::new(0.045, 0.07, 0.11, 0.96)
        };
        let card_border = if !unlocked {
            mq::Color::new(0.18, 0.22, 0.28, 1.0)
        } else if is_equipped {
            mq::Color::new(0.34, 0.86, 0.68, 1.0)
        } else if active {
            mq::Color::new(0.38, 0.78, 1.0, 1.0)
        } else {
            mq::Color::new(0.22, 0.31, 0.42, 1.0)
        };
        mq::draw_rectangle(rect.x, rect.y, rect.w, rect.h, card_fill);
        mq::draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.2 * scale } else { 1.0 * scale },
            card_border,
        );
        let name = if !unlocked {
            format!("ЗАКРЫТО · {}", item.name())
        } else if is_equipped {
            format!("НАДЕТО · {}", item.name())
        } else {
            item.name().to_owned()
        };
        draw_text_clipped(
            &name,
            rect.x + 10.0 * scale,
            rect.y + 24.0 * scale,
            14.0 * scale,
            if unlocked {
                mq::WHITE
            } else {
                mq::Color::new(0.42, 0.48, 0.58, 1.0)
            },
            rect.w - 20.0 * scale,
        );
        draw_text_clipped(
            if unlocked {
                item.description()
            } else {
                "Откройте предмет, найдя его в забеге"
            },
            rect.x + 10.0 * scale,
            rect.y + 48.0 * scale,
            11.0 * scale,
            mq::Color::new(0.58, 0.68, 0.80, 1.0),
            rect.w - 20.0 * scale,
        );
    }
    draw_action_button(
        loadout_start_rect(screen),
        "В БОЙ",
        mq::Color::new(0.35, 0.92, 0.82, 1.0),
        false,
    );
    text_center(
        "1-7 — герой | Q/E — слот | стрелки — предмет | Enter — надеть | Backspace — снять | TAB — каталог | F — в бой",
        screen.y - 12.0 * scale,
        12.0 * scale,
        mq::Color::new(0.52, 0.62, 0.74, 1.0),
        screen,
    );
}

fn draw_meta_shop(meta: &MetaProgress, message: &str, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);

    text_center(
        "ПОСТОЯННЫЕ УЛУЧШЕНИЯ",
        screen.y * 0.10,
        40.0 * scale,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!("золото: {}", meta.gold),
        screen.y * 0.10 + 40.0 * scale,
        24.0 * scale,
        color(COLOR_COIN),
        screen,
    );

    let row_height = 43.0 * scale;
    let start_y = screen.y * 0.20;
    let left = screen.x * 0.16;
    let width = screen.x * 0.68;

    for (index, upgrade) in MetaUpgrade::ALL.iter().enumerate() {
        let y = start_y + index as f32 * row_height;
        let level = meta.level(*upgrade);
        let maxed = meta.maxed(*upgrade);
        let cost = upgrade.cost(level);
        let affordable = !maxed && meta.gold >= cost;
        let row_color = if affordable {
            mq::Color::new(0.09, 0.13, 0.18, 1.0)
        } else {
            mq::Color::new(0.06, 0.07, 0.09, 1.0)
        };
        mq::draw_rectangle(left, y, width, row_height - 6.0, row_color);
        if affordable {
            mq::draw_rectangle_lines(
                left,
                y,
                width,
                row_height - 6.0 * scale,
                1.5 * scale,
                mq::Color::new(0.30, 0.85, 0.80, 0.8),
            );
        }
        mq::draw_text(
            format!("{}", index + 1),
            left + 12.0 * scale,
            y + 25.0 * scale,
            20.0 * scale,
            if affordable {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.35, 0.40, 0.48, 1.0)
            },
        );
        mq::draw_text(
            upgrade.name(),
            left + 44.0 * scale,
            y + 22.0 * scale,
            19.0 * scale,
            mq::WHITE,
        );
        mq::draw_text(
            upgrade.description(),
            left + 44.0 * scale,
            y + 38.0 * scale,
            13.0 * scale,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );

        for pip in 0..MetaUpgrade::MAX_LEVEL {
            let pip_x = left + width * 0.52 + pip as f32 * 15.0 * scale;
            let pip_color = if pip < level {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.18, 0.22, 0.28, 1.0)
            };
            mq::draw_rectangle(
                pip_x,
                y + 11.0 * scale,
                10.0 * scale,
                18.0 * scale,
                pip_color,
            );
        }

        let label = if maxed {
            "МАКС".to_string()
        } else {
            format!("{} зол.", cost)
        };
        let label_color = if maxed {
            mq::Color::new(0.55, 0.62, 0.72, 1.0)
        } else if affordable {
            color(COLOR_COIN)
        } else {
            mq::Color::new(0.45, 0.35, 0.30, 1.0)
        };
        let measured = mq::measure_text(&label, None, (18.0 * scale) as u16, 1.0);
        mq::draw_text(
            &label,
            left + width - measured.width - 12.0 * scale,
            y + 27.0 * scale,
            17.0 * scale,
            label_color,
        );
    }

    if !message.is_empty() {
        text_center(
            message,
            start_y + MetaUpgrade::ALL.len() as f32 * row_height + 16.0 * scale,
            19.0 * scale,
            color(COLOR_COIN),
            screen,
        );
    }

    text_center(
        "1-0 - купить | TAB / ESC / ENTER - назад",
        screen.y - 22.0 * scale,
        19.0 * scale,
        mq::Color::new(0.55, 0.62, 0.72, 1.0),
        screen,
    );
}

fn draw_background_stars(screen: mq::Vec2) {
    for index in 0..90 {
        let x = (index as f32 * 613.7) % screen.x;
        let y = (index as f32 * 271.3) % screen.y;
        let alpha = 0.05 + ((index % 5) as f32) * 0.015;
        mq::draw_circle(x, y, 1.4, mq::Color::new(0.7, 0.8, 1.0, alpha));
    }
}

// ------------------------------------------------------------------- забег

fn draw_weather(game: &Game, screen: Vec2, time: f32, quality: arena::visual::Quality) {
    let biome = biomes::for_wave(game.wave);
    let width = screen.x;
    let height = screen.y;
    let base_y = screen.y * 0.18;
    let weather_particles = match quality {
        arena::visual::Quality::Low => 18,
        arena::visual::Quality::Medium => 36,
        arena::visual::Quality::High => 54,
        arena::visual::Quality::Ultra => 72,
    };
    for index in 0..weather_particles {
        let seed = index as f32;
        let depth = 0.35 + (seed % 4.0) * 0.16;
        match biome.kind {
            biomes::BiomeKind::FrozenSanctum | biomes::BiomeKind::FrostPeak => {
                let x = (seed * 173.0 + time * 14.0 * depth) % width;
                let y = (seed * 71.0 + time * 34.0 * depth) % height;
                mq::draw_circle(
                    x,
                    y,
                    1.4 + depth * 1.6,
                    mq::Color::new(0.85, 0.95, 1.0, 0.20 + depth * 0.30),
                );
            }
            biomes::BiomeKind::AshenFoundry
            | biomes::BiomeKind::CrimsonCitadel
            | biomes::BiomeKind::ObsidianForge
            | biomes::BiomeKind::SolarBastion
            | biomes::BiomeKind::IronCitadel
            | biomes::BiomeKind::DawnCitadel => {
                let x = (seed * 151.0 + (time * 9.0 + seed).sin() * 24.0) % width;
                let y = height - ((seed * 61.0 + time * (22.0 + depth * 20.0)) % height);
                let tint = if biome.kind == biomes::BiomeKind::AshenFoundry {
                    mq::Color::new(1.0, 0.62, 0.25, 0.30 + depth * 0.35)
                } else {
                    mq::Color::new(1.0, 0.35, 0.42, 0.28 + depth * 0.35)
                };
                mq::draw_circle(x, y, 1.2 + depth * 1.3, tint);
            }
            biomes::BiomeKind::VerdantRift
            | biomes::BiomeKind::CrimsonMarsh
            | biomes::BiomeKind::StarlightGlade
            | biomes::BiomeKind::VenomHollow => {
                let x = (seed * 197.0 + (time * 12.0 + seed * 0.8).sin() * 30.0) % width;
                let y = (seed * 83.0 + (time * 8.0 + seed).cos() * 26.0) % height;
                mq::draw_circle(
                    x,
                    y,
                    1.5 + depth * 1.5,
                    mq::Color::new(0.45, 0.95, 0.55, 0.16 + depth * 0.22),
                );
            }
            biomes::BiomeKind::SunkenArchive
            | biomes::BiomeKind::AstralVault
            | biomes::BiomeKind::RunicSanctuary
            | biomes::BiomeKind::AstralNexus => {
                let x = (seed * 139.0 + (time * 10.0 + seed).sin() * 18.0) % width;
                let y = height - ((seed * 47.0 + time * (18.0 + depth * 16.0)) % height);
                mq::draw_circle_lines(
                    x,
                    y,
                    2.0 + depth * 3.0,
                    1.0,
                    mq::Color::new(0.55, 0.90, 1.0, 0.18 + depth * 0.24),
                );
            }
            biomes::BiomeKind::VoidCore
            | biomes::BiomeKind::AbyssalRift
            | biomes::BiomeKind::ShadowCatacomb
            | biomes::BiomeKind::DuskHollow => {
                let angle = seed * 2.3 + time * (0.25 + depth * 0.2);
                let radius = 120.0 + (seed * 37.0) % 420.0;
                let x = width * 0.5 + angle.cos() * radius;
                let y = height * 0.5 + angle.sin() * radius * 0.6;
                mq::draw_circle(
                    x,
                    y,
                    1.4 + depth * 1.8,
                    mq::Color::new(0.72, 0.45, 1.0, 0.14 + depth * 0.22),
                );
            }
            biomes::BiomeKind::CrystalAbyss
            | biomes::BiomeKind::StormSpire
            | biomes::BiomeKind::AetherSpire
            | biomes::BiomeKind::ThunderPlateau => {
                if matches!(
                    biome.kind,
                    biomes::BiomeKind::StormSpire | biomes::BiomeKind::ThunderPlateau
                ) {
                    let x = (seed * 167.0 + time * 60.0 * depth) % width;
                    let y = (seed * 59.0 + time * 130.0 * depth) % height;
                    mq::draw_line(
                        x,
                        y,
                        x - 6.0 * depth,
                        y + 22.0 * depth,
                        1.0,
                        mq::Color::new(0.75, 0.85, 1.0, 0.10 + depth * 0.18),
                    );
                } else {
                    let x = (seed * 181.0 + (time * 16.0 + seed).sin() * 12.0) % width;
                    let y = (seed * 67.0 + time * (26.0 + depth * 22.0)) % height;
                    let shimmer = (time * 3.0 + seed).sin() * 0.5 + 0.5;
                    draw_triangle(
                        Vec2::new(x, y),
                        Vec2::new(x + 2.0 + depth * 2.0, y + 5.0 + depth * 3.0),
                        Vec2::new(x - 2.0 - depth * 2.0, y + 5.0 + depth * 3.0),
                        mq::Color::new(0.65, 0.90, 1.0, 0.12 + shimmer * 0.20),
                    );
                }
            }
        }
    }
    if biome.kind == biomes::BiomeKind::StormSpire {
        let flash = (time * 0.9).sin().powi(24);
        if flash > 0.02 {
            mq::draw_rectangle(
                0.0,
                0.0,
                width,
                height,
                mq::Color::new(0.85, 0.90, 1.0, flash * 0.10),
            );
        }
    }
    let _ = base_y;
}

#[allow(clippy::too_many_arguments)]
fn draw_ui_screen(
    screen: &Screen,
    meta: &MetaProgress,
    saved_mutator: RunMutator,
    profile_tab: usize,
    codex_tab: CodexTab,
    codex_selected: usize,
    codex_scroll: usize,
    screen_size: mq::Vec2,
) {
    match screen {
        Screen::MainMenu { selected } => draw_main_menu(meta, *selected, screen_size),
        Screen::Title {
            selected,
            difficulty,
        } => draw_title(meta, *selected, *difficulty, saved_mutator, screen_size),
        Screen::MetaShop { message, .. } => draw_meta_shop(meta, message, screen_size),
        Screen::Loadout {
            selected,
            slot,
            page,
            gear_cursor,
            ..
        } => draw_loadout(meta, *selected, *slot, *page, *gear_cursor, screen_size),
        Screen::Profile { .. } => draw_profile(
            meta,
            profile_tab,
            codex_tab,
            codex_selected,
            codex_scroll,
            screen_size,
        ),
    }
}

fn draw_run(
    game: &Game,
    screen: mq::Vec2,
    muted: bool,
    quality: arena::visual::Quality,
    target: Option<&mq::RenderTarget>,
) {
    if let Some(target) = target {
        let mut camera =
            mq::Camera2D::from_display_rect(mq::Rect::new(0.0, 0.0, screen.x, screen.y));
        camera.render_target = Some(target.clone());
        mq::set_camera(&camera);
        draw_run_scene(game, screen, muted, quality);
        mq::set_default_camera();
        mq::clear_background(mq::Color::new(0.02, 0.03, 0.05, 1.0));
        mq::draw_texture_ex(
            &target.texture,
            0.0,
            0.0,
            mq::WHITE,
            mq::DrawTextureParams {
                dest_size: Some(screen),
                flip_y: true,
                ..Default::default()
            },
        );
    } else {
        draw_run_scene(game, screen, muted, quality);
    }
}

fn draw_run_scene(game: &Game, screen: mq::Vec2, muted: bool, quality: arena::visual::Quality) {
    let screen_size = to_math(screen);
    mq::clear_background(mq::Color::new(0.02, 0.03, 0.05, 1.0));
    draw_run_backdrop(game, screen_size, mq::get_time() as f32, quality);
    draw_arena(game, screen_size, quality);
    draw_aura(game, screen_size);
    draw_pickups(game, screen_size);
    draw_particles(game, screen_size, quality);
    draw_bullets(game, screen_size);
    draw_enemies(game, screen_size, quality);
    draw_enemy_bullets(game, screen_size);
    draw_mines(game, screen_size);
    draw_hazards(game, screen_size);
    draw_boss_beams(game, screen_size);
    draw_orbs(game, screen_size);
    draw_fusion_vfx(game, screen_size, quality);
    draw_player(game, screen_size, quality);
    draw_float_texts(game, screen_size);
    draw_weather(game, screen_size, mq::get_time() as f32, quality);
    draw_vignette(screen_size);

    draw_hud(game, screen);
    draw_ability(game, screen);
    draw_minimap(game, screen);
    draw_low_hp_vignette(game, screen);
    if game.flash > 0.0 {
        mq::draw_rectangle(
            0.0,
            0.0,
            screen.x,
            screen.y,
            mq::Color::new(1.0, 0.85, 0.85, game.flash * 0.22),
        );
    }

    if muted {
        let text = "звук: выкл (M)";
        let size = mq::measure_text(text, None, 15, 1.0);
        mq::draw_text(
            text,
            screen.x - size.width - 22.0,
            screen.y - 64.0,
            15.0,
            mq::Color::new(0.55, 0.55, 0.62, 1.0),
        );
    }

    match &game.state {
        State::LevelUp(choices) => draw_level_up(game, choices, screen),
        State::Shop => draw_intermission_shop(game, screen),
        State::GameOver => draw_end_screen(game, false, screen),
        State::Victory => draw_end_screen(game, true, screen),
        State::Paused => draw_pause_screen(screen),
        State::Playing => {}
    }
    draw_crosshair();
}

/// Красная рамка при низком HP.
fn draw_low_hp_vignette(game: &Game, screen: mq::Vec2) {
    let hp = game.hp_fraction();
    if hp >= 0.35 {
        return;
    }
    let pulse = ((mq::get_time() as f32 * 4.0).sin() * 0.5 + 0.5) * 0.25;
    let strength = (0.35 - hp) / 0.35;
    let alpha = 0.15 + pulse * strength;
    let color = mq::Color::new(0.9, 0.1, 0.15, alpha);
    mq::draw_rectangle_lines(2.0, 2.0, screen.x - 4.0, screen.y - 4.0, 10.0, color);
    mq::draw_rectangle(
        0.0,
        screen.y - 60.0,
        screen.x,
        60.0,
        mq::Color::new(0.6, 0.05, 0.1, alpha * 0.5),
    );
}

#[derive(Debug, Clone, Copy)]
struct UiRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl UiRect {
    fn contains(self, point: (f32, f32)) -> bool {
        point.0 >= self.x
            && point.0 <= self.x + self.w
            && point.1 >= self.y
            && point.1 <= self.y + self.h
    }
}

fn pointer_click() -> Option<(f32, f32)> {
    if mq::is_mouse_button_pressed(mq::MouseButton::Left) {
        Some(mq::mouse_position())
    } else {
        None
    }
}

fn pointer_hover(rect: UiRect) -> bool {
    rect.contains(mq::mouse_position())
}

fn pause_action_rects(screen: mq::Vec2) -> [UiRect; 4] {
    let scale = ui_scale(screen);
    let width = 560.0 * scale;
    let height = 330.0 * scale;
    let x = (screen.x - width) / 2.0;
    let y = (screen.y - height) / 2.0;
    [
        UiRect {
            x: x + 20.0 * scale,
            y: y + 98.0 * scale,
            w: width - 40.0 * scale,
            h: 30.0 * scale,
        },
        UiRect {
            x: x + 20.0 * scale,
            y: y + 130.0 * scale,
            w: width - 40.0 * scale,
            h: 30.0 * scale,
        },
        UiRect {
            x: x + 20.0 * scale,
            y: y + 162.0 * scale,
            w: width - 40.0 * scale,
            h: 30.0 * scale,
        },
        UiRect {
            x: x + 20.0 * scale,
            y: y + 194.0 * scale,
            w: width - 40.0 * scale,
            h: 30.0 * scale,
        },
    ]
}

fn meta_shop_row_rects(screen: mq::Vec2) -> Vec<UiRect> {
    let row_height = 43.0 * ui_scale(screen);
    let start_y = screen.y * 0.20;
    let left = screen.x * 0.16;
    let width = screen.x * 0.68;
    (0..MetaUpgrade::ALL.len())
        .map(|index| UiRect {
            x: left,
            y: start_y + index as f32 * row_height,
            w: width,
            h: row_height - 6.0,
        })
        .collect()
}

fn intermission_shop_card_rects(screen: mq::Vec2, count: usize) -> Vec<UiRect> {
    let scale = ui_scale(screen);
    let card_width = 220.0 * scale;
    let card_height = 190.0 * scale;
    let gap = 16.0 * scale;
    let total = card_width * count as f32 + gap * count.saturating_sub(1) as f32;
    let start_x = (screen.x - total) / 2.0;
    let y = screen.y * 0.36;
    (0..count)
        .map(|index| UiRect {
            x: start_x + index as f32 * (card_width + gap),
            y,
            w: card_width,
            h: card_height,
        })
        .collect()
}

fn level_up_card_rects(screen: mq::Vec2, count: usize) -> Vec<UiRect> {
    let scale = ui_scale(screen);
    let card_width = 280.0 * scale;
    let card_height = 170.0 * scale;
    let gap = 24.0 * scale;
    let total = card_width * count as f32 + gap * count.saturating_sub(1) as f32;
    let start_x = (screen.x - total) / 2.0;
    let card_y = screen.y * 0.36;
    (0..count)
        .map(|index| UiRect {
            x: start_x + index as f32 * (card_width + gap),
            y: card_y,
            w: card_width,
            h: card_height,
        })
        .collect()
}

fn end_action_rects(screen: mq::Vec2) -> (UiRect, UiRect, UiRect) {
    let scale = ui_scale(screen);
    let width = 156.0 * scale;
    let height = 40.0 * scale;
    let gap = 16.0 * scale;
    let total = width * 3.0 + gap * 2.0;
    let x = (screen.x - total) / 2.0;
    let y = screen.y * 0.38 + 224.0 * scale;
    (
        UiRect {
            x,
            y,
            w: width,
            h: height,
        },
        UiRect {
            x: x + width + gap,
            y,
            w: width,
            h: height,
        },
        UiRect {
            x: x + (width + gap) * 2.0,
            y,
            w: width,
            h: height,
        },
    )
}

fn draw_action_button(rect: UiRect, label: &str, accent: mq::Color, hot: bool) {
    let scale = ui_scale(mq::vec2(mq::screen_width(), mq::screen_height()));
    let hover = hot || pointer_hover(rect);
    let base = if hover {
        mq::Color::new(0.11, 0.23, 0.25, 0.99)
    } else {
        mq::Color::new(0.045, 0.070, 0.105, 0.98)
    };
    mq::draw_rectangle(
        rect.x + 2.0 * scale,
        rect.y + 3.0 * scale,
        rect.w,
        rect.h,
        fade(mq::BLACK, 0.62),
    );
    draw_vertical_gradient(rect.x, rect.y, rect.w, rect.h, shade(base, 1.32, 1.0), base);
    mq::draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if hover { 2.2 * scale } else { 1.25 * scale },
        if hover {
            accent
        } else {
            mq::Color::new(0.34, 0.43, 0.52, 1.0)
        },
    );
    mq::draw_line(
        rect.x + 8.0 * scale,
        rect.y + 2.0 * scale,
        rect.x + rect.w - 8.0 * scale,
        rect.y + 2.0 * scale,
        1.0 * scale,
        fade(mq::WHITE, if hover { 0.24 } else { 0.10 }),
    );
    for side in [0.0f32, 1.0] {
        let cx = rect.x + (if side == 0.0 { 7.0 } else { rect.w - 7.0 }) * scale;
        mq::draw_circle(cx, rect.y + rect.h * 0.5, 2.0 * scale, fade(accent, 0.78));
    }
    if hover {
        glow(
            Vec2::new(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5),
            rect.w * 0.48,
            fade(accent, 0.13),
            2,
        );
    }
    let font_size = (16.0 * scale).round().max(1.0) as u16;
    let measured = mq::measure_text(label, None, font_size, 1.0);
    mq::draw_text(
        label,
        rect.x + (rect.w - measured.width) / 2.0,
        rect.y + 26.0 * scale,
        16.0 * scale,
        if hover {
            mq::WHITE
        } else {
            mq::Color::new(0.78, 0.86, 0.92, 1.0)
        },
    );
}

fn draw_pause_screen(screen: mq::Vec2) {
    let scale = ui_scale(screen);
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.82),
    );
    let width = 560.0 * scale;
    let height = 330.0 * scale;
    let x = (screen.x - width) / 2.0;
    let y = (screen.y - height) / 2.0;
    panel(x, y, width, height, mq::Color::new(0.35, 0.85, 0.78, 1.0));
    mq::draw_text(
        "ПАУЗА",
        x + 24.0 * scale,
        y + 52.0 * scale,
        40.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "забег сохранён — можно вернуться к охоте",
        x + 26.0 * scale,
        y + 78.0 * scale,
        14.0 * scale,
        mq::Color::new(0.58, 0.68, 0.76, 1.0),
    );
    let buttons = pause_action_rects(screen);
    let entries = [
        ("ПРОДОЛЖИТЬ", "Esc / P"),
        ("ЗАНОВО", "R"),
        ("В ПРОФИЛЬ ИГРОКА", "Q"),
        ("В ГЛАВНОЕ МЕНЮ", "E"),
    ];
    for (index, (label, key)) in entries.iter().enumerate() {
        let rect = buttons[index];
        draw_action_button(rect, label, mq::Color::new(0.35, 0.92, 0.82, 1.0), false);
        mq::draw_text(
            *key,
            rect.x + rect.w - 64.0 * scale,
            rect.y + 26.0 * scale,
            13.0 * scale,
            mq::Color::new(0.55, 0.72, 0.72, 1.0),
        );
    }
    mq::draw_text(
        "M — звук | F11 — полный экран | клик мышью тоже работает",
        x + 24.0 * scale,
        y + height - 22.0 * scale,
        13.0 * scale,
        mq::Color::new(0.62, 0.70, 0.78, 1.0),
    );
}

fn draw_toasts(toasts: &[(String, f32)], screen: mq::Vec2) {
    for (index, (text, life)) in toasts.iter().enumerate() {
        let alpha = life.clamp(0.0, 1.0);
        let color = mq::Color::new(0.98, 0.85, 0.35, alpha);
        let measured = mq::measure_text(text, None, 20, 1.0);
        mq::draw_text(
            text,
            (screen.x - measured.width) / 2.0,
            36.0 + index as f32 * 28.0,
            20.0,
            color,
        );
    }
}

fn fade(c: mq::Color, alpha: f32) -> mq::Color {
    mq::Color::new(c.r, c.g, c.b, c.a * alpha.clamp(0.0, 1.0))
}

fn shade(c: mq::Color, factor: f32, alpha: f32) -> mq::Color {
    mq::Color::new(
        (c.r * factor).clamp(0.0, 1.0),
        (c.g * factor).clamp(0.0, 1.0),
        (c.b * factor).clamp(0.0, 1.0),
        alpha,
    )
}

fn safe_dir(v: Vec2) -> Vec2 {
    if v.len_sq() > 1e-8 {
        v.normalized()
    } else {
        Vec2::new(1.0, 0.0)
    }
}

fn draw_triangle(a: Vec2, b: Vec2, c: Vec2, color: mq::Color) {
    mq::draw_triangle(
        mq::vec2(a.x, a.y),
        mq::vec2(b.x, b.y),
        mq::vec2(c.x, c.y),
        color,
    );
}

fn point_visible(pos: Vec2, margin: f32, screen: Vec2) -> bool {
    pos.x + margin >= 0.0
        && pos.y + margin >= 0.0
        && pos.x - margin <= screen.x
        && pos.y - margin <= screen.y
}

fn segment_visible(start: Vec2, end: Vec2, margin: f32, screen: Vec2) -> bool {
    start.x.max(end.x) + margin >= 0.0
        && start.y.max(end.y) + margin >= 0.0
        && start.x.min(end.x) - margin <= screen.x
        && start.y.min(end.y) - margin <= screen.y
}

fn draw_shadow(pos: Vec2, radius: f32, alpha: f32) {
    mq::draw_circle(
        pos.x,
        pos.y + radius * 0.85,
        radius * 1.05,
        mq::Color::new(0.0, 0.0, 0.0, alpha),
    );
}

fn draw_health_bar(pos: Vec2, radius: f32, fraction: f32, accent: mq::Color) {
    let width = radius * 2.0;
    let x = pos.x - radius;
    let y = pos.y - radius - 10.0;
    mq::draw_rectangle(
        x - 1.0,
        y - 1.0,
        width + 2.0,
        6.0,
        mq::Color::new(0.03, 0.04, 0.06, 0.9),
    );
    mq::draw_rectangle(x, y, width, 4.0, mq::Color::new(0.10, 0.12, 0.16, 1.0));
    let filled = width * fraction.clamp(0.0, 1.0);
    mq::draw_rectangle(x, y, filled, 4.0, shade(accent, 0.65, 1.0));
    mq::draw_rectangle(x, y, filled, 2.0, mix(accent, mq::WHITE, 0.25));
    for tick in 1..4 {
        let tx = x + width * tick as f32 / 4.0;
        mq::draw_line(tx, y, tx, y + 4.0, 1.0, mq::Color::new(0.0, 0.0, 0.0, 0.35));
    }
    if filled > 0.0 {
        mq::draw_circle(x + filled, y + 2.0, 2.2, fade(mq::WHITE, 0.65));
    }
}

fn draw_eye(pos: Vec2, direction: Vec2, radius: f32, color: mq::Color) {
    let eye = pos + direction * radius * 0.42;
    mq::draw_circle(eye.x, eye.y, radius * 0.28, color);
    mq::draw_circle(
        eye.x + direction.x * radius * 0.10,
        eye.y + direction.y * radius * 0.10,
        radius * 0.12,
        mq::Color::new(0.02, 0.02, 0.03, 1.0),
    );
}

// Boss bodies use six anatomical rig families with per-archetype proportions,
// appendage counts and core placement. Phase changes open armor and extend forms.
fn draw_boss_anatomy_v9(
    pos: Vec2,
    r: f32,
    archetype: arena::bosses::BossArchetype,
    time: f32,
    phase: u8,
    accent: mq::Color,
) {
    let id = archetype.index();
    let family = id % 6;
    let phase = phase.clamp(1, 3);
    let dark = shade(accent, 0.38, 1.0);
    let mid = shade(accent, 0.72, 1.0);
    let bright = shade(accent, 1.35, 1.0);
    let spread = 0.78 + (id % 5) as f32 * 0.075;
    let lift = 0.72 + (id % 4) as f32 * 0.10;
    let pulse = (time * (1.3 + id as f32 * 0.013)).sin() * 0.06;
    match family {
        0 => {
            // plated tyrant: broad shoulders, heavy legs, crown horns
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + Vec2::new(s * r * spread, -r * 0.22);
                let elbow = pos + Vec2::new(s * r * (spread + 0.38), r * 0.10);
                let fist = pos + Vec2::new(s * r * (spread + 0.52), r * 0.60);
                draw_art_segment(shoulder, elbow, r * 0.31, dark, bright);
                draw_art_segment(elbow, fist, r * 0.26, mid, bright);
                draw_art_plate(shoulder, r * 0.42, 6, s * 0.3, mid, bright);
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.38, r * 0.45),
                    pos + Vec2::new(s * r * 0.48, r * (lift + 0.55)),
                    r * 0.30,
                    dark,
                    bright,
                );
                let horn = pos + Vec2::new(s * r * 0.44, -r * 0.80);
                draw_art_segment(
                    horn,
                    horn + Vec2::new(s * r * 0.42, -r * (0.35 + phase as f32 * 0.10)),
                    r * 0.16,
                    mid,
                    bright,
                );
            }
            draw_art_plate(pos, r * 0.70, 7, time * 0.05, dark, bright);
        }
        1 => {
            // quadruped beast: long spine, four articulated limbs, tail
            for s in [-1.0f32, 1.0] {
                for front in [false, true] {
                    let x = if front { 0.40 } else { -0.46 };
                    let hip = pos + Vec2::new(x * r, s * r * 0.32);
                    let knee =
                        hip + Vec2::new(if front { 0.28 } else { -0.24 }, r * 0.48) * s.signum();
                    let paw = knee + Vec2::new(0.10 * r, r * 0.42);
                    draw_art_segment(hip, knee, r * 0.24, dark, bright);
                    draw_art_segment(knee, paw, r * 0.18, mid, bright);
                    draw_art_plate(paw, r * 0.20, 4, 0.0, dark, bright);
                }
            }
            mq::draw_ellipse(pos.x, pos.y, r * 1.52, r * 0.76, 0.0, mid);
            draw_art_segment(
                pos + Vec2::new(-r * 0.68, 0.0),
                pos + Vec2::new(-r * (1.35 + phase as f32 * 0.12), -r * 0.38),
                r * 0.18,
                dark,
                bright,
            );
            draw_art_plate(
                pos + Vec2::new(r * 0.55, -r * 0.18),
                r * 0.42,
                5,
                0.0,
                mid,
                bright,
            );
        }
        2 => {
            // crawler: radial limbs and armored dorsal shell
            for i in 0..(6 + phase as usize) {
                let a =
                    i as f32 * std::f32::consts::TAU / (6 + phase as usize) as f32 + time * 0.08;
                let d = Vec2::from_angle(a);
                let joint = pos + d * r * 0.72;
                let tip = pos + d * r * (1.34 + phase as f32 * 0.12);
                draw_art_segment(pos + d * r * 0.34, joint, r * 0.19, dark, bright);
                draw_art_segment(joint, tip, r * 0.12, mid, bright);
                draw_art_plate(tip, r * 0.16, 3, a, mid, bright);
            }
            draw_art_plate(pos, r * (0.72 + pulse), 9, time * 0.08, dark, bright);
        }
        3 => {
            // floating oracle: layered mantle, orbiting relics and tendrils
            mq::draw_ellipse(pos.x, pos.y + r * 0.18, r * 1.12, r * 1.42, 0.0, dark);
            draw_art_plate(
                pos + Vec2::new(0.0, -r * 0.20),
                r * 0.54,
                6,
                time * 0.10,
                mid,
                bright,
            );
            for i in 0..(3 + phase as usize) {
                let a = time * (0.42 + i as f32 * 0.04)
                    + i as f32 * std::f32::consts::TAU / (3 + phase as usize) as f32;
                let p = pos + Vec2::from_angle(a) * r * (1.0 + 0.14 * phase as f32);
                draw_art_plate(p, r * 0.20, 4, a, mid, bright);
                draw_art_segment(
                    pos + Vec2::from_angle(a) * r * 0.42,
                    p,
                    r * 0.055,
                    bright,
                    bright,
                );
            }
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.36, r * 0.55),
                    pos + Vec2::new(s * r * 0.74, r * 1.10),
                    r * 0.12,
                    mid,
                    bright,
                );
            }
        }
        4 => {
            // serpent/dragon: segmented spine, horns, wing membranes
            let segments = 5 + phase as usize;
            for i in 0..segments {
                let t = i as f32 / (segments - 1) as f32;
                let p = pos + Vec2::new((t - 0.5) * r * 1.65, (t * 2.0 - 1.0).sin() * r * 0.24);
                draw_art_plate(
                    p,
                    r * (0.34 - t * 0.10),
                    5,
                    t * 0.4,
                    if i % 2 == 0 { mid } else { dark },
                    bright,
                );
            }
            for s in [-1.0f32, 1.0] {
                let root = pos + Vec2::new(s * r * 0.22, -r * 0.10);
                let tip = pos
                    + Vec2::new(
                        s * r * (1.15 + phase as f32 * 0.16),
                        -r * (0.95 + lift * 0.20),
                    );
                draw_triangle(
                    root,
                    tip,
                    pos + Vec2::new(s * r * 0.72, r * 0.12),
                    fade(mid, 0.82),
                );
                draw_art_segment(root, tip, r * 0.10, dark, bright);
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.42, -r * 0.60),
                    pos + Vec2::new(s * r * 0.70, -r * 1.05),
                    r * 0.13,
                    mid,
                    bright,
                );
            }
        }
        _ => {
            // ancient construct: stacked torso, arms, runic pylons
            draw_art_plate(
                pos + Vec2::new(0.0, -r * 0.30),
                r * 0.64,
                6,
                time * 0.04,
                dark,
                bright,
            );
            draw_art_plate(
                pos + Vec2::new(0.0, r * 0.48),
                r * 0.48,
                5,
                -time * 0.05,
                mid,
                bright,
            );
            for s in [-1.0f32, 1.0] {
                let p = pos + Vec2::new(s * r * 0.80, -r * 0.18);
                draw_art_segment(
                    p,
                    p + Vec2::new(s * r * 0.35, r * 0.38),
                    r * 0.25,
                    dark,
                    bright,
                );
                draw_art_plate(
                    p + Vec2::new(s * r * 0.34, r * 0.38),
                    r * 0.26,
                    5,
                    0.0,
                    mid,
                    bright,
                );
                let pylon = pos + Vec2::new(s * r * (1.0 + id as f32 % 3.0 * 0.08), -r * 1.05);
                draw_art_segment(p, pylon, r * 0.13, mid, bright);
                draw_art_plate(pylon, r * 0.24, 4, time * 0.1, mid, bright);
            }
        }
    }
    // Phase 2 exposes the inner ribs; phase 3 fractures the shell around the core.
    if phase >= 2 {
        for s in [-1.0f32, 1.0] {
            let a = pos + Vec2::new(s * r * 0.30, -r * 0.10);
            let b = pos + Vec2::new(s * r * (0.52 + phase as f32 * 0.08), r * 0.35);
            draw_art_segment(a, b, r * 0.075, bright, bright);
        }
    }
    if phase >= 3 {
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::TAU / 6.0 + time * 0.16;
            let p = pos + Vec2::from_angle(a) * r * (0.92 + pulse);
            draw_art_plate(p, r * 0.13, 3, a, bright, glint_color_v9());
        }
    }
}
fn glint_color_v9() -> mq::Color {
    mq::Color::new(0.96, 0.98, 1.0, 0.94)
}

fn draw_boss_signature(
    pos: Vec2,
    radius: f32,
    archetype: arena::bosses::BossArchetype,
    time: f32,
    phase: u8,
) {
    let profile = arena::visual::boss_profile(archetype.index());
    let index = archetype.index() as f32;
    let accent = mq::Color::new(
        0.48 + (index * 0.71).sin().abs() * 0.48,
        0.42 + (index * 1.13).sin().abs() * 0.50,
        0.58 + (index * 1.71).sin().abs() * 0.40,
        0.88,
    );
    let rotation = time * profile.rotation_speed * if phase >= 3 { 1.35 } else { 1.0 };
    let ring_radius = radius * profile.orbit_radius;
    mq::draw_poly_lines(
        pos.x,
        pos.y,
        profile.sides,
        radius * 1.22,
        rotation,
        2.0 + phase as f32 * 0.35,
        accent,
    );
    mq::draw_poly_lines(
        pos.x,
        pos.y,
        profile.crown_points,
        radius * 1.52,
        -rotation * 0.72,
        1.4,
        fade(accent, 0.62),
    );
    for node in 0..profile.orbit_count {
        let angle = rotation + node as f32 * std::f32::consts::TAU / profile.orbit_count as f32;
        let point = pos + Vec2::from_angle(angle) * ring_radius;
        let node_radius = radius * (0.10 + phase as f32 * 0.012);
        mq::draw_circle(point.x, point.y, node_radius * 2.0, fade(accent, 0.16));
        mq::draw_circle(point.x, point.y, node_radius, accent);
        mq::draw_line(pos.x, pos.y, point.x, point.y, 1.0, fade(accent, 0.18));
    }

    draw_boss_anatomy_v9(pos, radius, archetype, time, phase, accent);
}

// Eleven enemy constructions receive anatomical secondary masses, articulated
// appendages and material seams. The base archetype remains gameplay-owned.
fn draw_enemy_anatomy_v9(
    pos: Vec2,
    r: f32,
    kind: EnemyKind,
    dir: Vec2,
    body: mq::Color,
    time: f32,
) {
    let side = Vec2::new(-dir.y, dir.x);
    let dark = shade(body, 0.42, 1.0);
    let plate = shade(body, 1.18, 1.0);
    let glint = mq::Color::new(0.90, 0.96, 1.0, 0.82);
    let gait = (time * 9.0 + pos.x * 0.02).sin();
    match kind {
        EnemyKind::Chaser => {
            for s in [-1.0f32, 1.0] {
                let hip = pos - dir * r * 0.22 + side * s * r * 0.34;
                let knee =
                    hip - dir * r * 0.32 + side * s * r * 0.12 + Vec2::new(0.0, gait * r * 0.08);
                let claw = knee - dir * r * 0.30 + side * s * r * 0.10;
                draw_art_segment(hip, knee, r * 0.16, dark, plate);
                draw_art_segment(knee, claw, r * 0.10, plate, glint);
                draw_art_plate(
                    pos - dir * r * 0.42 + side * s * r * 0.22,
                    r * 0.18,
                    4,
                    dir.y.atan2(dir.x),
                    dark,
                    plate,
                );
            }
            mq::draw_ellipse(
                pos.x + dir.x * r * 0.16,
                pos.y + dir.y * r * 0.16,
                r * 0.44,
                r * 0.24,
                dir.y.atan2(dir.x),
                plate,
            );
        }
        EnemyKind::Runner => {
            for s in [-1.0f32, 1.0] {
                let hip = pos - dir * r * 0.12 + side * s * r * 0.30;
                let foot = hip - dir * r * (0.78 + gait * 0.12) + Vec2::new(0.0, r * 0.16);
                draw_art_segment(hip, foot, r * 0.13, dark, plate);
                draw_art_plate(foot, r * 0.13, 4, dir.y.atan2(dir.x), dark, glint);
            }
            draw_art_segment(
                pos - dir * r * 0.58,
                pos - dir * r * 1.35 + side * r * 0.20,
                r * 0.12,
                dark,
                plate,
            );
            for i in 0..3 {
                let p = pos - dir * r * (0.35 + i as f32 * 0.23);
                draw_art_plate(p, r * 0.12, 3, dir.y.atan2(dir.x), plate, glint);
            }
        }
        EnemyKind::Tank => {
            draw_art_plate(pos - dir * r * 0.20, r * 0.74, 7, time * 0.06, dark, plate);
            for s in [-1.0f32, 1.0] {
                let p = pos + side * s * r * 0.64;
                draw_art_plate(p, r * 0.36, 5, dir.y.atan2(dir.x), plate, glint);
                draw_art_segment(p + dir * r * 0.1, p + dir * r * 0.52, r * 0.18, dark, plate);
            }
            mq::draw_line(
                pos.x - r * 0.32,
                pos.y - r * 0.18,
                pos.x + r * 0.32,
                pos.y + r * 0.18,
                2.0,
                fade(glint, 0.5),
            );
        }
        EnemyKind::Elite => {
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + side * s * r * 0.55 - dir * r * 0.12;
                let claw = shoulder + dir * r * 0.62 + side * s * r * 0.28;
                draw_art_segment(shoulder, claw, r * 0.17, dark, plate);
                draw_art_plate(shoulder, r * 0.26, 5, time * 0.1, plate, glint);
            }
            for i in 0..4 {
                let a = -1.2 + i as f32 * 0.8;
                let p = pos + Vec2::from_angle(a) * r * 0.92;
                draw_art_plate(p, r * 0.18, 3, a, plate, glint);
            }
        }
        EnemyKind::Boss => {
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + side * s * r * 0.66 - dir * r * 0.20;
                let elbow = shoulder + side * s * r * 0.36 + dir * r * 0.28;
                let fist = elbow + dir * r * 0.42 + side * s * r * 0.20;
                draw_art_segment(shoulder, elbow, r * 0.30, dark, plate);
                draw_art_segment(elbow, fist, r * 0.25, plate, glint);
                draw_art_plate(fist, r * 0.26, 5, dir.y.atan2(dir.x), dark, glint);
                draw_art_plate(shoulder, r * 0.38, 6, 0.0, plate, glint);
                let hip = pos - dir * r * 0.18 + side * s * r * 0.42;
                draw_art_segment(
                    hip,
                    hip + Vec2::new(side.x * s * r * 0.30, r * 0.75),
                    r * 0.25,
                    dark,
                    plate,
                );
            }
            draw_art_plate(pos, r * 0.52, 6, time * 0.12, shade(body, 0.62, 1.0), glint);
        }
        EnemyKind::EmberHound => {
            for s in [-1.0f32, 1.0] {
                let shoulder = pos - dir * r * 0.18 + side * s * r * 0.36;
                let paw = shoulder + dir * r * 0.26 + Vec2::new(0.0, r * 0.60 + gait * r * 0.08);
                draw_art_segment(shoulder, paw, r * 0.14, dark, plate);
                mq::draw_ellipse(paw.x, paw.y, r * 0.22, r * 0.13, 0.0, dark);
            }
            let muzzle = pos + dir * r * 0.70;
            mq::draw_ellipse(
                muzzle.x,
                muzzle.y,
                r * 0.34,
                r * 0.22,
                dir.y.atan2(dir.x),
                plate,
            );
            draw_art_segment(
                pos - dir * r * 0.60,
                pos - dir * r * 1.05 + side * r * 0.34,
                r * 0.12,
                dark,
                plate,
            );
        }
        EnemyKind::BriarGuard => {
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0 + time * 0.08;
                let d = Vec2::from_angle(a);
                let root = pos + d * r * 0.48;
                let tip = pos + d * r * 1.30;
                draw_art_segment(root, tip, r * 0.11, dark, plate);
                mq::draw_circle(tip.x, tip.y, r * 0.07, glint);
            }
            draw_art_plate(pos, r * 0.48, 6, time * 0.05, shade(body, 0.65, 1.0), plate);
        }
        EnemyKind::FrostWisp => {
            for s in [-1.0f32, 1.0] {
                let start = pos + side * s * r * 0.24;
                let end =
                    pos - dir * r * 0.80 + side * s * r * 0.88 + Vec2::new(0.0, gait * r * 0.12);
                draw_art_segment(start, end, r * 0.13, shade(body, 0.65, 1.0), glint);
                draw_art_plate(end, r * 0.22, 4, time * 0.2, plate, glint);
            }
            mq::draw_ellipse(
                pos.x,
                pos.y,
                r * 0.40,
                r * 0.62,
                dir.y.atan2(dir.x),
                fade(glint, 0.52),
            );
        }
        EnemyKind::RiftStalker => {
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + side * s * r * 0.28;
                let wrist = shoulder + dir * r * 0.48 + side * s * r * 0.62;
                let claw = wrist + dir * r * 0.42 + side * s * r * 0.12;
                draw_art_segment(shoulder, wrist, r * 0.12, dark, plate);
                draw_art_segment(wrist, claw, r * 0.08, plate, glint);
                for k in 0..2 {
                    let tip = claw + side * s * r * (0.12 + k as f32 * 0.10);
                    mq::draw_line(
                        claw.x,
                        claw.y,
                        tip.x + dir.x * r * 0.20,
                        tip.y + dir.y * r * 0.20,
                        1.5,
                        glint,
                    );
                }
            }
            mq::draw_ellipse(
                pos.x - dir.x * r * 0.28,
                pos.y - dir.y * r * 0.28,
                r * 0.30,
                r * 0.68,
                dir.y.atan2(dir.x),
                dark,
            );
        }
        EnemyKind::ArchiveSentinel => {
            for i in 0..4 {
                let a = time * 0.35 + i as f32 * std::f32::consts::FRAC_PI_2;
                let d = Vec2::from_angle(a);
                let p = pos + d * r * 0.92;
                draw_art_plate(p, r * 0.25, 4, a, plate, glint);
                mq::draw_line(pos.x, pos.y, p.x, p.y, 1.4, fade(glint, 0.42));
            }
            draw_art_plate(pos, r * 0.40, 8, time * 0.12, dark, plate);
        }
        EnemyKind::CrimsonDuelist => {
            for s in [-1.0f32, 1.0] {
                let hip = pos - dir * r * 0.12 + side * s * r * 0.24;
                let knee = hip + Vec2::new(0.0, r * 0.34) + dir * r * 0.14;
                let boot = knee + dir * r * 0.18 + Vec2::new(0.0, r * 0.24);
                draw_art_segment(hip, knee, r * 0.14, dark, plate);
                draw_art_segment(knee, boot, r * 0.12, plate, glint);
                let shoulder = pos + side * s * r * 0.42;
                draw_art_segment(
                    shoulder,
                    shoulder + dir * r * 0.42 + side * s * r * 0.18,
                    r * 0.12,
                    dark,
                    plate,
                );
            }
            draw_art_plate(
                pos - dir * r * 0.18,
                r * 0.34,
                5,
                dir.y.atan2(dir.x),
                plate,
                glint,
            );
        }
    }
}

fn draw_enemy_model(
    pos: Vec2,
    radius: f32,
    kind: EnemyKind,
    dir: Vec2,
    body: mq::Color,
    time: f32,
) {
    let angle = dir.y.atan2(dir.x);
    let dark = shade(body, 0.55, 1.0);
    let light = shade(body, 1.25, 1.0);
    match kind {
        EnemyKind::Chaser => {
            let rotation = angle + std::f32::consts::FRAC_PI_2;
            mq::draw_poly(pos.x, pos.y, 3, radius * 1.15, rotation, body);
            mq::draw_poly(pos.x, pos.y, 3, radius * 0.62, rotation, dark);
            draw_eye(pos, dir, radius, light);
            let perp = Vec2::new(-dir.y, dir.x);
            for side in [-1.0, 1.0] {
                mq::draw_line(
                    pos.x - dir.x * radius * 0.2,
                    pos.y - dir.y * radius * 0.2,
                    pos.x - dir.x * radius * 0.9 + perp.x * side * radius * 0.5,
                    pos.y - dir.y * radius * 0.9 + perp.y * side * radius * 0.5,
                    2.0,
                    dark,
                );
            }
        }
        EnemyKind::Runner => {
            let rotation = angle + std::f32::consts::FRAC_PI_4;
            mq::draw_poly(pos.x, pos.y, 4, radius * 1.2, rotation, body);
            mq::draw_poly(pos.x, pos.y, 4, radius * 0.55, rotation, light);
            draw_eye(pos, dir, radius, mq::WHITE);
            let perp = Vec2::new(-dir.y, dir.x);
            for offset in [0.9f32, 1.4, 1.9] {
                let start = pos - dir * radius * offset;
                mq::draw_line(
                    start.x + perp.x * radius * 0.25,
                    start.y + perp.y * radius * 0.25,
                    start.x - perp.x * radius * 0.25,
                    start.y - perp.y * radius * 0.25,
                    1.5,
                    shade(body, 1.0, 0.35),
                );
            }
        }
        EnemyKind::Tank => {
            mq::draw_poly(pos.x, pos.y, 6, radius, std::f32::consts::FRAC_PI_6, body);
            mq::draw_poly(pos.x, pos.y, 6, radius * 0.68, 0.0, dark);
            for plate in 0..3 {
                let a = time * 0.4 + plate as f32 * std::f32::consts::TAU / 3.0;
                let plate_pos = pos + Vec2::new(a.cos(), a.sin()) * radius * 0.42;
                mq::draw_circle(plate_pos.x, plate_pos.y, radius * 0.16, light);
            }
            draw_eye(pos, dir, radius, light);
        }
        EnemyKind::Elite => {
            mq::draw_poly(pos.x, pos.y, 8, radius, time * 0.18, dark);
            mq::draw_poly(pos.x, pos.y, 8, radius * 0.72, -time * 0.12, body);
            draw_eye(pos, dir, radius, light);
            for spike in 0..3 {
                let a = -std::f32::consts::FRAC_PI_2 + (spike as f32 - 1.0) * 0.55 + time * 0.2;
                let tip = pos + Vec2::new(a.cos(), a.sin()) * radius * 1.35;
                let left = pos + Vec2::new(a.cos() + 0.22, a.sin() + 0.12) * radius * 0.95;
                let right = pos + Vec2::new(a.cos() - 0.22, a.sin() - 0.12) * radius * 0.95;
                draw_triangle(tip, left, right, light);
            }
        }
        EnemyKind::Boss => {
            mq::draw_poly(
                pos.x,
                pos.y,
                10,
                radius * 1.08,
                time * 0.08,
                shade(body, 0.72, 1.0),
            );
            mq::draw_poly(pos.x, pos.y, 6, radius * 0.78, -time * 0.05, body);
            mq::draw_circle(pos.x, pos.y, radius * 0.44, dark);
            draw_eye(pos, dir, radius, mq::Color::new(1.0, 0.92, 0.55, 1.0));
            for side in [-1.0, 1.0] {
                let base = pos + Vec2::new(side * radius * 0.55, -radius * 0.55);
                let tip = base + Vec2::new(side * radius * 0.35, -radius * 0.62);
                let inner = base + Vec2::new(-side * radius * 0.18, -radius * 0.1);
                draw_triangle(base, tip, inner, light);
            }
        }
        EnemyKind::EmberHound => {
            let body_pos = pos - dir * radius * 0.18;
            mq::draw_circle(body_pos.x, body_pos.y, radius * 0.82, body);
            let head = pos + dir * radius * 0.55;
            mq::draw_circle(head.x, head.y, radius * 0.5, light);
            draw_eye(
                head,
                dir,
                radius * 0.9,
                mq::Color::new(0.1, 0.05, 0.02, 1.0),
            );
            let perp = Vec2::new(-dir.y, dir.x);
            for side in [-1.0, 1.0] {
                let ear = head + perp * side * radius * 0.25;
                let tip = ear + perp * side * radius * 0.3 - dir * radius * 0.15;
                draw_triangle(ear, tip, ear + dir * radius * 0.2, dark);
            }
            for leg in 0..2 {
                let offset = if leg == 0 { -0.55 } else { 0.45 };
                let paw = body_pos + Vec2::new(offset * radius, radius * 0.75);
                mq::draw_line(
                    body_pos.x + offset * radius * 0.3,
                    body_pos.y + radius * 0.3,
                    paw.x,
                    paw.y,
                    2.5 * (radius / 13.0).max(0.6),
                    dark,
                );
            }
            mq::draw_circle(pos.x, pos.y, radius * 1.6, shade(body, 1.0, 0.10));
        }
        EnemyKind::BriarGuard => {
            mq::draw_poly(pos.x, pos.y, 8, radius, time * 0.10, dark);
            mq::draw_circle(pos.x, pos.y, radius * 0.62, body);
            for spike in 0..8 {
                let a = spike as f32 * std::f32::consts::TAU / 8.0 + time * 0.10;
                let base = pos + Vec2::new(a.cos(), a.sin()) * radius * 0.85;
                let tip = pos + Vec2::new(a.cos(), a.sin()) * radius * 1.25;
                let perp = Vec2::new(-a.sin(), a.cos()) * radius * 0.16;
                draw_triangle(base + perp, tip, base - perp, body);
            }
            draw_eye(pos, dir, radius, light);
        }
        EnemyKind::FrostWisp => {
            mq::draw_circle(pos.x, pos.y, radius * 1.9, shade(body, 1.0, 0.12));
            mq::draw_circle(pos.x, pos.y, radius * 0.85, body);
            mq::draw_circle(pos.x, pos.y, radius * 0.38, mq::WHITE);
            for shard in 0..3 {
                let a = time * 1.4 + shard as f32 * std::f32::consts::TAU / 3.0;
                let base = pos + Vec2::new(a.cos(), a.sin()) * radius;
                let tip = pos + Vec2::new(a.cos(), a.sin()) * radius * 1.5;
                let perp = Vec2::new(-a.sin(), a.cos()) * radius * 0.14;
                draw_triangle(base + perp, tip, base - perp, light);
            }
        }
        EnemyKind::RiftStalker => {
            let rotation = angle + std::f32::consts::FRAC_PI_4;
            mq::draw_poly(pos.x, pos.y, 4, radius * 1.1, rotation, body);
            mq::draw_poly(pos.x, pos.y, 4, radius * 0.55, rotation, dark);
            draw_eye(pos, dir, radius, mq::Color::new(0.95, 0.75, 1.0, 1.0));
            let perp = Vec2::new(-dir.y, dir.x);
            for side in [-1.0, 1.0] {
                let start = pos + dir * radius * 0.6 + perp * side * radius * 0.35;
                let tip = start + dir * radius * 0.55 + perp * side * radius * 0.25;
                mq::draw_line(start.x, start.y, tip.x, tip.y, 2.0, light);
            }
            mq::draw_circle(pos.x, pos.y, radius * 1.5, shade(body, 1.0, 0.10));
        }
        EnemyKind::ArchiveSentinel => {
            mq::draw_circle(pos.x, pos.y, radius, dark);
            mq::draw_circle(pos.x, pos.y, radius * 0.72, body);
            mq::draw_circle_lines(pos.x, pos.y, radius * 0.95, 2.0, shade(body, 1.3, 0.9));
            for node in 0..4 {
                let a = time * 0.9 + node as f32 * std::f32::consts::TAU / 4.0;
                let node_pos = pos + Vec2::new(a.cos(), a.sin()) * radius * 0.95;
                mq::draw_circle(node_pos.x, node_pos.y, radius * 0.12, light);
            }
            draw_eye(pos, dir, radius * 0.9, mq::Color::new(0.85, 1.0, 1.0, 1.0));
        }
        EnemyKind::CrimsonDuelist => {
            let rotation = angle + std::f32::consts::FRAC_PI_4;
            mq::draw_poly(pos.x, pos.y, 4, radius * 1.15, rotation, body);
            mq::draw_poly(pos.x, pos.y, 4, radius * 0.5, rotation, light);
            draw_eye(pos, dir, radius, mq::WHITE);
            let blade_start = pos + dir * radius * 0.4;
            let blade_end = blade_start + dir * radius * 1.5;
            mq::draw_line(
                blade_start.x,
                blade_start.y,
                blade_end.x,
                blade_end.y,
                2.0,
                mq::Color::new(1.0, 0.85, 0.90, 0.95),
            );
            let perp = Vec2::new(-dir.y, dir.x);
            draw_triangle(
                pos - dir * radius * 0.8,
                pos - dir * radius * 1.5 + perp * radius * 0.4,
                pos - dir * radius * 1.5 - perp * radius * 0.4,
                shade(body, 0.6, 0.85),
            );
        }
    }
    draw_enemy_anatomy_v9(pos, radius, kind, dir, body, time);
}

fn mix(a: mq::Color, b: mq::Color, t: f32) -> mq::Color {
    let t = t.clamp(0.0, 1.0);
    mq::Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn draw_vertical_gradient(x: f32, y: f32, w: f32, h: f32, top: mq::Color, bottom: mq::Color) {
    let bands = 24;
    for band in 0..bands {
        let t0 = band as f32 / bands as f32;
        let band_color = mix(top, bottom, t0);
        mq::draw_rectangle(x, y + h * t0, w, h / bands as f32 + 1.0, band_color);
    }
}

fn glow(center: Vec2, radius: f32, color: mq::Color, layers: u32) {
    for layer in 0..layers {
        let t = (layer + 1) as f32 / layers as f32;
        mq::draw_circle(
            center.x,
            center.y,
            radius * (0.35 + t * 0.9),
            fade(color, color.a * (1.0 - t) * 0.5),
        );
    }
}

fn glow_line(a: Vec2, b: Vec2, color: mq::Color, width: f32) {
    for step in 0..3 {
        let grow = step as f32;
        mq::draw_line(
            a.x,
            a.y,
            b.x,
            b.y,
            width + grow * 4.0,
            fade(color, color.a * (0.28 - step as f32 * 0.08)),
        );
    }
    mq::draw_line(a.x, a.y, b.x, b.y, width, color);
}

// Biome landmark silhouettes: authored shape language per region, driven only
// by biome index and render time. Repeated copies are mirrored at arena edges.
fn draw_biome_landmark_v9(index: usize, p: Vec2, s: f32, c: mq::Color, time: f32) {
    let dim = fade(shade(c, 0.42, 1.0), 0.38);
    let mid = fade(shade(c, 0.72, 1.0), 0.48);
    let lit = fade(c, 0.58);
    let x = p.x;
    let y = p.y;
    match index % 24 {
        0 => {
            // ash forge
            for k in 0..3 {
                let xx = x + (k as f32 - 1.0) * s * 0.42;
                mq::draw_rectangle(
                    xx - s * 0.12,
                    y - s * (0.9 + k as f32 * 0.12),
                    s * 0.24,
                    s * (1.0 + k as f32 * 0.12),
                    dim,
                );
                mq::draw_ellipse(xx, y - s * 0.94, s * 0.28, s * 0.18, 0.0, lit);
            }
            mq::draw_rectangle(x - s * 0.55, y - s * 0.28, s * 1.1, s * 0.28, mid);
        }
        1 => {
            // emerald root arches
            for side in [-1.0f32, 1.0] {
                let root = Vec2::new(x + side * s * 0.55, y);
                let crown = Vec2::new(x + side * s * 0.18, y - s * 1.2);
                mq::draw_line(root.x, root.y, crown.x, crown.y, s * 0.18, dim);
                mq::draw_line(crown.x, crown.y, x, y - s * 0.85, s * 0.10, mid);
            }
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.0;
                let q = Vec2::new(x, y - s * 1.1) + Vec2::from_angle(a) * s * 0.34;
                mq::draw_ellipse(q.x, q.y, s * 0.30, s * 0.15, a, lit);
            }
        }
        2 => {
            for i in 0..4 {
                let xx = x + (i as f32 - 1.5) * s * 0.30;
                draw_triangle(
                    Vec2::new(xx, y - s * (0.5 + (i % 2) as f32 * 0.5)),
                    Vec2::new(xx - s * 0.18, y),
                    Vec2::new(xx + s * 0.18, y),
                    if i % 2 == 0 { dim } else { mid },
                );
            }
        }
        3 => {
            for i in 0..5 {
                let a = i as f32 * 1.25 + time * 0.04;
                let q =
                    Vec2::new(x, y - s * 0.5) + Vec2::from_angle(a) * s * (0.30 + i as f32 * 0.12);
                mq::draw_poly(q.x, q.y, 5, s * 0.18, a, dim);
                mq::draw_poly_lines(q.x, q.y, 5, s * 0.18, a, 1.2, lit);
            }
        }
        4 => {
            for i in 0..4 {
                let xx = x + (i as f32 - 1.5) * s * 0.42;
                mq::draw_rectangle(xx - s * 0.09, y - s * 1.0, s * 0.18, s, dim);
                mq::draw_rectangle(xx - s * 0.16, y - s * 1.08, s * 0.32, s * 0.10, mid);
            }
            for k in 0..3 {
                mq::draw_line(
                    x - s * 0.8,
                    y - s * 0.2 - k as f32 * s * 0.13,
                    x + s * 0.8,
                    y - s * 0.2 - k as f32 * s * 0.13,
                    1.2,
                    lit,
                );
            }
        }
        5 => {
            mq::draw_rectangle(x - s * 0.7, y - s * 0.8, s * 1.4, s * 0.8, dim);
            for i in 0..5 {
                let xx = x - s * 0.68 + i as f32 * s * 0.34;
                draw_triangle(
                    Vec2::new(xx, y - s * 0.8),
                    Vec2::new(xx + s * 0.16, y - s * 1.12),
                    Vec2::new(xx + s * 0.32, y - s * 0.8),
                    mid,
                );
            }
        }
        6 => {
            for i in 0..5 {
                let xx = x + (i as f32 - 2.0) * s * 0.27;
                let h = s * (0.45 + (i % 3) as f32 * 0.24);
                draw_triangle(
                    Vec2::new(xx, y - h),
                    Vec2::new(xx - s * 0.15, y),
                    Vec2::new(xx + s * 0.15, y),
                    if i % 2 == 0 { mid } else { dim },
                );
                mq::draw_line(xx, y - h, xx, y, 1.2, lit);
            }
        }
        7 => {
            for i in 0..3 {
                let xx = x + (i as f32 - 1.0) * s * 0.52;
                mq::draw_line(xx, y, xx, y - s * 1.2, s * 0.06, dim);
                mq::draw_line(
                    xx,
                    y - s * 0.82,
                    xx + s * 0.38,
                    y - s * 0.48,
                    s * 0.035,
                    lit,
                );
            }
        }
        8 => {
            mq::draw_poly(x, y - s * 0.40, 7, s * 0.86, 0.0, dim);
            mq::draw_ellipse(x, y - s * 0.76, s * 0.54, s * 0.28, 0.0, lit);
            for i in 0..4 {
                mq::draw_line(
                    x - s * 0.55 + i as f32 * s * 0.36,
                    y - s * 0.25,
                    x - s * 0.40 + i as f32 * s * 0.36,
                    y - s * 0.58,
                    2.0,
                    mid,
                );
            }
        }
        9 => {
            mq::draw_circle_lines(x, y - s * 0.58, s * 0.64, 3.0, lit);
            mq::draw_circle_lines(x, y - s * 0.58, s * 0.38, 2.0, mid);
            mq::draw_line(x - s * 0.8, y - s * 0.2, x + s * 0.8, y - s * 0.9, 3.0, dim);
        }
        10 => {
            for i in 0..3 {
                let xx = x + (i as f32 - 1.0) * s * 0.48;
                mq::draw_rectangle(
                    xx - s * 0.12,
                    y - s * (0.6 + i as f32 * 0.14),
                    s * 0.24,
                    s * (0.6 + i as f32 * 0.14),
                    mid,
                );
                mq::draw_poly(xx, y - s * (0.7 + i as f32 * 0.14), 4, s * 0.22, 0.0, lit);
            }
        }
        11 => {
            for i in 0..4 {
                let xx = x + (i as f32 - 1.5) * s * 0.4;
                mq::draw_line(
                    xx,
                    y,
                    xx + s * 0.16,
                    y - s * (0.7 + (i % 2) as f32 * 0.4),
                    s * 0.10,
                    dim,
                );
            }
        }
        12 => {
            mq::draw_rectangle(x - s * 0.12, y - s * 1.1, s * 0.24, s * 1.1, dim);
            mq::draw_poly(x, y - s * 1.12, 6, s * 0.28, time * 0.08, mid);
            mq::draw_circle_lines(x, y - s * 0.68, s * 0.42, 1.8, lit);
        }
        13 => {
            for side in [-1.0f32, 1.0] {
                mq::draw_line(x, y, x + side * s * 0.62, y - s * 0.8, s * 0.13, dim);
                mq::draw_ellipse(
                    x + side * s * 0.58,
                    y - s * 0.83,
                    s * 0.38,
                    s * 0.18,
                    side * 0.5,
                    mid,
                );
            }
            for i in 0..3 {
                mq::draw_circle(x + (i as f32 - 1.0) * s * 0.35, y - s * 0.18, s * 0.12, lit);
            }
        }
        14 => {
            for i in 0..3 {
                let xx = x + (i as f32 - 1.0) * s * 0.52;
                mq::draw_rectangle(xx - s * 0.14, y - s * 0.8, s * 0.28, s * 0.8, dim);
                mq::draw_poly(xx, y - s * 0.82, 3, s * 0.18, 0.0, mid);
                mq::draw_line(xx, y - s * 0.65, xx, y - s * 0.25, 2.0, lit);
            }
        }
        15 => {
            for i in 0..4 {
                let xx = x + (i as f32 - 1.5) * s * 0.44;
                mq::draw_line(xx, y, xx - s * 0.10, y - s * 1.0, s * 0.10, dim);
                mq::draw_ellipse(xx - s * 0.2, y - s * 0.84, s * 0.42, s * 0.18, -0.5, mid);
                mq::draw_ellipse(xx + s * 0.15, y - s * 0.62, s * 0.40, s * 0.17, 0.5, lit);
            }
        }
        16 => {
            mq::draw_rectangle(x - s * 0.68, y - s * 0.85, s * 1.36, s * 0.85, dim);
            mq::draw_rectangle(
                x - s * 0.40,
                y - s * 0.62,
                s * 0.80,
                s * 0.62,
                fade(mq::BLACK, 0.45),
            );
            for i in 0..4 {
                mq::draw_line(
                    x - s * 0.5 + i as f32 * s * 0.34,
                    y - s * 0.72,
                    x - s * 0.5 + i as f32 * s * 0.34,
                    y - s * 0.12,
                    1.5,
                    lit,
                );
            }
        }
        17 => {
            for i in 0..3 {
                let xx = x + (i as f32 - 1.0) * s * 0.48;
                mq::draw_line(xx, y, xx, y - s * 0.65, s * 0.12, dim);
                mq::draw_ellipse(xx, y - s * 0.68, s * 0.38, s * 0.20, 0.0, mid);
                mq::draw_circle(xx + s * 0.06, y - s * 0.73, s * 0.07, lit);
            }
        }
        18 => {
            mq::draw_rectangle(x - s * 0.62, y - s * 0.8, s * 1.24, s * 0.8, dim);
            for side in [-1.0f32, 1.0] {
                mq::draw_circle_lines(x + side * s * 0.40, y - s * 0.42, s * 0.30, 3.0, mid);
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::TAU / 8.0;
                    let q = Vec2::new(x + side * s * 0.40, y - s * 0.42)
                        + Vec2::from_angle(a) * s * 0.30;
                    mq::draw_circle(q.x, q.y, s * 0.05, lit);
                }
            }
        }
        19 => {
            for i in 0..3 {
                let xx = x + (i as f32 - 1.0) * s * 0.55;
                draw_triangle(
                    Vec2::new(xx, y - s * (0.8 + i as f32 * 0.16)),
                    Vec2::new(xx - s * 0.42, y),
                    Vec2::new(xx + s * 0.42, y),
                    dim,
                );
                mq::draw_line(
                    xx,
                    y - s * (0.8 + i as f32 * 0.16),
                    xx,
                    y - s * 0.18,
                    1.5,
                    lit,
                );
            }
        }
        20 => {
            for i in 0..5 {
                let xx = x + (i as f32 - 2.0) * s * 0.32;
                mq::draw_line(
                    xx,
                    y,
                    xx + s * 0.1,
                    y - s * (0.6 + (i % 2) as f32 * 0.4),
                    s * 0.07,
                    dim,
                );
                mq::draw_line(
                    xx + s * 0.1,
                    y - s * 0.4,
                    xx + s * 0.32,
                    y - s * 0.68,
                    1.5,
                    lit,
                );
            }
        }
        21 => {
            for i in 0..3 {
                mq::draw_circle_lines(
                    x,
                    y - s * 0.5,
                    s * (0.30 + i as f32 * 0.20),
                    1.8,
                    if i % 2 == 0 { lit } else { mid },
                );
            }
            mq::draw_poly(x, y - s * 0.5, 6, s * 0.20, time * 0.12, dim);
        }
        22 => {
            for i in 0..4 {
                let xx = x + (i as f32 - 1.5) * s * 0.42;
                mq::draw_rectangle(
                    xx - s * 0.10,
                    y - s * (0.55 + i as f32 * 0.13),
                    s * 0.20,
                    s * (0.55 + i as f32 * 0.13),
                    mid,
                );
                mq::draw_poly(xx, y - s * (0.62 + i as f32 * 0.13), 4, s * 0.17, 0.0, lit);
            }
        }
        _ => {
            for side in [-1.0f32, 1.0] {
                mq::draw_line(
                    x + side * s * 0.6,
                    y,
                    x + side * s * 0.2,
                    y - s * 1.0,
                    s * 0.11,
                    dim,
                );
                for i in 0..3 {
                    let q = Vec2::new(
                        x + side * s * (0.2 + i as f32 * 0.16),
                        y - s * (0.55 + i as f32 * 0.16),
                    );
                    mq::draw_ellipse(
                        q.x,
                        q.y,
                        s * 0.40,
                        s * 0.16,
                        side * 0.5,
                        if i % 2 == 0 { mid } else { lit },
                    );
                }
            }
        }
    }
}

fn draw_run_backdrop(game: &Game, screen: Vec2, time: f32, quality: arena::visual::Quality) {
    let biome = biomes::for_wave(game.wave);
    let visual = arena::visual::biome_visual_profile(biome.kind);
    let accent = mq::Color::new(
        visual.accent.r,
        visual.accent.g,
        visual.accent.b,
        visual.ambient_intensity,
    );
    let landmark_accent = mq::Color::new(visual.accent.r, visual.accent.g, visual.accent.b, 1.0);
    draw_vertical_gradient(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.030, 0.045, 0.085, 1.0),
        mq::Color::new(0.005, 0.010, 0.018, 1.0),
    );
    // Туманности.
    for (index, (cx, cy, radius, tint)) in [
        (0.18, 0.22, 360.0, mq::Color::new(0.10, 0.28, 0.42, 0.10)),
        (0.78, 0.72, 420.0, mq::Color::new(0.34, 0.12, 0.38, 0.08)),
        (0.62, 0.18, 280.0, mq::Color::new(0.08, 0.32, 0.30, 0.07)),
    ]
    .iter()
    .enumerate()
    {
        let drift = (time * 0.03 + index as f32 * 1.7).sin() * 40.0;
        mq::draw_circle(screen.x * cx + drift, screen.y * cy, *radius, *tint);
    }
    // Layer count and star density are biome/quality specific, with no simulation RNG.
    let star_budget = match quality {
        arena::visual::Quality::Low => 36,
        arena::visual::Quality::Medium => 60,
        arena::visual::Quality::High => 90,
        arena::visual::Quality::Ultra => 120,
    };
    for index in 0..star_budget {
        let seed = index as f32;
        let depth = 0.3 + (seed % 4.0) * 0.2;
        let x = (seed * 613.7 + time * 6.0 * depth) % screen.x;
        let y = (seed * 271.3 + time * 1.5 * depth) % screen.y;
        mq::draw_circle(
            x,
            y,
            (0.6 + depth) * 1.1,
            mix(mq::Color::new(0.72, 0.82, 1.0, 1.0), accent, 0.18),
        );
    }
    for layer in 0..visual.parallax_layers {
        let layer_f = layer as f32 + 1.0;
        let drift = (time * (0.12 + layer_f * 0.035) + biome.kind.index() as f32).sin();
        let y = screen.y * (0.18 + layer_f * 0.19) + drift * screen.y * 0.025;
        let width = screen.x * (0.16 + layer_f * 0.035);
        let x = screen.x * (0.12 + layer_f * 0.17)
            + (time * (0.06 + layer_f * 0.025)).cos() * screen.x * 0.03;
        mq::draw_ellipse(
            x,
            y,
            width,
            9.0 + layer_f * 4.0,
            0.0,
            fade(accent, 0.08 / layer_f),
        );
    }

    // Three distant landmarks per biome establish a recognizable scene silhouette.
    let scene_scale = screen.y * 0.23;
    let biome_id = biome.kind.index();
    for side in [-1.0f32, 1.0] {
        let x = if side < 0.0 {
            screen.x * 0.075
        } else {
            screen.x * 0.925
        };
        let y = screen.y * 0.80;
        draw_biome_landmark_v9(
            biome_id,
            Vec2::new(x, y),
            scene_scale,
            landmark_accent,
            time + side * 0.7,
        );
        draw_biome_landmark_v9(
            (biome_id + 7) % 24,
            Vec2::new(x + side * scene_scale * 0.62, y + scene_scale * 0.12),
            scene_scale * 0.55,
            landmark_accent,
            time * 0.7,
        );
    }
}

fn draw_vignette(screen: Vec2) {
    let bands = 10;
    for band in 0..bands {
        let t = band as f32 / bands as f32;
        let alpha = 0.20 * (1.0 - t) * (1.0 - t);
        let thickness = 44.0;
        mq::draw_rectangle(
            0.0,
            screen.y * t * 0.18,
            screen.x,
            thickness * (1.0 - t),
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
        mq::draw_rectangle(
            0.0,
            screen.y - thickness * (1.0 - t) - screen.y * t * 0.18,
            screen.x,
            thickness * (1.0 - t),
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
        mq::draw_rectangle(
            screen.x * t * 0.10,
            0.0,
            thickness * (1.0 - t),
            screen.y,
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
        mq::draw_rectangle(
            screen.x - thickness * (1.0 - t) - screen.x * t * 0.10,
            0.0,
            thickness * (1.0 - t),
            screen.y,
            mq::Color::new(0.0, 0.0, 0.02, alpha * 0.5),
        );
    }
}

fn draw_arena(game: &Game, screen: Vec2, quality: arena::visual::Quality) {
    let biome = biomes::for_wave(game.wave);
    let visual = arena::visual::biome_visual_profile(biome.kind);
    let scale = game.camera.scale(screen);
    let center = screen_pos(&game.camera, Vec2::ZERO, screen);
    mq::draw_circle(
        center.x,
        center.y,
        620.0 * scale.max(0.6),
        color_alpha(biome.grid, 0.16),
    );
    mq::draw_circle(
        center.x,
        center.y,
        380.0 * scale.max(0.6),
        color_alpha(biome.grid, 0.10),
    );

    // Медленно дрейфующая пыль арены.
    let time = mq::get_time() as f32;
    for mote in 0..42 {
        let seed = mote as f32;
        let wx = (seed * 137.3).sin() * ARENA_HALF.x * 0.92;
        let wy = (seed * 71.7 + time * 0.05).cos() * ARENA_HALF.y * 0.92;
        let mote_pos = screen_pos(&game.camera, Vec2::new(wx, wy), screen);
        let pulse = (time * 1.6 + seed * 2.3).sin() * 0.5 + 0.5;
        mq::draw_circle(
            mote_pos.x,
            mote_pos.y,
            (1.0 + pulse * 1.6) * scale.max(0.6),
            color_alpha(biome.border, 0.05 + pulse * 0.10),
        );
    }

    // Плитка пола внутри арены.
    let floor_corner = screen_pos(
        &game.camera,
        Vec2::new(-ARENA_HALF.x, -ARENA_HALF.y),
        screen,
    );
    let floor_size =
        screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, ARENA_HALF.y), screen) - floor_corner;
    let cells = 16.0;
    let cell_w = floor_size.x / cells;
    let cell_h = floor_size.y / cells;
    for row in 0..cells as i32 {
        for col in 0..cells as i32 {
            if (row + col) % 2 == 0 {
                mq::draw_rectangle(
                    floor_corner.x + col as f32 * cell_w,
                    floor_corner.y + row as f32 * cell_h,
                    cell_w + 0.5,
                    cell_h + 0.5,
                    color_alpha(biome.grid, 0.035),
                );
            }
        }
    }

    let step = 100.0;
    let mut x = -ARENA_HALF.x;
    let mut index = 0;
    while x <= ARENA_HALF.x {
        let top = screen_pos(&game.camera, Vec2::new(x, -ARENA_HALF.y), screen);
        let bottom = screen_pos(&game.camera, Vec2::new(x, ARENA_HALF.y), screen);
        let major = index % 4 == 0;
        glow_line(
            top,
            bottom,
            color_alpha(biome.grid, if major { 0.55 } else { 0.16 }),
            if major { 1.6 } else { 1.0 },
        );
        x += step;
        index += 1;
    }
    let mut y = -ARENA_HALF.y;
    let mut index = 0;
    while y <= ARENA_HALF.y {
        let left = screen_pos(&game.camera, Vec2::new(-ARENA_HALF.x, y), screen);
        let right = screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, y), screen);
        let major = index % 4 == 0;
        glow_line(
            left,
            right,
            color_alpha(biome.grid, if major { 0.55 } else { 0.16 }),
            if major { 1.6 } else { 1.0 },
        );
        y += step;
        index += 1;
    }

    mq::draw_circle_lines(
        center.x,
        center.y,
        120.0 * scale,
        2.0,
        color_alpha(biome.border, 0.35),
    );
    mq::draw_circle_lines(
        center.x,
        center.y,
        60.0 * scale,
        1.5,
        color_alpha(biome.border, 0.22),
    );
    let rune_time = mq::get_time() as f32;
    for rune in 0..8 {
        let angle = rune_time * 0.25 + rune as f32 * std::f32::consts::TAU / 8.0;
        let direction = Vec2::from_angle(angle);
        let inner = center + direction * 92.0 * scale;
        let outer = center + direction * 112.0 * scale;
        glow_line(inner, outer, color_alpha(biome.border, 0.30), 1.5);
    }
    glow(center, 130.0 * scale, color_alpha(biome.border, 0.06), 3);

    // Every region receives a distinct spatial motif: its own floor rhythm,
    // perimeter decoration density, and ambient geometry.
    let accent = mq::Color::new(visual.accent.r, visual.accent.g, visual.accent.b, 1.0);
    let decoration_budget = match quality {
        arena::visual::Quality::Low => (visual.decoration_count / 3).max(4),
        arena::visual::Quality::Medium => (visual.decoration_count / 2).max(6),
        arena::visual::Quality::High => (visual.decoration_count * 3 / 4).max(8),
        arena::visual::Quality::Ultra => visual.decoration_count,
    };
    for decoration in 0..decoration_budget as usize {
        let seed = decoration as f32;
        let angle = seed * std::f32::consts::TAU / decoration_budget as f32
            + time * (0.012 + visual.ambient_intensity * 0.025);
        let orbit = (ARENA_HALF.x.min(ARENA_HALF.y) * 0.77)
            + (seed * 1.71 + visual.floor_pattern as f32).sin() * 48.0;
        let world = Vec2::new(angle.cos() * orbit, angle.sin() * orbit * 0.78);
        let point = screen_pos(&game.camera, world, screen);
        let pulse = (time * (0.8 + visual.weather_variant as f32 * 0.08) + seed).sin() * 0.5 + 0.5;
        let tint = fade(accent, visual.ambient_intensity * (0.30 + pulse * 0.36));
        let size = (4.0 + (visual.floor_pattern % 4) as f32 * 1.4) * scale.max(0.6);
        match (decoration + visual.weather_variant as usize) % 4 {
            0 => {
                mq::draw_circle(point.x, point.y, size, tint);
                mq::draw_circle_lines(
                    point.x,
                    point.y,
                    size * 1.9,
                    1.0 * scale,
                    fade(accent, 0.22),
                );
            }
            1 => mq::draw_poly(point.x, point.y, 4, size * 1.6, angle, tint),
            2 => {
                let direction = Vec2::from_angle(angle);
                glow_line(
                    point - direction * size * 2.4,
                    point + direction * size * 2.4,
                    tint,
                    1.2 * scale,
                );
            }
            _ => {
                draw_triangle(
                    point + Vec2::from_angle(angle) * size * 1.8,
                    point + Vec2::from_angle(angle + 2.3) * size,
                    point + Vec2::from_angle(angle - 2.3) * size,
                    tint,
                );
            }
        }
    }

    let corner = screen_pos(
        &game.camera,
        Vec2::new(-ARENA_HALF.x, -ARENA_HALF.y),
        screen,
    );
    let size = screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, ARENA_HALF.y), screen) - corner;
    mq::draw_rectangle_lines(
        corner.x - 8.0,
        corner.y - 8.0,
        size.x + 16.0,
        size.y + 16.0,
        18.0,
        color_alpha(biome.border, 0.08),
    );
    mq::draw_rectangle_lines(
        corner.x - 3.0,
        corner.y - 3.0,
        size.x + 6.0,
        size.y + 6.0,
        8.0,
        color_alpha(biome.border, 0.16),
    );
    mq::draw_rectangle_lines(corner.x, corner.y, size.x, size.y, 3.0, color(biome.border));
    mq::draw_rectangle_lines(
        corner.x + 6.0,
        corner.y + 6.0,
        size.x - 12.0,
        size.y - 12.0,
        1.0,
        color_alpha(biome.border, 0.25),
    );
    let bracket = 46.0;
    for (bx, by, sx, sy) in [
        (corner.x, corner.y, 1.0, 1.0),
        (corner.x + size.x, corner.y, -1.0, 1.0),
        (corner.x, corner.y + size.y, 1.0, -1.0),
        (corner.x + size.x, corner.y + size.y, -1.0, -1.0),
    ] {
        mq::draw_line(bx, by, bx + bracket * sx, by, 3.0, color(biome.border));
        mq::draw_line(bx, by, bx, by + bracket * sy, 3.0, color(biome.border));
    }
}

fn draw_aura(game: &Game, screen: Vec2) {
    if let Some(radius) = game.aura_visual_radius() {
        let pos = screen_pos(&game.camera, game.player.pos, screen);
        let scale = game.camera.scale(screen);
        let r = radius * scale;
        let time = mq::get_time() as f32;
        mq::draw_circle(pos.x, pos.y, r, mq::Color::new(0.95, 0.45, 0.71, 0.06));
        mq::draw_circle_lines(pos.x, pos.y, r, 2.0, mq::Color::new(0.95, 0.45, 0.71, 0.38));
        mq::draw_poly_lines(
            pos.x,
            pos.y,
            12,
            r * 0.94,
            time * 0.75,
            1.1,
            mq::Color::new(1.0, 0.65, 0.85, 0.24),
        );
    }
}

fn draw_pickups(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for pickup in &game.pickups {
        let base = screen_pos(&game.camera, pickup.pos, screen);
        if !point_visible(base, 22.0 * scale, screen) {
            continue;
        }
        let bob = (time * 3.0 + pickup.pos.x * 0.02).sin() * 2.5;
        let pos = mq::vec2(base.x, base.y + bob);
        mq::draw_circle(
            base.x,
            base.y + 8.0 * scale,
            9.0 * scale,
            mq::Color::new(0.0, 0.0, 0.0, 0.25),
        );
        mq::draw_circle_lines(pos.x, pos.y, 17.0 * scale, 1.0, fade(mq::WHITE, 0.12));
        match pickup.kind {
            PickupKind::Gem { .. } => {
                mq::draw_poly(pos.x, pos.y, 4, 6.5 * scale, time * 2.0, color(COLOR_GEM));
                mq::draw_circle(pos.x, pos.y, 12.0 * scale, color_alpha(COLOR_GEM, 0.15));
            }
            PickupKind::Coin { .. } => {
                mq::draw_circle(pos.x, pos.y, 6.5 * scale, color(COLOR_COIN));
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    3.0 * scale,
                    mq::Color::new(0.75, 0.55, 0.05, 1.0),
                );
            }
            PickupKind::Medkit { .. } => {
                let r = 10.0 * scale;
                mq::draw_rectangle(pos.x - r, pos.y - r, r * 2.0, r * 2.0, mq::WHITE);
                mq::draw_rectangle(
                    pos.x - r * 0.25,
                    pos.y - r * 0.8,
                    r * 0.5,
                    r * 1.6,
                    mq::Color::new(0.85, 0.15, 0.20, 1.0),
                );
                mq::draw_rectangle(
                    pos.x - r * 0.8,
                    pos.y - r * 0.25,
                    r * 1.6,
                    r * 0.5,
                    mq::Color::new(0.85, 0.15, 0.20, 1.0),
                );
            }
            PickupKind::Magnet => {
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    10.0 * scale,
                    mq::Color::new(0.38, 0.65, 0.98, 1.0),
                );
                mq::draw_circle_lines(
                    pos.x,
                    pos.y,
                    15.0 * scale,
                    2.0,
                    mq::Color::new(0.65, 0.85, 1.0, 0.8),
                );
            }
            PickupKind::Bomb => {
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    11.0 * scale,
                    mq::Color::new(0.15, 0.15, 0.18, 1.0),
                );
                mq::draw_circle(
                    pos.x,
                    pos.y,
                    6.0 * scale,
                    mq::Color::new(0.95, 0.35, 0.25, 1.0),
                );
            }
            PickupKind::Chest => {
                let w = 26.0 * scale;
                let h = 18.0 * scale;
                mq::draw_rectangle(
                    pos.x - w / 2.0,
                    pos.y - h / 2.0,
                    w,
                    h,
                    mq::Color::new(0.55, 0.35, 0.12, 1.0),
                );
                mq::draw_rectangle(
                    pos.x - w / 2.0,
                    pos.y - h / 2.0,
                    w,
                    h * 0.35,
                    mq::Color::new(0.85, 0.65, 0.25, 1.0),
                );
                mq::draw_rectangle(
                    pos.x - 2.0,
                    pos.y - 2.0,
                    4.0,
                    6.0,
                    mq::Color::new(1.0, 0.9, 0.4, 1.0),
                );
            }
        }
    }
}

fn draw_enemy_bullets(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for bullet in &game.enemy_bullets {
        let pos = screen_pos(&game.camera, bullet.pos, screen);
        let radius = bullet.radius * scale;
        mq::draw_circle(
            pos.x,
            pos.y,
            radius * 2.2,
            mq::Color::new(0.95, 0.25, 0.55, 0.20),
        );
        mq::draw_circle(pos.x, pos.y, radius, mq::Color::new(0.98, 0.35, 0.65, 1.0));
        mq::draw_circle(
            pos.x,
            pos.y,
            radius * 0.45,
            mq::Color::new(1.0, 0.85, 0.95, 1.0),
        );
    }
}

fn draw_mines(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for mine in &game.mines {
        let pos = screen_pos(&game.camera, mine.pos, screen);
        if !point_visible(pos, mine.radius * scale + 8.0 * scale, screen) {
            continue;
        }
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            mine.radius * scale,
            1.5,
            mq::Color::new(0.98, 0.45, 0.52, 0.30),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            7.0 * scale,
            mq::Color::new(0.20, 0.16, 0.18, 1.0),
        );
        let armed = mine.arm <= 0.0;
        let blink = if armed {
            0.35 + 0.65 * ((time * 6.0).sin() * 0.5 + 0.5)
        } else {
            0.25
        };
        mq::draw_circle(
            pos.x,
            pos.y,
            3.0 * scale,
            mq::Color::new(1.0, 0.35 * blink, 0.35 * blink, 1.0),
        );
    }
}

fn draw_boss_beams(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for beam in &game.boss_beams {
        let direction = Vec2::from_angle(beam.angle);
        let start = screen_pos(&game.camera, beam.origin, screen);
        let end = screen_pos(&game.camera, beam.origin + direction * beam.length, screen);
        if !segment_visible(start, end, beam.width * scale + 8.0 * scale, screen) {
            continue;
        }
        if beam.warn > 0.0 {
            let alpha = 0.35 + (1.0 - (beam.warn / 1.15).clamp(0.0, 1.0)) * 0.45;
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                2.0 * scale,
                mq::Color::new(1.0, 0.82, 0.28, alpha),
            );
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                8.0 * scale,
                mq::Color::new(1.0, 0.45, 0.12, alpha * 0.18),
            );
        } else {
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                beam.width * scale,
                mq::Color::new(0.62, 0.18, 1.0, 0.22),
            );
            mq::draw_line(
                start.x,
                start.y,
                end.x,
                end.y,
                beam.width * 0.36 * scale,
                mq::Color::new(0.92, 0.78, 1.0, 0.92),
            );
        }
    }
}

fn draw_hazards(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for hazard in &game.hazards {
        let pos = screen_pos(&game.camera, hazard.pos, screen);
        let radius = hazard.radius * scale;
        if !point_visible(pos, radius + 4.0 * scale, screen) {
            continue;
        }
        let pulse = ((time * 9.0).sin() * 0.5 + 0.5) * 0.25 + 0.35;
        mq::draw_circle(
            pos.x,
            pos.y,
            radius,
            mq::Color::new(0.95, 0.15, 0.20, pulse * 0.45),
        );
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius,
            2.5,
            mq::Color::new(1.0, 0.30, 0.30, 0.9),
        );
        let shrink = (hazard.warn / 1.15).clamp(0.0, 1.0);
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius * shrink,
            2.0,
            mq::Color::new(1.0, 0.85, 0.55, 0.85),
        );
    }
}

fn draw_minimap(game: &Game, screen: mq::Vec2) {
    let width = 150.0;
    let height = 100.0;
    let x = screen.x - width - 20.0;
    let y = 84.0;
    draw_vertical_gradient(
        x,
        y,
        width,
        height,
        mq::Color::new(0.05, 0.07, 0.11, 0.85),
        mq::Color::new(0.02, 0.03, 0.06, 0.85),
    );
    mq::draw_rectangle_lines(
        x - 4.0,
        y - 4.0,
        width + 8.0,
        height + 8.0,
        8.0,
        mq::Color::new(0.20, 0.60, 0.58, 0.10),
    );
    mq::draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.5,
        mq::Color::new(0.30, 0.55, 0.55, 0.9),
    );
    let scale_x = width / (2.0 * ARENA_HALF.x);
    let scale_y = height / (2.0 * ARENA_HALF.y);
    let to_map = |world: Vec2| {
        mq::vec2(
            x + (world.x + ARENA_HALF.x) * scale_x,
            y + (world.y + ARENA_HALF.y) * scale_y,
        )
    };

    for (_, enemy) in game.enemies.iter() {
        let point = to_map(enemy.pos);
        let (radius, color) = match enemy.kind {
            EnemyKind::Boss => (3.5, mq::Color::new(1.0, 0.25, 0.30, 1.0)),
            EnemyKind::Elite => (2.5, mq::Color::new(1.0, 0.62, 0.20, 1.0)),
            _ => (1.2, mq::Color::new(0.75, 0.35, 0.35, 0.85)),
        };
        mq::draw_circle(point.x, point.y, radius, color);
    }
    let player = to_map(game.player.pos);
    let pulse = (mq::get_time() as f32 * 4.0).sin() * 0.5 + 0.5;
    mq::draw_circle(
        player.x,
        player.y,
        3.0 + pulse * 1.2,
        mq::Color::new(0.35, 0.95, 0.90, 0.35),
    );
    mq::draw_circle(
        player.x,
        player.y,
        2.4,
        mq::Color::new(0.55, 1.0, 0.95, 1.0),
    );
}

fn draw_particles(game: &Game, screen: Vec2, quality: arena::visual::Quality) {
    let scale = game.camera.scale(screen);
    for particle in game.particles.list.iter().take(quality.particle_budget()) {
        let pos = screen_pos(&game.camera, particle.pos, screen);
        if !point_visible(pos, particle.size * scale + 2.0, screen) {
            continue;
        }
        let life = (particle.life / particle.max_life).clamp(0.0, 1.0);
        mq::draw_circle(
            pos.x,
            pos.y,
            particle.size * scale * (0.4 + 0.8 * life),
            color_alpha(particle.color, life),
        );
    }
}

fn draw_bullets(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let spin = mq::get_time() as f32 * 9.0;
    for bullet in &game.bullets {
        let pos = screen_pos(&game.camera, bullet.pos, screen);
        if !point_visible(pos, bullet.radius * scale + 24.0 * scale, screen) {
            continue;
        }
        let dir = safe_dir(Vec2::new(bullet.vel.x, bullet.vel.y));
        glow_line(
            pos - dir * 22.0 * scale,
            pos,
            color_alpha(bullet.color, 0.30),
            bullet.radius * scale * 0.8,
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            bullet.radius * scale * 2.6,
            color_alpha(bullet.color, 0.18),
        );
        if bullet.boomerang {
            mq::draw_poly(
                pos.x,
                pos.y,
                4,
                bullet.radius * scale * 1.45,
                spin,
                color(bullet.color),
            );
            mq::draw_poly(
                pos.x,
                pos.y,
                4,
                bullet.radius * scale * 1.05,
                spin + 0.785,
                fade(mq::WHITE, 0.75),
            );
        } else {
            mq::draw_circle(pos.x, pos.y, bullet.radius * scale, color(bullet.color));
            mq::draw_circle(
                pos.x,
                pos.y,
                bullet.radius * scale * 0.45,
                fade(mq::WHITE, 0.85),
            );
        }
    }
}

fn draw_enemies(game: &Game, screen: Vec2, quality: arena::visual::Quality) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    let player = screen_pos(&game.camera, game.player.pos, screen);
    for (_, enemy) in game.enemies.iter() {
        let pos = screen_pos(&game.camera, enemy.pos, screen);
        let radius = enemy.kind.radius() * scale;
        let visual_margin = if enemy.kind == EnemyKind::Boss {
            radius * 4.5
        } else {
            radius * 2.2
        };
        if !point_visible(pos, visual_margin, screen) {
            continue;
        }
        let body = if enemy.hit_flash > 0.0 {
            mq::WHITE
        } else if enemy.enraged {
            mq::Color::new(0.98, 0.30, 0.30, 1.0)
        } else {
            color(enemy.kind.color())
        };
        let dir = safe_dir(Vec2::new(player.x - pos.x, player.y - pos.y));
        let phase = enemy.pos.x * 0.013 + enemy.pos.y * 0.017;
        let hop = match enemy.kind {
            EnemyKind::Runner
            | EnemyKind::FrostWisp
            | EnemyKind::Chaser
            | EnemyKind::EmberHound
            | EnemyKind::CrimsonDuelist => (time * 8.0 + phase).sin().abs() * 3.0 * scale,
            EnemyKind::Boss => (time * 2.2 + phase).sin() * 2.5 * scale,
            _ => 0.0,
        };

        draw_shadow(pos, radius, 0.28 * scale.min(1.5));
        let pos = Vec2::new(pos.x, pos.y - hop);
        glow(
            pos,
            radius
                * if enemy.kind == EnemyKind::Boss {
                    2.6
                } else {
                    1.7
                },
            color_alpha(
                enemy.kind.color(),
                if enemy.kind == EnemyKind::Boss {
                    0.14
                } else {
                    0.08
                },
            ),
            3,
        );
        if enemy.hit_flash > 0.0 {
            mq::draw_circle_lines(pos.x, pos.y, radius * 1.25, 2.0, fade(mq::WHITE, 0.55));
        }

        if enemy.kind == EnemyKind::Boss {
            mq::draw_circle(
                pos.x,
                pos.y,
                radius * 1.8,
                color_alpha(enemy.kind.color(), 0.10),
            );
            let pulse = 2.0 + (time * 4.0).sin() * 2.0;
            mq::draw_circle_lines(
                pos.x,
                pos.y,
                radius * 1.5 + pulse,
                2.0,
                color_alpha(enemy.kind.color(), 0.45),
            );
            if enemy.enraged {
                let radius_ring = radius * 1.8 + (time * 7.0).sin().abs() * 5.0;
                mq::draw_circle_lines(
                    pos.x,
                    pos.y,
                    radius_ring,
                    3.0,
                    mq::Color::new(1.0, 0.28, 0.28, 0.85),
                );
            }
        }

        if enemy.kind == EnemyKind::Elite {
            let affix_color = match enemy.affix {
                Some(EliteAffix::Swift) => mq::Color::new(0.30, 0.85, 1.0, 0.9),
                Some(EliteAffix::Bulwark) => mq::Color::new(0.75, 0.78, 0.88, 0.95),
                Some(EliteAffix::Ravager) => mq::Color::new(1.0, 0.28, 0.22, 0.95),
                Some(EliteAffix::Crystalline) => mq::Color::new(0.58, 0.92, 1.0, 0.95),
                Some(EliteAffix::Tempest) => mq::Color::new(1.0, 0.90, 0.30, 0.95),
                Some(EliteAffix::Vampiric) => mq::Color::new(0.92, 0.15, 0.45, 0.95),
                Some(EliteAffix::Volatile) => mq::Color::new(1.0, 0.48, 0.12, 0.95),
                Some(EliteAffix::Arcane) => mq::Color::new(0.72, 0.35, 1.0, 0.95),
                Some(EliteAffix::Juggernaut) => mq::Color::new(0.78, 0.84, 0.92, 0.95),
                Some(EliteAffix::Phantom) => mq::Color::new(0.50, 0.88, 0.95, 0.95),
                Some(EliteAffix::Molten) => mq::Color::new(1.0, 0.40, 0.10, 0.95),
                Some(EliteAffix::Frostbound) => mq::Color::new(0.60, 0.90, 1.0, 0.95),
                Some(EliteAffix::Stormborn) => mq::Color::new(0.95, 0.92, 0.35, 0.95),
                Some(EliteAffix::Voidtouched) => mq::Color::new(0.68, 0.25, 0.95, 0.95),
                Some(EliteAffix::Colossal) => mq::Color::new(0.92, 0.72, 0.40, 0.95),
                Some(EliteAffix::Solar) => mq::Color::new(1.0, 0.72, 0.18, 0.95),
                Some(EliteAffix::Abyssal) => mq::Color::new(0.55, 0.20, 0.92, 0.95),
                Some(EliteAffix::Runic) => mq::Color::new(0.68, 0.78, 0.90, 0.95),
                Some(EliteAffix::Venomous) => mq::Color::new(0.25, 0.92, 0.45, 0.95),
                Some(EliteAffix::Temporal) => mq::Color::new(0.45, 0.68, 1.0, 0.95),
                Some(EliteAffix::Astral) => mq::Color::new(0.82, 0.65, 1.0, 0.95),
                Some(EliteAffix::SolarisAffix1) => mq::Color::new(0.98, 0.75, 0.14, 0.95),
                Some(EliteAffix::VoidbornAffix2) => mq::Color::new(0.55, 0.36, 0.96, 0.95),
                Some(EliteAffix::ChronoAffix3) => mq::Color::new(0.22, 0.74, 0.97, 0.95),
                None => mq::Color::new(1.0, 0.65, 0.2, 0.7),
            };
            mq::draw_circle_lines(pos.x, pos.y, radius * 1.5, 2.5, affix_color);
            let pip = match enemy.affix {
                Some(EliteAffix::Swift) => 3,
                Some(EliteAffix::Bulwark) => 4,
                Some(EliteAffix::Ravager) => 5,
                Some(EliteAffix::Crystalline) => 6,
                Some(EliteAffix::Tempest) => 7,
                Some(EliteAffix::Vampiric) => 8,
                Some(EliteAffix::Volatile) => 9,
                Some(EliteAffix::Arcane) => 10,
                Some(EliteAffix::Juggernaut) => 11,
                Some(EliteAffix::Phantom) => 12,
                Some(EliteAffix::Molten) => 13,
                Some(EliteAffix::Frostbound) => 14,
                Some(EliteAffix::Stormborn) => 15,
                Some(EliteAffix::Voidtouched) => 16,
                Some(EliteAffix::Colossal) => 17,
                Some(EliteAffix::Solar) => 18,
                Some(EliteAffix::Abyssal) => 19,
                Some(EliteAffix::Runic) => 20,
                Some(EliteAffix::Venomous) => 21,
                Some(EliteAffix::Temporal) => 22,
                Some(EliteAffix::Astral) => 23,
                Some(EliteAffix::SolarisAffix1) => 24,
                Some(EliteAffix::VoidbornAffix2) => 25,
                Some(EliteAffix::ChronoAffix3) => 26,
                None => 2,
            };
            mq::draw_poly(
                pos.x,
                pos.y - radius - 10.0,
                pip,
                4.0 * scale,
                0.0,
                affix_color,
            );
        }

        let boss_motion = arena::visual::boss_motion(time + phase, enemy.boss_phase, enemy.enraged);
        let breathe = if enemy.kind == EnemyKind::Boss {
            boss_motion.scale
        } else if enemy.kind == EnemyKind::Elite {
            1.0 + (time * 2.6 + phase).sin() * 0.025
        } else {
            1.0
        };
        if enemy.kind == EnemyKind::Boss {
            let phase_visual = arena::visual::boss_telegraph_profile(
                enemy.boss_archetype.map(|boss| boss.index()).unwrap_or(0),
                enemy.boss_phase,
            );
            let phase_tint = if enemy.boss_phase >= 3 {
                mq::Color::new(1.0, 0.26, 0.24, 0.65)
            } else if enemy.boss_phase == 2 {
                mq::Color::new(1.0, 0.68, 0.22, 0.55)
            } else {
                mq::Color::new(0.86, 0.42, 0.98, 0.45)
            };
            mq::draw_poly_lines(
                pos.x,
                pos.y,
                8,
                radius * (1.42 + boss_motion.pulse * 0.08),
                boss_motion.ring_rotation,
                2.0 + boss_motion.phase_intensity,
                phase_tint,
            );
            mq::draw_poly_lines(
                pos.x,
                pos.y,
                4,
                radius * 1.26,
                -time * 1.8,
                1.4,
                fade(mq::WHITE, 0.28),
            );
            let ring_count = match quality {
                arena::visual::Quality::Low => phase_visual.rings.min(1),
                arena::visual::Quality::Medium => phase_visual.rings.min(2),
                arena::visual::Quality::High => phase_visual.rings.min(3),
                arena::visual::Quality::Ultra => phase_visual.rings,
            };
            for ring in 0..ring_count {
                let ring_radius = radius
                    * phase_visual.radius_scale
                    * (1.42 + ring as f32 * 0.19)
                    * (1.0 + (time * 2.6 + ring as f32).sin() * 0.025);
                mq::draw_circle_lines(
                    pos.x,
                    pos.y,
                    ring_radius,
                    (1.0 + enemy.boss_phase as f32 * 0.45) * scale.max(0.7),
                    fade(phase_tint, 0.36 / (ring as f32 + 1.0)),
                );
            }
            let ray_count = match quality {
                arena::visual::Quality::Low => phase_visual.rays.min(3),
                arena::visual::Quality::Medium => phase_visual.rays.min(5),
                arena::visual::Quality::High => phase_visual.rays.min(8),
                arena::visual::Quality::Ultra => phase_visual.rays,
            };
            for ray in 0..ray_count {
                let angle = time * (0.24 + enemy.boss_phase as f32 * 0.09)
                    + ray as f32 * std::f32::consts::TAU / ray_count as f32;
                let direction = Vec2::from_angle(angle);
                let start = pos + direction * radius * 0.72;
                let end = pos + direction * radius * (1.35 + phase_visual.radius_scale * 0.42);
                glow_line(start, end, fade(phase_tint, 0.34), 1.0 * scale.max(0.8));
            }
            // Telegraph actual ground danger pockets around the boss, in addition
            // to its phase rings and rays. Density follows the selected quality.
            let zone_count = match quality {
                arena::visual::Quality::Low => phase_visual.zones.min(1),
                arena::visual::Quality::Medium => phase_visual.zones.min(2),
                arena::visual::Quality::High => phase_visual.zones.min(3),
                arena::visual::Quality::Ultra => phase_visual.zones,
            };
            for zone in 0..zone_count {
                let angle = time * (0.12 + enemy.boss_phase as f32 * 0.035)
                    + zone as f32 * std::f32::consts::TAU / zone_count.max(1) as f32;
                let direction = Vec2::from_angle(angle);
                let zone_center = pos + direction * radius * (2.1 + zone as f32 * 0.42);
                let zone_radius = radius * (0.38 + enemy.boss_phase as f32 * 0.035);
                let zone_alpha = 0.08 + (time * 2.2 + zone as f32).sin().abs() * 0.06;
                mq::draw_circle(
                    zone_center.x,
                    zone_center.y,
                    zone_radius,
                    fade(phase_tint, zone_alpha),
                );
                mq::draw_circle_lines(
                    zone_center.x,
                    zone_center.y,
                    zone_radius,
                    1.5 * scale.max(0.8),
                    fade(phase_tint, 0.62),
                );
                for segment in 0..3 {
                    let marker_angle = angle + segment as f32 * std::f32::consts::TAU / 3.0;
                    let marker_dir = Vec2::from_angle(marker_angle);
                    glow_line(
                        zone_center + marker_dir * zone_radius * 0.72,
                        zone_center + marker_dir * zone_radius * 1.08,
                        fade(mq::WHITE, 0.32),
                        1.0 * scale.max(0.8),
                    );
                }
            }
        }
        draw_enemy_model(pos, radius * breathe, enemy.kind, dir, body, time);
        if enemy.kind == EnemyKind::Boss {
            if let Some(archetype) = enemy.boss_archetype {
                draw_boss_signature(pos, radius * breathe, archetype, time, enemy.boss_phase);
            }
        }

        if enemy.hp < enemy.max_hp {
            let fraction = (enemy.hp / enemy.max_hp).clamp(0.0, 1.0);
            draw_health_bar(
                pos,
                radius,
                fraction,
                if enemy.enraged {
                    mq::Color::new(1.0, 0.35, 0.35, 1.0)
                } else {
                    mq::Color::new(0.35, 0.92, 0.50, 1.0)
                },
            );
        }
    }
}

fn draw_fusion_vfx(game: &Game, screen: Vec2, quality: arena::visual::Quality) {
    let active = game.active_fusions();
    if active.is_empty() {
        return;
    }
    let time = mq::get_time() as f32;
    let scale = game.camera.scale(screen).max(0.65);
    let center = screen_pos(&game.camera, game.player.pos, screen);
    let (ring_limit, ray_limit, particle_limit) = match quality {
        arena::visual::Quality::Low => (1, 3, 5),
        arena::visual::Quality::Medium => (2, 5, 8),
        arena::visual::Quality::High => (3, 8, 12),
        arena::visual::Quality::Ultra => (4, 12, 18),
    };
    for fusion in active {
        let index = fusion.index();
        let profile = arena::visual::fusion_vfx_profile(index);
        let hue = index as f32;
        let tint = mq::Color::new(
            0.48 + (hue * 0.73).sin().abs() * 0.48,
            0.40 + (hue * 1.17).sin().abs() * 0.54,
            0.56 + (hue * 1.61).sin().abs() * 0.42,
            0.82,
        );
        let phase = time * (0.55 + index as f32 * 0.013) + hue * 0.67;
        let pulse = (phase * 2.4).sin() * 0.5 + 0.5;
        let radius = (profile.radius * 0.50 + index as f32 % 5.0 * 4.0) * scale;
        let rings = profile.rings.min(ring_limit);
        for ring in 0..rings {
            let ring_radius = radius * (0.72 + ring as f32 * 0.22) * (0.96 + pulse * 0.08);
            match index % 3 {
                0 => mq::draw_circle_lines(
                    center.x,
                    center.y,
                    ring_radius,
                    (1.0 + profile.intensity) * scale,
                    fade(tint, 0.25 / (ring as f32 + 1.0)),
                ),
                1 => mq::draw_poly_lines(
                    center.x,
                    center.y,
                    6 + (index % 5) as u8,
                    ring_radius,
                    phase * if ring % 2 == 0 { 0.34 } else { -0.27 },
                    (1.0 + profile.intensity) * scale,
                    fade(tint, 0.34 / (ring as f32 + 1.0)),
                ),
                _ => mq::draw_poly_lines(
                    center.x,
                    center.y,
                    4,
                    ring_radius,
                    phase * 0.52,
                    (1.0 + profile.intensity) * scale,
                    fade(tint, 0.32 / (ring as f32 + 1.0)),
                ),
            }
        }
        let rays = profile.rays.min(ray_limit);
        for ray in 0..rays {
            let angle = phase + ray as f32 * std::f32::consts::TAU / rays.max(1) as f32;
            let direction = Vec2::from_angle(angle);
            let start = center + direction * radius * 0.42;
            let end = center + direction * radius * (0.92 + pulse * 0.30);
            glow_line(
                start,
                end,
                fade(tint, 0.20 + profile.intensity * 0.18),
                1.0 * scale,
            );
        }
        let particles = (profile.particles as usize).min(particle_limit);
        for particle in 0..particles {
            let angle =
                phase * 0.72 + particle as f32 * std::f32::consts::TAU / particles.max(1) as f32;
            let direction = Vec2::from_angle(angle);
            let distance = radius * (0.78 + (phase + particle as f32).sin().abs() * 0.44);
            let point = center + direction * distance;
            let size = (1.4 + (particle % 3) as f32 * 0.8) * scale;
            mq::draw_circle(point.x, point.y, size, fade(tint, 0.24 + pulse * 0.28));
        }
    }
}

fn draw_orbs(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for (index, orb) in game.orbit_positions().iter().enumerate() {
        let pos = screen_pos(&game.camera, *orb, screen);
        if !point_visible(pos, 18.0 * scale, screen) {
            continue;
        }
        let pulse = 1.0 + (time * 4.0 + index as f32 * 1.1).sin() * 0.15;
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            13.0 * scale * pulse,
            1.0,
            mq::Color::new(0.62, 0.85, 1.0, 0.28),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            16.0 * scale * pulse,
            mq::Color::new(0.38, 0.65, 0.98, 0.16),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            9.0 * scale * pulse,
            mq::Color::new(0.42, 0.70, 1.0, 0.55),
        );
        mq::draw_poly(
            pos.x,
            pos.y,
            4,
            9.0 * scale * pulse,
            time * 5.0 + index as f32,
            mq::Color::new(0.65, 0.90, 1.0, 0.85),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            4.5 * scale * pulse,
            mq::Color::new(0.92, 0.98, 1.0, 1.0),
        );
    }
}

/// Layered, presentation-only character construction. All motion is derived from
/// the render clock; this routine never reads or mutates simulation RNG/state.
fn draw_art_segment(a: Vec2, b: Vec2, width: f32, base: mq::Color, shine: mq::Color) {
    mq::draw_line(a.x, a.y, b.x, b.y, width * 1.55, fade(mq::BLACK, 0.62));
    mq::draw_line(a.x, a.y, b.x, b.y, width, base);
    let offset = Vec2::new(-(b.y - a.y), b.x - a.x);
    let len = (offset.x * offset.x + offset.y * offset.y)
        .sqrt()
        .max(0.001);
    let n = offset * (width * 0.16 / len);
    mq::draw_line(
        a.x + n.x,
        a.y + n.y,
        b.x + n.x,
        b.y + n.y,
        (width * 0.18).max(0.7),
        fade(shine, 0.82),
    );
    mq::draw_circle(a.x, a.y, width * 0.52, shade(base, 0.72, 1.0));
    mq::draw_circle(b.x, b.y, width * 0.42, shade(base, 0.72, 1.0));
}
fn draw_art_plate(p: Vec2, r: f32, sides: u8, rot: f32, base: mq::Color, edge: mq::Color) {
    mq::draw_poly(p.x, p.y, sides.max(3), r * 1.10, rot, fade(mq::BLACK, 0.72));
    mq::draw_poly(p.x, p.y, sides.max(3), r, rot, base);
    mq::draw_poly_lines(
        p.x,
        p.y,
        sides.max(3),
        r * 0.94,
        rot,
        (r * 0.075).max(1.0),
        edge,
    );
    for i in 0..sides.min(6) {
        let a = rot + i as f32 * std::f32::consts::TAU / sides.max(3) as f32;
        let q = p + Vec2::from_angle(a) * r * 0.70;
        mq::draw_circle(q.x, q.y, (r * 0.055).max(0.8), fade(edge, 0.88));
    }
}
#[allow(clippy::too_many_arguments)]
fn draw_hero_model_v9(
    pos: Vec2,
    aim: Vec2,
    radius: f32,
    accent: mq::Color,
    body: mq::Color,
    time: f32,
    action: arena::visual::HeroAction,
    motion: arena::visual::HeroAnimation,
    blink: f32,
    character: CharacterKind,
) -> Vec2 {
    let perp = Vec2::new(-aim.y, aim.x);
    let back = aim * -1.0;
    let stride = (time * 11.0).sin();
    let cloth = shade(accent, 0.48, 1.0);
    let steel = shade(body, 0.62, 1.0);
    let bright = shade(accent, 1.45, 1.0);
    let hip = pos + back * radius * 0.16;
    // Split mantle: two tapered cloth panels with a bright stitched edge.
    let flap = motion.cloak * radius * 0.65 + stride * radius * 0.10;
    for side in [-1.0f32, 1.0] {
        let shoulder = pos + back * radius * 0.16 + perp * side * radius * 0.34;
        let tip = pos
            + back * radius * (1.55 + flap.abs() * 0.10)
            + perp * side * radius * (0.78 + flap * side * 0.12);
        let inner = pos + back * radius * 0.88 + perp * side * radius * 0.10;
        draw_triangle(shoulder, tip, inner, fade(cloth, 0.94 * blink));
        mq::draw_line(
            shoulder.x,
            shoulder.y,
            tip.x,
            tip.y,
            1.5,
            fade(bright, 0.65 * blink),
        );
        let knee =
            hip + back * radius * 0.42 + perp * side * radius * (0.30 + stride * side * 0.08);
        let foot = knee + back * radius * 0.34 + Vec2::new(0.0, radius * 0.08);
        draw_art_segment(
            hip + perp * side * radius * 0.20,
            knee,
            radius * 0.22,
            steel,
            bright,
        );
        draw_art_segment(knee, foot, radius * 0.19, shade(steel, 0.72, 1.0), bright);
        mq::draw_ellipse(
            foot.x,
            foot.y,
            radius * 0.30,
            radius * 0.18,
            aim.y.atan2(aim.x),
            shade(steel, 0.48, 1.0),
        );
    }
    // Torso is a layered breastplate over a darker under-suit, not a single blob.
    let torso = pos + aim * radius * 0.03;
    mq::draw_ellipse(
        torso.x,
        torso.y,
        radius * 0.82,
        radius * 1.12,
        aim.y.atan2(aim.x) - std::f32::consts::FRAC_PI_2,
        fade(shade(body, 0.45, 1.0), blink),
    );
    mq::draw_ellipse(
        torso.x,
        torso.y - radius * 0.05,
        radius * 0.68,
        radius * 0.94,
        aim.y.atan2(aim.x) - std::f32::consts::FRAC_PI_2,
        fade(body, blink),
    );
    draw_art_plate(
        torso + aim * radius * 0.10,
        radius * 0.48,
        6,
        aim.y.atan2(aim.x),
        fade(steel, blink),
        fade(bright, blink),
    );
    mq::draw_line(
        torso.x - aim.x * radius * 0.28,
        torso.y - aim.y * radius * 0.28,
        torso.x + aim.x * radius * 0.30,
        torso.y + aim.y * radius * 0.30,
        1.5,
        fade(mq::WHITE, 0.38 * blink),
    );
    // Articulated arms and gauntlets.
    for side in [-1.0f32, 1.0] {
        let shoulder = pos + perp * side * radius * 0.48 - aim * radius * 0.10;
        let elbow = shoulder + aim * radius * 0.12 + perp * side * radius * 0.38;
        let wrist = elbow + aim * radius * 0.28 + perp * side * radius * 0.18;
        draw_art_segment(shoulder, elbow, radius * 0.22, steel, bright);
        draw_art_segment(elbow, wrist, radius * 0.17, shade(steel, 0.78, 1.0), bright);
        draw_art_plate(
            wrist,
            radius * 0.17,
            5,
            aim.y.atan2(aim.x),
            shade(accent, 0.70, 1.0),
            bright,
        );
        draw_art_plate(
            shoulder,
            radius * 0.28,
            5,
            aim.y.atan2(aim.x),
            shade(accent, 0.74, 1.0),
            bright,
        );
    }
    // Neck, head, helmet shell and luminous visor.
    let head = pos + aim * radius * 0.36 - Vec2::new(0.0, radius * 0.04);
    mq::draw_ellipse(
        head.x,
        head.y,
        radius * 0.48,
        radius * 0.56,
        aim.y.atan2(aim.x),
        fade(shade(body, 0.48, 1.0), blink),
    );
    mq::draw_ellipse(
        head.x,
        head.y - radius * 0.03,
        radius * 0.39,
        radius * 0.45,
        aim.y.atan2(aim.x),
        fade(shade(body, 1.34, 1.0), blink),
    );
    let visor = head + aim * radius * 0.18 + perp * radius * 0.04;
    mq::draw_line(
        visor.x - perp.x * radius * 0.20,
        visor.y - perp.y * radius * 0.20,
        visor.x + perp.x * radius * 0.24,
        visor.y + perp.y * radius * 0.24,
        radius * 0.095,
        fade(mq::Color::new(0.56, 0.98, 1.0, 1.0), blink),
    );
    mq::draw_line(
        visor.x - perp.x * radius * 0.18,
        visor.y - perp.y * radius * 0.18,
        visor.x + perp.x * radius * 0.20,
        visor.y + perp.y * radius * 0.20,
        1.0,
        fade(mq::WHITE, 0.78 * blink),
    );
    // Seven class silhouettes: geometry, mass distribution and materials differ.
    match character {
        CharacterKind::Ranger => {
            let hood = head - back * radius * 0.18;
            draw_art_plate(
                hood,
                radius * 0.52,
                5,
                aim.y.atan2(aim.x),
                shade(accent, 0.62, 1.0),
                bright,
            );
            for side in [-1.0f32, 1.0] {
                draw_art_segment(
                    head + perp * side * radius * 0.18,
                    head + back * radius * 0.72 + perp * side * radius * 0.46,
                    radius * 0.10,
                    cloth,
                    bright,
                );
            }
        }
        CharacterKind::Juggernaut => {
            for side in [-1.0f32, 1.0] {
                draw_art_plate(
                    pos + perp * side * radius * 0.78,
                    radius * 0.42,
                    6,
                    0.2,
                    shade(accent, 0.68, 1.0),
                    bright,
                );
            }
            draw_art_plate(
                pos + back * radius * 0.50,
                radius * 0.42,
                5,
                0.0,
                steel,
                bright,
            );
        }
        CharacterKind::Oracle => {
            draw_triangle(
                pos + back * radius * 0.12,
                pos + back * radius * 1.85 + perp * radius * 0.58,
                pos + back * radius * 1.85 - perp * radius * 0.58,
                fade(cloth, blink),
            );
            mq::draw_circle_lines(
                pos.x,
                pos.y - radius * 0.55,
                radius * 0.72,
                2.0,
                fade(bright, 0.72 * blink),
            );
            for side in [-1.0f32, 1.0] {
                let tip = pos + back * radius * 1.25 + perp * side * radius * 0.72;
                draw_art_segment(
                    pos + perp * side * radius * 0.22,
                    tip,
                    radius * 0.075,
                    accent,
                    bright,
                );
            }
        }
        CharacterKind::Arcanist => {
            draw_art_plate(
                head - Vec2::new(0.0, radius * 0.42),
                radius * 0.52,
                5,
                -std::f32::consts::FRAC_PI_2,
                shade(accent, 0.72, 1.0),
                bright,
            );
            draw_art_plate(
                pos + back * radius * 0.54,
                radius * 0.30,
                4,
                time * 0.25,
                steel,
                bright,
            );
        }
        CharacterKind::Vanguard => {
            draw_art_plate(
                pos + aim * radius * 0.76 + perp * radius * 0.72,
                radius * 0.54,
                5,
                aim.y.atan2(aim.x),
                shade(accent, 0.76, 1.0),
                bright,
            );
            draw_art_segment(
                pos + back * radius * 0.24 + perp * radius * 0.52,
                pos + aim * radius * 0.30 + perp * radius * 0.86,
                radius * 0.13,
                steel,
                bright,
            );
        }
        CharacterKind::Engineer => {
            let pack = pos + back * radius * 0.80 - perp * radius * 0.20;
            draw_art_plate(
                pack,
                radius * 0.43,
                6,
                0.2,
                shade(accent, 0.64, 1.0),
                bright,
            );
            for i in 0..3 {
                let p = pack + perp * (i as f32 - 1.0) * radius * 0.20;
                mq::draw_circle(
                    p.x,
                    p.y,
                    radius * 0.07,
                    fade(mq::Color::new(0.36, 0.96, 1.0, 1.0), blink),
                );
            }
        }
        CharacterKind::Chronomancer => {
            mq::draw_circle_lines(
                pos.x,
                pos.y,
                radius * 1.48,
                2.0,
                fade(mq::Color::new(0.58, 0.84, 1.0, 1.0), 0.52 * blink),
            );
            mq::draw_circle_lines(
                pos.x,
                pos.y,
                radius * 1.22,
                1.1,
                fade(mq::Color::new(0.96, 0.76, 0.34, 1.0), 0.58 * blink),
            );
            for i in 0..4 {
                let a = time * 0.7 + i as f32 * std::f32::consts::FRAC_PI_2;
                let p = pos + Vec2::from_angle(a) * radius * 1.48;
                draw_art_plate(p, radius * 0.12, 4, a, accent, bright);
            }
        }
    }
    // Controlled class emitter and a fine silhouette rim.
    glow(pos, radius * 1.35, fade(accent, 0.07 * blink), 2);
    mq::draw_ellipse_lines(
        pos.x,
        pos.y,
        radius * 0.78,
        radius * 1.12,
        aim.y.atan2(aim.x) - std::f32::consts::FRAC_PI_2,
        1.1,
        fade(bright, 0.42 * blink),
    );
    let _ = action;
    head
}

fn draw_player(game: &Game, screen: Vec2, quality: arena::visual::Quality) {
    let scale = game.camera.scale(screen);
    let pos = screen_pos(&game.camera, game.player.pos, screen);
    let blink = if game.player.invuln > 0.0 {
        0.45 + 0.55 * (game.player.invuln * 30.0).sin().abs()
    } else {
        1.0
    };
    let radius = PLAYER_RADIUS * scale;
    let accent = game
        .weapons
        .first()
        .map(|weapon| color(weapon.kind.color()))
        .unwrap_or(color(COLOR_PLAYER));
    // Корпус всегда бирюзовый, чтобы игрок не сливался с врагами; цвет оружия
    // остаётся акцентом плаща и наплечников.
    let body_c = color(COLOR_PLAYER);
    let time = mq::get_time() as f32;

    // Оружие всегда смотрит туда, куда реально ушёл последний выстрел:
    // по курсору при ЛКМ, иначе — по автоматически выбранной цели.
    let aim = safe_dir(Vec2::new(game.aim_dir.x, game.aim_dir.y));
    let back = Vec2::new(-aim.x, -aim.y);

    draw_shadow(pos, radius, 0.30);
    glow(pos, radius * 3.0, color_alpha(COLOR_PLAYER, 0.12), 4);
    // Покачивание корпуса и развевающийся плащ.
    let action = if game.player.hp <= 0.0 {
        arena::visual::HeroAction::Death
    } else if game.dash_timer > 0.0 {
        arena::visual::HeroAction::Dash
    } else if game.player.invuln > 0.04 {
        arena::visual::HeroAction::Hurt
    } else if game.shooting || game.muzzle_flash > 0.05 {
        arena::visual::HeroAction::Attack
    } else if game.visual_move.len_sq() > 0.01 {
        arena::visual::HeroAction::Run
    } else {
        arena::visual::HeroAction::Idle
    };
    let motion = arena::visual::hero_animation(game.character, action, time);
    let blink = blink * motion.alpha;
    let bob = motion.bob * radius;
    let lean_dir = if action == arena::visual::HeroAction::Run {
        safe_dir(Vec2::new(game.visual_move.x, game.visual_move.y))
    } else {
        aim
    };
    let pos = pos + Vec2::new(lean_dir.x * motion.lean * radius, bob);
    let radius = radius * motion.squash;

    if game.dash_timer > 0.0 {
        let dash_dir = safe_dir(Vec2::new(game.dash_dir.x, game.dash_dir.y));
        for step in 1..4 {
            let trail = pos - dash_dir * radius * step as f32 * 0.7;
            mq::draw_circle(
                trail.x,
                trail.y,
                radius * (0.9 - step as f32 * 0.18),
                color_alpha(COLOR_PLAYER, 0.16 * blink),
            );
        }
    }

    mq::draw_circle(
        pos.x,
        pos.y,
        radius * 2.1,
        color_alpha(COLOR_PLAYER, 0.08 * blink),
    );
    mq::draw_circle(pos.x, pos.y, radius * 1.55, fade(accent, 0.10 * blink));

    let perp = Vec2::new(-aim.y, aim.x);
    let head = draw_hero_model_v9(
        pos,
        aim,
        radius,
        accent,
        body_c,
        time,
        action,
        motion,
        blink,
        game.character,
    );

    // Классовая анимация и силуэт для каждого из 7 героев.
    match game.character {
        CharacterKind::Chronomancer => {
            mq::draw_circle_lines(
                pos.x,
                pos.y,
                radius * 1.68,
                1.4,
                fade(mq::Color::new(0.45, 0.85, 1.0, 0.55), blink),
            );
            let h1 = Vec2::from_angle(time * 2.4) * radius * 1.68;
            let h2 = Vec2::from_angle(-time * 4.2) * radius * 1.32;
            mq::draw_line(
                pos.x,
                pos.y,
                pos.x + h1.x,
                pos.y + h1.y,
                1.6,
                fade(mq::Color::new(0.98, 0.85, 0.35, 0.75), blink),
            );
            mq::draw_circle(
                pos.x + h2.x,
                pos.y + h2.y,
                (2.6 * scale).max(2.0),
                fade(mq::Color::new(0.55, 0.95, 1.0, 0.9), blink),
            );
        }
        CharacterKind::Arcanist => {
            for orb_i in 0..3 {
                let ang = time * 2.8 + orb_i as f32 * (std::f32::consts::TAU / 3.0);
                let op = pos + Vec2::from_angle(ang) * radius * 1.58;
                mq::draw_circle(
                    op.x,
                    op.y,
                    (3.2 * scale).max(2.2),
                    fade(mq::Color::new(0.75, 0.48, 1.0, 0.88), blink),
                );
            }
        }
        CharacterKind::Oracle => {
            mq::draw_poly_lines(
                pos.x,
                pos.y,
                8,
                radius * 1.55,
                time * 1.4,
                1.5,
                fade(mq::Color::new(1.0, 0.88, 0.42, 0.60), blink),
            );
        }
        CharacterKind::Vanguard => {
            for side in [-1.0f32, 1.0] {
                let plate = pos + perp * side * radius * 1.25 + aim * radius * 0.25;
                mq::draw_poly(
                    plate.x,
                    plate.y,
                    4,
                    radius * 0.36,
                    aim.angle(),
                    fade(mq::Color::new(0.95, 0.72, 0.28, 0.92), blink),
                );
            }
        }
        CharacterKind::Juggernaut => {
            for side in [-1.0f32, 1.0] {
                let pauldron = pos + perp * side * radius * 1.05;
                mq::draw_circle(
                    pauldron.x,
                    pauldron.y,
                    radius * 0.44,
                    fade(mq::Color::new(0.85, 0.40, 0.26, 0.95), blink),
                );
            }
        }
        CharacterKind::Engineer => {
            let drone = pos + back * radius * 1.35 + perp * (time * 3.2).sin() * radius * 0.55;
            mq::draw_poly(
                drone.x,
                drone.y,
                6,
                radius * 0.34,
                time * 3.0,
                fade(mq::Color::new(0.95, 0.78, 0.30, 0.95), blink),
            );
            mq::draw_circle(
                drone.x,
                drone.y,
                radius * 0.14,
                fade(mq::Color::new(0.35, 0.95, 1.0, 1.0), blink),
            );
        }
        CharacterKind::Ranger => {
            let laser_end = pos + aim * radius * 2.8;
            mq::draw_line(
                head.x,
                head.y,
                laser_end.x,
                laser_end.y,
                1.0,
                fade(mq::Color::new(0.40, 1.0, 0.72, 0.35), blink),
            );
        }
    }

    if game.muzzle_flash > 0.05 {
        let wave_r = radius * (1.2 + (1.0 - game.muzzle_flash.min(1.0)) * 0.9);
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            wave_r,
            1.6,
            fade(accent, game.muzzle_flash.min(1.0) * 0.45),
        );
    }

    // Диегетическая дуга HP и готовности рывка под героем.
    let hp_frac = (game.player.hp / game.player.max_hp.max(1.0)).clamp(0.0, 1.0);
    let hp_w = radius * 2.3;
    let hp_x = pos.x - hp_w * 0.5;
    let hp_y = pos.y + radius * 1.58;
    mq::draw_rectangle(
        hp_x - 1.0,
        hp_y - 1.0,
        hp_w + 2.0,
        5.0,
        mq::Color::new(0.04, 0.05, 0.08, 0.85),
    );
    let hp_col = if hp_frac > 0.5 {
        mq::Color::new(0.32, 0.94, 0.56, 0.95)
    } else if hp_frac > 0.25 {
        mq::Color::new(0.98, 0.76, 0.26, 0.95)
    } else {
        mq::Color::new(0.98, 0.30, 0.32, 0.95)
    };
    mq::draw_rectangle(hp_x, hp_y, hp_w * hp_frac, 3.0, hp_col);
    let dash_ready = game.ability_cooldown <= 0.0;
    mq::draw_circle(
        hp_x + hp_w + 5.0,
        hp_y + 1.5,
        2.6,
        if dash_ready {
            mq::Color::new(0.35, 0.96, 1.0, 0.95)
        } else {
            mq::Color::new(0.28, 0.34, 0.42, 0.65)
        },
    );

    let weapon = game
        .weapons
        .first()
        .map(|weapon| weapon.kind)
        .unwrap_or(WeaponKind::Pistol);
    let weapon_pose =
        arena::visual::weapon_motion(weapon, time, game.shooting || game.muzzle_flash > 0.05);
    let weapon_angle = weapon_pose.angle + weapon_pose.swing * 0.22;
    let weapon_aim = Vec2::new(
        aim.x * weapon_angle.cos() - aim.y * weapon_angle.sin(),
        aim.x * weapon_angle.sin() + aim.y * weapon_angle.cos(),
    );
    let weapon_perp = Vec2::new(-weapon_aim.y, weapon_aim.x);
    let weapon_radius = radius * weapon_pose.scale;
    let kick = game.muzzle_flash.min(1.0) * radius * 0.28 + weapon_pose.recoil * radius * 0.35;
    let hand = pos + weapon_aim * radius * 0.25 + weapon_perp * radius * 0.66 - weapon_aim * kick;
    let muzzle = hand + weapon_aim * weapon_radius * 1.05;
    match weapon {
        WeaponKind::Pistol => {
            mq::draw_line(
                hand.x,
                hand.y,
                muzzle.x,
                muzzle.y,
                3.5,
                shade(accent, 1.1, 1.0),
            );
            mq::draw_circle(
                muzzle.x,
                muzzle.y,
                3.0 * scale,
                fade(mq::WHITE, 0.9 * blink),
            );
        }
        WeaponKind::Shotgun => {
            for offset in [-0.14f32, 0.14] {
                let shift = weapon_perp * radius * offset;
                mq::draw_line(
                    hand.x + shift.x,
                    hand.y + shift.y,
                    muzzle.x + shift.x,
                    muzzle.y + shift.y,
                    2.8,
                    shade(accent, 1.1, 1.0),
                );
            }
        }
        WeaponKind::Knife => {
            for offset in [0.0f32, 0.28, -0.28] {
                let direction = safe_dir(weapon_aim + weapon_perp * offset);
                let start = hand + direction * radius * 0.15;
                let end = start + direction * weapon_radius * 1.05;
                draw_triangle(
                    end,
                    start + weapon_perp * 3.0,
                    start - weapon_perp * 3.0,
                    fade(mq::WHITE, 0.9 * blink),
                );
            }
        }
        WeaponKind::Boomerang => {
            let spin = time * 8.0;
            let tip = hand + weapon_aim * weapon_radius * 0.85;
            let a = hand + weapon_aim * radius * 0.25 + weapon_perp * weapon_radius * 0.35;
            let b = hand + weapon_aim * radius * 0.25 - weapon_perp * weapon_radius * 0.35;
            draw_triangle(a, b, tip, shade(accent, 1.1, 1.0));
            mq::draw_circle(pos.x, pos.y, radius * 1.8, fade(accent, 0.05));
            let _ = spin;
        }
        WeaponKind::Lightning => {
            mq::draw_line(
                hand.x,
                hand.y,
                hand.x + weapon_aim.x * weapon_radius * 0.6,
                hand.y + weapon_aim.y * weapon_radius * 0.6,
                2.5,
                shade(accent, 0.8, 1.0),
            );
            mq::draw_circle(
                hand.x + weapon_aim.x * weapon_radius * 0.9,
                hand.y + weapon_aim.y * weapon_radius * 0.9,
                weapon_radius * 0.24,
                fade(mq::Color::new(0.95, 0.95, 0.55, 1.0), blink),
            );
            mq::draw_circle_lines(
                hand.x + weapon_aim.x * weapon_radius * 0.9,
                hand.y + weapon_aim.y * weapon_radius * 0.9,
                weapon_radius * 0.36,
                1.5,
                fade(mq::WHITE, 0.5 * blink),
            );
        }
        WeaponKind::Aura => {
            mq::draw_circle_lines(
                pos.x,
                pos.y,
                weapon_radius * 1.9,
                1.5,
                fade(accent, 0.5 * blink),
            );
        }
        WeaponKind::Orbit => {
            mq::draw_circle(
                hand.x,
                hand.y,
                weapon_radius * 0.28,
                fade(accent, 0.95 * blink),
            );
        }
        WeaponKind::Mine => {
            mq::draw_rectangle(
                hand.x - weapon_radius * 0.20,
                hand.y - weapon_radius * 0.26,
                weapon_radius * 0.40,
                weapon_radius * 0.52,
                shade(accent, 0.9, blink),
            );
            mq::draw_circle(
                hand.x,
                hand.y - weapon_radius * 0.3,
                radius * 0.10,
                fade(mq::Color::new(1.0, 0.4, 0.3, 1.0), blink),
            );
        }
    }

    if game.shooting {
        let end = muzzle + weapon_aim * radius * (18.0 + weapon_pose.trail * 8.0);
        glow_line(
            muzzle,
            end,
            fade(accent, 0.20 + weapon_pose.trail * 0.28),
            1.2 + weapon_pose.trail * 1.2,
        );
        mq::draw_circle(
            end.x,
            end.y,
            3.5,
            fade(mq::Color::new(0.75, 1.0, 0.95, 1.0), 0.8),
        );
        mq::draw_circle_lines(
            end.x,
            end.y,
            7.0,
            1.0,
            fade(mq::Color::new(0.45, 1.0, 0.85, 1.0), 0.4),
        );
    }
    if game.muzzle_flash > 0.0 {
        let vfx = arena::visual::weapon_vfx_profile(weapon);
        let ring_budget = match quality {
            arena::visual::Quality::Low => 1,
            arena::visual::Quality::Medium => vfx.rings.min(2),
            arena::visual::Quality::High => vfx.rings.min(3),
            arena::visual::Quality::Ultra => vfx.rings,
        };
        for ring in 0..ring_budget {
            let ring_radius = (5.0 + ring as f32 * 7.0 + (1.0 - game.muzzle_flash) * 5.0) * scale;
            mq::draw_circle_lines(
                muzzle.x,
                muzzle.y,
                ring_radius,
                (1.0 + vfx.intensity) * scale,
                fade(accent, game.muzzle_flash * (0.42 / (ring as f32 + 1.0))),
            );
        }
        let ray_budget = match quality {
            arena::visual::Quality::Low => vfx.rays.min(3),
            arena::visual::Quality::Medium => vfx.rays.min(5),
            arena::visual::Quality::High => vfx.rays.min(8),
            arena::visual::Quality::Ultra => vfx.rays,
        };
        for ray in 0..ray_budget {
            let angle = time * 2.0 + ray as f32 * std::f32::consts::TAU / vfx.rays as f32;
            let direction = Vec2::from_angle(angle);
            let start = Vec2::new(muzzle.x, muzzle.y) + direction * radius * 0.2;
            let end =
                Vec2::new(muzzle.x, muzzle.y) + direction * radius * (0.7 + vfx.intensity * 0.4);
            glow_line(
                start,
                end,
                fade(accent, game.muzzle_flash * 0.32),
                1.0 * scale,
            );
        }
        mq::draw_circle(
            muzzle.x,
            muzzle.y,
            6.0 + game.muzzle_flash * 9.0,
            color_alpha(Rgba::rgb(253, 224, 71), game.muzzle_flash * 0.8),
        );
        mq::draw_circle_lines(
            muzzle.x,
            muzzle.y,
            4.0 + game.muzzle_flash * 12.0,
            1.5,
            fade(mq::WHITE, game.muzzle_flash * 0.6),
        );
    }
    // Пульс готовности рывка вокруг игрока.
    if game.ability_ready() {
        let pulse = (time * 3.0).sin() * 0.5 + 0.5;
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius * (1.5 + pulse * 0.25),
            1.0,
            fade(mq::Color::new(0.35, 0.95, 0.80, 1.0), 0.10 + pulse * 0.10),
        );
    }
}

fn draw_float_texts(game: &Game, screen: Vec2) {
    for text in &game.float_texts.list {
        let pos = screen_pos(&game.camera, text.pos, screen);
        let life = (text.life / text.max_life).clamp(0.0, 1.0);
        let size = 20.0 + (1.0 - life) * 6.0;
        mq::draw_text(
            &text.text,
            pos.x,
            pos.y,
            size,
            color_alpha(text.color, life),
        );
    }
}

fn draw_profiler(
    screen: mq::Vec2,
    frame_dt: f64,
    update_ms: f32,
    draw_ms: f32,
    game: Option<&Game>,
) {
    let fps = if frame_dt > 0.0 {
        (1.0 / frame_dt) as f32
    } else {
        0.0
    };
    let width = 300.0;
    let height = 110.0;
    let x = screen.x - width - 22.0;
    let y = screen.y - height - 120.0;
    mq::draw_rectangle(x, y, width, height, mq::Color::new(0.02, 0.03, 0.06, 0.88));
    mq::draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.5,
        mq::Color::new(0.35, 0.55, 0.65, 0.9),
    );
    let white = mq::Color::new(0.85, 0.92, 0.98, 1.0);
    mq::draw_text(format!("FPS {:.0}", fps), x + 10.0, y + 24.0, 17.0, white);
    mq::draw_text(
        format!("update {:.2} ms", update_ms),
        x + 10.0,
        y + 46.0,
        15.0,
        mq::Color::new(0.62, 0.86, 0.95, 1.0),
    );
    mq::draw_text(
        format!("draw   {:.2} ms", draw_ms),
        x + 10.0,
        y + 66.0,
        15.0,
        mq::Color::new(0.70, 0.86, 0.70, 1.0),
    );
    if let Some(game) = game {
        mq::draw_text(
            format!(
                "врагов {} | пуль {} | зон {}",
                game.enemies.len(),
                game.bullets.len() + game.enemy_bullets.len(),
                game.hazards.len()
            ),
            x + 10.0,
            y + 88.0,
            13.0,
            mq::Color::new(0.60, 0.66, 0.76, 1.0),
        );
    }
}

fn draw_ability(game: &Game, screen: mq::Vec2) {
    let x = 22.0;
    let y = screen.y - 214.0;
    let size = 56.0;
    let ready = game.ability_ready();
    let accent = if ready {
        mq::Color::new(0.35, 0.95, 0.80, 1.0)
    } else {
        mq::Color::new(0.40, 0.46, 0.55, 1.0)
    };
    if ready {
        glow(
            Vec2::new(x + size * 0.5, y + size * 0.5),
            size * 0.95,
            fade(accent, 0.22),
            3,
        );
    }
    mq::draw_rectangle(x, y, size, size, mq::Color::new(0.07, 0.10, 0.15, 0.92));
    mq::draw_rectangle_lines(x, y, size, size, 2.0, accent);
    let progress = game.ability_progress();
    mq::draw_rectangle(
        x + 3.0,
        y + size - (size - 6.0) * progress - 3.0,
        size - 6.0,
        (size - 6.0) * progress,
        mq::Color::new(0.30, 0.85, 0.72, 0.45),
    );
    mq::draw_text("РЫВОК", x + 5.0, y + 22.0, 15.0, mq::WHITE);
    mq::draw_text(
        if ready { "SPACE" } else { "..." },
        x + 5.0,
        y + 42.0,
        13.0,
        accent,
    );
}

fn draw_hud(game: &Game, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let white = mq::WHITE;
    let dim = mq::Color::new(0.62, 0.68, 0.78, 1.0);
    // Панели HUD: мягкие градиенты сверху и снизу.
    draw_vertical_gradient(
        0.0,
        0.0,
        screen.x,
        176.0 * scale,
        mq::Color::new(0.02, 0.03, 0.06, 0.78),
        mq::Color::new(0.02, 0.03, 0.05, 0.0),
    );
    mq::draw_rectangle(
        0.0,
        176.0 * scale,
        screen.x,
        1.0 * scale,
        mq::Color::new(0.30, 0.60, 0.58, 0.28),
    );
    draw_vertical_gradient(
        0.0,
        screen.y - 118.0 * scale,
        screen.x,
        118.0 * scale,
        mq::Color::new(0.02, 0.03, 0.05, 0.0),
        mq::Color::new(0.02, 0.03, 0.06, 0.72),
    );
    mq::draw_rectangle(
        0.0,
        screen.y - 118.0 * scale,
        screen.x,
        1.0 * scale,
        mq::Color::new(0.30, 0.60, 0.58, 0.25),
    );

    // Верхняя полоса опыта во всю ширину экрана (в стиле лидеров жанра).
    let xp_frac = (game.xp / game.xp_next.max(1.0)).clamp(0.0, 1.0);
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        5.0 * scale,
        mq::Color::new(0.06, 0.08, 0.12, 0.95),
    );
    draw_vertical_gradient(
        0.0,
        0.0,
        screen.x * xp_frac,
        5.0 * scale,
        mq::Color::new(0.32, 0.96, 0.92, 1.0),
        mq::Color::new(0.18, 0.62, 0.88, 1.0),
    );

    let biome = biomes::for_wave(game.wave);
    mq::draw_text(
        biome.name,
        22.0 * scale,
        84.0 * scale,
        16.0 * scale,
        color(biome.accent),
    );
    let (biome_eff, _) = biome.effect_info();
    mq::draw_text(
        format!("ЭФФЕКТ: {}", biome_eff),
        22.0 * scale,
        102.0 * scale,
        13.0 * scale,
        fade(color(biome.accent), 0.88),
    );
    let mut hud_y = 122.0 * scale;
    let arena_event = arena::arena_events::for_wave(game.wave, biome.kind);
    mq::draw_text(
        format!("СОБЫТИЕ: {}", arena_event.name),
        22.0 * scale,
        hud_y,
        14.0 * scale,
        color(biome.accent),
    );
    hud_y += 17.0 * scale;
    mq::draw_text(
        arena_event.description,
        22.0 * scale,
        hud_y,
        12.0 * scale,
        mq::Color::new(0.72, 0.78, 0.88, 1.0),
    );
    hud_y += 19.0 * scale;
    let contract = &game.contract;
    let contract_line = if contract.completed {
        format!(
            "КОНТРАКТ: {} | ВЫПОЛНЕНО | +{} зол.",
            contract.title(),
            contract.reward
        )
    } else {
        format!(
            "КОНТРАКТ: {} | {} | {}",
            contract.title(),
            contract.progress_text(),
            contract.description()
        )
    };
    mq::draw_text(
        &contract_line,
        22.0 * scale,
        hud_y,
        13.0 * scale,
        if contract.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.65, 0.73, 0.84, 1.0)
        },
    );
    hud_y += 18.0 * scale;

    if !game.relics.is_empty() {
        let relic_names = game
            .relics
            .iter()
            .map(|relic| relic.name())
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("РЕЛИКВИИ: {}", relic_names),
            22.0 * scale,
            hud_y,
            13.0 * scale,
            mq::Color::new(0.78, 0.68, 1.0, 1.0),
        );
        hud_y += 18.0 * scale;
        let resonances = game.active_relic_resonances();
        if !resonances.is_empty() {
            let label = resonances
                .iter()
                .map(|item| item.name())
                .collect::<Vec<_>>()
                .join(" / ");
            mq::draw_text(
                format!("РЕЗОНАНС: {}", label),
                22.0 * scale,
                hud_y,
                13.0 * scale,
                mq::Color::new(0.48, 0.90, 0.82, 1.0),
            );
            hud_y += 18.0 * scale;
        }
    }

    if !game.gear.is_empty() {
        let gear_names = game
            .gear
            .iter()
            .enumerate()
            .map(|(index, item)| {
                format!(
                    "{} [{}]",
                    item.name(),
                    ItemRarity::from_tier(*game.gear_quality.get(index).unwrap_or(&0)).name()
                )
            })
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("ЭКИПИРОВКА: {}", gear_names),
            22.0 * scale,
            hud_y,
            13.0 * scale,
            mq::Color::new(0.42, 0.92, 0.72, 1.0),
        );
        hud_y += 18.0 * scale;
        if let Some(set_name) = game.active_gear_set_name() {
            mq::draw_text(
                set_name,
                22.0 * scale,
                hud_y,
                12.0 * scale,
                mq::Color::new(1.0, 0.78, 0.30, 1.0),
            );
            hud_y += 17.0 * scale;
        }
    }

    let fusions = game.active_fusions();
    if !fusions.is_empty() {
        let names = fusions
            .iter()
            .map(|fusion| fusion.name())
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("СЛИЯНИЕ: {}", names),
            22.0 * scale,
            hud_y,
            12.0 * scale,
            mq::Color::new(0.80, 0.58, 1.0, 1.0),
        );
        hud_y += 17.0 * scale;
    }

    let room = &game.secret_room;
    mq::draw_text(
        format!(
            "ТАЙНАЯ КОМНАТА: {}",
            if !room.active {
                "откроется при смене биома".to_string()
            } else {
                format!(
                    "{} | {}/{}{}",
                    room.name,
                    room.progress,
                    room.target,
                    if room.completed {
                        " | НАГРАДА ПОЛУЧЕНА"
                    } else {
                        ""
                    }
                )
            }
        ),
        22.0 * scale,
        hud_y,
        12.0 * scale,
        if room.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.72, 0.82, 0.94, 1.0)
        },
    );
    hud_y += 17.0 * scale;

    if game.mutator != RunMutator::Standard {
        mq::draw_text(
            format!(
                "РЕЖИМ: {} ({})",
                game.mutator.name(),
                game.mutator.description()
            ),
            22.0 * scale,
            hud_y,
            12.0 * scale,
            mq::Color::new(0.95, 0.78, 0.38, 1.0),
        );
        hud_y += 17.0 * scale;
    }

    if game.curse_stacks > 0 {
        mq::draw_text(
            format!(
                "ПРОКЛЯТИЕ: {}/5 (+{}% зол., +{}% опыта)",
                game.curse_stacks,
                game.curse_stacks as u32 * 20,
                game.curse_stacks as u32 * 15
            ),
            22.0 * scale,
            hud_y,
            12.0 * scale,
            mq::Color::new(0.96, 0.48, 0.56, 1.0),
        );
        hud_y += 17.0 * scale;
    }

    let trial = &game.realm_trial;
    mq::draw_text(
        format!(
            "ИСПЫТАНИЕ: {} | {}/{}{}",
            trial.name,
            trial.progress,
            trial.target,
            if trial.completed {
                " | ВЫПОЛНЕНО"
            } else {
                ""
            }
        ),
        22.0 * scale,
        hud_y,
        12.0 * scale,
        if trial.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.72, 0.82, 0.94, 1.0)
        },
    );

    // Здоровье.
    let hp_width = 250.0 * scale;
    mq::draw_rectangle(
        22.0 * scale,
        20.0 * scale,
        hp_width,
        16.0 * scale,
        mq::Color::new(0.08, 0.08, 0.12, 1.0),
    );
    let hp_fill = hp_width * game.hp_fraction();
    draw_vertical_gradient(
        22.0 * scale,
        20.0 * scale,
        hp_fill,
        16.0 * scale,
        mq::Color::new(0.98, 0.42, 0.38, 1.0),
        mq::Color::new(0.72, 0.14, 0.20, 1.0),
    );
    mq::draw_rectangle(
        22.0 * scale,
        20.0 * scale,
        hp_fill,
        4.0 * scale,
        fade(mq::WHITE, 0.22),
    );
    if hp_fill > 0.0 {
        mq::draw_circle(
            22.0 * scale + hp_fill,
            28.0 * scale,
            3.0 * scale,
            fade(mq::Color::new(1.0, 0.75, 0.60, 1.0), 0.8),
        );
    }
    for tick in 1..5 {
        let tx = 22.0 * scale + hp_width * tick as f32 / 5.0;
        mq::draw_line(
            tx,
            20.0 * scale,
            tx,
            36.0 * scale,
            1.0 * scale,
            mq::Color::new(0.0, 0.0, 0.0, 0.35),
        );
    }
    mq::draw_text(
        format!("HP {:.0}/{:.0}", game.player.hp.ceil(), game.player.max_hp),
        22.0 * scale,
        58.0 * scale,
        20.0 * scale,
        white,
    );

    // Волна и таймер.
    let wave_text = if game.endless {
        format!("ВОЛНА {} | БЕСКОНЕЧНО", game.wave)
    } else {
        format!("ВОЛНА {} / {}", game.wave, WAVES_TO_WIN)
    };
    let wave_size = mq::measure_text(&wave_text, None, (22.0 * scale) as u16, 1.0);
    mq::draw_text(
        &wave_text,
        (screen.x - wave_size.width) / 2.0,
        36.0 * scale,
        22.0 * scale,
        white,
    );
    let shown_time = if game.endless {
        game.elapsed
    } else {
        game.time_left()
    };
    let timer_text = format!(
        "{:02}:{:02}",
        (shown_time / 60.0) as u32,
        (shown_time % 60.0) as u32
    );
    let timer_size = mq::measure_text(&timer_text, None, (20.0 * scale) as u16, 1.0);
    mq::draw_text(
        &timer_text,
        (screen.x - timer_size.width) / 2.0,
        62.0 * scale,
        20.0 * scale,
        dim,
    );

    // Полоса босса.
    if let Some(fraction) = game.boss_hp_fraction() {
        let bar_width = screen.x * 0.5;
        let x = (screen.x - bar_width) / 2.0;
        mq::draw_rectangle(
            x,
            76.0 * scale,
            bar_width,
            12.0 * scale,
            mq::Color::new(0.10, 0.05, 0.08, 1.0),
        );
        draw_vertical_gradient(
            x,
            76.0 * scale,
            bar_width * fraction,
            12.0 * scale,
            mq::Color::new(1.0, 0.35, 0.35, 1.0),
            mq::Color::new(0.62, 0.08, 0.18, 1.0),
        );
        mq::draw_rectangle(
            x,
            76.0 * scale,
            bar_width * fraction,
            3.0 * scale,
            fade(mq::WHITE, 0.25),
        );
        let boss_profile = game
            .boss
            .and_then(|entity| game.enemies.get(entity))
            .and_then(|enemy| enemy.boss_archetype)
            .map(|archetype| archetype.profile());
        let (m3, m2) = boss_profile
            .map(|p| (p.phase_three_at, p.phase_two_at))
            .unwrap_or((0.30, 0.66));
        for marker in [m3, m2] {
            let tx = x + bar_width * marker;
            mq::draw_line(
                tx,
                75.0 * scale,
                tx,
                89.0 * scale,
                1.6 * scale,
                mq::Color::new(1.0, 0.92, 0.55, 0.72),
            );
        }
        let boss_label = match boss_profile {
            Some(p) => format!("{} — {} [{}]", p.name, p.title, p.mechanic.name()),
            None => "БОСС".to_string(),
        };
        mq::draw_text(
            &boss_label,
            x,
            72.0,
            15.0 * scale,
            mq::Color::new(1.0, 0.60, 0.56, 1.0),
        );
        if let Some(enemy) = game.boss.and_then(|entity| game.enemies.get(entity)) {
            let phase = match enemy.boss_phase {
                1 => "ФАЗА I",
                2 => "ФАЗА II — ЯРОСТЬ",
                _ => "ФАЗА III — КАТАКЛИЗМ",
            };
            let phase_color = if enemy.boss_phase >= 3 {
                mq::Color::new(1.0, 0.28, 0.22, 1.0)
            } else if enemy.boss_phase == 2 {
                mq::Color::new(1.0, 0.68, 0.24, 1.0)
            } else {
                mq::Color::new(0.75, 0.78, 0.86, 1.0)
            };
            let phase_size = mq::measure_text(phase, None, (12.0 * scale) as u16, 1.0);
            mq::draw_text(
                phase,
                x + bar_width - phase_size.width,
                72.0 * scale,
                12.0 * scale,
                phase_color,
            );
        }
    }

    // Счётчики.
    let counters = format!(
        "убийств {} | золото {} | ур. {}",
        game.kills,
        game.gold_earned(),
        game.level
    );
    let counters_size = mq::measure_text(&counters, None, (18.0 * scale) as u16, 1.0);
    mq::draw_text(
        &counters,
        screen.x - counters_size.width - 22.0 * scale,
        34.0 * scale,
        18.0 * scale,
        white,
    );
    let fps = format!("{} fps", mq::get_fps());
    let fps_size = mq::measure_text(&fps, None, (15.0 * scale) as u16, 1.0);
    mq::draw_text(
        &fps,
        screen.x - fps_size.width - 22.0 * scale,
        56.0 * scale,
        15.0 * scale,
        dim,
    );

    // Оружие и пассивки: две строки чипов.
    let mut wx = 22.0;
    let weapons_y = screen.y - 92.0 * scale;
    for weapon in &game.weapons {
        let text = format!("{} {}", weapon.display_name(), weapon.level);
        let size = mq::measure_text(&text, None, (15.0 * scale) as u16, 1.0);
        let chip_width = size.width + 18.0 * scale;
        if wx + chip_width > screen.x - 20.0 * scale {
            break;
        }
        let border = if weapon.evolved {
            mq::Color::new(0.98, 0.85, 0.30, 1.0)
        } else {
            color_alpha(weapon.kind.color(), 0.8)
        };
        mq::draw_rectangle(
            wx,
            weapons_y,
            chip_width,
            24.0 * scale,
            mq::Color::new(0.08, 0.10, 0.14, 0.9),
        );
        mq::draw_rectangle_lines(wx, weapons_y, chip_width, 24.0 * scale, 1.5 * scale, border);
        mq::draw_text(
            &text,
            wx + 9.0 * scale,
            weapons_y + 17.0 * scale,
            15.0 * scale,
            mq::WHITE,
        );
        wx += chip_width + 7.0 * scale;
    }

    let mut px = 22.0;
    let passives_y = screen.y - 64.0 * scale;
    for passive in game.passives.iter() {
        let text = format!("{} {}", passive.kind.name(), passive.level);
        let size = mq::measure_text(&text, None, (14.0 * scale) as u16, 1.0);
        let chip_width = size.width + 14.0 * scale;
        if px + chip_width > screen.x - 20.0 * scale {
            break;
        }
        mq::draw_rectangle(
            px,
            passives_y,
            chip_width,
            22.0 * scale,
            mq::Color::new(0.07, 0.09, 0.12, 0.9),
        );
        mq::draw_rectangle_lines(
            px,
            passives_y,
            chip_width,
            22.0 * scale,
            1.0 * scale,
            mq::Color::new(0.35, 0.40, 0.50, 0.9),
        );
        mq::draw_text(
            &text,
            px + 7.0 * scale,
            passives_y + 16.0 * scale,
            14.0 * scale,
            mq::Color::new(0.70, 0.78, 0.88, 1.0),
        );
        px += chip_width + 7.0 * scale;
    }

    let synergies = game.active_synergies();
    if !synergies.is_empty() {
        let names = synergies
            .iter()
            .take(3)
            .map(|item| item.name())
            .collect::<Vec<_>>()
            .join(" / ");
        let extra = synergies.len().saturating_sub(3);
        let label = if extra > 0 {
            format!("СИНЕРГИИ: {} +{}", names, extra)
        } else {
            format!("СИНЕРГИИ: {}", names)
        };
        mq::draw_text(
            &label,
            22.0 * scale,
            screen.y - 112.0 * scale,
            14.0 * scale,
            mq::Color::new(0.98, 0.82, 0.38, 1.0),
        );
    }
    let momentum = &game.momentum;
    if let Some(label) = momentum.label() {
        mq::draw_text(
            format!(
                "{} | серия {} | бонус урона +{:.0}% | {:.0}с",
                label,
                momentum.streak,
                (momentum.damage_multiplier() - 1.0) * 100.0,
                momentum.overdrive
            ),
            22.0 * scale,
            screen.y - 132.0 * scale,
            14.0 * scale,
            mq::Color::new(1.0, 0.58, 0.30, 1.0),
        );
    }

    // Полоса опыта.
    let xp_y = screen.y - 34.0 * scale;
    let xp_width = screen.x - 44.0 * scale;
    mq::draw_rectangle(
        22.0 * scale,
        xp_y,
        xp_width,
        12.0 * scale,
        mq::Color::new(0.08, 0.10, 0.14, 1.0),
    );
    let xp_fill = xp_width * game.xp_fraction();
    draw_vertical_gradient(
        22.0 * scale,
        xp_y,
        xp_fill,
        12.0 * scale,
        mq::Color::new(0.55, 1.0, 0.90, 1.0),
        mq::Color::new(0.18, 0.62, 0.58, 1.0),
    );
    mq::draw_rectangle(
        22.0 * scale,
        xp_y,
        xp_fill,
        3.0 * scale,
        fade(mq::WHITE, 0.20),
    );
    if xp_fill > 0.0 {
        glow(
            Vec2::new(22.0 * scale + xp_fill, xp_y + 6.0 * scale),
            12.0 * scale,
            fade(mq::Color::new(0.55, 1.0, 0.90, 1.0), 0.28),
            3,
        );
    }
    for tick in 1..8 {
        let tx = 22.0 * scale + xp_width * tick as f32 / 8.0;
        mq::draw_line(
            tx,
            xp_y,
            tx,
            xp_y + 12.0 * scale,
            1.0 * scale,
            mq::Color::new(0.0, 0.0, 0.0, 0.30),
        );
    }
    mq::draw_text(
        format!("ОПЫТ {:.0}/{:.0}", game.xp, game.xp_next),
        22.0 * scale,
        xp_y - 7.0 * scale,
        15.0 * scale,
        dim,
    );

    let hint = "WASD - движение | мышь/ЛКМ - прицел | Space - рывок | Esc - пауза";
    let hint_size = mq::measure_text(hint, None, (15.0 * scale) as u16, 1.0);
    mq::draw_text(
        hint,
        screen.x - hint_size.width - 22.0 * scale,
        screen.y - 46.0 * scale,
        15.0 * scale,
        mq::Color::new(0.42, 0.48, 0.58, 1.0),
    );
}

fn draw_crosshair() {
    let (x, y) = mq::mouse_position();
    let color = mq::Color::new(0.85, 0.90, 0.95, 0.65);
    mq::draw_line(x - 8.0, y, x + 8.0, y, 1.5, color);
    mq::draw_line(x, y - 8.0, x, y + 8.0, 1.5, color);
    mq::draw_circle_lines(x, y, 12.0, 1.5, color);
}

fn draw_intermission_shop(game: &Game, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let shop_rects = intermission_shop_card_rects(
        screen,
        game.shop
            .as_ref()
            .map(|shop| shop.offers.len())
            .unwrap_or(0),
    );
    let mouse = mq::mouse_position();
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.03, 0.06, 0.88),
    );
    text_center(
        "АРСЕНАЛ МЕЖДУ ВОЛНАМИ",
        screen.y * 0.18,
        42.0 * scale,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!(
            "волна {} завершена | золото: {}",
            game.wave, game.earned_gold
        ),
        screen.y * 0.18 + 34.0 * scale,
        20.0 * scale,
        color(COLOR_COIN),
        screen,
    );
    if let Some(shop) = &game.shop {
        let card_width = 220.0 * scale;
        let card_height = 190.0 * scale;
        let gap = 16.0 * scale;
        let total = card_width * shop.offers.len() as f32
            + gap * shop.offers.len().saturating_sub(1) as f32;
        let start_x = (screen.x - total) / 2.0;
        let y = screen.y * 0.36;
        let (mx, my) = mq::mouse_position();
        for (index, offer) in shop.offers.iter().enumerate() {
            let x = start_x + index as f32 * (card_width + gap);
            let affordable = game.earned_gold >= offer.price as u64;
            let hovered =
                affordable && mx >= x && mx <= x + card_width && my >= y && my <= y + card_height;
            let cy = if hovered { y - 4.0 } else { y };
            let accent = if affordable {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.55, 0.35, 0.38, 1.0)
            };
            if hovered {
                mq::draw_rectangle(
                    x - 3.0 * scale,
                    cy - 3.0 * scale,
                    card_width + 6.0 * scale,
                    card_height + 6.0 * scale,
                    fade(accent, 0.16),
                );
            }
            draw_vertical_gradient(
                x,
                cy,
                card_width,
                card_height,
                mq::Color::new(0.10, 0.13, 0.20, 0.98),
                mq::Color::new(0.06, 0.08, 0.12, 0.98),
            );
            mq::draw_rectangle(x, cy, card_width, 5.0 * scale, accent);
            mq::draw_rectangle_lines(
                x,
                cy,
                card_width,
                card_height,
                if hovered { 2.5 * scale } else { 1.8 * scale },
                accent,
            );
            mq::draw_rectangle(
                x + 12.0 * scale,
                cy + 14.0 * scale,
                24.0 * scale,
                22.0 * scale,
                fade(accent, 0.20),
            );
            mq::draw_text(
                (index + 1).to_string(),
                x + 19.0 * scale,
                cy + 31.0 * scale,
                20.0 * scale,
                accent,
            );
            draw_text_clipped(
                offer.item.name(),
                x + 44.0 * scale,
                cy + 31.0 * scale,
                17.0 * scale,
                mq::WHITE,
                card_width - 54.0,
            );
            let mut description_lines = [String::new(), String::new()];
            for word in offer.item.description().split_whitespace() {
                let candidate = if description_lines[0].is_empty() {
                    word.to_string()
                } else {
                    format!("{} {}", description_lines[0], word)
                };
                if mq::measure_text(&candidate, None, (13.0 * scale) as u16, 1.0).width
                    <= card_width - 28.0 * scale
                {
                    description_lines[0] = candidate;
                } else {
                    if !description_lines[1].is_empty() {
                        description_lines[1].push(' ');
                    }
                    description_lines[1].push_str(word);
                }
            }
            mq::draw_text(
                &description_lines[0],
                x + 14.0 * scale,
                y + 76.0 * scale,
                13.0 * scale,
                mq::Color::new(0.72, 0.78, 0.88, 1.0),
            );
            mq::draw_text(
                &description_lines[1],
                x + 14.0 * scale,
                y + 94.0 * scale,
                13.0 * scale,
                mq::Color::new(0.72, 0.78, 0.88, 1.0),
            );
            mq::draw_text(
                format!("{} золота", offer.price),
                x + 14.0 * scale,
                y + 142.0 * scale,
                19.0 * scale,
                color(COLOR_COIN),
            );
            mq::draw_text(
                "нажмите для покупки",
                x + 14.0 * scale,
                y + 174.0 * scale,
                13.0 * scale,
                accent,
            );
        }
        if let Some((_, offer)) = shop
            .offers
            .iter()
            .enumerate()
            .find(|(idx, _)| shop_rects.get(*idx).is_some_and(|r| r.contains(mouse)))
        {
            text_center(
                &format!(
                    "ПОДСКАЗКА: {} — {}",
                    offer.item.name(),
                    offer.item.description()
                ),
                y + card_height + 26.0,
                14.5 * scale,
                mq::Color::new(0.88, 0.92, 0.98, 1.0),
                screen,
            );
        }
        text_center(
            &format!(
                "R - обновить товары ({} золота) | S - начать следующую волну",
                shop.reroll_cost(game.stats.reroll_discount)
            ),
            y + card_height + 52.0 * scale,
            18.0 * scale,
            mq::Color::new(0.72, 0.78, 0.88, 1.0),
            screen,
        );
    }
}

fn draw_level_up(game: &Game, choices: &[Choice], screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let level_rects = level_up_card_rects(screen, choices.len());
    let mouse = mq::mouse_position();
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.82),
    );
    text_center(
        "НОВЫЙ УРОВЕНЬ",
        screen.y * 0.24,
        52.0 * scale,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!(
            "уровень {} | рероллы {} | R - реролл | S - пропуск (+15 золота)",
            game.level, game.rerolls
        ),
        screen.y * 0.24 + 30.0 * scale,
        18.0 * scale,
        mq::Color::new(0.60, 0.68, 0.78, 1.0),
        screen,
    );

    let card_width = 280.0 * scale;
    let card_height = 170.0 * scale;
    let gap = 24.0 * scale;
    let total = card_width * 3.0 + gap * 2.0;
    let start_x = (screen.x - total) / 2.0;
    let card_y = screen.y * 0.36;

    let (mx, my) = mq::mouse_position();
    for (index, choice) in choices.iter().enumerate() {
        let x = start_x + index as f32 * (card_width + gap);
        let (accent, badge) = match choice {
            Choice::Evolve(_) | Choice::EvolveAlt(_) => {
                (mq::Color::new(0.98, 0.85, 0.30, 1.0), "ЭВОЛЮЦИЯ")
            }
            Choice::Weapon(kind) => (color(kind.color()), "ОРУЖИЕ"),
            Choice::Passive(_) => (mq::Color::new(0.30, 0.85, 0.80, 1.0), "ПАССИВ"),
            Choice::Gold(_) => (color(COLOR_COIN), "ЗОЛОТО"),
            Choice::Relic(kind) => (color(kind.color()), "РЕЛИКВИЯ"),
            Choice::Gear(_, tier) => (
                match ItemRarity::from_tier(*tier) {
                    ItemRarity::Common => mq::Color::new(0.30, 0.92, 0.72, 1.0),
                    ItemRarity::Rare => mq::Color::new(0.25, 0.62, 1.0, 1.0),
                    ItemRarity::Epic => mq::Color::new(0.72, 0.38, 1.0, 1.0),
                    ItemRarity::Legendary => mq::Color::new(1.0, 0.72, 0.18, 1.0),
                },
                "СНАРЯЖЕНИЕ",
            ),
        };
        let hovered = mx >= x && mx <= x + card_width && my >= card_y && my <= card_y + card_height;
        let cy = if hovered { card_y - 5.0 } else { card_y };
        if hovered {
            mq::draw_rectangle(
                x - 3.0 * scale,
                cy - 3.0 * scale,
                card_width + 6.0 * scale,
                card_height + 6.0 * scale,
                fade(accent, 0.18),
            );
        }
        draw_vertical_gradient(
            x,
            cy,
            card_width,
            card_height,
            mq::Color::new(0.11, 0.14, 0.21, 0.98),
            mq::Color::new(0.06, 0.08, 0.13, 0.98),
        );
        mq::draw_rectangle(x, cy, card_width, 6.0 * scale, accent);
        mq::draw_rectangle_lines(
            x,
            cy,
            card_width,
            card_height,
            if hovered { 3.0 * scale } else { 2.0 * scale },
            accent,
        );
        mq::draw_rectangle(
            x + 14.0 * scale,
            cy + 18.0 * scale,
            28.0 * scale,
            26.0 * scale,
            fade(accent, 0.20),
        );
        mq::draw_text(
            (index + 1).to_string(),
            x + 22.0 * scale,
            cy + 37.0 * scale,
            22.0 * scale,
            accent,
        );
        let badge_w = mq::measure_text(badge, None, (11.0 * scale) as u16, 1.0).width;
        mq::draw_text(
            badge,
            x + card_width - badge_w - 14.0 * scale,
            cy + 28.0 * scale,
            11.0 * scale,
            fade(accent, 0.90),
        );
        draw_text_clipped(
            &choice.title(),
            x + 50.0 * scale,
            cy + 38.0 * scale,
            19.0 * scale,
            mq::WHITE,
            card_width - 64.0,
        );
        draw_text_clipped(
            &choice.description(),
            x + 16.0 * scale,
            cy + 86.0 * scale,
            15.5 * scale,
            mq::Color::new(0.76, 0.82, 0.90, 1.0),
            card_width - 32.0,
        );
        mq::draw_text(
            if hovered {
                "клик или клавиша выбора"
            } else {
                "нажмите, чтобы взять"
            },
            x + 16.0,
            cy + card_height - 16.0 * scale,
            13.5 * scale,
            if hovered {
                accent
            } else {
                mq::Color::new(0.45, 0.52, 0.62, 1.0)
            },
        );
    }
    if let Some((_, choice)) = choices
        .iter()
        .enumerate()
        .find(|(idx, _)| level_rects.get(*idx).is_some_and(|r| r.contains(mouse)))
    {
        text_center(
            &format!("ПОДСКАЗКА: {} — {}", choice.title(), choice.description()),
            screen.y * 0.82,
            15.0 * scale,
            mq::Color::new(0.88, 0.93, 0.98, 1.0),
            screen,
        );
    }
}

fn draw_end_screen(game: &Game, victory: bool, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let tint = if victory {
        mq::Color::new(0.03, 0.10, 0.06, 0.82)
    } else {
        mq::Color::new(0.10, 0.02, 0.03, 0.82)
    };
    mq::draw_rectangle(0.0, 0.0, screen.x, screen.y, tint);
    let title = if victory {
        "ПОБЕДА"
    } else {
        "ИГРА ОКОНЧЕНА"
    };
    text_center(title, screen.y * 0.38, 56.0 * scale, mq::WHITE, screen);
    let progress = if game.endless {
        format!("волна {} (бесконечно)", game.wave)
    } else {
        format!("волна {} / {}", game.wave, WAVES_TO_WIN)
    };
    text_center(
        &format!(
            "{} | убийств {} | {:.0} с | уровень {}",
            progress, game.kills, game.elapsed, game.level
        ),
        screen.y * 0.38 + 50.0 * scale,
        23.0 * scale,
        mq::Color::new(0.85, 0.88, 0.95, 1.0),
        screen,
    );
    text_center(
        &format!("золота заработано: {}", game.gold_earned()),
        screen.y * 0.38 + 88.0 * scale,
        25.0 * scale,
        color(COLOR_COIN),
        screen,
    );
    text_center(
        &format!(
            "урон нанесён: {:.0} | получено: {:.0} | собрано золота: {}",
            game.damage_dealt, game.damage_taken, game.gold_collected
        ),
        screen.y * 0.38 + 116.0 * scale,
        16.0 * scale,
        mq::Color::new(0.66, 0.72, 0.82, 1.0),
        screen,
    );
    let dps = if game.elapsed > 0.1 {
        game.damage_dealt / game.elapsed as f64
    } else {
        0.0
    };
    text_center(
        &format!(
            "DPS: {:.0} | потрачено в магазинах: {}",
            dps, game.gold_spent
        ),
        screen.y * 0.38 + 136.0 * scale,
        16.0 * scale,
        mq::Color::new(0.72, 0.80, 0.66, 1.0),
        screen,
    );
    let mut top_weapons: Vec<(WeaponKind, f64)> = WeaponKind::ALL
        .into_iter()
        .map(|kind| (kind, game.weapon_damage[kind.index()]))
        .filter(|(_, dmg)| *dmg > 0.5)
        .collect();
    top_weapons.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !top_weapons.is_empty() && game.damage_dealt > 0.5 {
        let weapon_sum: f64 = game.weapon_damage.iter().sum();
        let other_dmg = (game.damage_dealt - weapon_sum).max(0.0);
        let summary = top_weapons
            .iter()
            .take(3)
            .map(|(kind, dmg)| {
                let pct = (dmg / game.damage_dealt * 100.0).min(100.0);
                format!("{}: {:.0} ({:.0}%)", kind.name(), dmg, pct)
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let summary = if other_dmg > 1.0 {
            let other_pct = (other_dmg / game.damage_dealt * 100.0).min(100.0);
            format!("{summary} | Эффекты: {:.0}%", other_pct)
        } else {
            summary
        };
        text_center(
            &format!("ТОП ОРУЖИЯ: {}", summary),
            screen.y * 0.38 + 158.0 * scale,
            14.5 * scale,
            mq::Color::new(0.84, 0.88, 0.96, 1.0),
            screen,
        );
        let bar_w = 340.0 * scale;
        let bar_x = (screen.x - bar_w) / 2.0;
        let mut cursor_x = bar_x;
        let bar_y = screen.y * 0.38 + 174.0 * scale;
        mq::draw_rectangle(
            bar_x,
            bar_y,
            bar_w,
            8.0 * scale,
            mq::Color::new(0.10, 0.13, 0.19, 1.0),
        );
        for (kind, dmg) in top_weapons.iter().take(3) {
            let seg_w = ((dmg / game.damage_dealt) as f32).clamp(0.0, 1.0) * bar_w;
            mq::draw_rectangle(cursor_x, bar_y, seg_w, 8.0 * scale, color(kind.color()));
            cursor_x += seg_w;
        }
        if other_dmg > 1.0 {
            let rem_w = ((bar_x + bar_w) - cursor_x).max(0.0);
            mq::draw_rectangle(
                cursor_x,
                bar_y,
                rem_w,
                8.0 * scale,
                mq::Color::new(0.45, 0.52, 0.65, 1.0),
            );
        }
    }
    text_center(
        &format!(
            "Реликвии: {} | Снаряжение: {} | Проклятие: {}/5 | Боссы: {}",
            game.relics.len(),
            game.gear.len(),
            game.curse_stacks,
            game.boss_kills
        ),
        screen.y * 0.38 + 198.0 * scale,
        14.0 * scale,
        mq::Color::new(0.78, 0.86, 0.92, 1.0),
        screen,
    );
    let (menu, profile, again) = end_action_rects(screen);
    let accent = mq::Color::new(0.35, 0.92, 0.82, 1.0);
    draw_action_button(menu, "В МЕНЮ", accent, false);
    draw_action_button(profile, "В ПРОФИЛЬ", accent, false);
    draw_action_button(
        again,
        "ЕЩЁ РАЗ",
        mq::Color::new(1.0, 0.78, 0.35, 1.0),
        false,
    );
    let hint = if victory {
        "R — в меню | P — в профиль | ENTER — ещё раз | C — бесконечный режим"
    } else {
        "R — в меню | P — в профиль | ENTER — ещё раз"
    };
    text_center(
        hint,
        screen.y * 0.38 + 282.0 * scale,
        14.0 * scale,
        mq::Color::new(0.66, 0.72, 0.80, 1.0),
        screen,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_inside(rect: UiRect, screen: mq::Vec2) {
        assert!(rect.x >= 0.0 && rect.y >= 0.0);
        assert!(rect.w > 0.0 && rect.h > 0.0);
        assert!(rect.x + rect.w <= screen.x + 0.1);
        assert!(rect.y + rect.h <= screen.y + 0.1);
    }

    fn assert_disjoint(rects: &[UiRect]) {
        for left in 0..rects.len() {
            for right in left + 1..rects.len() {
                let a = rects[left];
                let b = rects[right];
                let overlap_x = a.x < b.x + b.w && b.x < a.x + a.w;
                let overlap_y = a.y < b.y + b.h && b.y < a.y + a.h;
                assert!(
                    !(overlap_x && overlap_y),
                    "rectangles overlap: {a:?} and {b:?}"
                );
            }
        }
    }

    #[test]
    fn responsive_ui_scale_is_monotonic_and_bounded() {
        let screens = [
            mq::vec2(1280.0, 720.0),
            mq::vec2(1536.0, 960.0),
            mq::vec2(1920.0, 1080.0),
            mq::vec2(2560.0, 1440.0),
            mq::vec2(3840.0, 2160.0),
        ];
        let scales: Vec<_> = screens.iter().copied().map(ui_scale).collect();
        assert!(scales.windows(2).all(|pair| pair[0] <= pair[1]));
        assert!(scales.iter().all(|scale| (0.65..=2.0).contains(scale)));
    }

    #[test]
    fn title_hero_cards_and_actions_fit_desktop_resolutions() {
        for screen in [
            mq::vec2(1920.0, 1080.0),
            mq::vec2(2560.0, 1440.0),
            mq::vec2(3840.0, 2160.0),
        ] {
            let cards = hero_card_rects(screen);
            let actions = title_action_rects(screen);
            for rect in cards {
                assert_inside(rect, screen);
            }
            for rect in actions {
                assert_inside(rect, screen);
            }
            assert_disjoint(&cards);
            assert_disjoint(&actions);
            let last_card_bottom = cards.iter().map(|rect| rect.y + rect.h).fold(0.0, f32::max);
            let scale = ui_scale(screen);
            let difficulty_block_bottom =
                screen.y * 0.17 + 2.0 * hero_card_size(screen).1 + 128.0 * scale;
            assert!(actions[0].y >= last_card_bottom);
            assert!(actions[0].y >= difficulty_block_bottom + 12.0 * scale);
        }
    }

    #[test]
    fn loadout_hero_slots_and_gear_grid_are_bounded_and_non_overlapping() {
        for screen in [
            mq::vec2(1920.0, 1080.0),
            mq::vec2(2560.0, 1440.0),
            mq::vec2(3840.0, 2160.0),
        ] {
            let heroes = loadout_hero_rects(screen);
            let slots = loadout_slot_rects(screen);
            let gears = loadout_gear_rects(screen);
            for rect in heroes.into_iter().chain(slots).chain(gears) {
                assert_inside(rect, screen);
            }
            assert_disjoint(&heroes);
            assert_disjoint(&slots);
            assert_disjoint(&gears);
            assert_inside(loadout_start_rect(screen), screen);
        }
    }

    #[test]
    fn loadout_gear_grid_has_exactly_twenty_catalog_cells() {
        let grid = loadout_gear_rects(mq::vec2(1920.0, 1080.0));
        assert_eq!(grid.len(), 20);
        assert_disjoint(&grid);
    }

    #[test]
    fn every_title_action_is_below_the_hero_catalog() {
        for screen in [mq::vec2(1920.0, 1080.0), mq::vec2(3840.0, 2160.0)] {
            let cards = hero_card_rects(screen);
            let controls = title_action_rects(screen);
            let bottom = cards.iter().map(|rect| rect.y + rect.h).fold(0.0, f32::max);
            assert!(controls.iter().all(|rect| rect.y >= bottom));
        }
    }

    #[test]
    fn merge_edges_accumulates_single_frame_presses() {
        let first = InputState {
            ability: true,
            ..InputState::default()
        };
        let pending = merge_edges(InputState::default(), &first);
        assert!(pending.ability);

        let second = InputState {
            toggle_pause: true,
            ..InputState::default()
        };
        let pending = merge_edges(pending, &second);
        assert!(pending.ability && pending.toggle_pause);

        let third = InputState {
            ability: true,
            ..InputState::default()
        };
        let pending = merge_edges(pending, &third);
        assert!(pending.ability && pending.toggle_pause);
    }

    #[test]
    fn merge_edges_keeps_upgrade_choice() {
        let input = InputState {
            choose_upgrade: Some(2),
            ..InputState::default()
        };
        let pending = merge_edges(InputState::default(), &input);
        assert_eq!(pending.choose_upgrade, Some(2));
        let pending = merge_edges(pending, &InputState::default());
        assert_eq!(pending.choose_upgrade, Some(2));
    }
}
