# 0006. Player character and gold

## Goal
The player steers a character with WASD that fights like a knight and picks up the gold that monsters drop.

## Context
[Economy: Player character](../../gdd/economy.md#player-character), [Economy: Collecting gold](../../gdd/economy.md#collecting-gold).

## Scope
### Player character
- [ ] WASD movement on the ground plane
- [ ] Fights like a melee player unit: collides with monsters, knockback, recovery delay

### Gold
- [ ] Monsters drop coins where they die. Coins never disappear
- [ ] The player character picks up coins on contact, and they count immediately
- [ ] Gold counter visible on screen

## Out of scope
- Collectors (milestone 2) and player skills.

## Acceptance criteria
- [ ] Tests: a dead monster leaves a coin.
- [ ] Tests: touching a coin removes it and increases gold.
