# Duskswarm

**A bullet-heaven survival game in Rust. One ember against the dusk. The swarm does not stop, so neither do you.**

![Duskswarm gameplay: thousands of enemies converging on one player](docs/demo.gif)

Move with WASD. Your weapons fire on their own. Kill the swarm, vacuum up
their ember gems, level up, pick one of three powers, and see how long you
last as the dusk thickens from a trickle to a flood.

## Why another bullet heaven?

Performance is the game. The simulation core is deterministic, rendering-free
Rust with spatial hashing, and it steps **100,000 enemies in about 4.3ms**
single-threaded (measured on a 2-CPU Linux VM, release build):

```
   enemies      ms/step      steps/sec
      1000        0.215           4658
      5000        0.653           1532
     10000        1.186            843
     25000        1.045            957
     50000        2.007            498
    100000        4.348            230
```

Reproduce it yourself: `cargo run --release --bin bench`. The 60fps budget
is 16.7ms per frame for sim and render combined, so the swarm can grow far
past what the screen can show.

## Play

```sh
cargo run --release
```

Pick a character first (press 1-3 or click a card), then WASD or arrow
keys to move. Esc or P pauses the run (overlay shows your loadout and
run stats; resuming does not jump time). On level-up, click a card or press 1/2/3. After death,
embers from the run bank into permanent upgrades: press 1-5 on the
game-over screen to buy ranks, R to run again, C to change character.
Progress saves to `duskswarm-save.txt` (override with `DUSKSWARM_SAVE`).

## What's inside

- **3 characters**: Ember Ashling (balanced, Ember Darts), Sable Scout
  (fast, wide gem magnet, fragile, attuned Orbit Blades on a wide ring),
  Cinder Bulwark (slow, armored, deep health pool, attuned Nova Pulse
  that holds its charge for a foe in range). Attunement is an early
  reach boost that converges to the standard weapon as it levels.
  Chosen on a pre-run screen and persisted in the save; meta ranks
  stack on top.
- **4 auto-weapons**: Ember Darts (nearest-target), Orbit Blades, Nova Pulse,
  and Grave Arc, lightning that strikes the nearest foe then leaps to
  nearby foes with falling damage. Each levels up: more projectiles,
  pierce, bigger shockwaves, longer chains.
- **Weapon evolutions at level 5**: Ember Darts become Dart Storm (+2
  homing darts), Orbit Blades become Blade Ring (+3 blades on a wider
  ring), Nova Pulse becomes Nova Chain (a second pulse 0.45s later at
  60% damage), Grave Arc becomes Stormreap (+3 jumps, longer leaps,
  gentler falloff). The draft card and HUD show the evolved name.
- **4 enemy kinds** plus elites: Husks, fast Skitters, tank Brutes, Wraiths.
- **Boss waves every 5 minutes**: a warning banner counts down, then the
  Dusk Warden arrives - fast, huge, and it lunges on a locked line every
  7 seconds so straight-line kiting is not a free win. A boss health bar
  tracks the fight.
- **Meta-progression**: every run banks embers (kills, level, boss
  kills, survival time) that buy permanent ranks in five tracks -
  vitality, swiftness, magnetism, warding, greed - five ranks each,
  saved between sessions. A fresh save changes nothing, so audit and
  bench numbers stay comparable.
- **Reward chests**: elites drop a 1-reward chest, bosses a 3-reward chest.
  Walk over one and the rewards roll from the level-up pool and apply at
  once.
- **Scaling spawner**: a trickle at duskfall to a capped flood, enemy
  separation steering, far-enemy recycling, health scaling to match.
- **Pause + run summary**: Esc/P freezes the run with a loadout/stats
  overlay; the game-over screen summarises time, level, kills, boss
  kills, chests opened and final weapons with levels.
- **Level-up draft**: 3 choices, weapons cap at level 8, every owed
  choice from a multi-level gem haul is served.
- **Balance-audited**: a headless kiting bot plays full runs
  (`cargo run --release --bin audit -- 10 7 --character scout`);
  see QA.md for measured per-character curves.
- **Deterministic sim core** (`src/lib.rs`, zero dependencies): the client,
  the benchmark, and the headless GIF renderer all drive the same code, so
  tests and benchmarks exercise the real game.

## Develop

```sh
cargo test --no-default-features   # sim tests, no window needed
cargo run --release --bin bench    # performance numbers above
cargo run --release --bin gif -- frames && python3 docs/make_gif.py frames docs/demo.gif
```

## Roadmap

- More weapons
- Multiple characters with distinct starting weapons
- WASM build so it runs in the browser
- Mod support: data-driven weapons and enemies

## License

MIT OR Apache-2.0, at your option.

Duskswarm is an original game. It is not affiliated with, endorsed by, or
derived from any other game; all names, art, and code are original, and only
genre mechanics (move, auto-attack, level up) are shared with the
bullet-heaven genre at large.
