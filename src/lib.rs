//! Duskswarm simulation core.
//!
//! Deterministic, rendering-free game logic for a bullet-heaven survival
//! game: one player, auto-firing weapons, and a swarm that scales to
//! thousands of enemies. The client (macroquad), the headless benchmark,
//! and the GIF renderer all drive this same core, so every performance
//! number in the README is reproducible with `cargo run --release --bin bench`.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn len2(self) -> f32 {
        self.x * self.x + self.y * self.y
    }
    pub fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            Self::new(self.x / l, self.y / l)
        } else {
            Self::ZERO
        }
    }
    pub fn dist2(self, other: Self) -> f32 {
        (self - other).len2()
    }
}

impl std::ops::Add for Vec2 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
}
impl std::ops::Sub for Vec2 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
}
impl std::ops::Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s)
    }
}

/// Small deterministic RNG (xorshift64*) so runs and tests are reproducible.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniform in [0, 1).
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.f32() * (hi - lo)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Husk,
    Skitter,
    Brute,
    Wraith,
}

impl EnemyKind {
    pub fn stats(self) -> (f32, f32, f32, f32) {
        // (hp, speed, radius, contact dps)
        match self {
            EnemyKind::Husk => (12.0, 52.0, 13.0, 9.0),
            EnemyKind::Skitter => (6.0, 96.0, 9.0, 6.0),
            EnemyKind::Brute => (160.0, 34.0, 26.0, 22.0),
            EnemyKind::Wraith => (30.0, 74.0, 12.0, 14.0),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub radius: f32,
    pub dps: f32,
    pub kind: EnemyKind,
    pub elite: bool,
    pub flash: f32,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub damage: f32,
    pub pierce: u32,
    pub life: f32,
    pub radius: f32,
}

#[derive(Clone, Debug)]
pub struct Gem {
    pub pos: Vec2,
    pub value: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
    EmberDarts,
    OrbitBlades,
    NovaPulse,
}

impl WeaponKind {
    pub fn name(self) -> &'static str {
        match self {
            WeaponKind::EmberDarts => "Ember Darts",
            WeaponKind::OrbitBlades => "Orbit Blades",
            WeaponKind::NovaPulse => "Nova Pulse",
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            WeaponKind::EmberDarts => "Hurls darts at the nearest foe.",
            WeaponKind::OrbitBlades => "Blades circle you, shredding contact.",
            WeaponKind::NovaPulse => "Periodic shockwave around you.",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Weapon {
    pub kind: WeaponKind,
    pub level: u32,
    pub cooldown: f32,
}

impl Weapon {
    fn new(kind: WeaponKind) -> Self {
        Self {
            kind,
            level: 1,
            cooldown: 0.3,
        }
    }
    fn damage(&self) -> f32 {
        let base = match self.kind {
            WeaponKind::EmberDarts => 14.0,
            WeaponKind::OrbitBlades => 22.0,
            WeaponKind::NovaPulse => 26.0,
        };
        base * (1.0 + 0.45 * (self.level - 1) as f32)
    }
    fn period(&self) -> f32 {
        match self.kind {
            WeaponKind::EmberDarts => (0.62 - 0.05 * self.level as f32).max(0.18),
            WeaponKind::OrbitBlades => 0.30,
            WeaponKind::NovaPulse => (2.4 - 0.18 * self.level as f32).max(0.9),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upgrade {
    Weapon(WeaponKind),
    MoveSpeed,
    MaxHealth,
    Magnet,
    Armor,
}

impl Upgrade {
    pub fn title(self) -> String {
        match self {
            Upgrade::Weapon(k) => k.name().to_string(),
            Upgrade::MoveSpeed => "Swift Boots".into(),
            Upgrade::MaxHealth => "Ember Heart".into(),
            Upgrade::Magnet => "Grave Magnet".into(),
            Upgrade::Armor => "Duskweave Coat".into(),
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            Upgrade::Weapon(k) => k.blurb(),
            Upgrade::MoveSpeed => "+12% movement speed.",
            Upgrade::MaxHealth => "+25 max health, heal 25.",
            Upgrade::Magnet => "+45% gem pickup radius.",
            Upgrade::Armor => "Take 12% less contact damage.",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub dir: Vec2,
}

pub struct Sim {
    pub player: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub magnet: f32,
    pub armor: f32,
    pub level: u32,
    pub xp: u32,
    pub xp_next: u32,
    pub kills: u64,
    pub time: f32,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub gems: Vec<Gem>,
    pub weapons: Vec<Weapon>,
    pub pending_choices: Vec<Upgrade>,
    pub game_over: bool,
    pub spawn_timer: f32,
    pub orbit_angle: f32,
    pub nova_flash: f32,
    rng: Rng,
    grid: HashMap<(i32, i32), Vec<usize>>,
}

const CELL: f32 = 64.0;

impl Sim {
    pub fn new(seed: u64) -> Self {
        Self {
            player: Vec2::ZERO,
            hp: 100.0,
            max_hp: 100.0,
            speed: 215.0,
            magnet: 90.0,
            armor: 0.0,
            level: 1,
            xp: 0,
            xp_next: 6,
            kills: 0,
            time: 0.0,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            gems: Vec::new(),
            weapons: vec![Weapon::new(WeaponKind::EmberDarts)],
            pending_choices: Vec::new(),
            game_over: false,
            spawn_timer: 0.0,
            orbit_angle: 0.0,
            nova_flash: 0.0,
            rng: Rng::new(seed),
            grid: HashMap::new(),
        }
    }

    pub fn spawn_enemy(&mut self, pos: Vec2, kind: EnemyKind, hp_scale: f32, elite: bool) {
        let (hp, speed, radius, dps) = kind.stats();
        let hp = hp * hp_scale * if elite { 14.0 } else { 1.0 };
        self.enemies.push(Enemy {
            pos,
            hp,
            max_hp: hp,
            speed: speed * self.rng.range(0.88, 1.12),
            radius: radius * if elite { 1.9 } else { 1.0 },
            dps: dps * if elite { 2.2 } else { 1.0 },
            kind,
            elite,
            flash: 0.0,
        });
    }

    /// Enemy budget and mix ramp with survival time. The swarm is the point:
    /// by minute five the spawner is feeding hundreds per second.
    fn spawn_rate(&self) -> f32 {
        2.2 + self.time * 0.55 + (self.time / 60.0).powi(2) * 6.0
    }

    fn spawn_wave(&mut self, dt: f32) {
        self.spawn_timer -= dt;
        let interval = 1.0 / self.spawn_rate();
        while self.spawn_timer <= 0.0 {
            self.spawn_timer += interval;
            let angle = self.rng.range(0.0, std::f32::consts::TAU);
            let dist = self.rng.range(620.0, 780.0);
            let pos = self.player + Vec2::new(angle.cos(), angle.sin()) * dist;
            let roll = self.rng.f32();
            let t = self.time;
            let kind = if t > 150.0 && roll < 0.05 {
                EnemyKind::Brute
            } else if t > 90.0 && roll < 0.22 {
                EnemyKind::Wraith
            } else if t > 35.0 && roll < 0.55 {
                EnemyKind::Skitter
            } else {
                EnemyKind::Husk
            };
            let elite = t > 120.0 && self.rng.f32() < 0.006;
            let scale = 1.0 + t / 95.0;
            self.spawn_enemy(pos, kind, scale, elite);
        }
    }

    fn rebuild_grid(&mut self) {
        for v in self.grid.values_mut() {
            v.clear();
        }
        for (i, e) in self.enemies.iter().enumerate() {
            let key = (
                (e.pos.x / CELL).floor() as i32,
                (e.pos.y / CELL).floor() as i32,
            );
            self.grid.entry(key).or_default().push(i);
        }
    }

    fn for_nearby<F: FnMut(usize)>(&self, pos: Vec2, radius: f32, mut f: F) {
        let min_x = ((pos.x - radius) / CELL).floor() as i32;
        let max_x = ((pos.x + radius) / CELL).floor() as i32;
        let min_y = ((pos.y - radius) / CELL).floor() as i32;
        let max_y = ((pos.y + radius) / CELL).floor() as i32;
        for cx in min_x..=max_x {
            for cy in min_y..=max_y {
                if let Some(cell) = self.grid.get(&(cx, cy)) {
                    for &i in cell {
                        f(i);
                    }
                }
            }
        }
    }

    fn nearest_enemy(&self, from: Vec2, max_dist: f32) -> Option<Vec2> {
        let mut best: Option<(f32, Vec2)> = None;
        // Coarse scan is fine: weapons fire a few times per second, and the
        // grid keeps the per-frame collision work near-linear.
        for e in &self.enemies {
            let d2 = e.pos.dist2(from);
            if d2 < max_dist * max_dist && best.map(|(b, _)| d2 < b).unwrap_or(true) {
                best = Some((d2, e.pos));
            }
        }
        best.map(|(_, p)| p)
    }

    fn fire_weapons(&mut self, dt: f32) {
        self.orbit_angle += dt * 2.6;
        self.nova_flash = (self.nova_flash - dt * 3.0).max(0.0);
        let mut new_projectiles = Vec::new();
        let mut nova: Option<(f32, f32)> = None; // (damage, radius)
        let mut orbit_hit: Option<f32> = None;
        let dart_target = self.nearest_enemy(self.player, 560.0);
        for w in &mut self.weapons {
            w.cooldown -= dt;
            if w.cooldown > 0.0 {
                continue;
            }
            match w.kind {
                WeaponKind::EmberDarts => {
                    if let Some(target) = dart_target {
                        w.cooldown = w.period();
                        let count = 1 + (w.level - 1) / 2;
                        let base = (target - self.player).norm();
                        for i in 0..count {
                            let spread = (i as f32 - (count - 1) as f32 / 2.0) * 0.11;
                            let (s, c) = spread.sin_cos();
                            let dir = Vec2::new(base.x * c - base.y * s, base.x * s + base.y * c);
                            new_projectiles.push(Projectile {
                                pos: self.player,
                                vel: dir * 640.0,
                                damage: w.damage(),
                                pierce: w.level / 3,
                                life: 1.1,
                                radius: 6.0,
                            });
                        }
                    } else {
                        w.cooldown = 0.08;
                    }
                }
                WeaponKind::OrbitBlades => {
                    w.cooldown = w.period();
                    orbit_hit = Some(w.damage());
                }
                WeaponKind::NovaPulse => {
                    w.cooldown = w.period();
                    nova = Some((w.damage(), 150.0 + 22.0 * w.level as f32));
                    self.nova_flash = 1.0;
                }
            }
        }
        self.projectiles.extend(new_projectiles);

        if let Some(damage) = orbit_hit {
            let blades = 2 + self
                .weapons
                .iter()
                .find(|w| w.kind == WeaponKind::OrbitBlades)
                .map(|w| w.level)
                .unwrap_or(1);
            let mut hits: Vec<usize> = Vec::new();
            for b in 0..blades {
                let a = self.orbit_angle + b as f32 * std::f32::consts::TAU / blades as f32;
                let blade = self.player + Vec2::new(a.cos(), a.sin()) * 92.0;
                self.for_nearby(blade, 40.0, |i| {
                    if self.enemies[i].pos.dist2(blade) < 42.0 * 42.0 {
                        hits.push(i);
                    }
                });
            }
            hits.sort_unstable();
            hits.dedup();
            for i in hits {
                self.enemies[i].hp -= damage;
                self.enemies[i].flash = 1.0;
            }
        }

        if let Some((damage, radius)) = nova {
            let player = self.player;
            let mut hits: Vec<usize> = Vec::new();
            self.for_nearby(player, radius, |i| {
                if self.enemies[i].pos.dist2(player) < radius * radius {
                    hits.push(i);
                }
            });
            for i in hits {
                let e = &mut self.enemies[i];
                e.hp -= damage;
                e.flash = 1.0;
                let push = (e.pos - player).norm() * 46.0;
                e.pos = e.pos + push;
            }
        }
    }

    fn step_projectiles(&mut self, dt: f32) {
        let mut dead_projectiles = vec![false; self.projectiles.len()];
        for (pi, p) in self.projectiles.iter_mut().enumerate() {
            p.pos = p.pos + p.vel * dt;
            p.life -= dt;
            if p.life <= 0.0 {
                dead_projectiles[pi] = true;
            }
        }
        // Collision pass needs immutable grid + mutable enemies; collect first.
        let mut hits: Vec<(usize, usize)> = Vec::new();
        for (pi, p) in self.projectiles.iter().enumerate() {
            if dead_projectiles[pi] {
                continue;
            }
            self.for_nearby(p.pos, 40.0, |ei| {
                let e = &self.enemies[ei];
                let rr = p.radius + e.radius;
                if e.pos.dist2(p.pos) < rr * rr {
                    hits.push((pi, ei));
                }
            });
        }
        for (pi, ei) in hits {
            if dead_projectiles[pi] {
                continue;
            }
            let dmg = self.projectiles[pi].damage;
            self.enemies[ei].hp -= dmg;
            self.enemies[ei].flash = 1.0;
            if self.projectiles[pi].pierce > 0 {
                self.projectiles[pi].pierce -= 1;
                self.projectiles[pi].damage *= 0.75;
            } else {
                dead_projectiles[pi] = true;
            }
        }
        let mut i = 0;
        self.projectiles.retain(|_| {
            let keep = !dead_projectiles[i];
            i += 1;
            keep
        });
    }

    fn step_enemies(&mut self, dt: f32) {
        let player = self.player;
        let mut contact_dps = 0.0f32;
        for e in &mut self.enemies {
            e.flash = (e.flash - dt * 6.0).max(0.0);
            let to = player - e.pos;
            let d = to.len();
            if d > e.radius + 14.0 {
                e.pos = e.pos + to.norm() * (e.speed * dt);
            } else {
                contact_dps += e.dps;
            }
        }
        // Cap stacked contact damage so a full surround is deadly but fair.
        let dps = contact_dps.min(46.0) * (1.0 - self.armor);
        self.hp -= dps * dt;
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.game_over = true;
        }
    }

    fn reap(&mut self) {
        let mut i = 0;
        let mut drops = Vec::new();
        self.enemies.retain(|e| {
            i += 1;
            let _ = i;
            if e.hp <= 0.0 {
                drops.push((e.pos, e.elite));
                false
            } else {
                true
            }
        });
        self.kills += drops.len() as u64;
        for (pos, elite) in drops {
            self.gems.push(Gem {
                pos,
                value: if elite { 25 } else { 1 },
            });
        }
        // Merge distant gems occasionally so pickup stays cheap late-game.
        if self.gems.len() > 900 {
            self.gems.sort_by(|a, b| {
                a.pos
                    .dist2(self.player)
                    .partial_cmp(&b.pos.dist2(self.player))
                    .unwrap()
            });
            let tail: Vec<Gem> = self.gems.drain(450..).collect();
            let total: u32 = tail.iter().map(|g| g.value).sum();
            if let Some(first) = tail.first() {
                self.gems.push(Gem {
                    pos: first.pos,
                    value: total,
                });
            }
        }
    }

    fn step_gems(&mut self, dt: f32) {
        let player = self.player;
        let magnet = self.magnet;
        let mut gained = 0u32;
        self.gems.retain_mut(|g| {
            let d2 = g.pos.dist2(player);
            if d2 < 26.0 * 26.0 {
                gained += g.value;
                false
            } else {
                if d2 < magnet * magnet {
                    g.pos = g.pos + (player - g.pos).norm() * (420.0 * dt);
                }
                true
            }
        });
        if gained > 0 {
            self.xp += gained;
            while self.xp >= self.xp_next {
                self.xp -= self.xp_next;
                self.level += 1;
                self.xp_next = 6 + self.level * 4;
                if self.pending_choices.is_empty() {
                    self.pending_choices = self.roll_choices();
                }
            }
        }
    }

    fn roll_choices(&mut self) -> Vec<Upgrade> {
        let mut pool = vec![
            Upgrade::MoveSpeed,
            Upgrade::MaxHealth,
            Upgrade::Magnet,
            Upgrade::Armor,
        ];
        for kind in [
            WeaponKind::EmberDarts,
            WeaponKind::OrbitBlades,
            WeaponKind::NovaPulse,
        ] {
            pool.push(Upgrade::Weapon(kind));
        }
        let mut out = Vec::new();
        while out.len() < 3 && !pool.is_empty() {
            let i = self.rng.below(pool.len());
            out.push(pool.remove(i));
        }
        out
    }

    pub fn apply_upgrade(&mut self, upgrade: Upgrade) {
        match upgrade {
            Upgrade::Weapon(kind) => {
                if let Some(w) = self.weapons.iter_mut().find(|w| w.kind == kind) {
                    w.level += 1;
                } else {
                    self.weapons.push(Weapon::new(kind));
                }
            }
            Upgrade::MoveSpeed => self.speed *= 1.12,
            Upgrade::MaxHealth => {
                self.max_hp += 25.0;
                self.hp = (self.hp + 25.0).min(self.max_hp);
            }
            Upgrade::Magnet => self.magnet *= 1.45,
            Upgrade::Armor => self.armor = (self.armor + 0.12).min(0.6),
        }
        self.pending_choices.clear();
    }

    /// Advance the simulation. Pauses while a level-up choice is pending
    /// or after game over, matching the client flow.
    pub fn step(&mut self, input: Input, dt: f32) {
        if self.game_over || !self.pending_choices.is_empty() {
            return;
        }
        let dt = dt.min(1.0 / 30.0);
        self.time += dt;
        self.player = self.player + input.dir.norm() * (self.speed * dt);
        self.spawn_wave(dt);
        self.rebuild_grid();
        self.fire_weapons(dt);
        self.step_projectiles(dt);
        self.step_enemies(dt);
        self.reap();
        self.step_gems(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(sim: &mut Sim, seconds: f32, input: Input) {
        let steps = (seconds * 60.0) as usize;
        for _ in 0..steps {
            if !sim.pending_choices.is_empty() {
                let c = sim.pending_choices[0];
                sim.apply_upgrade(c);
            }
            sim.step(input, 1.0 / 60.0);
        }
    }

    #[test]
    fn player_moves() {
        let mut sim = Sim::new(7);
        run(
            &mut sim,
            1.0,
            Input {
                dir: Vec2::new(1.0, 0.0),
            },
        );
        assert!(sim.player.x > 150.0);
    }

    #[test]
    fn weapons_kill_and_drop_gems() {
        let mut sim = Sim::new(7);
        for i in 0..20 {
            sim.spawn_enemy(
                Vec2::new(120.0 + i as f32 * 8.0, 0.0),
                EnemyKind::Husk,
                1.0,
                false,
            );
        }
        run(&mut sim, 8.0, Input::default());
        assert!(sim.kills > 0, "expected kills, got {}", sim.kills);
    }

    #[test]
    fn xp_levels_up_and_offers_three_choices() {
        let mut sim = Sim::new(7);
        for _ in 0..30 {
            sim.gems.push(Gem {
                pos: sim.player,
                value: 1,
            });
        }
        sim.step(Input::default(), 1.0 / 60.0);
        assert!(sim.level > 1);
        assert_eq!(sim.pending_choices.len(), 3);
        let choice = sim.pending_choices[0];
        sim.apply_upgrade(choice);
        assert!(sim.pending_choices.is_empty());
    }

    #[test]
    fn swarm_scales_and_player_can_die() {
        let mut sim = Sim::new(7);
        run(&mut sim, 45.0, Input::default());
        assert!(sim.enemies.len() > 40, "enemies: {}", sim.enemies.len());
        assert!(sim.game_over || sim.hp < sim.max_hp);
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut a = Sim::new(42);
        let mut b = Sim::new(42);
        run(&mut a, 10.0, Input::default());
        run(&mut b, 10.0, Input::default());
        assert_eq!(a.kills, b.kills);
        assert_eq!(a.enemies.len(), b.enemies.len());
        assert!((a.hp - b.hp).abs() < 0.001);
    }

    #[test]
    fn orbit_and_nova_weapons_work() {
        let mut sim = Sim::new(7);
        sim.apply_upgrade(Upgrade::Weapon(WeaponKind::OrbitBlades));
        sim.apply_upgrade(Upgrade::Weapon(WeaponKind::NovaPulse));
        for i in 0..40 {
            let a = i as f32 * 0.157;
            sim.spawn_enemy(
                Vec2::new(a.cos() * 90.0, a.sin() * 90.0),
                EnemyKind::Husk,
                1.0,
                false,
            );
        }
        run(&mut sim, 6.0, Input::default());
        assert!(sim.kills > 5, "kills {}", sim.kills);
    }

    #[test]
    fn thousands_of_enemies_step() {
        let mut sim = Sim::new(7);
        sim.hp = 1e9;
        sim.max_hp = 1e9;
        for i in 0..5000 {
            let a = i as f32 * 2.39996;
            let r = 200.0 + (i % 500) as f32;
            sim.spawn_enemy(
                Vec2::new(a.cos() * r, a.sin() * r),
                EnemyKind::Husk,
                50.0,
                false,
            );
        }
        run(&mut sim, 2.0, Input::default());
        assert!(sim.enemies.len() > 4000);
    }
}
