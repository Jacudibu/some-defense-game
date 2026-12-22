# Economy

- **Status:** Draft
- **Related:** [Vision](vision.md), [Combat](combat.md), [Progression](progression.md)

## Summary

Attackers drop souls when they die. The souls are collected and brought to the castle, and the player spends them on more units and on castle upgrades. There's no cap on units, except for skeleton archers: the player can have as many as they can afford. Collecting souls is one more thing moving around on the plain, so the economy adds to the busy look on screen.

## Spending

There are buttons on screen, and the player can buy from them **at any time**. The game doesn't pause, and there's no shop phase between waves.

### Units

Each button buys one more unit of a type: ghouls, skeleton archers, ghosts and death knights. Ghouls, death knights and ghosts rise from the ritual circle, and archers appear around it or on a corner tower. There is **no unit cap** for them, with one exception: the castle only has room for so many skeleton archers.

The castle's tier and its corner towers set how many archers there's room for (see [Progression](progression.md#castle-tiers)). That keeps bones from doing all the work, and makes ghouls the swarm.

Hiring the first unit of a kind in a run shows a line about it. For ghouls: "Somehow, those guys started following you. But don't count on them to do the laundry or wash dishes for you."

### Upgrades

Upgrade buttons sit next to the unit buttons. Each upgrade improves one stat of a unit type, for every unit of that type, including ones bought later, or of the player character or the castle:

| Who | Upgrades |
|---|---|
| Player character | Movement speed, soul magnet |
| Castle | HP (more maximum HP, and heals as much), thorns (attackers that hit the castle take damage, starting at 1) |
| Ghoul | Movement speed, damage |
| Skeleton archer | Fire rate, damage |
| Ghost | Movement speed, stamina (shorter rests) |
| Death knight | Movement speed, damage |

The castle can also be **repaired**: each repair heals some HP, up to its maximum. Each repair costs only one soul more than the last, so they stay affordable in long runs. They can't be bought while the castle is at full health.

Planned for later:

| Upgrade | Effect |
|---|---|
| Unit unlocks | Make a new unit type available to buy |
| Zombie squads | Death knights raise zombies and lead them (see [Combat](combat.md#commanders-and-underlings)) |

### Prices

Every purchase makes the next one of the same kind more expensive. Prices rise **a bit faster than linearly**. Repairs are the exception, see above. We haven't picked a formula yet.

## Collecting souls

Souls drop where an attacker dies and stay there until they're collected. They never disappear.

There are two ways to collect them:

- **The player character**, moved with WASD. Souls picked up this way swirl to the castle on their own and count when they arrive, about a second later at most.
- **Ghosts**, bought like other units. Each one runs to the nearest soul, sends every soul it touches home, and then **rests for a moment**. Those souls swirl to the castle on their own too, and only count **once they arrive**. Ghosts don't carry anything, so they stay useful when the fighting is far from the castle. They don't interact with attackers at all: they can't be hit, knocked back or blocked. They're ghosts, after all.

A run starts with only the player character collecting by hand. Buying ghosts gradually automates collecting, so the player has less to do by hand and the screen gets busier as it goes on. Collecting by hand stays a little faster, because the player never has to rest.

## Player character

The player character is a melee unit that fights exactly like a ghoul (see [Combat](combat.md)). It has no HP, it's knocked back on collision, and it has the same recovery delay after dealing damage. The only differences are that the player steers it with WASD and that it collects souls.

## Starting values

All numbers here are first guesses. We'll tune them once the game is playable.

| Value | Start |
|---|---|
| Rest after a ghost sends souls home | 1 second |
| Thorns damage | 1 |

## Thieves

*Planned.* Some attackers go after the souls instead of the castle. **Priests** lay souls to rest: they stop at a distance and pray, and nearby souls slowly slither toward them. The priest keeps every soul that arrives.

- It's the same motion as souls swirling to the castle, but slow and in the wrong direction, so it's easy to spot and there's time to react.
- **Killing a priest releases every soul they took**, in one big burst. Letting a priest feast for a while is a gamble.
- Priests swell and glow as they fill up, so it's clear which one is worth hunting.
- Hitting a priest interrupts the prayer, and the souls stop where they are.
- Later, priests could also pull souls out of the stream on its way to the castle.

## Ideas for later

- A second currency. Bones were considered and dropped for now: skeleton archers throw them, so it would be confusing if the bones on the ground weren't the ones to pick up.
- Skills for the dark lord (see [Progression](progression.md#the-dark-lord)).

## Open questions

- [ ] Can souls slithering toward a priest still be collected, or only won back by stopping the priest? We'll decide once we see it in action.
- [ ] Which price formula should we use? (See the note below.)

### Note on price formulas

Two common shapes for "a bit faster than linear":

- **Polynomial**, such as `base × n^1.5`. Prices grow steadily and stay manageable for a long time.
- **Exponential**, such as `base × 1.1^n`. This is the classic idle-game curve. Prices rise slowly at first and then very steeply, which naturally limits how many units the player can buy.

Since there is no unit cap, the price curve is what keeps the number of units under control. That makes it worth tuning in a playable build rather than on paper.
