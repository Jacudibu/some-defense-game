# 0007. Knights

## Goal
Knights roam the plain outside the castle and run into monsters on their own.

## Context
[Vision: Units](../../gdd/vision.md#units-first-sketch), [Combat](../../gdd/combat.md).

## Scope
### Knights
- [x] Spawn at a castle gate
- [x] Roam outside the castle and head for nearby monsters
- [x] Fight through the collision rules from task 0003

## Out of scope
- Buying knights (task 0009) and knight upgrades.

## Acceptance criteria
- [x] Tests: a knight moves toward a nearby monster.
- [x] A spawned knight visibly fights monsters on the plain (`cargo run --example skirmish`).
