# Vision

- **Status:** Draft
- **Related:** [Combat](combat.md), [Economy](economy.md), [Progression](progression.md)

## Elevator pitch

You are a dark lord-to-be with a ritual circle on an open plain, and everyone hates you. First the wildlife attacks, then the villagers, then the heroes. Harvest the souls of the fallen, spend them on an undead army, and watch your circle grow into a dark citadel while ever bigger swarms close in from every direction, until mighty evil is finally slain.

## Project goals

This project is also a testbed: its purpose is to explore a workflow for building games together with an LLM. That has consequences for the design:

- **Simple and small.** The game should be quick to get playable and easy to extend step by step.
- **ECS-friendly.** Mechanics should come from many small, independent entities with simple behaviors (attackers, defenders, thrown bones, souls) that suit Bevy's ECS.

## Core loop

1. Attackers appear in waves, on a circle around the view (the first few waves start closer, at its edges), and move toward the castle.
2. Defenders fight them automatically (see [Combat](combat.md)).
3. Defeated attackers leave souls, which are collected and brought back to the castle (see [Economy](economy.md)).
4. The player spends souls on more defenders and upgrades, at any time.
5. Repeat. Each wave is harder than the last, and waves don't wait for each other: a new wave can arrive while the last one is still fighting. Only after a boss wave, there's a longer break.
6. As the castle grows, the camera zooms out and bigger enemies take notice (see [Progression](progression.md)).

The run ends when the castle's HP reaches zero.

## Player role

The player decides **what to buy** and lets the defenders act on their own.

They also steer the dark lord with WASD. Early on, the dark lord matters a lot, fighting and collecting souls by hand. As the army grows and the camera zooms out, that matters less and less. The dark lord stays relevant through **skills** and by responding to **emergencies** (see [Progression](progression.md#the-dark-lord)), not by outfighting the army.

## Units (first sketch)

| Unit | Where | Behavior |
|---|---|---|
| Dark lord | Wherever the player steers | Fights, collects souls, later casts skills |
| Ghoul | Rises from the ritual circle, leaves through the gate closest to the attackers, then roams outside | Runs into attackers on the plain. The dark lord's first followers, for reasons nobody can explain |
| Death knight | Like ghouls, once the castle stands | Slower and expensive, but hits much harder. *Planned:* leads zombies into battle (see [Combat](combat.md#commanders-and-underlings)) |
| Skeleton archer | Stays around the ritual circle, and climbs the corner towers once there are some | Patrols and throws bones at approaching attackers |
| Ghost | Rises from the ritual circle, then roams outside | Collects souls, untouched by the fighting |
| Attacker | Arrives from all sides | Swarms toward the castle, damages it on contact, leaves souls when killed |
| Castle | Center of the plain | Starts as a ritual circle and grows in tiers (see [Progression](progression.md#castle-tiers)). Immovable. Has an HP bar, and the run ends when it reaches zero |

Ideas for more units: a slime pit (see [Progression](progression.md#the-slime-king)), a necromancer who raises the fallen, an ogre with huge knockback, and a bat swarm.

## Look

2.5D: a 3D world viewed through an orthographic camera, with 2D billboard sprites for all characters walking around in it. The castle is the only 3D object: a simple cylinder.

Until we have sprite assets, every character is a **colored billboard quad**. Real sprites replace the textures later without changing anything else.

Every unit casts a **simple circular shadow** on the ground beneath it. This anchors the sprites to the ground and shows where flying or knocked-back units actually are.

## Theme

**The player is evil, and the world objects.** A dark lord-to-be performs a ritual. Nobody knows what it's for, but everyone knows it's evil. The setting explains the rules:

- **Defenders can't be killed** because they're already dead. Recovering after a hit is them pulling themselves together.
- **Ghosts** collect souls, and drift through the fighting untouched.
- **Attackers leave souls**, because everything living has one.
- **Waves get worse** because word spreads.

Two groups attack:

- **Wildlife**, which hates the dark lord on instinct. Slimes come first, and beasts can follow. Goblins are another option.
- **Humans**, who arrive once the neighborhood notices: villagers, then militia, adventurers and priests, then paladins and a royal army.

The tone isn't settled. Names, biographies, wave announcements and headlines are where we'll find it.

## Design pillars

*Draft proposal, to be confirmed.*

1. **Swarms are the spectacle.** Many small units on screen at once is the fun. Individual units are cheap and simple.
2. **The army does the work.** The player builds and steers the run with a few meaningful inputs: what to buy, which pact to take, when to use a skill. Defenders are never commanded directly.
3. **A busy screen.** There's always something moving: swarms, defenders, projectiles, souls being carried home.
4. **From cozy to colossal.** The castle, the army, the enemies and the view all grow over a run.
5. **Everybody is somebody.** Units have names, stories and kill counts, so the swarm is made of characters.
6. **Simple, then deeper.** Every mechanic should work on its own in its simplest form before getting variants.

## Ideas for later

- Wave composition: give waves a threat level. Groups of attackers that belong together are already planned (see [Progression](progression.md#who-attacks-when)).

## Open questions

- [ ] How long is a run? First we make a single run fun, then we extend it and see where it goes. It currently feels closer to Vampire Survivors than to an idle game.
- [ ] What is the tone: dry, slapstick, or something else?
- [ ] Platform and target audience?
