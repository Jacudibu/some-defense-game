# 0004. Monsters and waves

## Goal
Monsters spawn around the edge of the plain in waves that get harder, and walk toward the castle.

## Context
[Vision: Core loop](../../gdd/vision.md#core-loop).

## Scope
### Monsters
- [ ] One monster type with HP, speed, radius and knockback stats
- [ ] Monsters walk toward the castle

### Waves
- [ ] Waves spawn monsters at random points around the edge
- [ ] Each wave is harder than the last (more monsters to start with)
- [ ] Wave number visible on screen

## Out of scope
- Additional monster types.

## Acceptance criteria
- [ ] Tests: a wave spawns the expected number of monsters, outside the playing area.
- [ ] Tests: monsters move toward the castle.
