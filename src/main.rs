use duskswarm::{EnemyKind, Input, Sim, Vec2};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Duskswarm".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut sim = Sim::new(20261216);
    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        let mut dir = Vec2::ZERO;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }

        if sim.game_over && is_key_pressed(KeyCode::R) {
            sim = Sim::new(20261216 + sim.kills);
        }
        if !sim.pending_choices.is_empty() {
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
                .iter()
                .enumerate()
            {
                if is_key_pressed(*key) && i < sim.pending_choices.len() {
                    let choice = sim.pending_choices[i];
                    sim.apply_upgrade(choice);
                }
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let (mx, my) = mouse_position();
                for i in 0..sim.pending_choices.len() {
                    let x = screen_width() / 2.0 - 330.0 + i as f32 * 230.0;
                    let y = screen_height() / 2.0 - 90.0;
                    if mx > x && mx < x + 210.0 && my > y && my < y + 180.0 {
                        let choice = sim.pending_choices[i];
                        sim.apply_upgrade(choice);
                        break;
                    }
                }
            }
        }

        sim.step(Input { dir }, dt);

        // ---- render ----
        clear_background(Color::from_rgba(16, 14, 28, 255));
        let cam = sim.player;
        let to_screen = |p: Vec2| -> (f32, f32) {
            (
                p.x - cam.x + screen_width() / 2.0,
                p.y - cam.y + screen_height() / 2.0,
            )
        };
        let gx = (cam.x / 90.0).floor() as i32;
        let gy = (cam.y / 90.0).floor() as i32;
        for i in -9..9 {
            for j in -6..6 {
                let (sx, sy) = to_screen(Vec2::new((gx + i) as f32 * 90.0, (gy + j) as f32 * 90.0));
                draw_circle(sx, sy, 2.0, Color::from_rgba(34, 30, 54, 255));
            }
        }
        for g in &sim.gems {
            let (sx, sy) = to_screen(g.pos);
            draw_circle(sx, sy, 4.0, Color::from_rgba(94, 234, 212, 255));
        }
        if sim.nova_flash > 0.0 {
            let (sx, sy) = to_screen(sim.player);
            draw_circle_lines(
                sx,
                sy,
                170.0 * (1.15 - sim.nova_flash * 0.4),
                3.0,
                Color::from_rgba(251, 191, 36, 200),
            );
        }
        for e in &sim.enemies {
            let (sx, sy) = to_screen(e.pos);
            if sx < -40.0 || sx > screen_width() + 40.0 || sy < -40.0 || sy > screen_height() + 40.0
            {
                continue;
            }
            let color = if e.flash > 0.4 {
                WHITE
            } else {
                match e.kind {
                    EnemyKind::Husk => Color::from_rgba(167, 139, 250, 255),
                    EnemyKind::Skitter => Color::from_rgba(244, 114, 182, 255),
                    EnemyKind::Brute => Color::from_rgba(220, 38, 38, 255),
                    EnemyKind::Wraith => Color::from_rgba(96, 165, 250, 255),
                }
            };
            draw_circle(sx, sy, e.radius, color);
            if e.elite {
                draw_circle_lines(sx, sy, e.radius + 4.0, 2.0, GOLD);
            }
        }
        for p in &sim.projectiles {
            let (sx, sy) = to_screen(p.pos);
            draw_circle(sx, sy, 5.0, Color::from_rgba(253, 224, 71, 255));
        }
        // Orbit blades
        if sim
            .weapons
            .iter()
            .any(|w| w.kind == duskswarm::WeaponKind::OrbitBlades)
        {
            let blades = 2 + sim
                .weapons
                .iter()
                .find(|w| w.kind == duskswarm::WeaponKind::OrbitBlades)
                .map(|w| w.level)
                .unwrap_or(1);
            for b in 0..blades {
                let a = sim.orbit_angle + b as f32 * std::f32::consts::TAU / blades as f32;
                let pos = sim.player + Vec2::new(a.cos(), a.sin()) * 92.0;
                let (sx, sy) = to_screen(pos);
                draw_circle(sx, sy, 10.0, Color::from_rgba(226, 232, 240, 255));
            }
        }
        let (sx, sy) = to_screen(sim.player);
        draw_circle(sx, sy, 16.0, Color::from_rgba(251, 146, 60, 255));
        draw_circle(sx, sy, 9.0, Color::from_rgba(255, 237, 213, 255));

        // ---- HUD ----
        let mins = (sim.time / 60.0) as u32;
        let secs = (sim.time % 60.0) as u32;
        draw_text(
            format!("{mins:02}:{secs:02}"),
            screen_width() / 2.0 - 34.0,
            36.0,
            36.0,
            WHITE,
        );
        draw_text(
            format!(
                "Lv {}   Kills {}   Swarm {}",
                sim.level,
                sim.kills,
                sim.enemies.len()
            ),
            16.0,
            30.0,
            24.0,
            Color::from_rgba(203, 213, 225, 255),
        );
        // XP bar
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            8.0,
            Color::from_rgba(30, 27, 50, 255),
        );
        draw_rectangle(
            0.0,
            0.0,
            screen_width() * sim.xp as f32 / sim.xp_next.max(1) as f32,
            8.0,
            Color::from_rgba(94, 234, 212, 255),
        );
        // HP bar
        draw_rectangle(16.0, 44.0, 220.0, 14.0, Color::from_rgba(60, 20, 30, 255));
        draw_rectangle(
            16.0,
            44.0,
            220.0 * (sim.hp / sim.max_hp).clamp(0.0, 1.0),
            14.0,
            Color::from_rgba(244, 63, 94, 255),
        );

        if !sim.pending_choices.is_empty() {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::from_rgba(8, 6, 18, 190),
            );
            draw_text(
                "The dusk offers power",
                screen_width() / 2.0 - 150.0,
                screen_height() / 2.0 - 130.0,
                36.0,
                WHITE,
            );
            for (i, choice) in sim.pending_choices.iter().enumerate() {
                let x = screen_width() / 2.0 - 330.0 + i as f32 * 230.0;
                let y = screen_height() / 2.0 - 90.0;
                draw_rectangle(x, y, 210.0, 180.0, Color::from_rgba(38, 32, 66, 255));
                draw_rectangle_lines(
                    x,
                    y,
                    210.0,
                    180.0,
                    2.0,
                    Color::from_rgba(167, 139, 250, 255),
                );
                draw_text(format!("[{}]", i + 1), x + 14.0, y + 34.0, 24.0, GOLD);
                draw_text(choice.title(), x + 14.0, y + 74.0, 26.0, WHITE);
                // crude wrap
                let mut line = String::new();
                let mut ly = y + 108.0;
                for word in choice.blurb().split_whitespace() {
                    if line.len() + word.len() > 22 {
                        draw_text(
                            &line,
                            x + 14.0,
                            ly,
                            20.0,
                            Color::from_rgba(203, 213, 225, 255),
                        );
                        ly += 24.0;
                        line.clear();
                    }
                    line.push_str(word);
                    line.push(' ');
                }
                draw_text(
                    &line,
                    x + 14.0,
                    ly,
                    20.0,
                    Color::from_rgba(203, 213, 225, 255),
                );
            }
        }

        if sim.game_over {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::from_rgba(8, 6, 18, 200),
            );
            draw_text(
                "THE SWARM TAKES YOU",
                screen_width() / 2.0 - 210.0,
                screen_height() / 2.0 - 40.0,
                52.0,
                Color::from_rgba(244, 63, 94, 255),
            );
            draw_text(
                format!(
                    "Survived {mins:02}:{secs:02}   Level {}   Kills {}",
                    sim.level, sim.kills
                ),
                screen_width() / 2.0 - 190.0,
                screen_height() / 2.0 + 10.0,
                28.0,
                WHITE,
            );
            draw_text(
                "Press R to run again",
                screen_width() / 2.0 - 110.0,
                screen_height() / 2.0 + 56.0,
                26.0,
                Color::from_rgba(203, 213, 225, 255),
            );
        }

        next_frame().await;
    }
}
