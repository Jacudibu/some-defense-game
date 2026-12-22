# 0045. Zooming out

## Goal
The view grows with the castle, so there's room for bigger swarms.

## Context
[Progression: Castle tiers](../../gdd/progression.md#castle-tiers). Attackers already appear just beyond the edge of the view, but never more than 35 units away, and the ground is 80 units wide.

## Scope
- [x] Each tier says how much of the plain the camera shows
- [x] The camera moves smoothly to the new view when moving up
- [x] The ground and the largest spawn distance are big enough for every tier's view
- [x] Attackers that take longer to arrive don't make waves pile up too much
- [x] The unit panel still finds small units under the mouse

## Out of scope
- Zooming by hand.
- Making the dark lord grow along, which stays an open question.
- Faster collision checks, which come with zombie squads.

## Acceptance criteria
- [x] Tests: the view reaches the new tier's size and stays there.
- [x] Tests: attackers appear outside the view in every tier.
- [x] Tests: a new run starts zoomed in again.
