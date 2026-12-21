# 0004. The game takes place on the XZ plane

## Context

The world is 3D, and most gameplay happens on flat ground: units walk, collide and get knocked back on it. In Bevy's coordinate system Y points up, so the ground is the XZ plane. Later, projectiles and flying units may move above the ground.

Gameplay data such as positions, velocities and collision distances could be stored as 2D vectors and mapped onto X and Z, or stored as 3D vectors that stay on the ground.

## Options considered

- **2D vectors (`Vec2`) mapped to X and Z:** a 2D vector can't leave the ground by accident. But every conversion has to map `Vec2::y` to the world's Z axis, which is easy to get wrong and confusing to read.
- **3D vectors (`Vec3`):** gameplay values use the same coordinates as Bevy's `Transform`, so they can be used directly without conversion, and height is available for anything that leaves the ground. Nothing stops a Y value from creeping into a unit that should stay on the ground.

## Decision

Gameplay uses Bevy's 3D coordinates directly. Positions, velocities and directions are `Vec3`. The ground is the XZ plane at Y = 0, Y points up, and the castle stands at the origin.

Units on the ground keep Y at 0. Projectiles and flying units may use Y for their height.

## Consequences

- No conversions between 2D gameplay values and 3D world positions, and no swapped axes.
- Distances and directions between units on the ground can be computed straight from their translations.
- Code that creates directions for ground units, such as from an angle, has to keep Y at 0 itself.
- Projectiles, flying units and knockback arcs can use Y without any change to how positions are stored.
- Collisions (ADR 0002) only compare X and Z for now. Once something actually flies, a new ADR decides how height affects collisions.
- Shadows always stay on the ground, so they show where a unit above the ground actually is.
