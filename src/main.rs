//! Renderer and platform glue: the only file that knows about macroquad.
//!
//! The simulation is stepped at a fixed 60 Hz and drawn every frame.

use arena::game::{
    Game, InputState, State, UpgradeKind, ARENA_HALF, COLOR_BULLET, COLOR_GEM, COLOR_PLAYER,
    PLAYER_RADIUS,
};
use arena::math::{Rgba, Vec2};
use arena::time::FixedTimestep;

use macroquad::prelude as mq;

const STEP: f32 = 1.0 / 60.0;

fn window_conf() -> mq::Conf {
    mq::Conf {
        window_title: "Arena Survivor".to_owned(),
        // Fits a 1536x960 desktop at 125% Windows scaling.
        window_width: 1152,
        window_height: 648,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0xDEAD_BEEF);

    let mut game = Game::new(seed);
    let mut clock = FixedTimestep::new(STEP as f64, 5);
    let mut last = mq::get_time();

    loop {
        let now = mq::get_time();
        let frame_dt = (now - last).max(0.0);
        last = now;

        let screen = mq::vec2(mq::screen_width(), mq::screen_height());
        let input = read_input(&game, screen);

        let steps = clock.advance(frame_dt);
        for _ in 0..steps {
            game.update(STEP, &input);
        }

        render(&game, &input, screen);
        mq::next_frame().await;
    }
}

fn to_math(v: mq::Vec2) -> Vec2 {
    Vec2::new(v.x, v.y)
}

/// World position -> screen position for the current camera.
fn screen_pos(player_camera: &arena::camera::Camera, world: Vec2, screen: Vec2) -> Vec2 {
    player_camera.world_to_screen(world, screen)
}

fn read_input(game: &Game, screen: mq::Vec2) -> InputState {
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
        restart: mq::is_key_pressed(mq::KeyCode::R),
        toggle_pause: mq::is_key_pressed(mq::KeyCode::Escape) || mq::is_key_pressed(mq::KeyCode::P),
    }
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

fn render(game: &Game, input: &InputState, screen: mq::Vec2) {
    let screen_size = to_math(screen);
    mq::clear_background(mq::Color::new(0.03, 0.04, 0.06, 1.0));

    draw_arena(game, screen_size);
    draw_gems(game, screen_size);
    draw_particles(game, screen_size);
    draw_bullets(game, screen_size);
    draw_enemies(game, screen_size);
    draw_player(game, input, screen_size);

    draw_hud(game, screen_size);
    draw_crosshair(screen);

    match &game.state {
        State::LevelUp(choices) => draw_level_up(choices, screen),
        State::GameOver => draw_game_over(game, screen),
        State::Paused => draw_centered_overlay("PAUSED", "Esc to resume", screen),
        State::Playing => {}
    }
}

