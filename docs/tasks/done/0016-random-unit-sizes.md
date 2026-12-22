# 0016. Random unit sizes

## Goal
Every unit gets a slightly random size, so crowds look less like copies of one another, and fights get a little randomness.

## Context
Visual fluff. Units are billboards with shadows (see `game/src/billboard.rs`).

## Scope
### Size
- [x] Every unit is drawn at a random scale between 0.9 and 1.1: monsters, the player character, knights, archers and collectors
- [x] Its shadow and its collider scale with it, so bigger units also collide sooner
- [x] Sprites stay standing on the ground

## Out of scope
- Coins and arrows, which aren't units.

## Acceptance criteria
- [x] Tests: units get scales within the range, and not all the same.
- [x] Tests: the look and the collider scale together; coins and arrows keep their size.
