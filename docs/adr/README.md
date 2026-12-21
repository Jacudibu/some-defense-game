# Architecture Decision Records

An ADR records one technical or process decision: its context, the decision itself, and its consequences.

## Process

1. Copy [`template.md`](template.md) to `NNNN-short-title.md`, using the next free number.
2. Discuss it on a branch (or in a pull request, if the repository is hosted somewhere).
3. Once merged into `main`, the ADR is accepted. Don't change its content after that.
4. To reverse or replace a decision, write a new ADR that names the one it supersedes, and add a single line at the top of the old ADR pointing to the new one.

Dates and authorship come from Git history, so ADRs don't repeat them.

## Index

| # | Title |
|---|---|
| [0001](0001-record-decisions.md) | Record decisions as ADRs and design as GDDs |
| [0002](0002-circle-overlap-collisions.md) | Detect collisions with simple circle overlaps |
| [0003](0003-tasks-in-repository.md) | Track tasks as Markdown files in the repository |
| [0004](0004-game-on-the-xz-plane.md) | The game takes place on the XZ plane |
| [0005](0005-collision-height.md) | Colliders have a height |
