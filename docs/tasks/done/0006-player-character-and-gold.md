# 0006. Player character and gold

## Goal
The player steers a character with WASD that fights like a knight and picks up the gold that monsters drop.

## Context
[Economy: Player character](../../gdd/economy.md#player-character), [Economy: Collecting gold](../../gdd/economy.md#collecting-souls).

## Scope
### Player character
- [x] WASD movement on the ground plane
- [x] Fights like a melee player unit: collides with monsters, knockback, recovery delay

### Gold
- [x] Monsters drop coins where they die. Coins never disappear
- [x] The player character picks up coins on contact, and they count immediately
- [x] Gold counter visible on screen

## Out of scope
- Collectors (milestone 2) and player skills.

## Acceptance criteria
- [x] Tests: a dead monster leaves a coin.
- [x] Tests: touching a coin removes it and increases gold.
