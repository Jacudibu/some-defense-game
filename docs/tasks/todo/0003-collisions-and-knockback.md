# 0003. Collisions, knockback and hit flash

## Goal
The combat core: detect collisions between opposite sides, push both units apart, deal damage, and show it.

## Context
[Combat](../../gdd/combat.md), [ADR 0002](../../adr/0002-circle-overlap-collisions.md), [ADR 0005](../../adr/0005-collision-height.md).

## Scope
### Collision
- [ ] Upright cylinder colliders: a radius and a height per unit type
- [ ] Sides: player and monster. Only units on opposite sides collide
- [ ] Collision events that other systems can react to

### Effects
- [ ] Knockback on both units, with a strength per unit type
- [ ] Damage to monsters, and monster death when HP reaches zero
- [ ] Recovery delay for player melee units after dealing damage: no moving, attacking or colliding
- [ ] Hit flash on the unit that gets hit

## Out of scope
- Projectiles (task 0008) and the castle (task 0005).

## Acceptance criteria
- [ ] Tests: units on the same side never collide.
- [ ] Tests: colliders whose circles overlap but whose height ranges don't, don't collide.
- [ ] Tests: a collision knocks both units apart and damages the monster.
- [ ] Tests: a recovering unit doesn't collide.
