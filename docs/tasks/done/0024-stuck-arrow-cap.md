# 0024. A cap on stuck arrows

## Goal
Long runs stay smooth, however many arrows have missed.

## Context
Missed arrows stay stuck in the ground for 5 minutes (task 0018). Each one is a full entity with a billboard and a shadow, and with many archers and fire rate upgrades, thousands could pile up.

## Scope
### Arrows
- [x] At most 1000 arrows stay stuck at once
- [x] When an arrow sticks and the cap is reached, the oldest stuck arrow disappears, found through a queue of stuck arrows in landing order
- [x] Stuck arrows no longer disappear after 5 minutes: the cap alone limits them

## Out of scope
- Making stuck arrows cheaper to draw.

## Acceptance criteria
- [x] Tests: the number of stuck arrows never exceeds the cap, and the oldest ones go first.
- [x] Tests: stuck arrows stay without a time limit, and a new run starts with an empty queue.
