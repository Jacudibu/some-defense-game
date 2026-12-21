# 0008. Archers and projectiles

## Goal
Archers patrol the castle walls and shoot at approaching monsters.

## Context
[Vision: Units](../../gdd/vision.md#units-first-sketch), [Combat](../../gdd/combat.md), [ADR 0005](../../adr/0005-collision-height.md).

## Scope
### Archers
- [ ] Spawn on the castle wall and patrol along it
- [ ] Fire at monsters in range at their own fire rate

### Projectiles
- [ ] Arrows fly in an arc toward their target, aiming where the target will be when they land
- [ ] Arrows that reach the ground without hitting anything disappear
- [ ] Hitting a monster deals damage, knocks it back and removes the projectile
- [ ] Projectiles pass through player units

## Out of scope
- Buying archers (task 0009) and archer upgrades.

## Acceptance criteria
- [ ] Tests: an archer only fires when a monster is in range and its fire-rate timer allows it.
- [ ] Tests: a projectile damages and knocks back a monster, and ignores player units.
- [ ] Tests: an arrow high above a monster passes over it.
