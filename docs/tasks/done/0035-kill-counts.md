# 0035. Kill counts

## Goal
Every defender counts its kills, starting at zero and growing without limit, so units build up a history.

## Context
[Combat: Kill counts](../../gdd/combat.md#kill-counts). `MonsterKilled` currently doesn't say who made the kill.

## Scope
### Counting
- [x] `MonsterKilled` names the killer
- [x] The dark lord, death knights and skeleton archers count their kills
- [x] A projectile remembers who fired it, and its kills count for them
- [x] Thorns kills count for the castle
- [x] Two defenders hitting the same monster in one frame score one kill between them

### Unit panel
- [x] The panel shows a defender's kills; ghosts, which don't fight, show none

## Out of scope
- Bonuses for kills.
- Squads sharing kills with their commander.

## Acceptance criteria
- [x] Tests: melee, projectile and thorns kills are credited to the right unit.
- [x] Tests: one death adds exactly one kill.
- [x] Tests: counts start at zero in a new run.
