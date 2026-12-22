# 0023. A sound when collectors unload

## Goal
Collectors make a sound when they hand over their coins at the castle, so their gold arriving is noticeable.

## Context
[Economy: Collecting gold](../../gdd/economy.md#collecting-souls). Collectors' gold counts only when they reach the castle, and that currently happens silently. For now, unloading plays the coin pickup sound from task 0011.

## Scope
### Sound
- [x] A collector that unloads plays the coin pickup sound, once per trip, however many coins it carries

## Out of scope
- Sounds for collectors picking up coins.
- A sound of its own for unloading.

## Acceptance criteria
- [x] Tests: unloading plays the sound once; walking back empty-handed doesn't.
