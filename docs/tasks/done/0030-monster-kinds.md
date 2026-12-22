# 0030. Monster kinds: red, green and blue slimes

## Goal
Monster definitions are separate from monster behavior, so the game can have several kinds of monsters with their own stats and looks. The first three are slimes.

## Context
[Combat: Monster kinds](../../gdd/combat.md#monster-kinds). Until now there was one monster, with its stats as constants next to its behavior.

## Scope
### Definitions
- [x] A monster definition holds a kind's name, sprite, color, HP, coins dropped, speed, knockback, size and first wave
- [x] Every monster carries its kind; its bundle, its walking speed and the archers' aim come from it
- [x] Green slime: 3 HP, drops 1 coin. Red slime: 5 HP, 2 coins. Blue slime: 7 HP, 3 coins. All share the white slime sprite, tinted
- [x] The sprite is renamed from `monster.png` to `slime.png`

### Waves and loot
- [x] Each spawned monster's kind is picked at random from the kinds unlocked in the current wave: red from wave 3, blue from wave 6
- [x] Kills, by units or castle thorns, report how many coins drop, and that many coins bounce out

### Unit panel
- [x] Monsters show their kind's name, their HP out of their kind's maximum, and the coins they drop

## Out of scope
- Kinds that behave differently.
- Waves built from a threat budget (see [Vision: Ideas](../../gdd/vision.md)).
- Separate sprites per kind.

## Acceptance criteria
- [x] Tests: the slimes' HP and coins, and which kinds each wave unlocks.
- [x] Tests: a killed monster reports its kind's coins, and a kill drops that many coins.
- [x] Tests: the panel shows a blue slime's kind, HP and coins.
