# 0005. Colliders have a height

## Context

ADR 0002 detects collisions with circles on the ground. Arrows are fired in an arc, so they fly above the ground for most of their flight (see ADR 0004). With circles alone, an arrow would hit every monster it passes over, even at the top of its arc.

## Options considered

- **Arrows only hit when they land:** an arrow ignores everything until it reaches the ground, then hits whatever is there. Simple, but a monster that's tall enough to be in the arrow's path can't be hit, and an arrow landing between monsters always misses.
- **Colliders are upright cylinders:** every collider keeps its circle on the ground plane and also has a height range. Two colliders touch when their circles overlap and their height ranges overlap. An arrow hits a monster when it comes down low enough to pass through it, which usually happens near the end of its arc.
- **Full 3D shapes (spheres, capsules):** more accurate, but more than billboard sprites need.

## Decision

Every collider is an upright cylinder: the circle from ADR 0002, plus a height above its entity's position. Two colliders collide when their circles overlap on the XZ plane and their height ranges overlap. A ground unit's collider height roughly matches its sprite's height.

## Consequences

- Arrows only hit monsters when they come down low enough, so the arc looks and plays right.
- The collision check stays cheap: the existing circle check plus one comparison of height ranges.
- Ground units collide exactly as before, because their height ranges always overlap.
- Flying units, when they come, work with no extra rules.
