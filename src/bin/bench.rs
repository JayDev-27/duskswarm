//! Headless sim benchmark: how many enemies can the core step at 60fps?
//! Run: cargo run --release --bin bench
use duskswarm::{EnemyKind, Input, Sim, Upgrade, Vec2, WeaponKind};
use std::time::Instant;

fn bench(count: usize) -> f64 {
    let mut sim = Sim::new(1234);
    sim.hp = 1e12;
    sim.max_hp = 1e12;
    sim.apply_upgrade(Upgrade::Weapon(WeaponKind::OrbitBlades));
    sim.apply_upgrade(Upgrade::Weapon(WeaponKind::NovaPulse));
    for _ in 0..6 {
        sim.apply_upgrade(Upgrade::Weapon(WeaponKind::EmberDarts));
    }
    for i in 0..count {
        let a = i as f32 * 2.39996;
        let r = 180.0 + (i % 900) as f32 * 0.9;
        let kind = match i % 10 {
            0 => EnemyKind::Brute,
            1..=3 => EnemyKind::Skitter,
            4 => EnemyKind::Wraith,
            _ => EnemyKind::Husk,
        };
        sim.spawn_enemy(Vec2::new(a.cos() * r, a.sin() * r), kind, 400.0, false);
    }
    // Warm up, then measure steady-state step time. Enemies are near-unkillable
    // (hp_scale 400) so the population stays at the target count.
    for _ in 0..60 {
        sim.step(Input::default(), 1.0 / 60.0);
        sim.pending_choices.clear();
    }
    let steps = 300;
    let start = Instant::now();
    for _ in 0..steps {
        sim.step(Input::default(), 1.0 / 60.0);
        sim.pending_choices.clear();
    }
    start.elapsed().as_secs_f64() * 1000.0 / steps as f64
}

fn main() {
    println!("Duskswarm sim benchmark (single thread, release build)");
    println!("{:>10} {:>12} {:>14}", "enemies", "ms/step", "steps/sec");
    for count in [1_000, 5_000, 10_000, 25_000, 50_000, 100_000] {
        let ms = bench(count);
        println!("{:>10} {:>12.3} {:>14.0}", count, ms, 1000.0 / ms);
    }
    println!("\n60fps budget is 16.7ms/step for sim + render combined.");
}
