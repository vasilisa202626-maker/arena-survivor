//! Рендер, меню и платформенная обвязка — единственный файл, знающий macroquad.
//!
//! Экраны: титул (выбор персонажа и сложности), магазин постоянных улучшений,
//! забег, итоги. Симуляция шагается фиксированным шагом 60 Гц и рисуется каждый кадр.

use arena::biomes;
use arena::bot::Bot;
use arena::characters::CharacterKind;
use arena::game::{
    Choice, Difficulty, EliteAffix, EnemyKind, Game, GameEvent, InputState, PickupKind, State,
    Stats, Weapon, WeaponKind, ARENA_HALF, COLOR_COIN, COLOR_GEM, COLOR_PLAYER, PLAYER_RADIUS,
    WAVES_TO_WIN,
};
use arena::gear::ItemRarity;
use arena::math::{Rgba, Vec2};
use arena::meta::{Achievement, MetaProgress, MetaUpgrade};
use arena::rng::Rng;
use arena::run_save::RunCheckpoint;
use arena::time::FixedTimestep;

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::prelude as mq;
use macroquad::text::{load_ttf_font_from_bytes, set_default_font};

const STEP: f32 = 1.0 / 60.0;

fn window_conf() -> mq::Conf {
    mq::Conf {
        window_title: "Arena Survivor 5.14.1: Active Dominion".to_owned(),
        // Помещается на десктоп 1536x960 при масштабе Windows 125%.
        window_width: 1120,
        window_height: 630,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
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

enum Screen {
    Title {
        selected: usize,
        difficulty: Difficulty,
    },
    MetaShop {
        message: String,
    },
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

    let mut screen = Screen::Title {
        selected: 0,
        difficulty: saved_difficulty,
    };
    let mut run: Option<Game> = None;
    let mut run_banked = false;
    let mut clock = FixedTimestep::new(STEP as f64, 5);
    let mut last = mq::get_time();
    let bank = SoundBank::load().await;
    let mut muted = meta.muted;
    let mut cooldowns = SoundCooldowns::default();
    let mut toasts: Vec<(String, f32)> = Vec::new();
    let mut fullscreen = false;
    let mut profiler_on = false;
    // Разовые нажатия копятся до первого шага симуляции: на 144 Гц в большинстве
    // кадров 0 шагов, и нажатие иначе просто терялось.
    let mut pending_edges = InputState::default();
    let mut profiler_update_ms = 0.0f32;
    let mut profiler_draw_ms = 0.0f32;
    let mut music_on = true;
    let mut frozen_demo = false;
    bank.start_music(muted, music_on);

    // Демо-режим для скриншотов и QA: сразу открывает нужный экран.
    if let Some(demo) = parse_demo() {
        match demo.as_str() {
            "meta" => {
                meta.gold = 480;
                meta.levels = [2, 1, 3, 0, 1, 0, 2, 1, 0, 0];
                meta.records.best_wave = 9;
                meta.records.best_kills = 137;
                meta.achievements[Achievement::Wave10.index()] = true;
                meta.achievements[Achievement::Kills100.index()] = true;
                screen = Screen::MetaShop {
                    message: "демо-магазин".to_string(),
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
        let screen_size = mq::vec2(mq::screen_width(), mq::screen_height());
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

        match &mut screen {
            Screen::Title {
                selected,
                difficulty,
            } => {
                if let Some(digit) = pressed_digit() {
                    if digit < CharacterKind::ALL.len()
                        && CharacterKind::ALL[digit].is_unlocked(&meta)
                    {
                        *selected = digit;
                    }
                }
                if mq::is_key_pressed(mq::KeyCode::Q) {
                    *difficulty = Difficulty::from_index(
                        (difficulty.index() + Difficulty::ALL.len() - 1) % Difficulty::ALL.len(),
                    );
                    saved_difficulty = *difficulty;
                    meta.difficulty = difficulty.index() as u8;
                    save_meta(&meta, save_path.as_deref());
                }
                if mq::is_key_pressed(mq::KeyCode::E) {
                    *difficulty =
                        Difficulty::from_index((difficulty.index() + 1) % Difficulty::ALL.len());
                    saved_difficulty = *difficulty;
                    meta.difficulty = difficulty.index() as u8;
                    save_meta(&meta, save_path.as_deref());
                }
                if mq::is_key_pressed(mq::KeyCode::C) {
                    if let Some(saved) = checkpoint.take() {
                        run = Some(saved.restore(&meta));
                        run_banked = false;
                        checkpoint_saved_wave = None;
                    }
                }
                if pressed_enter() && run.is_none() {
                    let character = CharacterKind::ALL[*selected];
                    run = Some(Game::new_with_difficulty(
                        character,
                        &meta,
                        *difficulty,
                        next_seed(),
                    ));
                    run_banked = false;
                    checkpoint = None;
                    checkpoint_saved_wave = None;
                    if let Some(path) = run_save_path.as_ref() {
                        RunCheckpoint::clear(path);
                    }
                }
                if mq::is_key_pressed(mq::KeyCode::Tab) {
                    screen = Screen::MetaShop {
                        message: String::new(),
                    };
                }
            }
            Screen::MetaShop { message } => {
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
                    screen = Screen::Title {
                        selected: 0,
                        difficulty: saved_difficulty,
                    };
                }
            }
        }

        let mut leave_run: Option<(usize, Difficulty)> = None;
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
                if mq::is_key_pressed(mq::KeyCode::R) {
                    restart_run = Some((game.character, game.difficulty));
                }
                if mq::is_key_pressed(mq::KeyCode::Q) {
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
                    leave_run = Some((game.character.index(), game.difficulty));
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
                save_meta(&meta, save_path.as_deref());
                run_banked = true;
            }
            if finished && mq::is_key_pressed(mq::KeyCode::R) {
                leave_run = Some((game.character.index(), game.difficulty));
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
        if let Some((character_index, difficulty)) = leave_run {
            run = None;
            saved_difficulty = difficulty;
            screen = Screen::Title {
                selected: character_index,
                difficulty,
            };
        }

        let update_elapsed = ((mq::get_time() - frame_start) * 1000.0) as f32;
        profiler_update_ms = profiler_update_ms * 0.9 + update_elapsed * 0.1;
        let draw_start = mq::get_time();

        if let Some(game) = run.as_ref() {
            draw_run(game, screen_size, muted);
        } else {
            match &screen {
                Screen::Title {
                    selected,
                    difficulty,
                } => draw_title(&meta, *selected, *difficulty, screen_size),
                Screen::MetaShop { message } => draw_meta_shop(&meta, message, screen_size),
            }
        }
        draw_toasts(&toasts, screen_size);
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

    InputState {
        move_dir,
        aim,
        choose_upgrade,
        reroll: mq::is_key_pressed(mq::KeyCode::R),
        skip: mq::is_key_pressed(mq::KeyCode::S),
        restart: mq::is_key_pressed(mq::KeyCode::R),
        toggle_pause: mq::is_key_pressed(mq::KeyCode::Escape) || mq::is_key_pressed(mq::KeyCode::P),
        ability: mq::is_key_pressed(mq::KeyCode::Space),
    }
}

// -------------------------------------------------------------- титул/мета

fn draw_title(meta: &MetaProgress, selected: usize, difficulty: Difficulty, screen: mq::Vec2) {
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);
    text_center(
        "ARENA SURVIVOR: DOMINION",
        screen.y * 0.09,
        48.0,
        mq::WHITE,
        screen,
    );
    text_center(
        "выбери героя | собери билд | покори арену",
        screen.y * 0.09 + 32.0,
        20.0,
        mq::Color::new(0.55, 0.65, 0.75, 1.0),
        screen,
    );

    let card_width = 232.0;
    let card_height = 176.0;
    let gap = 14.0;
    let total = card_width * 3.0 + gap * 2.0;
    let start_x = (screen.x - total) / 2.0;
    let start_y = screen.y * 0.19;

    for (index, character) in CharacterKind::ALL.iter().enumerate() {
        let col = index % 3;
        let row = index / 3;
        let x = start_x + col as f32 * (card_width + gap);
        let y = start_y + row as f32 * (card_height + 12.0);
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
            if active { 3.0 } else { 1.5 },
            border,
        );
        mq::draw_text(format!("{}", index + 1), x + 12.0, y + 26.0, 20.0, border);
        mq::draw_text(
            character.name(),
            x + 42.0,
            y + 26.0,
            20.0,
            if unlocked { mq::WHITE } else { border },
        );
        mq::draw_text(
            character.tagline(),
            x + 12.0,
            y + 53.0,
            14.0,
            mq::Color::new(0.62, 0.70, 0.80, 1.0),
        );
        mq::draw_text(
            format!("старт: {}", character.starting_weapon().name()),
            x + 12.0,
            y + 81.0,
            15.0,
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
            x + 12.0,
            y + 107.0,
            13.0,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );
        let signature = arena::hero_traits::HeroTrait::for_character(*character);
        mq::draw_text(
            signature.name,
            x + 12.0,
            y + 132.0,
            13.0,
            mq::Color::new(0.40, 0.88, 0.78, 1.0),
        );
        mq::draw_text(
            signature.description,
            x + 12.0,
            y + 151.0,
            11.0,
            mq::Color::new(0.62, 0.70, 0.80, 1.0),
        );
        if !unlocked {
            let requirement = match character {
                CharacterKind::Arcanist => "открытие: волна 10",
                CharacterKind::Vanguard => "открытие: победа",
                CharacterKind::Engineer => "открытие: 3 реликвии",
                _ => "",
            };
            mq::draw_text(
                requirement,
                x + 12.0,
                y + 169.0,
                12.0,
                mq::Color::new(0.95, 0.68, 0.35, 1.0),
            );
        }
    }

    let diff_y = start_y + card_height * 2.0 + 44.0;
    let diff_color = match difficulty {
        Difficulty::Normal => mq::Color::new(0.30, 0.85, 0.80, 1.0),
        Difficulty::Cursed => mq::Color::new(0.98, 0.75, 0.30, 1.0),
        Difficulty::Nightmare => mq::Color::new(0.95, 0.35, 0.35, 1.0),
    };
    text_center(
        &format!(
            "сложность: {} (Q / E) - {}",
            difficulty.name(),
            difficulty.description()
        ),
        diff_y,
        18.0,
        diff_color,
        screen,
    );
    text_center(
        "ENTER - начать | TAB - мета-прогрессия",
        diff_y + 30.0,
        20.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!(
            "золото: {} | достижения: {}/14",
            meta.gold,
            meta.unlocked_count()
        ),
        diff_y + 58.0,
        17.0,
        color(COLOR_COIN),
        screen,
    );
    if meta.records.runs > 0 {
        text_center(
            &format!(
                "рекорд: волна {} | убийств {} | забегов {}",
                meta.records.best_wave, meta.records.best_kills, meta.records.runs
            ),
            diff_y + 82.0,
            15.0,
            mq::Color::new(0.62, 0.68, 0.78, 1.0),
            screen,
        );
    }
    text_center(
        "долгие цели: слияния • легендарные находки • Кошмар • 10 забегов",
        diff_y + 105.0,
        13.0,
        mq::Color::new(0.72, 0.62, 0.88, 1.0),
        screen,
    );
    text_center(
        "1-6 - герой | C - продолжить сохранённый забег | WASD - движение | Esc - пауза",
        screen.y - 16.0,
        14.0,
        mq::Color::new(0.45, 0.52, 0.62, 1.0),
        screen,
    );
}

fn draw_meta_shop(meta: &MetaProgress, message: &str, screen: mq::Vec2) {
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);

    text_center(
        "ПОСТОЯННЫЕ УЛУЧШЕНИЯ",
        screen.y * 0.10,
        40.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!("золото: {}", meta.gold),
        screen.y * 0.10 + 40.0,
        24.0,
        color(COLOR_COIN),
        screen,
    );

    let row_height = 43.0;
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
                row_height - 6.0,
                1.5,
                mq::Color::new(0.30, 0.85, 0.80, 0.8),
            );
        }
        mq::draw_text(
            format!("{}", index + 1),
            left + 12.0,
            y + 25.0,
            20.0,
            if affordable {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.35, 0.40, 0.48, 1.0)
            },
        );
        mq::draw_text(upgrade.name(), left + 44.0, y + 22.0, 19.0, mq::WHITE);
        mq::draw_text(
            upgrade.description(),
            left + 44.0,
            y + 38.0,
            13.0,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );

        for pip in 0..MetaUpgrade::MAX_LEVEL {
            let pip_x = left + width * 0.52 + pip as f32 * 15.0;
            let pip_color = if pip < level {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.18, 0.22, 0.28, 1.0)
            };
            mq::draw_rectangle(pip_x, y + 11.0, 10.0, 18.0, pip_color);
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
        let measured = mq::measure_text(&label, None, 18, 1.0);
        mq::draw_text(
            &label,
            left + width - measured.width - 12.0,
            y + 27.0,
            17.0,
            label_color,
        );
    }

    if !message.is_empty() {
        text_center(
            message,
            start_y + MetaUpgrade::ALL.len() as f32 * row_height + 16.0,
            19.0,
            color(COLOR_COIN),
            screen,
        );
    }

    text_center(
        "1-0 - купить | TAB / ESC / ENTER - назад",
        screen.y - 22.0,
        19.0,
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

fn draw_run(game: &Game, screen: mq::Vec2, muted: bool) {
    let screen_size = to_math(screen);
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));

    draw_arena(game, screen_size);
    draw_aura(game, screen_size);
    draw_pickups(game, screen_size);
    draw_particles(game, screen_size);
    draw_bullets(game, screen_size);
    draw_enemies(game, screen_size);
    draw_enemy_bullets(game, screen_size);
    draw_mines(game, screen_size);
    draw_hazards(game, screen_size);
    draw_boss_beams(game, screen_size);
    draw_orbs(game, screen_size);
    draw_player(game, screen_size);
    draw_float_texts(game, screen_size);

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

