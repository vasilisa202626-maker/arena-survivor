//! Renderer, menus and platform glue - the only file that knows macroquad.
//!
//! Screens: title (character select), permanent-upgrade shop, run, results.
//! The simulation is stepped at a fixed 60 Hz and drawn every frame.

use arena::characters::CharacterKind;
use arena::game::{
    Choice, EnemyKind, Game, InputState, PickupKind, State, Stats, ARENA_HALF, COLOR_COIN,
    COLOR_GEM, COLOR_PLAYER, PLAYER_RADIUS, WAVES_TO_WIN,
};
use arena::math::{Rgba, Vec2};
use arena::meta::{MetaProgress, MetaUpgrade};
use arena::time::FixedTimestep;

use macroquad::prelude as mq;

const STEP: f32 = 1.0 / 60.0;

fn window_conf() -> mq::Conf {
    mq::Conf {
        window_title: "Arena Survivor 2.0".to_owned(),
        // Fits a 1536x960 desktop at 125% Windows scaling.
        window_width: 1120,
        window_height: 630,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

enum Screen {
    Title { selected: usize },
    MetaShop { message: String },
}

#[macroquad::main(window_conf)]
async fn main() {
    let save_path = MetaProgress::default_path();
    let mut meta = save_path
        .as_ref()
        .map(|path| MetaProgress::load(path))
        .unwrap_or_default();

    let mut screen = Screen::Title { selected: 0 };
    let mut run: Option<Game> = None;
    let mut clock = FixedTimestep::new(STEP as f64, 5);
    let mut last = mq::get_time();

    // Demo mode for screenshots and QA: open a specific screen without input.
    if let Some(demo) = parse_demo() {
        match demo.as_str() {
            "meta" => {
                meta.gold = 480;
                meta.levels = [2, 1, 3, 0, 1, 0, 2, 1];
                screen = Screen::MetaShop {
                    message: "demo shop".to_string(),
                };
            }
            "run" | "levelup" | "boss" | "gameover" => {
                let character = CharacterKind::ALL[0];
                let mut game = Game::new(character, &meta, 20261210);
                simulate(&mut game, &meta, demo.as_str());
                run = Some(game);
            }
            _ => {}
        }
    }

    loop {
        let now = mq::get_time();
        let frame_dt = (now - last).max(0.0);
        last = now;
        let screen_size = mq::vec2(mq::screen_width(), mq::screen_height());

        match &mut screen {
            Screen::Title { selected } => {
                if let Some(digit) = pressed_digit() {
                    if digit < CharacterKind::ALL.len() {
                        *selected = digit;
                    }
                }
                if pressed_enter() {
                    let character = CharacterKind::ALL[*selected];
                    run = Some(Game::new(character, &meta, next_seed()));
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
                                format!("{} upgraded!", upgrade.name())
                            }
                            Err(error) => error,
                        };
                    }
                }
                if mq::is_key_pressed(mq::KeyCode::Tab)
                    || mq::is_key_pressed(mq::KeyCode::Escape)
                    || pressed_enter()
                {
                    screen = Screen::Title { selected: 0 };
                }
            }
        }

        let mut finished: Option<(usize, u64)> = None;
        if let Some(game) = run.as_mut() {
            let input = read_run_input(game, screen_size);
            let steps = clock.advance(frame_dt);
            for _ in 0..steps {
                game.update(STEP, &input, &meta);
            }
            let done = matches!(game.state, State::GameOver | State::Victory);
            if done && mq::is_key_pressed(mq::KeyCode::R) {
                finished = Some((game.character.index(), game.gold_earned()));
            }
        }
        if let Some((character_index, gold)) = finished {
            meta.gold += gold;
            save_meta(&meta, save_path.as_deref());
            run = None;
            screen = Screen::Title {
                selected: character_index,
            };
        }

        if let Some(game) = run.as_ref() {
            draw_run(game, screen_size);
        } else {
            match &screen {
                Screen::Title { selected } => draw_title(&meta, *selected, screen_size),
                Screen::MetaShop { message } => draw_meta_shop(&meta, message, screen_size),
            }
        }

        mq::next_frame().await;
    }
}

// ------------------------------------------------------------------ helpers

