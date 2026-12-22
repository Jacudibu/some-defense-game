# 0022. A sound of its own for castle hits

## Goal
Monsters hitting the castle sound different from fights on the plain, so the player hears when the castle takes damage.

## Context
Task 0011 plays `hit.ogg` for every hit, including the castle's. Needs a new sound file, such as `game/assets/sounds/castle_hit.ogg`.

## Scope
### Sound
- [ ] Castle hits play their own sound, with the same random pitch as other sounds
- [ ] Every other hit keeps the current hit sound

## Out of scope
- Other new sounds.

## Acceptance criteria
- [ ] Tests: a castle hit plays the castle sound, a hit on a monster plays the hit sound.
