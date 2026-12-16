//! Headless demo renderer: drives the sim with a kiting bot and writes PPM
//! frames. Convert to GIF with: python3 docs/make_gif.py
use duskswarm::{EnemyKind, Input, Sim, Upgrade, Vec2, WeaponKind};
use std::io::Write;

const W: usize = 640;
const H: usize = 360;

struct Canvas {
    px: Vec<[u8; 3]>,
}

impl Canvas {
    fn new(bg: [u8; 3]) -> Self {
        Self {
            px: vec![bg; W * H],
        }
    }
    fn circle(&mut self, cx: f32, cy: f32, r: f32, color: [u8; 3]) {
        let r2 = r * r;
        let x0 = (cx - r).max(0.0) as usize;
        let x1 = ((cx + r) as usize).min(W - 1);
        let y0 = (cy - r).max(0.0) as usize;
        let y1 = ((cy + r) as usize).min(H - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.px[y * W + x] = color;
                }
            }
        }
    }
    fn ring(&mut self, cx: f32, cy: f32, r: f32, color: [u8; 3]) {
        for i in 0..180 {
            let a = i as f32 / 180.0 * std::f32::consts::TAU;
            self.circle(cx + a.cos() * r, cy + a.sin() * r, 2.0, color);
        }
    }
    fn write_ppm(&self, path: &str) {
        let mut f = std::fs::File::create(path).unwrap();
        writeln!(f, "P6\n{W} {H}\n255").unwrap();
        let bytes: Vec<u8> = self.px.iter().flat_map(|p| p.iter().copied()).collect();
        f.write_all(&bytes).unwrap();
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "frames".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut sim = Sim::new(99);
    sim.apply_upgrade(Upgrade::Weapon(WeaponKind::OrbitBlades));
    sim.apply_upgrade(Upgrade::Weapon(WeaponKind::NovaPulse));
    for _ in 0..4 {
        sim.apply_upgrade(Upgrade::Weapon(WeaponKind::EmberDarts));
    }
    // Pre-seed a dense swarm so frame one already looks like minute four.
    for i in 0..2600 {
        let a = i as f32 * 2.39996;
        let r = 160.0 + (i % 700) as f32 * 0.85;
        let kind = match i % 10 {
            0..=1 => EnemyKind::Brute,
            2..=4 => EnemyKind::Skitter,
            5 => EnemyKind::Wraith,
            _ => EnemyKind::Husk,
        };
        sim.spawn_enemy(Vec2::new(a.cos() * r, a.sin() * r), kind, 3.0, i % 400 == 0);
    }
    sim.time = 240.0;

    let frames = 150;
    for frame in 0..frames {
        // Kiting bot: run away from the local enemy centroid, with a swirl.
        let mut centroid = Vec2::ZERO;
        let mut n = 0f32;
        for e in &sim.enemies {
            if e.pos.dist2(sim.player) < 320.0 * 320.0 {
                centroid = centroid + e.pos;
                n += 1.0;
            }
        }
        let away = if n > 0.0 {
            (sim.player - centroid * (1.0 / n)).norm()
        } else {
            Vec2::new(1.0, 0.0)
        };
        let swirl = Vec2::new(-away.y, away.x) * 0.65;
        let input = Input { dir: away + swirl };
        for _ in 0..2 {
            sim.step(input, 1.0 / 60.0);
            if !sim.pending_choices.is_empty() {
                let c = sim.pending_choices[0];
                sim.apply_upgrade(c);
            }
            if sim.game_over {
                sim.hp = sim.max_hp;
                sim.game_over = false;
            }
        }

        let mut canvas = Canvas::new([16, 14, 28]);
        // Ground speckle grid, world-anchored.
        let cam = sim.player;
        let to_screen = |p: Vec2| -> (f32, f32) {
            (
                (p.x - cam.x) * 0.62 + W as f32 / 2.0,
                (p.y - cam.y) * 0.62 + H as f32 / 2.0,
            )
        };
        let gx = (cam.x / 90.0).floor() as i32;
        let gy = (cam.y / 90.0).floor() as i32;
        for i in -8..8 {
            for j in -6..6 {
                let p = Vec2::new((gx + i) as f32 * 90.0, (gy + j) as f32 * 90.0);
                let (sx, sy) = to_screen(p);
                canvas.circle(sx, sy, 2.0, [34, 30, 54]);
            }
        }
        for g in &sim.gems {
            let (sx, sy) = to_screen(g.pos);
            canvas.circle(sx, sy, 3.0, [94, 234, 212]);
        }
        if sim.nova_flash > 0.0 {
            let (sx, sy) = to_screen(sim.player);
            canvas.ring(
                sx,
                sy,
                150.0 * 0.62 * (1.15 - sim.nova_flash * 0.4),
                [251, 191, 36],
            );
        }
        for e in &sim.enemies {
            let (sx, sy) = to_screen(e.pos);
            if sx < -30.0 || sx > W as f32 + 30.0 || sy < -30.0 || sy > H as f32 + 30.0 {
                continue;
            }
            let color = if e.flash > 0.4 {
                [255, 255, 255]
            } else {
                match e.kind {
                    EnemyKind::Husk => [167, 139, 250],
                    EnemyKind::Skitter => [244, 114, 182],
                    EnemyKind::Brute => [220, 38, 38],
                    EnemyKind::Wraith => [96, 165, 250],
                }
            };
            canvas.circle(sx, sy, (e.radius * 0.62).max(3.0), color);
        }
        for p in &sim.projectiles {
            let (sx, sy) = to_screen(p.pos);
            canvas.circle(sx, sy, 3.5, [253, 224, 71]);
        }
        // Orbit blades
        let blades = 3;
        for b in 0..blades {
            let a = sim.orbit_angle + b as f32 * std::f32::consts::TAU / blades as f32;
            let pos = sim.player + Vec2::new(a.cos(), a.sin()) * 92.0;
            let (sx, sy) = to_screen(pos);
            canvas.circle(sx, sy, 7.0, [226, 232, 240]);
        }
        let (sx, sy) = to_screen(sim.player);
        canvas.circle(sx, sy, 11.0, [251, 146, 60]);
        canvas.circle(sx, sy, 6.0, [255, 237, 213]);

        canvas.write_ppm(&format!("{out}/frame_{frame:03}.ppm"));
    }
    println!(
        "wrote {frames} frames to {out}; final enemies={} kills={} level={}",
        sim.enemies.len(),
        sim.kills,
        sim.level
    );
}
