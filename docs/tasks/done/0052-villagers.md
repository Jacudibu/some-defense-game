# 0052. Villagers

## Goal
The first humans: a neighborhood that has noticed the fence, and brought pitchforks.

## Context
[Combat: Planned kinds](../../gdd/combat.md#planned-kinds) and [Progression: Who attacks when](../../gdd/progression.md#who-attacks-when). Needs task 0051.

## Scope
### The kind
- [x] Villagers arrive from the second wave after the fence is built. The first one still announces the fence
- [x] First guess: 10 HP, 3 souls, speed 1.1. That's sturdier than a blue slime, and they hold their ground better when hit
- [x] They use the human names and biographies that already exist, plus enough new ones that they don't repeat all the time
- [x] Until there's a sprite, they're upright colored shapes that can't be mistaken for defenders. Attackers no longer need a square sprite

### Waves
- [x] Groups: only villagers, and villagers who run into slimes on the way
- [x] "They Can See It From the Village Now" announces their first wave, since that's exactly what happened. The keep gets "They're Investing in Walls" back
- [x] Titles for villager waves, such as "The Farmers' Union"
- [x] `MISSING_ASSETS.md` lists their sprite

## Out of scope
- Behavior of their own. Like slimes, they walk straight to the castle.
- Militia, adventurers and priests.

## Acceptance criteria
- [x] Tests: no villagers before the fence, and villagers after it.
- [x] Tests: they're named after humans, never after slimes.
- [x] A screenshot shows that villagers, ghouls and the dark lord are easy to tell apart.
