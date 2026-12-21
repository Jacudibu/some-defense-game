# 0001. Record decisions as ADRs and design as GDDs

## Context

We're starting a new game from a brainstorm. Ideas will change a lot early on, while technical decisions need to stay traceable so we don't relitigate them later. Mixing both in one document makes it hard to tell what is settled and what is still open.

## Decision

- Game design lives in `docs/gdd/` as living documents that are edited in place.
- Technical and process decisions live in `docs/adr/` as numbered records. Once merged into `main`, an ADR is accepted and is superseded by a new ADR rather than edited.
- Both are Markdown files in the repository, so they are versioned and reviewed together with the code. Dates and authorship come from Git history.

## Consequences

- Design can change freely without losing the reasoning behind technical choices.
- Feature issues can link to the exact GDD section and ADRs they implement.
- It takes some discipline to write an ADR when a decision is made, rather than afterwards.
