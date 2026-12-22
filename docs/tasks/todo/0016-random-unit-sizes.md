# 0016. Random unit sizes

## Goal
Every unit gets a slightly random size, so crowds look less like copies of one another.

## Context
Visual fluff. Units are billboards with shadows (see `game/src/billboard.rs`).

## Scope
### Look
- [ ] Every unit is drawn at a random scale between 0.9 and 1.1: monsters, the player character, knights, archers and collectors
- [ ] Its shadow scales with it
- [ ] Sprites stay standing on the ground

## Out of scope
- Collision sizes, which stay the same, so the random size is only for the look.
- Coins and arrows, which aren't units.

## Acceptance criteria
- [ ] Tests: units get scales within the range, and not all the same.
- [ ] Tests: collision sizes don't change.
