//! Рендер, меню и платформенная обвязка — единственный файл, знающий macroquad.
//!
//! Экраны: главное меню входа, профиль игрока, выбор героя, мастерская,
//! забег, итоги. Симуляция шагается фиксированным шагом 60 Гц и рисуется каждый кадр.

use arena::biomes;
use arena::bot::Bot;
use arena::characters::CharacterKind;
use arena::codex::{self, CodexEntryView, CodexTab};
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
use arena::ui::{BackStack, ButtonState, FocusRing, MotionPreference, UiMetrics};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude as mq;
use macroquad::text::{load_ttf_font_from_bytes, set_default_font};
use std::io::Write;

const STEP: f32 = 1.0 / 60.0;
static CAMERA_SHAKE_ENABLED: AtomicBool = AtomicBool::new(true);
static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
static LEVEL_UP_FOCUS: AtomicUsize = AtomicUsize::new(0);
static SHOP_FOCUS: AtomicUsize = AtomicUsize::new(0);

#[cfg(windows)]
fn primary_screen_size() -> Option<(i32, i32)> {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;
    let width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let height = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    (width > 0 && height > 0).then_some((width, height))
}

#[cfg(not(windows))]
fn primary_screen_size() -> Option<(i32, i32)> {
    None
}

/// Window size that fits the monitor: keeps 16:9, uses ~92% of the screen,
/// never smaller than 960x540 and never larger than the screen.
fn auto_window_size(screen: (i32, i32)) -> (i32, i32) {
    let avail_w = (screen.0 as f32 * 0.92).max(960.0);
    let avail_h = (screen.1 as f32 * 0.92).max(540.0);
    let scale = (avail_w / 1920.0).min(avail_h / 1080.0).clamp(0.5, 1.0);
    let width = (1920.0 * scale).round() as i32;
    let height = (1080.0 * scale).round() as i32;
    (width.min(screen.0).max(640), height.min(screen.1).max(480))
}

fn window_conf() -> mq::Conf {
    let fullscreen = std::env::var("ARENA_FULLSCREEN")
        .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE"))
        .unwrap_or(false);
    let capture_mode = std::env::var("ARENA_CAPTURE_PATH").is_ok();
    let auto = auto_window_size(primary_screen_size().unwrap_or((1920, 1080)));
    let window_width = std::env::var("ARENA_WINDOW_WIDTH")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(auto.0)
        .clamp(640, 7680);
    let window_height = std::env::var("ARENA_WINDOW_HEIGHT")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(auto.1)
        .clamp(480, 4320);
    mq::Conf {
        window_title: "Arena Survivor 9.1.0: Dominion".to_owned(),
        // Обычный режим — 1920x1080; capture/perf могут запросить 2560/3840.
        window_width,
        window_height,
        fullscreen,
        // Для точного framebuffer-захвата нужен физический размер, без DPI-масштаба.
        // Размер окна задаётся в физических пикселях и уже подогнан под монитор.
        // UI масштабируется через UiMetrics, поэтому DPI-скейлинг окна не нужен.
        high_dpi: false,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsOrigin {
    Main,
    Title,
    Pause,
}

#[derive(Debug, Clone, Copy)]
struct SettingsDraft {
    music_enabled: bool,
    muted: bool,
    quality: u8,
    fullscreen: bool,
    resolution_index: u8,
    camera_shake: bool,
    reduced_motion: bool,
}
impl SettingsDraft {
    fn from_meta(meta: &MetaProgress, fullscreen: bool) -> Self {
        Self {
            music_enabled: meta.music_enabled,
            muted: meta.muted,
            quality: meta.visual_quality.min(3),
            fullscreen,
            resolution_index: meta.resolution_index.min(2),
            camera_shake: meta.camera_shake,
            reduced_motion: meta.reduced_motion,
        }
    }
}

#[derive(Clone)]
enum Screen {
    Splash {
        elapsed: f32,
        has_save: bool,
    },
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
        selected: usize,
    },
    ConfirmPurchase {
        upgrade: MetaUpgrade,
        selected: usize,
    },
    Profile {
        origin: MenuOrigin,
    },
    Loadout {
        selected: usize,
        slot: usize,
        page: usize,
        gear_cursor: usize,
        filter: usize,
        difficulty: Difficulty,
        origin: MenuOrigin,
    },
    Settings {
        selected: usize,
        draft: SettingsDraft,
        origin: SettingsOrigin,
    },
    ConfirmExit {
        selected: usize,
    },
    ConfirmLeaveRun {
        selected: usize,
        target: LeaveTarget,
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

    let mut screen = Screen::Splash {
        elapsed: 0.0,
        has_save: save_path.as_ref().is_some_and(|p| p.exists()),
    };
    let mut navigation: BackStack<Screen> = BackStack::default();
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
    let mut fullscreen = meta.fullscreen;
    CAMERA_SHAKE_ENABLED.store(meta.camera_shake, Ordering::Relaxed);
    REDUCED_MOTION.store(meta.reduced_motion, Ordering::Relaxed);
    if fullscreen {
        mq::set_fullscreen(true);
    }
    // Окно само подстраивается под монитор в window_conf; фиксированные
    // 1440p/4K больше не навязываются при старте. Разрешение из Settings
    // применяется только при явном изменении пользователем.
    let mut profiler_on = false;
    let mut profile_tab: usize = 0;
    let mut tutorial = TutorialState::new(meta.tutorial_seen);
    let mut codex_tab = CodexTab::ALL[0];
    let mut codex_selected: usize = 0;
    let mut codex_scroll: usize = 0;
    let mut achievement_filter: usize = 0;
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
    let mut music_on = meta.music_enabled;
    let mut frozen_demo = false;
    let mut codex_entries: [Vec<CodexEntryView>; 4] =
        CodexTab::ALL.map(|tab| codex::entries_for_tab(tab, &meta));
    bank.start_music(muted, music_on);

    // Демо-режим для скриншотов и QA: сразу открывает нужный экран.
    if let Some(demo) = demo_mode.clone() {
        navigation.clear();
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
                    filter: 0,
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
                    selected: 0,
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
            meta.fullscreen = fullscreen;
            mq::set_fullscreen(fullscreen);
            save_meta(&meta, save_path.as_deref());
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
            meta.music_enabled = music_on;
            save_meta(&meta, save_path.as_deref());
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
        let mut back_navigation = false;
        let mut confirm_leave_requested: Option<LeaveTarget> = None;
        if run.is_none()
            || matches!(
                screen,
                Screen::Settings { .. } | Screen::ConfirmLeaveRun { .. }
            )
        {
            match &mut screen {
                Screen::Splash { elapsed, .. } => {
                    *elapsed += frame_dt as f32;
                    if *elapsed >= 1.05 {
                        next_screen = Some(Screen::MainMenu { selected: 0 });
                        back_navigation = true;
                    }
                }
                Screen::MainMenu { selected } => {
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen = Some(Screen::ConfirmExit { selected: 1 });
                    }
                    if mq::is_key_pressed(mq::KeyCode::Up) || mq::is_key_pressed(mq::KeyCode::W) {
                        *selected =
                            menu::step_selection(*selected, -1, menu::MAIN_MENU_OPTIONS.len());
                    }
                    if mq::is_key_pressed(mq::KeyCode::Down) || mq::is_key_pressed(mq::KeyCode::S) {
                        *selected =
                            menu::step_selection(*selected, 1, menu::MAIN_MENU_OPTIONS.len());
                    }
                    if let Some(digit) = pressed_digit() {
                        if digit < menu::MAIN_MENU_OPTIONS.len() {
                            *selected = digit;
                        }
                    }
                    let mut activate = pressed_enter() || mq::is_key_pressed(mq::KeyCode::Space);
                    if let Some(pointer) = pointer_click() {
                        for (index, rect) in main_menu_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                *selected = index;
                                activate = true;
                                break;
                            }
                        }
                    }
                    if activate && next_screen.is_none() {
                        match *selected {
                            0 => {
                                next_screen = Some(Screen::Title {
                                    selected: 0,
                                    difficulty: saved_difficulty,
                                })
                            }
                            1 => {
                                if let Some(saved) = checkpoint.take() {
                                    run = Some(saved.restore(&meta));
                                    run_banked = false;
                                    checkpoint_saved_wave = None;
                                    clock = FixedTimestep::new(STEP as f64, 5);
                                    navigation.clear();
                                } else {
                                    toasts.push((
                                        "Нет сохранённой контрольной точки".to_string(),
                                        1.8,
                                    ));
                                }
                            }
                            2 => {
                                run = Some(Game::new_daily(current_utc_day_key(), &meta));
                                run_banked = false;
                                checkpoint = None;
                                checkpoint_saved_wave = None;
                                navigation.clear();
                                if let Some(path) = run_save_path.as_ref() {
                                    RunCheckpoint::clear(path);
                                }
                            }
                            3 => {
                                profile_tab = 0;
                                next_screen = Some(Screen::Profile {
                                    origin: MenuOrigin::Main,
                                });
                            }
                            4 => {
                                next_screen = Some(Screen::MetaShop {
                                    message: String::new(),
                                    origin: MenuOrigin::Main,
                                    selected: 0,
                                })
                            }
                            5 => {
                                next_screen = Some(Screen::Settings {
                                    selected: 0,
                                    draft: SettingsDraft::from_meta(&meta, fullscreen),
                                    origin: SettingsOrigin::Main,
                                })
                            }
                            _ => next_screen = Some(Screen::ConfirmExit { selected: 1 }),
                        }
                    }
                }
                Screen::Title {
                    selected,
                    difficulty,
                } => {
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen =
                            Some(navigation.pop().unwrap_or(Screen::MainMenu { selected: 0 }));
                        back_navigation = true;
                    } else {
                        if mq::is_key_pressed(mq::KeyCode::Left) {
                            *selected =
                                menu::step_selection(*selected, -1, CharacterKind::ALL.len());
                        }
                        if mq::is_key_pressed(mq::KeyCode::Right) {
                            *selected =
                                menu::step_selection(*selected, 1, CharacterKind::ALL.len());
                        }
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
                        let mut clicked_action = None;
                        if let Some(pointer) = pointer_click() {
                            if let Some(index) = hero_card_rects(screen_size)
                                .iter()
                                .position(|rect| rect.contains(pointer))
                            {
                                if CharacterKind::ALL[index].is_unlocked(&meta) {
                                    *selected = index;
                                }
                            }
                            for (index, rect) in
                                title_difficulty_rects(screen_size).iter().enumerate()
                            {
                                if rect.contains(pointer) {
                                    *difficulty = Difficulty::from_index(index);
                                }
                            }
                            if title_mutator_rect(screen_size).contains(pointer) {
                                saved_mutator = RunMutator::from_index(
                                    (saved_mutator.index() + 1) % RunMutator::ALL.len(),
                                );
                            }
                            for (index, rect) in title_action_rects(screen_size).iter().enumerate()
                            {
                                if rect.contains(pointer) {
                                    clicked_action = Some(index);
                                    break;
                                }
                            }
                        }
                        if mq::is_key_pressed(mq::KeyCode::D) {
                            run = Some(Game::new_daily(current_utc_day_key(), &meta));
                            run_banked = false;
                            checkpoint = None;
                            checkpoint_saved_wave = None;
                            navigation.clear();
                            if let Some(path) = run_save_path.as_ref() {
                                RunCheckpoint::clear(path);
                            }
                        } else if mq::is_key_pressed(mq::KeyCode::C) {
                            if let Some(saved) = checkpoint.take() {
                                run = Some(saved.restore(&meta));
                                run_banked = false;
                                checkpoint_saved_wave = None;
                                navigation.clear();
                            }
                        } else if mq::is_key_pressed(mq::KeyCode::P) {
                            profile_tab = 0;
                            next_screen = Some(Screen::Profile {
                                origin: MenuOrigin::Title,
                            });
                        } else if mq::is_key_pressed(mq::KeyCode::Tab) {
                            next_screen = Some(Screen::MetaShop {
                                message: String::new(),
                                origin: MenuOrigin::Title,
                                selected: 0,
                            });
                        } else if mq::is_key_pressed(mq::KeyCode::O) {
                            next_screen = Some(Screen::Settings {
                                selected: 0,
                                draft: SettingsDraft::from_meta(&meta, fullscreen),
                                origin: SettingsOrigin::Title,
                            });
                        }
                        match clicked_action {
                            Some(0) if run.is_none() => {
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
                                    navigation.clear();
                                    if let Some(path) = run_save_path.as_ref() {
                                        RunCheckpoint::clear(path);
                                    }
                                } else {
                                    toasts.push(("Этот герой ещё не открыт".to_string(), 2.0));
                                }
                            }
                            Some(1) => {
                                next_screen = Some(Screen::Loadout {
                                    selected: *selected,
                                    slot: 0,
                                    page: 0,
                                    gear_cursor: 0,
                                    filter: 0,
                                    difficulty: *difficulty,
                                    origin: MenuOrigin::Title,
                                })
                            }
                            Some(2) => {
                                next_screen = Some(
                                    navigation.pop().unwrap_or(Screen::MainMenu { selected: 0 }),
                                );
                                back_navigation = true;
                            }
                            _ => {}
                        }
                        if pressed_enter() && run.is_none() && next_screen.is_none() {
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
                                navigation.clear();
                                if let Some(path) = run_save_path.as_ref() {
                                    RunCheckpoint::clear(path);
                                }
                            } else {
                                toasts.push(("Этот герой ещё не открыт".to_string(), 2.0));
                            }
                        }
                    }
                }
                Screen::Settings {
                    selected,
                    draft,
                    origin,
                } => {
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen = Some(navigation.pop().unwrap_or(match *origin {
                            SettingsOrigin::Main => Screen::MainMenu { selected: 5 },
                            SettingsOrigin::Title => Screen::Title {
                                selected: 0,
                                difficulty: saved_difficulty,
                            },
                            SettingsOrigin::Pause => Screen::MainMenu { selected: 0 },
                        }));
                        back_navigation = true;
                    } else {
                        if mq::is_key_pressed(mq::KeyCode::Up) || mq::is_key_pressed(mq::KeyCode::W)
                        {
                            *selected = (*selected + 8) % 9;
                        }
                        if mq::is_key_pressed(mq::KeyCode::Down)
                            || mq::is_key_pressed(mq::KeyCode::S)
                            || mq::is_key_pressed(mq::KeyCode::Tab)
                        {
                            *selected = (*selected + 1) % 9;
                        }
                        let mut clicked = None;
                        if let Some(pointer) = pointer_click() {
                            for (index, rect) in settings_rects(screen_size).iter().enumerate() {
                                if rect.contains(pointer) {
                                    clicked = Some(index);
                                    break;
                                }
                            }
                        }
                        if let Some(index) = clicked {
                            *selected = index;
                        }
                        let change = mq::is_key_pressed(mq::KeyCode::Left)
                            || mq::is_key_pressed(mq::KeyCode::Right)
                            || pressed_enter()
                            || mq::is_key_pressed(mq::KeyCode::Space)
                            || clicked.is_some_and(|i| i < 7);
                        if change && *selected < 7 {
                            match *selected {
                                0 => draft.music_enabled = !draft.music_enabled,
                                1 => draft.muted = !draft.muted,
                                2 => {
                                    draft.quality = (draft.quality
                                        + if mq::is_key_pressed(mq::KeyCode::Left) {
                                            3
                                        } else {
                                            1
                                        })
                                        % 4
                                }
                                3 => draft.fullscreen = !draft.fullscreen,
                                4 => {
                                    draft.resolution_index = (draft.resolution_index
                                        + if mq::is_key_pressed(mq::KeyCode::Left) {
                                            2
                                        } else {
                                            1
                                        })
                                        % 3
                                }
                                5 => draft.camera_shake = !draft.camera_shake,
                                6 => draft.reduced_motion = !draft.reduced_motion,
                                _ => {}
                            }
                        } else if *selected == 7
                            && (pressed_enter()
                                || mq::is_key_pressed(mq::KeyCode::Space)
                                || clicked == Some(7))
                        {
                            meta.music_enabled = draft.music_enabled;
                            meta.muted = draft.muted;
                            meta.visual_quality = draft.quality.min(3);
                            meta.fullscreen = draft.fullscreen;
                            meta.resolution_index = draft.resolution_index.min(2);
                            meta.camera_shake = draft.camera_shake;
                            meta.reduced_motion = draft.reduced_motion;
                            muted = draft.muted;
                            music_on = draft.music_enabled;
                            visual_quality =
                                arena::visual::Quality::from_index(draft.quality as usize);
                            fullscreen = draft.fullscreen;
                            CAMERA_SHAKE_ENABLED.store(draft.camera_shake, Ordering::Relaxed);
                            REDUCED_MOTION.store(draft.reduced_motion, Ordering::Relaxed);
                            mq::set_fullscreen(fullscreen);
                            if offscreen.is_none() {
                                let sizes = [(1920.0, 1080.0), (2560.0, 1440.0), (3840.0, 2160.0)];
                                let (w, h) = sizes[draft.resolution_index.min(2) as usize];
                                mq::request_new_screen_size(w, h);
                            }
                            bank.restart_music(muted, music_on);
                            save_meta(&meta, save_path.as_deref());
                            next_screen = Some(navigation.pop().unwrap_or(match *origin {
                                SettingsOrigin::Main => Screen::MainMenu { selected: 5 },
                                SettingsOrigin::Title => Screen::Title {
                                    selected: 0,
                                    difficulty: saved_difficulty,
                                },
                                SettingsOrigin::Pause => Screen::MainMenu { selected: 0 },
                            }));
                            back_navigation = true;
                        } else if *selected == 8
                            && (pressed_enter()
                                || mq::is_key_pressed(mq::KeyCode::Space)
                                || clicked == Some(8))
                        {
                            next_screen = Some(navigation.pop().unwrap_or(match *origin {
                                SettingsOrigin::Main => Screen::MainMenu { selected: 5 },
                                SettingsOrigin::Title => Screen::Title {
                                    selected: 0,
                                    difficulty: saved_difficulty,
                                },
                                SettingsOrigin::Pause => Screen::MainMenu { selected: 0 },
                            }));
                            back_navigation = true;
                        }
                    }
                }
                Screen::ConfirmExit { selected } => {
                    if mq::is_key_pressed(mq::KeyCode::Left)
                        || mq::is_key_pressed(mq::KeyCode::Right)
                    {
                        *selected = 1 - *selected;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen =
                            Some(navigation.pop().unwrap_or(Screen::MainMenu { selected: 0 }));
                        back_navigation = true;
                    }
                    let mut activate = pressed_enter() || mq::is_key_pressed(mq::KeyCode::Space);
                    if let Some(pointer) = pointer_click() {
                        for (index, rect) in confirmation_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                *selected = index;
                                activate = true;
                            }
                        }
                    }
                    if activate {
                        if *selected == 0 {
                            save_meta(&meta, save_path.as_deref());
                            break;
                        }
                        next_screen =
                            Some(navigation.pop().unwrap_or(Screen::MainMenu { selected: 0 }));
                        back_navigation = true;
                    }
                }
                Screen::ConfirmLeaveRun { selected, target } => {
                    if mq::is_key_pressed(mq::KeyCode::Left)
                        || mq::is_key_pressed(mq::KeyCode::Right)
                    {
                        *selected = 1 - *selected;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen =
                            Some(navigation.pop().unwrap_or(Screen::MainMenu { selected: 0 }));
                        back_navigation = true;
                    }
                    let mut activate = pressed_enter() || mq::is_key_pressed(mq::KeyCode::Space);
                    if let Some(pointer) = pointer_click() {
                        for (index, rect) in confirmation_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                *selected = index;
                                activate = true;
                            }
                        }
                    }
                    if activate {
                        if *selected == 0 {
                            confirm_leave_requested = Some(*target);
                        } else {
                            next_screen =
                                Some(navigation.pop().unwrap_or(Screen::MainMenu { selected: 0 }));
                            back_navigation = true;
                        }
                    }
                }
                Screen::Loadout {
                    selected,
                    slot,
                    page,
                    gear_cursor,
                    filter,
                    difficulty,
                    origin,
                } => {
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen = Some(navigation.pop().unwrap_or(match *origin {
                            MenuOrigin::Main => Screen::MainMenu { selected: 4 },
                            MenuOrigin::Title => Screen::Title {
                                selected: *selected,
                                difficulty: *difficulty,
                            },
                        }));
                        back_navigation = true;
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
                        if mq::is_key_pressed(mq::KeyCode::V) {
                            *filter = (*filter + 1) % 3;
                            *page = 0;
                            *gear_cursor = 0;
                        }
                        if mq::is_key_pressed(mq::KeyCode::Tab) {
                            let pages =
                                loadout_page_count(&meta, CharacterKind::ALL[*selected], *filter);
                            *page = (*page + 1) % pages;
                            *gear_cursor = 0;
                        }
                        let character = CharacterKind::ALL[*selected];
                        let count = loadout_filtered_count(&meta, character, *filter);
                        let pages = loadout_page_count(&meta, character, *filter);
                        *page = (*page).min(pages - 1);
                        let local_count = count.saturating_sub(*page * 20).min(20);
                        if local_count > 0 {
                            *gear_cursor = (*gear_cursor).min(local_count - 1);
                        } else {
                            *gear_cursor = 0;
                        }
                        if mq::is_key_pressed(mq::KeyCode::Left) && local_count > 0 {
                            *gear_cursor = (*gear_cursor + local_count - 1) % local_count;
                        }
                        if mq::is_key_pressed(mq::KeyCode::Right) && local_count > 0 {
                            *gear_cursor = (*gear_cursor + 1) % local_count;
                        }
                        if mq::is_key_pressed(mq::KeyCode::Up) && local_count > 0 {
                            *gear_cursor =
                                (*gear_cursor + local_count - 4 % local_count) % local_count;
                        }
                        if mq::is_key_pressed(mq::KeyCode::Down) && local_count > 0 {
                            *gear_cursor = (*gear_cursor + 4) % local_count;
                        }
                        if mq::is_key_pressed(mq::KeyCode::Backspace) {
                            match meta.set_loadout_slot(character, *slot, None) {
                                Ok(()) => save_meta(&meta, save_path.as_deref()),
                                Err(error) => toasts.push((error.to_string(), 2.0)),
                            }
                        }
                        if pressed_enter() {
                            if let Some(item) = loadout_filtered_item(
                                &meta,
                                character,
                                *filter,
                                *page,
                                *gear_cursor,
                            ) {
                                match meta.set_loadout_slot(character, *slot, Some(item)) {
                                    Ok(()) => {
                                        save_meta(&meta, save_path.as_deref());
                                        toasts.push((format!("Надето: {}", item.name()), 1.8));
                                    }
                                    Err(error) => toasts.push((error.to_string(), 2.0)),
                                }
                            }
                        }
                        let mouse = mq::mouse_position();
                        let hover = (mouse.0, mouse.1);
                        if let Some(index) = loadout_hero_rects(screen_size)
                            .iter()
                            .position(|rect| rect.contains(hover))
                        {
                            *selected = index;
                        }
                        if let Some(index) = loadout_slot_rects(screen_size)
                            .iter()
                            .position(|rect| rect.contains(hover))
                        {
                            *slot = index;
                        }
                        if let Some(index) = loadout_gear_rects(screen_size)
                            .iter()
                            .position(|rect| rect.contains(hover))
                        {
                            if index < local_count {
                                *gear_cursor = index;
                            }
                        }
                        let mut start_requested = mq::is_key_pressed(mq::KeyCode::F);
                        if let Some(pointer) = pointer_click() {
                            if loadout_start_rect(screen_size).contains(pointer) {
                                start_requested = true;
                            } else if let Some(index) = loadout_filter_rects(screen_size)
                                .iter()
                                .position(|rect| rect.contains(pointer))
                            {
                                *filter = index;
                                *page = 0;
                                *gear_cursor = 0;
                            } else if let Some(index) = loadout_page_rects(screen_size)
                                .iter()
                                .position(|rect| rect.contains(pointer))
                            {
                                let page_count = loadout_page_count(
                                    &meta,
                                    CharacterKind::ALL[*selected],
                                    *filter,
                                );
                                if index < page_count {
                                    *page = index;
                                    *gear_cursor = 0;
                                }
                            } else {
                                for (index, rect) in
                                    loadout_hero_rects(screen_size).iter().enumerate()
                                {
                                    if rect.contains(pointer) {
                                        *selected = index;
                                    }
                                }
                                for (index, rect) in
                                    loadout_slot_rects(screen_size).iter().enumerate()
                                {
                                    if rect.contains(pointer) {
                                        *slot = index;
                                    }
                                }
                                for (index, rect) in
                                    loadout_gear_rects(screen_size).iter().enumerate()
                                {
                                    if rect.contains(pointer) {
                                        if let Some(item) = loadout_filtered_item(
                                            &meta,
                                            CharacterKind::ALL[*selected],
                                            *filter,
                                            *page,
                                            index,
                                        ) {
                                            *gear_cursor = index;
                                            match meta.set_loadout_slot(
                                                CharacterKind::ALL[*selected],
                                                *slot,
                                                Some(item),
                                            ) {
                                                Ok(()) => {
                                                    save_meta(&meta, save_path.as_deref());
                                                    toasts.push((
                                                        format!("Надето: {}", item.name()),
                                                        1.8,
                                                    ));
                                                }
                                                Err(error) => toasts.push((error.to_string(), 2.0)),
                                            }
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

                Screen::MetaShop {
                    message,
                    origin,
                    selected,
                } => {
                    if mq::is_key_pressed(mq::KeyCode::Escape)
                        || mq::is_key_pressed(mq::KeyCode::Tab)
                    {
                        next_screen = Some(navigation.pop().unwrap_or(match *origin {
                            MenuOrigin::Main => Screen::MainMenu { selected: 4 },
                            MenuOrigin::Title => Screen::Title {
                                selected: 0,
                                difficulty: saved_difficulty,
                            },
                        }));
                        back_navigation = true;
                    } else {
                        if mq::is_key_pressed(mq::KeyCode::Up) || mq::is_key_pressed(mq::KeyCode::W)
                        {
                            *selected =
                                (*selected + MetaUpgrade::ALL.len() - 2) % MetaUpgrade::ALL.len();
                        }
                        if mq::is_key_pressed(mq::KeyCode::Down)
                            || mq::is_key_pressed(mq::KeyCode::S)
                        {
                            *selected = (*selected + 2) % MetaUpgrade::ALL.len();
                        }
                        let mut activate =
                            pressed_enter() || mq::is_key_pressed(mq::KeyCode::Space);
                        if let Some(digit) = pressed_digit() {
                            if digit < MetaUpgrade::ALL.len() {
                                *selected = digit;
                                activate = true;
                            }
                        }
                        if let Some(pointer) = pointer_click() {
                            if meta_shop_back_rect(screen_size).contains(pointer) {
                                next_screen = Some(navigation.pop().unwrap_or(match *origin {
                                    MenuOrigin::Main => Screen::MainMenu { selected: 4 },
                                    MenuOrigin::Title => Screen::Title {
                                        selected: 0,
                                        difficulty: saved_difficulty,
                                    },
                                }));
                                back_navigation = true;
                                activate = false;
                            } else {
                                for (index, rect) in
                                    meta_shop_row_rects(screen_size).iter().enumerate()
                                {
                                    if rect.contains(pointer) {
                                        *selected = index;
                                        activate = true;
                                        break;
                                    }
                                }
                            }
                        }
                        if activate && next_screen.is_none() {
                            let upgrade = MetaUpgrade::ALL[*selected];
                            if let Some(cost) = meta.next_cost(upgrade) {
                                if meta.gold >= cost {
                                    next_screen = Some(Screen::ConfirmPurchase {
                                        upgrade,
                                        selected: 1,
                                    });
                                } else {
                                    *message =
                                        format!("Нужно {} золота, сейчас {}", cost, meta.gold);
                                    toasts.push((message.clone(), 2.0));
                                }
                            } else {
                                *message = format!("{} уже улучшена до максимума", upgrade.name());
                                toasts.push((message.clone(), 2.0));
                            }
                        }
                    }
                }
                Screen::ConfirmPurchase { upgrade, selected } => {
                    if mq::is_key_pressed(mq::KeyCode::Left)
                        || mq::is_key_pressed(mq::KeyCode::Right)
                    {
                        *selected = 1 - *selected;
                    }
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen = Some(navigation.pop().unwrap_or(Screen::MetaShop {
                            message: String::new(),
                            origin: MenuOrigin::Main,
                            selected: upgrade.index(),
                        }));
                        back_navigation = true;
                    }
                    let mut activate = pressed_enter() || mq::is_key_pressed(mq::KeyCode::Space);
                    if let Some(pointer) = pointer_click() {
                        for (index, rect) in confirmation_rects(screen_size).iter().enumerate() {
                            if rect.contains(pointer) {
                                *selected = index;
                                activate = true;
                                break;
                            }
                        }
                    }
                    if activate {
                        if *selected == 0 {
                            match meta.buy(*upgrade) {
                                Ok(()) => {
                                    save_meta(&meta, save_path.as_deref());
                                    toasts.push((format!("Куплено: {}", upgrade.name()), 2.2));
                                    if let Some(sound) = bank.coin.as_ref() {
                                        play_sound(
                                            sound,
                                            PlaySoundParams {
                                                looped: false,
                                                volume: 0.65,
                                            },
                                        );
                                    }
                                }
                                Err(error) => toasts.push((error, 2.4)),
                            }
                        }
                        next_screen = Some(navigation.pop().unwrap_or(Screen::MetaShop {
                            message: String::new(),
                            origin: MenuOrigin::Main,
                            selected: upgrade.index(),
                        }));
                        back_navigation = true;
                    }
                }
                Screen::Profile { origin } => {
                    let filter = achievement_filter.min(2);
                    let achievements_len = Achievement::ALL
                        .iter()
                        .filter(|a| match filter {
                            1 => meta.unlocked(**a),
                            2 => !meta.unlocked(**a),
                            _ => true,
                        })
                        .count();
                    if mq::is_key_pressed(mq::KeyCode::Escape) {
                        next_screen = Some(navigation.pop().unwrap_or(match *origin {
                            MenuOrigin::Main => Screen::MainMenu { selected: 3 },
                            MenuOrigin::Title => Screen::Title {
                                selected: 0,
                                difficulty: saved_difficulty,
                            },
                        }));
                        back_navigation = true;
                    } else {
                        if let Some(digit) = pressed_digit() {
                            if digit < 4 {
                                profile_tab = digit;
                                codex_selected = 0;
                                codex_scroll = 0;
                            }
                        }
                        if mq::is_key_pressed(mq::KeyCode::C) {
                            profile_tab = (profile_tab + 1) % 4;
                        }
                        if profile_tab == 1 {
                            if mq::is_key_pressed(mq::KeyCode::Q)
                                || mq::is_key_pressed(mq::KeyCode::Left)
                            {
                                codex_tab = CodexTab::ALL[(codex_tab.index() + 3) % 4];
                                codex_selected = 0;
                                codex_scroll = 0;
                            } else if mq::is_key_pressed(mq::KeyCode::E)
                                || mq::is_key_pressed(mq::KeyCode::Right)
                            {
                                codex_tab = CodexTab::ALL[(codex_tab.index() + 1) % 4];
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
                                codex_selected = (codex_selected + 1)
                                    .min(codex_tab.total_count().saturating_sub(1));
                                if codex_selected >= codex_scroll + 10 {
                                    codex_scroll = codex_selected.saturating_sub(9);
                                }
                            }
                        } else if profile_tab == 3 {
                            if mq::is_key_pressed(mq::KeyCode::F) {
                                achievement_filter = (achievement_filter + 1) % 3;
                                codex_selected = 0;
                                codex_scroll = 0;
                            }
                            if mq::is_key_pressed(mq::KeyCode::Up)
                                || mq::is_key_pressed(mq::KeyCode::W)
                            {
                                codex_selected = codex_selected.saturating_sub(1);
                                if codex_selected < codex_scroll {
                                    codex_scroll = codex_selected;
                                }
                            } else if mq::is_key_pressed(mq::KeyCode::Down)
                                || mq::is_key_pressed(mq::KeyCode::S)
                            {
                                codex_selected =
                                    (codex_selected + 1).min(achievements_len.saturating_sub(1));
                                if codex_selected >= codex_scroll + 10 {
                                    codex_scroll = codex_selected.saturating_sub(9);
                                }
                            }
                        } else if profile_tab == 0 {
                            if mq::is_key_pressed(mq::KeyCode::Left)
                                || mq::is_key_pressed(mq::KeyCode::Q)
                            {
                                profile_tab = 3;
                            }
                            if mq::is_key_pressed(mq::KeyCode::Right)
                                || mq::is_key_pressed(mq::KeyCode::E)
                            {
                                profile_tab = 1;
                            }
                        } else if profile_tab == 2 {
                            if mq::is_key_pressed(mq::KeyCode::Left)
                                || mq::is_key_pressed(mq::KeyCode::Q)
                            {
                                profile_tab = 1;
                            }
                            if mq::is_key_pressed(mq::KeyCode::Right)
                                || mq::is_key_pressed(mq::KeyCode::E)
                            {
                                profile_tab = 3;
                            }
                        }
                        if let Some(pointer) = pointer_click() {
                            let (back, workshop) = profile_action_rects(screen_size);
                            if back.contains(pointer) {
                                next_screen = Some(navigation.pop().unwrap_or(match *origin {
                                    MenuOrigin::Main => Screen::MainMenu { selected: 3 },
                                    MenuOrigin::Title => Screen::Title {
                                        selected: 0,
                                        difficulty: saved_difficulty,
                                    },
                                }));
                                back_navigation = true;
                            } else if workshop.contains(pointer) {
                                next_screen = Some(Screen::MetaShop {
                                    message: String::new(),
                                    origin: MenuOrigin::Main,
                                    selected: 0,
                                });
                            } else {
                                let right_x = screen_size.x * 0.52;
                                let right_w = screen_size.x * 0.42;
                                let top = screen_size.y * 0.13;
                                let scale = ui_scale(screen_size);
                                let tab_w = (right_w - 48.0 * scale) / 4.0;
                                for index in 0..4 {
                                    let rect = UiRect {
                                        x: right_x
                                            + 12.0 * scale
                                            + index as f32 * (tab_w + 8.0 * scale),
                                        y: top + 7.0 * scale,
                                        w: tab_w,
                                        h: 30.0 * scale,
                                    };
                                    if rect.contains(pointer) {
                                        profile_tab = index;
                                        codex_selected = 0;
                                        codex_scroll = 0;
                                    }
                                }
                                if profile_tab == 1 {
                                    let sub_w = (right_w - 36.0 * scale - 18.0 * scale) / 4.0;
                                    for (index, tab) in CodexTab::ALL.iter().enumerate() {
                                        let rect = UiRect {
                                            x: right_x
                                                + 18.0 * scale
                                                + index as f32 * (sub_w + 6.0 * scale),
                                            y: top + 40.0 * scale,
                                            w: sub_w,
                                            h: 22.0 * scale,
                                        };
                                        if rect.contains(pointer) {
                                            codex_tab = *tab;
                                            codex_selected = 0;
                                            codex_scroll = 0;
                                        }
                                    }
                                    for row in 0..10 {
                                        let rect = UiRect {
                                            x: right_x + 18.0 * scale,
                                            y: top + 72.0 * scale + row as f32 * 24.0 * scale,
                                            w: right_w - 36.0 * scale,
                                            h: 22.0 * scale,
                                        };
                                        if rect.contains(pointer) {
                                            codex_selected = (codex_scroll + row)
                                                .min(codex_tab.total_count().saturating_sub(1));
                                        }
                                    }
                                } else if profile_tab == 3 {
                                    let inner_x = right_x + 18.0 * scale;
                                    let inner_w = right_w - 36.0 * scale;
                                    let filter_w = (inner_w - 16.0 * scale) / 3.0;
                                    for index in 0..3 {
                                        let rect = UiRect {
                                            x: inner_x + index as f32 * (filter_w + 8.0 * scale),
                                            y: top + 38.0 * scale,
                                            w: filter_w,
                                            h: 28.0 * scale,
                                        };
                                        if rect.contains(pointer) {
                                            achievement_filter = index;
                                            codex_selected = 0;
                                            codex_scroll = 0;
                                        }
                                    }
                                    for row in 0..10 {
                                        let rect = UiRect {
                                            x: inner_x,
                                            y: top + 74.0 * scale + row as f32 * 28.0 * scale,
                                            w: inner_w,
                                            h: 26.0 * scale,
                                        };
                                        if rect.contains(pointer) {
                                            codex_selected = (codex_scroll + row)
                                                .min(achievements_len.saturating_sub(1));
                                        }
                                    }
                                } else if profile_tab == 2 {
                                    for index in 0..WeaponKind::ALL.len() {
                                        let col = index % 2;
                                        let row = index / 2;
                                        let rect = UiRect {
                                            x: right_x
                                                + 22.0 * scale
                                                + col as f32 * (right_w * 0.5 - 12.0 * scale),
                                            y: top + 122.0 * scale + row as f32 * 104.0 * scale,
                                            w: right_w * 0.5 - 38.0 * scale,
                                            h: 88.0 * scale,
                                        };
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
                        }
                        if profile_tab == 2 {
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
                        }
                        if mq::is_key_pressed(mq::KeyCode::Tab) {
                            next_screen = Some(Screen::MetaShop {
                                message: String::new(),
                                origin: MenuOrigin::Main,
                                selected: 0,
                            });
                        }
                    }
                }
            }
        }

        if let Some(next) = next_screen {
            if back_navigation {
                screen = next;
            } else {
                let previous = std::mem::replace(&mut screen, next);
                navigation.push(previous);
            }
        }

        let mut leave_run: Option<(usize, Difficulty, LeaveTarget)> = None;
        let mut restart_run: Option<(CharacterKind, Difficulty)> = None;
        if let Some(leave_target) = confirm_leave_requested {
            if let Some(game) = run.as_ref() {
                meta.gold += game.gold_earned();
                meta.unlock_secret_bosses(game.secret_boss_mask);
                save_meta(&meta, save_path.as_deref());
                run_banked = true;
                leave_run = Some((game.character.index(), game.difficulty, leave_target));
            }
        }
        if let Some(game) = run.as_mut() {
            let input = if matches!(
                screen,
                Screen::Settings { .. } | Screen::ConfirmLeaveRun { .. }
            ) {
                InputState::default()
            } else {
                read_run_input(game, screen_size)
            };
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

            if matches!(game.state, State::Paused)
                && !matches!(
                    screen,
                    Screen::Settings { .. } | Screen::ConfirmLeaveRun { .. }
                )
            {
                let pause_buttons = pause_action_rects(screen_size);
                let pointer = pointer_click();
                let clicked = |index: usize| {
                    pointer
                        .map(|position| pause_buttons[index].contains(position))
                        .unwrap_or(false)
                };
                if mq::is_key_pressed(mq::KeyCode::R) {
                    restart_run = Some((game.character, game.difficulty));
                }
                if clicked(0) || mq::is_key_pressed(mq::KeyCode::P) {
                    game.state = State::Playing;
                }
                if clicked(1) || mq::is_key_pressed(mq::KeyCode::Tab) {
                    let previous = std::mem::replace(
                        &mut screen,
                        Screen::Settings {
                            selected: 0,
                            draft: SettingsDraft::from_meta(&meta, fullscreen),
                            origin: SettingsOrigin::Pause,
                        },
                    );
                    navigation.push(previous);
                }
                let requested_leave = if mq::is_key_pressed(mq::KeyCode::Q) || clicked(2) {
                    Some(LeaveTarget::Profile)
                } else if mq::is_key_pressed(mq::KeyCode::E) || clicked(3) {
                    Some(LeaveTarget::Menu)
                } else {
                    None
                };
                if let Some(target) = requested_leave {
                    let previous = std::mem::replace(
                        &mut screen,
                        Screen::ConfirmLeaveRun {
                            selected: 1,
                            target,
                        },
                    );
                    navigation.push(previous);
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
                codex_entries = CodexTab::ALL.map(|tab| codex::entries_for_tab(tab, &meta));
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
            draw_run(game, screen_size, muted, visual_quality, draw_target, &meta);
            match &screen {
                Screen::Settings{selected,draft,..}=>draw_settings_screen(*draft,*selected,screen_size,true),
                Screen::ConfirmLeaveRun{selected,..}=>draw_confirm_dialog(screen_size,"ЗАВЕРШИТЬ ЗАБЕГ?","Заработанное золото будет зачислено в профиль. Прогресс забега после выхода не сохраняется.",*selected),
                _=>{}
            }
            if matches!(game.state, State::Playing)
                && !tutorial.is_done()
                && !matches!(screen, Screen::Settings { .. })
            {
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
                achievement_filter,
                &codex_entries[codex_tab.index()],
                checkpoint.is_some(),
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
                achievement_filter,
                &codex_entries[codex_tab.index()],
                checkpoint.is_some(),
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
    let mut position = camera.world_to_screen(world, screen);
    if !CAMERA_SHAKE_ENABLED.load(Ordering::Relaxed) {
        position -= camera.shake.offset;
    }
    position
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
    let mut aim_screen = to_math(mouse);
    if !CAMERA_SHAKE_ENABLED.load(Ordering::Relaxed) {
        aim_screen += game.camera.shake.offset;
    }
    let aim = game.camera.screen_to_world(aim_screen, to_math(screen));
    let mut choose_upgrade = None;
    let mut reroll = mq::is_key_pressed(mq::KeyCode::R);
    let mut skip = mq::is_key_pressed(mq::KeyCode::S);
    match &game.state {
        State::LevelUp(choices) => {
            let len = choices.len().max(1);
            let mut focus_ring = FocusRing::new(len);
            focus_ring.select(LEVEL_UP_FOCUS.load(Ordering::Relaxed));
            if mq::is_key_pressed(mq::KeyCode::Left)
                || mq::is_key_pressed(mq::KeyCode::Up)
                || (mq::is_key_pressed(mq::KeyCode::Tab) && mq::is_key_down(mq::KeyCode::LeftShift))
            {
                focus_ring.step(-1);
            } else if mq::is_key_pressed(mq::KeyCode::Right)
                || mq::is_key_pressed(mq::KeyCode::Down)
                || mq::is_key_pressed(mq::KeyCode::Tab)
            {
                focus_ring.step(1);
            }
            let mut focus = focus_ring.selected();
            if let Some(pointer) = pointer_click() {
                for (index, rect) in level_up_card_rects(screen, choices.len())
                    .iter()
                    .take(choices.len())
                    .enumerate()
                {
                    if rect.contains(pointer) {
                        focus = index;
                        choose_upgrade = Some(index);
                        break;
                    }
                }
                let actions = level_up_action_rects(screen);
                if actions[0].contains(pointer) {
                    reroll = true;
                }
                if actions[1].contains(pointer) {
                    skip = true;
                }
            } else {
                for (index, rect) in level_up_card_rects(screen, choices.len())
                    .iter()
                    .enumerate()
                {
                    if pointer_hover(*rect) {
                        focus = index;
                    }
                }
            }
            LEVEL_UP_FOCUS.store(focus, Ordering::Relaxed);
            if choose_upgrade.is_none() {
                for (index, key) in [mq::KeyCode::Key1, mq::KeyCode::Key2, mq::KeyCode::Key3]
                    .iter()
                    .enumerate()
                {
                    if mq::is_key_pressed(*key) {
                        choose_upgrade = Some(index);
                    }
                }
            }
            if choose_upgrade.is_none()
                && (pressed_enter() || mq::is_key_pressed(mq::KeyCode::Space))
            {
                choose_upgrade = Some(focus);
            }
        }
        State::Shop => {
            let count = game
                .shop
                .as_ref()
                .map(|shop| shop.offers.len())
                .unwrap_or(1)
                .max(1);
            let mut focus_ring = FocusRing::new(count);
            focus_ring.select(SHOP_FOCUS.load(Ordering::Relaxed));
            if mq::is_key_pressed(mq::KeyCode::Left)
                || mq::is_key_pressed(mq::KeyCode::Up)
                || (mq::is_key_pressed(mq::KeyCode::Tab) && mq::is_key_down(mq::KeyCode::LeftShift))
            {
                focus_ring.step(-1);
            } else if mq::is_key_pressed(mq::KeyCode::Right)
                || mq::is_key_pressed(mq::KeyCode::Down)
                || mq::is_key_pressed(mq::KeyCode::Tab)
            {
                focus_ring.step(1);
            }
            let mut focus = focus_ring.selected();
            if let Some(pointer) = pointer_click() {
                if let Some(shop) = &game.shop {
                    for (index, rect) in intermission_shop_card_rects(screen, shop.offers.len())
                        .iter()
                        .take(shop.offers.len())
                        .enumerate()
                    {
                        if rect.contains(pointer) {
                            focus = index;
                            choose_upgrade = Some(index);
                            break;
                        }
                    }
                }
                let actions = shop_action_rects(screen);
                if actions[0].contains(pointer) {
                    reroll = true;
                }
                if actions[1].contains(pointer) {
                    skip = true;
                }
            } else if let Some(shop) = &game.shop {
                for (index, rect) in intermission_shop_card_rects(screen, shop.offers.len())
                    .iter()
                    .take(shop.offers.len())
                    .enumerate()
                {
                    if pointer_hover(*rect) {
                        focus = index;
                    }
                }
            }
            SHOP_FOCUS.store(focus, Ordering::Relaxed);
            if choose_upgrade.is_none() {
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
                        choose_upgrade = Some(index);
                    }
                }
            }
            if choose_upgrade.is_none()
                && (pressed_enter() || mq::is_key_pressed(mq::KeyCode::Space))
            {
                choose_upgrade = Some(focus);
            }
        }
        _ => {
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
        }
    }
    InputState {
        move_dir,
        aim,
        choose_upgrade,
        reroll,
        skip,
        restart: mq::is_key_pressed(mq::KeyCode::R),
        toggle_pause: mq::is_key_pressed(mq::KeyCode::Escape) || mq::is_key_pressed(mq::KeyCode::P),
        ability: mq::is_key_pressed(mq::KeyCode::Space),
        shoot: mq::is_mouse_button_down(mq::MouseButton::Left),
    }
}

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

fn main_menu_rects(screen: mq::Vec2) -> [UiRect; 7] {
    let scale = ui_scale(screen);
    let x = screen.x * 0.065;
    let width = 520.0 * scale;
    let height = 58.0 * scale;
    let gap = 10.0 * scale;
    let y = screen.y * 0.295;
    std::array::from_fn(|index| UiRect {
        x,
        y: y + index as f32 * (height + gap),
        w: width,
        h: height,
    })
}

fn ui_scale(screen: mq::Vec2) -> f32 {
    UiMetrics::fit(screen.x, screen.y).scale
}

fn hero_card_size(screen: mq::Vec2) -> (f32, f32, f32) {
    let scale = ui_scale(screen);
    let gap = 12.0 * scale;
    let width = (screen.x - 96.0 * scale - gap * 6.0) / 7.0;
    (width, 146.0 * scale, gap)
}

fn hero_card_rects(screen: mq::Vec2) -> [UiRect; 7] {
    let (card_width, card_height, gap) = hero_card_size(screen);
    let scale = ui_scale(screen);
    let start_x = 48.0 * scale;
    let y = screen.y * 0.68;
    std::array::from_fn(|index| UiRect {
        x: start_x + index as f32 * (card_width + gap),
        y,
        w: card_width,
        h: card_height,
    })
}

fn title_action_rects(screen: mq::Vec2) -> [UiRect; 3] {
    let scale = ui_scale(screen);
    let width = 250.0 * scale;
    let height = 56.0 * scale;
    let gap = 18.0 * scale;
    let total = width * 3.0 + gap * 2.0;
    let x = (screen.x - total) * 0.5;
    let y = screen.y * 0.835;
    std::array::from_fn(|index| UiRect {
        x: x + index as f32 * (width + gap),
        y,
        w: width,
        h: height,
    })
}

fn title_difficulty_rects(screen: mq::Vec2) -> [UiRect; 3] {
    let scale = ui_scale(screen);
    let width = 190.0 * scale;
    let gap = 10.0 * scale;
    let x = screen.x * 0.58;
    let y = screen.y * 0.45;
    std::array::from_fn(|index| UiRect {
        x: x + index as f32 * (width + gap),
        y,
        w: width,
        h: 42.0 * scale,
    })
}

fn title_mutator_rect(screen: mq::Vec2) -> UiRect {
    let scale = ui_scale(screen);
    UiRect {
        x: screen.x * 0.58,
        y: screen.y * 0.52,
        w: screen.x * 0.34,
        h: 62.0 * scale,
    }
}

fn settings_rects(screen: mq::Vec2) -> [UiRect; 9] {
    let scale = ui_scale(screen);
    let x = screen.x * 0.22;
    let width = screen.x * 0.56;
    let row_h = 52.0 * scale;
    let gap = 8.0 * scale;
    let top = screen.y * 0.245;
    std::array::from_fn(|index| {
        if index < 7 {
            UiRect {
                x,
                y: top + index as f32 * (row_h + gap),
                w: width,
                h: row_h,
            }
        } else {
            let button_w = (width - 16.0 * scale) * 0.5;
            UiRect {
                x: x + (index - 7) as f32 * (button_w + 16.0 * scale),
                y: screen.y * 0.82,
                w: button_w,
                h: 52.0 * scale,
            }
        }
    })
}

fn confirmation_rects(screen: mq::Vec2) -> [UiRect; 2] {
    let scale = ui_scale(screen);
    let width = 230.0 * scale;
    let gap = 20.0 * scale;
    let x = (screen.x - width * 2.0 - gap) * 0.5;
    let y = screen.y * 0.57;
    [
        UiRect {
            x,
            y,
            w: width,
            h: 56.0 * scale,
        },
        UiRect {
            x: x + width + gap,
            y,
            w: width,
            h: 56.0 * scale,
        },
    ]
}

fn draw_gear_preview(kind: GearKind, center: Vec2, size: f32, time: f32) {
    // Forty authored glyphs in the same material language as the hero models.
    let index = kind.index();
    let pulse = (time * 2.0 + index as f32 * 0.23).sin() * 0.5 + 0.5;
    let h = index as f32;
    let tint = mq::Color::new(
        0.42 + (h * 0.71).sin().abs() * 0.52,
        0.40 + (h * 1.13).sin().abs() * 0.54,
        0.55 + (h * 1.67).sin().abs() * 0.42,
        1.0,
    );
    let dark = shade(tint, 0.42, 1.0);
    let bright = shade(tint, 1.48, 1.0);
    glow(center, size * (1.20 + pulse * 0.08), fade(tint, 0.065), 1);
    match index {
        0 => {
            // War Drum
            mq::draw_ellipse(center.x, center.y, size * 0.88, size * 0.52, 0.0, dark);
            mq::draw_ellipse_lines(
                center.x,
                center.y,
                size * 0.88,
                size * 0.52,
                0.0,
                2.0,
                bright,
            );
            for s in [-1.0f32, 1.0] {
                mq::draw_line(
                    center.x - size * 0.55,
                    center.y + s * size * 0.23,
                    center.x + size * 0.55,
                    center.y + s * size * 0.23,
                    1.5,
                    tint,
                );
            }
            mq::draw_circle(center.x, center.y, size * 0.10, bright);
        }
        1 => {
            // Aegis Coil
            for i in 0..4 {
                mq::draw_circle_lines(
                    center.x,
                    center.y,
                    size * (0.20 + i as f32 * 0.15),
                    1.2,
                    fade(bright, 0.9 - i as f32 * 0.13),
                );
            }
            mq::draw_poly(center.x, center.y, 6, size * 0.20, time * 0.2, tint);
        }
        2 => {
            // Phase Boots
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.28, 0.0);
                mq::draw_ellipse(p.x, p.y, size * 0.25, size * 0.58, s * 0.2, tint);
                mq::draw_rectangle(
                    p.x - size * 0.27,
                    p.y + size * 0.30,
                    size * 0.52,
                    size * 0.18,
                    dark,
                );
                mq::draw_line(
                    p.x - size * 0.13,
                    p.y - size * 0.24,
                    p.x + size * 0.13,
                    p.y - size * 0.24,
                    1.6,
                    bright,
                );
            }
        }
        3 => {
            // Prism Lens
            mq::draw_circle(center.x, center.y, size * 0.56, dark);
            mq::draw_circle(center.x, center.y, size * 0.38, tint);
            mq::draw_circle(
                center.x - size * 0.12,
                center.y - size * 0.14,
                size * 0.13,
                mq::WHITE,
            );
            for a in [0.0f32, 1.047, 2.094] {
                let d = Vec2::from_angle(a);
                mq::draw_line(
                    center.x - d.x * size * 0.72,
                    center.y - d.y * size * 0.72,
                    center.x + d.x * size * 0.72,
                    center.y + d.y * size * 0.72,
                    1.0,
                    bright,
                );
            }
        }
        4 => {
            // Chrono Spindle
            draw_art_segment(
                center - Vec2::new(0.0, size * 0.80),
                center + Vec2::new(0.0, size * 0.80),
                size * 0.12,
                dark,
                bright,
            );
            for s in [-1.0f32, 1.0] {
                draw_art_plate(
                    center + Vec2::new(s * size * 0.30, 0.0),
                    size * 0.22,
                    5,
                    s * 0.3,
                    tint,
                    bright,
                );
            }
            mq::draw_circle(center.x, center.y, size * 0.10, mq::WHITE);
        }
        5 => {
            // Greed Engine
            mq::draw_poly(center.x, center.y, 10, size * 0.62, time * 0.10, tint);
            mq::draw_circle(center.x, center.y, size * 0.34, dark);
            mq::draw_circle_lines(center.x, center.y, size * 0.25, 2.0, bright);
            for i in 0..6 {
                let p =
                    center + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 6.0) * size * 0.76;
                mq::draw_circle(p.x, p.y, size * 0.09, bright);
            }
        }
        6 => {
            // Crystal Core
            draw_art_plate(center, size * 0.70, 6, time * 0.04, bright, mq::WHITE);
            mq::draw_line(
                center.x - size * 0.24,
                center.y + size * 0.36,
                center.x + size * 0.18,
                center.y - size * 0.42,
                1.4,
                dark,
            );
        }
        7 => {
            // Storm Harness
            mq::draw_ellipse(center.x, center.y, size * 0.70, size * 0.82, 0.0, dark);
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    center + Vec2::new(s * size * 0.50, -size * 0.55),
                    center + Vec2::new(-s * size * 0.12, size * 0.55),
                    size * 0.12,
                    tint,
                    bright,
                );
            }
            mq::draw_circle(center.x, center.y, size * 0.18, bright);
        }
        8 => {
            // Temporal Orb
            mq::draw_circle(center.x, center.y, size * 0.48, dark);
            mq::draw_circle(center.x, center.y, size * 0.32, tint);
            mq::draw_circle_lines(center.x, center.y, size * 0.62, 1.8, bright);
            mq::draw_line(
                center.x - size * 0.34,
                center.y,
                center.x + size * 0.34,
                center.y,
                1.2,
                mq::WHITE,
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.34,
                center.x,
                center.y + size * 0.34,
                1.2,
                mq::WHITE,
            );
        }
        9 => {
            // Bastion Plate
            draw_art_plate(center, size * 0.75, 5, 0.0, dark, bright);
            mq::draw_rectangle(
                center.x - size * 0.09,
                center.y - size * 0.48,
                size * 0.18,
                size * 0.92,
                tint,
            );
            mq::draw_circle(center.x, center.y, size * 0.12, mq::WHITE);
        }
        10 => {
            // Void Ring
            mq::draw_circle(center.x, center.y, size * 0.56, dark);
            mq::draw_circle(
                center.x,
                center.y,
                size * 0.36,
                mq::Color::new(0.02, 0.02, 0.04, 1.0),
            );
            mq::draw_circle_lines(center.x, center.y, size * 0.68, 2.2, bright);
            for s in [-1.0f32, 1.0] {
                mq::draw_circle(center.x + s * size * 0.78, center.y, size * 0.08, tint);
            }
        }
        11 => {
            // Thunder Gauntlet
            mq::draw_ellipse(center.x, center.y, size * 0.40, size * 0.62, 0.0, dark);
            for i in 0..4 {
                let x = center.x + (i as f32 - 1.5) * size * 0.19;
                mq::draw_rectangle(
                    x - size * 0.065,
                    center.y - size * 0.65,
                    size * 0.13,
                    size * 0.52,
                    tint,
                );
            }
            mq::draw_rectangle(
                center.x - size * 0.40,
                center.y + size * 0.16,
                size * 0.80,
                size * 0.28,
                bright,
            );
        }
        12 => {
            // Frost Mantle
            draw_art_segment(
                center + Vec2::new(-size * 0.55, -size * 0.55),
                center + Vec2::new(0.0, size * 0.72),
                size * 0.16,
                dark,
                bright,
            );
            draw_art_segment(
                center + Vec2::new(size * 0.55, -size * 0.55),
                center + Vec2::new(0.0, size * 0.72),
                size * 0.16,
                tint,
                bright,
            );
            mq::draw_circle(center.x, center.y - size * 0.18, size * 0.22, mq::WHITE);
        }
        13 => {
            // Obsidian Greaves
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.28, 0.0);
                mq::draw_rectangle(
                    p.x - size * 0.20,
                    p.y - size * 0.62,
                    size * 0.40,
                    size * 0.82,
                    dark,
                );
                mq::draw_rectangle(
                    p.x - size * 0.25,
                    p.y + size * 0.20,
                    size * 0.50,
                    size * 0.22,
                    tint,
                );
                mq::draw_line(
                    p.x - size * 0.12,
                    p.y - size * 0.42,
                    p.x + size * 0.12,
                    p.y - size * 0.42,
                    1.2,
                    bright,
                );
            }
        }
        14 => {
            // Aether Crown
            for i in 0..5 {
                let x = center.x + (i as f32 - 2.0) * size * 0.25;
                let tip = center
                    + Vec2::new(
                        (i as f32 - 2.0) * size * 0.25,
                        -size * (0.28 + 0.34 * (1.0 - (i as f32 - 2.0).abs() / 3.0)),
                    );
                mq::draw_line(x, center.y + size * 0.36, tip.x, tip.y, 2.6, tint);
            }
            mq::draw_line(
                center.x - size * 0.60,
                center.y + size * 0.38,
                center.x + size * 0.60,
                center.y + size * 0.38,
                2.4,
                bright,
            );
        }
        15 => {
            // Crimson Cloak
            mq::draw_ellipse(
                center.x,
                center.y - size * 0.08,
                size * 0.64,
                size * 0.72,
                0.0,
                dark,
            );
            draw_triangle(
                center + Vec2::new(-size * 0.56, -size * 0.20),
                center + Vec2::new(size * 0.56, -size * 0.20),
                center + Vec2::new(0.0, size * 0.80),
                tint,
            );
            mq::draw_line(
                center.x - size * 0.33,
                center.y - size * 0.18,
                center.x,
                center.y + size * 0.64,
                1.4,
                bright,
            );
        }
        16 => {
            // Runic Shield
            draw_art_plate(center, size * 0.76, 6, 0.0, dark, bright);
            mq::draw_line(
                center.x,
                center.y - size * 0.48,
                center.x,
                center.y + size * 0.48,
                1.4,
                tint,
            );
            mq::draw_line(
                center.x - size * 0.34,
                center.y,
                center.x + size * 0.34,
                center.y,
                1.4,
                tint,
            );
            mq::draw_circle(center.x, center.y, size * 0.11, mq::WHITE);
        }
        17 => {
            // Gale Greaves
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.24, 0.0);
                mq::draw_ellipse(p.x, p.y, size * 0.22, size * 0.55, s * 0.28, tint);
                for k in 0..2 {
                    mq::draw_line(
                        p.x - size * 0.25,
                        p.y + size * (0.06 + k as f32 * 0.18),
                        p.x + size * 0.28,
                        p.y - size * (0.12 + k as f32 * 0.13),
                        1.4,
                        bright,
                    );
                }
            }
        }
        18 => {
            // Starlight Pendant
            mq::draw_circle_lines(center.x, center.y - size * 0.12, size * 0.54, 1.6, bright);
            draw_art_plate(
                center + Vec2::new(0.0, size * 0.16),
                size * 0.28,
                5,
                time * 0.08,
                tint,
                mq::WHITE,
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.64,
                center.x,
                center.y - size * 0.32,
                1.3,
                bright,
            );
        }
        19 => {
            // Venom Bracers
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.34, 0.0);
                mq::draw_ellipse(p.x, p.y, size * 0.20, size * 0.55, s * 0.12, dark);
                mq::draw_circle(p.x, p.y - size * 0.24, size * 0.12, tint);
                mq::draw_circle(p.x, p.y + size * 0.24, size * 0.12, bright);
            }
        }
        20 => {
            // Astral Astrolabe
            for i in 0..3 {
                mq::draw_ellipse_lines(
                    center.x,
                    center.y,
                    size * (0.38 + i as f32 * 0.12),
                    size * (0.18 + i as f32 * 0.11),
                    i as f32 * 0.7,
                    1.2,
                    fade(bright, 0.9 - i as f32 * 0.2),
                );
            }
            mq::draw_circle(center.x, center.y, size * 0.12, tint);
        }
        21 => {
            // Iron Pauldrons
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.34, 0.0);
                draw_art_plate(p, size * 0.40, 5, s * 0.3, dark, bright);
                mq::draw_line(
                    p.x - size * 0.22,
                    p.y - size * 0.10,
                    p.x + size * 0.22,
                    p.y + size * 0.10,
                    1.2,
                    tint,
                );
            }
        }
        22 => {
            // Sunfire Belt
            mq::draw_rectangle(
                center.x - size * 0.66,
                center.y - size * 0.19,
                size * 1.32,
                size * 0.38,
                dark,
            );
            mq::draw_rectangle(
                center.x - size * 0.56,
                center.y - size * 0.11,
                size * 1.12,
                size * 0.22,
                tint,
            );
            draw_art_plate(center, size * 0.23, 4, 0.0, bright, mq::WHITE);
        }
        23 => {
            // Shadow Hood
            mq::draw_ellipse(center.x, center.y, size * 0.66, size * 0.78, 0.0, dark);
            mq::draw_ellipse(
                center.x,
                center.y + size * 0.18,
                size * 0.44,
                size * 0.40,
                0.0,
                mq::Color::new(0.01, 0.02, 0.04, 1.0),
            );
            mq::draw_circle(
                center.x - size * 0.16,
                center.y + size * 0.10,
                size * 0.055,
                bright,
            );
            mq::draw_circle(
                center.x + size * 0.16,
                center.y + size * 0.10,
                size * 0.055,
                bright,
            );
        }
        24 => {
            // Arcane Codex
            mq::draw_rectangle(
                center.x - size * 0.52,
                center.y - size * 0.66,
                size * 1.04,
                size * 1.32,
                dark,
            );
            mq::draw_rectangle_lines(
                center.x - size * 0.52,
                center.y - size * 0.66,
                size * 1.04,
                size * 1.32,
                2.0,
                bright,
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.56,
                center.x,
                center.y + size * 0.56,
                2.0,
                tint,
            );
            for i in 0..3 {
                mq::draw_line(
                    center.x - size * 0.34,
                    center.y - size * 0.32 + i as f32 * size * 0.30,
                    center.x - size * 0.08,
                    center.y - size * 0.32 + i as f32 * size * 0.30,
                    1.0,
                    bright,
                );
            }
        }
        25 => {
            // Titan Gauntlets
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.34, 0.0);
                mq::draw_ellipse(p.x, p.y, size * 0.30, size * 0.46, dark.a, dark);
                for k in 0..3 {
                    mq::draw_circle(
                        p.x + (k as f32 - 1.0) * size * 0.14,
                        p.y - size * 0.42,
                        size * 0.08,
                        tint,
                    );
                }
                mq::draw_rectangle(
                    p.x - size * 0.25,
                    p.y + size * 0.22,
                    size * 0.50,
                    size * 0.18,
                    bright,
                );
            }
        }
        26 => {
            // Dawn Blade
            draw_art_segment(
                center + Vec2::new(0.0, size * 0.72),
                center + Vec2::new(0.0, -size * 0.78),
                size * 0.11,
                dark,
                bright,
            );
            draw_art_plate(
                center - Vec2::new(0.0, size * 0.40),
                size * 0.24,
                3,
                0.0,
                tint,
                mq::WHITE,
            );
            mq::draw_line(
                center.x - size * 0.38,
                center.y + size * 0.42,
                center.x + size * 0.38,
                center.y + size * 0.42,
                2.0,
                bright,
            );
        }
        27 => {
            // Glacier Helm
            mq::draw_ellipse(center.x, center.y, size * 0.58, size * 0.62, 0.0, dark);
            mq::draw_ellipse_lines(
                center.x,
                center.y,
                size * 0.58,
                size * 0.62,
                0.0,
                2.0,
                bright,
            );
            mq::draw_rectangle(
                center.x - size * 0.36,
                center.y - size * 0.10,
                size * 0.72,
                size * 0.19,
                tint,
            );
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    center + Vec2::new(s * size * 0.36, -size * 0.24),
                    center + Vec2::new(s * size * 0.66, -size * 0.72),
                    size * 0.09,
                    bright,
                    mq::WHITE,
                );
            }
        }
        28 => {
            // Tempest Boots
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.30, 0.0);
                mq::draw_rectangle(
                    p.x - size * 0.18,
                    p.y - size * 0.42,
                    size * 0.36,
                    size * 0.72,
                    dark,
                );
                mq::draw_ellipse(p.x, p.y + size * 0.28, size * 0.30, size * 0.16, 0.0, tint);
                mq::draw_line(
                    p.x - size * 0.16,
                    p.y - size * 0.24,
                    p.x + size * 0.16,
                    p.y - size * 0.24,
                    1.4,
                    bright,
                );
            }
        }
        29 => {
            // Void Amulet
            mq::draw_circle_lines(center.x, center.y, size * 0.64, 2.0, bright);
            mq::draw_circle(center.x, center.y, size * 0.34, dark);
            mq::draw_circle(
                center.x,
                center.y,
                size * 0.18,
                mq::Color::new(0.01, 0.01, 0.025, 1.0),
            );
            mq::draw_line(
                center.x,
                center.y - size * 0.88,
                center.x,
                center.y - size * 0.64,
                1.6,
                tint,
            );
        }
        30 => {
            // Golden Crown
            draw_art_plate(center, size * 0.50, 5, 0.0, tint, bright);
            for i in 0..5 {
                let x = center.x + (i as f32 - 2.0) * size * 0.22;
                mq::draw_line(
                    x,
                    center.y - size * 0.10,
                    x + (i as f32 - 2.0) * size * 0.04,
                    center.y - size * (0.64 - (i as f32 - 2.0).abs() * 0.10),
                    2.0,
                    bright,
                );
            }
            mq::draw_line(
                center.x - size * 0.62,
                center.y + size * 0.34,
                center.x + size * 0.62,
                center.y + size * 0.34,
                2.4,
                dark,
            );
        }
        31 => {
            // Emerald Cloak
            draw_triangle(
                center + Vec2::new(-size * 0.52, -size * 0.48),
                center + Vec2::new(size * 0.52, -size * 0.48),
                center + Vec2::new(0.0, size * 0.76),
                dark,
            );
            mq::draw_line(
                center.x - size * 0.38,
                center.y - size * 0.38,
                center.x,
                center.y + size * 0.62,
                1.2,
                bright,
            );
            mq::draw_line(
                center.x + size * 0.38,
                center.y - size * 0.38,
                center.x,
                center.y + size * 0.62,
                1.2,
                tint,
            );
            mq::draw_circle(center.x, center.y - size * 0.24, size * 0.11, bright);
        }
        32 => {
            // Solar Pauldrons
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.36, 0.0);
                draw_art_plate(p, size * 0.42, 7, s * 0.2, tint, bright);
                for i in 0..3 {
                    let a = s * 0.5 + (i as f32 - 1.0) * 0.45;
                    let d = Vec2::from_angle(a);
                    mq::draw_line(
                        p.x,
                        p.y,
                        p.x + d.x * size * 0.46,
                        p.y + d.y * size * 0.46,
                        1.1,
                        bright,
                    );
                }
            }
        }
        33 => {
            // Abyssal Helm
            mq::draw_ellipse(center.x, center.y, size * 0.58, size * 0.66, 0.0, dark);
            draw_art_segment(
                center + Vec2::new(-size * 0.32, -size * 0.25),
                center + Vec2::new(-size * 0.62, -size * 0.82),
                size * 0.12,
                tint,
                bright,
            );
            draw_art_segment(
                center + Vec2::new(size * 0.32, -size * 0.25),
                center + Vec2::new(size * 0.62, -size * 0.82),
                size * 0.12,
                tint,
                bright,
            );
            mq::draw_rectangle(
                center.x - size * 0.28,
                center.y - size * 0.02,
                size * 0.56,
                size * 0.16,
                bright,
            );
        }
        34 => {
            // Magnet Gloves
            for s in [-1.0f32, 1.0] {
                let p = center + Vec2::new(s * size * 0.34, 0.0);
                mq::draw_circle_lines(p.x, p.y, size * 0.32, 2.0, tint);
                mq::draw_circle(p.x, p.y, size * 0.22, dark);
                mq::draw_line(p.x - size * 0.18, p.y, p.x + size * 0.18, p.y, 1.4, bright);
            }
            mq::draw_line(
                center.x - size * 0.18,
                center.y,
                center.x + size * 0.18,
                center.y,
                1.0,
                bright,
            );
        }
        35 => {
            // Starlight Mantle
            mq::draw_ellipse(center.x, center.y, size * 0.68, size * 0.70, 0.0, dark);
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    center + Vec2::new(s * size * 0.40, -size * 0.50),
                    center + Vec2::new(-s * size * 0.12, size * 0.70),
                    size * 0.10,
                    tint,
                    bright,
                );
            }
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2;
                let p = center + Vec2::from_angle(a) * size * 0.58;
                mq::draw_circle(p.x, p.y, size * 0.07, mq::WHITE);
            }
        }
        36 => {
            // Arcane Orb
            mq::draw_circle(center.x, center.y, size * 0.44, dark);
            mq::draw_circle(center.x, center.y, size * 0.30, tint);
            mq::draw_circle_lines(center.x, center.y, size * 0.62, 1.5, bright);
            mq::draw_circle(
                center.x - size * 0.12,
                center.y - size * 0.13,
                size * 0.12,
                mq::WHITE,
            );
            for i in 0..3 {
                let a = time * 0.24 + i as f32 * std::f32::consts::TAU / 3.0;
                let p = center + Vec2::from_angle(a) * size * 0.77;
                mq::draw_circle(p.x, p.y, size * 0.075, bright);
            }
        }
        37 => {
            // Frost Amulet
            draw_art_plate(
                center,
                size * 0.58,
                6,
                time * 0.05,
                shade(tint, 0.72, 1.0),
                bright,
            );
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    center + Vec2::new(s * size * 0.18, -size * 0.20),
                    center + Vec2::new(s * size * 0.54, -size * 0.66),
                    size * 0.08,
                    tint,
                    mq::WHITE,
                );
            }
            mq::draw_circle(center.x, center.y, size * 0.14, mq::WHITE);
        }
        38 => {
            // Thunder Belt
            mq::draw_rectangle(
                center.x - size * 0.70,
                center.y - size * 0.22,
                size * 1.40,
                size * 0.44,
                dark,
            );
            for i in 0..4 {
                let x = center.x + (i as f32 - 1.5) * size * 0.31;
                mq::draw_line(
                    x,
                    center.y - size * 0.18,
                    x + size * 0.10,
                    center.y + size * 0.18,
                    1.5,
                    bright,
                );
            }
            draw_art_plate(center, size * 0.24, 4, 0.0, tint, mq::WHITE);
        }
        39 => {
            // Astral Crown
            mq::draw_circle_lines(center.x, center.y, size * 0.54, 1.5, bright);
            for i in 0..7 {
                let a = i as f32 * std::f32::consts::TAU / 7.0;
                let p = center + Vec2::from_angle(a) * size * 0.50;
                draw_art_plate(p, size * 0.13, 4, a, tint, mq::WHITE);
            }
            mq::draw_circle(center.x, center.y, size * 0.16, dark);
        }
        _ => {
            draw_art_plate(center, size * 0.70, 6, 0.0, dark, bright);
        }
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

