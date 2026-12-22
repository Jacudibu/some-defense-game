# 0053. Stray dogs

## Goal
The first fast attackers, which give the dark lord a reason to run.

## Context
[Progression: The dark lord](../../gdd/progression.md#the-dark-lord) and [Combat: Planned kinds](../../gdd/combat.md#planned-kinds). Needs task 0052.

## Scope
- [x] A kind that's fast and fragile. First guess: 2 HP, 1 soul, speed 4. That's faster than a ghoul (3.5) and slower than the dark lord (6)
- [x] Like everyone else, they have their final speed as soon as they're visible
- [x] They arrive from the fourth wave after the fence is built
- [x] Groups: a few dogs among villagers, and now and then a whole pack
- [x] Their own names, ages and biographies, such as "Good boy. Wrong side."
- [x] Their own look, wave titles, and an entry in `MISSING_ASSETS.md`

## Out of scope
- Chasing bones, which is task 0054.

## Acceptance criteria
- [x] Tests: they arrive when they should, and always at the same speed.
- [x] Tests: thrown bones can hit a running dog. Archers aim ahead, or else we notice here.
- [x] A simulated pack attack does noticeable damage to an undefended fortified circle, and a small army of 8 ghouls and 3 archers stops it.
