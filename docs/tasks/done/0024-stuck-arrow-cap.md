# 0024. A cap on stuck arrows

## Goal
Long runs stay smooth, however many arrows have missed.

## Context
Missed arrows stay stuck in the ground for 5 minutes (task 0018). Each one is a full entity with a billboard and a shadow, and with many archers and fire rate upgrades, thousands could pile up.

## Scope
### Arrows
- [x] At most a fixed number of arrows stay stuck at once
- [x] When an arrow sticks and the cap is reached, the oldest stuck arrow disappears

## Out of scope
- Making stuck arrows cheaper to draw.

## Acceptance criteria
- [x] Tests: the number of stuck arrows never exceeds the cap, and the oldest ones go first.
