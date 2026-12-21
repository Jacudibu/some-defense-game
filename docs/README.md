# Documentation

This folder holds design documents, decision records and tasks. Keeping design and decisions separate lets the design change freely while the reasoning behind technical decisions stays on record.

## Game Design Documents ([`gdd/`](gdd/README.md))

Describe **what the game is and how it should feel**: vision, core loop, mechanics, units, maps, progression, art and audio direction.

- These are **living documents**: edit them in place as the design changes. Git history keeps the old versions.
- One topic per file, so documents stay focused and can link to each other.
- Mark open questions clearly. A GDD may contain ideas that haven't been decided yet.

## Architecture Decision Records ([`adr/`](adr/README.md))

Record **a single decision and why we made it**: engine, architecture, tooling, conventions, process.

- **Accepted once merged into `main`**, and not edited after that. To change a decision, write a new ADR that supersedes the old one.
- Numbered sequentially (`0001-…`, `0002-…`) and never renumbered.
- Short: context, decision, consequences.

## Tasks ([`tasks/`](tasks/README.md))

Break the design down into **milestones and work items**. Each task links to the GDD sections and ADRs it implements. A task's status is the folder it's in: `todo/` or `done/`. Work in progress happens on one feature branch per task.

## Which one do I write?

| Question | Write |
|---|---|
| "How does the player build walls?" | GDD |
| "Should walls be grid-based or freeform?" (gameplay) | GDD, with the decision recorded in the relevant section |
| "We store the map as a tilemap because…" (implementation) | ADR |
| "We use Bevy" / "We use ECS events for X" | ADR |

Rule of thumb: if a *player* would notice the difference, it's design (GDD). If only a *developer* would, it's architecture (ADR).
