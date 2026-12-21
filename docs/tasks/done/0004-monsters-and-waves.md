# 0004. Monsters and waves

## Goal
Monsters spawn around the edge of the plain in waves that get harder, and walk toward the castle.

## Context
[Vision: Core loop](../../gdd/vision.md#core-loop).

## Scope
### Monsters
- [x] One monster type with HP, speed, radius and knockback stats
- [x] Monsters walk toward the castle

### Waves
- [x] Waves spawn monsters at random points around the edge
- [x] Each wave is harder than the last (more monsters to start with)
- [x] Wave number visible on screen

## Out of scope
- Additional monster types.

## Acceptance criteria
- [x] Tests: a wave spawns the expected number of monsters, outside the playing area.
- [x] Tests: monsters move toward the castle.
