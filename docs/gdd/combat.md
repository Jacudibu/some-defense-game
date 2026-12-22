# Combat

- **Status:** Draft
- **Related:** [Vision](vision.md), [Economy](economy.md), [Progression](progression.md), [ADR 0002](../adr/0002-cylinder-collisions.md)

## Summary

Combat is based entirely on collisions. There are no attack animations: units fight by running into each other, and skeleton archers fight by throwing bones. Every hit knocks units back and makes the hit unit flash. The result is a pushing, bouncing scrum that's easy to read and simple to simulate.

## Health

- **Monsters** have HP and die when it reaches zero, leaving souls.
- **Player units** (the dark lord, ghouls, skeleton archers, ghosts, death knights) have no HP and can't be killed. Underlings will be the exception (see [Commanders and underlings](#commanders-and-underlings)).
- **The castle** has HP, and the run ends when it reaches zero.

## Monster kinds

Monsters come in kinds. They all walk straight to the castle and fight by running into things. Most kinds differ only in their stats and look: HP, souls left, speed, knockback, size, sprite and color. Tougher kinds only join in from a later wave, and some wait until the castle has annoyed them (see [Progression](progression.md#who-attacks-when)).

| Kind | HP | Souls | First wave |
|---|---|---|---|
| Green slime | 3 | 1 | 1 |
| Red slime | 5 | 2 | 3 |
| Blue slime | 7 | 3 | 6 |
| Slime King (boss) | 120 | 40 | 8, once |
| Villager | 10 | 3 | 2 after the fence |
| Stray dog | 2 | 1 | 4 after the fence |
| Angry mayor (boss) | 300 | 80 | 8 after the fence, once |

All slimes share one white sprite, tinted with their color, and the same speed, knockback and size. Villagers are a little faster and harder to push around, and come in smaller groups. Stray dogs are fragile, but faster than ghouls, so only the dark lord can catch up with them.

**Stray dogs can't resist bones.** Two out of three run to a thrown bone lying nearby, grab it, and run off with it. Once they're out of view, they're gone for good, and leave no soul. So a messy battlefield protects the castle. A dog that's hit on its way out drops the bone and attacks after all.

### Planned kinds

Later kinds also differ in behavior:

- **Shieldbearer:** blocks thrown bones, so ghouls have to deal with it.
- **Bard:** speeds up the attackers around it.
- **Battering ram:** barely gets knocked back.
- **Priest:** goes after souls (see [Economy](economy.md#thieves)).
- **Named bosses:** one every 10 waves or so.

Attackers, bosses first, may later get skills of their own.

## Commanders and underlings

**Death knights** are a unit of their own, not to be confused with ghouls. *Planned:* an unlockable upgrade lets them raise **zombies** and lead them. Until it's bought, death knights fight alone.

- **Commanders** can't be killed. They have a name, a biography and a kill count, and get the credit for their underlings' kills.
- **Underlings** are nameless and many. They have little HP, can be killed, and are replaced automatically over time.
- Further upgrades raise the squad's size and how fast it's replaced.

## Kill counts

Every defender counts its kills, starting at zero and with no limit. A thrown bone's kill belongs to the skeleton archer who threw it. Thorns kills belong to the castle.

## Collisions

Only units on **opposite sides** collide. Monsters pass through other monsters, and player units and projectiles pass through each other, so there is no friendly fire. Swarms can overlap and bunch up freely.

- **Ghoul and monster:** the ghoul deals damage to the monster. Both are knocked back away from each other.
- **Projectile and monster:** the projectile deals damage to the monster and knocks it back.
- **Thrown bones fly in an arc**, at roughly the same speed whatever the distance, with a little random variation. Far shots take longer and fly higher. Bones only hit a monster when they come down low enough to pass through it, usually near the end of their flight. They spin while they fly. A bone that reaches the ground without hitting anything can no longer hit anything. It bounces a little and stays lying there. Only the most recent 1000 stay; older ones make room.
- **Monster and castle:** the castle loses HP. The castle is immovable, so only the monster is knocked back, and it's knocked back a fair distance. That distance gives the castle a breather before the same monster hits it again. By default, the monster takes no damage. The **thorns** upgrade changes that.
- **Knockback strength** differs by unit type. A heavy unit pushes a light one further than the reverse.

## Recovery after dealing damage

After a player unit deals damage, it **can't act or collide** for a short time. During that time it doesn't move, attack, or block monsters. This stops a ghoul from hitting the same monster every frame. It also lets monsters get past a busy defender, which is what keeps the castle under pressure.

Skeleton archers don't use this delay. They fire at their own **fire rate**, which is a stat of the archer.

## Feedback

- There are no attack animations. Characters are billboard sprites that walk around.
- **A unit that gets hit briefly flashes.** Together with the knockback, that is the visual feedback for every hit.
- **The castle flashes and shakes a little** when a monster hits it.
- **Hurt monsters show a health bar** above them. Monsters at full health show none, so fresh waves don't clutter the screen.

## Tuning

Damage, knockback strength, recovery delay and archer fire rate have no final values yet. We'll tune them through play.

## Open questions

- [ ] What happens to fallen zombies? They could rot away and rise again as sturdier skeletons.
- [ ] How do attackers hurt zombies: by the same collision, with both sides taking damage?
- [ ] Does a squad follow its commander, or roam freely around them?
