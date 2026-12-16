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