fn draw_arena(game: &Game, screen: Vec2) {
    let grid_color = mq::Color::new(0.12, 0.16, 0.22, 1.0);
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

fn draw_gems(game: &Game, screen: Vec2) {
    let rotation = mq::get_time() as f32 * 2.0;
    for gem in &game.gems {
        let pos = screen_pos(&game.camera, gem.pos, screen);
        let scale = game.camera.scale(screen);
        mq::draw_poly(
            pos.x,
            pos.y,
            4,
            7.0 * scale.max(0.5),
            rotation,
            color(COLOR_GEM),
        );
        mq::draw_circle(pos.x, pos.y, 10.0 * scale, color_alpha(COLOR_GEM, 0.18));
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
            color_alpha(COLOR_BULLET, 0.20),
        );
        mq::draw_circle(pos.x, pos.y, bullet.radius * scale, color(COLOR_BULLET));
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
        mq::draw_circle(
            pos.x,
            pos.y,
            radius + 2.0,
            color_alpha(enemy.kind.color(), 0.25),
        );
        mq::draw_circle(pos.x, pos.y, radius, body);
        mq::draw_circle(
            pos.x,
            pos.y,
            radius * 0.45,
            color_alpha(Rgba::rgb(0, 0, 0), 0.25),
        );

        // Small health bar for anything that has been damaged.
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

fn draw_player(game: &Game, input: &InputState, screen: Vec2) {
    let scale = game.camera.scale(screen);
    let pos = screen_pos(&game.camera, game.player.pos, screen);
    let blink = if game.player.invuln > 0.0 {
        let phase = (game.player.invuln * 30.0).sin().abs();
        0.35 + 0.65 * phase
    } else {
        1.0
    };
    let radius = PLAYER_RADIUS * scale;

    mq::draw_circle(
        pos.x,
        pos.y,
        radius * 1.8,
        color_alpha(COLOR_PLAYER, 0.10 * blink),
    );
    mq::draw_circle(pos.x, pos.y, radius, color_alpha(COLOR_PLAYER, blink));
    mq::draw_circle(
        pos.x,
        pos.y,
        radius * 0.5,
        color_alpha(Rgba::rgb(6, 40, 40), blink),
    );

    // Gun barrel towards the mouse.
    let aim_dir = (input.aim - game.player.pos).normalized();
    let tip = screen_pos(&game.camera, game.player.pos + aim_dir * 34.0, screen);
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
            color_alpha(COLOR_BULLET, game.muzzle_flash * 0.8),
        );
    }
}

fn draw_hud(game: &Game, screen: Vec2) {
    let white = mq::WHITE;
    let dim = mq::Color::new(0.65, 0.70, 0.78, 1.0);

    // HP bar.
    let hp_width = 260.0;
    mq::draw_rectangle(
        24.0,
        24.0,
        hp_width,
        18.0,
        mq::Color::new(0.12, 0.12, 0.16, 1.0),
    );
    mq::draw_rectangle(
        24.0,
        24.0,
        hp_width * game.hp_fraction(),
        18.0,
        mq::Color::new(0.85, 0.25, 0.30, 1.0),
    );
    mq::draw_text(
        format!("HP {:.0}/{:.0}", game.player.hp.ceil(), game.player.max_hp),
        24.0,
        60.0,
        22.0,
        white,
    );

    // XP bar across the bottom.
    let xp_width = screen.x - 48.0;
    let xp_y = screen.y - 34.0;
    mq::draw_rectangle(
        24.0,
        xp_y,
        xp_width,
        12.0,
        mq::Color::new(0.10, 0.12, 0.16, 1.0),
    );
    mq::draw_rectangle(
        24.0,
        xp_y,
        xp_width * game.xp_fraction(),
        12.0,
        mq::Color::new(0.30, 0.85, 0.80, 1.0),
    );
    mq::draw_text(
        format!(
            "LV {}  ·  XP {:.0}/{:.0}",
            game.level, game.xp, game.xp_next
        ),
        24.0,
        xp_y - 8.0,
        20.0,
        dim,
    );

    // Top-right stats.
    let stats = format!(
        "wave {}   kills {}   {:.0}s",
        game.wave, game.kills, game.elapsed
    );
    let stats_size = mq::measure_text(&stats, None, 22, 1.0);
    mq::draw_text(
        &stats,
        screen.x - stats_size.width - 24.0,
        46.0,
        22.0,
        white,
    );
    let fps = format!("{} fps", mq::get_fps());
    mq::draw_text(&fps, screen.x - 110.0, 74.0, 18.0, dim);

    // Controls hint.
    mq::draw_text(
        "WASD move · mouse aim · Esc pause · R restart",
        24.0,
        screen.y - 58.0,
        18.0,
        dim,
    );
}

fn draw_crosshair(screen: mq::Vec2) {
    let (x, y) = mq::mouse_position();
    let color = mq::Color::new(0.85, 0.90, 0.95, 0.65);
    mq::draw_line(x - 8.0, y, x + 8.0, y, 1.5, color);
    mq::draw_line(x, y - 8.0, x, y + 8.0, 1.5, color);
    mq::draw_circle_lines(x, y, 12.0, 1.5, color);
    let _ = screen;
}