fn draw_pause_screen(screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.78),
    );
    text_center("ПАУЗА", screen.y * 0.30, 56.0, mq::WHITE, screen);
    let lines = [
        "Esc / P - продолжить",
        "R - начать заново",
        "Q - в меню (золото сохранится)",
        "M - звук вкл/выкл",
        "F11 - полный экран",
    ];
    for (index, line) in lines.iter().enumerate() {
        text_center(
            line,
            screen.y * 0.30 + 60.0 + index as f32 * 34.0,
            22.0,
            mq::Color::new(0.78, 0.82, 0.90, 1.0),
            screen,
        );
    }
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

fn draw_arena(game: &Game, screen: Vec2) {
    let biome = biomes::for_wave(game.wave);
    let grid_color = color_alpha(biome.grid, 0.92);
    let step = 100.0;
    let mut x = -ARENA_HALF.x;
    while x <= ARENA_HALF.x {
        let top = screen_pos(&game.camera, Vec2::new(x, -ARENA_HALF.y), screen);
        let bottom = screen_pos(&game.camera, Vec2::new(x, ARENA_HALF.y), screen);
        mq::draw_line(top.x, top.y, bottom.x, bottom.y, 1.0, grid_color);
        x += step;
    }
    let mut y = -ARENA_HALF.y;
    while y <= ARENA_HALF.y {
        let left = screen_pos(&game.camera, Vec2::new(-ARENA_HALF.x, y), screen);
        let right = screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, y), screen);
        mq::draw_line(left.x, left.y, right.x, right.y, 1.0, grid_color);
        y += step;
    }
    let corner = screen_pos(
        &game.camera,
        Vec2::new(-ARENA_HALF.x, -ARENA_HALF.y),
        screen,
    );
    let size = screen_pos(&game.camera, Vec2::new(ARENA_HALF.x, ARENA_HALF.y), screen) - corner;
    mq::draw_rectangle_lines(corner.x, corner.y, size.x, size.y, 3.0, color(biome.border));
}

