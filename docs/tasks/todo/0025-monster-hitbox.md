# 0025. Monster hitbox matches its sprite

## Goal
Monsters get hit where their sprite is, not only near its middle.

## Context
Since task 0012, the monster sprite is 1.2 units wide, but its collider radius is still 0.45 (0.9 across). Knights and arrows have to reach into the sprite before they hit. The wider sprite also touches the castle's curve at its sides (task 0021).

## Scope
### Monsters
- [ ] The monster's collider radius matches the visible width of its sprite
- [ ] Balance is checked in play, since bigger monsters get hit and hit the castle sooner

## Out of scope
- Hitboxes for other units, whose sprites are placeholders.

## Acceptance criteria
- [ ] Tests: the monster's collider is as wide as its sprite.