fn pressed_digit() -> Option<usize> {
    const DIGITS: [mq::KeyCode; 9] = [
        mq::KeyCode::Key1,
        mq::KeyCode::Key2,
        mq::KeyCode::Key3,
        mq::KeyCode::Key4,
        mq::KeyCode::Key5,
        mq::KeyCode::Key6,
        mq::KeyCode::Key7,
        mq::KeyCode::Key8,
        mq::KeyCode::Key9,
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

/// `--demo run|levelup|boss|gameover|meta` opens a prepared screen headlessly.
fn parse_demo() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    let index = args.iter().position(|arg| arg == "--demo")?;
    args.get(index + 1).cloned()
}

/// Run the simulation with synthetic input until the requested situation.
fn simulate(game: &mut Game, meta: &MetaProgress, target: &str) {
    let max_steps = match target {
        "run" => 420,
        "levelup" | "gameover" => 9_000,
        "boss" => 6_000,
        _ => 300,
    };
    for step in 0..max_steps {
        let t = step as f32 * STEP;
        let move_dir = Vec2::new((t * 1.1).sin(), (t * 1.7).cos()) * 0.8;
        let aim = game.player.pos + Vec2::new((t * 2.3).cos() * 320.0, (t * 2.3).sin() * 320.0);
        // Outside the level-up demo, auto-pick the first card so the run keeps
        // progressing towards bosses and death.
        let choose_upgrade = if target == "levelup" {
            None
        } else if matches!(game.state, State::LevelUp(_)) {
            Some(0)
        } else {
            None
        };
        let input = InputState {
            move_dir,
            aim,
            choose_upgrade,
            ..Default::default()
        };
        game.update(STEP, &input, meta);
        match target {
            "levelup" if matches!(game.state, State::LevelUp(_)) => break,
            "boss" if game.boss.is_some() => break,
            "gameover" if matches!(game.state, State::GameOver) => break,
            _ => {}
        }
        if matches!(game.state, State::GameOver) && target != "gameover" {
            break;
        }
    }
}

fn save_meta(meta: &MetaProgress, path: Option<&std::path::Path>) {
    if let Some(path) = path {
        let _ = meta.save(path);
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

    InputState {
        move_dir,
        aim,
        choose_upgrade,
        reroll: mq::is_key_pressed(mq::KeyCode::R),
        skip: mq::is_key_pressed(mq::KeyCode::S),
        restart: mq::is_key_pressed(mq::KeyCode::R),
        toggle_pause: mq::is_key_pressed(mq::KeyCode::Escape) || mq::is_key_pressed(mq::KeyCode::P),
    }
}

// -------------------------------------------------------------- title/meta

fn draw_title(meta: &MetaProgress, selected: usize, screen: mq::Vec2) {
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);

    text_center("ARENA SURVIVOR", screen.y * 0.16, 64.0, mq::WHITE, screen);
    text_center(
        "survivor-like | weapons | evolutions | bosses",
        screen.y * 0.16 + 34.0,
        22.0,
        mq::Color::new(0.55, 0.65, 0.75, 1.0),
        screen,
    );

    let card_width = 280.0;
    let card_height = 190.0;
    let gap = 24.0;
    let total = card_width * 3.0 + gap * 2.0;
    let start_x = (screen.x - total) / 2.0;
    let card_y = screen.y * 0.32;

    for (index, character) in CharacterKind::ALL.iter().enumerate() {
        let x = start_x + index as f32 * (card_width + gap);
        let active = index == selected;
        let border = if active {
            mq::Color::new(0.30, 0.85, 0.80, 1.0)
        } else {
            mq::Color::new(0.20, 0.24, 0.30, 1.0)
        };
        mq::draw_rectangle(
            x,
            card_y,
            card_width,
            card_height,
            mq::Color::new(0.08, 0.10, 0.15, 1.0),
        );
        mq::draw_rectangle_lines(
            x,
            card_y,
            card_width,
            card_height,
            if active { 3.0 } else { 1.5 },
            border,
        );
        mq::draw_text(
            format!("{}", index + 1),
            x + 16.0,
            card_y + 36.0,
            28.0,
            border,
        );
        mq::draw_text(character.name(), x + 46.0, card_y + 34.0, 26.0, mq::WHITE);
        mq::draw_text(
            character.tagline(),
            x + 16.0,
            card_y + 66.0,
            17.0,
            mq::Color::new(0.62, 0.70, 0.80, 1.0),
        );
        mq::draw_text(
            format!("start: {}", character.starting_weapon().name()),
            x + 16.0,
            card_y + 100.0,
            19.0,
            color(character.starting_weapon().color()),
        );
        let mut stats = Stats::default();
        character.apply(&mut stats);
        mq::draw_text(
            format!(
                "HP {:.0} | speed {:.0} | might {:.0}%",
                stats.max_hp,
                stats.move_speed,
                stats.might * 100.0
            ),
            x + 16.0,
            card_y + 132.0,
            16.0,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );
        mq::draw_text(
            "1 / 2 / 3 to pick",
            x + 16.0,
            card_y + card_height - 18.0,
            15.0,
            mq::Color::new(0.42, 0.48, 0.58, 1.0),
        );
    }

    text_center(
        "ENTER - start | TAB - permanent upgrades",
        screen.y * 0.76,
        26.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!("gold: {} | press TAB to spend it", meta.gold),
        screen.y * 0.76 + 36.0,
        20.0,
        color(COLOR_COIN),
        screen,
    );
    text_center(
        "WASD move | mouse aim | auto-attack | 1/2/3 cards | R reroll | S skip | Esc pause",
        screen.y - 28.0,
        17.0,
        mq::Color::new(0.45, 0.52, 0.62, 1.0),
        screen,
    );
}

fn draw_meta_shop(meta: &MetaProgress, message: &str, screen: mq::Vec2) {
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));
    draw_background_stars(screen);

    text_center(
        "PERMANENT UPGRADES",
        screen.y * 0.10,
        42.0,
        mq::WHITE,
        screen,
    );
    text_center(
        &format!("gold: {}", meta.gold),
        40.0 + 46.0,
        24.0,
        color(COLOR_COIN),
        screen,
    );

    let row_height = 48.0;
    let start_y = screen.y * 0.20;
    let left = screen.x * 0.18;
    let width = screen.x * 0.64;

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
        mq::draw_rectangle(left, y, width, row_height - 8.0, row_color);
        if affordable {
            mq::draw_rectangle_lines(
                left,
                y,
                width,
                row_height - 8.0,
                1.5,
                mq::Color::new(0.30, 0.85, 0.80, 0.8),
            );
        }
        mq::draw_text(
            format!("{}", index + 1),
            left + 14.0,
            y + 30.0,
            22.0,
            if affordable {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.35, 0.40, 0.48, 1.0)
            },
        );
        mq::draw_text(upgrade.name(), left + 48.0, y + 26.0, 22.0, mq::WHITE);
        mq::draw_text(
            upgrade.description(),
            left + 48.0,
            y + 46.0,
            16.0,
            mq::Color::new(0.55, 0.62, 0.72, 1.0),
        );

        // Level pips.
        for pip in 0..MetaUpgrade::MAX_LEVEL {
            let pip_x = left + width * 0.55 + pip as f32 * 16.0;
            let pip_color = if pip < level {
                mq::Color::new(0.30, 0.85, 0.80, 1.0)
            } else {
                mq::Color::new(0.18, 0.22, 0.28, 1.0)
            };
            mq::draw_rectangle(pip_x, y + 16.0, 11.0, 22.0, pip_color);
        }

        let label = if maxed {
            "MAX".to_string()
        } else {
            format!("{} gold", cost)
        };
        let label_color = if maxed {
            mq::Color::new(0.55, 0.62, 0.72, 1.0)
        } else if affordable {
            color(COLOR_COIN)
        } else {
            mq::Color::new(0.45, 0.35, 0.30, 1.0)
        };
        mq::draw_text(&label, left + width - 120.0, y + 34.0, 20.0, label_color);
    }

    if !message.is_empty() {
        text_center(
            message,
            start_y + MetaUpgrade::ALL.len() as f32 * row_height + 18.0,
            20.0,
            color(COLOR_COIN),
            screen,
        );
    }

    text_center(
        "1-8 buy | TAB / ESC / ENTER - back",
        screen.y - 24.0,
        20.0,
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

// ------------------------------------------------------------------- run

fn draw_run(game: &Game, screen: mq::Vec2) {
    let screen_size = to_math(screen);
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));

    draw_arena(game, screen_size);
    draw_aura(game, screen_size);
    draw_pickups(game, screen_size);
    draw_particles(game, screen_size);
    draw_bullets(game, screen_size);
    draw_enemies(game, screen_size);
    draw_orbs(game, screen_size);
    draw_player(game, screen_size);
    draw_float_texts(game, screen_size);

    draw_hud(game, screen);

    match &game.state {
        State::LevelUp(choices) => draw_level_up(game, choices, screen),
        State::GameOver => draw_end_screen(game, false, screen),
        State::Victory => draw_end_screen(game, true, screen),
        State::Paused => draw_centered_overlay("PAUSED", "Esc to resume", screen),
        State::Playing => {}
    }
    draw_crosshair();
}