fn draw_centered_overlay(title: &str, subtitle: &str, screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.72),
    );
    let title_size = mq::measure_text(title, None, 64, 1.0);
    mq::draw_text(
        title,
        (screen.x - title_size.width) / 2.0,
        screen.y / 2.0,
        64.0,
        mq::WHITE,
    );
    let subtitle_size = mq::measure_text(subtitle, None, 26, 1.0);
    mq::draw_text(
        subtitle,
        (screen.x - subtitle_size.width) / 2.0,
        screen.y / 2.0 + 48.0,
        26.0,
        mq::Color::new(0.7, 0.75, 0.85, 1.0),
    );
}

fn draw_level_up(choices: &[UpgradeKind; 3], screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.02, 0.02, 0.05, 0.82),
    );

    let title = "LEVEL UP";
    let title_size = mq::measure_text(title, None, 56, 1.0);
    mq::draw_text(
        title,
        (screen.x - title_size.width) / 2.0,
        screen.y * 0.28,
        56.0,
        mq::WHITE,
    );

    let card_width = 300.0;
    let card_height = 170.0;
    let gap = 28.0;
    let total = card_width * 3.0 + gap * 2.0;
    let start_x = (screen.x - total) / 2.0;
    let card_y = screen.y * 0.38;

    for (index, kind) in choices.iter().enumerate() {
        let x = start_x + index as f32 * (card_width + gap);
        mq::draw_rectangle(
            x,
            card_y,
            card_width,
            card_height,
            mq::Color::new(0.10, 0.13, 0.19, 1.0),
        );
        mq::draw_rectangle_lines(
            x,
            card_y,
            card_width,
            card_height,
            2.0,
            mq::Color::new(0.30, 0.85, 0.80, 1.0),
        );
        mq::draw_text(
            format!("{}", index + 1),
            x + 18.0,
            card_y + 42.0,
            34.0,
            mq::Color::new(0.30, 0.85, 0.80, 1.0),
        );
        mq::draw_text(kind.title(), x + 52.0, card_y + 40.0, 26.0, mq::WHITE);
        mq::draw_text(
            kind.description(),
            x + 18.0,
            card_y + 92.0,
            20.0,
            mq::Color::new(0.72, 0.78, 0.88, 1.0),
        );
        mq::draw_text(
            "press to take",
            x + 18.0,
            card_y + card_height - 18.0,
            18.0,
            mq::Color::new(0.45, 0.52, 0.62, 1.0),
        );
    }

    let hint = "1 / 2 / 3";
    let hint_size = mq::measure_text(hint, None, 24, 1.0);
    mq::draw_text(
        hint,
        (screen.x - hint_size.width) / 2.0,
        card_y + card_height + 52.0,
        24.0,
        mq::Color::new(0.65, 0.70, 0.78, 1.0),
    );
}

fn draw_game_over(game: &Game, screen: mq::Vec2) {
    mq::draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        mq::Color::new(0.10, 0.02, 0.03, 0.80),
    );
    let title = "GAME OVER";
    let title_size = mq::measure_text(title, None, 64, 1.0);
    mq::draw_text(
        title,
        (screen.x - title_size.width) / 2.0,
        screen.y * 0.42,
        64.0,
        mq::WHITE,
    );

    let stats = format!(
        "wave {}  ·  kills {}  ·  {:.0}s survived  ·  level {}",
        game.wave, game.kills, game.elapsed, game.level
    );
    let stats_size = mq::measure_text(&stats, None, 26, 1.0);
    mq::draw_text(
        &stats,
        (screen.x - stats_size.width) / 2.0,
        screen.y * 0.42 + 56.0,
        26.0,
        mq::Color::new(0.85, 0.88, 0.95, 1.0),
    );

    let hint = "press R to restart";
    let hint_size = mq::measure_text(hint, None, 24, 1.0);
    mq::draw_text(
        hint,
        (screen.x - hint_size.width) / 2.0,
        screen.y * 0.42 + 110.0,
        24.0,
        mq::Color::new(0.65, 0.70, 0.78, 1.0),
    );
}
