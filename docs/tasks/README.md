# Tasks

Work items that turn the [design](../gdd/README.md) into a game (see [ADR 0003](../adr/0003-tasks-in-repository.md)).

## Status

A task's folder is its status:

| Folder | Status |
|---|---|
| [`todo/`](todo/) | Not finished |
| [`done/`](done/) | Finished |

Each task is worked on in its own feature branch, named `feature/NNNN-short-title` after the task file. The branch existing is what shows a task is in progress, so there's no folder for that. The task file moves from `todo/` to `done/` with `git mv` on that branch, and it reaches `main` when the branch is merged. The branch is deleted after merging.

## New tasks

Copy [`template.md`](template.md) to `todo/NNNN-short-title.md`, using the next free number across all three folders, and add it to its milestone below.

## Milestones

### Milestone 1: First playable

Goal: the whole core loop works with placeholder graphics. Monsters attack, the player fights and collects gold, buys defenders, and eventually loses.

- 0001 Project setup and scene
- 0002 Billboard units with shadows
- 0003 Collisions, knockback and hit flash
- 0004 Monsters and waves
- 0005 Castle health and game over
- 0006 Player character and gold
- 0007 Knights
- 0008 Archers and projectiles
- 0009 Shop buttons and rising prices
- 0010 The castle blocks friendly units

### Side quests

- 0011 Sound effects
- 0012 Monster and coin sprites

### Milestone 2: Upgrades and automation

Goal: collectors automate gathering gold, and upgrades give gold a second use besides buying more units.

- 0013 Collectors
- 0014 Upgrade buttons and knight upgrades
- 0015 Archer and collector upgrades
- 0016 Random unit sizes
- 0017 Player upgrades and a larger pickup range
- 0018 Missed arrows stick in the ground
- 0019 Coins bounce out of monsters
- 0020 Arrows fly at a constant speed
- 0021 Units in front of the castle stay visible

More tasks may join as we play.

### Polish and ideas

Not part of a milestone. Pick them up whenever they fit.

- 0023 A sound when collectors unload
- 0024 A cap on stuck arrows
- 0025 Castle upgrades and repairs
- 0027 Archers reload at slightly random speeds
- 0028 Unit names, ages and an info panel
- 0029 A tidier unit panel
- 0030 Monster kinds: red, green and blue slimes
- 0031 Health bars above hurt monsters

### Milestone 3: Becoming evil

Goal: the game looks and reads like the [dark lord setting](../gdd/vision.md#theme), with hardly any new mechanics.

- 0032 Souls instead of gold
- 0033 The undead army
- 0034 Wildlife names
- 0035 Kill counts
- 0036 Unit biographies
- 0037 Wave announcements
- 0038 The newspaper
- 0039 Swirling souls

### Milestone 4: The ritual circle

Goal: a run starts with a chalk circle and grows into a castle, tier by tier, with everything built from simple shapes.

- 0040 Castle tiers
- 0041 The ritual circle
- 0042 Units and upgrades unlocked by tiers
- 0043 The Slime King
- 0044 Moving up is a big moment
- 0045 Zooming out

### Milestone 5: A growing castle

Goal: smaller steps from the tower to the castle, each keeping what the last one built, and a clear role for every unit.

- 0046 Room for archers
- 0047 The keep
- 0048 The castle and its towers
- 0049 A word about new hires
- 0050 Death knights

### Milestone 6: First humans

Goal: the neighborhood notices the fence, so there's something new to fight after the Slime King.

- 0051 Attackers answer the castle
- 0052 Villagers
- 0053 Stray dogs
- 0054 Dogs and bones
- 0055 The angry mayor
- 0056 The newspaper takes sides

### Later milestones

Not broken down into tasks yet, in the order we'd like to build them:

1. **Zombie squads:** the upgrade that turns death knights into commanders, and faster collision checks for bigger swarms (see [ADR 0002](../adr/0002-cylinder-collisions.md)).
2. **Pacts and skills.**
3. **Infamy.**
