# 0002. Detect collisions with simple upright cylinders

## Context

All combat is resolved through collisions (see [Combat](../gdd/combat.md)): melee units bump into each other, projectiles hit monsters, and monsters run into the castle. Every collision causes knockback.

The world is 3D. Units move on flat ground, but arrows are fired in an arc and fly above the ground for most of their flight (see ADR 0004). An arrow should only hit a monster once it comes down low enough, not every monster it passes over.

We need collision detection, and the question is how much machinery to bring in for it.

## Options considered

- **A physics engine (such as Avian):** full rigid-body simulation, broad-phase acceleration and many collider shapes. But it's a large dependency, and physics-driven movement is harder to tune into the snappy, readable knockback we want. Most of its features would go unused.
- **Our own circle-overlap checks on the ground:** every collidable entity has a radius, and two entities collide when the distance between them on the ground is less than the sum of their radii. Small and easy to reason about, but an arrow would hit every monster it flies over.
- **Circles, with arrows only hitting when they land:** arrows ignore everything until they reach the ground. Simple, but an arrow landing between two monsters always misses, and monsters taller than an arrow's path can't be hit.
- **Our own upright cylinders:** the circle check, plus a height range per collider. Two colliders collide when their circles overlap on the ground and their height ranges overlap.
- **Full 3D shapes (spheres, capsules):** more accurate, but more than flat billboard sprites need.

## Decision

We write our own collision detection using upright cylinders. Each collider has a radius on the XZ plane and a height above its entity's position. Two colliders collide when their circles overlap and their height ranges overlap. A ground unit's collider height roughly matches its sprite's height.

Knockback is applied by our own systems rather than by a physics simulation.

## Consequences

- Collision and knockback behavior is simple, explicit and easy to tune per unit type.
- No physics dependency, so there's less to learn and less to compile.
- Arrows only hit monsters when they come down low enough, so the arc looks and plays right. Ground units always overlap in height, so for them it's a plain circle check.
- Only pairs from opposite sides collide (player units and projectiles against monsters, and monsters against the castle), so we only check those pairs, not every pair of entities.
- Checking all of those pairs still gets expensive with large swarms. When that happens, we add a spatial grid or switch to a physics library in a new ADR that supersedes this one.
- Only cylinders are supported. The castle is a cylinder anyway, but other shapes would need a new collider type.
