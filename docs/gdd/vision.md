# Vision

- **Status:** Draft
- **Related:** [Combat](combat.md), [Economy](economy.md)

## Elevator pitch

A castle stands in the middle of an open plain, and monsters swarm toward it from every direction. The player spends the gold the monsters drop on more defenders: knights who roam the field and archers who patrol the walls. Then they watch the defense hold, or fail. It's a simple, somewhat idle game about building an army that grows stronger over time.

## Project goals

This project is also a testbed: its purpose is to explore a workflow for building games together with an LLM. That has consequences for the design:

- **Simple and small.** The game should be quick to get playable and easy to extend step by step.
- **ECS-friendly.** Mechanics should come from many small, independent entities with simple behaviors (monsters, knights, archers, coins) that suit Bevy's ECS.

## Core loop

1. Monsters spawn at the edges of the plain in waves and move toward the castle.
2. Defenders fight them automatically (see [Combat](combat.md)).
3. Defeated monsters drop gold, which is collected and brought back to the castle (see [Economy](economy.md)).
4. The player spends gold on more defenders and castle upgrades, at any time.
5. Repeat. Each wave is harder than the last, and waves don't wait for each other: a new wave can arrive while the last one is still fighting.

The run ends when the castle's HP reaches zero.

## Player role

The player doesn't control the defenders directly. They decide **what to buy** and let the defenders act on their own. That's what makes the game "somewhat idle". The player may also control a character that collects gold (see [Economy](economy.md)).

## Units (first sketch)

| Unit | Where | Behavior |
|---|---|---|
| Knight | Spawns at a gate, then roams outside the castle | Runs into monsters on the plain |
| Archer | Spawns on and stays on the castle walls | Patrols the walls and shoots approaching monsters |
| Monster | Arrives from all sides | Swarms toward the castle, damages it on contact, drops money when killed |
| Castle | Center of the plain | Immovable. Has an HP bar, and the run ends when it reaches zero |

## Look

2.5D: a 3D world viewed through an orthographic camera, with 2D billboard sprites for all characters walking around in it. The castle is the only 3D object: a simple cylinder.

Until we have sprite assets, every character is a **colored billboard quad**. Real sprites replace the textures later without changing anything else.

Every unit casts a **simple circular shadow** on the ground beneath it. This anchors the sprites to the ground and shows where flying or knocked-back units actually are.

## Theme

*Open, leaning evil because it's funny.* We'll decide once we have sprite assets.

The original idea is a classic castle with knights and archers, besieged by monsters. That theme doesn't explain why collectors can walk safely through the fighting, or why monsters drop gold.

One alternative is to flip the sides: the player is the **evil faction**, and their dark castle is besieged by the "good guys":

- **Attackers:** heroes, adventurers, or a mob of angry villagers with pitchforks. Adventurers carrying gold also explains the loot.
- **Defenders:** death knights, skeleton archers, and a dark lord as the player character.
- **Collectors:** ghosts that drift through the fighting, untouchable.

## Design pillars

*Draft proposal, to be confirmed.*

1. **Swarms are the spectacle.** Many small units on screen at once is the fun. Individual units are cheap and simple.
2. **Watch it play out.** The player plans, then watches. Few inputs, lots to see.
3. **A busy screen.** There's always something moving: swarms, defenders, projectiles, gold being carried home.
4. **Simple, then deeper.** Every mechanic should work on its own in its simplest form before getting variants.

## Ideas for later

- Wave composition: give waves a threat level and build them from specific combinations of monster types.

## Open questions

- [ ] Can the castle be repaired or healed?
- [ ] Is there progression between runs (prestige, unlocks), or is each run self-contained?
- [ ] How "idle" is it? Does the game keep running in the background or offline, or only while you watch?
- [ ] Platform and target audience?
- [ ] Which theme: castle against monsters, evil castle against heroes, or something else? (Leaning evil.)
