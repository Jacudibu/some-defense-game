//! Monsters: they walk straight toward the castle (see `docs/gdd/vision.md`).

use bevy::prelude::*;

use crate::{
    GameSystems,
    billboard::UnitAppearance,
    collision::{Collider, Side},
    combat::{Health, KnockbackPower},
    configure_game_systems,
    movement::Velocity,
    scene::CASTLE_RADIUS,
};

/// Walking speed, in world units per second.
pub const MONSTER_SPEED: f32 = 1.5;
pub const MONSTER_HEALTH: f32 = 3.0;
/// How far a monster pushes whatever it runs into, in world units.
pub const MONSTER_KNOCKBACK: f32 = 0.8;
pub const MONSTER_RADIUS: f32 = 0.45;
pub const MONSTER_HEIGHT: f32 = 1.2;
const MONSTER_COLOR: Color = Color::srgb(0.85, 0.25, 0.20);

/// Marks a monster.
#[derive(Component, Debug, Default)]
pub struct Monster;

/// Everything a monster needs, standing at `position`.
pub fn monster(position: Vec3) -> impl Bundle {
    (
        Name::new("Monster"),
        Monster,
        Transform::from_translation(position),
        UnitAppearance {
            color: MONSTER_COLOR,
            size: Vec2::new(MONSTER_RADIUS * 2.0, MONSTER_HEIGHT),
            shadow_radius: MONSTER_RADIUS,
        },
        Collider {
            radius: MONSTER_RADIUS,
            height: MONSTER_HEIGHT,
        },
        Side::Monster,
        Health(MONSTER_HEALTH),
        KnockbackPower(MONSTER_KNOCKBACK),
        Velocity::default(),
    )
}

pub struct MonstersPlugin;

impl Plugin for MonstersPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(Update, walk_to_castle.in_set(GameSystems::Steer));
    }
}

/// Points every monster at the castle. Monsters that reach the castle wall stop there.
/// Hitting the castle comes with task 0005.
fn walk_to_castle(mut monsters: Query<(&Transform, &Collider, &mut Velocity), With<Monster>>) {
    for (transform, collider, mut velocity) in &mut monsters {
        let to_castle = -transform.translation.with_y(0.0);
        let distance = to_castle.length();
        velocity.0 = if distance <= CASTLE_RADIUS + collider.radius {
            Vec3::ZERO
        } else {
            to_castle / distance * MONSTER_SPEED
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::MovementPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, MovementPlugin, MonstersPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app
    }

    #[test]
    fn monsters_walk_toward_the_castle() {
        let mut app = app();
        let start = Vec3::new(6.0, 0.0, -8.0);
        let monster = app.world_mut().spawn(monster(start)).id();

        for _ in 0..10 {
            app.update();
        }

        let position = app.world().get::<Transform>(monster).unwrap().translation;
        assert!(position.length() < start.length(), "got closer");
        // It walked in a straight line toward the center.
        assert!(position.normalize().abs_diff_eq(start.normalize(), 1e-4));
        assert_eq!(position.y, 0.0);
    }

    #[test]
    fn monsters_stop_at_the_castle_wall() {
        let mut app = app();
        let monster = app
            .world_mut()
            .spawn(monster(Vec3::new(CASTLE_RADIUS + 2.0, 0.0, 0.0)))
            .id();

        for _ in 0..100 {
            app.update();
        }

        let distance = app
            .world()
            .get::<Transform>(monster)
            .unwrap()
            .translation
            .length();
        assert!(distance >= CASTLE_RADIUS + MONSTER_RADIUS - MONSTER_SPEED * 0.1);
        assert!(distance <= CASTLE_RADIUS + MONSTER_RADIUS);
    }
}
