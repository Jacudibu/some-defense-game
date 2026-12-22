# 0025. Castle upgrades and repairs

## Goal
The castle itself can be upgraded, with more HP and thorns that hurt monsters hitting it, and repaired.

## Context
[Economy: Upgrades](../../gdd/economy.md#upgrades) listed HP and thorns as planned for later. Thorns start at 1 damage. Upgrades use the shop's upgrade system from task 0014.

## Scope
### Upgrades
- [x] A "Castle" column in the shop with HP and thorns upgrades
- [x] HP: each level raises the castle's maximum HP by 5 and heals it by the same amount
- [x] Thorns: monsters that hit the castle take damage, 1 per level
- [x] Monsters killed by thorns drop coins like any other

### Repair
- [x] A repair button below the castle upgrades heals the castle by 5 HP, up to its maximum
- [x] Each repair costs more than the last, like other purchases, and prices reset with a new run
- [x] The button can't be used while the castle is at full health

## Out of scope
- Repairing the castle over time on its own.

## Acceptance criteria
- [x] Tests: the HP upgrade raises maximum and current HP, and a new run starts with the starting HP.
- [x] Tests: without thorns, castle hits don't hurt monsters; with them, they do, and can kill.
- [x] Tests: a repair heals up to the maximum, and can't be bought at full health.
