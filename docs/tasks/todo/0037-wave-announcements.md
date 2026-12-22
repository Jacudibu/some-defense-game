# 0037. Wave announcements

## Goal
Every wave announces itself with a title, such as "Wave 3: Something red this time", so waves feel like events.

## Context
[Progression: Storytelling](../../gdd/progression.md#storytelling).

## Scope
- [ ] When a wave starts, its number and title appear in large text and fade out after a few seconds
- [ ] Waves that introduce a new kind have their own title
- [ ] Other waves draw from a list, never the same title twice in a row
- [ ] The announcement doesn't block clicks on the shop
- [ ] The small wave counter stays

## Out of scope
- Waves built around their title.
- A sound for it, beyond listing one in `MISSING_ASSETS.md`.

## Acceptance criteria
- [ ] Tests: waves that introduce a kind get their own title, and titles don't repeat back to back.
- [ ] Tests: the announcement appears with a wave and disappears again.
