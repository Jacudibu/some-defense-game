# 0050. Death knights

## Goal
A real elite unit for the late game: few, expensive and strong, in contrast to the ghouls.

## Context
[Vision](../../gdd/vision.md) and [Combat: Commanders and underlings](../../gdd/combat.md#commanders-and-underlings). They unlock with the castle, so this needs task 0048.

## Scope
- [x] A new unit in the shop, unlocked by the castle, with its own number key and column
- [x] Much more expensive than a ghoul, with more damage and knockback, and slower
- [x] Damage and speed upgrades
- [x] Its own color, size, stats in the unit panel, and first-hire line
- [x] `MISSING_ASSETS.md` lists its sprite
- [x] The shop bar still fits in the default window with one more column

## Out of scope
- Zombies and leading them, which come with zombie squads.
- A limit on how many there can be.

## Acceptance criteria
- [x] Tests: they can't be bought before the castle stands, and can after.
- [x] Tests: they hit harder and push farther than ghouls.
- [x] Tests: upgrades apply to existing and new death knights.
