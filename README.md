# Duskswarm

**A bullet-heaven survival game in Rust. One ember against the dusk. The swarm does not stop, so neither do you.**

![Duskswarm gameplay: thousands of enemies converging on one player](docs/demo.gif)

Move with WASD. Your weapons fire on their own. Kill the swarm, vacuum up
their ember gems, level up, pick one of three powers, and see how long you
last as the dusk thickens from a trickle to a flood.

## Why another bullet heaven?

Performance is the game. The simulation core is deterministic, rendering-free
Rust with spatial hashing, and it steps **100,000 enemies in under 4ms**
single-threaded (measured on a 2-CPU Linux VM, release build):

```
   enemies      ms/step      steps/sec
      1000        0.038          25982
      5000        0.188           5332
     10000        0.377           2653
     25000        0.960           1042
     50000        1.941            515
    100000        3.972            252
```

Reproduce it yourself: `cargo run --release --bin bench`. The 60fps budget
is 16.7ms per frame for sim and render combined, so the swarm can grow far
past what the screen can show.

## Play

```sh
cargo run --release
```

WASD or arrow keys to move. On level-up, click a card or press 1/2/3.
Press R after death to run again.

## What's inside

- **3 auto-weapons**: Ember Darts (nearest-target), Orbit Blades, Nova Pulse.
  Each levels up: more projectiles, pierce, bigger shockwaves.
- **4 enemy kinds** plus elites: Husks, fast Skitters, tank Brutes, Wraiths.
- **Scaling spawner**: a few per second at duskfall, hundreds per second by
  minute five, with health scaling to match your build.
- **Level-up draft**: 3 choices from weapons and stat upgrades every level.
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

- More weapons and evolutions, boss waves every 5 minutes
- Meta-progression between runs, multiple characters
- WASM build so it runs in the browser
- Mod support: data-driven weapons and enemies

## License

MIT OR Apache-2.0, at your option.

Duskswarm is an original game. It is not affiliated with, endorsed by, or
derived from any other game; all names, art, and code are original, and only
genre mechanics (move, auto-attack, level up) are shared with the
bullet-heaven genre at large.
