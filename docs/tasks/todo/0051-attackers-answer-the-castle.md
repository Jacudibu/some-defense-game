# 0051. Attackers answer the castle

## Goal
New groups of attackers show up because the castle has grown, not because of a fixed wave number. Waves are made of groups that belong together.

## Context
[Progression: Who attacks when](../../gdd/progression.md#who-attacks-when). So far, every kind has a fixed first wave. That works for slimes, but players build the fence at very different times.

## Scope
### When kinds arrive
- [ ] A kind arrives a number of waves after the castle reaches a tier. For the ritual circle, that's the same as counting from the start of the run, so nothing changes for slimes and the Slime King
- [ ] Bosses still arrive once per run, and the wave bar still shows them at least three waves ahead

### What a wave is made of
- [ ] Each wave picks one of the groups that can appear by then, such as "only slimes", and draws its attackers from that group
- [ ] Kinds have a weight within their group, so one can be common and another rare
- [ ] Random wave titles belong to a group, so slime titles never announce a wave without slimes

## Out of scope
- New kinds of attackers. This task prepares for them, and the game plays as before.
- Groups that arrive from one direction or in formation.

## Acceptance criteria
- [ ] Tests: slimes and the Slime King arrive in the same waves as before.
- [ ] Tests: a kind that needs a tier never arrives without it, and arrives the right number of waves after it, whenever that tier is reached.
- [ ] Tests: the wave bar shows a boss that depends on a tier at least three waves ahead.
- [ ] Tests: a new run starts over.
