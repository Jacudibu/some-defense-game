# 0028. Unit names, ages and an info panel

## Goal
Units get some character: every unit has a name and an age, and hovering the mouse over one shows who it is and its stats.

## Context
[Vision: Theme](../../gdd/vision.md#theme) leans toward an evil castle besieged by "good guys", so defenders get grim names and attackers get villager names, and defenders can be very old.

## Scope
### Identity
- [x] Every unit gets a random name and age when it appears: monsters, the player character, knights, archers and collectors
- [x] Defenders and attackers draw from different name lists and age ranges
- [x] Coins and arrows have no names
- [x] Units are marked as such, so archers, which have no collider, count too. That also gives them the random size from task 0016, which they had been missing

### Info panel
- [x] Hovering the mouse over a unit's sprite shows a panel in the top right, below the gold counter; the frontmost unit wins
- [x] It shows the name, the kind of unit, the age, HP, damage and speed, including upgrades
- [x] Units that can't be killed say so instead of showing HP; monsters show their damage to the castle
- [x] Archers also show their fire rate and range, collectors what they carry
- [x] The panel hides when the mouse isn't over a unit, or the unit is gone

## Out of scope
- Clicking units, or following one.
- Knockback, recovery time and magnet range in the panel.

## Acceptance criteria
- [x] Tests: units, archers included, get names and ages from their side's lists; coins and arrows don't.
- [x] Tests: the frontmost billboard under the mouse is found.
- [x] Tests: the panel shows a unit's details, and hides without one.
