# 0027. Archers reload at slightly random speeds

## Goal
Archers don't shoot in lockstep: each reload takes a slightly random time.

## Context
[Combat](../../gdd/combat.md). Archers bought together used to fire their volleys at exactly the same moments.

## Scope
### Archers
- [x] Each reload takes the archer's fire interval times a random factor between 0.9 and 1.1
- [x] Fire rate upgrades still speed up every reload

## Out of scope
- A fixed fire rate per archer.

## Acceptance criteria
- [x] Tests: reload times vary within the range, and archers still shoot at their average fire rate, with and without upgrades.
