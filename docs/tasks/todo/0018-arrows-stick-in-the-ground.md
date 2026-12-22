# 0018. Missed arrows stick in the ground

## Goal
Arrows that miss stay stuck in the ground for a while instead of vanishing, so the battlefield shows where the archers have been shooting.

## Context
Arrows currently disappear when they reach the ground (see `game/src/archers.rs` and [Combat](../../gdd/combat.md)).

## Scope
### Arrows
- [ ] An arrow that reaches the ground stops there, tilted the way it was flying
- [ ] Stuck arrows no longer collide with anything
- [ ] They fade out or disappear after a few seconds, so they don't pile up forever
- [ ] Arrows that hit a monster still disappear right away

## Out of scope
- Arrows sticking in monsters or the castle.

## Acceptance criteria
- [ ] Tests: a missed arrow stays where it landed and stops moving.
- [ ] Tests: stuck arrows don't hit monsters that walk over them.
- [ ] Tests: stuck arrows disappear after a while.
