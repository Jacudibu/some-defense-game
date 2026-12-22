# Missing assets

Every asset the game is still missing, so nothing gets forgotten while code moves faster than art. The list grows whenever something new needs an asset. An item is ticked, or removed, once its file exists and the game uses it.

Assets live in `game/assets/`, stored with Git LFS.

- **Sprites:** PNG pixel art in `sprites/`, loaded with nearest filtering. White or grey sprites get tinted with their unit's color. Each sprite's visible width sets its shadow size.
- **Sounds:** mono OGG Vorbis in `sounds/`. Hits play at a slightly random pitch, and souls climb a scale.

Each item names the file it should go in and what the game uses in the meantime.

## Sprites

- [ ] Dark lord: `sprites/dark_lord.png`, a purple quad for now
- [ ] Death knight: `sprites/death_knight.png`, a tall, nearly black quad for now
- [ ] Villager: `sprites/villager.png`, an orange quad for now. Half as wide as tall.
- [ ] Stray dog: `sprites/stray_dog.png`, a flat brown quad for now. One and a half times as wide as tall.
- [ ] Angry mayor: `sprites/angry_mayor.png`, a very large red quad for now. About half as wide as tall.
- [ ] Ghoul: `sprites/ghoul.png`, a blue quad for now
- [ ] Skeleton archer: `sprites/skeleton_archer.png`, a teal quad for now
- [ ] Ghost: `sprites/ghost.png`, a see-through pale blue quad for now. The game makes it see-through, so the sprite itself can be solid.
- [ ] Thrown bone: `sprites/bone.png`, a thin pale quad for now. It's drawn upright and spins around its center.
- [ ] Soul: `sprites/soul.png`, the old coin sprite (`coin.png`) with a ghostly tint for now. It's drawn 30 pixels wide in a 64 pixel sprite.
- [ ] Slime King: `sprites/slime_king.png`, the normal slime sprite for now, just huge and golden. He could use a crown.

## Models

Buildings are made of simple shapes for now, in `game/src/castle_models.rs`. All of them are round and seen from the front and above.

- [ ] Ritual circle: chalk, candles and skulls
- [ ] Fortified circle: a bone palisade and standing stones around the ritual circle
- [ ] Keep: low stone walls with battlements in place of the palisade
- [ ] Castle: high walls with a gatehouse at each of the four gates, around the keep
- [ ] Corner tower: a round tower with battlements. The castle has up to four.

## Sounds

- [ ] A soul arriving at the castle: `sounds/soul.ogg`, the old coin sound (`coin.ogg`) for now. Souls arriving in quick succession play it at rising pitches, up to about two and a half times as fast.
- [ ] New wave: `sounds/wave.ogg`, silent for now. It plays when a wave is announced.
- [ ] Castle hit: `sounds/castle_hit.ogg`, the hit sound for now
- [ ] The castle moves up a tier: `sounds/tier_up.ogg`, silent for now. A second of silence comes first, then a shockwave, and the new building rises for about a second.
