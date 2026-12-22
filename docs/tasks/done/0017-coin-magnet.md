# 0017. Player upgrades and a larger pickup range

## Goal
The player character picks up coins from a little farther away, and gets two upgrades: a magnet that pulls nearby coins toward it, and movement speed.

## Context
[Economy: Upgrades](../../gdd/economy.md#upgrades) and [Collecting gold](../../gdd/economy.md#collecting-souls).

## Scope
### Pickup range
- [x] The player character picks up coins from slightly farther away than its own size

### Upgrades
- [x] A "Player" column in the shop, with magnet and speed upgrade buttons
- [x] Speed: +10% per level
- [x] Without the upgrade, there's no magnet
- [x] Each level pulls coins toward the player character from farther away
- [x] Pulled coins fly to the player character and count when they reach it, like any coin it picks up

## Out of scope
- Magnets for collectors.

## Acceptance criteria
- [x] Tests: coins just outside the player character's size are picked up.
- [x] Tests: with the magnet, coins in range move toward the player character; out of range, they stay.
- [x] Tests: the magnet's range grows with its level.
- [x] Tests: speed upgrades make the player character faster.
