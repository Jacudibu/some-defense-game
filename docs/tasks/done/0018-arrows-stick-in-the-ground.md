# 0018. Missed arrows stick in the ground

## Goal
Arrows that miss stay stuck in the ground for a while instead of vanishing, so the battlefield shows where the archers have been shooting.

## Context
Arrows currently disappear when they reach the ground (see `game/src/archers.rs` and [Combat](../../gdd/combat.md)).

## Scope
### Arrows
- [x] An arrow that reaches the ground stops there, tilted the way it was flying
- [x] Stuck arrows no longer collide with anything
- [x] They disappear after a few seconds, so they don't pile up forever
- [x] Arrows that hit a monster still disappear right away

## Out of scope
- Arrows sticking in monsters or the castle.

## Acceptance criteria
- [x] Tests: a missed arrow stays where it landed and stops moving.
- [x] Tests: stuck arrows don't hit monsters that walk over them.
- [x] Tests: stuck arrows disappear after a while.
