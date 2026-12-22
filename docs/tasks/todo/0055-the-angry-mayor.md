# 0055. The angry mayor

## Goal
The second boss: the mayor comes to complain in person, and has to be defeated before the keep can be built.

## Context
[Progression: Castle tiers](../../gdd/progression.md#castle-tiers). Needs tasks 0051 and 0052.

## Scope
### The boss
- [ ] Arrives once, eight waves after the fence is built, together with a wave of villagers
- [ ] First guess: 300 HP, 80 souls, speed 0.6, and barely gets knocked back
- [ ] Bigger than any villager, with a look of their own, a wave title, a name and a biography
- [ ] The longer break after a boss wave applies here too

### Unlocking
- [ ] The keep can only be bought after the mayor is defeated, and its button says so

## Out of scope
- Skills of their own, such as speeches.
- Bosses for later tiers.

## Acceptance criteria
- [ ] Tests: the mayor arrives exactly once, whenever the fence was built, and never without it.
- [ ] Tests: the wave bar shows a boss that depends on a tier at least three waves ahead.
- [ ] Tests: the keep can't be bought before, and can after.
- [ ] A simulated run with a sensible army defeats the mayor within a few waves.
