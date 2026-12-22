# Progression

- **Status:** Draft
- **Related:** [Vision](vision.md), [Combat](combat.md), [Economy](economy.md)

## Summary

How a run grows from a chalk circle under slime attack into a dark citadel under siege, what carries over to the next run, and how the game tells the story along the way. Only the [storytelling](#storytelling) is built so far.

## Castle tiers

The castle starts as a **ritual circle** and is fortified step by step. Nobody knows what the ritual is for, but everyone knows it's something evil, and whoever performs it is empowered by darkness.

| Tier | Looks like | What it brings | Who it annoys | Boss |
|---|---|---|---|---|
| Ritual circle | Chalk, candles, a few skulls | Ghouls, ghosts | Slimes, beasts | Slime King |
| Fortified circle | Bone palisade, standing stones | Skeleton archers, zombie squads | Villagers, stray dogs, maybe goblins | Angry mayor |
| Keep | Low stone walls instead of the fence | Thorns, room for more archers | Militia, adventurers, priests | A named hero |
| Castle | High walls, gates, up to four corner towers | Death knights, more range for archers on its towers | Paladins, a royal army | The King |
| Dark citadel | Spires and green fire | The big stuff | Giants, and whatever else is left | Open |

Each tier **keeps what the last one built**, and **nothing ever obstructs the ritual circle** in the middle. New ghouls, death knights and ghosts rise from it. Once there are walls, they leave through the gate closest to the nearest attacker, or to the nearest soul for ghosts. Not every tier makes archers stronger, and not every tier needs a boss: the smaller steps only cost souls.

Once the castle stands, the player can add **corner towers**, up to four, one at a time. Each one has room for more archers, who throw farther from up there. Towers only come with the castle, because a single one without walls around it looks out of place.

Until there are assets, each tier is built from simple shapes. Every tier stays round, because collisions only support cylinders (see [ADR 0002](../adr/0002-cylinder-collisions.md)).

### The open circle

The ritual circle doesn't block friendly units, so melee units can run straight across it to wherever they're needed. Attackers still hit its edge and get knocked back, as if the ritual pushes them away. Later tiers bring archers and HP, but melee units then have to go around them.

### Moving up

Beating a tier's boss **unlocks** the next tier, and the player then **buys it with souls whenever they like**. It's a big moment:

1. The candles go out, and there's a second of silence.
2. All loose souls get pulled in.
3. A shockwave throws every attacker outward.
4. The new building rises while the camera zooms out.
5. The next wave announcement reacts: "Wave 12: There's a Fence Now".

The shockwave makes it worth saving for an emergency.

Moving up is **optional**. Waves get harder either way, but new groups of attackers only show up once the castle's tier annoys them.

## Who attacks when

Slimes come from the start. Every other group of attackers arrives **a number of waves after the castle reaches the tier that annoys them**, bosses included. So whoever builds the fence late also meets the villagers and their mayor late.

Each wave is one **group that belongs together**, such as only slimes, villagers with a few dogs, or a whole pack of dogs, and gets a title to match.

## Endless escalation

A run is endless: it goes on until the castle falls. Over time, waves get both **swarmier and bulkier**, with more attackers as well as tougher kinds, elites and mixed groups. The player's side keeps up through zombie squads. We'll balance this as we go. An optional way to win may come later.

## The Slime King

The first boss. Beating him offers a choice:

- **Tame him:** unlocks a slime pit, which produces slimes that fight for the castle.
- **Devour him:** grants the dark lord a personal power.

## Pacts

Every few waves, the player picks one of three dark pacts. The interesting ones carry a risk as well as a reward, such as "thrown bones split in two, but the castle has half its HP".

## The dark lord

As the army grows, the dark lord's own fighting matters less (see [Vision](vision.md#player-role)). Two things keep the character useful:

- **Skills**, one or two of them, triggered by the player and centered on the dark lord. A shockwave only helps where the dark lord is standing, so position matters.
- **Emergencies.** The castle is a good place to park and wait for trouble: a pack of stray dogs racing in, a battering ram nobody can budge, a priest cleaning up a pile of souls.

There's no bonus for standing near the castle for now.

## Infamy

A currency that carries over between runs and pays for permanent unlocks. The player earns it over a run, and riskier pacts earn more. It comes after single runs are fun on their own.

## Storytelling

- **The wave bar** at the top of the screen shows the next three waves approaching from the right. A wave starts when it reaches the left end. Waves with a boss have a bigger marker.
- **Wave announcements:** each wave has a title, such as "Wave 7: The Farmers' Union".
- **Biographies:** one line per unit in the info panel, such as "Afraid of geese".
- **The newspaper:** when the castle falls, a front page reports it: "Mighty evil finally slain". It covers how long the castle stood, the defender with the most kills, and who landed the final blow. The headline often fits whoever that was, and an obituary remembers one of the humans who fell, or the mayor.

## Open questions

- [ ] Does the dark lord grow with the zoom, so the character stays visible?
- [ ] How do sprites and the unit panel stay readable when zoomed far out?
- [ ] What does infamy unlock?
- [ ] Is the early game fun without a ranged unit? Archers come with the fortified circle, after the Slime King.
