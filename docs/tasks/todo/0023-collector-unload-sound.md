# 0023. A sound when collectors unload

## Goal
Collectors make a sound when they hand over their coins at the castle, so their gold arriving is noticeable.

## Context
[Economy: Collecting gold](../../gdd/economy.md#collecting-gold). Collectors' gold counts only when they reach the castle, and that currently happens silently. The coin sound (task 0011) or a new file could be used.

## Scope
### Sound
- [ ] A collector that unloads plays a sound, once per trip, however many coins it carries

## Out of scope
- Sounds for collectors picking up coins.

## Acceptance criteria
- [ ] Tests: unloading plays the sound once; walking back empty-handed doesn't.
