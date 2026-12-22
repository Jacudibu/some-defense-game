# 0032. Souls instead of gold

## Goal
Souls replace gold as the main currency. Attackers leave souls when they die, and everything is paid for with them. Only the name and look change, not the numbers.

## Context
[Economy: Collecting souls](../../gdd/economy.md#collecting-souls) and [Vision: Theme](../../gdd/vision.md#theme).

## Scope
### Code
- [ ] Gold and coins are called souls throughout the code, including monster definitions and the magnet

### Texts
- [ ] The counter, shop, upgrades and unit panel say souls
- [ ] The README describes souls

### Looks and sounds
- [ ] Souls get a ghostly tint on a placeholder sprite
- [ ] A soul sprite and a pickup sound are listed in `MISSING_ASSETS.md`

## Out of scope
- Changing prices or drop amounts.

## Acceptance criteria
- [ ] Tests: the existing currency, pickup, magnet and shop tests pass under the new names.
- [ ] No text in the game mentions gold or coins.