fn loadout_item_matches(
    meta: &MetaProgress,
    character: CharacterKind,
    filter: usize,
    item: GearKind,
) -> bool {
    match filter {
        1 => meta.is_gear_discovered(item),
        2 => meta.loadout(character).contains(&Some(item)),
        _ => true,
    }
}

fn loadout_filtered_count(meta: &MetaProgress, character: CharacterKind, filter: usize) -> usize {
    GearKind::ALL
        .iter()
        .filter(|item| loadout_item_matches(meta, character, filter, **item))
        .count()
}

fn loadout_filtered_item(
    meta: &MetaProgress,
    character: CharacterKind,
    filter: usize,
    page: usize,
    cell: usize,
) -> Option<GearKind> {
    GearKind::ALL
        .iter()
        .copied()
        .filter(|item| loadout_item_matches(meta, character, filter, *item))
        .nth(page.saturating_mul(20).saturating_add(cell))
}

fn loadout_page_count(meta: &MetaProgress, character: CharacterKind, filter: usize) -> usize {
    loadout_filtered_count(meta, character, filter)
        .saturating_add(19)
        .checked_div(20)
        .unwrap_or(1)
        .max(1)
}

fn loadout_filter_rects(screen: mq::Vec2) -> [UiRect; 3] {
    let scale = ui_scale(screen);
    let width = 90.0 * scale;
    let gap = 8.0 * scale;
    let x = screen.x * 0.48;
    let y = screen.y * 0.205;
    std::array::from_fn(|index| UiRect {
        x: x + index as f32 * (width + gap),
        y,
        w: width,
        h: 30.0 * scale,
    })
}

