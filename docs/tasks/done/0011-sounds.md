# 0011. Sound effects

## Goal
Hits and coin pickups play a sound, so fights and collecting gold feel more alive.

## Context
A side quest between milestones. The sound files are `game/assets/sounds/hit.ogg` and `game/assets/sounds/coin.ogg`, in OGG Vorbis, which Bevy plays without extra features.

## Scope
### Sounds
- [x] Every hit plays the hit sound: knights, the player character, arrows, and monsters hitting the castle
- [x] Every coin the player character picks up plays the coin sound
- [x] Each sound plays at a slightly random pitch

## Out of scope
- A separate sound for the castle being hit. It uses the hit sound for now.
- Limiting how many sounds play at once in big fights.

## Acceptance criteria
- [x] Tests: hits and coin pickups are reported, and each plays the right sound.
- [x] Tests: sounds play at different pitches within the allowed range.
