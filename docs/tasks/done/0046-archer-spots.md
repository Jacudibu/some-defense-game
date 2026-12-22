# 0046. Room for archers

## Goal
The castle only has room for so many skeleton archers, so they stay a few specialists and ghouls become the swarm.

## Context
[Economy: Units](../../gdd/economy.md#units) and [Progression: Castle tiers](../../gdd/progression.md#castle-tiers). Archers can't be hit and don't get in each other's way, so without a limit they're always the best buy.

## Scope
- [x] Each tier says how many archers it has room for: 0, 3 for the fortified circle, 5 for the tower and 5 for the castle
- [x] Once all spots are taken, the archer button is disabled and says so, and the number key does nothing
- [x] The button shows how many spots are taken, such as "3/5"
- [x] The buttons still fit side by side in the default window

## Out of scope
- Corner towers, which add spots (task 0048).
- A limit for other units.
- New prices for the archers' upgrades. With so few archers they matter more, so we'll check them in play.

## Acceptance criteria
- [x] Tests: archers can be bought until all spots are taken, by button and by key, and not after.
- [x] Tests: moving up to a tier with more spots makes room again.
- [x] Tests: a new run starts with all spots free.
