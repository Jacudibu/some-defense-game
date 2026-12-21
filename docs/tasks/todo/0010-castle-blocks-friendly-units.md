# 0010. The castle blocks friendly units

## Goal
Friendly ground units can't walk through the castle. Right now the player character and knights pass straight through it, because same-side units never collide.

## Context
[Combat: Collisions](../../gdd/combat.md#collisions), [ADR 0002](../../adr/0002-cylinder-collisions.md). Monsters already bounce off the castle (task 0005). This is about friendly units, which shouldn't be knocked back or damaged, only stopped.

## Scope
### Castle
- [ ] Friendly ground units that would end up inside the castle cylinder are pushed back out to its wall
- [ ] Units slide along the wall instead of sticking to it, so walking into it at an angle still moves them around it

## Out of scope
- Archers, who stand on the walls and patrol along them (task 0008).
- Projectiles, which are fired from the walls.
- Collectors, who will need a way into the castle to deliver gold (milestone 2).

## Acceptance criteria
- [ ] Tests: the player character walking into the castle stops at its wall.
- [ ] Tests: a knight knocked back into the castle ends up outside it.
- [ ] Tests: a unit walking into the wall at an angle slides along it.
