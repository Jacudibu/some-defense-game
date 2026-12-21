# 0002. Billboard units with shadows

## Goal
A shared way to show any unit as a colored billboard quad with a circular ground shadow, so every later task can spawn visible units.

## Context
[Vision: Look](../../gdd/vision.md#look).

## Scope
### Rendering
- [x] Billboard quads that always face the camera
- [x] A color per unit type, in a form that can later be swapped for a sprite texture
- [x] Circular shadow on the ground beneath each unit

### Movement
- [x] Units have a position and velocity on the ground plane, kept separate from rendering

## Out of scope
- Any unit behavior, and real sprite assets.

## Acceptance criteria
- [x] A debug spawn of a few units of different colors shows them facing the camera with shadows (`cargo run --example billboards`).
- [x] Tests: movement updates positions on the ground plane.
