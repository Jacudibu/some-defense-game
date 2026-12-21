# 0003. Collisions, knockback and hit flash

## Goal
The combat core: detect collisions between opposite sides, push both units apart, deal damage, and show it.

## Context
[Combat](../../gdd/combat.md), [ADR 0002](../../adr/0002-cylinder-collisions.md).

## Scope
### Collision
- [x] Upright cylinder colliders: a radius and a height per unit type
- [x] Sides: player and monster. Only units on opposite sides collide
- [x] Collision events that other systems can react to

### Effects
- [x] Knockback on both units, with a strength per unit type
- [x] Damage to monsters, and monster death when HP reaches zero
- [x] Recovery delay for player melee units after dealing damage: no moving, attacking or colliding
- [x] Hit flash on the unit that gets hit

## Out of scope
- Projectiles (task 0008) and the castle (task 0005).

## Acceptance criteria
- [x] Tests: units on the same side never collide.
- [x] Tests: colliders whose circles overlap but whose height ranges don't, don't collide.
- [x] Tests: a collision knocks both units apart and damages the monster.
- [x] Tests: a recovering unit doesn't collide.
