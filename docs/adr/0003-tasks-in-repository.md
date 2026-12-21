# 0003. Track tasks as Markdown files in the repository

## Context

We need somewhere to break the design down into work items. The repository isn't hosted on GitHub or anywhere else yet, so issues aren't available. The repository already contains a Feature issue template (`.github/ISSUE_TEMPLATE/feature.md`) with a useful structure.

## Options considered

- **Host the repository and use issues:** good tooling, and CI would run on every push. But it means setting up hosting before we need it, and the tasks would live outside the repository.
- **Markdown files in `docs/tasks/`:** versioned with the code and the design, readable without any tools or accounts, and a task can be updated in the same commit that implements it. There are no boards, notifications or automatic links to commits.

## Decision

Tasks are Markdown files in `docs/tasks/`, using the same structure as the Feature issue template. A task's status is the folder it's in: `todo/` or `done/`. Each task is worked on in its own feature branch, which is what shows that it's in progress. The task file is moved to `done/` on that branch, so it reaches `main` together with the work. `docs/tasks/README.md` lists the milestones and which tasks belong to them.

## Consequences

- Design, decisions and tasks are all in one place, and they change together with the code.
- A task's status is visible from its path, and Git history shows when it changed. There's no status field to keep in sync.
- Moving a task breaks links to it, so other documents refer to tasks by number rather than linking to them.
- If we host the repository later, we can move open tasks to issues in a new ADR that supersedes this one.
