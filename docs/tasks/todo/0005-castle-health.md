# 0005. Castle health and game over

## Goal
Monsters damage the castle, and the run ends when it falls.

## Context
[Combat: Collisions](../../gdd/combat.md#collisions), [Vision: Core loop](../../gdd/vision.md#core-loop).

## Scope
### Castle
- [ ] Castle HP and an HP bar
- [ ] A monster colliding with the castle reduces its HP and is knocked back a fair distance. The castle doesn't move
- [ ] The castle flashes and shakes a little when hit

### Game over
- [ ] The run ends at zero HP, with a game over screen and a way to restart

## Out of scope
- Castle upgrades and thorns (milestone 2).

## Acceptance criteria
- [ ] Tests: a monster hitting the castle reduces its HP and is pushed away, and the castle stays in place.
- [ ] Tests: zero HP triggers game over.
