# 0013. Collectors

## Goal
A third unit type that gathers coins on its own, so collecting gold slowly becomes idle.

## Context
[Economy: Collecting gold](../../gdd/economy.md#collecting-gold). What collectors are in the theme is still open; they get a placeholder quad.

## Scope
### Behavior
- [ ] Collectors run to the nearest coin that no other collector is already heading for
- [ ] They pick up coins until their inventory is full (5 coins), then return to the castle
- [ ] They also return when no coins are left and they carry at least one
- [ ] The carried gold is added when they reach the castle, not when they pick coins up
- [ ] With nothing to do, they wait at the castle
- [ ] They walk around the castle like knights do
- [ ] They ignore monsters: no collisions, no knockback

### Shop
- [ ] A collector button next to the knight and archer buttons, with its own rising price
- [ ] New collectors appear at a gate

## Out of scope
- Collector sprites, and what they are in the theme.
- Upgrades (0015).

## Acceptance criteria
- [ ] Tests: a collector picks up coins, carries them back, and the gold counts only on arrival.
- [ ] Tests: a full collector returns without picking up more; two collectors don't chase the same coin.
- [ ] Tests: monsters pass through collectors.
