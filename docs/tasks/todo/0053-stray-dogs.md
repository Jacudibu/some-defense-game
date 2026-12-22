# 0053. Stray dogs

## Goal
The first fast attackers, which give the dark lord a reason to run.

## Context
[Progression: The dark lord](../../gdd/progression.md#the-dark-lord) and [Combat: Planned kinds](../../gdd/combat.md#planned-kinds). Needs task 0052.

## Scope
- [ ] A kind that's fast and fragile. First guess: 2 HP, 1 soul, speed 4. That's faster than a ghoul (3.5) and slower than the dark lord (6)
- [ ] Like everyone else, they have their final speed as soon as they're visible
- [ ] They arrive from the fourth wave after the fence is built
- [ ] Groups: a few dogs among villagers, and now and then a whole pack
- [ ] Their own names, ages and biographies, such as "Good boy. Wrong side."
- [ ] Their own look, wave titles, and an entry in `MISSING_ASSETS.md`

## Out of scope
- Chasing bones, which is task 0054.

## Acceptance criteria
- [ ] Tests: they arrive when they should, and always at the same speed.
- [ ] Tests: thrown bones can hit a running dog. Archers aim ahead, or else we notice here.
- [ ] A simulated pack attack does noticeable damage to an undefended fortified circle, but doesn't end a run on its own.
