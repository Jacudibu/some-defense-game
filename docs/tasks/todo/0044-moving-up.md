# 0044. Moving up is a big moment

## Goal
Buying a tier feels like an event, and is useful enough to save for an emergency.

## Context
[Progression: Moving up](../../gdd/progression.md#moving-up). Needs tasks 0040 and 0041.

## Scope
- [ ] The game holds its breath for about a second: the candles go out, and nothing moves
- [ ] All loose souls on the field swirl to the castle, including ones that were still bouncing
- [ ] A shockwave throws every attacker outward and stuns them for a moment
- [ ] The new building rises out of the ground
- [ ] The next wave announces itself with a title about the new tier, unless it brings a new kind of monster
- [ ] A missing sound for it is listed in `MISSING_ASSETS.md`

## Out of scope
- Damage from the shockwave.
- The camera (task 0045).

## Acceptance criteria
- [ ] Tests: attackers end up farther away than before.
- [ ] Tests: every loose soul arrives and counts once.
- [ ] Tests: the wave after moving up uses the tier's title.
