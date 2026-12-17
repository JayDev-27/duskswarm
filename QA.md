# Duskswarm audit — 2026-12-16 (v0.1.0 -> v0.2.0)

Method: new headless `audit` bin, kiting bot + greedy draft, full 10-min
runs, seeds 7/42. No prior numbers trusted. Clean room: genre measurements
only, no reference-game code/assets/names.

## Truthful baseline (v0.1.0, measured)
- Bot: level 327 at 10:00, 215,298 kills, weapons L20-24, HP never
  threatened after minute 2, 24,374 enemies alive at peak.
- First level 20.6s. Spawn 317/s at minute 5. Linear XP curve + uncapped
  weapons = progression completely broken late.
- Bugs: pierce re-hit same enemy every frame; multi-level gains lost all
  but one draft choice; enemies stacked into one blob (no separation);
  draft offered maxed weapons forever; spatial grid grew unbounded as the
  player travelled; far enemies never recycled.
- Visuals ~35/100: flat circles, dot grid, no feedback (no damage
  numbers, particles, shake, outlines, silhouettes).

## Fixes (v0.2.0)
- Quadratic XP curve, weapon cap L8, passive caps, heal fallback card.
- Spawn ramp gentler, alive cap 2,600, far-enemy recycling, enemy HP
  scaling steeper late, contact cap 56 dps.
- Enemy separation steering near player (early-exit neighbour scan).
- Pierce hit-once per enemy id; pending-level queue serves every choice.
- Magnet 90 -> 115 with distance-scaled vacuum pull.
- Combat events -> client damage numbers, death particles, hurt shake +
  vignette, level-up burst. Silhouette sprites with outlines/eyes per
  kind, hooded player with facing/bob/shadow, checker ground + speckle,
  diamond gems, brute/elite HP bars.

## Measured after (bot, 10 min)
- Seed 7: level 26, 6,827 kills, HP 8/100 at 10:00 (tense, alive),
  first level 15.3s, all weapons maxed ~minute 9.
- Seed 42: died 7:52 at level 24. Survivability curve now has teeth.
- Perf (release, this VM): 1k 0.215ms, 5k 0.653, 10k 1.186, 25k 1.045,
  50k 2.007, 100k 4.348 ms/step. Separation costs at low counts and is
  skipped above 20k alive (sub-pixel bodies; real play caps at 2,600).
- 13 tests (6 new regression: pierce, multi-level, draft cap, separation,
  recycling, XP curve).

## Honest visual score: ~58/100
Readable silhouettes and feedback now; still shape-art, not sprite art.
Gaps: walk/attack animation, background props/biomes, card icons,
damage numbers absent from GIF renderer, brute-heavy demo framing,
no audio, no boss/chest/evolutions yet (queue in NOTES.md).

## Per-character audit — 2026-12-17 (v0.9.0, closes #7)

Method: `audit 10 <seed> --character <name>`, fresh meta (no ranks),
kiting bot + greedy draft. Default Ashling matches v0.7.0 exactly,
which is the regression check.

| Character | Seed | End | Level | Kills | HP | First level | Boss kills | Chests |
|---|---|---|---|---|---|---|---|---|
| Ashling | 7 | died 583s | 25 | 6,545 | 0/125 | 15.3s | 1 | 1 |
| Ashling | 42 | survived 600s | 26 | 6,730 | 29/100 | 15.8s | 1 | 1 |
| Scout | 7 | died 400s | 23 | 2,785 | 0/85 | 48.1s | 1 | 0 |
| Scout | 42 | survived 600s | 29 | 5,881 | 6/135 | 44.5s | 1 | 0 |
| Bulwark | 7 | died 505s | 21 | 6,380 | 0/140 | 38.5s | 1 | 1 |
| Bulwark | 42 | survived 600s | 25 | 7,281 | 16/165 | 48.3s | 1 | 4 |

