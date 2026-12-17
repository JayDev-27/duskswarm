//! Headless balance audit: a kiting bot plays full runs and reports the
//! survivability / progression curve minute by minute.
//! Run: cargo run --release --bin audit [minutes] [seed] [--character ashling|scout|bulwark]
//! The flag may appear anywhere; positional minutes/seed keep their
//! old meaning, and the default (ashling) run is unchanged.
use duskswarm::{Character, Input, Meta, Sim, Upgrade, Vec2, WeaponKind};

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

fn parse_args(args: &[String]) -> Result<(f32, u64, Character), String> {
    let mut positional: Vec<&str> = Vec::new();
    let mut character = Character::Ashling;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--character" {
            let value = args
                .get(i + 1)
                .ok_or("--character needs a value: ashling|scout|bulwark")?;
            character = parse_character(value)?;
            i += 2;
        } else if let Some(value) = arg.strip_prefix("--character=") {
            character = parse_character(value)?;
            i += 1;
        } else if arg.starts_with("--") {
            return Err(format!("unknown flag {arg}"));
        } else {
            positional.push(arg);
            i += 1;
        }
    }
    let minutes = match positional.first() {
        Some(v) => v.parse().map_err(|_| format!("bad minutes {v}"))?,
        None => 10.0,
    };
    let seed = match positional.get(1) {
        Some(v) => v.parse().map_err(|_| format!("bad seed {v}"))?,
        None => 7,
    };
    if positional.len() > 2 {
        return Err("too many positional arguments".into());
    }
    Ok((minutes, seed, character))
}

fn parse_character(value: &str) -> Result<Character, String> {
    // Strict, unlike save-file parsing: a typo must not silently
    // audit the wrong character and pollute balance numbers.
    match value {
        "ashling" => Ok(Character::Ashling),
        "scout" => Ok(Character::SableScout),
        "bulwark" => Ok(Character::CinderBulwark),
        other => Err(format!(
            "unknown character {other}: expected ashling|scout|bulwark"
        )),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (minutes, seed, character) = match parse_args(&args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("audit: {e}");
            eprintln!("usage: audit [minutes] [seed] [--character ashling|scout|bulwark]");
            std::process::exit(2);
        }
    };
    // Fresh meta (no ranks), so characters are compared on base stats.
    // Ashling on a fresh meta is identical to Sim::new(seed).
    let mut sim = Sim::with_character(seed, &Meta::default(), character);
    let mut first_level_at: Option<f32> = None;
    let mut next_report = 60.0f32;
    let mut peak_enemies = 0usize;
    println!(
        "audit seed={seed} character={} ({}) bot=kiting greedy-draft",
        character.save_token(),
        character.name()
    );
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn defaults_are_ashling_ten_minutes_seed_seven() {
        assert_eq!(parse_args(&[]).unwrap(), (10.0, 7, Character::Ashling));
        assert_eq!(
            parse_args(&args(&["10", "42"])).unwrap(),
            (10.0, 42, Character::Ashling)
        );
    }

    #[test]
    fn character_flag_works_anywhere_and_with_equals() {
        assert_eq!(
            parse_args(&args(&["--character", "scout", "10", "42"])).unwrap(),
            (10.0, 42, Character::SableScout)
        );
        assert_eq!(
            parse_args(&args(&["10", "7", "--character=bulwark"])).unwrap(),
            (10.0, 7, Character::CinderBulwark)
        );
    }

    #[test]
    fn bad_character_or_flag_is_an_error_not_a_fallback() {
        assert!(parse_args(&args(&["--character", "scot"])).is_err());
        assert!(parse_args(&args(&["--character"])).is_err());
        assert!(parse_args(&args(&["--fast"])).is_err());
        assert!(parse_args(&args(&["10", "7", "extra"])).is_err());
    }
}
