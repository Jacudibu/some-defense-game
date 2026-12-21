# 0002. Detect collisions with simple circle overlaps

## Context

All combat is resolved through collisions (see [Combat](../gdd/combat.md)): melee units bump into each other, projectiles hit monsters, and monsters run into the castle. Every collision causes knockback. The world is 3D, but everything moves on a flat ground plane, so collisions only need to be checked in 2D.

We need collision detection, and the question is how much machinery to bring in for it.

## Options considered

- **A physics engine (such as Avian):** full rigid-body simulation, broad-phase acceleration and many collider shapes. But it's a large dependency, and physics-driven movement is harder to tune into the snappy, readable knockback we want. Most of its features would go unused.
- **Our own circle-overlap checks:** every collidable entity has a radius on the ground plane, and two entities collide when the distance between them is less than the sum of their radii. Small, easy to reason about, and fully under our control. It has no spatial acceleration, so the naive approach is O(n²).

## Decision

We use our own circle-overlap collision detection on the ground plane. Each collidable entity has a circle collider with a radius. Knockback is applied by our own systems rather than by a physics simulation.

## Consequences

- Collision and knockback behavior is simple, explicit and easy to tune per unit type.
- No physics dependency, so there's less to learn and less to compile.
- Only pairs from opposite sides collide (player units and projectiles against monsters, and monsters against the castle), so we only check those pairs, not every pair of entities.
- Checking all of those pairs still gets expensive with large swarms. When that happens, we add a spatial grid or switch to a physics library in a new ADR that supersedes this one.
- Only circles are supported. The castle has to be approximated as a circle, or we add a second shape later.
