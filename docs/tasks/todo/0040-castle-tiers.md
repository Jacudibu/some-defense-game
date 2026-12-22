# 0040. Castle tiers

## Goal
The castle has tiers, and the player can buy the next one with souls. Each tier has its own size, look and rules, so later tasks can build on them.

## Context
[Progression: Castle tiers](../../gdd/progression.md#castle-tiers). Until now the castle was a single cylinder with a fixed radius that walls, gates and steering all rely on.

## Scope
### Tiers
- [ ] A tier definition holds a tier's name, radius, height, price, whether it blocks friendly units, and the units and upgrades it brings
- [ ] The first four tiers exist: ritual circle, fortified circle, tower and castle. Today's cylinder becomes the castle tier
- [ ] A new run starts at the first tier

### Moving up
- [ ] A shop button buys the next tier, and disappears at the last one
- [ ] The castle's collider, model, gates and wall positions follow the tier
- [ ] Units that end up inside the bigger castle are moved out
- [ ] Health carries over, and each tier adds maximum health

## Out of scope
- The look of the individual tiers (task 0041).
- Units and upgrades that are locked behind a tier (task 0042).
- Bosses unlocking tiers (task 0043). Until then, only the price matters.
- The big moment (task 0044) and zooming out (task 0045).
- The dark citadel.

## Acceptance criteria
- [ ] Tests: buying a tier changes the castle's collider, and units steer around the new size.
- [ ] Tests: no unit is left inside after moving up.
- [ ] Tests: a new run starts at the ritual circle.
