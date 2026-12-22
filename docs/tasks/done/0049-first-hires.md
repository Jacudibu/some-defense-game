# 0049. A word about new hires

## Goal
Hiring the first unit of a kind shows a line about it, so every unit gets an introduction.

## Context
[Economy: Units](../../gdd/economy.md#units) has the line for ghouls: "Somehow, those guys started following you. But don't count on them to do the laundry or wash dishes for you."

## Scope
- [x] The first unit of each kind bought in a run shows its name and its line on screen
- [x] It goes away on its own, doesn't pause the game, and doesn't cover the wave announcement or the shop
- [x] Lines for ghouls, skeleton archers and ghosts, in the same dry tone
- [x] If several kinds are hired in quick succession, each line gets its turn

## Out of scope
- Lines for upgrades and tiers.
- Remembering between runs which lines were already shown.

## Acceptance criteria
- [x] Tests: the first ghoul shows its line and the second doesn't.
- [x] Tests: two first hires at once show one line after the other.
- [x] Tests: a new run shows the lines again.
