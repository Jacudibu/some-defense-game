# 0041. The ritual circle

## Goal
A run starts with chalk and candles instead of a castle. The first tiers look and play like their description, built from simple shapes.

## Context
[Progression: The open circle](../../gdd/progression.md#the-open-circle). Needs the tiers from task 0040.

## Scope
### Looks
- [x] Ritual circle: a flat chalk circle with candles around it
- [x] Fortified circle: standing stones and a palisade around the same circle
- [x] Tower: a tall, narrow tower in the middle of the fortified circle
- [x] The hit flash, the shake and the souls' glow work for every tier

### The open circle
- [x] Friendly units walk straight across the circle, and ghosts and death knights don't steer around it
- [x] Attackers still bounce off its edge
- [x] Collected souls swirl to the middle of the circle at its height

### Visible damage
- [x] Candles go out as the castle loses health, and light up again when it's repaired

## Out of scope
- Sprites and models. They go into `MISSING_ASSETS.md`.
- Damage that shows on the later tiers.

## Acceptance criteria
- [x] Tests: friendly units cross the circle, and attackers bounce off it.
- [x] Tests: the number of burning candles follows the castle's health.
