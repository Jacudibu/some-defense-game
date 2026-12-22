# Missing assets

Every asset the game is still missing, so nothing gets forgotten while code moves faster than art. The list grows whenever something new needs an asset. An item is ticked, or removed, once its file exists and the game uses it.

Assets live in `game/assets/`, stored with Git LFS.

- **Sprites:** PNG pixel art in `sprites/`, loaded with nearest filtering. White or grey sprites get tinted with their unit's color. Each sprite's visible width sets its shadow size.
- **Sounds:** mono OGG Vorbis in `sounds/`. Every sound plays at a slightly random pitch.

Each item names the file it should go in and what the game uses in the meantime.

## Sprites

- [ ] Player character: `sprites/player.png`, a purple quad for now
- [ ] Knight: `sprites/knight.png`, a blue quad for now
- [ ] Archer: `sprites/archer.png`, a teal quad for now
- [ ] Collector: `sprites/collector.png`, a pale blue quad for now
- [ ] Arrow: `sprites/arrow.png`, a thin pale quad for now. It's drawn pointing up, with its tip at the bottom edge.
- [ ] Soul: `sprites/soul.png`, the old coin sprite (`coin.png`) with a ghostly tint for now. It's drawn 30 pixels wide in a 64 pixel sprite.

## Sounds

- [ ] Collecting a soul: `sounds/soul.ogg`, the old coin sound (`coin.ogg`) for now
- [ ] Castle hit: `sounds/castle_hit.ogg`, the hit sound for now
- [ ] Collector unloading at the castle: `sounds/unload.ogg`, the same sound as collecting a soul for now
