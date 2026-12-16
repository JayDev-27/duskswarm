//! Headless balance audit: a kiting bot plays full runs and reports the
//! survivability / progression curve minute by minute.
//! Run: cargo run --release --bin audit [minutes] [seed]
use duskswarm::{Input, Sim, Upgrade, Vec2, WeaponKind};

fn bot_dir(sim: &Sim) -> Vec2 {
    // Flee the weighted local enemy centroid, drift toward nearby gems.
    let mut flee = Vec2::ZERO;
    for e in &sim.enemies {
        let d2 = e.pos.dist2(sim.player);
        if d2 < 340.0 * 340.0 {
            let w = (if e.boss {
                6.0
            } else if e.elite {
                2.5
            } else {
                1.0
            }) / (d2.sqrt() + 20.0);
            flee = flee + (sim.player - e.pos).norm() * w;
        }
    }
    let mut seek = Vec2::ZERO;
    let mut best = f32::MAX;
    for g in &sim.gems {
        let d2 = g.pos.dist2(sim.player);
        if d2 < best && d2 < 500.0 * 500.0 {
            best = d2;
            seek = (g.pos - sim.player).norm();
        }
    }
    // Chests outrank gems: they are free upgrades.
    for c in &sim.chests {
        let d2 = c.pos.dist2(sim.player);
        if d2 < 600.0 * 600.0 {
            seek = (c.pos - sim.player).norm() * 1.6;
            break;
        }
    }
    let dir = flee.norm() + seek * 0.55 + Vec2::new(-flee.norm().y, flee.norm().x) * 0.35;
    if dir.len() < 0.01 {
        Vec2::new(1.0, 0.0)
    } else {
        dir
    }
}

fn pick(sim: &Sim) -> Upgrade {
    // Greedy: new weapons first, then weapon levels, then survival.
    let rank = |u: &Upgrade| match u {
        Upgrade::Weapon(k) => {
            if sim.weapons.iter().any(|w| w.kind == *k) {
                2
            } else {
                0
            }
        }
        Upgrade::MaxHealth | Upgrade::Armor => 3,
        Upgrade::MoveSpeed => 4,
        Upgrade::Magnet => 5,
        Upgrade::Feast => 6,
    };
    *sim.pending_choices.iter().min_by_key(|u| rank(u)).unwrap()
}

fn main() {
    let minutes: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(10.0);
    let seed: u64 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let mut sim = Sim::new(seed);
    let mut first_level_at: Option<f32> = None;
    let mut next_report = 60.0f32;
    let mut peak_enemies = 0usize;
    println!("audit seed={seed} bot=kiting greedy-draft");
    println!(
        "{:>6} {:>6} {:>7} {:>8} {:>7} {:>6} {:>5}",
        "t(s)", "level", "kills", "enemies", "hp", "gems", "wep"
    );
    while sim.time < minutes * 60.0 && !sim.game_over {
        if !sim.pending_choices.is_empty() {
            let c = pick(&sim);
            sim.apply_upgrade(c);
            continue;
        }
        let dir = bot_dir(&sim);
        sim.step(Input { dir }, 1.0 / 60.0);
        peak_enemies = peak_enemies.max(sim.enemies.len());
        if first_level_at.is_none() && sim.level >= 2 {
            first_level_at = Some(sim.time);
        }
        if sim.time >= next_report {
            println!(
                "{:>6.0} {:>6} {:>7} {:>8} {:>7.0} {:>6} {:>5}",
                sim.time,
                sim.level,
                sim.kills,
                sim.enemies.len(),
                sim.hp,
                sim.gems.len(),
                sim.weapons.len()
            );
            next_report += 60.0;
        }
    }
    let weapons: Vec<String> = sim
        .weapons
        .iter()
        .map(|w| format!("{:?}L{}", w.kind, w.level))
        .collect();
    println!(
        "END t={:.0}s game_over={} level={} kills={} hp={:.0}/{:.0} peak_enemies={} first_level_at={} weapons={:?} speed={:.0} magnet={:.0} armor={:.2} boss_kills={} chests_opened={}",
        sim.time,
        sim.game_over,
        sim.level,
        sim.kills,
        sim.hp,
        sim.max_hp,
        peak_enemies,
        first_level_at
            .map(|t| format!("{t:.1}s"))
            .unwrap_or_else(|| "never".into()),
        weapons,
        sim.speed,
        sim.magnet,
        sim.armor,
        sim.boss_kills,
        sim.chests_opened
    );
    let _ = WeaponKind::EmberDarts;
}