fn loadout_page_rects(screen: mq::Vec2) -> [UiRect; 2] {
    let scale = ui_scale(screen);
    [
        UiRect {
            x: screen.x * 0.69,
            y: screen.y * 0.205,
            w: 104.0 * scale,
            h: 30.0 * scale,
        },
        UiRect {
            x: screen.x * 0.69 + 112.0 * scale,
            y: screen.y * 0.205,
            w: 104.0 * scale,
            h: 30.0 * scale,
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

fn draw_main_menu(
    meta: &MetaProgress,
    selected: usize,
    checkpoint_available: bool,
    screen: mq::Vec2,
) {
    let scale = ui_scale(screen);
    let time = if REDUCED_MOTION.load(Ordering::Relaxed) {
        0.0
    } else {
        mq::get_time() as f32
    };
    draw_menu_background(screen, time);
    let summary = ProfileSummary::from_meta(meta);
    let accent = mq::Color::new(0.34, 0.91, 0.82, 1.0);
    mq::draw_text(
        "ARENA",
        screen.x * 0.065,
        screen.y * 0.17,
        64.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "SURVIVOR  /  DOMINION",
        screen.x * 0.065,
        screen.y * 0.215,
        22.0 * scale,
        accent,
    );
    mq::draw_text(
        "АРЕНА. ВЫБОР. ВЫЖИВАНИЕ.",
        screen.x * 0.067,
        screen.y * 0.245,
        14.0 * scale,
        mq::Color::new(0.56, 0.67, 0.78, 1.0),
    );
    let rects = main_menu_rects(screen);
    panel(
        rects[0].x - 16.0 * scale,
        rects[0].y - 28.0 * scale,
        rects[0].w + 32.0 * scale,
        rects[6].y + rects[6].h - rects[0].y + 48.0 * scale,
        accent,
    );
    mq::draw_text(
        "ГЛАВНЫЙ МАРШРУТ",
        rects[0].x + 14.0 * scale,
        rects[0].y - 8.0 * scale,
        13.0 * scale,
        mq::Color::new(0.59, 0.72, 0.82, 1.0),
    );
    for (index, label) in menu::MAIN_MENU_OPTIONS.iter().enumerate() {
        let enabled = index != 1 || checkpoint_available;
        let tint = if index == 6 {
            mq::Color::new(0.85, 0.48, 0.48, 1.0)
        } else {
            accent
        };
        let hot = index == selected || pointer_hover(rects[index]);
        draw_action_button(rects[index], label, tint, hot && enabled);
        if !enabled {
            mq::draw_rectangle(
                rects[index].x,
                rects[index].y,
                rects[index].w,
                rects[index].h,
                fade(mq::BLACK, 0.28),
            );
            mq::draw_text(
                "НЕТ КОНТРОЛЬНОЙ ТОЧКИ",
                rects[index].x + rects[index].w - 208.0 * scale,
                rects[index].y + 34.0 * scale,
                10.5 * scale,
                mq::Color::new(0.49, 0.56, 0.65, 1.0),
            );
        }
        mq::draw_text(
            format!("{:02}", index + 1),
            rects[index].x + 16.0 * scale,
            rects[index].y + 35.0 * scale,
            12.0 * scale,
            fade(tint, 0.8),
        );
    }
    let right_x = screen.x * 0.64;
    let right_w = screen.x * 0.30;
    panel(
        right_x,
        screen.y * 0.245,
        right_w,
        screen.y * 0.48,
        mq::Color::new(0.35, 0.70, 0.76, 1.0),
    );
    mq::draw_text(
        "АРХИВ ЗАБЕГОВ",
        right_x + 24.0 * scale,
        screen.y * 0.245 + 35.0 * scale,
        14.0 * scale,
        mq::Color::new(0.62, 0.77, 0.86, 1.0),
    );
    draw_hero_icon(
        CharacterKind::ALL[0],
        Vec2::new(right_x + right_w * 0.5, screen.y * 0.245 + 146.0 * scale),
        100.0 * scale,
        time,
    );
    mq::draw_text(
        format!("ЗОЛОТО  {}", summary.gold),
        right_x + 24.0 * scale,
        screen.y * 0.245 + 262.0 * scale,
        17.0 * scale,
        color(COLOR_COIN),
    );
    mq::draw_text(
        format!(
            "РЕКОРД  волна {}  /  {} убийств",
            summary.best_wave, summary.best_kills
        ),
        right_x + 24.0 * scale,
        screen.y * 0.245 + 292.0 * scale,
        14.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        format!(
            "ДОСТИЖЕНИЯ  {}/{}",
            summary.achievements, summary.achievements_total
        ),
        right_x + 24.0 * scale,
        screen.y * 0.245 + 324.0 * scale,
        14.0 * scale,
        mq::Color::new(0.72, 0.88, 0.82, 1.0),
    );
    progress_bar(
        right_x + 24.0 * scale,
        screen.y * 0.245 + 334.0 * scale,
        right_w - 48.0 * scale,
        7.0 * scale,
        summary.achievement_percent() as f32 / 100.0,
        accent,
    );
    mq::draw_text(
        format!("ЕЖЕДНЕВНАЯ СЕРИЯ  {}", summary.daily_streak),
        right_x + 24.0 * scale,
        screen.y * 0.245 + 372.0 * scale,
        13.0 * scale,
        mq::Color::new(0.84, 0.75, 0.98, 1.0),
    );
    mq::draw_text(
        format!(
            "{}  •  {}",
            env!("CARGO_PKG_VERSION"),
            if checkpoint_available {
                "продолжение доступно"
            } else {
                "новый забег"
            }
        ),
        right_x + 24.0 * scale,
        screen.y * 0.245 + 406.0 * scale,
        11.0 * scale,
        mq::Color::new(0.48, 0.58, 0.68, 1.0),
    );
    mq::draw_text(
        "↑/↓ или W/S  •  Tab  •  Enter / Space  •  Esc",
        rects[0].x,
        screen.y - 28.0 * scale,
        13.0 * scale,
        mq::Color::new(0.54, 0.63, 0.73, 1.0),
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
#[allow(clippy::too_many_arguments)]
fn draw_wrapped_text(
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    tint: mq::Color,
    max_width: f32,
    line_height: f32,
    max_lines: usize,
) {
    let mut line = String::new();
    let mut index = 0usize;
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{} {}", line, word)
        };
        if !line.is_empty()
            && mq::measure_text(&candidate, None, size as u16, 1.0).width > max_width
        {
            mq::draw_text(&line, x, y + index as f32 * line_height, size, tint);
            index += 1;
            if index >= max_lines {
                return;
            }
            line.clear();
            line.push_str(word);
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() && index < max_lines {
        mq::draw_text(&line, x, y + index as f32 * line_height, size, tint);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_profile(
    meta: &MetaProgress,
    profile_tab: usize,
    codex_tab: CodexTab,
    codex_selected: usize,
    codex_scroll: usize,
    achievement_filter: usize,
    codex_entries: &[CodexEntryView],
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

    // Progress overview replaces a duplicate second weapon list; each category
    // has its dedicated full view in the four-tab navigation on the right.
    let arms_y = trophy_y + 76.0 * scale + 16.0 * scale;
    let arms_h = (screen.y - 60.0 * scale - arms_y).max(130.0 * scale);
    panel(
        left_x,
        arms_y,
        left_w,
        arms_h,
        mq::Color::new(0.35, 0.44, 0.56, 1.0),
    );
    mq::draw_text(
        "ПРОГРЕСС И КОЛЛЕКЦИЯ",
        left_x + 18.0 * scale,
        arms_y + 25.0 * scale,
        14.0 * scale,
        mq::Color::new(0.78, 0.86, 0.95, 1.0),
    );
    let counts = meta.codex_counts();
    let progress = [
        (
            "ДОСТИЖЕНИЯ",
            summary.achievements,
            summary.achievements_total,
            mq::Color::new(0.36, 0.90, 0.78, 1.0),
        ),
        (
            "МАСТЕРСТВО ОРУЖИЯ",
            summary.weapon_levels,
            summary.weapon_total,
            mq::Color::new(0.96, 0.76, 0.33, 1.0),
        ),
        (
            "ПОСТОЯННЫЕ УЛУЧШЕНИЯ",
            summary.upgrades,
            summary.upgrades_total,
            mq::Color::new(0.43, 0.72, 1.0, 1.0),
        ),
    ];
    for (index, (label, value, total, tint)) in progress.iter().enumerate() {
        let y = arms_y + (54.0 + index as f32 * 68.0) * scale;
        mq::draw_text(
            format!("{label}  {value}/{total}"),
            left_x + 18.0 * scale,
            y,
            11.0 * scale,
            mq::Color::new(0.76, 0.84, 0.92, 1.0),
        );
        progress_bar(
            left_x + 18.0 * scale,
            y + 10.0 * scale,
            left_w - 36.0 * scale,
            7.0 * scale,
            *value as f32 / (*total).max(1) as f32,
            *tint,
        );
    }
    let codex_y = arms_y + (270.0 * scale).min(arms_h - 34.0 * scale);
    mq::draw_text(
        format!("КОДЕКС  •  БИОМЫ {}/24  •  БОССЫ {}/30", counts.0, counts.1),
        left_x + 18.0 * scale,
        codex_y,
        10.5 * scale,
        mq::Color::new(0.67, 0.78, 0.89, 1.0),
    );
    mq::draw_text(
        format!("РЕЛИКВИИ {}/48  •  СНАРЯЖЕНИЕ {}/40", counts.2, counts.3),
        left_x + 18.0 * scale,
        codex_y + 20.0 * scale,
        10.5 * scale,
        mq::Color::new(0.67, 0.78, 0.89, 1.0),
    );
    draw_text_clipped(
        "Откройте вкладки справа, чтобы просмотреть объекты, улучшения и условия всех достижений.",
        left_x + 18.0 * scale,
        codex_y + 44.0 * scale,
        10.0 * scale,
        mq::Color::new(0.53, 0.64, 0.76, 1.0),
        left_w - 36.0 * scale,
    );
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
    let tab_w = (right_w - 48.0 * scale) / 4.0;
    for (idx, label) in ["СВОДКА", "КОДЕКС", "АРСЕНАЛ", "ДОСТИЖЕНИЯ"]
        .iter()
        .enumerate()
    {
        let tx = right_x + 12.0 * scale + idx as f32 * (tab_w + 8.0 * scale);
        let active = profile_tab == idx;
        draw_action_button(
            UiRect {
                x: tx,
                y: top + 7.0 * scale,
                w: tab_w,
                h: 30.0 * scale,
            },
            label,
            mq::Color::new(0.38, 0.88, 0.80, 1.0),
            active,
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
        let entries = codex_entries;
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
    if profile_tab == 0 {
        mq::draw_text(
            "СВОДКА ПРОФИЛЯ",
            right_x + 22.0 * scale,
            top + 78.0 * scale,
            16.0 * scale,
            mq::WHITE,
        );
        let cards = [
            ("ЗОЛОТО", format!("{}", summary.gold)),
            ("ЗАБЕГИ", format!("{}", summary.runs)),
            ("РЕКОРД ВОЛНЫ", format!("{}", summary.best_wave)),
            ("УБИЙСТВА", format!("{}", summary.best_kills)),
            (
                "ГЕРОИ",
                format!("{}/{}", summary.heroes, summary.heroes_total),
            ),
            ("ТРОФЕИ", format!("{}/2", summary.trophies)),
            ("ЕЖЕДНЕВНАЯ СЕРИЯ", format!("{}", summary.daily_streak)),
            ("ЛУЧШИЙ УРОВЕНЬ", format!("{}", summary.best_level)),
        ];
        for (index, (label, value)) in cards.iter().enumerate() {
            let col = index % 2;
            let row = index / 2;
            let x = right_x + 18.0 * scale + col as f32 * (right_w * 0.5 - 8.0 * scale);
            let y = top + 100.0 * scale + row as f32 * 112.0 * scale;
            panel(
                x,
                y,
                right_w * 0.5 - 28.0 * scale,
                94.0 * scale,
                mq::Color::new(0.36, 0.78, 0.80, 1.0),
            );
            mq::draw_text(
                *label,
                x + 14.0 * scale,
                y + 26.0 * scale,
                10.5 * scale,
                mq::Color::new(0.58, 0.72, 0.82, 1.0),
            );
            draw_text_clipped(
                value,
                x + 14.0 * scale,
                y + 62.0 * scale,
                22.0 * scale,
                mq::WHITE,
                right_w * 0.5 - 52.0 * scale,
            );
        }
        let goal = summary.next_goal();
        draw_text_clipped(
            &format!("СЛЕДУЮЩАЯ ЦЕЛЬ  {goal}"),
            right_x + 22.0 * scale,
            top + right_h - 22.0 * scale,
            13.0 * scale,
            mq::Color::new(0.96, 0.79, 0.41, 1.0),
            right_w - 44.0 * scale,
        );
        return;
    }
    if profile_tab == 2 {
        let gold_text = format!("ЗОЛОТО  {}", meta.gold);
        mq::draw_text(
            "МАСТЕРСТВО ОРУЖИЯ",
            right_x + 22.0 * scale,
            top + 78.0 * scale,
            16.0 * scale,
            mq::WHITE,
        );
        mq::draw_text(
            gold_text,
            right_x + right_w - 180.0 * scale,
            top + 78.0 * scale,
            13.0 * scale,
            color(COLOR_COIN),
        );
        progress_bar(
            right_x + 22.0 * scale,
            top + 92.0 * scale,
            right_w - 44.0 * scale,
            7.0 * scale,
            summary.weapon_percent() as f32 / 100.0,
            mq::Color::new(0.96, 0.74, 0.32, 1.0),
        );
        for (index, kind) in WeaponKind::ALL.iter().enumerate() {
            let col = index % 2;
            let row = index / 2;
            let x = right_x + 22.0 * scale + col as f32 * (right_w * 0.5 - 12.0 * scale);
            let y = top + 122.0 * scale + row as f32 * 104.0 * scale;
            let level = meta.weapon_level(*kind);
            panel(
                x,
                y,
                right_w * 0.5 - 38.0 * scale,
                88.0 * scale,
                color(kind.color()),
            );
            draw_weapon_glyph(
                *kind,
                Vec2::new(x + 28.0 * scale, y + 38.0 * scale),
                23.0 * scale,
                color(kind.color()),
            );
            draw_text_clipped(
                kind.name(),
                x + 56.0 * scale,
                y + 30.0 * scale,
                13.0 * scale,
                mq::WHITE,
                right_w * 0.5 - 104.0 * scale,
            );
            mq::draw_text(
                format!("МАСТЕРСТВО  {}/{}", level, WEAPON_MAX_LEVEL),
                x + 56.0 * scale,
                y + 52.0 * scale,
                10.5 * scale,
                mq::Color::new(0.72, 0.81, 0.89, 1.0),
            );
            let cost = meta
                .weapon_upgrade_cost(*kind)
                .map(|c| format!("УЛУЧШИТЬ  {c}"))
                .unwrap_or_else(|| "МАКСИМУМ".to_string());
            mq::draw_text(
                cost,
                x + 56.0 * scale,
                y + 72.0 * scale,
                10.5 * scale,
                if meta
                    .weapon_upgrade_cost(*kind)
                    .is_some_and(|c| meta.gold >= c)
                {
                    color(COLOR_COIN)
                } else {
                    mq::Color::new(0.52, 0.58, 0.66, 1.0)
                },
            );
        }
        mq::draw_text(
            "Клик по записи или клавиша 1–8 — улучшить",
            right_x + 22.0 * scale,
            top + right_h - 16.0 * scale,
            11.0 * scale,
            mq::Color::new(0.54, 0.65, 0.75, 1.0),
        );
        return;
    }
    if profile_tab == 3 {
        let filter = achievement_filter.min(2);
        let filter_names = ["ВСЕ", "ПОЛУЧЕНО", "НЕ ПОЛУЧЕНО"];
        let filter_w = (right_w - 48.0 * scale) / 3.0;
        for (index, label) in filter_names.iter().enumerate() {
            let rect = UiRect {
                x: right_x + 18.0 * scale + index as f32 * (filter_w + 6.0 * scale),
                y: top + 38.0 * scale,
                w: filter_w,
                h: 28.0 * scale,
            };
            draw_action_button(
                rect,
                label,
                mq::Color::new(0.94, 0.76, 0.38, 1.0),
                filter == index,
            );
        }
        let count = Achievement::ALL
            .iter()
            .filter(|a| match filter {
                1 => meta.unlocked(**a),
                2 => !meta.unlocked(**a),
                _ => true,
            })
            .count();
        let selected = codex_selected.min(count.saturating_sub(1));
        let row_top = top + 74.0 * scale;
        let row_h = 28.0 * scale;
        for row in 0..10 {
            let idx = codex_scroll + row;
            if idx >= count {
                break;
            }
            let Some(achievement) = Achievement::ALL
                .iter()
                .copied()
                .filter(|a| match filter {
                    1 => meta.unlocked(*a),
                    2 => !meta.unlocked(*a),
                    _ => true,
                })
                .nth(idx)
            else {
                break;
            };
            let rect = UiRect {
                x: right_x + 18.0 * scale,
                y: row_top + row as f32 * row_h,
                w: right_w - 36.0 * scale,
                h: row_h - 2.0 * scale,
            };
            let unlocked = meta.unlocked(achievement);
            panel(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if unlocked {
                    mq::Color::new(0.38, 0.82, 0.72, 1.0)
                } else {
                    mq::Color::new(0.34, 0.44, 0.58, 1.0)
                },
            );
            if idx == selected {
                mq::draw_rectangle_lines(
                    rect.x + 2.0 * scale,
                    rect.y + 2.0 * scale,
                    rect.w - 4.0 * scale,
                    rect.h - 4.0 * scale,
                    2.0 * scale,
                    mq::Color::new(1.0, 0.82, 0.42, 1.0),
                );
            }
            mq::draw_circle(
                rect.x + 13.0 * scale,
                rect.y + rect.h * 0.5,
                4.0 * scale,
                if unlocked {
                    mq::Color::new(0.43, 0.96, 0.75, 1.0)
                } else {
                    mq::Color::new(0.42, 0.49, 0.60, 1.0)
                },
            );
            draw_text_clipped(
                achievement.name(),
                rect.x + 27.0 * scale,
                rect.y + rect.h * 0.69,
                11.5 * scale,
                if unlocked {
                    mq::WHITE
                } else {
                    mq::Color::new(0.65, 0.73, 0.82, 1.0)
                },
                rect.w - 42.0 * scale,
            );
        }
        if let Some(achievement) = Achievement::ALL
            .iter()
            .copied()
            .filter(|a| match filter {
                1 => meta.unlocked(*a),
                2 => !meta.unlocked(*a),
                _ => true,
            })
            .nth(selected)
        {
            let box_y = top + right_h - 122.0 * scale;
            panel(
                right_x + 18.0 * scale,
                box_y,
                right_w - 36.0 * scale,
                108.0 * scale,
                mq::Color::new(0.88, 0.69, 0.34, 1.0),
            );
            mq::draw_text(
                achievement.name(),
                right_x + 30.0 * scale,
                box_y + 24.0 * scale,
                14.0 * scale,
                mq::WHITE,
            );
            draw_wrapped_text(
                achievement.description(),
                right_x + 30.0 * scale,
                box_y + 48.0 * scale,
                11.5 * scale,
                mq::Color::new(0.76, 0.84, 0.92, 1.0),
                right_w - 60.0 * scale,
                15.0 * scale,
                3,
            );
            mq::draw_text(
                if meta.unlocked(achievement) {
                    "ПОЛУЧЕНО"
                } else {
                    "УСЛОВИЕ НЕ ВЫПОЛНЕНО"
                },
                right_x + 30.0 * scale,
                box_y + 96.0 * scale,
                9.5 * scale,
                if meta.unlocked(achievement) {
                    mq::Color::new(0.42, 0.95, 0.76, 1.0)
                } else {
                    mq::Color::new(0.67, 0.73, 0.82, 1.0)
                },
            );
        }
        mq::draw_text(
            format!(
                "{} / 80 ОТКРЫТО  •  F — ФИЛЬТР  •  ↑/↓ — СПИСОК",
                summary.achievements
            ),
            right_x + 18.0 * scale,
            top + right_h - 4.0 * scale,
            10.5 * scale,
            mq::Color::new(0.55, 0.67, 0.78, 1.0),
        );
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
    draw_menu_background(
        screen,
        if REDUCED_MOTION.load(Ordering::Relaxed) {
            0.0
        } else {
            mq::get_time() as f32
        },
    );
    mq::draw_text(
        "ВЫБОР ГЕРОЯ",
        48.0 * scale,
        74.0 * scale,
        36.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "СОБЕРИТЕ СТРАТЕГИЮ ПЕРЕД ВЫХОДОМ НА АРЕНУ",
        50.0 * scale,
        102.0 * scale,
        13.0 * scale,
        mq::Color::new(0.57, 0.68, 0.79, 1.0),
    );
    let hero = CharacterKind::ALL[selected.min(CharacterKind::ALL.len() - 1)];
    let accent = color(hero.starting_weapon().color());
    panel(
        48.0 * scale,
        142.0 * scale,
        screen.x * 0.45,
        screen.y * 0.42,
        accent,
    );
    draw_hero_icon(
        hero,
        Vec2::new(screen.x * 0.25, screen.y * 0.35),
        116.0 * scale,
        if REDUCED_MOTION.load(Ordering::Relaxed) {
            0.0
        } else {
            mq::get_time() as f32
        },
    );
    mq::draw_text(
        hero.name(),
        screen.x * 0.36,
        screen.y * 0.22,
        29.0 * scale,
        mq::WHITE,
    );
    draw_text_clipped(
        hero.tagline(),
        screen.x * 0.36,
        screen.y * 0.25,
        15.0 * scale,
        mq::Color::new(0.68, 0.77, 0.86, 1.0),
        screen.x * 0.14,
    );
    mq::draw_text(
        format!("СТАРТОВОЕ ОРУЖИЕ  {}", hero.starting_weapon().name()),
        screen.x * 0.36,
        screen.y * 0.30,
        13.0 * scale,
        accent,
    );
    let mut stats = Stats::default();
    hero.apply(&mut stats);
    arena::hero_traits::HeroTrait::for_character(hero).apply(&mut stats);
    mq::draw_text(
        format!("ЗДОРОВЬЕ  {:.0}", stats.max_hp),
        screen.x * 0.36,
        screen.y * 0.35,
        13.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        format!(
            "БРОНЯ  {:.0}    МОЩЬ  {:.0}%",
            stats.armor,
            stats.might * 100.0
        ),
        screen.x * 0.36,
        screen.y * 0.38,
        13.0 * scale,
        mq::Color::new(0.74, 0.82, 0.90, 1.0),
    );
    let tr = arena::hero_traits::HeroTrait::for_character(hero);
    mq::draw_text(
        tr.name,
        screen.x * 0.36,
        screen.y * 0.43,
        14.0 * scale,
        mq::Color::new(0.48, 0.91, 0.82, 1.0),
    );
    draw_text_clipped(
        tr.description,
        screen.x * 0.36,
        screen.y * 0.46,
        12.0 * scale,
        mq::Color::new(0.64, 0.73, 0.82, 1.0),
        screen.x * 0.14,
    );
    let unlocked = hero.is_unlocked(meta);
    if !unlocked {
        mq::draw_text(
            "ГЕРОЙ ЗАКРЫТ",
            screen.x * 0.36,
            screen.y * 0.52,
            12.0 * scale,
            mq::Color::new(1.0, 0.66, 0.34, 1.0),
        );
    }
    let diff_rects = title_difficulty_rects(screen);
    for (index, diff) in Difficulty::ALL.iter().enumerate() {
        let active = *diff == difficulty;
        let tint = match diff {
            Difficulty::Normal => mq::Color::new(0.36, 0.90, 0.76, 1.0),
            Difficulty::Cursed => mq::Color::new(0.97, 0.73, 0.36, 1.0),
            Difficulty::Nightmare => mq::Color::new(0.96, 0.38, 0.42, 1.0),
        };
        draw_action_button(diff_rects[index], diff.name(), tint, active);
    }
    let mr = title_mutator_rect(screen);
    panel(
        mr.x,
        mr.y,
        mr.w,
        mr.h,
        mq::Color::new(0.72, 0.55, 0.92, 1.0),
    );
    mq::draw_text(
        format!("МУТАТОР  {}  [V]", mutator.name()),
        mr.x + 16.0 * scale,
        mr.y + 23.0 * scale,
        14.0 * scale,
        mq::Color::new(0.91, 0.82, 1.0, 1.0),
    );
    draw_text_clipped(
        mutator.description(),
        mr.x + 16.0 * scale,
        mr.y + 43.0 * scale,
        11.5 * scale,
        mq::Color::new(0.68, 0.70, 0.83, 1.0),
        mr.w - 32.0 * scale,
    );
    let day = current_utc_day_key();
    let (daily_hero, daily_diff, _) = Game::daily_params(day);
    let daily_state = if meta.last_daily_day == day {
        "НАГРАДА ПОЛУЧЕНА"
    } else {
        "+150 ЗОЛОТА ЗА ПОБЕДУ"
    };
    mq::draw_text(
        format!(
            "ЕЖЕДНЕВНЫЙ ЗАБЕГ  {}  •  {}  •  {}",
            daily_hero.name(),
            daily_diff.name(),
            daily_state
        ),
        screen.x * 0.58,
        screen.y * 0.62,
        11.5 * scale,
        color(COLOR_COIN),
    );
    let cards = hero_card_rects(screen);
    for (index, character) in CharacterKind::ALL.iter().enumerate() {
        let rect = cards[index];
        let active = index == selected;
        let open = character.is_unlocked(meta);
        let tint = if active {
            accent
        } else if open {
            mq::Color::new(0.32, 0.52, 0.63, 1.0)
        } else {
            mq::Color::new(0.28, 0.30, 0.36, 1.0)
        };
        panel(rect.x, rect.y, rect.w, rect.h, tint);
        if active {
            mq::draw_rectangle(rect.x, rect.y, 5.0 * scale, rect.h, accent);
        }
        draw_hero_icon(
            *character,
            Vec2::new(rect.x + rect.w - 24.0 * scale, rect.y + 26.0 * scale),
            18.0 * scale,
            if REDUCED_MOTION.load(Ordering::Relaxed) {
                0.0
            } else {
                mq::get_time() as f32 + index as f32
            },
        );
        draw_text_clipped(
            &format!("{}  {}", index + 1, character.name()),
            rect.x + 12.0 * scale,
            rect.y + 25.0 * scale,
            14.0 * scale,
            if open { mq::WHITE } else { tint },
            rect.w - 44.0 * scale,
        );
        draw_text_clipped(
            character.tagline(),
            rect.x + 12.0 * scale,
            rect.y + 47.0 * scale,
            10.5 * scale,
            mq::Color::new(0.62, 0.71, 0.80, 1.0),
            rect.w - 24.0 * scale,
        );
        mq::draw_text(
            if open { "ОТКРЫТ" } else { "ЗАКРЫТ" },
            rect.x + 12.0 * scale,
            rect.y + rect.h - 14.0 * scale,
            10.5 * scale,
            if open {
                mq::Color::new(0.40, 0.90, 0.74, 1.0)
            } else {
                mq::Color::new(0.94, 0.66, 0.36, 1.0)
            },
        );
    }
    let actions = title_action_rects(screen);
    let labels = ["В БОЙ", "ЭКИПИРОВКА", "НАЗАД"];
    for i in 0..3 {
        draw_action_button(
            actions[i],
            labels[i],
            if i == 0 {
                accent
            } else {
                mq::Color::new(0.44, 0.68, 0.86, 1.0)
            },
            false,
        );
    }
    mq::draw_text("1–7 / клик — герой     Q/E — сложность     V — мутатор     D — ежедневно     C — продолжить     Esc — назад",48.0*scale,screen.y-20.0*scale,11.0*scale,mq::Color::new(0.50,0.59,0.69,1.0));
}

fn draw_loadout(
    meta: &MetaProgress,
    selected: usize,
    slot: usize,
    page: usize,
    gear_cursor: usize,
    filter: usize,
    screen: mq::Vec2,
) {
    let scale = ui_scale(screen);
    draw_menu_background(
        screen,
        if REDUCED_MOTION.load(Ordering::Relaxed) {
            0.0
        } else {
            mq::get_time() as f32
        },
    );
    mq::draw_text(
        "ЭКИПИРОВКА",
        48.0 * scale,
        70.0 * scale,
        34.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "ПРЕДБОЕВОЙ КОМПЛЕКТ  /  СОХРАНЯЕТСЯ ДЛЯ КАЖДОГО ГЕРОЯ",
        50.0 * scale,
        98.0 * scale,
        11.0 * scale,
        mq::Color::new(0.56, 0.68, 0.79, 1.0),
    );
    for (index, character) in CharacterKind::ALL.iter().enumerate() {
        let rect = loadout_hero_rects(screen)[index];
        let active = index == selected;
        let unlocked = character.is_unlocked(meta);
        let tint = color(character.starting_weapon().color());
        panel(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active {
                tint
            } else {
                mq::Color::new(0.30, 0.43, 0.55, 1.0)
            },
        );
        if active {
            mq::draw_rectangle(rect.x, rect.y, 4.0 * scale, rect.h, tint);
        }
        draw_hero_icon(
            *character,
            Vec2::new(rect.x + 22.0 * scale, rect.y + rect.h * 0.5),
            15.0 * scale,
            if REDUCED_MOTION.load(Ordering::Relaxed) {
                0.0
            } else {
                mq::get_time() as f32 + index as f32
            },
        );
        draw_text_clipped(
            character.name(),
            rect.x + 42.0 * scale,
            rect.y + rect.h * 0.68,
            12.0 * scale,
            if unlocked {
                mq::WHITE
            } else {
                mq::Color::new(0.46, 0.53, 0.62, 1.0)
            },
            rect.w - 48.0 * scale,
        );
        if !unlocked {
            mq::draw_circle(
                rect.x + rect.w - 12.0 * scale,
                rect.y + rect.h * 0.5,
                3.0 * scale,
                mq::Color::new(0.96, 0.60, 0.34, 1.0),
            );
        }
    }
    let character = CharacterKind::ALL[selected.min(CharacterKind::ALL.len() - 1)];
    let left = screen.x * 0.04;
    let top = screen.y * 0.225;
    let width = screen.x * 0.25;
    let height = screen.y * 0.59;
    panel(
        left,
        top,
        width,
        height,
        color(character.starting_weapon().color()),
    );
    let slots = meta.loadout(character);
    let time = if REDUCED_MOTION.load(Ordering::Relaxed) {
        0.0
    } else {
        mq::get_time() as f32
    };
    let center = Vec2::new(left + width * 0.5, top + 62.0 * scale);
    draw_hero_icon(character, center, 52.0 * scale, time);
    for (index, item) in slots.iter().enumerate() {
        if let Some(item) = item {
            let offset = if index == 0 { -42.0 } else { 42.0 };
            draw_gear_preview(
                *item,
                center + Vec2::new(offset * scale, -8.0 * scale),
                14.0 * scale,
                time + index as f32 * 0.5,
            );
        }
    }
    let name = character.name();
    let m = mq::measure_text(name, None, (21.0 * scale) as u16, 1.0).width;
    mq::draw_text(
        name,
        left + (width - m) * 0.5,
        top + 122.0 * scale,
        21.0 * scale,
        mq::WHITE,
    );
    let slot_rects = loadout_slot_rects(screen);
    for index in 0..2 {
        let rect = slot_rects[index];
        let active = index == slot;
        panel(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            mq::Color::new(0.40, 0.87, 0.80, 1.0),
        );
        if active {
            mq::draw_rectangle(
                rect.x,
                rect.y,
                4.0 * scale,
                rect.h,
                mq::Color::new(0.42, 0.94, 0.82, 1.0),
            );
        }
        let item = slots[index];
        if let Some(item) = item {
            draw_gear_preview(
                item,
                Vec2::new(rect.x + 22.0 * scale, rect.y + rect.h * 0.5),
                11.0 * scale,
                time,
            );
        }
        draw_text_clipped(
            &format!(
                "СЛОТ {}  {}",
                index + 1,
                item.map(GearKind::name).unwrap_or("ПУСТО")
            ),
            rect.x + 42.0 * scale,
            rect.y + rect.h * 0.63,
            11.5 * scale,
            mq::WHITE,
            rect.w - 50.0 * scale,
        );
        mq::draw_text(
            if active {
                "ВЫБРАН"
            } else {
                "КЛИК / Q-E"
            },
            rect.x + 12.0 * scale,
            rect.y + rect.h - 7.0 * scale,
            8.5 * scale,
            mq::Color::new(0.58, 0.76, 0.80, 1.0),
        );
    }
    let candidate = loadout_filtered_item(meta, character, filter, page, gear_cursor.min(19))
        .filter(|item| meta.is_gear_discovered(*item))
        .filter(|item| slots[1 - slot.min(1)] != Some(*item));
    let equipped = loadout_stats(meta, character, slots);
    let mut preview_slots = slots;
    if let Some(item) = candidate {
        preview_slots[slot.min(1)] = Some(item);
    }
    let preview = loadout_stats(meta, character, preview_slots);
    mq::draw_text(
        "СРАВНЕНИЕ ХАРАКТЕРИСТИК",
        left + 16.0 * scale,
        top + height - 148.0 * scale,
        11.0 * scale,
        mq::Color::new(0.62, 0.75, 0.85, 1.0),
    );
    let rows = [
        ("ЗДОРОВЬЕ", equipped.max_hp, preview.max_hp),
        ("БРОНЯ", equipped.armor, preview.armor),
        ("СКОРОСТЬ", equipped.move_speed, preview.move_speed),
        ("МОЩЬ", equipped.might * 100.0, preview.might * 100.0),
        ("ПЛОЩАДЬ", equipped.area * 100.0, preview.area * 100.0),
        (
            "КРИТ",
            equipped.crit_chance * 100.0,
            preview.crit_chance * 100.0,
        ),
    ];
    for (index, (label, current, next)) in rows.iter().enumerate() {
        let delta = next - current;
        let y = top + height - (123.0 - index as f32 * 18.0) * scale;
        mq::draw_text(
            *label,
            left + 16.0 * scale,
            y,
            9.5 * scale,
            mq::Color::new(0.55, 0.65, 0.75, 1.0),
        );
        mq::draw_text(
            format!("{:.0}  →  {:.0}", current, next),
            left + width * 0.48,
            y,
            10.5 * scale,
            if delta > 0.01 {
                mq::Color::new(0.40, 0.94, 0.74, 1.0)
            } else if delta < -0.01 {
                mq::Color::new(0.98, 0.59, 0.48, 1.0)
            } else {
                mq::Color::new(0.78, 0.84, 0.91, 1.0)
            },
        );
    }
    let total = loadout_filtered_count(meta, character, filter);
    let pages = loadout_page_count(meta, character, filter);
    let active_page = page.min(pages - 1);
    mq::draw_text(
        format!("КАТАЛОГ  {} ПРЕДМЕТОВ", total),
        screen.x * 0.31,
        screen.y * 0.205,
        14.0 * scale,
        mq::Color::new(0.75, 0.84, 0.92, 1.0),
    );
    for (index, label) in ["ВСЕ", "ОТКРЫТЫЕ", "НАДЕТО"].iter().enumerate() {
        let rect = loadout_filter_rects(screen)[index];
        draw_action_button(
            rect,
            label,
            mq::Color::new(0.46, 0.82, 0.94, 1.0),
            filter == index,
        );
    }
    let pages_rects = loadout_page_rects(screen);
    for (index, rect) in pages_rects.iter().copied().enumerate() {
        let active = active_page == index;
        let enabled = index < pages;
        draw_action_button(
            rect,
            if index == 0 { "СТР. 1" } else { "СТР. 2" },
            mq::Color::new(0.48, 0.77, 0.95, 1.0),
            active || !enabled,
        );
        if !enabled {
            mq::draw_rectangle(rect.x, rect.y, rect.w, rect.h, fade(mq::BLACK, 0.42));
        }
    }
    let gear_grid = loadout_gear_rects(screen);
    let local_count = total.saturating_sub(active_page * 20).min(20);
    for (index, rect) in gear_grid.iter().enumerate() {
        let maybe_item = loadout_filtered_item(meta, character, filter, active_page, index);
        if let Some(item) = maybe_item {
            let discovered = meta.is_gear_discovered(item);
            let equipped_item = slots.contains(&Some(item));
            let active = index == gear_cursor && index < local_count;
            let accent = if equipped_item {
                mq::Color::new(0.42, 0.91, 0.72, 1.0)
            } else if discovered {
                mq::Color::new(0.46, 0.76, 0.96, 1.0)
            } else {
                mq::Color::new(0.32, 0.40, 0.52, 1.0)
            };
            panel(rect.x, rect.y, rect.w, rect.h, accent);
            if active {
                mq::draw_rectangle_lines(
                    rect.x + 2.0 * scale,
                    rect.y + 2.0 * scale,
                    rect.w - 4.0 * scale,
                    rect.h - 4.0 * scale,
                    2.4 * scale,
                    mq::Color::new(1.0, 0.83, 0.42, 1.0),
                );
            }
            draw_gear_preview(
                item,
                Vec2::new(rect.x + 26.0 * scale, rect.y + 30.0 * scale),
                17.0 * scale,
                time + index as f32 * 0.08,
            );
            let status = if !discovered {
                "ЗАКРЫТО"
            } else if equipped_item {
                "НАДЕТО"
            } else {
                "ДОСТУПНО"
            };
            mq::draw_text(
                status,
                rect.x + 52.0 * scale,
                rect.y + 18.0 * scale,
                8.5 * scale,
                accent,
            );
            draw_text_clipped(
                item.name(),
                rect.x + 52.0 * scale,
                rect.y + 38.0 * scale,
                12.0 * scale,
                if discovered {
                    mq::WHITE
                } else {
                    mq::Color::new(0.51, 0.58, 0.67, 1.0)
                },
                rect.w - 62.0 * scale,
            );
            draw_wrapped_text(
                if discovered {
                    item.description()
                } else {
                    "Откройте предмет во время забега."
                },
                rect.x + 12.0 * scale,
                rect.y + 61.0 * scale,
                9.5 * scale,
                mq::Color::new(0.66, 0.75, 0.84, 1.0),
                rect.w - 24.0 * scale,
                12.0 * scale,
                3,
            );
            mq::draw_text(
                "СТАРТОВЫЙ ТИР: ОБЫЧНЫЙ",
                rect.x + 12.0 * scale,
                rect.y + rect.h - 7.0 * scale,
                8.0 * scale,
                mq::Color::new(0.74, 0.69, 0.52, 1.0),
            );
        } else {
            panel(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                mq::Color::new(0.24, 0.30, 0.39, 1.0),
            );
            mq::draw_text(
                "—",
                rect.x + rect.w * 0.5,
                rect.y + rect.h * 0.55,
                18.0 * scale,
                mq::Color::new(0.48, 0.56, 0.65, 1.0),
            );
        }
    }
    draw_action_button(
        loadout_start_rect(screen),
        "В БОЙ",
        mq::Color::new(0.36, 0.92, 0.82, 1.0),
        pointer_hover(loadout_start_rect(screen)),
    );
    mq::draw_text("1–7 — герой  •  Q/E — слот  •  ↑/↓/←/→ — предмет  •  Enter — надеть  •  Backspace — снять  •  V — фильтр  •  Tab — страница  •  Esc — назад",screen.x*0.12,screen.y-14.0*scale,10.5*scale,mq::Color::new(0.51,0.62,0.74,1.0));
}

fn draw_meta_shop(meta: &MetaProgress, message: &str, selected: usize, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    draw_menu_background(
        screen,
        if REDUCED_MOTION.load(Ordering::Relaxed) {
            0.0
        } else {
            mq::get_time() as f32
        },
    );
    mq::draw_text(
        "МАСТЕРСКАЯ",
        screen.x * 0.08,
        screen.y * 0.095,
        36.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "ПОСТОЯННЫЕ УЛУЧШЕНИЯ  /  ПОКУПКА ЗА ЗОЛОТО",
        screen.x * 0.082,
        screen.y * 0.125,
        12.0 * scale,
        mq::Color::new(0.58, 0.70, 0.80, 1.0),
    );
    let gold = format!("ЗОЛОТО  {}", meta.gold);
    let gold_w = mq::measure_text(&gold, None, (19.0 * scale) as u16, 1.0).width;
    mq::draw_text(
        gold,
        screen.x * 0.90 - gold_w,
        screen.y * 0.105,
        19.0 * scale,
        color(COLOR_COIN),
    );
    let rows = meta_shop_row_rects(screen);
    for (index, upgrade) in MetaUpgrade::ALL.iter().enumerate() {
        let rect = rows[index];
        let level = meta.level(*upgrade);
        let maxed = meta.maxed(*upgrade);
        let cost = meta.next_cost(*upgrade);
        let affordable = cost.is_some_and(|price| meta.gold >= price);
        let active = index == selected || pointer_hover(rect);
        let accent = if maxed {
            mq::Color::new(0.46, 0.80, 0.70, 1.0)
        } else if affordable {
            mq::Color::new(0.95, 0.78, 0.37, 1.0)
        } else {
            mq::Color::new(0.47, 0.55, 0.66, 1.0)
        };
        panel(rect.x, rect.y, rect.w, rect.h, accent);
        if active {
            mq::draw_rectangle_lines(
                rect.x + 2.0 * scale,
                rect.y + 2.0 * scale,
                rect.w - 4.0 * scale,
                rect.h - 4.0 * scale,
                2.0 * scale,
                mq::Color::new(0.44, 0.94, 0.86, 1.0),
            );
        }
        mq::draw_text(
            format!("{:02}", index + 1),
            rect.x + 14.0 * scale,
            rect.y + 27.0 * scale,
            12.0 * scale,
            accent,
        );
        draw_text_clipped(
            upgrade.name(),
            rect.x + 46.0 * scale,
            rect.y + 27.0 * scale,
            15.0 * scale,
            mq::WHITE,
            rect.w * 0.53,
        );
        draw_wrapped_text(
            upgrade.description(),
            rect.x + 46.0 * scale,
            rect.y + 49.0 * scale,
            10.5 * scale,
            mq::Color::new(0.63, 0.72, 0.82, 1.0),
            rect.w * 0.52,
            13.0 * scale,
            2,
        );
        let pips = MetaUpgrade::MAX_LEVEL;
        let pip_x = rect.x + rect.w * 0.61;
        for pip in 0..pips {
            let px = pip_x + pip as f32 * 14.0 * scale;
            mq::draw_rectangle(
                px,
                rect.y + 19.0 * scale,
                9.0 * scale,
                17.0 * scale,
                if pip < level {
                    accent
                } else {
                    mq::Color::new(0.18, 0.23, 0.31, 1.0)
                },
            );
        }
        let group = if index < 4 {
            "БОЕВЫЕ ПАРАМЕТРЫ"
        } else {
            "РЕСУРСЫ И ЭКОНОМИКА"
        };
        let group_color = if index < 4 {
            mq::Color::new(0.42, 0.75, 0.96, 1.0)
        } else {
            mq::Color::new(0.97, 0.76, 0.36, 1.0)
        };
        mq::draw_text(
            group,
            rect.x + rect.w - 174.0 * scale,
            rect.y + 14.0 * scale,
            8.5 * scale,
            group_color,
        );
        let price = cost
            .map(|v| format!("{} ЗОЛ.", v))
            .unwrap_or_else(|| "МАКС".to_string());
        let price_color = if maxed {
            mq::Color::new(0.50, 0.84, 0.70, 1.0)
        } else if affordable {
            color(COLOR_COIN)
        } else {
            mq::Color::new(0.69, 0.48, 0.44, 1.0)
        };
        let m = mq::measure_text(&price, None, (13.0 * scale) as u16, 1.0);
        mq::draw_text(
            price,
            rect.x + rect.w - m.width - 14.0 * scale,
            rect.y + rect.h - 13.0 * scale,
            13.0 * scale,
            price_color,
        );
        if !maxed && !affordable {
            mq::draw_text(
                format!("НЕ ХВАТАЕТ {}", cost.unwrap_or(0).saturating_sub(meta.gold)),
                rect.x + rect.w * 0.61,
                rect.y + rect.h - 13.0 * scale,
                9.0 * scale,
                mq::Color::new(0.84, 0.58, 0.50, 1.0),
            );
        } else if maxed {
            mq::draw_text(
                "ПОЛНОСТЬЮ УЛУЧШЕНО",
                rect.x + rect.w * 0.61,
                rect.y + rect.h - 13.0 * scale,
                9.0 * scale,
                mq::Color::new(0.48, 0.85, 0.72, 1.0),
            );
        } else {
            mq::draw_text(
                format!("УРОВЕНЬ {}/{}", level, MetaUpgrade::MAX_LEVEL),
                rect.x + rect.w * 0.61,
                rect.y + rect.h - 13.0 * scale,
                9.0 * scale,
                mq::Color::new(0.60, 0.70, 0.80, 1.0),
            );
        }
    }
    let back = meta_shop_back_rect(screen);
    draw_action_button(
        back,
        "НАЗАД",
        mq::Color::new(0.40, 0.86, 0.82, 1.0),
        pointer_hover(back),
    );
    if !message.is_empty() {
        draw_text_clipped(
            message,
            screen.x * 0.28,
            screen.y * 0.895,
            12.0 * scale,
            color(COLOR_COIN),
            screen.x * 0.44,
        );
    }
    mq::draw_text(
        "↑/↓ — выбор   Enter — купить   Клик — выбрать   Esc / Tab — назад",
        screen.x * 0.30,
        screen.y * 0.96,
        11.0 * scale,
        mq::Color::new(0.52, 0.62, 0.73, 1.0),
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
    let id = biome.kind.index();
    let width = screen.x;
    let height = screen.y;
    let count = match quality {
        arena::visual::Quality::Low => 14,
        arena::visual::Quality::Medium => 26,
        arena::visual::Quality::High => 40,
        arena::visual::Quality::Ultra => 56,
    };
    let accent = color(biome.accent);
    for i in 0..count {
        let n = i as f32;
        let depth = 0.35 + (n % 4.0) * 0.16;
        let x = (n * 173.0 + time * (8.0 + depth * 18.0) + (time * 0.7 + n).sin() * 13.0) % width;
        let y = (n * 71.0 + time * (13.0 + depth * 20.0)) % height;
        let p = Vec2::new(x, y);
        match id {
            0 | 8 | 27 => {
                mq::draw_circle(
                    x,
                    y,
                    1.1 + depth * 1.2,
                    fade(mq::Color::new(1.0, 0.42, 0.12, 1.0), 0.22 + depth * 0.24),
                );
            }
            1 | 13 | 17 => {
                mq::draw_circle(x, y, 1.3 + depth, fade(accent, 0.18 + depth * 0.20));
                mq::draw_circle_lines(x, y, 2.2 + depth, 0.8, fade(accent, 0.25));
            }
            2 | 19 | 22 | 28 => {
                mq::draw_circle(
                    x,
                    y,
                    1.1 + depth * 1.2,
                    fade(mq::Color::new(0.82, 0.95, 1.0, 1.0), 0.22 + depth * 0.24),
                );
            }
            3 | 11 | 23 => {
                let a = n * 2.3 + time * 0.25;
                let d = Vec2::from_angle(a);
                mq::draw_circle(
                    x + d.x * depth * 8.0,
                    y + d.y * depth * 8.0,
                    1.3 + depth,
                    fade(accent, 0.18),
                );
            }
            4 | 14 | 16 => {
                mq::draw_circle_lines(
                    x,
                    y,
                    2.0 + depth * 2.0,
                    0.9,
                    fade(accent, 0.20 + depth * 0.16),
                );
            }
            5 | 10 | 25 => {
                let r = 2.0 + depth * 2.2;
                mq::draw_circle(
                    x,
                    y,
                    r,
                    fade(mq::Color::new(1.0, 0.74, 0.38, 1.0), 0.18 + depth * 0.20),
                );
                mq::draw_circle(x, y, r * 0.42, fade(mq::WHITE, 0.30));
            }
            6 => {
                let a = n * 1.9 + time * 0.1;
                let d = Vec2::from_angle(a);
                draw_art_segment(
                    p - d * 4.0,
                    p + d * 4.0,
                    1.4,
                    fade(accent, 0.18),
                    fade(mq::WHITE, 0.25),
                );
            }
            7 | 20 | 21 => {
                glow_line(
                    p,
                    p + Vec2::new(-4.0 * depth, 18.0 * depth),
                    fade(mq::Color::new(0.65, 0.82, 1.0, 1.0), 0.18 + depth * 0.16),
                    1.0,
                );
            }
            9 | 12 | 15 => {
                let a = n * 0.6 + time * 0.18;
                let d = Vec2::from_angle(a);
                mq::draw_circle_lines(x, y, 2.2 + depth * 2.0, 0.9, fade(accent, 0.2));
                glow_line(p, p + d * (8.0 * depth), fade(accent, 0.25), 0.8);
            }
            18 => {
                let a = n * 0.9 + time * 0.05;
                let d = Vec2::from_angle(a);
                mq::draw_circle(x + d.x * 10.0, y + d.y * 5.0, 1.2, fade(accent, 0.2));
            }
            24 => {
                mq::draw_circle_lines(x, y, 2.0 + depth, 0.8, fade(accent, 0.18));
            }
            26 => {
                let a = time * 0.22 + n;
                let d = Vec2::from_angle(a);
                glow_line(p, p + d * (12.0 * depth), fade(accent, 0.20), 1.0);
            }
            29 => {
                mq::draw_circle(
                    x,
                    y,
                    1.2 + depth,
                    fade(mq::Color::new(0.5, 0.82, 1.0, 1.0), 0.24),
                );
            }
            _ => {
                mq::draw_circle(x, y, 1.5, fade(accent, 0.18));
            }
        }
    }
    if id == 7 || id == 20 || id == 21 || id == 29 {
        let flash = (time * 0.83).sin().powi(24);
        if flash > 0.02 {
            mq::draw_rectangle(0.0, 0.0, width, height, fade(mq::WHITE, flash * 0.07));
        }
    }
}

fn draw_ui_frame_v9(screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let margin = 10.0 * scale;
    let accent = mq::Color::new(0.31, 0.88, 0.82, 1.0);
    mq::draw_rectangle_lines(
        margin,
        margin,
        screen.x - 2.0 * margin,
        screen.y - 2.0 * margin,
        1.0,
        fade(accent, 0.14),
    );
    let corner = 24.0 * scale;
    for (x, y, sx, sy) in [
        (margin, margin, 1.0, 1.0),
        (screen.x - margin, margin, -1.0, 1.0),
        (margin, screen.y - margin, 1.0, -1.0),
        (screen.x - margin, screen.y - margin, -1.0, -1.0),
    ] {
        mq::draw_line(x, y, x + corner * sx, y, 2.0 * scale, fade(accent, 0.72));
        mq::draw_line(x, y, x, y + corner * sy, 2.0 * scale, fade(accent, 0.72));
        mq::draw_circle(
            x + corner * 0.52 * sx,
            y + corner * 0.52 * sy,
            1.6 * scale,
            fade(mq::WHITE, 0.62),
        );
    }
    mq::draw_rectangle(
        margin + 34.0 * scale,
        margin - 1.0 * scale,
        132.0 * scale,
        2.0 * scale,
        fade(accent, 0.68),
    );
    mq::draw_text(
        "ARENA SURVIVOR  /  V10",
        margin + 38.0 * scale,
        margin + 17.0 * scale,
        10.0 * scale,
        fade(mq::WHITE, 0.56),
    );
    mq::draw_text(
        "F1  ·  СПРАВКА",
        screen.x - margin - 122.0 * scale,
        screen.y - margin + 16.0 * scale,
        10.0 * scale,
        fade(mq::WHITE, 0.36),
    );
}

#[allow(clippy::too_many_arguments)] // all screen state is passed explicitly
fn draw_splash(screen: mq::Vec2, elapsed: f32, has_save: bool) {
    let motion = if REDUCED_MOTION.load(Ordering::Relaxed) {
        MotionPreference::Reduced
    } else {
        MotionPreference::Full
    };
    let t = elapsed * motion.amount();
    mq::clear_background(mq::Color::new(0.015, 0.022, 0.036, 1.0));
    draw_background_stars(screen);
    let cx = screen.x * 0.5;
    let cy = screen.y * 0.44;
    for i in 0..4 {
        let r = (80.0 + i as f32 * 46.0) * (1.0 + (t * 1.5).sin() * 0.02);
        mq::draw_circle_lines(
            cx,
            cy,
            r,
            1.4,
            fade(
                mq::Color::new(0.30, 0.87, 0.80, 1.0),
                0.22 - i as f32 * 0.035,
            ),
        );
    }
    mq::draw_text("ARENA SURVIVOR", cx - 285.0, cy + 10.0, 52.0, mq::WHITE);
    mq::draw_text(
        "DOMINION  /  9.1.0",
        cx - 126.0,
        cy + 48.0,
        16.0,
        mq::Color::new(0.40, 0.91, 0.82, 1.0),
    );
    let progress = (elapsed / 1.05).clamp(0.0, 1.0);
    progress_bar(
        cx - 160.0,
        cy + 112.0,
        320.0,
        5.0,
        progress,
        mq::Color::new(0.34, 0.92, 0.82, 1.0),
    );
    mq::draw_text(
        if has_save {
            "ВОССТАНОВЛЕНИЕ ПРОФИЛЯ…"
        } else {
            "ПОДГОТОВКА НОВОГО ПРОФИЛЯ…"
        },
        cx - 105.0,
        cy + 145.0,
        12.0,
        mq::Color::new(0.58, 0.68, 0.78, 1.0),
    );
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
    achievement_filter: usize,
    codex_entries: &[CodexEntryView],
    checkpoint_available: bool,
    screen_size: mq::Vec2,
) {
    match screen {
        Screen::Splash { elapsed, has_save } => draw_splash(screen_size, *elapsed, *has_save),
        Screen::MainMenu { selected } => {
            draw_main_menu(meta, *selected, checkpoint_available, screen_size)
        }
        Screen::Title {
            selected,
            difficulty,
        } => draw_title(meta, *selected, *difficulty, saved_mutator, screen_size),
        Screen::MetaShop {
            message, selected, ..
        } => draw_meta_shop(meta, message, *selected, screen_size),
        Screen::ConfirmPurchase { upgrade, selected } => draw_confirm_dialog(
            screen_size,
            "ПОДТВЕРДИТЬ ПОКУПКУ",
            &format!(
                "{} — {}. Стоимость: {} золота.",
                upgrade.name(),
                upgrade.description(),
                meta.next_cost(*upgrade).unwrap_or(0)
            ),
            *selected,
        ),
        Screen::Loadout {
            selected,
            slot,
            page,
            gear_cursor,
            filter,
            ..
        } => draw_loadout(
            meta,
            *selected,
            *slot,
            *page,
            *gear_cursor,
            *filter,
            screen_size,
        ),
        Screen::Profile { .. } => draw_profile(
            meta,
            profile_tab,
            codex_tab,
            codex_selected,
            codex_scroll,
            achievement_filter,
            codex_entries,
            screen_size,
        ),
        Screen::Settings {
            selected, draft, ..
        } => draw_settings_screen(*draft, *selected, screen_size, false),
        Screen::ConfirmExit { selected } => draw_confirm_dialog(
            screen_size,
            "ВЫХОД ИЗ ИГРЫ",
            "Закрыть Arena Survivor? Несохранённые изменения настроек будут отменены.",
            *selected,
        ),
        Screen::ConfirmLeaveRun { selected, .. } => draw_confirm_dialog(
            screen_size,
            "ЗАВЕРШИТЬ ЗАБЕГ?",
            "Текущий забег будет завершён, заработанное золото будет зачислено в профиль.",
            *selected,
        ),
    }
    if !matches!(screen, Screen::Splash { .. }) {
        draw_ui_frame_v9(screen_size);
    }
}

fn draw_settings_screen(draft: SettingsDraft, selected: usize, screen: mq::Vec2, overlay: bool) {
    let scale = ui_scale(screen);
    if overlay {
        mq::draw_rectangle(
            0.0,
            0.0,
            screen.x,
            screen.y,
            mq::Color::new(0.008, 0.012, 0.025, 0.88),
        );
    } else {
        draw_menu_background(
            screen,
            if REDUCED_MOTION.load(Ordering::Relaxed) {
                0.0
            } else {
                mq::get_time() as f32
            },
        );
    }
    let width = screen.x * 0.62;
    let x = (screen.x - width) * 0.5;
    let top = screen.y * 0.14;
    panel(
        x,
        top,
        width,
        screen.y * 0.76,
        mq::Color::new(0.35, 0.82, 0.80, 1.0),
    );
    mq::draw_text(
        "НАСТРОЙКИ",
        x + 28.0 * scale,
        top + 42.0 * scale,
        34.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "ИЗОБРАЖЕНИЕ  •  ЗВУК  •  УДОБСТВО",
        x + 30.0 * scale,
        top + 68.0 * scale,
        12.0 * scale,
        mq::Color::new(0.58, 0.70, 0.80, 1.0),
    );
    let rows = settings_rects(screen);
    let resolution =
        ["1920 × 1080", "2560 × 1440", "3840 × 2160"][draft.resolution_index.min(2) as usize];
    let entries = [
        (
            "МУЗЫКА",
            if draft.music_enabled {
                "ВКЛЮЧЕНА"
            } else {
                "ВЫКЛЮЧЕНА"
            },
        ),
        (
            "ЗВУКОВЫЕ ЭФФЕКТЫ",
            if draft.muted {
                "ВЫКЛЮЧЕНЫ"
            } else {
                "ВКЛЮЧЕНЫ"
            },
        ),
        (
            "КАЧЕСТВО ГРАФИКИ",
            arena::visual::Quality::from_index(draft.quality as usize).label(),
        ),
        (
            "ПОЛНЫЙ ЭКРАН",
            if draft.fullscreen {
                "ВКЛЮЧЁН"
            } else {
                "ОКОННЫЙ РЕЖИМ"
            },
        ),
        ("РАЗРЕШЕНИЕ", resolution),
        (
            "ТРЯСКА КАМЕРЫ",
            if draft.camera_shake {
                "ВКЛЮЧЕНА"
            } else {
                "ВЫКЛЮЧЕНА"
            },
        ),
        (
            "УМЕНЬШИТЬ АНИМАЦИИ",
            if draft.reduced_motion {
                "ВКЛЮЧЕНО"
            } else {
                "ВЫКЛЮЧЕНО"
            },
        ),
    ];
    for (i, (label, value)) in entries.iter().enumerate() {
        let r = rows[i];
        let active = i == selected;
        panel(
            r.x,
            r.y,
            r.w,
            r.h,
            if active {
                mq::Color::new(0.38, 0.90, 0.82, 1.0)
            } else {
                mq::Color::new(0.28, 0.42, 0.53, 1.0)
            },
        );
        mq::draw_text(
            *label,
            r.x + 18.0 * scale,
            r.y + 32.0 * scale,
            13.0 * scale,
            mq::Color::new(0.68, 0.77, 0.85, 1.0),
        );
        let m = mq::measure_text(value, None, (15.0 * scale) as u16, 1.0);
        mq::draw_text(
            *value,
            r.x + r.w - m.width - 24.0 * scale,
            r.y + 33.0 * scale,
            15.0 * scale,
            if active {
                mq::WHITE
            } else {
                mq::Color::new(0.42, 0.91, 0.82, 1.0)
            },
        );
    }
    draw_action_button(
        rows[7],
        "ПРИМЕНИТЬ",
        mq::Color::new(0.34, 0.92, 0.80, 1.0),
        selected == 7,
    );
    draw_action_button(
        rows[8],
        "ОТМЕНА",
        mq::Color::new(0.52, 0.68, 0.84, 1.0),
        selected == 8,
    );
    mq::draw_text(
        "↑/↓ или Tab — фокус   ←/→ / Enter — изменить   Esc — отменить   F11 — полный экран",
        x + 28.0 * scale,
        screen.y * 0.92,
        11.0 * scale,
        mq::Color::new(0.54, 0.63, 0.72, 1.0),
    );
    mq::draw_text(
        "Язык интерфейса: Русский   •   Управление: WASD / стрелки, Enter, Space, Esc, Tab",
        x + 28.0 * scale,
        top + screen.y * 0.70,
        10.5 * scale,
        mq::Color::new(0.50, 0.60, 0.70, 1.0),
    );
}

fn draw_run(
    game: &Game,
    screen: mq::Vec2,
    muted: bool,
    quality: arena::visual::Quality,
    target: Option<&mq::RenderTarget>,
    meta: &MetaProgress,
) {
    if let Some(target) = target {
        let mut camera =
            mq::Camera2D::from_display_rect(mq::Rect::new(0.0, 0.0, screen.x, screen.y));
        camera.render_target = Some(target.clone());
        mq::set_camera(&camera);
        draw_run_scene(game, screen, muted, quality, meta);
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
        draw_run_scene(game, screen, muted, quality, meta);
    }
}

fn draw_run_scene(
    game: &Game,
    screen: mq::Vec2,
    muted: bool,
    quality: arena::visual::Quality,
    meta: &MetaProgress,
) {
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
        State::GameOver => draw_end_screen(game, false, meta, screen),
        State::Victory => draw_end_screen(game, true, meta, screen),
        State::Paused => draw_pause_screen(game, screen),
        State::Playing => {}
    }
    if matches!(game.state, State::Playing) {
        draw_crosshair();
    }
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
    let width = 700.0 * scale;
    let height = 470.0 * scale;
    let x = (screen.x - width) * 0.5;
    let y = (screen.y - height) * 0.5;
    std::array::from_fn(|index| UiRect {
        x: x + 24.0 * scale,
        y: y + (182.0 + index as f32 * 62.0) * scale,
        w: width - 48.0 * scale,
        h: 50.0 * scale,
    })
}

fn meta_shop_row_rects(screen: mq::Vec2) -> [UiRect; 10] {
    let scale = ui_scale(screen);
    let left = screen.x * 0.08;
    let top = screen.y * 0.21;
    let width = screen.x * 0.84;
    let gap_x = 18.0 * scale;
    let gap_y = 12.0 * scale;
    let card_w = (width - gap_x) / 2.0;
    let card_h = 88.0 * scale;
    std::array::from_fn(|index| {
        let col = index % 2;
        let row = index / 2;
        UiRect {
            x: left + col as f32 * (card_w + gap_x),
            y: top + row as f32 * (card_h + gap_y),
            w: card_w,
            h: card_h,
        }
    })
}

fn meta_shop_back_rect(screen: mq::Vec2) -> UiRect {
    let scale = ui_scale(screen);
    UiRect {
        x: screen.x * 0.08,
        y: screen.y * 0.875,
        w: 180.0 * scale,
        h: 42.0 * scale,
    }
}

fn level_up_action_rects(screen: mq::Vec2) -> [UiRect; 2] {
    let scale = ui_scale(screen);
    let width = 210.0 * scale;
    let gap = 16.0 * scale;
    let x = (screen.x - width * 2.0 - gap) * 0.5;
    let y = screen.y * 0.72;
    [
        UiRect {
            x,
            y,
            w: width,
            h: 44.0 * scale,
        },
        UiRect {
            x: x + width + gap,
            y,
            w: width,
            h: 44.0 * scale,
        },
    ]
}

fn shop_action_rects(screen: mq::Vec2) -> [UiRect; 2] {
    let scale = ui_scale(screen);
    let width = 260.0 * scale;
    let gap = 18.0 * scale;
    let x = (screen.x - width * 2.0 - gap) * 0.5;
    let y = screen.y * 0.72;
    [
        UiRect {
            x,
            y,
            w: width,
            h: 48.0 * scale,
        },
        UiRect {
            x: x + width + gap,
            y,
            w: width,
            h: 48.0 * scale,
        },
    ]
}

fn intermission_shop_card_rects(screen: mq::Vec2, count: usize) -> [UiRect; 4] {
    let scale = ui_scale(screen);
    let card_width = 220.0 * scale;
    let card_height = 190.0 * scale;
    let gap = 16.0 * scale;
    let count = count.min(4);
    let total = card_width * count as f32 + gap * count.saturating_sub(1) as f32;
    let start_x = (screen.x - total) * 0.5;
    let y = screen.y * 0.36;
    std::array::from_fn(|index| {
        if index < count {
            UiRect {
                x: start_x + index as f32 * (card_width + gap),
                y,
                w: card_width,
                h: card_height,
            }
        } else {
            UiRect {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            }
        }
    })
}

fn level_up_card_rects(screen: mq::Vec2, count: usize) -> [UiRect; 3] {
    let scale = ui_scale(screen);
    let card_width = 280.0 * scale;
    let card_height = 170.0 * scale;
    let gap = 24.0 * scale;
    let count = count.min(3);
    let total = card_width * count as f32 + gap * count.saturating_sub(1) as f32;
    let start_x = (screen.x - total) * 0.5;
    let card_y = screen.y * 0.36;
    std::array::from_fn(|index| {
        if index < count {
            UiRect {
                x: start_x + index as f32 * (card_width + gap),
                y: card_y,
                w: card_width,
                h: card_height,
            }
        } else {
            UiRect {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            }
        }
    })
}

fn end_action_rects(screen: mq::Vec2) -> (UiRect, UiRect, UiRect) {
    let scale = ui_scale(screen);
    let width = 260.0 * scale;
    let height = 52.0 * scale;
    let gap = 16.0 * scale;
    let total = width * 3.0 + gap * 2.0;
    let x = (screen.x - total) * 0.5;
    let y = screen.y * 0.735;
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
    let pointer_over = pointer_hover(rect);
    let state = if pointer_over && mq::is_mouse_button_down(mq::MouseButton::Left) {
        ButtonState::Pressed
    } else if pointer_over {
        ButtonState::Hover
    } else if hot {
        ButtonState::Focused
    } else {
        ButtonState::Normal
    };
    let hover = matches!(
        state,
        ButtonState::Hover | ButtonState::Pressed | ButtonState::Focused
    );
    let base = match state {
        ButtonState::Pressed => mq::Color::new(0.15, 0.31, 0.31, 0.99),
        ButtonState::Hover | ButtonState::Focused => mq::Color::new(0.11, 0.23, 0.25, 0.99),
        ButtonState::Normal | ButtonState::Disabled => mq::Color::new(0.045, 0.070, 0.105, 0.98),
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

fn draw_pause_screen(game: &Game, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.01, 0.02, 0.04, 0.84),
    );
    let width = 740.0 * scale;
    let height = 500.0 * scale;
    let x = (screen.x - width) * 0.5;
    let y = (screen.y - height) * 0.5;
    panel(x, y, width, height, mq::Color::new(0.37, 0.91, 0.82, 1.0));
    mq::draw_text(
        "ПАУЗА",
        x + 30.0 * scale,
        y + 51.0 * scale,
        36.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        "АРЕНА ЗАМОРОЖЕНА  /  ПРОГРЕСС НЕ ОБНОВЛЯЕТСЯ",
        x + 32.0 * scale,
        y + 77.0 * scale,
        11.0 * scale,
        mq::Color::new(0.57, 0.69, 0.79, 1.0),
    );
    let time = format!(
        "{:02}:{:02}",
        game.elapsed as u32 / 60,
        game.elapsed as u32 % 60
    );
    let facts = [
        ("ВОЛНА", format!("{}", game.wave)),
        ("ВРЕМЯ", time),
        ("УБИЙСТВА", format!("{}", game.kills)),
        ("ЗОЛОТО", format!("{}", game.gold_earned())),
    ];
    let card_gap = 10.0 * scale;
    let card_w = (width - 64.0 * scale - card_gap * 3.0) / 4.0;
    for (index, (label, value)) in facts.iter().enumerate() {
        let cx = x + 32.0 * scale + index as f32 * (card_w + card_gap);
        let cy = y + 96.0 * scale;
        panel(
            cx,
            cy,
            card_w,
            66.0 * scale,
            mq::Color::new(0.38, 0.73, 0.79, 1.0),
        );
        mq::draw_text(
            *label,
            cx + 10.0 * scale,
            cy + 21.0 * scale,
            9.0 * scale,
            mq::Color::new(0.63, 0.77, 0.85, 1.0),
        );
        draw_text_clipped(
            value,
            cx + 10.0 * scale,
            cy + 48.0 * scale,
            18.0 * scale,
            mq::WHITE,
            card_w - 20.0 * scale,
        );
    }
    let buttons = pause_action_rects(screen);
    let entries = [
        ("ПРОДОЛЖИТЬ", "Esc / P"),
        ("НАСТРОЙКИ", "Tab"),
        ("В ПРОФИЛЬ", "Q"),
        ("В МЕНЮ", "E"),
    ];
    for (index, (label, key)) in entries.iter().enumerate() {
        let hot = pointer_hover(buttons[index]);
        draw_action_button(
            buttons[index],
            label,
            mq::Color::new(0.36, 0.91, 0.82, 1.0),
            hot,
        );
        mq::draw_text(
            *key,
            buttons[index].x + buttons[index].w - 72.0 * scale,
            buttons[index].y + 32.0 * scale,
            10.5 * scale,
            mq::Color::new(0.54, 0.73, 0.75, 1.0),
        );
    }
    mq::draw_text(
        "Настройки сохраняются отдельно. Выход зачислит золото, но завершит текущий забег.",
        x + 28.0 * scale,
        y + height - 16.0 * scale,
        10.5 * scale,
        mq::Color::new(0.56, 0.65, 0.75, 1.0),
    );
}

fn draw_confirm_dialog(screen: mq::Vec2, title: &str, body: &str, selected: usize) {
    let scale = ui_scale(screen);
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.008, 0.012, 0.022, 0.76),
    );
    let w = 620.0 * scale;
    let h = 290.0 * scale;
    let x = (screen.x - w) * 0.5;
    let y = (screen.y - h) * 0.5;
    panel(x, y, w, h, mq::Color::new(0.92, 0.57, 0.38, 1.0));
    mq::draw_text(
        title,
        x + 32.0 * scale,
        y + 58.0 * scale,
        28.0 * scale,
        mq::WHITE,
    );
    draw_text_clipped(
        body,
        x + 32.0 * scale,
        y + 104.0 * scale,
        15.0 * scale,
        mq::Color::new(0.72, 0.80, 0.88, 1.0),
        w - 64.0 * scale,
    );
    let rects = confirmation_rects(screen);
    draw_action_button(
        rects[0],
        "ПОДТВЕРДИТЬ",
        mq::Color::new(0.92, 0.52, 0.40, 1.0),
        selected == 0,
    );
    draw_action_button(
        rects[1],
        "ОСТАТЬСЯ",
        mq::Color::new(0.40, 0.83, 0.78, 1.0),
        selected == 1,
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

// Thirty authored boss silhouettes. Every index has its own body plan; phases
// alter anatomy and armour geometry rather than applying a hue-only variation.
fn draw_boss_anatomy_v9(
    pos: Vec2,
    r: f32,
    archetype: arena::bosses::BossArchetype,
    time: f32,
    phase: u8,
    accent: mq::Color,
) {
    let id = archetype.index();
    let phase = phase.clamp(1, 3);
    let dark = shade(accent, 0.34, 1.0);
    let mid = shade(accent, 0.72, 1.0);
    let bright = shade(accent, 1.42, 1.0);
    let beat = (time * (1.1 + id as f32 * 0.017)).sin();
    let open = if phase == 1 {
        0.0
    } else if phase == 2 {
        0.42
    } else {
        0.88
    };
    let core = pos - Vec2::new(0.0, r * (0.08 + open * 0.10));
    let side = Vec2::new(-1.0, 0.0);
    match id {
        0 => {
            // Warden — tower-shield sentinel
            draw_art_plate(pos, r * 0.70, 6, 0.0, dark, bright);
            mq::draw_rectangle(pos.x - r * 0.32, pos.y - r * 0.92, r * 0.64, r * 1.72, mid);
            draw_art_plate(
                pos + Vec2::new(-r * 0.70, r * 0.08),
                r * 0.66,
                5,
                -0.22,
                dark,
                bright,
            );
            for s in [-1.0f32, 1.0] {
                let hip = pos + Vec2::new(s * r * 0.34, r * 0.48);
                draw_art_segment(
                    hip,
                    hip + Vec2::new(s * r * 0.08, r * (0.78 + open * 0.18)),
                    r * 0.24,
                    dark,
                    bright,
                );
                let arm = pos + Vec2::new(s * r * 0.48, -r * 0.42);
                draw_art_segment(
                    arm,
                    arm + Vec2::new(s * r * 0.42, r * 0.35),
                    r * 0.27,
                    mid,
                    bright,
                );
            }
            draw_art_plate(
                pos - Vec2::new(0.0, r * 0.90),
                r * 0.30,
                5,
                0.0,
                mid,
                bright,
            );
        }
        1 => {
            // Ravager — forward-leaning cleaver beast
            mq::draw_ellipse(
                pos.x + r * 0.12,
                pos.y + r * 0.12,
                r * 1.00,
                r * 0.52,
                0.25,
                mid,
            );
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + Vec2::new(s * r * 0.42, -r * 0.12);
                let elbow = shoulder + Vec2::new(s * r * 0.70, r * 0.26);
                let claw = elbow + Vec2::new(r * 0.30, r * 0.45);
                draw_art_segment(shoulder, elbow, r * 0.27, dark, bright);
                draw_art_segment(elbow, claw, r * 0.18, mid, bright);
                draw_art_plate(claw, r * 0.25, 4, 0.5, mid, bright);
                let leg = pos + Vec2::new(s * r * 0.46, r * 0.32);
                draw_art_segment(
                    leg,
                    leg + Vec2::new(-r * 0.10, r * 0.88),
                    r * 0.22,
                    dark,
                    bright,
                );
            }
            draw_art_segment(
                pos - Vec2::new(r * 0.62, r * 0.18),
                pos - Vec2::new(r * 1.18, r * 0.62),
                r * 0.12,
                dark,
                bright,
            );
            draw_art_plate(
                pos + Vec2::new(r * 0.68, -r * 0.08),
                r * 0.35,
                4,
                0.2,
                bright,
                mq::WHITE,
            );
        }
        2 => {
            // Artillerist — four-legged cannon platform
            for s in [-1.0f32, 1.0] {
                for x in [-0.62f32, 0.62] {
                    let hip = pos + Vec2::new(x * r, s * r * 0.28);
                    let knee = hip + Vec2::new(x.signum() * r * 0.40, s * r * 0.42);
                    let foot = knee + Vec2::new(0.0, s * r * 0.28);
                    draw_art_segment(hip, knee, r * 0.20, dark, bright);
                    draw_art_segment(knee, foot, r * 0.15, mid, bright);
                }
            }
            mq::draw_ellipse(pos.x, pos.y + r * 0.12, r * 0.96, r * 0.60, 0.0, dark);
            draw_art_plate(pos, r * 0.63, 8, time * 0.035, mid, bright);
            draw_art_segment(
                pos - Vec2::new(0.0, r * 0.18),
                pos - Vec2::new(0.0, r * (1.38 + open * 0.22)),
                r * 0.34,
                dark,
                bright,
            );
            mq::draw_circle(pos.x, pos.y - r * 1.34, r * 0.25, shade(accent, 1.6, 1.0));
        }
        3 => {
            // Broodmother — egg sac with eight hooked legs
            mq::draw_ellipse(
                pos.x - r * 0.12,
                pos.y + r * 0.20,
                r * 0.78,
                r * 0.88,
                0.0,
                dark,
            );
            mq::draw_ellipse(
                pos.x - r * 0.12,
                pos.y + r * 0.18,
                r * 0.62,
                r * 0.70,
                0.0,
                mid,
            );
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::from_angle(a);
                let knee = pos + d * r * 0.84;
                let tip =
                    pos + d * r * (1.46 + open * 0.28) + Vec2::new(d.y * r * 0.18, -d.x * r * 0.18);
                draw_art_segment(pos + d * r * 0.38, knee, r * 0.17, dark, bright);
                draw_art_segment(knee, tip, r * 0.11, mid, bright);
                draw_art_plate(tip, r * 0.15, 4, a, mid, bright);
            }
            for s in [-1.0f32, 1.0] {
                let p = pos + Vec2::new(s * r * 0.28, -r * 0.48);
                draw_art_segment(
                    p,
                    p + Vec2::new(s * r * 0.18, -r * 0.62),
                    r * 0.10,
                    mid,
                    bright,
                );
                mq::draw_circle(p.x + s * r * 0.12, p.y - r * 0.60, r * 0.10, bright);
            }
            mq::draw_circle(
                pos.x,
                pos.y + r * 0.24,
                r * 0.18,
                mq::Color::new(0.96, 0.72, 0.40, 1.0),
            );
        }
        4 => {
            // Stormcaller — levitating double halo and forked rods
            mq::draw_ellipse(pos.x, pos.y + r * 0.10, r * 0.55, r * 0.90, dark.a, dark);
            mq::draw_circle_lines(pos.x, pos.y - r * 0.20, r * 1.08, r * 0.12, bright);
            mq::draw_circle_lines(pos.x, pos.y - r * 0.20, r * 0.76, 2.0, mid);
            for s in [-1.0f32, 1.0] {
                let rod = pos + Vec2::new(s * r * 0.52, -r * 0.1);
                draw_art_segment(
                    rod,
                    rod + Vec2::new(s * r * 0.70, -r * 0.92),
                    r * 0.09,
                    mid,
                    bright,
                );
                for k in 0..3 {
                    let p = rod
                        + Vec2::new(
                            s * r * (0.28 + k as f32 * 0.18),
                            -r * (0.34 + k as f32 * 0.23),
                        );
                    mq::draw_circle(p.x, p.y, r * 0.08, bright);
                }
            }
            draw_art_plate(
                pos - Vec2::new(0.0, r * 0.20),
                r * 0.37,
                4,
                time * 0.6,
                mid,
                mq::WHITE,
            );
        }
        5 => {
            // Devourer — segmented maw and hanging mandibles
            for i in 0..5 {
                let t = i as f32 / 4.0;
                let p = pos
                    + Vec2::new(
                        -r * 0.70 + t * r * 1.30,
                        (t * 2.0).sin() * r * 0.38 + t * r * 0.25,
                    );
                draw_art_plate(
                    p,
                    r * (0.52 - t * 0.055),
                    6,
                    0.0,
                    if i % 2 == 0 { mid } else { dark },
                    bright,
                );
            }
            mq::draw_ellipse(
                pos.x + r * 0.46,
                pos.y - r * 0.18,
                r * 0.48,
                r * 0.40,
                0.0,
                dark,
            );
            mq::draw_ellipse(
                pos.x + r * 0.58,
                pos.y - r * 0.18,
                r * 0.27,
                r * 0.22,
                0.0,
                mq::BLACK,
            );
            for s in [-1.0f32, 1.0] {
                let p = pos + Vec2::new(r * 0.52, s * r * 0.05);
                draw_art_segment(
                    p,
                    p + Vec2::new(r * 0.36, s * r * 0.42),
                    r * 0.13,
                    mid,
                    bright,
                );
            }
        }
        6 => {
            // Harbinger — ragged winged executioner
            mq::draw_ellipse(pos.x, pos.y, r * 0.48, r * 0.78, 0.0, dark);
            for s in [-1.0f32, 1.0] {
                let root = pos + Vec2::new(s * r * 0.30, -r * 0.22);
                let tip = pos + Vec2::new(s * r * (1.40 + open * 0.38), -r * (0.78 + open * 0.30));
                let lower = pos + Vec2::new(s * r * 1.06, r * 0.62);
                draw_art_segment(root, tip, r * 0.14, mid, bright);
                draw_art_segment(root, lower, r * 0.11, dark, mid);
                mq::draw_ellipse(
                    (tip.x + lower.x) * 0.5,
                    (tip.y + lower.y) * 0.5,
                    r * 0.42,
                    r * 0.22,
                    s * 0.45,
                    fade(mid, 0.78),
                );
                let arm = pos + Vec2::new(s * r * 0.42, 0.0);
                draw_art_segment(
                    arm,
                    arm + Vec2::new(s * r * 0.68, r * 0.48),
                    r * 0.15,
                    dark,
                    bright,
                );
            }
            draw_art_plate(
                pos - Vec2::new(0.0, r * 0.83),
                r * 0.32,
                5,
                0.0,
                dark,
                bright,
            );
        }
        7 => {
            // Eclipse Monarch — crescent mantle and three eclipse moons
            mq::draw_circle(pos.x, pos.y, r * 0.65, dark);
            mq::draw_circle(pos.x + r * 0.25, pos.y - r * 0.10, r * 0.53, mid);
            mq::draw_circle(pos.x + r * 0.44, pos.y - r * 0.28, r * 0.42, dark);
            mq::draw_circle_lines(pos.x, pos.y - r * 0.28, r * 1.12, 3.0, bright);
            for i in 0..3 {
                let a = time * 0.28 + i as f32 * std::f32::consts::TAU / 3.0;
                let p = pos + Vec2::from_angle(a) * r * 1.35;
                mq::draw_circle(p.x, p.y, r * 0.20, dark);
                mq::draw_circle(p.x + r * 0.06, p.y - r * 0.04, r * 0.13, bright);
            }
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.36, r * 0.42),
                    pos + Vec2::new(s * r * 0.72, r * 1.10),
                    r * 0.16,
                    mid,
                    bright,
                );
            }
        }
        8 => {
            // Abyssal Twin — two linked asymmetric bodies
            for s in [-1.0f32, 1.0] {
                let p = pos + Vec2::new(s * r * 0.43, 0.0);
                mq::draw_ellipse(
                    p.x,
                    p.y,
                    r * 0.47,
                    r * 0.72,
                    0.0,
                    if s < 0.0 { dark } else { mid },
                );
                draw_art_plate(
                    p - Vec2::new(0.0, r * 0.58),
                    r * 0.27,
                    5,
                    s * 0.2,
                    mid,
                    bright,
                );
                draw_art_segment(
                    p + Vec2::new(0.0, r * 0.38),
                    p + Vec2::new(s * r * 0.18, r * 1.0),
                    r * 0.18,
                    dark,
                    bright,
                );
            }
            draw_art_segment(
                pos - Vec2::new(r * 0.16, 0.0),
                pos + Vec2::new(r * 0.16, 0.0),
                r * 0.20,
                bright,
                mq::WHITE,
            );
            mq::draw_circle_lines(pos.x, pos.y, r * 1.24, 2.0, mid);
        }
        9 => {
            // Crystal Weaver — spider body and four prismatic spindles
            mq::draw_ellipse(pos.x, pos.y + r * 0.16, r * 0.56, r * 0.66, 0.0, dark);
            draw_art_plate(pos, r * 0.42, 6, time * 0.1, mid, bright);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.3;
                let p = pos + Vec2::from_angle(a) * r * 0.95;
                let tip = pos + Vec2::from_angle(a) * r * (1.72 + open * 0.22);
                draw_art_segment(
                    pos + Vec2::from_angle(a) * r * 0.35,
                    p,
                    r * 0.14,
                    dark,
                    bright,
                );
                draw_art_segment(p, tip, r * 0.08, mid, mq::WHITE);
                draw_art_plate(tip, r * 0.23, 4, a, bright, mq::WHITE);
            }
        }
        10 => {
            // Tempest Archon — four swept feather blades
            mq::draw_ellipse(pos.x, pos.y, r * 0.50, r * 0.68, 0.0, dark);
            for s in [-1.0f32, 1.0] {
                for wing in 0..2 {
                    let root = pos + Vec2::new(s * r * 0.25, -r * 0.2 + wing as f32 * r * 0.38);
                    let tip = pos
                        + Vec2::new(
                            s * r * (0.94 + open * 0.38),
                            -r * (1.18 - wing as f32 * 0.30),
                        );
                    draw_art_segment(root, tip, r * (0.12 - wing as f32 * 0.025), mid, bright);
                    mq::draw_ellipse(
                        (root.x + tip.x) * 0.5,
                        (root.y + tip.y) * 0.5,
                        r * 0.24,
                        r * 0.50,
                        s * 0.42,
                        fade(mid, 0.8),
                    );
                }
            }
            draw_art_plate(
                pos - Vec2::new(0.0, r * 0.72),
                r * 0.34,
                6,
                time * 0.22,
                mid,
                bright,
            );
        }
        11 => {
            // Obsidian Titan — block torso and boulder gauntlets
            mq::draw_rectangle(pos.x - r * 0.60, pos.y - r * 0.60, r * 1.20, r * 1.42, dark);
            mq::draw_rectangle(pos.x - r * 0.48, pos.y - r * 0.48, r * 0.96, r * 1.18, mid);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + Vec2::new(s * r * 0.62, -r * 0.36);
                let fist = pos + Vec2::new(s * r * 1.20, r * 0.45);
                draw_art_segment(shoulder, fist, r * 0.29, dark, bright);
                draw_art_plate(fist, r * 0.40, 7, 0.0, dark, bright);
                let leg = pos + Vec2::new(s * r * 0.30, r * 0.63);
                draw_art_segment(
                    leg,
                    leg + Vec2::new(s * r * 0.10, r * 0.72),
                    r * 0.26,
                    dark,
                    bright,
                );
            }
            for k in 0..3 {
                mq::draw_line(
                    pos.x - r * 0.34,
                    pos.y - r * 0.18 + k as f32 * r * 0.28,
                    pos.x + r * 0.34,
                    pos.y - r * 0.28 + k as f32 * r * 0.28,
                    2.0,
                    fade(bright, 0.7),
                );
            }
        }
        12 => {
            // Astral Weaver — thread loom around floating core
            mq::draw_circle(pos.x, pos.y, r * 0.42, dark);
            mq::draw_circle(pos.x, pos.y, r * 0.24, bright);
            for i in 0..8 {
                let a = time * 0.12 + i as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::from_angle(a);
                let p = pos + d * r * 1.38;
                draw_art_plate(p, r * 0.18, 4, a, mid, bright);
                glow_line(pos + d * r * 0.38, p, fade(bright, 0.52), 1.2);
                let q = pos + Vec2::from_angle(a + 0.46) * r * 0.94;
                glow_line(p, q, fade(mid, 0.45), 0.8);
            }
            mq::draw_circle_lines(pos.x, pos.y, r * 0.98, 2.0, mid);
        }
        13 => {
            // Solar Seraph — radiant six-wing guardian
            mq::draw_ellipse(pos.x, pos.y, r * 0.45, r * 0.70, dark.a, dark);
            for s in [-1.0f32, 1.0] {
                for wing in 0..3 {
                    let root = pos + Vec2::new(s * r * 0.28, -r * 0.45 + wing as f32 * r * 0.42);
                    let tip = pos
                        + Vec2::new(
                            s * r * (0.86 + open * 0.24),
                            -r * (1.12 - wing as f32 * 0.42),
                        );
                    draw_art_segment(root, tip, r * 0.10, mid, bright);
                    mq::draw_ellipse(
                        (root.x + tip.x) * 0.5,
                        (root.y + tip.y) * 0.5,
                        r * 0.15,
                        r * 0.46,
                        s * 0.3,
                        fade(bright, 0.72),
                    );
                }
            }
            mq::draw_circle_lines(pos.x, pos.y - r * 0.70, r * 0.65, 3.0, bright);
            draw_art_plate(pos, r * 0.37, 6, time * 0.2, mid, mq::WHITE);
        }
        14 => {
            // Abyssal Leviathan — long sea-serpent body and fins
            for i in 0..7 {
                let t = i as f32 / 6.0;
                let p = pos
                    + Vec2::new(
                        (t - 0.5) * r * 2.2,
                        (t * std::f32::consts::TAU + time * 0.45).sin() * r * 0.28,
                    );
                draw_art_plate(
                    p,
                    r * (0.40 - t * 0.16),
                    6,
                    0.0,
                    if i % 2 == 0 { dark } else { mid },
                    bright,
                );
            }
            for s in [-1.0f32, 1.0] {
                let root = pos + Vec2::new(s * r * 0.20, -r * 0.18);
                let tip = pos + Vec2::new(s * r * 0.86, -r * (0.98 + open * 0.24));
                draw_art_segment(root, tip, r * 0.12, mid, bright);
                draw_art_plate(tip, r * 0.18, 3, 0.0, bright, mq::WHITE);
            }
            mq::draw_ellipse(
                pos.x + r * 0.98,
                pos.y - r * 0.10,
                r * 0.24,
                r * 0.32,
                0.0,
                bright,
            );
        }
        15 => {
            // Aether Archmage — floating robed mage with a focus staff
            mq::draw_ellipse(pos.x, pos.y + r * 0.36, r * 0.55, r * 0.88, 0.0, dark);
            mq::draw_ellipse(pos.x, pos.y + r * 0.25, r * 0.39, r * 0.73, 0.0, mid);
            let head = pos - Vec2::new(0.0, r * 0.62);
            draw_art_plate(head, r * 0.32, 5, 0.0, dark, bright);
            draw_art_segment(
                pos + Vec2::new(r * 0.48, -r * 0.18),
                pos + Vec2::new(r * 1.08, -r * 1.20),
                r * 0.08,
                mid,
                bright,
            );
            draw_art_plate(
                pos + Vec2::new(r * 1.08, -r * 1.20),
                r * 0.25,
                4,
                time * 0.24,
                bright,
                mq::WHITE,
            );
            for s in [-1.0f32, 1.0] {
                let p = pos + Vec2::new(s * r * 0.42, r * 0.02);
                draw_art_segment(
                    p,
                    p + Vec2::new(s * r * 0.46, r * 0.40),
                    r * 0.13,
                    dark,
                    bright,
                );
            }
            mq::draw_circle_lines(pos.x, pos.y, r * 1.26, 1.5, fade(bright, 0.74));
        }
        16 => {
            // Marsh Hydra — five independent necks and heads
            mq::draw_ellipse(pos.x, pos.y + r * 0.30, r * 0.68, r * 0.52, 0.0, dark);
            for i in 0..5 {
                let x = (i as f32 - 2.0) * r * 0.28;
                let neck = pos + Vec2::new(x, r * 0.02);
                let head = pos
                    + Vec2::new(
                        x * 1.45,
                        -r * (0.90 + ((time * 1.8 + i as f32).sin() * 0.06) + open * 0.12),
                    );
                draw_art_segment(neck, head, r * 0.12, dark, bright);
                draw_art_plate(head, r * 0.20, 5, 0.0, mid, bright);
                mq::draw_circle(
                    head.x,
                    head.y - r * 0.04,
                    r * 0.06,
                    mq::Color::new(1.0, 0.85, 0.35, 1.0),
                );
            }
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.45, r * 0.45),
                    pos + Vec2::new(s * r * 0.70, r * 1.02),
                    r * 0.16,
                    dark,
                    mid,
                );
            }
        }
        17 => {
            // Runic Golem — segmented stone blocks with inset runes
            for (dx, dy, sz) in [
                (-0.42f32, -0.46f32, 0.42f32),
                (0.0, -0.42, 0.54),
                (0.42, -0.46, 0.42),
                (-0.25, 0.42, 0.43),
                (0.25, 0.42, 0.43),
            ] {
                let p = pos + Vec2::new(dx * r, dy * r);
                mq::draw_rectangle(
                    p.x - sz * r * 0.5,
                    p.y - sz * r * 0.5,
                    sz * r,
                    sz * r,
                    if dx.abs() > 0.3 { dark } else { mid },
                );
                mq::draw_rectangle_lines(
                    p.x - sz * r * 0.5,
                    p.y - sz * r * 0.5,
                    sz * r,
                    sz * r,
                    2.0,
                    bright,
                );
                mq::draw_line(
                    p.x - sz * r * 0.18,
                    p.y,
                    p.x + sz * r * 0.18,
                    p.y,
                    2.0,
                    bright,
                );
                mq::draw_line(
                    p.x,
                    p.y - sz * r * 0.18,
                    p.x,
                    p.y + sz * r * 0.18,
                    2.0,
                    bright,
                );
            }
            mq::draw_circle(pos.x, pos.y - r * 0.44, r * 0.18, shade(accent, 1.7, 1.0));
        }
        18 => {
            // Starlight Wisp — luminous star cluster and ribbon tails
            mq::draw_circle(pos.x, pos.y, r * 0.28, bright);
            for i in 0..7 {
                let a = time * 0.22 + i as f32 * std::f32::consts::TAU / 7.0;
                let p = pos + Vec2::from_angle(a) * r * (0.56 + open * 0.12);
                draw_art_plate(p, r * (0.18 + 0.02 * (i % 2) as f32), 4, a, mid, mq::WHITE);
                let tail = p + Vec2::from_angle(a + 0.9) * r * 0.48;
                draw_art_segment(p, tail, r * 0.045, bright, mq::WHITE);
            }
            mq::draw_circle_lines(pos.x, pos.y, r * 1.20, 1.2, bright);
        }
        19 => {
            // Shadow Stalker — long-armed cloaked apparition
            mq::draw_ellipse(pos.x, pos.y + r * 0.20, r * 0.38, r * 0.85, dark.a, dark);
            let hood = pos - Vec2::new(0.0, r * 0.74);
            draw_art_plate(hood, r * 0.34, 5, 0.0, dark, bright);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + Vec2::new(s * r * 0.28, -r * 0.24);
                let elbow = shoulder + Vec2::new(s * r * 0.55, r * 0.28);
                let hand = elbow + Vec2::new(s * r * 0.58, r * 0.50);
                draw_art_segment(shoulder, elbow, r * 0.12, dark, mid);
                draw_art_segment(elbow, hand, r * 0.07, mid, bright);
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.16, r * 0.48),
                    pos + Vec2::new(s * r * 0.48, r * 1.18),
                    r * 0.10,
                    dark,
                    mid,
                );
            }
            mq::draw_circle(pos.x - r * 0.10, pos.y - r * 0.75, r * 0.07, bright);
            mq::draw_circle(pos.x + r * 0.10, pos.y - r * 0.75, r * 0.07, bright);
        }
        20 => {
            // Venom Queen — armoured abdomen, stinger and pedipalps
            mq::draw_ellipse(pos.x, pos.y + r * 0.26, r * 0.75, r * 0.68, 0.0, dark);
            draw_art_plate(
                pos + Vec2::new(0.0, r * 0.22),
                r * 0.60,
                8,
                time * 0.03,
                mid,
                bright,
            );
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                let root = pos + Vec2::from_angle(a) * r * 0.42;
                let joint = pos + Vec2::from_angle(a) * r * 0.96;
                let tip = pos + Vec2::from_angle(a + 0.22) * r * 1.46;
                draw_art_segment(root, joint, r * 0.15, dark, bright);
                draw_art_segment(joint, tip, r * 0.09, mid, bright);
            }
            draw_art_segment(
                pos - Vec2::new(0.0, r * 0.26),
                pos - Vec2::new(0.0, r * 1.10),
                r * 0.13,
                mid,
                bright,
            );
            draw_art_plate(
                pos - Vec2::new(0.0, r * 1.12),
                r * 0.18,
                4,
                0.0,
                bright,
                mq::WHITE,
            );
        }
        21 => {
            // Iron Colossus — piston torso and industrial shoulder drums
            mq::draw_rectangle(pos.x - r * 0.54, pos.y - r * 0.55, r * 1.08, r * 1.20, dark);
            mq::draw_rectangle(pos.x - r * 0.40, pos.y - r * 0.43, r * 0.80, r * 0.94, mid);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + Vec2::new(s * r * 0.65, -r * 0.35);
                draw_art_plate(shoulder, r * 0.38, 8, 0.0, dark, bright);
                let elbow = shoulder + Vec2::new(s * r * 0.32, r * 0.36);
                let fist = elbow + Vec2::new(s * r * 0.20, r * 0.45);
                draw_art_segment(shoulder, elbow, r * 0.21, dark, bright);
                draw_art_segment(elbow, fist, r * 0.18, mid, bright);
                let hip = pos + Vec2::new(s * r * 0.28, r * 0.55);
                draw_art_segment(
                    hip,
                    hip + Vec2::new(s * r * 0.10, r * 0.80),
                    r * 0.25,
                    dark,
                    bright,
                );
            }
            for k in 0..3 {
                let y = pos.y - r * 0.30 + k as f32 * r * 0.25;
                mq::draw_rectangle(pos.x - r * 0.30, y, r * 0.60, r * 0.045, bright);
            }
        }
        22 => {
            // Frost Monarch — crown of ice and radial mantle plates
            mq::draw_ellipse(pos.x, pos.y + r * 0.20, r * 0.60, r * 0.76, 0.0, dark);
            draw_art_plate(pos, r * 0.52, 6, 0.0, mid, bright);
            for i in 0..7 {
                let x = (i as f32 - 3.0) * r * 0.25;
                let base = pos + Vec2::new(x, -r * 0.55);
                draw_art_segment(
                    base,
                    base + Vec2::new(x * 0.18, -r * (0.68 + open * 0.18)),
                    r * 0.10,
                    mid,
                    mq::WHITE,
                );
            }
            mq::draw_circle_lines(pos.x, pos.y + r * 0.04, r * 1.12, 2.0, bright);
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.42, r * 0.24),
                    pos + Vec2::new(s * r * 0.92, r * 0.80),
                    r * 0.14,
                    dark,
                    bright,
                );
            }
        }
        23 => {
            // Thunder Drake — dragon torso, wings, tail and horned head
            mq::draw_ellipse(pos.x, pos.y + r * 0.12, r * 0.80, r * 0.44, 0.0, dark);
            for s in [-1.0f32, 1.0] {
                let root = pos + Vec2::new(s * r * 0.15, -r * 0.22);
                let wing = pos + Vec2::new(s * r * (1.20 + open * 0.32), -r * (1.05 + beat * 0.06));
                draw_art_segment(root, wing, r * 0.15, mid, bright);
                draw_art_segment(
                    wing,
                    wing + Vec2::new(-s * r * 0.34, r * 0.78),
                    r * 0.10,
                    dark,
                    bright,
                );
                let leg = pos + Vec2::new(s * r * 0.48, r * 0.25);
                draw_art_segment(
                    leg,
                    leg + Vec2::new(s * r * 0.16, r * 0.72),
                    r * 0.18,
                    dark,
                    bright,
                );
            }
            draw_art_segment(
                pos - Vec2::new(r * 0.55, 0.0),
                pos - Vec2::new(r * 1.36, -r * 0.38),
                r * 0.12,
                dark,
                mid,
            );
            draw_art_plate(
                pos + Vec2::new(r * 0.64, -r * 0.10),
                r * 0.32,
                5,
                0.0,
                mid,
                bright,
            );
            draw_art_segment(
                pos + Vec2::new(r * 0.72, -r * 0.35),
                pos + Vec2::new(r * 1.08, -r * 0.80),
                r * 0.07,
                bright,
                mq::WHITE,
            );
        }
        24 => {
            // Nexus Overlord — spine core and four orbit pylons
            draw_art_segment(
                pos - Vec2::new(0.0, r * 0.95),
                pos + Vec2::new(0.0, r * 0.95),
                r * 0.24,
                dark,
                bright,
            );
            draw_art_plate(pos, r * 0.48, 6, time * 0.14, mid, bright);
            for i in 0..4 {
                let a = time * 0.16 + i as f32 * std::f32::consts::FRAC_PI_2;
                let d = Vec2::from_angle(a);
                let p = pos + d * r * 1.24;
                draw_art_segment(pos + d * r * 0.36, p, r * 0.08, dark, bright);
                mq::draw_rectangle(p.x - r * 0.13, p.y - r * 0.22, r * 0.26, r * 0.44, mid);
                mq::draw_rectangle_lines(
                    p.x - r * 0.13,
                    p.y - r * 0.22,
                    r * 0.26,
                    r * 0.44,
                    1.5,
                    bright,
                );
            }
            mq::draw_circle(pos.x, pos.y, r * 0.14, mq::WHITE);
        }
        25 => {
            // Dawn Herald — rising sun disk and ceremonial arms
            mq::draw_circle(pos.x, pos.y, r * 0.52, dark);
            mq::draw_circle(pos.x, pos.y, r * 0.38, bright);
            mq::draw_circle_lines(pos.x, pos.y, r * 1.04, 3.0, mid);
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0;
                let d = Vec2::from_angle(a);
                glow_line(
                    pos + d * r * 0.72,
                    pos + d * r * (1.08 + open * 0.18),
                    fade(bright, 0.9),
                    r * 0.04,
                );
            }
            for s in [-1.0f32, 1.0] {
                draw_art_segment(
                    pos + Vec2::new(s * r * 0.42, r * 0.20),
                    pos + Vec2::new(s * r * 0.88, r * 0.82),
                    r * 0.15,
                    mid,
                    bright,
                );
            }
        }
        26 => {
            // Dusk Reaper — hood, long crescent scythe
            mq::draw_ellipse(pos.x, pos.y + r * 0.24, r * 0.40, r * 0.80, 0.0, dark);
            draw_art_plate(
                pos - Vec2::new(0.0, r * 0.58),
                r * 0.34,
                5,
                0.0,
                dark,
                bright,
            );
            let staff_a = pos + Vec2::new(r * 0.42, -r * 0.20);
            let staff_b = pos + Vec2::new(r * 1.02, -r * 1.40);
            draw_art_segment(staff_a, staff_b, r * 0.075, mid, bright);
            mq::draw_circle_lines(
                pos.x + r * 1.08,
                pos.y - r * 1.38,
                r * 0.52,
                r * 0.12,
                bright,
            );
            draw_art_segment(
                pos + Vec2::new(-r * 0.22, r * 0.35),
                pos + Vec2::new(-r * 0.62, r * 1.20),
                r * 0.12,
                dark,
                mid,
            );
            mq::draw_circle(pos.x - r * 0.10, pos.y - r * 0.62, r * 0.065, bright);
        }
        27 => {
            // Magma Behemoth — cracked basalt mass and molten vents
            mq::draw_ellipse(pos.x, pos.y + r * 0.10, r * 0.92, r * 0.80, 0.0, dark);
            draw_art_plate(pos, r * 0.75, 7, time * 0.025, mid, bright);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + Vec2::new(s * r * 0.63, -r * 0.28);
                let fist = pos + Vec2::new(s * r * 1.10, r * 0.62);
                draw_art_segment(shoulder, fist, r * 0.30, dark, bright);
                draw_art_plate(fist, r * 0.32, 5, 0.0, mid, bright);
                mq::draw_line(
                    shoulder.x,
                    shoulder.y,
                    shoulder.x + s * r * 0.28,
                    shoulder.y + r * 0.36,
                    3.0,
                    bright,
                );
            }
            for i in 0..4 {
                let p = pos + Vec2::new((i as f32 - 1.5) * r * 0.32, -r * 0.10);
                mq::draw_circle(p.x, p.y, r * 0.06, mq::Color::new(1.0, 0.44, 0.12, 1.0));
            }
        }
        28 => {
            // Glacier Warden — crystalline bunker knight
            mq::draw_rectangle(pos.x - r * 0.48, pos.y - r * 0.58, r * 0.96, r * 1.34, dark);
            draw_art_plate(pos, r * 0.62, 6, 0.0, mid, bright);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + Vec2::new(s * r * 0.58, -r * 0.26);
                let fist = pos + Vec2::new(s * r * 0.94, r * 0.50);
                draw_art_segment(shoulder, fist, r * 0.23, dark, bright);
                draw_art_plate(fist, r * 0.28, 4, 0.0, mid, mq::WHITE);
                let hip = pos + Vec2::new(s * r * 0.28, r * 0.52);
                draw_art_segment(hip, hip + Vec2::new(0.0, r * 0.76), r * 0.23, dark, bright);
            }
            for i in 0..5 {
                let p = pos + Vec2::new((i as f32 - 2.0) * r * 0.22, -r * 0.62);
                draw_art_plate(p, r * 0.16, 3, 0.0, bright, mq::WHITE);
            }
        }
        29 => {
            // Tempest Empress — split crown, charged mantle and long pennants
            mq::draw_ellipse(pos.x, pos.y + r * 0.08, r * 0.44, r * 0.70, 0.0, dark);
            draw_art_plate(
                pos - Vec2::new(0.0, r * 0.65),
                r * 0.34,
                6,
                time * 0.1,
                mid,
                bright,
            );
            for s in [-1.0f32, 1.0] {
                let root = pos + Vec2::new(s * r * 0.34, -r * 0.34);
                let tip = pos + Vec2::new(s * r * (1.16 + open * 0.28), -r * 0.98);
                draw_art_segment(root, tip, r * 0.14, mid, bright);
                let sash = pos + Vec2::new(s * r * 0.28, r * 0.38);
                draw_art_segment(
                    sash,
                    sash + Vec2::new(s * r * 0.42, r * (0.96 + open * 0.25)),
                    r * 0.09,
                    dark,
                    bright,
                );
                let orb = pos + Vec2::new(s * r * 1.18, -r * 0.16);
                mq::draw_circle(orb.x, orb.y, r * 0.16, bright);
            }
            mq::draw_circle_lines(pos.x, pos.y, r * 1.34, 2.0, fade(bright, 0.7));
        }
        _ => {}
    }
    // Shared phase grammar changes geometry: plates separate and core is exposed.
    if phase >= 2 {
        for s in [-1.0f32, 1.0] {
            let rib = core + Vec2::new(s * r * (0.30 + open * 0.13), r * 0.05);
            let tip = core + Vec2::new(s * r * (0.70 + open * 0.30), r * (0.28 + open * 0.16));
            draw_art_segment(rib, tip, r * 0.075, bright, mq::WHITE);
            draw_art_plate(tip, r * 0.12, 4, time * 0.3 * s, mid, bright);
        }
        mq::draw_circle_lines(
            core.x,
            core.y,
            r * (0.40 + open * 0.18),
            1.5,
            fade(bright, 0.78),
        );
    }
    if phase >= 3 {
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0 + time * 0.24;
            let d = Vec2::from_angle(a);
            let p = core + d * r * (1.12 + beat * 0.04);
            draw_art_plate(p, r * 0.13, 4, a, bright, mq::WHITE);
            glow_line(core + d * r * 0.54, p, fade(bright, 0.42), 1.0);
        }
        mq::draw_circle(core.x, core.y, r * 0.11, bright);
    }
    let _ = side;
}