fn draw_aura(game: &Game, screen: Vec2) {
    if let Some(radius) = game.aura_visual_radius() {
        let pos = screen_pos(&game.camera, game.player.pos, screen);
        let scale = game.camera.scale(screen);
        mq::draw_circle_lines(
            pos.x,
            pos.y,
            radius * scale,
            2.0,
            mq::Color::new(0.95, 0.45, 0.71, 0.35),
        );
    }
}

fn draw_pickups(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for pickup in &game.pickups {
        let pos = screen_pos(&game.camera, pickup.pos, screen);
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
    mq::draw_rectangle(x, y, width, height, mq::Color::new(0.03, 0.04, 0.07, 0.75));
    mq::draw_rectangle_lines(
        x,
        y,
        width,
        height,
        1.5,
        mq::Color::new(0.25, 0.35, 0.45, 0.9),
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
    mq::draw_circle(
        player.x,
        player.y,
        3.0,
        mq::Color::new(0.35, 0.95, 0.90, 1.0),
    );
}

fn draw_particles(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for particle in &game.particles.list {
        let pos = screen_pos(&game.camera, particle.pos, screen);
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
                bullet.radius * scale * 1.4,
                spin,
                color(bullet.color),
            );
        } else {
            mq::draw_circle(pos.x, pos.y, bullet.radius * scale, color(bullet.color));
        }
    }
}