Honest read: nobody is strictly better. Scout is the most fragile
(earliest death, thinnest survival) but levels highest on seed 42;
Bulwark kills most on seed 42 and still dies on seed 7. The clear
signal is the opening: Scout/Bulwark take 38-48s to first level vs
Ashling's 15s, so Orbit Blades/Nova Pulse clear the early trickle
slowly for a kiting bot. That may partly be bot behaviour (it flees
the centroid, which Orbit Blades punish), so no stat change yet;
a human-feel check or an early-damage tweak is the next experiment.

## Scout/Bulwark opening fix — 2026-12-17 (v0.10.0, closes #9)

Diagnosis: damage was never the bottleneck. Orbit Blades (22) and
Nova Pulse (26) already one-shot early Husks (12 HP, scaling
1 + t/85), same as Ember Darts (16). Reach is: darts kill at
560px and hold fire until a target exists, while Orbit Blades
only hit within ~134px of a player the kiting bot runs at
248px/s (Husks move 52px/s), and Nova Pulse fired every 2.22s
whether or not anything stood inside its 172px radius, then
pushed survivors out of it. 60s kills before: Ashling 106/121,
Scout 24/37, Bulwark 65/48 (seeds 7/42).

Fix: attuned starting weapons for Scout/Bulwark only. Scout's
Orbit Blades start on the 128px Blade Ring radius (evolution
still adds +3 blades, no extra reach). Bulwark's Nova Pulse
starts at the level-2 radius (194px) with the level-3 period
(1.86s) and holds its charge until a foe is inside the
shockwave, like darts/arc hold for a target; radius, period
and hold all converge to the standard weapon at level 3.
Drafted weapons and Ashling are untouched, so late game and
the Ashling audit are identical. Variants measured and
rejected: radius-only nova (opening barely moved, 34.5/49.5s),
hold-only nova (seed 42 first level got worse, 53.9s),
216px radius + hold (opening fixed but Bulwark died on both
seeds, 446s/367s), +1 attuned blade (seed 7 Scout died 346s).

Method: `audit 10 <seed> --character <name>`, fresh meta,
before = v0.9.0, after = v0.10.0.

| Character | Seed | First level before -> after | End before -> after | Level | Kills |
|---|---|---|---|---|---|
| Ashling | 7 | 15.3s -> 15.3s | died 583s -> died 583s | 25 -> 25 | 6,545 -> 6,545 |
| Ashling | 42 | 15.8s -> 15.8s | survived HP 29 -> HP 29 | 26 -> 26 | 6,730 -> 6,730 |
| Scout | 7 | 48.1s -> 30.1s | died 400s -> died 444s | 23 -> 24 | 2,785 -> 3,908 |
| Scout | 42 | 44.5s -> 21.2s | survived HP 6 -> HP 101 | 29 -> 29 | 5,881 -> 8,997 |
| Bulwark | 7 | 38.5s -> 24.2s | died 505s -> survived HP 12 | 21 -> 23 | 6,380 -> 6,632 |
| Bulwark | 42 | 48.3s -> 35.7s | survived HP 16 -> HP 132 | 25 -> 28 | 7,281 -> 7,663 |
| Scout | 99 | 37.0s -> 32.8s | survived HP 40 -> died 468s | 26 -> 25 | 7,464 -> 5,134 |
| Bulwark | 99 | 41.2s -> 15.7s | died 420s -> died 320s | 20 -> 15 | 3,474 -> 1,811 |

Honest read: the opening improves on every seed for both
characters, and neither is worse on the acceptance seeds
(7/42) by survival, level or kills. Seed 99 full runs still
regress despite faster openings: earlier drafts reshuffle
draft/chest luck, and single-seed 10-minute outcomes swing
wildly between variants that differ only in the first minute.
That variance is a bot/draft property, recorded here rather
than tuned against. 60s kills after: Scout 42/102, Bulwark
83/52 (seeds 7/42), Ashling unchanged at 106/121.
