# 0033. The undead army

## Goal
The defenders become the dark lord's army: death knights, skeleton archers who throw bones, and ghosts who collect souls.

## Context
[Vision: Units](../../gdd/vision.md#units-first-sketch) and [Combat: Collisions](../../gdd/combat.md#collisions). The info panel already calls the player character the dark lord.

## Scope
### Names
- [ ] Knights, archers and collectors are called death knights, skeleton archers and ghosts in the code, shop, upgrades, unit panel and README
- [ ] Arrows become thrown bones

### Looks
- [ ] Thrown bones spin in flight, and stay on the ground when they miss
- [ ] Ghosts are slightly see-through
- [ ] `MISSING_ASSETS.md` lists sprites for the new units and the bone instead of the old ones

## Out of scope
- Changes to stats, prices or flight paths.
- Zombies and squads.
- Stray dogs fetching the bones that missed.

## Acceptance criteria
- [ ] Tests: the existing unit and projectile tests pass under the new names.
- [ ] Tests: a bone spins while flying and stops once it lands.
