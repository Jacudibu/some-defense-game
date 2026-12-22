# 0036. Unit biographies

## Goal
Every unit gets one line about itself, such as "Afraid of geese", so hovering over the swarm is worth it.

## Context
[Progression: Storytelling](../../gdd/progression.md#storytelling). Extends the identity from task 0028.

## Scope
- [x] A unit's identity includes a biography, picked at random when it appears
- [x] Defenders and wildlife draw from different lists
- [x] The unit panel shows it below the name, kind and age
- [x] Long lines wrap instead of stretching the panel

## Out of scope
- Biographies that affect stats or change during a run.

## Acceptance criteria
- [x] Tests: units get a biography from their own group's list.
- [x] Tests: the panel shows it.
