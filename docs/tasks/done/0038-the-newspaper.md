# 0038. The newspaper

## Goal
When the castle falls, a newspaper front page reports it: "Mighty evil finally slain". Losing becomes the punchline of the run.

## Context
[Progression: Storytelling](../../gdd/progression.md#storytelling). Replaces the current game over screen. Needs the kill counts from task 0035.

## Scope
### Recording the run
- [x] How long the run lasted
- [x] Who landed the final blow on the castle
- [x] The defender with the most kills

### The front page
- [x] A headline picked from a list, including "Mighty evil finally slain"
- [x] The wave reached and how long the castle stood
- [x] The name, kind and age of whoever landed the final blow
- [x] The best defender's name, kind and kills, or a remark if nobody killed anything
- [x] R or Enter still starts a new run, and the page says so

## Out of scope
- Infamy.
- Keeping old front pages.

## Acceptance criteria
- [x] Tests: the page names the monster that landed the final blow and the best defender.
- [x] Tests: a run without kills still produces a page.
- [x] Tests: the records reset with a new run.