// Archetype-specific danger language. Telegraphs remain legible on Low quality.
fn draw_boss_telegraph_v9(
    pos: Vec2,
    r: f32,
    archetype: arena::bosses::BossArchetype,
    time: f32,
    phase: u8,
    quality: arena::visual::Quality,
) {
    let id = archetype.index();
    let phase = phase.clamp(1, 3);
    let tint = if phase == 3 {
        mq::Color::new(1.0, 0.24, 0.22, 0.82)
    } else if phase == 2 {
        mq::Color::new(1.0, 0.62, 0.22, 0.72)
    } else {
        mq::Color::new(0.48, 0.80, 1.0, 0.66)
    };
    let alpha = if quality == arena::visual::Quality::Low {
        0.48
    } else {
        0.78
    };
    let reach = r * (1.85 + phase as f32 * 0.20);
    match id {
        0 => {
            // shield wall fan
            for i in 0..3 {
                let a = -0.70 + i as f32 * 0.70 + time * 0.02;
                let d = Vec2::from_angle(a);
                glow_line(
                    pos + d * r * 0.7,
                    pos + d * reach,
                    fade(tint, alpha),
                    r * 0.045,
                );
            }
            mq::draw_circle_lines(pos.x, pos.y, r * 1.15, 2.0, fade(tint, alpha));
        }
        1 => {
            // cleaver arc
            mq::draw_circle_lines(
                pos.x + r * 0.35,
                pos.y,
                r * 1.20,
                r * 0.10,
                fade(tint, alpha),
            );
            glow_line(
                pos + Vec2::new(-r * 0.3, -r * 0.7),
                pos + Vec2::new(r * 1.9, r * 0.6),
                tint,
                2.0,
            );
        }
        2 => {
            // artillery reticle
            mq::draw_circle_lines(pos.x, pos.y, reach, 2.0, fade(tint, alpha));
            mq::draw_line(pos.x - reach, pos.y, pos.x + reach, pos.y, 2.0, tint);
            mq::draw_line(pos.x, pos.y - reach, pos.x, pos.y + reach, 2.0, tint);
            mq::draw_circle_lines(pos.x, pos.y, reach * 0.22, 1.5, tint);
        }
        3 => {
            // brood egg cluster
            for i in 0..(4 + phase as usize) {
                let a =
                    i as f32 * std::f32::consts::TAU / (4 + phase as usize) as f32 + time * 0.05;
                let p = pos + Vec2::from_angle(a) * reach * 0.78;
                mq::draw_ellipse(p.x, p.y, r * 0.32, r * 0.22, a, tint);
                mq::draw_circle_lines(p.x, p.y, r * 0.32, 1.3, fade(tint, alpha));
            }
        }
        4 => {
            // storm fork spokes
            for i in 0..5 {
                let a = time * 0.1 + i as f32 * std::f32::consts::TAU / 5.0;
                let d = Vec2::from_angle(a);
                let m = pos + d * r * 1.2;
                let e = pos + d * reach;
                glow_line(pos, m, tint, 2.0);
                glow_line(m, e + Vec2::new(d.y * r * 0.24, -d.x * r * 0.24), tint, 1.4);
            }
        }
        5 => {
            // devourer sinkhole spiral
            for i in 0..4 {
                mq::draw_circle_lines(
                    pos.x,
                    pos.y,
                    reach * (0.30 + i as f32 * 0.18),
                    1.5,
                    fade(tint, alpha / (i as f32 + 1.0)),
                );
            }
            mq::draw_circle(pos.x, pos.y, r * 0.22, fade(tint, 0.25));
        }
        6 => {
            // harbinger cross sweep
            for i in 0..3 {
                let offset = (i as f32 - 1.0) * r * 0.42;
                glow_line(
                    pos + Vec2::new(-reach, offset),
                    pos + Vec2::new(reach, offset + r * 0.22),
                    tint,
                    1.8,
                );
            }
        }
        7 => {
            // eclipse crescent
            mq::draw_circle_lines(pos.x, pos.y, reach, 2.4, tint);
            mq::draw_circle(
                pos.x + r * 0.34,
                pos.y - r * 0.18,
                reach * 0.78,
                fade(tint, 0.14),
            );
            mq::draw_circle_lines(pos.x + r * 0.34, pos.y - r * 0.18, reach * 0.78, 1.4, tint);
        }
        8 => {
            // twin impact circles
            for s in [-1.0f32, 1.0] {
                let p = pos + Vec2::new(s * r * 0.78, 0.0);
                mq::draw_circle_lines(p.x, p.y, reach * 0.56, 2.0, tint);
                mq::draw_circle(p.x, p.y, r * 0.18, fade(tint, 0.20));
            }
        }
        9 => {
            // crystal cluster spokes
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                let d = Vec2::from_angle(a);
                let p = pos + d * reach * 0.78;
                draw_art_plate(p, r * 0.28, 4, a, tint, mq::WHITE);
                glow_line(pos + d * r * 0.6, p, tint, 1.0);
            }
        }
        10 => {
            // cyclone ring and radial bolts
            mq::draw_circle_lines(pos.x, pos.y, reach, 2.5, tint);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + time * 0.04;
                let d = Vec2::from_angle(a);
                glow_line(pos + d * r * 0.4, pos + d * reach, tint, 1.2);
            }
        }
        11 => {
            // seismic plates
            for i in 0..3 {
                mq::draw_ellipse(
                    pos.x,
                    pos.y,
                    reach * (0.7 + i as f32 * 0.12),
                    r * (0.12 + i as f32 * 0.05),
                    0.0,
                    fade(tint, 0.08),
                );
                mq::draw_ellipse_lines(
                    pos.x,
                    pos.y,
                    reach * (0.7 + i as f32 * 0.12),
                    r * (0.12 + i as f32 * 0.05),
                    0.0,
                    1.4,
                    tint,
                );
            }
        }
        12 => {
            // astral web
            for i in 0..7 {
                let a = i as f32 * std::f32::consts::TAU / 7.0;
                let d = Vec2::from_angle(a);
                let p = pos + d * reach;
                glow_line(pos, p, tint, 1.0);
                let q = pos + Vec2::from_angle(a + 1.2) * reach * 0.78;
                glow_line(p, q, fade(tint, 0.6), 0.8);
            }
        }
        13 => {
            // sunburst
            mq::draw_circle_lines(pos.x, pos.y, reach * 0.45, 2.0, tint);
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0;
                let d = Vec2::from_angle(a);
                glow_line(pos + d * reach * 0.52, pos + d * reach, tint, 1.6);
            }
        }
        14 => {
            // leviathan path of segmented danger nodes
            for i in 0..7 {
                let t = i as f32 / 6.0;
                let p = pos
                    + Vec2::new(
                        (t - 0.5) * reach * 1.5,
                        (t * std::f32::consts::TAU + time * 0.2).sin() * r * 0.55,
                    );
                mq::draw_circle_lines(p.x, p.y, r * 0.24, 1.5, tint);
            }
        }
        15 => {
            // mage glyph cross
            mq::draw_rectangle_lines(
                pos.x - reach * 0.55,
                pos.y - reach * 0.55,
                reach * 1.1,
                reach * 1.1,
                2.0,
                tint,
            );
            mq::draw_rectangle_lines(
                pos.x - reach * 0.34,
                pos.y - reach * 0.34,
                reach * 0.68,
                reach * 0.68,
                1.2,
                fade(tint, alpha),
            );
            mq::draw_circle_lines(pos.x, pos.y, r * 0.3, 1.4, tint);
        }
        16 => {
            // hydra strike points
            for i in 0..5 {
                let x = (i as f32 - 2.0) * r * 0.55;
                let p = pos + Vec2::new(x, -reach * 0.7 + (i % 2) as f32 * r * 0.32);
                mq::draw_circle_lines(p.x, p.y, r * 0.30, 2.0, tint);
                glow_line(p, p + Vec2::new(0.0, r * 0.55), fade(tint, 0.45), 1.2);
            }
        }
        17 => {
            // golem rune grid
            for i in -1..=1 {
                for j in -1..=1 {
                    let x = pos.x + i as f32 * r * 0.62;
                    let y = pos.y + j as f32 * r * 0.62;
                    mq::draw_rectangle_lines(
                        x - r * 0.18,
                        y - r * 0.18,
                        r * 0.36,
                        r * 0.36,
                        1.4,
                        tint,
                    );
                }
            }
        }
        18 => {
            // star cluster
            for i in 0..9 {
                let a = i as f32 * std::f32::consts::TAU / 9.0 + time * 0.04;
                let d = Vec2::from_angle(a);
                let p = pos + d * reach * (0.65 + 0.18 * (i % 2) as f32);
                mq::draw_circle(p.x, p.y, r * 0.10, tint);
                glow_line(pos + d * r * 0.3, p, fade(tint, 0.35), 0.8);
            }
        }
        19 => {
            // shadow slit
            for i in 0..4 {
                let x = pos.x + (i as f32 - 1.5) * r * 0.42;
                mq::draw_ellipse(x, pos.y, r * 0.12, reach, 0.20, fade(tint, 0.12));
                mq::draw_ellipse_lines(x, pos.y, r * 0.12, reach, 0.20, 1.4, tint);
            }
        }
        20 => {
            // poison pools
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::TAU / 4.0;
                let p = pos + Vec2::from_angle(a) * reach * 0.68;
                mq::draw_ellipse(p.x, p.y, r * 0.42, r * 0.28, a, fade(tint, 0.16));
                mq::draw_ellipse_lines(p.x, p.y, r * 0.42, r * 0.28, a, 1.8, tint);
            }
        }
        21 => {
            // iron crosshairs
            mq::draw_rectangle_lines(
                pos.x - reach,
                pos.y - r * 0.20,
                reach * 2.0,
                r * 0.40,
                2.0,
                tint,
            );
            mq::draw_rectangle_lines(
                pos.x - r * 0.20,
                pos.y - reach,
                r * 0.40,
                reach * 2.0,
                2.0,
                tint,
            );
            mq::draw_circle_lines(pos.x, pos.y, reach * 0.3, 1.5, tint);
        }
        22 => {
            // frost ring with radial icicles
            mq::draw_circle_lines(pos.x, pos.y, reach, 2.0, tint);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::from_angle(a);
                let p = pos + d * reach * 0.78;
                draw_art_plate(p, r * 0.19, 3, a, tint, mq::WHITE);
            }
        }
        23 => {
            // thunder bolt lanes
            for i in 0..3 {
                let x = pos.x + (i as f32 - 1.0) * r * 0.72;
                glow_line(
                    Vec2::new(x - reach * 0.12, pos.y - reach),
                    Vec2::new(x + r * 0.08, pos.y - r * 0.16),
                    tint,
                    2.2,
                );
                glow_line(
                    Vec2::new(x + r * 0.08, pos.y - r * 0.16),
                    Vec2::new(x - reach * 0.06, pos.y + reach),
                    tint,
                    1.5,
                );
            }
        }
        24 => {
            // nexus portal
            for i in 0..4 {
                let rr = reach * (0.35 + i as f32 * 0.18);
                mq::draw_circle_lines(pos.x, pos.y, rr, 1.6, tint);
            }
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                let d = Vec2::from_angle(a);
                glow_line(pos + d * r * 0.3, pos + d * reach, tint, 1.0);
            }
        }
        25 => {
            // dawn spokes with central sun
            mq::draw_circle(pos.x, pos.y, r * 0.25, fade(tint, 0.36));
            mq::draw_circle_lines(pos.x, pos.y, reach * 0.48, 2.0, tint);
            for i in 0..10 {
                let a = i as f32 * std::f32::consts::TAU / 10.0;
                let d = Vec2::from_angle(a);
                glow_line(pos + d * reach * 0.55, pos + d * reach, tint, 1.2);
            }
        }
        26 => {
            // reaper scythe sweep
            mq::draw_circle_lines(pos.x + r * 0.30, pos.y, reach * 0.88, r * 0.08, tint);
            glow_line(
                pos + Vec2::new(-r * 0.9, r * 0.5),
                pos + Vec2::new(r * 1.4, -r * 0.85),
                tint,
                2.0,
            );
        }
        27 => {
            // magma fractures
            for i in 0..5 {
                let x = pos.x + (i as f32 - 2.0) * r * 0.35;
                glow_line(
                    Vec2::new(x - reach * 0.12, pos.y + reach * 0.45),
                    Vec2::new(x + r * 0.12, pos.y - r * 0.12),
                    tint,
                    2.0,
                );
                glow_line(
                    Vec2::new(x + r * 0.12, pos.y - r * 0.12),
                    Vec2::new(x - reach * 0.15, pos.y - reach * 0.62),
                    tint,
                    1.1,
                );
            }
        }
        28 => {
            // glacier shard perimeter
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let p = pos + Vec2::from_angle(a) * reach * 0.82;
                draw_art_plate(p, r * 0.20, 6, a, tint, mq::WHITE);
            }
            mq::draw_circle_lines(pos.x, pos.y, reach, 1.6, tint);
        }
        29 => {
            // tempest crown
            mq::draw_circle_lines(pos.x, pos.y, reach * 0.70, 2.0, tint);
            for s in [-1.0f32, 1.0] {
                for i in 0..3 {
                    let p = pos + Vec2::new(s * r * (0.4 + i as f32 * 0.35), -r * 0.4);
                    glow_line(
                        p,
                        p + Vec2::new(s * r * 0.35, -r * (0.65 + phase as f32 * 0.12)),
                        tint,
                        1.5,
                    );
                }
            }
        }
        _ => {}
    }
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

