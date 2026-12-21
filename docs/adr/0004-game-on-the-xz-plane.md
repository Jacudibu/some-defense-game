# 0004. The game takes place on the XZ plane

## Context

The world is 3D, but all gameplay happens on flat ground: units walk, collide and get knocked back without ever leaving it. In Bevy's coordinate system Y points up, so the ground is the XZ plane.

Gameplay data such as positions, velocities and collision distances could be stored as 2D vectors and mapped onto X and Z, or stored as 3D vectors that stay on the ground.

## Options considered

- **2D vectors (`Vec2`) mapped to X and Z:** a 2D vector can't leave the ground by accident. But every conversion has to map `Vec2::y` to the world's Z axis, which is easy to get wrong and confusing to read.
- **3D vectors (`Vec3`) with Y at 0:** gameplay values use the same coordinates as Bevy's `Transform`, so they can be used directly without conversion. Nothing stops a Y value from creeping in.

## Decision

Gameplay uses Bevy's 3D coordinates directly. Positions, velocities and directions are `Vec3`, and on the ground their Y is 0. The ground is the XZ plane, Y points up, and the castle stands at the origin.

## Consequences

- No conversions between 2D gameplay values and 3D world positions, and no swapped axes.
- Distances and directions between units on the ground can be computed straight from their translations.
- Code that creates directions, such as from an angle, has to keep Y at 0 itself.
- If units ever need to leave the ground (for example, a knockback arc), Y is already available.
