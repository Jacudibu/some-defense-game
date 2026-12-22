# 0031. Health bars above hurt monsters

## Goal
Players can see how close a monster is to dying.

## Context
[Combat: Feedback](../../gdd/combat.md). Since task 0030, monsters have different HP, so it's harder to tell how many more hits one takes.

## Scope
### Health bars
- [x] Monsters know their maximum HP
- [x] A monster below its maximum HP shows a bar above its sprite: a dark background with a red fill for the HP left
- [x] The fill shrinks toward the left as the monster loses HP
- [x] Monsters at full HP show no bar, and a monster that heals back to full loses its bar
- [x] Bars face the camera and go away with their monster

## Out of scope
- Health bars for the castle or player units.
- Animating the fill.

## Acceptance criteria
- [x] Tests: no bar at full HP, a bar whose fill matches the HP left once hurt, the fill staying left-aligned, and the bar going away on healing or with its monster.