fn draw_arena(game: &Game, screen: Vec2) {
    let grid_color = mq::Color::new(0.10, 0.13, 0.18, 1.0);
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
    mq::draw_rectangle_lines(
        corner.x,
        corner.y,
        size.x,
        size.y,
        3.0,
        mq::Color::new(0.25, 0.35, 0.45, 1.0),
    );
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
    for bullet in &game.bullets {
        let pos = screen_pos(&game.camera, bullet.pos, screen);
        mq::draw_circle(
            pos.x,
            pos.y,
            bullet.radius * scale * 2.6,
            color_alpha(bullet.color, 0.18),
        );
        mq::draw_circle(pos.x, pos.y, bullet.radius * scale, color(bullet.color));
    }
}

fn draw_enemies(game: &Game, screen: Vec2) {
    let scale = game.camera.scale(screen);
    for (_, enemy) in game.enemies.iter() {
        let pos = screen_pos(&game.camera, enemy.pos, screen);
        let radius = enemy.kind.radius() * scale;
        let body = if enemy.hit_flash > 0.0 {
            mq::WHITE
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
        }
        if enemy.kind == EnemyKind::Elite {
            mq::draw_circle_lines(
                pos.x,
                pos.y,
                radius * 1.5,
                2.5,
                mq::Color::new(1.0, 0.65, 0.2, 0.7),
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

fn draw_hud(game: &Game, screen: mq::Vec2) {
    let white = mq::WHITE;
    let dim = mq::Color::new(0.62, 0.68, 0.78, 1.0);

    // HP.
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

    // Wave + timer.
    let wave_text = format!("WAVE {} / {}", game.wave, WAVES_TO_WIN);
    let wave_size = mq::measure_text(&wave_text, None, 24, 1.0);
    mq::draw_text(
        &wave_text,
        (screen.x - wave_size.width) / 2.0,
        38.0,
        24.0,
        white,
    );
    let timer_text = format!(
        "{:02}:{:02}",
        (game.time_left() / 60.0) as u32,
        (game.time_left() % 60.0) as u32
    );
    let timer_size = mq::measure_text(&timer_text, None, 20, 1.0);
    mq::draw_text(
        &timer_text,
        (screen.x - timer_size.width) / 2.0,
        64.0,
        20.0,
        dim,
    );

    // Boss bar.
    if let Some(fraction) = game.boss_hp_fraction() {
        let bar_width = screen.x * 0.5;
        let x = (screen.x - bar_width) / 2.0;
        mq::draw_rectangle(
            x,
            78.0,
            bar_width,
            12.0,
            mq::Color::new(0.10, 0.05, 0.08, 1.0),
        );
        mq::draw_rectangle(
            x,
            78.0,
            bar_width * fraction,
            12.0,
            mq::Color::new(0.85, 0.15, 0.25, 1.0),
        );
        mq::draw_text("BOSS", x, 74.0, 16.0, mq::Color::new(1.0, 0.55, 0.55, 1.0));
    }

    // Top right counters.
    let counters = format!(
        "kills {}   gold {}   lvl {}",
        game.kills,
        game.gold_earned(),
        game.level
    );
    let counters_size = mq::measure_text(&counters, None, 19, 1.0);
    mq::draw_text(
        &counters,
        screen.x - counters_size.width - 22.0,
        36.0,
        19.0,
        white,
    );
    let fps = format!("{} fps", mq::get_fps());
    let fps_size = mq::measure_text(&fps, None, 16, 1.0);
    mq::draw_text(&fps, screen.x - fps_size.width - 22.0, 60.0, 16.0, dim);

    // Weapons and passives.
    let mut wx = 22.0;
    let chip_y = screen.y - 92.0;
    for weapon in &game.weapons {
        let text = format!("{} L{}", weapon.kind.name(), weapon.level);
        let size = mq::measure_text(&text, None, 16, 1.0);
        let chip_width = size.width + 20.0;
        let border = if weapon.evolved {
            mq::Color::new(0.98, 0.85, 0.30, 1.0)
        } else {
            color_alpha(weapon.kind.color(), 0.8)
        };
        mq::draw_rectangle(
            wx,
            chip_y,
            chip_width,
            26.0,
            mq::Color::new(0.08, 0.10, 0.14, 0.9),
        );
        mq::draw_rectangle_lines(wx, chip_y, chip_width, 26.0, 1.5, border);
        mq::draw_text(&text, wx + 10.0, chip_y + 18.0, 16.0, mq::WHITE);
        wx += chip_width + 8.0;
    }
    for passive in game.passives.iter() {
        let text = format!("{} {}", passive.kind.name(), passive.level);
        let size = mq::measure_text(&text, None, 15, 1.0);
        let chip_width = size.width + 16.0;
        mq::draw_rectangle(
            wx,
            chip_y,
            chip_width,
            26.0,
            mq::Color::new(0.07, 0.09, 0.12, 0.9),
        );
        mq::draw_rectangle_lines(
            wx,
            chip_y,
            chip_width,
            26.0,
            1.0,
            mq::Color::new(0.35, 0.40, 0.50, 0.9),
        );
        mq::draw_text(
            &text,
            wx + 8.0,
            chip_y + 18.0,
            15.0,
            mq::Color::new(0.70, 0.78, 0.88, 1.0),
        );
        wx += chip_width + 8.0;
    }

    // XP bar.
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
        format!("XP {:.0}/{:.0}", game.xp, game.xp_next),
        22.0,
        xp_y - 8.0,
        16.0,
        dim,
    );

    mq::draw_text(
        "WASD move | mouse aim | Esc pause",
        screen.x - 320.0,
        screen.y - 46.0,
        16.0,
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

fn draw_centered_overlay(title: &str, subtitle: &str, screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.72),
    );
    text_center(title, screen.y / 2.0, 64.0, mq::WHITE, screen);
    text_center(
        subtitle,
        screen.y / 2.0 + 48.0,
        26.0,
        mq::Color::new(0.7, 0.75, 0.85, 1.0),
        screen,
    );
}

fn draw_level_up(game: &Game, choices: &[Choice], screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.82),
    );
    text_center("LEVEL UP", screen.y * 0.24, 54.0, mq::WHITE, screen);
    text_center(
        &format!(
            "level {} | rerolls {} | R reroll | S skip (+15 gold)",
            game.level, game.rerolls
        ),
        screen.y * 0.24 + 30.0,
        19.0,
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
            Choice::Evolve(_) => mq::Color::new(0.98, 0.85, 0.30, 1.0),
            Choice::Weapon(kind) => color(kind.color()),
            Choice::Passive(_) => mq::Color::new(0.30, 0.85, 0.80, 1.0),
            Choice::Gold(_) => color(COLOR_COIN),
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
            30.0,
            accent,
        );
        mq::draw_text(
            choice.title().as_str(),
            x + 50.0,
            card_y + 36.0,
            24.0,
            mq::WHITE,
        );
        mq::draw_text(
            choice.description().as_str(),
            x + 16.0,
            card_y + 84.0,
            18.0,
            mq::Color::new(0.72, 0.78, 0.88, 1.0),
        );
        mq::draw_text(
            "press to take",
            x + 16.0,
            card_y + card_height - 18.0,
            16.0,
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
    let title = if victory { "VICTORY" } else { "GAME OVER" };
    text_center(title, screen.y * 0.38, 64.0, mq::WHITE, screen);
    text_center(
        &format!(
            "wave {} / {} | kills {} | {:.0}s | level {}",
            game.wave, WAVES_TO_WIN, game.kills, game.elapsed, game.level
        ),
        screen.y * 0.38 + 52.0,
        24.0,
        mq::Color::new(0.85, 0.88, 0.95, 1.0),
        screen,
    );
    text_center(
        &format!("gold earned: {}", game.gold_earned()),
        screen.y * 0.38 + 92.0,
        26.0,
        color(COLOR_COIN),
        screen,
    );
    text_center(
        "R - back to title",
        screen.y * 0.38 + 140.0,
        22.0,
        mq::Color::new(0.70, 0.75, 0.85, 1.0),
        screen,
    );
}
