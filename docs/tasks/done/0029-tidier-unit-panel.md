# 0029. A tidier unit panel

## Goal
The unit panel from task 0028 reads more easily.

## Context
The panel showed "Name, Kind" on one line, and "HP: can't be killed" for units without HP.

## Scope
### Panel
- [x] The unit's kind gets its own line, below its name
- [x] Units that can't be killed show no HP line

## Out of scope
- Other changes to the panel.

## Acceptance criteria
- [x] Tests: a knight's panel starts with its name, then its kind, and has no HP line.
