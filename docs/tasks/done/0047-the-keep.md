# 0047. The keep

## Goal
A smaller step between the tower and the castle, which is about surviving.

## Context
[Progression: Castle tiers](../../gdd/progression.md#castle-tiers). Each tier keeps what the last one built.

## Scope
### Tier
- [x] A new tier between the tower and the castle, with its own size, price, view, health and wave title
- [x] It brings thorns and a good amount of health, but no archer spots
- [x] Thorns no longer need the castle

### Looks
- [x] Low stone walls replace the bone fence
- [x] The tower stays in the middle, and archers stay on top of it
- [x] Only the new parts rise when moving up

## Out of scope
- Its own boss. It only costs souls.
- The castle's look (task 0048).

## Acceptance criteria
- [x] Tests: the keep comes after the tower and before the castle, and unlocks thorns.
- [x] Tests: archers stay on the tower.