fn draw_enemy_model(
    pos: Vec2,
    radius: f32,
    kind: EnemyKind,
    dir: Vec2,
    body: mq::Color,
    time: f32,
) {
    // One authoritative model per enemy kind. No legacy arrow/triangle base is
    // drawn underneath these silhouettes.
    let side = Vec2::new(-dir.y, dir.x);
    let dark = shade(body, 0.38, 1.0);
    let mid = shade(body, 0.72, 1.0);
    let bright = shade(body, 1.38, 1.0);
    let gait = (time * 9.0 + pos.x * 0.018 + pos.y * 0.013).sin();
    match kind {
        EnemyKind::Chaser => {
            // Low insectoid stalker: tapered abdomen, split thorax and four legs.
            let abdomen = pos - dir * radius * 0.34;
            mq::draw_ellipse(
                abdomen.x,
                abdomen.y,
                radius * 0.76,
                radius * 0.50,
                dir.y.atan2(dir.x),
                dark,
            );
            mq::draw_ellipse(
                abdomen.x + dir.x * radius * 0.06,
                abdomen.y + dir.y * radius * 0.06,
                radius * 0.53,
                radius * 0.34,
                dir.y.atan2(dir.x),
                mid,
            );
            let thorax = pos + dir * radius * 0.22;
            draw_art_plate(thorax, radius * 0.37, 6, dir.y.atan2(dir.x), body, bright);
            let head = pos + dir * radius * 0.66;
            mq::draw_ellipse(
                head.x,
                head.y,
                radius * 0.30,
                radius * 0.25,
                dir.y.atan2(dir.x),
                bright,
            );
            for s in [-1.0f32, 1.0] {
                for leg in 0..2 {
                    let root =
                        abdomen + dir * (leg as f32 * radius * 0.38) + side * s * radius * 0.28;
                    let knee =
                        root - dir * radius * (0.25 + gait * 0.05) + side * s * radius * 0.34;
                    let foot = knee - dir * radius * 0.23 + side * s * radius * 0.18;
                    draw_art_segment(root, knee, radius * 0.12, dark, bright);
                    draw_art_segment(knee, foot, radius * 0.085, mid, bright);
                    mq::draw_circle(foot.x, foot.y, radius * 0.075, dark);
                }
                let antenna = head + side * s * radius * 0.13;
                draw_art_segment(
                    antenna,
                    antenna + dir * radius * 0.16 + side * s * radius * 0.24,
                    radius * 0.045,
                    mid,
                    bright,
                );
            }
            draw_eye(
                head,
                dir,
                radius * 0.48,
                mq::Color::new(1.0, 0.92, 0.65, 1.0),
            );
            for seam in 0..3 {
                let p = abdomen - dir * radius * (0.20 + seam as f32 * 0.19);
                mq::draw_line(
                    p.x - side.x * radius * 0.29,
                    p.y - side.y * radius * 0.29,
                    p.x + side.x * radius * 0.29,
                    p.y + side.y * radius * 0.29,
                    1.1,
                    fade(bright, 0.62),
                );
            }
        }
        EnemyKind::Runner => {
            // Long-legged sprinter with narrow ribcage and balancing tail.
            let spine_a = pos - dir * radius * 0.72;
            let spine_b = pos + dir * radius * 0.62;
            draw_art_segment(spine_a, spine_b, radius * 0.38, dark, bright);
            mq::draw_ellipse(
                pos.x,
                pos.y - radius * 0.04,
                radius * 0.44,
                radius * 0.62,
                dir.y.atan2(dir.x),
                body,
            );
            let head = pos + dir * radius * 0.75;
            mq::draw_ellipse(
                head.x,
                head.y,
                radius * 0.27,
                radius * 0.31,
                dir.y.atan2(dir.x),
                bright,
            );
            for s in [-1.0f32, 1.0] {
                let hip = pos - dir * radius * 0.35 + side * s * radius * 0.25;
                let thigh = hip - dir * radius * 0.32
                    + side * s * radius * 0.27
                    + Vec2::new(0.0, gait * radius * 0.18);
                let ankle =
                    thigh + dir * radius * (0.25 + gait * 0.13) + Vec2::new(0.0, radius * 0.65);
                let foot = ankle + dir * radius * 0.28 + Vec2::new(0.0, radius * 0.10);
                draw_art_segment(hip, thigh, radius * 0.14, dark, bright);
                draw_art_segment(thigh, ankle, radius * 0.10, mid, bright);
                draw_art_segment(ankle, foot, radius * 0.075, dark, bright);
                let arm = pos + side * s * radius * 0.38;
                draw_art_segment(
                    arm,
                    arm + dir * radius * 0.24 - side * s * radius * 0.46,
                    radius * 0.095,
                    dark,
                    bright,
                );
            }
            draw_art_segment(
                pos - dir * radius * 0.62,
                pos - dir * radius * 1.38 + side * radius * (0.18 + gait * 0.05),
                radius * 0.10,
                dark,
                mid,
            );
            draw_eye(head, dir, radius * 0.46, mq::WHITE);
            mq::draw_circle(
                head.x + dir.x * radius * 0.13,
                head.y + dir.y * radius * 0.13,
                radius * 0.07,
                dark,
            );
        }
        EnemyKind::Tank => {
            // Broad armoured beetle with layered carapace, low stance and tusks.
            let shell = pos - dir * radius * 0.12;
            mq::draw_ellipse(
                shell.x,
                shell.y,
                radius * 1.13,
                radius * 0.88,
                dir.y.atan2(dir.x),
                dark,
            );
            mq::draw_ellipse(
                shell.x,
                shell.y - radius * 0.08,
                radius * 0.91,
                radius * 0.68,
                dir.y.atan2(dir.x),
                body,
            );
            for seam in [-0.52f32, 0.0, 0.52] {
                let p = shell + dir * radius * seam;
                mq::draw_ellipse(
                    p.x,
                    p.y,
                    radius * 0.19,
                    radius * 0.64,
                    dir.y.atan2(dir.x),
                    shade(body, 1.14, 1.0),
                );
            }
            for s in [-1.0f32, 1.0] {
                let hip = pos + side * s * radius * 0.66 - dir * radius * 0.35;
                let knee = hip + side * s * radius * 0.44 + Vec2::new(0.0, radius * 0.40);
                let foot = knee + dir * radius * 0.12 + Vec2::new(0.0, radius * 0.23);
                draw_art_segment(hip, knee, radius * 0.24, dark, bright);
                draw_art_segment(knee, foot, radius * 0.18, mid, bright);
                draw_art_plate(foot, radius * 0.19, 5, 0.0, dark, bright);
                let tusk = pos + dir * radius * 0.55 + side * s * radius * 0.48;
                draw_art_segment(
                    tusk,
                    tusk + dir * radius * 0.54 + side * s * radius * 0.14,
                    radius * 0.15,
                    mid,
                    bright,
                );
            }
            draw_art_plate(
                pos + dir * radius * 0.58,
                radius * 0.31,
                5,
                dir.y.atan2(dir.x),
                dark,
                bright,
            );
            draw_eye(pos + dir * radius * 0.60, dir, radius * 0.40, bright);
        }
        EnemyKind::Elite => {
            // Asymmetric champion: upright plated torso, one oversized gauntlet.
            let torso = pos - dir * radius * 0.05;
            mq::draw_ellipse(
                torso.x,
                torso.y,
                radius * 0.64,
                radius * 0.91,
                dir.y.atan2(dir.x),
                dark,
            );
            draw_art_plate(torso, radius * 0.60, 6, 0.12, body, bright);
            let head = pos - Vec2::new(0.0, radius * 0.68);
            draw_art_plate(head, radius * 0.33, 5, -0.18, mid, bright);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + side * s * radius * 0.48 - dir * radius * 0.12;
                let elbow = shoulder + side * s * radius * 0.37 + Vec2::new(0.0, radius * 0.16);
                let hand = elbow
                    + dir * radius * 0.20
                    + side * s * radius * if s > 0.0 { 0.44 } else { 0.19 };
                let limb_scale = if s > 0.0 { 1.0 } else { 0.66 };
                draw_art_segment(shoulder, elbow, radius * 0.24 * limb_scale, dark, bright);
                draw_art_segment(elbow, hand, radius * 0.19 * limb_scale, mid, bright);
                draw_art_plate(hand, radius * 0.31 * limb_scale, 5, 0.0, body, bright);
                let hip = pos + side * s * radius * 0.28 + Vec2::new(0.0, radius * 0.45);
                let boot = hip + Vec2::new(0.0, radius * 0.62) + side * s * radius * 0.10;
                draw_art_segment(hip, boot, radius * 0.17, dark, bright);
            }
            draw_art_segment(
                head - Vec2::new(radius * 0.12, radius * 0.2),
                head - Vec2::new(radius * 0.36, radius * 0.70),
                radius * 0.105,
                mid,
                bright,
            );
            draw_art_segment(
                head + Vec2::new(radius * 0.12, radius * 0.2),
                head + Vec2::new(radius * 0.52, -radius * 0.45),
                radius * 0.105,
                mid,
                bright,
            );
            draw_eye(head, dir, radius * 0.52, mq::WHITE);
        }
        EnemyKind::Boss => {
            // Dedicated base creature; the named archetype model is rendered after it.
            let torso = pos + Vec2::new(0.0, radius * 0.06);
            mq::draw_ellipse(torso.x, torso.y, radius * 0.82, radius * 0.98, 0.0, dark);
            draw_art_plate(torso, radius * 0.72, 7, time * 0.04, body, bright);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + side * s * radius * 0.60;
                let elbow = shoulder + side * s * radius * 0.43 + Vec2::new(0.0, radius * 0.22);
                let fist = elbow + side * s * radius * 0.18 + Vec2::new(0.0, radius * 0.50);
                draw_art_segment(shoulder, elbow, radius * 0.30, dark, bright);
                draw_art_segment(elbow, fist, radius * 0.24, mid, bright);
                draw_art_plate(fist, radius * 0.27, 6, 0.0, body, bright);
                let hip = pos + side * s * radius * 0.34 + Vec2::new(0.0, radius * 0.54);
                let foot = hip + Vec2::new(side.x * radius * 0.18, radius * 0.74);
                draw_art_segment(hip, foot, radius * 0.27, dark, bright);
            }
            draw_art_plate(
                pos - Vec2::new(0.0, radius * 0.62),
                radius * 0.35,
                5,
                0.0,
                mid,
                bright,
            );
            draw_eye(
                pos,
                dir,
                radius * 0.60,
                mq::Color::new(1.0, 0.92, 0.56, 1.0),
            );
        }
        EnemyKind::EmberHound => {
            // Four-footed furnace hound with muzzle, rib plates and ember tail.
            let body_pos = pos - dir * radius * 0.18;
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                radius * 0.86,
                radius * 0.47,
                dir.y.atan2(dir.x),
                dark,
            );
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y - radius * 0.06,
                radius * 0.68,
                radius * 0.34,
                dir.y.atan2(dir.x),
                body,
            );
            let head = pos + dir * radius * 0.56 - Vec2::new(0.0, radius * 0.16);
            mq::draw_ellipse(
                head.x,
                head.y,
                radius * 0.40,
                radius * 0.35,
                dir.y.atan2(dir.x),
                bright,
            );
            let muzzle = head + dir * radius * 0.30;
            mq::draw_ellipse(
                muzzle.x,
                muzzle.y,
                radius * 0.24,
                radius * 0.18,
                dir.y.atan2(dir.x),
                shade(body, 0.48, 1.0),
            );
            for s in [-1.0f32, 1.0] {
                let hip = body_pos + side * s * radius * 0.42;
                let knee = hip + dir * radius * 0.10 + Vec2::new(0.0, radius * 0.32);
                let paw = knee + Vec2::new(0.0, radius * 0.34 + gait * radius * 0.10);
                draw_art_segment(hip, knee, radius * 0.14, dark, bright);
                draw_art_segment(knee, paw, radius * 0.12, mid, bright);
                mq::draw_ellipse(paw.x, paw.y, radius * 0.19, radius * 0.12, 0.0, dark);
                let ear = head + side * s * radius * 0.22 - Vec2::new(0.0, radius * 0.18);
                draw_art_segment(
                    ear,
                    ear + side * s * radius * 0.18 - Vec2::new(0.0, radius * 0.30),
                    radius * 0.075,
                    dark,
                    bright,
                );
            }
            draw_art_segment(
                pos - dir * radius * 0.72,
                pos - dir * radius * 1.32 - Vec2::new(0.0, radius * 0.26),
                radius * 0.12,
                dark,
                bright,
            );
            glow(
                muzzle,
                radius * 0.54,
                fade(mq::Color::new(1.0, 0.42, 0.10, 1.0), 0.24),
                2,
            );
            draw_eye(
                head,
                dir,
                radius * 0.54,
                mq::Color::new(1.0, 0.93, 0.64, 1.0),
            );
        }
        EnemyKind::BriarGuard => {
            // Rooted thorn brute: braided stem, layered bark, crown of leaves.
            let trunk_top = pos - Vec2::new(0.0, radius * 0.70);
            let trunk_base = pos + Vec2::new(0.0, radius * 0.76);
            draw_art_segment(trunk_top, trunk_base, radius * 0.54, dark, mid);
            for s in [-1.0f32, 1.0] {
                let branch = pos + side * s * radius * 0.16 - Vec2::new(0.0, radius * 0.18);
                let end = branch + side * s * radius * 0.65 - Vec2::new(0.0, radius * 0.42);
                draw_art_segment(pos, branch, radius * 0.18, dark, bright);
                draw_art_segment(branch, end, radius * 0.11, mid, bright);
                mq::draw_ellipse(
                    end.x,
                    end.y,
                    radius * 0.30,
                    radius * 0.17,
                    s * 0.5,
                    shade(body, 1.3, 1.0),
                );
                for bud in 0..3 {
                    let p = end + side * s * (bud as f32 - 1.0) * radius * 0.12;
                    mq::draw_circle(p.x, p.y, radius * 0.07, bright);
                }
                let root = pos + side * s * radius * 0.20 + Vec2::new(0.0, radius * 0.48);
                draw_art_segment(
                    root,
                    root + side * s * radius * 0.43 + Vec2::new(0.0, radius * 0.25),
                    radius * 0.15,
                    dark,
                    mid,
                );
            }
            for thorn in 0..7 {
                let a = -2.7 + thorn as f32 * 0.9 + gait * 0.04;
                let from = pos + Vec2::from_angle(a) * radius * 0.48;
                let to = pos + Vec2::from_angle(a) * radius * (0.92 + (thorn % 2) as f32 * 0.16);
                draw_art_segment(from, to, radius * 0.095, mid, bright);
            }
            draw_art_plate(trunk_top, radius * 0.44, 5, 0.0, body, bright);
            draw_eye(
                trunk_top,
                dir,
                radius * 0.48,
                mq::Color::new(0.92, 1.0, 0.60, 1.0),
            );
        }
        EnemyKind::FrostWisp => {
            // Floating crystalline spirit: faceted core and translucent trailing veils.
            let bob = (time * 2.4).sin() * radius * 0.10;
            let core = pos + Vec2::new(0.0, bob);
            mq::draw_ellipse(
                core.x,
                core.y,
                radius * 0.40,
                radius * 0.65,
                dir.y.atan2(dir.x),
                fade(body, 0.55),
            );
            draw_art_plate(core, radius * 0.53, 6, time * 0.25, mid, bright);
            draw_art_plate(
                core + dir * radius * 0.12,
                radius * 0.25,
                4,
                time * -0.16,
                mq::Color::new(0.78, 0.94, 1.0, 0.92),
                mq::WHITE,
            );
            for s in [-1.0f32, 1.0] {
                let start = core + side * s * radius * 0.26;
                let midp = start - dir * radius * 0.40 + Vec2::new(0.0, radius * 0.38);
                let end = midp - dir * radius * 0.28 + Vec2::new(0.0, radius * 0.35);
                draw_art_segment(start, midp, radius * 0.09, body, bright);
                draw_art_segment(midp, end, radius * 0.045, mid, bright);
                mq::draw_circle(end.x, end.y, radius * 0.06, bright);
            }
            for shard in 0..4 {
                let a = time * 0.32 + shard as f32 * std::f32::consts::TAU / 4.0;
                let p = core + Vec2::from_angle(a) * radius * 0.90;
                draw_art_plate(p, radius * 0.16, 3, a, mid, bright);
            }
            glow(
                core,
                radius * 1.35,
                fade(mq::Color::new(0.55, 0.90, 1.0, 1.0), 0.20),
                2,
            );
        }
        EnemyKind::RiftStalker => {
            // Lank shadow assassin: narrow hood, long arms, torn split cloak.
            let torso = pos - Vec2::new(0.0, radius * 0.02);
            mq::draw_ellipse(
                torso.x,
                torso.y,
                radius * 0.38,
                radius * 0.82,
                dir.y.atan2(dir.x),
                dark,
            );
            let head = pos - Vec2::new(0.0, radius * 0.75);
            draw_art_plate(head, radius * 0.34, 5, 0.0, dark, bright);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + side * s * radius * 0.25;
                let elbow = shoulder + side * s * radius * 0.48 + Vec2::new(0.0, radius * 0.22);
                let wrist = elbow
                    + dir * radius * 0.16
                    + side * s * radius * 0.34
                    + Vec2::new(0.0, radius * 0.25);
                draw_art_segment(shoulder, elbow, radius * 0.105, mid, bright);
                draw_art_segment(elbow, wrist, radius * 0.075, dark, bright);
                draw_art_segment(
                    wrist,
                    wrist + dir * radius * 0.40 + side * s * radius * 0.08,
                    radius * 0.035,
                    bright,
                    mq::WHITE,
                );
                let panel = pos + Vec2::new(0.0, radius * 0.22) - dir * radius * 0.38
                    + side * s * radius * 0.30;
                draw_art_segment(
                    panel,
                    panel - dir * radius * 0.36 + Vec2::new(0.0, radius * 0.92),
                    radius * 0.14,
                    dark,
                    mid,
                );
                let leg = pos + side * s * radius * 0.14 + Vec2::new(0.0, radius * 0.50);
                draw_art_segment(
                    leg,
                    leg + Vec2::new(0.0, radius * 0.72),
                    radius * 0.11,
                    dark,
                    bright,
                );
            }
            draw_eye(
                head,
                dir,
                radius * 0.44,
                mq::Color::new(0.80, 0.62, 1.0, 1.0),
            );
        }
        EnemyKind::ArchiveSentinel => {
            // Floating archive reliquary: stacked rectangular plates and four glyphs.
            let core = pos - Vec2::new(0.0, radius * 0.02);
            mq::draw_rectangle(
                core.x - radius * 0.52,
                core.y - radius * 0.66,
                radius * 1.04,
                radius * 1.32,
                dark,
            );
            mq::draw_rectangle(
                core.x - radius * 0.40,
                core.y - radius * 0.54,
                radius * 0.80,
                radius * 1.08,
                body,
            );
            mq::draw_rectangle_lines(
                core.x - radius * 0.34,
                core.y - radius * 0.45,
                radius * 0.68,
                radius * 0.90,
                2.0,
                bright,
            );
            for i in 0..4 {
                let a = time * 0.25 + i as f32 * std::f32::consts::FRAC_PI_2;
                let d = Vec2::from_angle(a);
                let p = core + d * radius * 1.08;
                draw_art_plate(p, radius * 0.20, 4, a, mid, bright);
                glow_line(core + d * radius * 0.48, p, fade(bright, 0.46), 1.0);
            }
            mq::draw_circle(
                core.x,
                core.y,
                radius * 0.17,
                mq::Color::new(0.58, 0.95, 1.0, 1.0),
            );
            mq::draw_rectangle(
                core.x - radius * 0.21,
                core.y - radius * 0.08,
                radius * 0.42,
                radius * 0.16,
                dark,
            );
            mq::draw_rectangle(
                core.x - radius * 0.14,
                core.y - radius * 0.03,
                radius * 0.28,
                radius * 0.06,
                bright,
            );
        }
        EnemyKind::CrimsonDuelist => {
            // Agile blade fighter: narrow breastplate, jointed legs and twin sabres.
            let torso = pos - Vec2::new(0.0, radius * 0.08);
            mq::draw_ellipse(
                torso.x,
                torso.y,
                radius * 0.40,
                radius * 0.68,
                dir.y.atan2(dir.x),
                dark,
            );
            draw_art_plate(torso, radius * 0.39, 5, dir.y.atan2(dir.x), body, bright);
            let head = pos - Vec2::new(0.0, radius * 0.70);
            mq::draw_ellipse(head.x, head.y, radius * 0.26, radius * 0.31, 0.0, mid);
            for s in [-1.0f32, 1.0] {
                let shoulder = pos + side * s * radius * 0.29 - dir * radius * 0.10;
                let elbow = shoulder + dir * radius * 0.20 + side * s * radius * 0.25;
                let hand = elbow + dir * radius * 0.22 + side * s * radius * 0.12;
                draw_art_segment(shoulder, elbow, radius * 0.105, dark, bright);
                draw_art_segment(elbow, hand, radius * 0.075, mid, bright);
                let blade_tip = hand + dir * radius * 0.72 + side * s * radius * 0.27;
                draw_art_segment(hand, blade_tip, radius * 0.055, bright, mq::WHITE);
                let hip = pos + side * s * radius * 0.18 + Vec2::new(0.0, radius * 0.42);
                let knee = hip + Vec2::new(0.0, radius * 0.34) + dir * radius * (gait * 0.08);
                let foot = knee + Vec2::new(0.0, radius * 0.28) + dir * radius * 0.18;
                draw_art_segment(hip, knee, radius * 0.105, dark, bright);
                draw_art_segment(knee, foot, radius * 0.075, mid, bright);
            }
            draw_eye(head, dir, radius * 0.42, mq::WHITE);
        }
    }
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
#[allow(dead_code)] // kept for the future full biome-scene pass
fn draw_run_backdrop(game: &Game, screen: Vec2, time: f32, quality: arena::visual::Quality) {
    let biome = biomes::for_wave(game.wave);
    let visual = arena::visual::biome_visual_profile(biome.kind);
    let id = biome.kind.index();
    let accent = mq::Color::new(visual.accent.r, visual.accent.g, visual.accent.b, 1.0);
    let base = color(biome.background);
    let upper = mix(base, shade(accent, 0.42, 1.0), 0.19);
    let lower = shade(base, 0.42, 1.0);
    draw_vertical_gradient(0.0, 0.0, screen.x, screen.y, upper, lower);
    let horizon = screen.y * 0.69;
    let unit = (screen.y / 7.0).max(42.0);
    // Each biome has a distinct distant environment. All major silhouettes live
    // behind the arena plane; no side landmark trees or combat-space blockers.
    for layer in 0..3 {
        let par = layer as f32 + 1.0;
        let shift =
            (time * (0.035 + par * 0.018) + id as f32 * 0.31).sin() * screen.x * 0.018 * par;
        let y = horizon + layer as f32 * unit * 0.13;
        let c = fade(
            shade(accent, 0.35 + par * 0.16, 1.0),
            0.10 + layer as f32 * 0.035,
        );
        match id {
            0 => {
                // Ashen Foundry: furnace blocks and stacks
                for i in 0..7 {
                    let x = screen.x * (i as f32 / 6.0) + shift;
                    let h = unit * (0.42 + (i % 3) as f32 * 0.16);
                    mq::draw_rectangle(x - unit * 0.18, y - h, unit * 0.34, h, c);
                    mq::draw_rectangle(
                        x - unit * 0.10,
                        y - h - unit * 0.34,
                        unit * 0.18,
                        unit * 0.34,
                        fade(c, 0.85),
                    );
                }
                mq::draw_rectangle(0.0, y, screen.x, unit * 0.12, fade(c, 0.6));
            }
            1 => {
                // Verdant Rift: fractured cliffs and suspended root rock
                for i in 0..8 {
                    let x = screen.x * i as f32 / 7.0 + shift;
                    let h = unit * (0.24 + (i % 4) as f32 * 0.15);
                    mq::draw_rectangle(x - unit * 0.18, y - h, unit * 0.36, h, c);
                    mq::draw_line(
                        x - unit * 0.17,
                        y - h,
                        x + unit * 0.17,
                        y - h - unit * 0.12,
                        2.0,
                        fade(accent, 0.25),
                    );
                }
                for i in 0..5 {
                    let x = screen.x * (0.12 + i as f32 * 0.18) + shift * 0.5;
                    draw_art_plate(
                        Vec2::new(x, y - unit * (0.72 + (i % 2) as f32 * 0.2)),
                        unit * 0.11,
                        5,
                        time * 0.04,
                        fade(c, 0.4),
                        fade(accent, 0.25),
                    );
                }
            }
            2 => {
                // Frozen Sanctum: distant ice ramparts
                for i in 0..9 {
                    let x = screen.x * i as f32 / 8.0 + shift;
                    let h = unit * (0.38 + (i % 3) as f32 * 0.22);
                    mq::draw_rectangle(x - unit * 0.14, y - h, unit * 0.28, h, c);
                    mq::draw_rectangle(
                        x - unit * 0.08,
                        y - h - unit * 0.16,
                        unit * 0.16,
                        unit * 0.18,
                        fade(c, 0.8),
                    );
                }
            }
            3 => {
                // Void Core: black horizon and broken portal ellipse
                mq::draw_circle(
                    screen.x * 0.52 + shift,
                    y - unit * 0.55,
                    unit * 0.72,
                    fade(mq::BLACK, 0.62),
                );
                mq::draw_circle_lines(
                    screen.x * 0.52 + shift,
                    y - unit * 0.55,
                    unit * 0.86,
                    unit * 0.035,
                    fade(accent, 0.30),
                );
                mq::draw_circle_lines(
                    screen.x * 0.52 + shift,
                    y - unit * 0.55,
                    unit * 0.62,
                    1.4,
                    fade(accent, 0.24),
                );
                mq::draw_rectangle(0.0, y, screen.x, unit * 0.25, c);
            }
            4 => {
                // Sunken Archive: submerged colonnade
                for i in 0..10 {
                    let x = screen.x * i as f32 / 9.0 + shift;
                    let h = unit * (0.44 + (i % 2) as f32 * 0.18);
                    mq::draw_rectangle(x - unit * 0.06, y - h, unit * 0.12, h, c);
                    mq::draw_rectangle(
                        x - unit * 0.13,
                        y - h - unit * 0.07,
                        unit * 0.26,
                        unit * 0.08,
                        fade(c, 0.8),
                    );
                }
            }
            5 => {
                // Crimson Citadel: battlements
                mq::draw_rectangle(0.0, y - unit * 0.48, screen.x, unit * 0.48, c);
                for i in 0..18 {
                    let x = screen.x * i as f32 / 18.0 + shift;
                    mq::draw_rectangle(x, y - unit * 0.60, unit * 0.13, unit * 0.15, fade(c, 0.9));
                }
            }
            6 => {
                // Crystal Abyss: crystalline skyline
                for i in 0..10 {
                    let x = screen.x * i as f32 / 9.0 + shift;
                    let h = unit * (0.35 + (i % 4) as f32 * 0.18);
                    mq::draw_poly(x, y - h * 0.5, 5, unit * 0.16, h * 0.002, fade(c, 0.9));
                    mq::draw_line(x, y - h, x, y, 1.3, fade(accent, 0.28));
                }
            }
            7 => {
                // Storm Spire: towers and cloud shelf
                mq::draw_ellipse(
                    screen.x * 0.48 + shift,
                    y - unit * 0.52,
                    screen.x * 0.44,
                    unit * 0.36,
                    0.0,
                    fade(c, 0.55),
                );
                for i in 0..6 {
                    let x = screen.x * (0.08 + i as f32 * 0.17) + shift;
                    mq::draw_rectangle(
                        x - unit * 0.05,
                        y - unit * (0.4 + (i % 3) as f32 * 0.2),
                        unit * 0.1,
                        unit * 0.6,
                        c,
                    );
                }
            }
            8 => {
                // Obsidian Forge: lava vents behind black ridge
                mq::draw_rectangle(
                    0.0,
                    y - unit * 0.25,
                    screen.x,
                    unit * 0.28,
                    fade(shade(c, 0.30, c.a), 0.9),
                );
                for i in 0..8 {
                    let x = screen.x * i as f32 / 7.0 + shift;
                    mq::draw_ellipse(
                        x,
                        y - unit * 0.18,
                        unit * 0.16,
                        unit * 0.06,
                        0.0,
                        fade(mq::Color::new(1.0, 0.28, 0.08, 1.0), 0.20),
                    );
                }
            }
            9 => {
                // Astral Vault: suspended arches
                for i in 0..5 {
                    let x = screen.x * (0.12 + i as f32 * 0.19) + shift;
                    mq::draw_circle_lines(
                        x,
                        y - unit * 0.38,
                        unit * (0.30 + i as f32 * 0.02),
                        2.0,
                        fade(c, 0.75),
                    );
                }
            }
            10 => {
                // Solar Bastion: colonnaded wall
                mq::draw_rectangle(0.0, y - unit * 0.30, screen.x, unit * 0.30, c);
                for i in 0..8 {
                    let x = screen.x * i as f32 / 7.0 + shift;
                    mq::draw_rectangle(
                        x - unit * 0.05,
                        y - unit * 0.82,
                        unit * 0.10,
                        unit * 0.52,
                        fade(c, 0.8),
                    );
                }
            }
            11 => {
                // Abyssal Rift: jagged trench walls
                for i in 0..9 {
                    let x = screen.x * i as f32 / 8.0 + shift;
                    let h = unit * (0.32 + (i % 3) as f32 * 0.2);
                    mq::draw_rectangle(x - unit * 0.10, y - h, unit * 0.20, h, c);
                }
                mq::draw_circle(
                    screen.x * 0.5,
                    y - unit * 0.5,
                    unit * 0.44,
                    fade(mq::BLACK, 0.36),
                );
            }
            12 => {
                // Aether Spire: slim floating pylons
                for i in 0..9 {
                    let x = screen.x * i as f32 / 8.0 + shift;
                    let h = unit * (0.36 + (i % 3) as f32 * 0.18);
                    mq::draw_rectangle(x - unit * 0.045, y - h, unit * 0.09, h, c);
                    mq::draw_circle(x, y - h, unit * 0.09, fade(accent, 0.3));
                }
            }
            13 => {
                // Crimson Marsh: low reed-like banks and water
                mq::draw_rectangle(0.0, y - unit * 0.18, screen.x, unit * 0.20, c);
                for i in 0..14 {
                    let x = screen.x * i as f32 / 13.0 + shift;
                    mq::draw_line(
                        x,
                        y - unit * 0.18,
                        x + unit * 0.05,
                        y - unit * (0.4 + (i % 3) as f32 * 0.08),
                        2.0,
                        fade(c, 0.7),
                    );
                }
            }
            14 => {
                // Runic Sanctuary: stepped temple walls
                for i in 0..7 {
                    let x = screen.x * i as f32 / 6.0 + shift;
                    let h = unit * (0.45 + (i % 2) as f32 * 0.25);
                    mq::draw_rectangle(x - unit * 0.16, y - h, unit * 0.32, h, c);
                    mq::draw_rectangle_lines(
                        x - unit * 0.12,
                        y - h + unit * 0.1,
                        unit * 0.24,
                        h - unit * 0.2,
                        1.0,
                        fade(accent, 0.22),
                    );
                }
            }
            15 => {
                // Starlight Glade: star map horizon
                for i in 0..12 {
                    let a = i as f32 * std::f32::consts::TAU / 12.0 + time * 0.02;
                    let p = Vec2::new(screen.x * 0.5, y - unit * 0.42)
                        + Vec2::from_angle(a) * unit * 0.48;
                    mq::draw_circle(p.x, p.y, unit * 0.025, fade(accent, 0.6));
                }
                mq::draw_circle_lines(
                    screen.x * 0.5,
                    y - unit * 0.42,
                    unit * 0.56,
                    1.1,
                    fade(c, 0.7),
                );
            }
            16 => {
                // Shadow Catacomb: repeated tomb arches
                for i in 0..7 {
                    let x = screen.x * i as f32 / 6.0 + shift;
                    mq::draw_circle_lines(
                        x,
                        y - unit * 0.22,
                        unit * 0.32,
                        unit * 0.08,
                        fade(c, 0.7),
                    );
                }
                mq::draw_rectangle(0.0, y - unit * 0.18, screen.x, unit * 0.2, fade(c, 0.6));
            }
            17 => {
                // Venom Hollow: alchemical pipework
                for i in 0..6 {
                    let x = screen.x * (0.10 + i as f32 * 0.16) + shift;
                    mq::draw_line(x, y - unit * 0.9, x, y, unit * 0.055, c);
                    mq::draw_circle(x, y - unit * 0.86, unit * 0.10, fade(accent, 0.28));
                }
            }
            18 => {
                // Iron Citadel: industrial ramparts and riveted plates
                mq::draw_rectangle(0.0, y - unit * 0.34, screen.x, unit * 0.36, c);
                for i in 0..12 {
                    let x = screen.x * i as f32 / 11.0 + shift;
                    mq::draw_circle(x, y - unit * 0.20, unit * 0.025, shade(c, 1.30, c.a));
                }
            }
            19 => {
                // Frost Peak: distant ridge silhouettes
                for i in 0..6 {
                    let x = screen.x * i as f32 / 5.0 + shift;
                    let h = unit * (0.48 + (i % 3) as f32 * 0.14);
                    mq::draw_line(x - unit * 0.32, y, x, y - h, unit * 0.13, c);
                    mq::draw_line(x, y - h, x + unit * 0.32, y, unit * 0.13, fade(c, 0.8));
                }
            }
            20 => {
                // Thunder Plateau: cloud bank and lightning rods
                mq::draw_ellipse(
                    screen.x * 0.5 + shift,
                    y - unit * 0.4,
                    screen.x * 0.48,
                    unit * 0.30,
                    0.0,
                    c,
                );
                for i in 0..6 {
                    let x = screen.x * (0.10 + i as f32 * 0.16) + shift;
                    mq::draw_line(
                        x,
                        y - unit * 0.85,
                        x + unit * 0.08,
                        y - unit * 0.35,
                        1.6,
                        shade(accent, 1.30, accent.a),
                    );
                }
            }
            21 => {
                // Astral Nexus: floating prisms around a gate
                mq::draw_circle_lines(
                    screen.x * 0.5 + shift,
                    y - unit * 0.4,
                    unit * 0.58,
                    2.0,
                    fade(c, 0.7),
                );
                for i in 0..7 {
                    let a = i as f32 * std::f32::consts::TAU / 7.0;
                    let p = Vec2::new(screen.x * 0.5 + shift, y - unit * 0.4)
                        + Vec2::from_angle(a) * unit * 0.78;
                    draw_art_plate(p, unit * 0.09, 4, a, c, fade(accent, 0.7));
                }
            }
            22 => {
                // Dawn Citadel: sunrise behind layered towers
                mq::draw_circle(
                    screen.x * 0.5 + shift,
                    y - unit * 0.58,
                    unit * 0.55,
                    fade(mq::Color::new(1.0, 0.72, 0.34, 1.0), 0.12),
                );
                for i in 0..8 {
                    let x = screen.x * i as f32 / 7.0 + shift;
                    mq::draw_rectangle(
                        x - unit * 0.08,
                        y - unit * (0.34 + (i % 3) as f32 * 0.18),
                        unit * 0.16,
                        unit,
                        c,
                    );
                }
            }
            23 => {
                // Dusk Hollow: eclipse gate and low stone shelves
                mq::draw_circle(
                    screen.x * 0.5 + shift,
                    y - unit * 0.52,
                    unit * 0.60,
                    fade(mq::BLACK, 0.45),
                );
                mq::draw_circle_lines(
                    screen.x * 0.5 + shift,
                    y - unit * 0.52,
                    unit * 0.70,
                    2.0,
                    fade(accent, 0.34),
                );
                mq::draw_rectangle(0.0, y - unit * 0.12, screen.x, unit * 0.14, c);
            }
            _ => {}
        }
    }
    let star_budget = match quality {
        arena::visual::Quality::Low => 18,
        arena::visual::Quality::Medium => 32,
        arena::visual::Quality::High => 52,
        arena::visual::Quality::Ultra => 72,
    };
    for i in 0..star_budget {
        let n = i as f32;
        let depth = 0.25 + (n % 5.0) * 0.15;
        let x = (n * 613.7 + time * 4.2 * depth) % screen.x;
        let y = (n * 271.3 + time * 0.7 * depth) % (screen.y * 0.70);
        mq::draw_circle(
            x,
            y,
            (0.55 + depth) * 1.0,
            fade(
                mix(mq::Color::new(0.72, 0.82, 1.0, 1.0), accent, 0.32),
                0.42,
            ),
        );
    }
    // Atmospheric fog stays behind actors and fades before the arena floor.
    for i in 0..3 {
        let x = screen.x * (0.18 + i as f32 * 0.31) + (time * 4.0 + i as f32 * 1.7).sin() * 22.0;
        mq::draw_ellipse(
            x,
            horizon,
            screen.x * 0.27,
            unit * (0.10 + i as f32 * 0.025),
            0.0,
            fade(accent, 0.025),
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
    let id = biome.kind.index();
    let scale = game.camera.scale(screen);
    let corner = screen_pos(
        &game.camera,
        Vec2::new(-ARENA_HALF.x, -ARENA_HALF.y),
        screen,
    );
    let size = screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, ARENA_HALF.y), screen) - corner;
    let fill = fade(color(biome.grid), 0.19);
    mq::draw_rectangle(corner.x, corner.y, size.x, size.y, fill);
    let cell = 16.0;
    let cw = size.x / cell;
    let ch = size.y / cell;
    for row in 0..16 {
        for col in 0..16 {
            let x = corner.x + col as f32 * cw;
            let y = corner.y + row as f32 * ch;
            let parity = (row + col + id as i32) % 2;
            match visual.floor_pattern % 7 {
                0 if parity == 0 => {
                    mq::draw_rectangle(x, y, cw + 0.5, ch + 0.5, fade(color(biome.accent), 0.055))
                }
                1 => {
                    if row % 3 == 0 {
                        mq::draw_rectangle(
                            x,
                            y,
                            cw + 0.5,
                            ch * 0.16,
                            fade(color(biome.accent), 0.045),
                        );
                    }
                }
                2 => {
                    if col % 3 == 0 {
                        mq::draw_rectangle(
                            x,
                            y,
                            cw * 0.14,
                            ch + 0.5,
                            fade(color(biome.accent), 0.04),
                        );
                    }
                }
                3 if (row - col).rem_euclid(4) == 0 => {
                    mq::draw_rectangle(x, y, cw + 0.5, ch + 0.5, fade(color(biome.accent), 0.035))
                }
                4 if (row % 4 == 0) || (col % 4 == 0) => {
                    mq::draw_rectangle(x, y, cw + 0.5, ch + 0.5, fade(color(biome.accent), 0.032))
                }
                5 if parity == 0 => mq::draw_circle(
                    x + cw * 0.5,
                    y + ch * 0.5,
                    2.0 * scale,
                    fade(color(biome.accent), 0.06),
                ),
                6 if parity == 0 => mq::draw_rectangle(
                    x + cw * 0.12,
                    y + ch * 0.12,
                    cw * 0.76,
                    ch * 0.76,
                    fade(color(biome.accent), 0.035),
                ),
                _ => {}
            }
        }
    }
    // Fine seams and engraved floor marks are deliberately low-contrast.
    let time = mq::get_time() as f32;
    let seam = fade(color(biome.border), 0.10);
    for i in 1..8 {
        let t = i as f32 / 8.0;
        let x = corner.x + size.x * t;
        let y = corner.y + size.y * t;
        mq::draw_line(x, corner.y, x, corner.y + size.y, 0.7 * scale, seam);
        mq::draw_line(corner.x, y, corner.x + size.x, y, 0.7 * scale, seam);
    }
    let center = screen_pos(&game.camera, Vec2::ZERO, screen);
    match id {
        0 | 8 | 27 => {
            // foundry/lava: hairline heat channels
            for i in 0..5 {
                let y = center.y + (i as f32 - 2.0) * size.y * 0.11;
                glow_line(
                    Vec2::new(corner.x + size.x * 0.1, y),
                    Vec2::new(corner.x + size.x * 0.9, y + size.y * 0.025),
                    fade(color(biome.accent), 0.07),
                    1.0,
                );
            }
        }
        2 | 19 | 22 | 28 => {
            // frost: crystalline floor seams
            for i in 0..6 {
                let x = corner.x + size.x * (0.16 + i as f32 * 0.135);
                mq::draw_line(
                    x,
                    corner.y + size.y * 0.20,
                    x + size.x * 0.03,
                    center.y,
                    0.9,
                    fade(color(biome.border), 0.08),
                );
                mq::draw_line(
                    x + size.x * 0.03,
                    center.y,
                    x - size.x * 0.02,
                    corner.y + size.y * 0.80,
                    0.9,
                    fade(color(biome.border), 0.08),
                );
            }
        }
        4 | 14 | 17 => {
            // archives: small inset rectangular panels
            for row in 0..4 {
                for col in 0..4 {
                    let x = corner.x + size.x * (0.15 + col as f32 * 0.20);
                    let y = corner.y + size.y * (0.15 + row as f32 * 0.20);
                    mq::draw_rectangle_lines(
                        x,
                        y,
                        size.x * 0.10,
                        size.y * 0.10,
                        0.8,
                        fade(color(biome.border), 0.07),
                    );
                }
            }
        }
        7 | 20 | 21 => {
            // storm: sparse circuit traces
            for i in 0..5 {
                let x = corner.x + size.x * (0.15 + i as f32 * 0.16);
                let p = Vec2::new(x, corner.y + size.y * 0.20);
                let q = Vec2::new(x + size.x * 0.05, center.y);
                let e = Vec2::new(x - size.x * 0.03, corner.y + size.y * 0.80);
                glow_line(p, q, fade(color(biome.border), 0.06), 0.8);
                glow_line(q, e, fade(color(biome.border), 0.06), 0.8);
            }
        }
        3 | 11 | 23 => {
            // void regions: broken concentric floor scoring
            for i in 0..3 {
                mq::draw_circle_lines(
                    center.x,
                    center.y,
                    size.x * (0.12 + i as f32 * 0.055),
                    0.8,
                    fade(color(biome.border), 0.06),
                );
            }
        }
        _ => {
            // Other scenes use quiet floor engraving; the combat center remains clear.
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + time * 0.003;
                let d = Vec2::from_angle(a);
                let p = center + d * size.x * 0.30;
                mq::draw_circle(p.x, p.y, 1.5 * scale, fade(color(biome.border), 0.09));
            }
        }
    }
    let pulse = (time * 0.5).sin() * 0.5 + 0.5;
    mq::draw_rectangle_lines(
        corner.x - 5.0,
        corner.y - 5.0,
        size.x + 10.0,
        size.y + 10.0,
        8.0,
        fade(color(biome.border), 0.05 + pulse * 0.025),
    );
    mq::draw_rectangle_lines(corner.x, corner.y, size.x, size.y, 3.0, color(biome.border));
    mq::draw_rectangle_lines(
        corner.x + 6.0,
        corner.y + 6.0,
        size.x - 12.0,
        size.y - 12.0,
        1.0,
        fade(color(biome.border), 0.28),
    );
    let bracket = 42.0;
    for (x, y, sx, sy) in [
        (corner.x, corner.y, 1.0, 1.0),
        (corner.x + size.x, corner.y, -1.0, 1.0),
        (corner.x, corner.y + size.y, 1.0, -1.0),
        (corner.x + size.x, corner.y + size.y, -1.0, -1.0),
    ] {
        mq::draw_line(x, y, x + bracket * sx, y, 3.0, color(biome.border));
        mq::draw_line(x, y, x, y + bracket * sy, 3.0, color(biome.border));
    }
    let _ = quality;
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
    let scale = ui_scale(screen);
    let width = 150.0 * scale;
    let height = 96.0 * scale;
    let x = screen.x - width - 22.0 * scale;
    let y = 116.0 * scale;
    panel(x, y, width, height, mq::Color::new(0.34, 0.61, 0.73, 1.0));
    let inner_x = x + 7.0 * scale;
    let inner_y = y + 7.0 * scale;
    let inner_w = width - 14.0 * scale;
    let inner_h = height - 14.0 * scale;
    mq::draw_rectangle(
        inner_x,
        inner_y,
        inner_w,
        inner_h,
        mq::Color::new(0.025, 0.045, 0.07, 0.92),
    );
    let scale_x = inner_w / (2.0 * ARENA_HALF.x);
    let scale_y = inner_h / (2.0 * ARENA_HALF.y);
    let to_map = |world: Vec2| {
        mq::vec2(
            inner_x + (world.x + ARENA_HALF.x) * scale_x,
            inner_y + (world.y + ARENA_HALF.y) * scale_y,
        )
    };
    for (_, enemy) in game.enemies.iter() {
        let point = to_map(enemy.pos);
        let (radius, tint) = match enemy.kind {
            EnemyKind::Boss => (3.5 * scale, mq::Color::new(1.0, 0.28, 0.31, 1.0)),
            EnemyKind::Elite => (2.5 * scale, mq::Color::new(1.0, 0.66, 0.24, 1.0)),
            _ => (1.2 * scale, mq::Color::new(0.76, 0.39, 0.42, 0.86)),
        };
        mq::draw_circle(point.x, point.y, radius, tint);
    }
    let player = to_map(game.player.pos);
    mq::draw_circle(
        player.x,
        player.y,
        3.8 * scale,
        fade(mq::Color::new(0.37, 0.96, 0.87, 1.0), 0.38),
    );
    mq::draw_circle(
        player.x,
        player.y,
        2.2 * scale,
        mq::Color::new(0.60, 1.0, 0.94, 1.0),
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
            if let Some(archetype) = enemy.boss_archetype {
                draw_boss_telegraph_v9(pos, radius, archetype, time, enemy.boss_phase, quality);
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

fn draw_fusion_signature_v9(
    center: Vec2,
    radius: f32,
    index: usize,
    phase: f32,
    tint: mq::Color,
    quality: arena::visual::Quality,
) {
    let bright = shade(tint, 1.45, 1.0);
    let dark = shade(tint, 0.45, 1.0);
    let alpha = match quality {
        arena::visual::Quality::Low => 0.42,
        arena::visual::Quality::Medium => 0.58,
        arena::visual::Quality::High => 0.72,
        arena::visual::Quality::Ultra => 0.86,
    };
    let detail = match quality {
        arena::visual::Quality::Low => 3,
        arena::visual::Quality::Medium => 5,
        arena::visual::Quality::High => 7,
        arena::visual::Quality::Ultra => 9,
    };
    match index {
        0 => {
            // Ion rail
            glow_line(
                center - Vec2::new(radius * 1.4, 0.0),
                center + Vec2::new(radius * 1.4, 0.0),
                fade(bright, alpha),
                3.0,
            );
            for s in [-1.0f32, 1.0] {
                mq::draw_circle(
                    center.x + s * radius * 0.75,
                    center.y,
                    radius * 0.14,
                    bright,
                );
            }
        }
        1 => {
            // Thunder volley
            for i in 0..detail {
                let x = center.x + (i as f32 - detail as f32 * 0.5) * radius * 0.24;
                glow_line(
                    Vec2::new(x - radius * 0.12, center.y - radius),
                    Vec2::new(x + radius * 0.08, center.y + radius),
                    fade(tint, alpha),
                    1.5,
                );
            }
        }
        2 => {
            // Planetary breach
            for i in 0..3 {
                let a = phase * 0.18 + i as f32 * std::f32::consts::TAU / 3.0;
                let p = center + Vec2::from_angle(a) * radius * 0.68;
                mq::draw_circle_lines(p.x, p.y, radius * 0.34, 2.0, tint);
            }
            mq::draw_circle_lines(center.x, center.y, radius, 1.5, bright);
        }
        3 => {
            // Solar crown
            mq::draw_circle(center.x, center.y, radius * 0.15, bright);
            for i in 0..detail {
                let a = i as f32 * std::f32::consts::TAU / detail as f32;
                let d = Vec2::from_angle(a);
                glow_line(
                    center + d * radius * 0.22,
                    center + d * radius,
                    fade(bright, alpha),
                    1.4,
                );
            }
        }
        4 => {
            // Phantom blades
            for s in [-1.0f32, 1.0] {
                let a = phase * 0.6 + s * 0.8;
                let d = Vec2::from_angle(a);
                let p = center + d * radius;
                glow_line(
                    center - d * radius * 0.6,
                    p,
                    fade(bright, alpha),
                    radius * 0.055,
                );
            }
        }
        5 => {
            // Chain storm
            let mut last = center + Vec2::new(-radius, 0.0);
            for i in 0..detail {
                let p = center
                    + Vec2::new(
                        -radius + i as f32 * radius * 2.0 / detail as f32,
                        (i as f32 * 2.3 + phase).sin() * radius * 0.32,
                    );
                glow_line(last, p, fade(bright, alpha), 1.7);
                last = p;
            }
        }
        6 => {
            // Echo cyclone
            for i in 0..4 {
                let a = phase * 0.4 + i as f32 * std::f32::consts::TAU / 4.0;
                let p = center + Vec2::from_angle(a) * radius * 0.86;
                mq::draw_ellipse(p.x, p.y, radius * 0.34, radius * 0.14, a, tint);
            }
        }
        7 => {
            // Singularity mine
            mq::draw_circle(center.x, center.y, radius * 0.18, dark);
            for i in 0..4 {
                mq::draw_circle_lines(
                    center.x,
                    center.y,
                    radius * (0.36 + i as f32 * 0.17),
                    1.8,
                    fade(tint, alpha / (i as f32 + 1.0)),
                );
            }
        }
        8 => {
            // Ember lattice
            for i in 0..detail {
                let a = i as f32 * std::f32::consts::TAU / detail as f32;
                let d = Vec2::from_angle(a);
                let p = center + d * radius;
                mq::draw_circle(p.x, p.y, radius * 0.07, bright);
                glow_line(center + d * radius * 0.25, p, tint, 1.0);
            }
        }
        9 => {
            // Frost bloom
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                let p = center + Vec2::from_angle(a) * radius * 0.58;
                draw_art_plate(p, radius * 0.22, 4, a, tint, mq::WHITE);
            }
            mq::draw_circle_lines(center.x, center.y, radius * 0.85, 1.4, bright);
        }
        10 => {
            // Obsidian rupture
            for i in 0..5 {
                let p = center + Vec2::new((i as f32 - 2.0) * radius * 0.32, 0.0);
                glow_line(
                    p + Vec2::new(-radius * 0.1, -radius),
                    p + Vec2::new(radius * 0.12, radius),
                    tint,
                    2.0,
                );
            }
        }
        11 => {
            // Astral web
            for i in 0..detail {
                let a = i as f32 * std::f32::consts::TAU / detail as f32;
                let p = center + Vec2::from_angle(a) * radius;
                glow_line(center, p, fade(tint, alpha), 1.0);
                let q = center + Vec2::from_angle(a + 0.6) * radius * 0.82;
                glow_line(p, q, fade(bright, 0.45), 0.8);
            }
        }
        12 => {
            // Aether spiral
            let mut prev = center;
            for i in 1..=detail * 2 {
                let t = i as f32 / (detail * 2) as f32;
                let a = phase + t * std::f32::consts::TAU * 1.6;
                let p = center + Vec2::from_angle(a) * radius * t;
                glow_line(prev, p, fade(bright, alpha), 1.3);
                prev = p;
            }
        }
        13 => {
            // Solar flare
            mq::draw_circle(center.x, center.y, radius * 0.25, fade(bright, 0.8));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::from_angle(a);
                glow_line(
                    center + d * radius * 0.18,
                    center + d * radius * 1.2,
                    fade(tint, alpha),
                    2.0,
                );
            }
        }
        14 => {
            // Marsh bloom
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.0;
                let p = center + Vec2::from_angle(a) * radius * 0.5;
                mq::draw_ellipse(p.x, p.y, radius * 0.24, radius * 0.12, a, tint);
            }
            mq::draw_circle(center.x, center.y, radius * 0.18, bright);
        }
        15 => {
            // Rune sanctuary
            for i in 0..4 {
                let s = radius * (0.35 + i as f32 * 0.17);
                mq::draw_rectangle_lines(
                    center.x - s,
                    center.y - s,
                    s * 2.0,
                    s * 2.0,
                    1.3,
                    fade(tint, alpha),
                );
            }
        }
        16 => {
            // Starlight cascade
            for i in 0..detail {
                let x = center.x + (i as f32 - detail as f32 * 0.5) * radius * 0.24;
                let y = center.y + (i as f32 * 1.7 + phase).sin() * radius * 0.5;
                mq::draw_circle(x, y, radius * 0.055, bright);
                glow_line(
                    Vec2::new(x, y - radius * 0.18),
                    Vec2::new(x, y + radius * 0.18),
                    tint,
                    1.0,
                );
            }
        }
        17 => {
            // Catacomb seal
            mq::draw_circle_lines(center.x, center.y, radius, 2.0, tint);
            mq::draw_circle_lines(center.x, center.y, radius * 0.58, 1.6, bright);
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + phase * 0.08;
                let d = Vec2::from_angle(a);
                mq::draw_rectangle(
                    center.x + d.x * radius * 0.72 - radius * 0.08,
                    center.y + d.y * radius * 0.72 - radius * 0.08,
                    radius * 0.16,
                    radius * 0.16,
                    bright,
                );
            }
        }
        18 => {
            // Venom chain
            for i in 0..6 {
                let t = i as f32 / 5.0;
                let p = center
                    + Vec2::new(
                        (t - 0.5) * radius * 1.7,
                        (t * std::f32::consts::TAU + phase).sin() * radius * 0.32,
                    );
                mq::draw_circle(p.x, p.y, radius * (0.12 - 0.05 * t), tint);
            }
        }
        19 => {
            // Iron bastion
            mq::draw_rectangle_lines(
                center.x - radius * 0.7,
                center.y - radius * 0.7,
                radius * 1.4,
                radius * 1.4,
                2.0,
                tint,
            );
            mq::draw_rectangle_lines(
                center.x - radius * 0.42,
                center.y - radius * 0.42,
                radius * 0.84,
                radius * 0.84,
                1.5,
                bright,
            );
            mq::draw_circle(center.x, center.y, radius * 0.14, dark);
        }
        20 => {
            // Frost peak
            for i in 0..5 {
                let a = -1.2 + i as f32 * 0.6;
                let d = Vec2::from_angle(a);
                let p = center + d * radius * 0.55;
                draw_art_plate(p, radius * 0.20, 3, a, tint, mq::WHITE);
            }
        }
        21 => {
            // Thunder plateau
            for i in 0..3 {
                let x = center.x + (i as f32 - 1.0) * radius * 0.42;
                glow_line(
                    Vec2::new(x, center.y - radius),
                    Vec2::new(x + radius * 0.1, center.y),
                    bright,
                    2.0,
                );
                glow_line(
                    Vec2::new(x + radius * 0.1, center.y),
                    Vec2::new(x - radius * 0.1, center.y + radius),
                    tint,
                    1.5,
                );
            }
        }
        22 => {
            // Astral nexus
            for i in 0..detail {
                let a = i as f32 * std::f32::consts::TAU / detail as f32 + phase * 0.1;
                let d = Vec2::from_angle(a);
                mq::draw_circle(
                    center.x + d.x * radius,
                    center.y + d.y * radius,
                    radius * 0.06,
                    bright,
                );
                if i % 2 == 0 {
                    glow_line(center + d * radius * 0.3, center + d * radius, tint, 1.0);
                }
            }
        }
        23 => {
            // Dawn citadel
            for i in 0..4 {
                let x = center.x + (i as f32 - 1.5) * radius * 0.42;
                mq::draw_rectangle(
                    x - radius * 0.08,
                    center.y - radius * 0.66,
                    radius * 0.16,
                    radius * 1.32,
                    tint,
                );
            }
            mq::draw_circle_lines(center.x, center.y, radius * 0.62, 2.0, bright);
        }
        24 => {
            // Dusk gate
            mq::draw_circle_lines(center.x, center.y, radius * 0.96, 2.0, tint);
            mq::draw_circle(
                center.x + radius * 0.2,
                center.y - radius * 0.08,
                radius * 0.72,
                fade(dark, 0.7),
            );
            mq::draw_circle_lines(
                center.x + radius * 0.2,
                center.y - radius * 0.08,
                radius * 0.72,
                1.2,
                bright,
            );
        }
        25 => {
            // Tempest flare
            for i in 0..7 {
                let a = i as f32 * std::f32::consts::TAU / 7.0;
                let d = Vec2::from_angle(a);
                let p = center + d * radius * 0.92;
                mq::draw_circle(p.x, p.y, radius * 0.11, bright);
                glow_line(center + d * radius * 0.3, p, tint, 1.4);
            }
        }
        26 => {
            // Void mirror
            mq::draw_circle_lines(center.x, center.y, radius, 2.0, tint);
            mq::draw_line(
                center.x - radius * 0.62,
                center.y - radius * 0.62,
                center.x + radius * 0.62,
                center.y + radius * 0.62,
                2.0,
                bright,
            );
            mq::draw_line(
                center.x + radius * 0.62,
                center.y - radius * 0.62,
                center.x - radius * 0.62,
                center.y + radius * 0.62,
                2.0,
                bright,
            );
        }
        27 => {
            // Ember collapse
            mq::draw_circle(center.x, center.y, radius * 0.16, dark);
            for i in 0..5 {
                let a = i as f32 * std::f32::consts::TAU / 5.0 + phase * 0.04;
                let d = Vec2::from_angle(a);
                glow_line(
                    center + d * radius * 0.22,
                    center + d * radius * 1.1,
                    tint,
                    2.0,
                );
            }
        }
        _ => {}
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
    for fusion in active {
        let index = fusion.index().min(27);
        let profile = arena::visual::fusion_vfx_profile(index);
        let hue = index as f32;
        let tint = mq::Color::new(
            0.42 + (hue * 0.73).sin().abs() * 0.52,
            0.40 + (hue * 1.17).sin().abs() * 0.54,
            0.58 + (hue * 1.61).sin().abs() * 0.38,
            0.82,
        );
        let phase = time * (0.55 + index as f32 * 0.013) + hue * 0.67;
        let pulse = (phase * 2.2).sin() * 0.5 + 0.5;
        let radius = (profile.radius * 0.56 + pulse * 5.0) * scale;
        draw_fusion_signature_v9(center, radius, index, phase, tint, quality);
        let particle_limit = match quality {
            arena::visual::Quality::Low => 4,
            arena::visual::Quality::Medium => 7,
            arena::visual::Quality::High => 11,
            arena::visual::Quality::Ultra => 16,
        };
        for particle in 0..particle_limit {
            let a = phase * 0.72 + particle as f32 * std::f32::consts::TAU / particle_limit as f32;
            let d = Vec2::from_angle(a);
            let p = center + d * radius * (0.72 + (phase + particle as f32).sin().abs() * 0.42);
            mq::draw_circle(
                p.x,
                p.y,
                (1.4 + (particle % 3) as f32 * 0.7) * scale,
                fade(shade(tint, 1.15, 1.0), 0.22 + pulse * 0.24),
            );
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
#[allow(clippy::too_many_arguments)] // layered rig needs all transform/material inputs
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
    let side = Vec2::new(-aim.y, aim.x);
    let back = aim * -1.0;
    let cloth = shade(accent, 0.48, 1.0);
    let steel = shade(body, 0.62, 1.0);
    let mid = shade(steel, 0.90, 1.0);
    let bright = shade(accent, 1.46, 1.0);
    let gait = (time * (9.0 + character.index() as f32 * 0.45)).sin();
    let body_pos = pos + Vec2::new(aim.x * motion.lean * radius, motion.bob * radius);
    let r = radius * motion.squash;
    let heading = aim.y.atan2(aim.x);
    // The seven class rigs have different mass distribution, leg rhythm and
    // signature appendages. All are driven by the same named action contract.
    let head = match character {
        CharacterKind::Ranger => {
            // Lean scout: narrow cuirass, long legs, hood and quiver.
            for s in [-1.0f32, 1.0] {
                let hip = body_pos + back * r * 0.10 + side * s * r * 0.20;
                let knee = hip + back * r * (0.34 + gait * s * 0.10) + Vec2::new(0.0, r * 0.20);
                let foot = knee + back * r * 0.33 + Vec2::new(0.0, r * 0.12);
                draw_art_segment(hip, knee, r * 0.12, steel, bright);
                draw_art_segment(knee, foot, r * 0.09, shade(steel, 0.66, 1.0), bright);
                let shoulder = body_pos + side * s * r * 0.32 - aim * r * 0.10;
                draw_art_segment(
                    shoulder,
                    shoulder + aim * r * 0.12 + side * s * r * 0.30,
                    r * 0.13,
                    steel,
                    bright,
                );
            }
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                r * 0.48,
                r * 0.82,
                heading - std::f32::consts::FRAC_PI_2,
                fade(steel, blink),
            );
            draw_art_plate(
                body_pos,
                r * 0.43,
                5,
                heading,
                fade(cloth, blink),
                fade(bright, blink),
            );
            let h = body_pos + aim * r * 0.34 - Vec2::new(0.0, r * 0.62);
            draw_art_plate(
                h,
                r * 0.34,
                5,
                heading,
                fade(shade(bright, 0.70, bright.a), blink),
                fade(bright, blink),
            );
            // Raised hood rim + diagonal quiver.
            draw_art_segment(
                h - back * r * 0.20 + side * r * 0.18,
                h + back * r * 0.44 + side * r * 0.18,
                r * 0.085,
                cloth,
                bright,
            );
            draw_art_segment(
                body_pos + back * r * 0.43 - side * r * 0.32,
                body_pos + back * r * 0.92 - side * r * 0.10,
                r * 0.09,
                steel,
                bright,
            );
            h
        }
        CharacterKind::Juggernaut => {
            // Broad heavy frame, low centre, massive plated shoulders.
            for s in [-1.0f32, 1.0] {
                let hip = body_pos + side * s * r * 0.32 + Vec2::new(0.0, r * 0.36);
                let knee = hip + Vec2::new(0.0, r * 0.40) + back * r * 0.06;
                let boot = knee + Vec2::new(0.0, r * 0.30) + aim * r * 0.10;
                draw_art_segment(hip, knee, r * 0.25, steel, bright);
                draw_art_segment(knee, boot, r * 0.22, shade(steel, 0.62, 1.0), bright);
                let shoulder = body_pos + side * s * r * 0.50;
                let elbow = shoulder + side * s * r * 0.30 + Vec2::new(0.0, r * 0.18);
                let fist = elbow + aim * r * 0.16 + side * s * r * 0.16;
                draw_art_segment(shoulder, elbow, r * 0.30, steel, bright);
                draw_art_segment(elbow, fist, r * 0.25, steel, bright);
                draw_art_plate(shoulder, r * 0.38, 6, heading, cloth, bright);
            }
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                r * 0.78,
                r * 0.90,
                heading - std::f32::consts::FRAC_PI_2,
                fade(steel, blink),
            );
            draw_art_plate(
                body_pos,
                r * 0.66,
                6,
                heading,
                fade(cloth, blink),
                fade(bright, blink),
            );
            let h = body_pos + Vec2::new(0.0, -r * 0.64);
            draw_art_plate(h, r * 0.36, 6, 0.0, steel, bright);
            draw_art_segment(
                h - Vec2::new(r * 0.28, r * 0.18),
                h + Vec2::new(r * 0.32, r * 0.18),
                r * 0.12,
                cloth,
                bright,
            );
            h
        }
        CharacterKind::Oracle => {
            // Floating oracle: layered gown, suspended core and paired focus fins.
            let bob = (time * 2.2).sin() * r * 0.08;
            let hem = body_pos + back * r * 0.70 + Vec2::new(0.0, r * 0.64 + bob);
            let waist = body_pos + Vec2::new(0.0, r * 0.18);
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                r * 0.52,
                r * 0.74,
                heading - std::f32::consts::FRAC_PI_2,
                fade(cloth, blink),
            );
            draw_art_segment(waist, hem, r * 0.44, shade(cloth, 0.72, 1.0), bright);
            draw_art_segment(
                waist + side * r * 0.18,
                hem + side * r * 0.34,
                r * 0.11,
                cloth,
                bright,
            );
            draw_art_segment(
                waist - side * r * 0.18,
                hem - side * r * 0.34,
                r * 0.11,
                cloth,
                bright,
            );
            let h = body_pos - Vec2::new(0.0, r * 0.58);
            mq::draw_circle(h.x, h.y, r * 0.30, fade(steel, blink));
            mq::draw_circle_lines(h.x, h.y, r * 0.44, 1.5, fade(bright, blink));
            for s in [-1.0f32, 1.0] {
                let p = body_pos + side * s * r * 0.80 - back * r * 0.12;
                draw_art_plate(p, r * 0.25, 4, time * 0.25 * s, cloth, bright);
                glow_line(body_pos, p, fade(bright, 0.45), 1.0);
            }
            h
        }
        CharacterKind::Arcanist => {
            // Tall caster: asymmetric mantle and staff-bearing arm.
            for s in [-1.0f32, 1.0] {
                let shoulder = body_pos + side * s * r * 0.32;
                let elbow = shoulder + side * s * r * 0.22 + Vec2::new(0.0, r * 0.30);
                let hand = elbow + Vec2::new(0.0, r * 0.18) + aim * r * 0.14;
                draw_art_segment(shoulder, elbow, r * 0.15, steel, bright);
                draw_art_segment(elbow, hand, r * 0.10, cloth, bright);
            }
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                r * 0.55,
                r * 0.90,
                heading - std::f32::consts::FRAC_PI_2,
                fade(cloth, blink),
            );
            draw_art_plate(body_pos, r * 0.42, 5, heading, steel, bright);
            let h = body_pos - Vec2::new(0.0, r * 0.65);
            draw_art_plate(h, r * 0.34, 5, -std::f32::consts::FRAC_PI_2, cloth, bright);
            let staff = body_pos + side * r * 0.76 + back * r * 0.18;
            draw_art_segment(
                staff,
                staff - Vec2::new(0.0, r * 1.42),
                r * 0.07,
                steel,
                bright,
            );
            draw_art_plate(
                staff - Vec2::new(0.0, r * 1.46),
                r * 0.20,
                4,
                time * 0.28,
                bright,
                mq::WHITE,
            );
            for i in 0..3 {
                let a = time * 1.5 + i as f32 * std::f32::consts::TAU / 3.0;
                let p = body_pos + Vec2::from_angle(a) * r * 1.08;
                mq::draw_circle(p.x, p.y, r * 0.07, fade(bright, blink));
            }
            h
        }
        CharacterKind::Vanguard => {
            // Defensive knight: upright torso and independent shield arm.
            for s in [-1.0f32, 1.0] {
                let hip = body_pos + side * s * r * 0.27 + Vec2::new(0.0, r * 0.38);
                let knee = hip + Vec2::new(0.0, r * 0.36);
                let foot = knee + Vec2::new(0.0, r * 0.30);
                draw_art_segment(hip, knee, r * 0.20, steel, bright);
                draw_art_segment(knee, foot, r * 0.17, steel, bright);
                let shoulder = body_pos + side * s * r * 0.43;
                draw_art_segment(
                    shoulder,
                    shoulder + Vec2::new(s * r * 0.18, r * 0.30),
                    r * 0.20,
                    steel,
                    bright,
                );
            }
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                r * 0.66,
                r * 0.84,
                heading - std::f32::consts::FRAC_PI_2,
                fade(steel, blink),
            );
            draw_art_plate(
                body_pos,
                r * 0.58,
                5,
                heading,
                fade(cloth, blink),
                fade(bright, blink),
            );
            let shield = body_pos + aim * r * 0.68 + side * r * 0.72;
            draw_art_plate(
                shield,
                r * 0.58,
                5,
                heading,
                shade(accent, 0.72, 1.0),
                bright,
            );
            let h = body_pos - Vec2::new(0.0, r * 0.62);
            draw_art_plate(h, r * 0.34, 6, heading, steel, bright);
            h
        }
        CharacterKind::Engineer => {
            // Utility rig: compact core, heavy tool-pack and articulated drone arm.
            for s in [-1.0f32, 1.0] {
                let hip = body_pos + side * s * r * 0.24 + Vec2::new(0.0, r * 0.32);
                let knee = hip + Vec2::new(s * r * 0.08, r * 0.34 + gait * s * r * 0.08);
                let foot = knee + Vec2::new(s * r * 0.05, r * 0.28);
                draw_art_segment(hip, knee, r * 0.15, steel, bright);
                draw_art_segment(knee, foot, r * 0.12, steel, bright);
                let arm = body_pos + side * s * r * 0.42;
                draw_art_segment(
                    arm,
                    arm + side * s * r * 0.28 + Vec2::new(0.0, r * 0.25),
                    r * 0.13,
                    steel,
                    bright,
                );
            }
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                r * 0.56,
                r * 0.72,
                heading - std::f32::consts::FRAC_PI_2,
                fade(steel, blink),
            );
            draw_art_plate(
                body_pos,
                r * 0.48,
                6,
                heading,
                fade(cloth, blink),
                fade(bright, blink),
            );
            let pack = body_pos + back * r * 0.68 - side * r * 0.16;
            draw_art_plate(pack, r * 0.42, 6, 0.2, steel, bright);
            for i in 0..3 {
                let p = pack + Vec2::new(0.0, (i as f32 - 1.0) * r * 0.18);
                mq::draw_circle(
                    p.x,
                    p.y,
                    r * 0.055,
                    fade(mq::Color::new(0.30, 0.96, 1.0, 1.0), blink),
                );
            }
            let h = body_pos - Vec2::new(0.0, r * 0.58);
            draw_art_plate(h, r * 0.31, 5, 0.0, mid, bright);
            h
        }
        CharacterKind::Chronomancer => {
            // Time-bender: elongated split mantle and offset clock rings.
            let hem = body_pos + back * r * 0.84 + Vec2::new(0.0, r * 0.60);
            mq::draw_ellipse(
                body_pos.x,
                body_pos.y,
                r * 0.48,
                r * 0.75,
                heading - std::f32::consts::FRAC_PI_2,
                fade(cloth, blink),
            );
            for s in [-1.0f32, 1.0] {
                let shoulder = body_pos + side * s * r * 0.26;
                let tip = hem + side * s * r * (0.55 + motion.cloak * 0.22);
                draw_art_segment(shoulder, tip, r * 0.15, cloth, bright);
                let arm = shoulder + side * s * r * 0.36;
                draw_art_segment(shoulder, arm, r * 0.12, steel, bright);
                mq::draw_circle_lines(tip.x, tip.y, r * 0.18, 1.1, fade(bright, 0.6));
            }
            let h = body_pos - Vec2::new(0.0, r * 0.66);
            draw_art_plate(h, r * 0.33, 5, time * 0.08, steel, bright);
            mq::draw_circle_lines(
                body_pos.x,
                body_pos.y,
                r * 1.18,
                1.5,
                fade(mq::Color::new(0.52, 0.84, 1.0, 1.0), blink),
            );
            mq::draw_circle_lines(
                body_pos.x,
                body_pos.y,
                r * 1.48,
                1.0,
                fade(mq::Color::new(1.0, 0.80, 0.36, 1.0), blink),
            );
            for i in 0..4 {
                let a = time * 0.6 + i as f32 * std::f32::consts::FRAC_PI_2;
                let p = body_pos + Vec2::from_angle(a) * r * 1.48;
                draw_art_plate(p, r * 0.11, 4, a, accent, bright);
            }
            h
        }
    };
    // Victory is a raised, stable pose; other actions retain their own kinetic accent.
    match action {
        arena::visual::HeroAction::Victory => {
            let arm = body_pos + side * r * 0.34;
            draw_art_segment(
                arm,
                arm - side * r * 0.22 - Vec2::new(0.0, r * 0.86),
                r * 0.11,
                steel,
                bright,
            );
            mq::draw_circle_lines(
                body_pos.x,
                body_pos.y - r * 0.20,
                r * 1.06,
                1.4,
                fade(bright, 0.65 * blink),
            );
        }
        arena::visual::HeroAction::Attack => {
            let arm = body_pos + aim * r * 0.28 + side * r * 0.35;
            let strike = arm + aim * r * (0.62 + motion.recoil * 0.36);
            draw_art_segment(arm, strike, r * 0.10, steel, bright);
            glow_line(
                arm + side * r * 0.12,
                strike + side * r * 0.14,
                fade(bright, 0.40 * motion.trail * blink),
                1.4,
            );
        }
        arena::visual::HeroAction::Hurt => {
            mq::draw_circle_lines(
                body_pos.x,
                body_pos.y,
                r * 1.10,
                1.6,
                fade(mq::WHITE, 0.55 * blink),
            );
        }
        arena::visual::HeroAction::Dash => {
            for i in 1..=3 {
                let p = body_pos - back * r * (i as f32 * 0.44);
                mq::draw_ellipse(
                    p.x,
                    p.y,
                    r * (0.38 - i as f32 * 0.06),
                    r * 0.72,
                    heading,
                    fade(accent, 0.12 * blink),
                );
            }
        }
        arena::visual::HeroAction::Idle
        | arena::visual::HeroAction::Run
        | arena::visual::HeroAction::Death => {}
    }
    // Armour seams and a restrained rim keep each silhouette readable at LOD.
    mq::draw_ellipse_lines(
        body_pos.x,
        body_pos.y,
        r * 0.70,
        r * 0.98,
        heading - std::f32::consts::FRAC_PI_2,
        1.0,
        fade(bright, 0.32 * blink),
    );
    glow(body_pos, r * 1.22, fade(accent, 0.045 * blink), 1);
    let _ = side;
    head
}