fn draw_enemies(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let time = mq::get_time() as f32;
    for (_, enemy) in game.enemies.iter() {
        let pos = screen_pos(&game.camera, enemy.pos, screen);
        let radius = enemy.kind.radius() * scale;
        let body = if enemy.hit_flash > 0.0 {
            mq::WHITE
        } else if enemy.enraged {
            mq::Color::new(0.95, 0.25, 0.25, 1.0)
        } else {
            color(enemy.kind.color())
        };
        if enemy.kind == EnemyKind::Boss {
            mq::draw_circle(
                pos.x,
                pos.y,
                radius * 1.35,
                color_alpha(enemy.kind.color(), 0.22),
            );
            if enemy.enraged {
                let pulse = 3.0 + (time * 6.0).sin() * 2.0;
                mq::draw_circle_lines(
                    pos.x,
                    pos.y,
                    radius * 1.7 + pulse,
                    3.0,
                    mq::Color::new(1.0, 0.25, 0.25, 0.8),
                );
            }
        }
        if enemy.kind == EnemyKind::Elite {
            let affix_color = match enemy.affix {
                Some(EliteAffix::Swift) => mq::Color::new(0.30, 0.85, 1.0, 0.9),
                Some(EliteAffix::Bulwark) => mq::Color::new(0.75, 0.78, 0.88, 0.95),
                Some(EliteAffix::Ravager) => mq::Color::new(1.0, 0.28, 0.22, 0.95),
                None => mq::Color::new(1.0, 0.65, 0.2, 0.7),
            };
            mq::draw_circle_lines(pos.x, pos.y, radius * 1.5, 2.5, affix_color);
            let pip = match enemy.affix {
                Some(EliteAffix::Swift) => 3,
                Some(EliteAffix::Bulwark) => 4,
                Some(EliteAffix::Ravager) => 5,
                None => 2,
            };
            mq::draw_poly(
                pos.x,
                pos.y - radius - 5.0,
                pip,
                4.0 * scale,
                0.0,
                affix_color,
            );
        }
        mq::draw_circle(
            pos.x,
            pos.y,
            radius + 2.0,
            color_alpha(enemy.kind.color(), 0.22),
        );
        mq::draw_circle(pos.x, pos.y, radius, body);
        mq::draw_circle(
            pos.x,
            pos.y,
            radius * 0.45,
            color_alpha(Rgba::rgb(0, 0, 0), 0.28),
        );

        if enemy.hp < enemy.max_hp {
            let fraction = (enemy.hp / enemy.max_hp).clamp(0.0, 1.0);
            let width = radius * 2.0;
            let x = pos.x - radius;
            let y = pos.y - radius - 8.0;
            mq::draw_rectangle(x, y, width, 4.0, mq::Color::new(0.1, 0.1, 0.1, 0.8));
            mq::draw_rectangle(
                x,
                y,
                width * fraction,
                4.0,
                mq::Color::new(0.3, 0.9, 0.4, 0.9),
            );
        }
    }
}

