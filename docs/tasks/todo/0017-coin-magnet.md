# 0017. Coin magnet and a larger pickup range

## Goal
The player character picks up coins from a little farther away, and a magnet upgrade pulls nearby coins toward it.

## Context
[Economy: Upgrades](../../gdd/economy.md#upgrades) and [Collecting gold](../../gdd/economy.md#collecting-gold).

## Scope
### Pickup range
- [ ] The player character picks up coins from slightly farther away than its own size

### Magnet upgrade
- [ ] A "Player" column in the shop, with a magnet upgrade button
- [ ] Without the upgrade, there's no magnet
- [ ] Each level pulls coins toward the player character from farther away
- [ ] Pulled coins fly to the player character and count when they reach it, like any coin it picks up

## Out of scope
- Magnets for collectors.

## Acceptance criteria
- [ ] Tests: coins just outside the player character's size are picked up.
- [ ] Tests: with the magnet, coins in range move toward the player character; out of range, they stay.
- [ ] Tests: the magnet's range grows with its level.