#[allow(clippy::too_many_arguments)] // muzzle/aim/material inputs are distinct
fn draw_weapon_discharge_v9(
    center: Vec2,
    muzzle: Vec2,
    aim: Vec2,
    radius: f32,
    scale: f32,
    weapon: WeaponKind,
    strength: f32,
    time: f32,
    quality: arena::visual::Quality,
) {
    let strength = strength.clamp(0.0, 1.0);
    if strength <= 0.01 {
        return;
    }
    let side = Vec2::new(-aim.y, aim.x);
    let tint = color(weapon.color());
    let bright = shade(tint, 1.55, 1.0);
    let detail = match quality {
        arena::visual::Quality::Low => 2,
        arena::visual::Quality::Medium => 3,
        arena::visual::Quality::High => 5,
        arena::visual::Quality::Ultra => 7,
    };
    match weapon {
        WeaponKind::Pistol => {
            let end = muzzle + aim * radius * (2.1 + strength * 0.8);
            glow_line(muzzle, end, fade(bright, 0.48 * strength), 2.1 * scale);
            mq::draw_circle(end.x, end.y, radius * 0.11 * strength, bright);
            mq::draw_circle_lines(
                muzzle.x,
                muzzle.y,
                radius * (0.25 + strength * 0.10),
                1.0,
                fade(mq::WHITE, 0.5 * strength),
            );
        }
        WeaponKind::Shotgun => {
            for i in 0..detail {
                let t = i as f32 / (detail - 1).max(1) as f32;
                let spread = (t - 0.5) * 0.72;
                let ray = safe_dir(aim + side * spread);
                let end = muzzle + ray * radius * (2.0 + strength * 1.1);
                glow_line(
                    muzzle + side * spread * radius * 0.10,
                    end,
                    fade(tint, 0.42 * strength),
                    1.4 * scale,
                );
                mq::draw_circle(end.x, end.y, radius * 0.055 * strength, bright);
            }
            mq::draw_circle_lines(
                muzzle.x,
                muzzle.y,
                radius * (0.52 + strength * 0.12),
                1.5,
                fade(bright, 0.44 * strength),
            );
        }
        WeaponKind::Orbit => {
            for s in [-1.0f32, 1.0] {
                let orb = center + side * s * radius * (0.72 + 0.12 * (time * 3.0).sin());
                mq::draw_circle(orb.x, orb.y, radius * 0.18, fade(bright, 0.78 * strength));
                mq::draw_circle_lines(orb.x, orb.y, radius * 0.28, 1.2, fade(tint, 0.7 * strength));
                glow_line(center, orb, fade(tint, 0.15 * strength), 1.0);
            }
            mq::draw_circle_lines(
                center.x,
                center.y,
                radius * (1.15 + strength * 0.12),
                1.2,
                fade(tint, 0.30 * strength),
            );
        }
        WeaponKind::Aura => {
            for ring in 0..detail {
                let rr = radius * (0.88 + ring as f32 * 0.22 + strength * 0.16);
                mq::draw_circle_lines(
                    center.x,
                    center.y,
                    rr,
                    1.3 * scale,
                    fade(tint, 0.40 * strength / (ring as f32 + 1.0)),
                );
            }
            for i in 0..detail * 2 {
                let a = time * 0.5 + i as f32 * std::f32::consts::TAU / (detail * 2) as f32;
                let p = center + Vec2::from_angle(a) * radius * (1.12 + strength * 0.18);
                mq::draw_circle(p.x, p.y, radius * 0.045 * strength, bright);
            }
        }
        WeaponKind::Knife => {
            let sweep = 0.68 + strength * 0.34;
            let left = Vec2::from_angle(aim.y.atan2(aim.x) - sweep) * radius * 1.25;
            let right = Vec2::from_angle(aim.y.atan2(aim.x) + sweep) * radius * 1.25;
            let a = center + left;
            let b = center + right;
            mq::draw_circle_lines(
                center.x,
                center.y,
                radius * 1.18,
                2.4 * scale,
                fade(bright, 0.40 * strength),
            );
            glow_line(
                a,
                center + aim * radius * 0.70,
                fade(tint, 0.48 * strength),
                1.6 * scale,
            );
            glow_line(
                center + aim * radius * 0.70,
                b,
                fade(bright, 0.48 * strength),
                1.6 * scale,
            );
        }
        WeaponKind::Lightning => {
            let mut last = muzzle;
            for i in 0..detail + 2 {
                let t = (i + 1) as f32 / (detail + 2) as f32;
                let p = muzzle
                    + aim * radius * (0.25 + t * 2.35)
                    + side * ((time * 13.0 + i as f32 * 1.7).sin() * radius * 0.20 * strength);
                glow_line(last, p, fade(bright, 0.72 * strength), 1.7 * scale);
                last = p;
            }
            for s in [-1.0f32, 1.0] {
                let split = last + side * s * radius * 0.34;
                glow_line(last, split, fade(tint, 0.50 * strength), 1.0 * scale);
                mq::draw_circle(split.x, split.y, radius * 0.06 * strength, bright);
            }
        }
        WeaponKind::Boomerang => {
            let angle = aim.y.atan2(aim.x) + time * 0.45;
            let mut last = center + Vec2::from_angle(angle) * radius * 0.50;
            for i in 1..=detail * 2 {
                let t = i as f32 / (detail * 2) as f32;
                let a = angle + t * std::f32::consts::PI * 1.45;
                let p = center + Vec2::from_angle(a) * radius * (0.55 + t * 0.65);
                glow_line(last, p, fade(tint, 0.52 * strength), 1.7 * scale);
                last = p;
            }
            mq::draw_circle(last.x, last.y, radius * 0.08 * strength, bright);
        }
        WeaponKind::Mine => {
            mq::draw_circle(
                center.x,
                center.y,
                radius * (0.34 + strength * 0.20),
                fade(tint, 0.12 * strength),
            );
            for ring in 0..detail {
                let rr = radius * (0.54 + ring as f32 * 0.20 + strength * 0.12);
                mq::draw_circle_lines(
                    center.x,
                    center.y,
                    rr,
                    1.5 * scale,
                    fade(tint, 0.58 * strength / (ring as f32 + 1.0)),
                );
            }
            for i in 0..detail * 2 {
                let a = i as f32 * std::f32::consts::TAU / (detail * 2) as f32;
                let d = Vec2::from_angle(a);
                glow_line(
                    center + d * radius * 0.45,
                    center + d * radius * (0.88 + strength * 0.38),
                    fade(bright, 0.62 * strength),
                    1.2 * scale,
                );
            }
        }
    }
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
    let action = if matches!(&game.state, State::Victory) {
        arena::visual::HeroAction::Victory
    } else if game.player.hp <= 0.0 {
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
    // Eight weapon families keep their own discharge language.
    if game.shooting || game.muzzle_flash > 0.02 {
        draw_weapon_discharge_v9(
            pos,
            muzzle,
            weapon_aim,
            radius,
            scale,
            weapon,
            game.muzzle_flash
                .max(if game.shooting { 0.42 } else { 0.0 }),
            time,
            quality,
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
    let scale = ui_scale(screen);
    let x = 22.0 * scale;
    let y = screen.y - 214.0 * scale;
    let size = 56.0 * scale;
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
    panel(x, y, size, size, accent);
    let progress = game.ability_progress();
    mq::draw_rectangle(
        x + 3.0 * scale,
        y + size - (size - 6.0 * scale) * progress - 3.0 * scale,
        size - 6.0 * scale,
        (size - 6.0 * scale) * progress,
        mq::Color::new(0.30, 0.85, 0.72, 0.45),
    );
    mq::draw_text(
        "РЫВОК",
        x + 5.0 * scale,
        y + 22.0 * scale,
        15.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        if ready { "SPACE" } else { "..." },
        x + 5.0 * scale,
        y + 42.0 * scale,
        13.0 * scale,
        accent,
    );
}

fn draw_hud(game: &Game, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let dim = mq::Color::new(0.65, 0.73, 0.82, 1.0);
    let bright = mq::Color::new(0.91, 0.95, 0.99, 1.0);
    let coin = color(COLOR_COIN);
    let top_h = 116.0 * scale;
    draw_vertical_gradient(
        0.0,
        0.0,
        screen.x,
        top_h,
        mq::Color::new(0.012, 0.02, 0.035, 0.92),
        mq::Color::new(0.012, 0.02, 0.035, 0.0),
    );
    let hp_x = 22.0 * scale;
    let hp_y = 18.0 * scale;
    let hp_w = 286.0 * scale;
    let hp_h = 22.0 * scale;
    panel(
        hp_x,
        hp_y,
        330.0 * scale,
        66.0 * scale,
        mq::Color::new(0.62, 0.38, 0.43, 1.0),
    );
    mq::draw_text(
        format!(
            "ЗДОРОВЬЕ  {:.0} / {:.0}",
            game.player.hp.ceil(),
            game.player.max_hp
        ),
        hp_x + 14.0 * scale,
        hp_y + 22.0 * scale,
        12.0 * scale,
        bright,
    );
    mq::draw_rectangle(
        hp_x + 14.0 * scale,
        hp_y + 32.0 * scale,
        hp_w,
        hp_h,
        mq::Color::new(0.12, 0.10, 0.14, 1.0),
    );
    let hp_fill = hp_w * game.hp_fraction();
    draw_vertical_gradient(
        hp_x + 14.0 * scale,
        hp_y + 32.0 * scale,
        hp_fill,
        hp_h,
        mq::Color::new(0.98, 0.48, 0.43, 1.0),
        mq::Color::new(0.68, 0.13, 0.22, 1.0),
    );
    for tick in 1..8 {
        let tx = hp_x + 14.0 * scale + hp_w * tick as f32 / 8.0;
        mq::draw_line(
            tx,
            hp_y + 32.0 * scale,
            tx,
            hp_y + 54.0 * scale,
            1.0 * scale,
            mq::Color::new(0.03, 0.04, 0.06, 0.42),
        );
    }
    let wave_text = if game.endless {
        format!("ВОЛНА {}  /  БЕСКОНЕЧНО", game.wave)
    } else {
        format!("ВОЛНА {}  /  {}", game.wave, WAVES_TO_WIN)
    };
    let wave_w = mq::measure_text(&wave_text, None, (20.0 * scale) as u16, 1.0).width;
    mq::draw_text(
        wave_text,
        (screen.x - wave_w) * 0.5,
        38.0 * scale,
        20.0 * scale,
        bright,
    );
    let shown_time = if game.endless {
        game.elapsed
    } else {
        game.time_left()
    };
    let timer = format!(
        "{:02}:{:02}",
        shown_time as u32 / 60,
        shown_time as u32 % 60
    );
    let timer_w = mq::measure_text(&timer, None, (16.0 * scale) as u16, 1.0).width;
    mq::draw_text(
        timer,
        (screen.x - timer_w) * 0.5,
        62.0 * scale,
        16.0 * scale,
        dim,
    );
    let right_x = screen.x * 0.69;
    let stats_w = screen.x * 0.16;
    panel(
        right_x,
        18.0 * scale,
        stats_w,
        66.0 * scale,
        mq::Color::new(0.42, 0.67, 0.76, 1.0),
    );
    mq::draw_text(
        format!("ЗОЛОТО  {}", game.gold_earned()),
        right_x + 14.0 * scale,
        41.0 * scale,
        13.0 * scale,
        coin,
    );
    mq::draw_text(
        format!("УБИЙСТВА  {}  •  УР. {}", game.kills, game.level),
        right_x + 14.0 * scale,
        65.0 * scale,
        11.0 * scale,
        bright,
    );
    let biome = biomes::for_wave(game.wave);
    let event = arena::arena_events::for_wave(game.wave, biome.kind);
    let contract = &game.contract;
    let status = if contract.completed {
        format!(
            "{}  •  {}  •  КОНТРАКТ ВЫПОЛНЕН +{}",
            biome.name, event.name, contract.reward
        )
    } else {
        format!(
            "{}  •  {}  •  {} {}",
            biome.name,
            event.name,
            contract.title(),
            contract.progress_text()
        )
    };
    draw_text_clipped(
        &status,
        22.0 * scale,
        106.0 * scale,
        11.0 * scale,
        color(biome.accent),
        screen.x * 0.62,
    );
    if let Some(fraction) = game.boss_hp_fraction() {
        let bar_w = screen.x * 0.46;
        let x = (screen.x - bar_w) * 0.5;
        let y = 132.0 * scale;
        mq::draw_rectangle(
            x,
            y,
            bar_w,
            12.0 * scale,
            mq::Color::new(0.10, 0.05, 0.08, 0.95),
        );
        draw_vertical_gradient(
            x,
            y,
            bar_w * fraction,
            12.0 * scale,
            mq::Color::new(1.0, 0.44, 0.39, 1.0),
            mq::Color::new(0.62, 0.09, 0.19, 1.0),
        );
        mq::draw_rectangle_lines(
            x,
            y,
            bar_w,
            12.0 * scale,
            1.0 * scale,
            mq::Color::new(0.85, 0.55, 0.52, 0.75),
        );
        let profile = game
            .boss
            .and_then(|id| game.enemies.get(id))
            .and_then(|enemy| enemy.boss_archetype)
            .map(|boss| boss.profile());
        if let Some(profile) = profile {
            draw_text_clipped(
                profile.name,
                x,
                y - 5.0 * scale,
                10.5 * scale,
                mq::Color::new(1.0, 0.72, 0.65, 1.0),
                bar_w * 0.70,
            );
        }
    }
    let chips_y = screen.y - 104.0 * scale;
    let mut chip_x = 106.0 * scale;
    for weapon in &game.weapons {
        let label = format!("{} {}", weapon.display_name(), weapon.level);
        let measured = mq::measure_text(&label, None, (11.5 * scale) as u16, 1.0).width;
        let width = measured + 20.0 * scale;
        if chip_x + width > screen.x - 200.0 * scale {
            break;
        }
        let tint = if weapon.evolved {
            mq::Color::new(1.0, 0.82, 0.36, 1.0)
        } else {
            color(weapon.kind.color())
        };
        panel(chip_x, chips_y, width, 27.0 * scale, tint);
        mq::draw_text(
            label,
            chip_x + 10.0 * scale,
            chips_y + 18.0 * scale,
            11.5 * scale,
            bright,
        );
        chip_x += width + 6.0 * scale;
    }
    let passives_y = screen.y - 72.0 * scale;
    let mut passive_x = 106.0 * scale;
    for passive in game.passives.iter() {
        let label = format!("{} {}", passive.kind.name(), passive.level);
        let measured = mq::measure_text(&label, None, (10.5 * scale) as u16, 1.0).width;
        let width = measured + 18.0 * scale;
        if passive_x + width > screen.x - 190.0 * scale {
            break;
        }
        panel(
            passive_x,
            passives_y,
            width,
            23.0 * scale,
            mq::Color::new(0.38, 0.51, 0.67, 1.0),
        );
        mq::draw_text(
            label,
            passive_x + 9.0 * scale,
            passives_y + 16.0 * scale,
            10.5 * scale,
            dim,
        );
        passive_x += width + 5.0 * scale;
    }
    let synergies = game.active_synergies();
    if !synergies.is_empty() {
        let mut label = String::from("СИНЕРГИИ  ");
        for (index, synergy) in synergies.iter().take(3).enumerate() {
            if index > 0 {
                label.push_str("  •  ");
            }
            label.push_str(synergy.name());
        }
        draw_text_clipped(
            &label,
            106.0 * scale,
            screen.y - 126.0 * scale,
            10.5 * scale,
            mq::Color::new(0.95, 0.80, 0.43, 1.0),
            screen.x * 0.55,
        );
    }
    let xp_y = screen.y - 27.0 * scale;
    let xp_w = screen.x - 44.0 * scale;
    mq::draw_rectangle(
        22.0 * scale,
        xp_y,
        xp_w,
        9.0 * scale,
        mq::Color::new(0.08, 0.11, 0.16, 1.0),
    );
    let xp_fill = xp_w * game.xp_fraction();
    draw_vertical_gradient(
        22.0 * scale,
        xp_y,
        xp_fill,
        9.0 * scale,
        mq::Color::new(0.48, 0.98, 0.87, 1.0),
        mq::Color::new(0.19, 0.58, 0.78, 1.0),
    );
    for tick in 1..12 {
        let tx = 22.0 * scale + xp_w * tick as f32 / 12.0;
        mq::draw_line(
            tx,
            xp_y,
            tx,
            xp_y + 9.0 * scale,
            1.0 * scale,
            mq::Color::new(0.02, 0.04, 0.06, 0.38),
        );
    }
    mq::draw_text(
        format!("ОПЫТ  {:.0} / {:.0}", game.xp, game.xp_next),
        25.0 * scale,
        xp_y - 5.0 * scale,
        10.0 * scale,
        dim,
    );
    let hint = if game.curse_stacks > 0 {
        format!(
            "ПРОКЛЯТИЕ {}/5  •  {}  •  {}",
            game.curse_stacks,
            game.mutator.name(),
            game.realm_trial.name
        )
    } else {
        format!("{}  •  {}", game.mutator.name(), game.realm_trial.name)
    };
    draw_text_clipped(
        &hint,
        screen.x * 0.56,
        screen.y - 48.0 * scale,
        9.5 * scale,
        dim,
        screen.x * 0.38,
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
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.012, 0.018, 0.032, 0.90),
    );
    draw_background_stars(screen);
    mq::draw_text(
        "АРСЕНАЛ МЕЖДУ ВОЛНАМИ",
        screen.x * 0.08,
        screen.y * 0.17,
        34.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        format!("ВОЛНА {} ЗАВЕРШЕНА", game.wave),
        screen.x * 0.082,
        screen.y * 0.205,
        13.0 * scale,
        mq::Color::new(0.63, 0.75, 0.85, 1.0),
    );
    mq::draw_text(
        format!("ЗОЛОТО  {}", game.earned_gold),
        screen.x * 0.78,
        screen.y * 0.18,
        19.0 * scale,
        color(COLOR_COIN),
    );
    if let Some(shop) = &game.shop {
        let rects = intermission_shop_card_rects(screen, shop.offers.len());
        let mouse = mq::mouse_position();
        let focus = SHOP_FOCUS.load(Ordering::Relaxed) % shop.offers.len().max(1);
        for (index, offer) in shop.offers.iter().enumerate() {
            let rect = rects[index];
            let affordable = game.earned_gold >= offer.price as u64;
            let hovered = rect.contains(mouse);
            let active = index == focus || hovered;
            let accent = if affordable {
                mq::Color::new(0.40, 0.91, 0.80, 1.0)
            } else {
                mq::Color::new(0.51, 0.56, 0.64, 1.0)
            };
            panel(rect.x, rect.y, rect.w, rect.h, accent);
            if active {
                mq::draw_rectangle_lines(
                    rect.x + 2.0 * scale,
                    rect.y + 2.0 * scale,
                    rect.w - 4.0 * scale,
                    rect.h - 4.0 * scale,
                    2.4 * scale,
                    mq::Color::new(1.0, 0.82, 0.42, 1.0),
                );
            }
            mq::draw_circle(
                rect.x + 30.0 * scale,
                rect.y + 34.0 * scale,
                17.0 * scale,
                fade(accent, 0.2),
            );
            mq::draw_text(
                format!("{}", index + 1),
                rect.x + 23.0 * scale,
                rect.y + 41.0 * scale,
                18.0 * scale,
                accent,
            );
            draw_text_clipped(
                offer.item.name(),
                rect.x + 58.0 * scale,
                rect.y + 34.0 * scale,
                15.0 * scale,
                if affordable {
                    mq::WHITE
                } else {
                    mq::Color::new(0.60, 0.65, 0.72, 1.0)
                },
                rect.w - 72.0 * scale,
            );
            draw_wrapped_text(
                offer.item.description(),
                rect.x + 16.0 * scale,
                rect.y + 68.0 * scale,
                11.0 * scale,
                mq::Color::new(0.68, 0.77, 0.86, 1.0),
                rect.w - 32.0 * scale,
                15.0 * scale,
                3,
            );
            mq::draw_text(
                format!("{} ЗОЛОТА", offer.price),
                rect.x + 16.0 * scale,
                rect.y + rect.h - 14.0 * scale,
                13.0 * scale,
                if affordable {
                    color(COLOR_COIN)
                } else {
                    mq::Color::new(0.75, 0.51, 0.46, 1.0)
                },
            );
            mq::draw_text(
                if affordable {
                    "ДОСТУПНО"
                } else {
                    "НЕДОСТАТОЧНО ЗОЛОТА"
                },
                rect.x + rect.w - 132.0 * scale,
                rect.y + rect.h - 14.0 * scale,
                9.0 * scale,
                if affordable {
                    accent
                } else {
                    mq::Color::new(0.70, 0.54, 0.52, 1.0)
                },
            );
        }
        let action = shop_action_rects(screen);
        draw_action_button(
            action[0],
            &format!(
                "ОБНОВИТЬ  •  {} ЗОЛ.",
                shop.reroll_cost(game.stats.reroll_discount)
            ),
            mq::Color::new(0.72, 0.60, 0.96, 1.0),
            pointer_hover(action[0]),
        );
        draw_action_button(
            action[1],
            "К СЛЕДУЮЩЕЙ ВОЛНЕ",
            mq::Color::new(0.42, 0.91, 0.78, 1.0),
            pointer_hover(action[1]),
        );
        if let Some(index) = rects
            .iter()
            .take(shop.offers.len())
            .position(|rect| rect.contains(mouse))
        {
            if let Some(offer) = shop.offers.get(index) {
                let box_y = screen.y * 0.61;
                draw_wrapped_text(
                    &format!("{}  —  {}", offer.item.name(), offer.item.description()),
                    screen.x * 0.22,
                    box_y,
                    13.0 * scale,
                    mq::Color::new(0.85, 0.90, 0.96, 1.0),
                    screen.x * 0.56,
                    17.0 * scale,
                    2,
                );
            }
        }
        mq::draw_text(
            "1–4 — выбрать  •  R — обновить  •  S / Enter — продолжить  •  Tab — фокус",
            screen.x * 0.24,
            screen.y * 0.92,
            11.0 * scale,
            mq::Color::new(0.53, 0.63, 0.75, 1.0),
        );
    }
}

fn draw_choice_icon(choice: &Choice, center: Vec2, size: f32, time: f32, accent: mq::Color) {
    match choice {
        Choice::Weapon(kind) => draw_weapon_glyph(*kind, center, size * 1.35, color(kind.color())),
        Choice::Gear(kind, _) => draw_gear_preview(*kind, center, size, time),
        Choice::Relic(kind) => {
            glow(center, size * 1.3, fade(color(kind.color()), 0.20), 2);
            mq::draw_circle(center.x, center.y, size * 0.55, color(kind.color()));
            mq::draw_circle(
                center.x - size * 0.15,
                center.y - size * 0.18,
                size * 0.16,
                mq::WHITE,
            );
            mq::draw_circle_lines(center.x, center.y, size * 0.78, 1.5, fade(mq::WHITE, 0.72));
        }
        Choice::Gold(_) => {
            mq::draw_circle(center.x, center.y, size * 0.62, color(COLOR_COIN));
            mq::draw_circle_lines(center.x, center.y, size * 0.78, 2.0, fade(mq::WHITE, 0.72));
            mq::draw_text(
                "G",
                center.x - size * 0.22,
                center.y + size * 0.25,
                size * 0.72,
                mq::Color::new(0.18, 0.14, 0.06, 1.0),
            );
        }
        Choice::Passive(_) => {
            for index in 0..3 {
                let p = center
                    + Vec2::from_angle(index as f32 * std::f32::consts::TAU / 3.0) * size * 0.38;
                mq::draw_circle(p.x, p.y, size * 0.22, fade(accent, 0.75));
            }
            mq::draw_circle(center.x, center.y, size * 0.2, mq::WHITE);
        }
        Choice::Evolve(_) | Choice::EvolveAlt(_) => {
            for index in 0..3 {
                mq::draw_circle_lines(
                    center.x,
                    center.y,
                    size * (0.38 + index as f32 * 0.2),
                    1.6,
                    fade(accent, 0.85 - index as f32 * 0.16),
                );
            }
            glow(center, size, fade(accent, 0.22), 2);
        }
    }
}

fn draw_level_up(game: &Game, choices: &[Choice], screen: mq::Vec2) {
    // Shared presentation is implemented in the immediately preceding helper block.
    let scale = ui_scale(screen);
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.012, 0.018, 0.035, 0.90),
    );
    draw_background_stars(screen);
    mq::draw_text(
        "НОВЫЙ УРОВЕНЬ",
        screen.x * 0.08,
        screen.y * 0.22,
        38.0 * scale,
        mq::WHITE,
    );
    mq::draw_text(
        format!("УРОВЕНЬ {}  /  ВЫБЕРИТЕ ОДНО УЛУЧШЕНИЕ", game.level),
        screen.x * 0.082,
        screen.y * 0.255,
        13.0 * scale,
        mq::Color::new(0.62, 0.73, 0.84, 1.0),
    );
    let rects = level_up_card_rects(screen, choices.len());
    let focus = LEVEL_UP_FOCUS.load(Ordering::Relaxed) % choices.len().max(1);
    let mouse = mq::mouse_position();
    for (index, choice) in choices.iter().enumerate() {
        let rect = rects[index];
        let (accent, badge) = match choice {
            Choice::Evolve(_) | Choice::EvolveAlt(_) => {
                (mq::Color::new(0.98, 0.82, 0.36, 1.0), "ЭВОЛЮЦИЯ")
            }
            Choice::Weapon(kind) => (color(kind.color()), "ОРУЖИЕ"),
            Choice::Passive(_) => (mq::Color::new(0.38, 0.91, 0.80, 1.0), "ПАССИВ"),
            Choice::Gold(_) => (color(COLOR_COIN), "ЗОЛОТО"),
            Choice::Relic(kind) => (color(kind.color()), "РЕЛИКВИЯ"),
            Choice::Gear(_, tier) => (
                match ItemRarity::from_tier(*tier) {
                    ItemRarity::Common => mq::Color::new(0.35, 0.91, 0.76, 1.0),
                    ItemRarity::Rare => mq::Color::new(0.36, 0.68, 1.0, 1.0),
                    ItemRarity::Epic => mq::Color::new(0.74, 0.48, 1.0, 1.0),
                    ItemRarity::Legendary => mq::Color::new(1.0, 0.76, 0.30, 1.0),
                },
                "СНАРЯЖЕНИЕ",
            ),
        };
        let hovered = rect.contains(mouse);
        let active = index == focus || hovered;
        panel(rect.x, rect.y, rect.w, rect.h, accent);
        if active {
            mq::draw_rectangle_lines(
                rect.x + 2.0 * scale,
                rect.y + 2.0 * scale,
                rect.w - 4.0 * scale,
                rect.h - 4.0 * scale,
                2.8 * scale,
                mq::Color::new(1.0, 0.84, 0.43, 1.0),
            );
        }
        draw_choice_icon(
            choice,
            Vec2::new(rect.x + 48.0 * scale, rect.y + 52.0 * scale),
            26.0 * scale,
            mq::get_time() as f32,
            accent,
        );
        mq::draw_text(
            format!("ВАРИАНТ {}", index + 1),
            rect.x + 86.0 * scale,
            rect.y + 25.0 * scale,
            9.5 * scale,
            accent,
        );
        mq::draw_text(
            badge,
            rect.x + 86.0 * scale,
            rect.y + 44.0 * scale,
            9.5 * scale,
            mq::Color::new(0.70, 0.79, 0.88, 1.0),
        );
        draw_text_clipped(
            &choice.title(),
            rect.x + 18.0 * scale,
            rect.y + 95.0 * scale,
            17.0 * scale,
            mq::WHITE,
            rect.w - 36.0 * scale,
        );
        draw_wrapped_text(
            &choice.description(),
            rect.x + 18.0 * scale,
            rect.y + 121.0 * scale,
            11.5 * scale,
            mq::Color::new(0.68, 0.78, 0.88, 1.0),
            rect.w - 36.0 * scale,
            15.0 * scale,
            3,
        );
        mq::draw_text(
            if active {
                "ENTER — ВЫБРАТЬ"
            } else {
                "НАВЕДИТЕ / 1–3"
            },
            rect.x + 18.0 * scale,
            rect.y + rect.h - 13.0 * scale,
            9.5 * scale,
            accent,
        );
    }
    let actions = level_up_action_rects(screen);
    draw_action_button(
        actions[0],
        &format!("ПЕРЕБРОСИТЬ  •  {}", game.rerolls),
        mq::Color::new(0.72, 0.60, 0.96, 1.0),
        pointer_hover(actions[0]),
    );
    draw_action_button(
        actions[1],
        "ПРОПУСТИТЬ  •  +15 ЗОЛОТА",
        mq::Color::new(0.40, 0.87, 0.75, 1.0),
        pointer_hover(actions[1]),
    );
    if let Some((_, choice)) = choices
        .iter()
        .enumerate()
        .find(|(idx, _)| rects.get(*idx).is_some_and(|rect| rect.contains(mouse)))
    {
        draw_wrapped_text(
            &format!("ПОДСКАЗКА  {}  —  {}", choice.title(), choice.description()),
            screen.x * 0.25,
            screen.y * 0.66,
            12.0 * scale,
            mq::Color::new(0.84, 0.90, 0.97, 1.0),
            screen.x * 0.50,
            16.0 * scale,
            2,
        );
    }
    mq::draw_text(
        "↑/↓ или ←/→ — фокус  •  Enter / Space — выбрать  •  R — переброс  •  S — пропуск",
        screen.x * 0.20,
        screen.y * 0.92,
        11.0 * scale,
        mq::Color::new(0.53, 0.63, 0.75, 1.0),
    );
}