fn draw_orbs(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for orb in game.orbit_positions() {
        let pos = screen_pos(&game.camera, orb, screen);
        mq::draw_circle(
            pos.x,
            pos.y,
            13.0 * scale,
            mq::Color::new(0.38, 0.65, 0.98, 0.25),
        );
        mq::draw_circle(
            pos.x,
            pos.y,
            7.0 * scale,
            mq::Color::new(0.55, 0.78, 1.0, 1.0),
        );
    }
}

fn draw_player(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let pos = screen_pos(&game.camera, game.player.pos, screen);
    let blink = if game.player.invuln > 0.0 {
        0.45 + 0.55 * (game.player.invuln * 30.0).sin().abs()
    } else {
        1.0
    };
    let radius = PLAYER_RADIUS * scale;

    mq::draw_circle(
        pos.x,
        pos.y,
        radius * 1.9,
        color_alpha(COLOR_PLAYER, 0.10 * blink),
    );
    mq::draw_circle(pos.x, pos.y, radius, color_alpha(COLOR_PLAYER, blink));
    mq::draw_circle(
        pos.x,
        pos.y,
        radius * 0.5,
        color_alpha(Rgba::rgb(15, 90, 85), blink),
    );

    let mouse = mq::vec2(mq::mouse_position().0, mq::mouse_position().1);
    let direction = Vec2::new(mouse.x - pos.x, mouse.y - pos.y).normalized();
    let tip = pos + direction * (radius + 18.0);
    mq::draw_line(
        pos.x,
        pos.y,
        tip.x,
        tip.y,
        4.0,
        color_alpha(COLOR_PLAYER, 0.75 * blink),
    );
    if game.muzzle_flash > 0.0 {
        mq::draw_circle(
            tip.x,
            tip.y,
            6.0 + game.muzzle_flash * 9.0,
            color_alpha(Rgba::rgb(253, 224, 71), game.muzzle_flash * 0.8),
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
    let white = mq::WHITE;
    let dim = mq::Color::new(0.62, 0.68, 0.78, 1.0);

    let biome = biomes::for_wave(game.wave);
    mq::draw_text(biome.name, 22.0, 84.0, 16.0, color(biome.accent));
    let arena_event = arena::arena_events::for_wave(game.wave, biome.kind);
    mq::draw_text(
        format!("СОБЫТИЕ: {}", arena_event.name),
        22.0,
        122.0,
        14.0,
        color(biome.accent),
    );
    mq::draw_text(
        arena_event.description,
        22.0,
        139.0,
        12.0,
        mq::Color::new(0.72, 0.78, 0.88, 1.0),
    );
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
        22.0,
        158.0,
        13.0,
        if contract.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.65, 0.73, 0.84, 1.0)
        },
    );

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
            22.0,
            166.0,
            13.0,
            mq::Color::new(0.42, 0.92, 0.72, 1.0),
        );
        if let Some(set_name) = game.active_gear_set_name() {
            mq::draw_text(
                set_name,
                22.0,
                184.0,
                12.0,
                mq::Color::new(1.0, 0.78, 0.30, 1.0),
            );
        }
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
        22.0,
        202.0,
        12.0,
        if room.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.72, 0.82, 0.94, 1.0)
        },
    );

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
        22.0,
        238.0,
        12.0,
        if trial.completed {
            mq::Color::new(0.98, 0.82, 0.38, 1.0)
        } else {
            mq::Color::new(0.72, 0.82, 0.94, 1.0)
        },
    );

    let fusions = game.active_fusions();
    if !fusions.is_empty() {
        let names = fusions
            .iter()
            .map(|fusion| fusion.name())
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("СЛИЯНИЕ: {}", names),
            22.0,
            202.0,
            12.0,
            mq::Color::new(0.80, 0.58, 1.0, 1.0),
        );
    }

    if !game.relics.is_empty() {
        let relic_names = game
            .relics
            .iter()
            .map(|relic| relic.name())
            .collect::<Vec<_>>()
            .join(" / ");
        mq::draw_text(
            format!("РЕЛИКВИИ: {}", relic_names),
            22.0,
            126.0,
            13.0,
            mq::Color::new(0.78, 0.68, 1.0, 1.0),
        );
        let resonances = game.active_relic_resonances();
        if !resonances.is_empty() {
            let label = resonances
                .iter()
                .map(|item| item.name())
                .collect::<Vec<_>>()
                .join(" / ");
            mq::draw_text(
                format!("РЕЗОНАНС: {}", label),
                22.0,
                146.0,
                13.0,
                mq::Color::new(0.48, 0.90, 0.82, 1.0),
            );
        }
    }

    // Здоровье.
    let hp_width = 250.0;
    mq::draw_rectangle(
        22.0,
        20.0,
        hp_width,
        16.0,
        mq::Color::new(0.12, 0.12, 0.16, 1.0),
    );
    mq::draw_rectangle(
        22.0,
        20.0,
        hp_width * game.hp_fraction(),
        16.0,
        mq::Color::new(0.85, 0.25, 0.30, 1.0),
    );
    mq::draw_text(
        format!("HP {:.0}/{:.0}", game.player.hp.ceil(), game.player.max_hp),
        22.0,
        58.0,
        20.0,
        white,
    );

    // Волна и таймер.
    let wave_text = if game.endless {
        format!("ВОЛНА {} | БЕСКОНЕЧНО", game.wave)
    } else {
        format!("ВОЛНА {} / {}", game.wave, WAVES_TO_WIN)
    };
    let wave_size = mq::measure_text(&wave_text, None, 22, 1.0);
    mq::draw_text(
        &wave_text,
        (screen.x - wave_size.width) / 2.0,
        36.0,
        22.0,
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
    let timer_size = mq::measure_text(&timer_text, None, 20, 1.0);
    mq::draw_text(
        &timer_text,
        (screen.x - timer_size.width) / 2.0,
        62.0,
        20.0,
        dim,
    );

    // Полоса босса.
    if let Some(fraction) = game.boss_hp_fraction() {
        let bar_width = screen.x * 0.5;
        let x = (screen.x - bar_width) / 2.0;
        mq::draw_rectangle(
            x,
            76.0,
            bar_width,
            12.0,
            mq::Color::new(0.10, 0.05, 0.08, 1.0),
        );
        mq::draw_rectangle(
            x,
            76.0,
            bar_width * fraction,
            12.0,
            mq::Color::new(0.85, 0.15, 0.25, 1.0),
        );
        let boss_name = game
            .boss
            .and_then(|entity| game.enemies.get(entity))
            .and_then(|enemy| enemy.boss_archetype)
            .map(|archetype| archetype.profile().name)
            .unwrap_or("БОСС");
        mq::draw_text(
            boss_name,
            x,
            72.0,
            15.0,
            mq::Color::new(1.0, 0.55, 0.55, 1.0),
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
            let phase_size = mq::measure_text(phase, None, 12, 1.0);
            mq::draw_text(
                phase,
                x + bar_width - phase_size.width,
                72.0,
                12.0,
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
    let counters_size = mq::measure_text(&counters, None, 18, 1.0);
    mq::draw_text(
        &counters,
        screen.x - counters_size.width - 22.0,
        34.0,
        18.0,
        white,
    );
    let fps = format!("{} fps", mq::get_fps());
    let fps_size = mq::measure_text(&fps, None, 15, 1.0);
    mq::draw_text(&fps, screen.x - fps_size.width - 22.0, 56.0, 15.0, dim);

    // Оружие и пассивки: две строки чипов.
    let mut wx = 22.0;
    let weapons_y = screen.y - 92.0;
    for weapon in &game.weapons {
        let text = format!("{} {}", weapon.display_name(), weapon.level);
        let size = mq::measure_text(&text, None, 15, 1.0);
        let chip_width = size.width + 18.0;
        if wx + chip_width > screen.x - 20.0 {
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
            24.0,
            mq::Color::new(0.08, 0.10, 0.14, 0.9),
        );
        mq::draw_rectangle_lines(wx, weapons_y, chip_width, 24.0, 1.5, border);
        mq::draw_text(&text, wx + 9.0, weapons_y + 17.0, 15.0, mq::WHITE);
        wx += chip_width + 7.0;
    }

    let mut px = 22.0;
    let passives_y = screen.y - 64.0;
    for passive in game.passives.iter() {
        let text = format!("{} {}", passive.kind.name(), passive.level);
        let size = mq::measure_text(&text, None, 14, 1.0);
        let chip_width = size.width + 14.0;
        if px + chip_width > screen.x - 20.0 {
            break;
        }
        mq::draw_rectangle(
            px,
            passives_y,
            chip_width,
            22.0,
            mq::Color::new(0.07, 0.09, 0.12, 0.9),
        );
        mq::draw_rectangle_lines(
            px,
            passives_y,
            chip_width,
            22.0,
            1.0,
            mq::Color::new(0.35, 0.40, 0.50, 0.9),
        );
        mq::draw_text(
            &text,
            px + 7.0,
            passives_y + 16.0,
            14.0,
            mq::Color::new(0.70, 0.78, 0.88, 1.0),
        );
        px += chip_width + 7.0;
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
            22.0,
            screen.y - 112.0,
            14.0,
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
            22.0,
            screen.y - 132.0,
            14.0,
            mq::Color::new(1.0, 0.58, 0.30, 1.0),
        );
    }

    // Полоса опыта.
    let xp_y = screen.y - 34.0;
    mq::draw_rectangle(
        22.0,
        xp_y,
        screen.x - 44.0,
        12.0,
        mq::Color::new(0.10, 0.12, 0.16, 1.0),
    );
    mq::draw_rectangle(
        22.0,
        xp_y,
        (screen.x - 44.0) * game.xp_fraction(),
        12.0,
        mq::Color::new(0.30, 0.85, 0.80, 1.0),
    );
    mq::draw_text(
        format!("ОПЫТ {:.0}/{:.0}", game.xp, game.xp_next),
        22.0,
        xp_y - 7.0,
        15.0,
        dim,
    );

    let hint = "WASD - движение | мышь - прицел | Esc - пауза";
    let hint_size = mq::measure_text(hint, None, 15, 1.0);
    mq::draw_text(
        hint,
        screen.x - hint_size.width - 22.0,
        screen.y - 46.0,
        15.0,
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
        42.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!(
            "волна {} завершена | золото: {}",
            game.wave, game.earned_gold
        ),
        screen.y * 0.18 + 34.0,
        20.0,
        color(COLOR_COIN),
        screen,
    );
    if let Some(shop) = &game.shop {
        let card_width = 220.0;
        let card_height = 190.0;
        let gap = 16.0;
        let total = card_width * shop.offers.len() as f32
            + gap * shop.offers.len().saturating_sub(1) as f32;
        let start_x = (screen.x - total) / 2.0;
        let y = screen.y * 0.36;
        for (index, offer) in shop.offers.iter().enumerate() {
            let x = start_x + index as f32 * (card_width + gap);
            let affordable = game.earned_gold >= offer.price as u64;
            let accent = if affordable {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.55, 0.35, 0.38, 1.0)
            };
            mq::draw_rectangle(
                x,
                y,
                card_width,
                card_height,
                mq::Color::new(0.08, 0.11, 0.17, 1.0),
            );
            mq::draw_rectangle_lines(x, y, card_width, card_height, 2.0, accent);
            mq::draw_text(format!("{}", index + 1), x + 14.0, y + 32.0, 26.0, accent);
            mq::draw_text(offer.item.name(), x + 48.0, y + 31.0, 18.0, mq::WHITE);
            let mut description_lines = [String::new(), String::new()];
            for word in offer.item.description().split_whitespace() {
                let candidate = if description_lines[0].is_empty() {
                    word.to_string()
                } else {
                    format!("{} {}", description_lines[0], word)
                };
                if mq::measure_text(&candidate, None, 13, 1.0).width <= card_width - 28.0 {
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
                x + 14.0,
                y + 76.0,
                13.0,
                mq::Color::new(0.72, 0.78, 0.88, 1.0),
            );
            mq::draw_text(
                &description_lines[1],
                x + 14.0,
                y + 94.0,
                13.0,
                mq::Color::new(0.72, 0.78, 0.88, 1.0),
            );
            mq::draw_text(
                format!("{} золота", offer.price),
                x + 14.0,
                y + 142.0,
                19.0,
                color(COLOR_COIN),
            );
            mq::draw_text("нажмите для покупки", x + 14.0, y + 174.0, 13.0, accent);
        }
        text_center(
            &format!(
                "R - обновить товары ({} золота) | S - начать следующую волну",
                shop.reroll_cost(game.stats.reroll_discount)
            ),
            y + card_height + 52.0,
            18.0,
            mq::Color::new(0.72, 0.78, 0.88, 1.0),
            screen,
        );
    }
}

fn draw_level_up(game: &Game, choices: &[Choice], screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.82),
    );
    text_center("НОВЫЙ УРОВЕНЬ", screen.y * 0.24, 52.0, mq::WHITE, screen);
    text_center(
        &format!(
            "уровень {} | рероллы {} | R - реролл | S - пропуск (+15 золота)",
            game.level, game.rerolls
        ),
        screen.y * 0.24 + 30.0,
        18.0,
        mq::Color::new(0.60, 0.68, 0.78, 1.0),
        screen,
    );

    let card_width = 280.0;
    let card_height = 170.0;
    let gap = 24.0;
    let total = card_width * 3.0 + gap * 2.0;
    let start_x = (screen.x - total) / 2.0;
    let card_y = screen.y * 0.36;

    for (index, choice) in choices.iter().enumerate() {
        let x = start_x + index as f32 * (card_width + gap);
        let accent = match choice {
            Choice::Evolve(_) | Choice::EvolveAlt(_) => mq::Color::new(0.98, 0.85, 0.30, 1.0),
            Choice::Weapon(kind) => color(kind.color()),
            Choice::Passive(_) => mq::Color::new(0.30, 0.85, 0.80, 1.0),
            Choice::Gold(_) => color(COLOR_COIN),
            Choice::Relic(kind) => color(kind.color()),
            Choice::Gear(_, tier) => match ItemRarity::from_tier(*tier) {
                ItemRarity::Common => mq::Color::new(0.30, 0.92, 0.72, 1.0),
                ItemRarity::Rare => mq::Color::new(0.25, 0.62, 1.0, 1.0),
                ItemRarity::Epic => mq::Color::new(0.72, 0.38, 1.0, 1.0),
                ItemRarity::Legendary => mq::Color::new(1.0, 0.72, 0.18, 1.0),
            },
        };
        mq::draw_rectangle(
            x,
            card_y,
            card_width,
            card_height,
            mq::Color::new(0.09, 0.12, 0.18, 1.0),
        );
        mq::draw_rectangle_lines(x, card_y, card_width, card_height, 2.5, accent);
        mq::draw_text(
            format!("{}", index + 1),
            x + 16.0,
            card_y + 38.0,
            28.0,
            accent,
        );
        mq::draw_text(choice.title(), x + 50.0, card_y + 36.0, 22.0, mq::WHITE);
        mq::draw_text(
            choice.description(),
            x + 16.0,
            card_y + 84.0,
            17.0,
            mq::Color::new(0.72, 0.78, 0.88, 1.0),
        );
        mq::draw_text(
            "нажмите, чтобы взять",
            x + 16.0,
            card_y + card_height - 18.0,
            15.0,
            mq::Color::new(0.45, 0.52, 0.62, 1.0),
        );
    }
}

