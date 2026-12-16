# Changelog

## 0.3.0 - 2026-12-16
- Boss wave every 5 minutes: 10-second warning banner, Dusk Warden boss
  with health bar, locked-line charge lunge every 7 seconds, health
  scaling per wave.
- Reward chests: elites drop a 1-reward chest, bosses drop a 3-reward
  chest; rewards roll deterministically from the level-up pool.
- Audit bot flees bosses/elites, seeks chests, and reports boss kills
  and chests opened. Boss tuned by measurement: slow bosses were kited
  forever and never died; the shipped boss is fast and charges, and the
  bot kills it on all four audited seeds.
- 17 sim tests (boss schedule, chest rewards, boss recycling, charge).

## 0.2.0 - 2026-12-16
- Balance and visual audit: quadratic XP, weapon cap, separation
  steering, pierce hit-once, queued level-up choices, damage numbers,
  particles, screen shake. See QA.md.

## 0.1.0 - 2026-12-16
- First release: deterministic sim core, macroquad client, headless
  bench and GIF renderer, 3 weapons, 4 enemy kinds plus elites.
