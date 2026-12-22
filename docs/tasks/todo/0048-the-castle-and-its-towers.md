# 0048. The castle and its towers

## Goal
The castle looks like one, and keeps growing after the last tier: up to four corner towers, bought one at a time.

## Context
[Progression: Castle tiers](../../gdd/progression.md#castle-tiers). Needs tasks 0046 and 0047. The castle stays round for collisions (see [ADR 0002](../../adr/0002-cylinder-collisions.md)).

## Scope
### The castle
- [ ] Higher walls with four gates, instead of a plain cylinder
- [ ] The crooked tower still stands in the middle

### Corner towers
- [ ] The shop sells a corner tower once the castle stands, up to four, each more expensive than the last
- [ ] Each one adds 3 archer spots and rises out of the ground between two gates
- [ ] Archers spread out over all towers
- [ ] The button disappears after the fourth

### Assets
- [ ] `MISSING_ASSETS.md` lists the new models

## Out of scope
- A shockwave for each corner tower. That stays special to moving up.
- Corner towers for earlier tiers.
- The dark citadel.

## Acceptance criteria
- [ ] Tests: up to four corner towers can be bought, and only with the castle.
- [ ] Tests: each one adds archer spots, and archers stand on every tower.
- [ ] Tests: a new run starts without corner towers.
