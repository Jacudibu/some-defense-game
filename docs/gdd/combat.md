# Combat

- **Status:** Draft
- **Related:** [Vision](vision.md), [Economy](economy.md), [ADR 0002](../adr/0002-cylinder-collisions.md)

## Summary

Combat is based entirely on collisions. There are no attack animations: units fight by running into each other, and archers fight by firing projectiles. Every hit knocks units back and makes the hit unit flash. The result is a pushing, bouncing scrum that's easy to read and simple to simulate.

## Health

- **Monsters** have HP and die when it reaches zero, dropping money.
- **Player units** (knights, archers, the player character) have no HP and can't be killed.
- **The castle** has HP, and the run ends when it reaches zero.

## Collisions

Only units on **opposite sides** collide. Monsters pass through other monsters, and player units and projectiles pass through each other, so there is no friendly fire. Swarms can overlap and bunch up freely.

- **Knight and monster:** the knight deals damage to the monster. Both are knocked back away from each other.
- **Projectile and monster:** the projectile deals damage to the monster and knocks it back.
- **Arrows fly in an arc**, at roughly the same speed whatever the distance, with a little random variation. Far shots take longer and fly higher. Arrows only hit a monster when they come down low enough to pass through it, usually near the end of their flight. An arrow that reaches the ground without hitting anything sticks in it and no longer hits anything. Only the most recent 1000 stay; older ones make room.
- **Monster and castle:** the castle loses HP. The castle is immovable, so only the monster is knocked back, and it's knocked back a fair distance. That distance gives the castle a breather before the same monster hits it again. By default, the monster takes no damage. A **thorns** upgrade for the castle could change that later.
- **Knockback strength** differs by unit type. A heavy unit pushes a light one further than the reverse.

## Recovery after dealing damage

After a player unit deals damage, it **can't act or collide** for a short time. During that time it doesn't move, attack, or block monsters. This stops a knight from hitting the same monster every frame. It also lets monsters get past a busy defender, which is what keeps the castle under pressure.

Archers don't use this delay. They fire at their own **fire rate**, which is a stat of the archer.

## Feedback

- There are no attack animations. Characters are billboard sprites that walk around.
- **A unit that gets hit briefly flashes.** Together with the knockback, that is the visual feedback for every hit.
- **The castle flashes and shakes a little** when a monster hits it.

## Tuning

Damage, knockback strength, recovery delay, archer fire rate and monster HP have no values yet. We'll set them once the game is playable.

## Open questions

- None right now. Thorns are covered in [Economy](economy.md).
