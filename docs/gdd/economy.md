# Economy

- **Status:** Draft
- **Related:** [Vision](vision.md), [Combat](combat.md)

## Summary

Monsters drop gold coins when they die. The coins are collected and brought to the castle, and the player spends the gold on more units and on castle upgrades. There's no cap on units: the player can have as many as they can afford. Collecting gold is one more thing moving around on the plain, so the economy adds to the busy look on screen.

## Spending

There are buttons on screen, and the player can buy from them **at any time**. The game doesn't pause, and there's no shop phase between waves.

### Units

Each button buys one more unit of a type: knights, archers and collectors. New units appear at the castle walls (archers) or gates (knights and collectors). There is **no unit cap**. The only limit is how much gold the player has.

### Upgrades

Upgrade buttons sit next to the unit buttons. Each upgrade improves one stat of a unit type, for every unit of that type, including ones bought later, or of the player character or the castle:

| Who | Upgrades |
|---|---|
| Player character | Movement speed, coin magnet |
| Castle | HP (more maximum HP, and heals as much), thorns (monsters that hit the castle take damage, starting at 1) |
| Knight | Movement speed, damage |
| Archer | Fire rate, damage |
| Collector | Movement speed, inventory size |

The castle can also be **repaired**: each repair heals some HP, up to its maximum. Repairs get more expensive like everything else, and can't be bought while the castle is at full health.

Planned for later:

| Upgrade | Effect |
|---|---|
| Unit unlocks | Make a new unit type available to buy (milestone 3) |

### Prices

Every purchase makes the next one of the same kind more expensive. Prices rise **a bit faster than linearly**. We haven't picked a formula yet.

## Collecting gold

Coins drop where a monster dies and stay there until they're collected. They never disappear.

There are two ways to collect them:

- **The player character**, moved with WASD. Gold it picks up counts **immediately**.
- **Collector units**, bought like other units. Each one runs to the nearest coin, picking up any coins it walks over on the way, and keeps collecting until it carries **5 coins**, then brings them back to the castle. Gold they pick up only counts **once they bring it back to the castle**. Collectors don't interact with monsters at all: they can't be hit, knocked back or blocked. The theme still needs to explain why (see [Vision](vision.md#theme)).

A run starts with only the player character collecting by hand. Buying collectors gradually automates collecting, so the run moves from active to idle and the screen gets busier as it goes on. Collecting by hand stays a little faster, because that gold counts right away.

## Player character

The player character is a melee unit that fights exactly like a knight (see [Combat](combat.md)). It has no HP, it's knocked back on collision, and it has the same recovery delay after dealing damage. The only differences are that the player steers it with WASD and that it collects coins.

## Starting values

All numbers here are first guesses. We'll tune them once the game is playable.

| Value | Start |
|---|---|
| Coins per collector trip | 5 |
| Thorns damage | 1 |

## Ideas for later

- Skills for the player character.

## Open questions

- [ ] Which price formula should we use? (See the note below.)

### Note on price formulas

Two common shapes for "a bit faster than linear":

- **Polynomial**, such as `base × n^1.5`. Prices grow steadily and stay manageable for a long time.
- **Exponential**, such as `base × 1.1^n`. This is the classic idle-game curve. Prices rise slowly at first and then very steeply, which naturally limits how many units the player can buy.

Since there is no unit cap, the price curve is what keeps the number of units under control. That makes it worth tuning in a playable build rather than on paper.