fn draw_end_screen(game: &Game, victory: bool, meta: &MetaProgress, screen: mq::Vec2) {
    let scale = ui_scale(screen);
    let time = if REDUCED_MOTION.load(Ordering::Relaxed) {
        0.0
    } else {
        mq::get_time() as f32
    };
    let accent = if victory {
        mq::Color::new(0.42, 0.93, 0.77, 1.0)
    } else {
        mq::Color::new(0.97, 0.48, 0.45, 1.0)
    };
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.008, 0.014, 0.026, 0.90),
    );
    draw_background_stars(screen);
    for index in 0..3 {
        let r =
            (screen.y * 0.12 + index as f32 * 38.0 * scale) * (1.0 + (time * 0.8).sin() * 0.008);
        mq::draw_circle_lines(
            screen.x * 0.5,
            screen.y * 0.24,
            r,
            1.4 * scale,
            fade(accent, 0.15 - index as f32 * 0.035),
        );
    }
    text_center(
        if victory {
            "ПОБЕДА"
        } else {
            "ЗАБЕГ ЗАВЕРШЁН"
        },
        screen.y * 0.16,
        52.0 * scale,
        mq::WHITE,
        screen,
    );
    text_center(
        if victory {
            "ФИНАЛЬНЫЙ СТРАЖ ПОВЕРЖЕН"
        } else {
            "ЗДОРОВЬЕ ГЕРОЯ ИСЧЕРПАНО"
        },
        screen.y * 0.20,
        13.0 * scale,
        accent,
        screen,
    );
    let panel_y = screen.y * 0.255;
    let left = screen.x * 0.08;
    let width = screen.x * 0.84;
    let height = screen.y * 0.42;
    panel(left, panel_y, width, height, accent);
    let facts = [
        (
            "ВОЛНА",
            if game.endless {
                format!("{}  /  ∞", game.wave)
            } else {
                format!("{} / {}", game.wave, WAVES_TO_WIN)
            },
        ),
        (
            "ВРЕМЯ",
            format!(
                "{:02}:{:02}",
                game.elapsed as u32 / 60,
                game.elapsed as u32 % 60
            ),
        ),
        ("УБИЙСТВА", format!("{}", game.kills)),
        ("УРОВЕНЬ", format!("{}", game.level)),
        ("ЗОЛОТО", format!("{}", game.gold_earned())),
        (
            "DPS",
            format!(
                "{:.0}",
                if game.elapsed > 0.1 {
                    game.damage_dealt / game.elapsed as f64
                } else {
                    0.0
                }
            ),
        ),
    ];
    let gap = 12.0 * scale;
    let card_w = (width - 48.0 * scale - gap * 2.0) / 3.0;
    let card_h = 78.0 * scale;
    for (index, (label, value)) in facts.iter().enumerate() {
        let col = index % 3;
        let row = index / 3;
        let x = left + 24.0 * scale + col as f32 * (card_w + gap);
        let y = panel_y + 24.0 * scale + row as f32 * (card_h + 12.0 * scale);
        panel(x, y, card_w, card_h, mq::Color::new(0.36, 0.69, 0.82, 1.0));
        mq::draw_text(
            *label,
            x + 14.0 * scale,
            y + 24.0 * scale,
            10.5 * scale,
            mq::Color::new(0.61, 0.75, 0.84, 1.0),
        );
        draw_text_clipped(
            value,
            x + 14.0 * scale,
            y + 56.0 * scale,
            22.0 * scale,
            mq::WHITE,
            card_w - 28.0 * scale,
        );
    }
    let detail_y = panel_y + 2.0 * card_h + 68.0 * scale;
    let detail = [
        format!(
            "УРОН  {:.0}  /  ПОЛУЧЕНО  {:.0}",
            game.damage_dealt, game.damage_taken
        ),
        format!(
            "ЗОЛОТО СОБРАНО  {}  /  ПОТРАЧЕНО  {}",
            game.gold_collected, game.gold_spent
        ),
        format!(
            "РЕЛИКВИИ  {}  /  СНАРЯЖЕНИЕ  {}",
            game.relics.len(),
            game.gear.len()
        ),
        format!(
            "БОССЫ  {}  /  ПРОКЛЯТИЕ  {}/5",
            game.boss_kills, game.curse_stacks
        ),
    ];
    for (index, line) in detail.iter().enumerate() {
        mq::draw_text(
            line,
            left + 26.0 * scale,
            detail_y + index as f32 * 21.0 * scale,
            11.0 * scale,
            mq::Color::new(0.72, 0.82, 0.90, 1.0),
        );
    }
    let daily = if let Some(day) = game.daily_day {
        if meta.last_daily_day == day {
            format!("ЕЖЕДНЕВНЫЙ ЗАБЕГ  •  СЕРИЯ ПОБЕД {}", meta.daily_streak)
        } else {
            "ЕЖЕДНЕВНЫЙ ЗАБЕГ".to_string()
        }
    } else {
        format!(
            "РЕКОРДЫ  •  ВОЛНА {}  •  УБИЙСТВА {}",
            meta.records.best_wave, meta.records.best_kills
        )
    };
    draw_text_clipped(
        &daily,
        left + 26.0 * scale,
        panel_y + height - 16.0 * scale,
        11.0 * scale,
        mq::Color::new(0.95, 0.79, 0.41, 1.0),
        width - 52.0 * scale,
    );
    let (button_menu, button_profile, button_again) = end_action_rects(screen);
    draw_action_button(
        button_again,
        "ЕЩЁ РАЗ",
        mq::Color::new(0.99, 0.77, 0.36, 1.0),
        pointer_hover(button_again),
    );
    draw_action_button(button_menu, "В МЕНЮ", accent, pointer_hover(button_menu));
    draw_action_button(
        button_profile,
        "В ПРОФИЛЬ",
        mq::Color::new(0.50, 0.75, 1.0, 1.0),
        pointer_hover(button_profile),
    );
    mq::draw_text(
        "Enter — ещё раз  •  R — в меню  •  P — профиль  •  C — бесконечный режим (после победы)",
        screen.x * 0.20,
        screen.y * 0.91,
        11.0 * scale,
        mq::Color::new(0.52, 0.63, 0.74, 1.0),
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

    #[test]
    fn auto_window_fits_common_desktop_resolutions() {
        for (screen_w, screen_h) in [
            (1366, 768),
            (1920, 1080),
            (1920, 1200),
            (2560, 1440),
            (3840, 2160),
        ] {
            let (w, h) = auto_window_size((screen_w, screen_h));
            assert!(
                w <= screen_w && h <= screen_h,
                "{screen_w}x{screen_h} -> {w}x{h}"
            );
            assert!(w >= 640 && h >= 480);
            let ratio = w as f32 / h as f32;
            assert!(
                (ratio - 16.0 / 9.0).abs() < 0.03,
                "ratio {ratio} for {screen_w}x{screen_h}"
            );
        }
        assert_eq!(auto_window_size((3840, 2160)), (1920, 1080));
    }

    #[test]
    fn auto_window_uses_most_of_a_small_screen_without_overflow() {
        let (w, h) = auto_window_size((1366, 768));
        assert!(w >= 1200 && h >= 680);
        assert!(w <= 1366 && h <= 768);
    }

    #[test]
    fn auto_window_handles_tiny_or_odd_screens_safely() {
        let (w, h) = auto_window_size((800, 600));
        assert!(w <= 800 && h <= 600 && w >= 640 && h >= 480);
        let (w, h) = auto_window_size((1024, 768));
        assert!(w <= 1024 && h <= 768 && w >= 640 && h >= 480);
    }
}
