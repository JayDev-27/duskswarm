# Duskswarm notes

Repo: https://github.com/aniketatgithub/duskswarm (v0.4.0, Dec 16 2026)
Local: ~/workspace/games/duskswarm. Rust toolchain: ~/workspace/.cargo-dusk/bin/cargo
(RUSTUP_HOME=~/workspace/.rustup-dusk CARGO_HOME=~/workspace/.cargo-dusk, CARGO_BUILD_JOBS=2)

State: v0.4.0 weapon evolutions shipped (Dart Storm +2 homing darts
2.2rad/s, Blade Ring +3 blades r128, Nova Chain 2nd pulse 0.45s/60%/85%).
Audit before->after seed7 HP148/225->9/125 kills7942->7604, seed42
HP32/125->62/125 kills6965->6005, boss killed both both times. 21 tests.
Prior: v0.3.0 boss waves + chests shipped. Boss every 300s (10s warning
banner, charge lunge every 7s, HP bar), elite chest 1 reward, boss chest
3 rewards. Audit bot kills the wave-1 boss on seeds 7/42/99/1 and opens
chests; ends 10min at HP 32-148. 17 tests. Deterministic sim core (src/lib.rs, zero deps), macroquad
client, bench + gif headless bins. 7 sim tests, clippy clean, CI on push.
Perf (2-CPU VM, release, single thread): 100k enemies 3.97ms/step,
50k 1.94ms, 10k 0.38ms. GIF: docs/demo.gif (150 frames, bot-driven).

Next queue (loop):
3. Meta-progression: ember currency, permanent upgrades, save file.
4. Characters with distinct starting weapons/stats.
5. WASM build (macroquad supports it) + itch.io page.
6. Data-driven weapons/enemies (TOML) as modding wedge.
7. Audio: procedural hits/pickups via macroquad audio.
8. Starter issues for contributors; awesome-rust/gamedev listings.
9. X dev GIF cadence: 100k-enemy bench clip is the launch hook.
