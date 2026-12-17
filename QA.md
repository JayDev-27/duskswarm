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
