# 0014. Upgrade buttons and knight upgrades

## Goal
Buttons that upgrade a unit type, starting with knight movement speed and damage. This task builds the upgrade system that 0015 reuses.

## Context
[Economy: Upgrades](../../gdd/economy.md#upgrades).

## Scope
### Upgrade system
- [x] An upgrade has a level, starting at 0, and a price that rises with each purchase, using the same kind of formula as unit prices
- [x] Upgrades apply to all units of the type, those already out and those bought later
- [x] Upgrade buttons sit next to the unit buttons, show the price and the level they buy, and can't be used without enough gold
- [x] Levels reset with a new run

### Knight upgrades
- [x] Movement speed: +10% per level
- [x] Damage: +1 per level

## Out of scope
- Archer and collector upgrades (0015).
- Upgrades for the player character and the castle.

## Acceptance criteria
- [x] Tests: buying an upgrade deducts gold, raises its level and price, and fails without enough gold.
- [x] Tests: upgraded knights, existing and new, move faster and deal more damage.
