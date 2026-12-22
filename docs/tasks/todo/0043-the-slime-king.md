# 0043. The Slime King

## Goal
The first boss: a huge slime whose defeat unlocks the second tier.

## Context
[Progression: The Slime King](../../gdd/progression.md#the-slime-king) and [Combat: Planned kinds](../../gdd/combat.md#planned-kinds).

## Scope
### The boss
- [ ] A monster kind that's much bigger, tougher and slower than other slimes, and barely gets knocked back
- [ ] He arrives once, together with wave 10, and is always called the Slime King
- [ ] He has his own wave title and biography, and leaves plenty of souls
- [ ] He never joins the random mix of a wave

### Unlocking
- [ ] The fortified circle can only be bought after he's been defeated, and its button says so
- [ ] Tiers whose boss doesn't exist yet only cost souls

## Out of scope
- Taming or devouring him, which comes with the pacts.
- Skills of his own.
- Waves that wait for him to be defeated.

## Acceptance criteria
- [ ] Tests: he appears exactly once per run, in his wave.
- [ ] Tests: the second tier can't be bought before he dies, and can after.
- [ ] Tests: the newspaper can name him for the final blow.
