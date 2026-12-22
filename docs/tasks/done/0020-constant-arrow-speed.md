# 0020. Arrows fly at a constant speed

## Goal
Arrows fly at the same speed along the ground whatever the distance, with a little random variation, instead of taking the same time for every shot.

## Context
[Combat](../../gdd/combat.md). Until now, every arrow took 0.9 seconds, so far shots flew much faster than close ones.

## Scope
### Arrows
- [x] Arrows fly at a fixed speed along the ground; far shots take longer and arc higher
- [x] Each arrow's speed varies randomly between 0.9 and 1.1 times the base speed
- [x] Archers still lead moving monsters, taking the longer or shorter flight into account

## Out of scope
- Arrow speed upgrades.

## Acceptance criteria
- [x] Tests: arrows reach the same speed along the ground at any distance.
- [x] Tests: arrow speeds vary within the range.
- [x] Tests: arrows still hit standing and moving monsters.
