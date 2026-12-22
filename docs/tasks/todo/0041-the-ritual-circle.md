# 0041. The ritual circle

## Goal
A run starts with chalk and candles instead of a castle. The first tiers look and play like their description, built from simple shapes.

## Context
[Progression: The open circle](../../gdd/progression.md#the-open-circle). Needs the tiers from task 0040.

## Scope
### Looks
- [ ] Ritual circle: a flat chalk circle with candles around it
- [ ] Fortified circle: standing stones and a palisade around the same circle
- [ ] Tower: a tall, narrow tower in the middle of the fortified circle
- [ ] The hit flash, the shake and the souls' glow work for every tier

### The open circle
- [ ] Friendly units walk straight across the circle, and ghosts and death knights don't steer around it
- [ ] Attackers still bounce off its edge
- [ ] Collected souls swirl to the middle of the circle at its height

### Visible damage
- [ ] Candles go out as the castle loses health, and light up again when it's repaired

## Out of scope
- Sprites and models. They go into `MISSING_ASSETS.md`.
- Damage that shows on the later tiers.

## Acceptance criteria
- [ ] Tests: friendly units cross the circle, and attackers bounce off it.
- [ ] Tests: the number of burning candles follows the castle's health.
