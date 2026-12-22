# 0042. Units and upgrades unlocked by tiers

## Goal
Tiers bring new things to buy, so moving up changes how a run plays. Skeleton archers need something to stand on.

## Context
[Progression: Castle tiers](../../gdd/progression.md#castle-tiers). Needs task 0040.

## Scope
- [ ] The tower brings skeleton archers and their upgrades
- [ ] The castle brings thorns
- [ ] Locked buttons are visible but disabled, and name the tier they need
- [ ] The number keys of locked units do nothing

## Out of scope
- Zombie squads, which belong to the fortified circle.
- New units.
- Changing prices. We'll balance the start without archers once we can play it.

## Acceptance criteria
- [ ] Tests: a locked unit can't be bought by button or by key, and can be bought once its tier is reached.
- [ ] Tests: a new run locks everything again.
