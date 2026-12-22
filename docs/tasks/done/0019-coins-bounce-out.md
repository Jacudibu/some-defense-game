# 0019. Coins bounce out of monsters

## Goal
Coins pop out of a dying monster and bounce a few times before they settle, so kills feel more rewarding.

## Context
[Economy: Collecting gold](../../gdd/economy.md#collecting-souls). Until now, coins appeared lying still where the monster died.

## Scope
### Bounce
- [x] A coin jumps out of the monster, slightly in the direction the killing blow would have knocked the monster, with a little random spread
- [x] It bounces a few times, each lower and shorter, and then lies still
- [x] Its shadow stays on the ground

### Pickup
- [x] Bouncing coins can't be picked up: not by the player character, not by collectors, and the magnet doesn't pull them
- [x] Collectors don't head for bouncing coins

## Out of scope
- Several coins per monster.

## Acceptance criteria
- [x] Tests: a coin moves away from where the monster died, roughly in the knockback direction, and settles on the ground.
- [x] Tests: a bouncing coin can't be picked up; once it settles, it can.
