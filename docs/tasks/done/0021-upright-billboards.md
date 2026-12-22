# 0021. Units in front of the castle stay visible

## Goal
Units close to the castle on the side facing the camera are always fully visible. Units behind it are still hidden by it.

## Context
Billboards used to be parallel to the screen, so they leaned back with the camera. The top of a unit pressed against the south wall reached into the castle and disappeared inside it.

## Scope
### Billboards
- [x] Billboards stand upright, facing the camera
- [x] They're stretched upward by as much as the camera foreshortens upright things, so they look exactly as before on screen
- [x] Leaning billboards, such as arrows, still point the same way on screen

## Out of scope
- Sprites wider than their unit's collider can still touch the wall at the castle's sides.

## Acceptance criteria
- [x] Tests: billboards stand upright, face the camera, and look as tall on screen as their size.
- [x] Tests: a unit pressed against the wall in front of the castle stays entirely outside it.
- [x] Tests: leaning billboards point the right way on screen.
