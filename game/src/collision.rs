//! Collision detection between upright cylinders (see ADR 0002).
//!
//! Every collider is a circle on the XZ plane that reaches from its entity's position up to a
//! given height. Only entities on the player's and the monsters' [`Side`] collide with each
//! other. Each collision is reported as a [`Collision`] message, which other systems turn
//! into damage and knockback.

use bevy::prelude::*;

use crate::{GameSystems, combat::Recovering, configure_game_systems};

/// Which side of the fight an entity is on. Entities on the same side never collide.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The player's units and projectiles.
    Player,
    Monster,
    /// On neither side, such as ghosts: it collides with nothing, but the castle still
    /// keeps it outside.
    Neutral,
}

/// An upright cylinder standing on its entity's position.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform)]
pub struct Collider {
    /// Radius on the XZ plane, in world units.
    pub radius: f32,
    /// Height above the entity's position, in world units.
    pub height: f32,
}

impl Collider {
    /// Whether this collider at `position` overlaps `other` at `other_position`.
    pub fn overlaps(&self, position: Vec3, other: &Collider, other_position: Vec3) -> bool {
        let reach = self.radius + other.radius;
        let ground_distance_squared = (position - other_position).with_y(0.0).length_squared();
        ground_distance_squared < reach * reach
            && position.y < other_position.y + other.height
            && other_position.y < position.y + self.height
    }
}

/// A player-side entity touched a monster this frame.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Collision {
    pub player: Entity,
    pub monster: Entity,
}

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<Collision>().add_systems(
            Update,
            detect_collisions.in_set(GameSystems::DetectCollisions),
        );
    }
}

/// Reports every pair of a player-side entity and a monster that overlap.
///
/// Recovering entities on either side are skipped. Deciding what a collision does, such as a
/// death knight only hitting one monster at a time, is up to the systems that read the
/// messages.
///
/// Every player-side entity is checked against every monster. That's fine for now, and a
/// spatial grid can replace it once swarms get large (see ADR 0002).
fn detect_collisions(
    colliders: Query<(Entity, &Transform, &Collider, &Side), Without<Recovering>>,
    mut collisions: MessageWriter<Collision>,
) {
    let monsters: Vec<_> = colliders
        .iter()
        .filter(|(.., side)| **side == Side::Monster)
        .collect();
    for (player, transform, collider, side) in &colliders {
        if *side != Side::Player {
            continue;
        }
        for (monster, monster_transform, monster_collider, _) in &monsters {
            if collider.overlaps(
                transform.translation,
                monster_collider,
                monster_transform.translation,
            ) {
                collisions.write(Collision {
                    player,
                    monster: *monster,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNIT: Collider = Collider {
        radius: 0.5,
        height: 1.5,
    };

    #[test]
    fn overlapping_circles_at_the_same_height_collide() {
        assert!(UNIT.overlaps(Vec3::ZERO, &UNIT, Vec3::new(0.9, 0.0, 0.0)));
        assert!(UNIT.overlaps(Vec3::ZERO, &UNIT, Vec3::new(0.0, 0.0, -0.9)));
    }

    #[test]
    fn circles_that_dont_overlap_dont_collide() {
        assert!(!UNIT.overlaps(Vec3::ZERO, &UNIT, Vec3::new(1.1, 0.0, 0.0)));
    }

    #[test]
    fn colliders_at_different_heights_dont_collide() {
        let bone = Collider {
            radius: 0.1,
            height: 0.1,
        };
        assert!(!bone.overlaps(Vec3::new(0.0, 2.0, 0.0), &UNIT, Vec3::ZERO));
        assert!(bone.overlaps(Vec3::new(0.0, 1.0, 0.0), &UNIT, Vec3::ZERO));
    }

    #[derive(Resource, Default)]
    struct Reported(Vec<Collision>);

    fn record(mut reader: MessageReader<Collision>, mut reported: ResMut<Reported>) {
        reported.0.extend(reader.read().copied());
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, CollisionPlugin))
            .init_resource::<Reported>()
            .add_systems(Update, record.after(GameSystems::DetectCollisions));
        app
    }

    #[test]
    fn units_on_opposite_sides_collide() {
        let mut app = app();
        let player = app.world_mut().spawn((UNIT, Side::Player)).id();
        let monster = app
            .world_mut()
            .spawn((UNIT, Side::Monster, Transform::from_xyz(0.5, 0.0, 0.0)))
            .id();

        app.update();

        assert_eq!(
            app.world().resource::<Reported>().0,
            vec![Collision { player, monster }]
        );
    }

    #[test]
    fn units_on_the_same_side_never_collide() {
        let mut app = app();
        for side in [Side::Player, Side::Player, Side::Monster, Side::Monster] {
            app.world_mut().spawn((UNIT, side));
        }
        // Two players overlap two monsters: four player-monster pairs, and nothing else.
        app.update();

        let reported = &app.world().resource::<Reported>().0;
        assert_eq!(reported.len(), 4);
        for collision in reported {
            assert_eq!(
                app.world().get::<Side>(collision.player),
                Some(&Side::Player)
            );
            assert_eq!(
                app.world().get::<Side>(collision.monster),
                Some(&Side::Monster)
            );
        }
    }

    #[test]
    fn recovering_monsters_dont_collide() {
        let mut app = app();
        app.world_mut().spawn((UNIT, Side::Player));
        app.world_mut().spawn((
            UNIT,
            Side::Monster,
            Recovering::for_duration(std::time::Duration::from_secs(1)),
        ));

        app.update();

        assert!(app.world().resource::<Reported>().0.is_empty());
    }

    #[test]
    fn recovering_units_dont_collide() {
        let mut app = app();
        app.world_mut().spawn((
            UNIT,
            Side::Player,
            Recovering::for_duration(std::time::Duration::from_secs(1)),
        ));
        app.world_mut().spawn((UNIT, Side::Monster));

        app.update();

        assert!(app.world().resource::<Reported>().0.is_empty());
    }
}
