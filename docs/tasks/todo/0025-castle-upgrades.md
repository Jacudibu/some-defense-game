# 0025. Castle upgrades: HP and thorns

## Goal
The castle itself can be upgraded: more HP, and thorns that hurt monsters hitting it.

## Context
[Economy: Upgrades](../../gdd/economy.md#upgrades) lists both as planned for later. Thorns start at 1 damage. Upgrades use the shop's upgrade system from task 0014.

## Scope
### Upgrades
- [ ] A "Castle" column in the shop with HP and thorns upgrades
- [ ] HP: each level raises the castle's maximum HP and heals it by the same amount
- [ ] Thorns: monsters that hit the castle take damage, 1 at the first level and more with each level after
- [ ] Monsters killed by thorns drop coins like any other

## Out of scope
- Repairing the castle without an upgrade.

## Acceptance criteria
- [ ] Tests: the HP upgrade raises maximum and current HP.
- [ ] Tests: without thorns, castle hits don't hurt monsters; with them, they do, and can kill.