fn draw_end_screen(game: &Game, victory: bool, screen: mq::Vec2) {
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
    text_center(title, screen.y * 0.38, 56.0, mq::WHITE, screen);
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
        screen.y * 0.38 + 50.0,
        23.0,
        mq::Color::new(0.85, 0.88, 0.95, 1.0),
        screen,
    );
    text_center(
        &format!("золота заработано: {}", game.gold_earned()),
        screen.y * 0.38 + 88.0,
        25.0,
        color(COLOR_COIN),
        screen,
    );
    text_center(
        &format!(
            "урон нанесён: {:.0} | получено: {:.0} | собрано золота: {}",
            game.damage_dealt, game.damage_taken, game.gold_collected
        ),
        screen.y * 0.38 + 116.0,
        16.0,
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
        screen.y * 0.38 + 136.0,
        16.0,
        mq::Color::new(0.72, 0.80, 0.66, 1.0),
        screen,
    );
    if victory {
        text_center(
            "C - бесконечный режим | R - в меню",
            screen.y * 0.38 + 172.0,
            21.0,
            mq::Color::new(0.75, 0.85, 0.90, 1.0),
            screen,
        );
    } else {
        text_center(
            "R - в меню",
            screen.y * 0.38 + 172.0,
            21.0,
            mq::Color::new(0.70, 0.75, 0.85, 1.0),
            screen,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
