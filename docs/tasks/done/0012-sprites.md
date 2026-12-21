# 0012. Monster and coin sprites

## Goal
Monsters and coins show pixel-art sprites instead of colored quads.

## Context
A side quest between milestones. The sprites are `game/assets/sprites/monster.png` (16×16) and `game/assets/sprites/coin.png` (64×64), single frames with transparency. Billboards were built so that only their material needs a texture.

## Scope
### Sprites
- [x] Units can have a sprite, tinted with their color; units without one keep their colored quad
- [x] Monsters are tinted green and coins gold
- [x] Sprites load with nearest filtering, so pixel art stays crisp
- [x] Transparent pixels aren't drawn
- [x] Hit flashes keep the sprite's shape
- [x] If a sprite can't be loaded, its units show their color instead
- [x] Monsters and coins use their sprites

## Out of scope
- Sprites for the player character, knights and archers.
- Animation.
- Sizing units by the visible part of their sprite. The monster has some empty room above it.

## Acceptance criteria
- [x] Tests: sprites load with nearest filtering, are tinted with the unit's color, flash in their own shape, and fall back to the unit's color when the file is missing.
