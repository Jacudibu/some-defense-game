# 0022. Missing assets

## Goal
One place that lists every asset the game is still missing, so nothing gets forgotten while code moves faster than art. This list grows whenever something new needs an asset, and an item is ticked once its file exists and the game uses it.

Unlike other tasks, this one stays in `todo/` as long as anything is missing.

## Context
Assets live in `game/assets/`, stored with Git LFS.

- **Sprites:** PNG pixel art in `sprites/`, loaded with nearest filtering. White or grey sprites get tinted with their unit's color (see task 0012). Each sprite's visible width sets its shadow size.
- **Sounds:** mono OGG Vorbis in `sounds/`. Every sound plays at a slightly random pitch (see task 0011).

Each item names the file it should go in and what the game uses in the meantime.

## Scope
### Sprites
- [ ] Player character: `sprites/player.png`, a purple quad for now
- [ ] Knight: `sprites/knight.png`, a blue quad for now
- [ ] Archer: `sprites/archer.png`, a teal quad for now
- [ ] Collector: `sprites/collector.png`, a pale blue quad for now
- [ ] Arrow: `sprites/arrow.png`, a thin pale quad for now. It's drawn pointing up, with its tip at the bottom edge.

### Sounds
- [ ] Castle hit: `sounds/castle_hit.ogg`, the hit sound for now
- [ ] Collector unloading at the castle: `sounds/unload.ogg`, the coin sound for now

## Out of scope
- The castle, which stays a plain cylinder.

## Acceptance criteria
- [ ] Each asset is used by the game once its file exists, and its item is ticked.
