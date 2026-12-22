# 0050. Death knights

## Goal
A real elite unit for the late game: few, expensive and strong, in contrast to the ghouls.

## Context
[Vision](../../gdd/vision.md) and [Combat: Commanders and underlings](../../gdd/combat.md#commanders-and-underlings). They unlock with the castle, so this needs task 0048.

## Scope
- [ ] A new unit in the shop, unlocked by the castle, with its own number key and column
- [ ] Much more expensive than a ghoul, with more damage and knockback, and slower
- [ ] Damage and speed upgrades
- [ ] Its own color, size, stats in the unit panel, and first-hire line
- [ ] `MISSING_ASSETS.md` lists its sprite
- [ ] The shop bar still fits in the default window with one more column

## Out of scope
- Zombies and leading them, which come with zombie squads.
- A limit on how many there can be.

## Acceptance criteria
- [ ] Tests: they can't be bought before the castle stands, and can after.
- [ ] Tests: they hit harder and push farther than ghouls.
- [ ] Tests: upgrades apply to existing and new death knights.
