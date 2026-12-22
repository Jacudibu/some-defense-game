//! Monsters: they walk straight toward the castle (see `docs/gdd/vision.md`).

use bevy::prelude::*;

use crate::{
    GameSystems, RunScoped, Unit,
    billboard::UnitAppearance,
    collision::{Collider, Side},
    combat::{Health, KnockbackPower},
    configure_game_systems,
    movement::Velocity,
};

/// Walking speed, in world units per second.
pub const MONSTER_SPEED: f32 = 1.5;
pub const MONSTER_HEALTH: f32 = 3.0;
/// How far a monster pushes whatever it runs into, in world units.
pub const MONSTER_KNOCKBACK: f32 = 0.8;
pub const MONSTER_RADIUS: f32 = 0.45;
pub const MONSTER_HEIGHT: f32 = 1.2;
const MONSTER_COLOR: Color = Color::srgb(0.35, 0.75, 0.25);
const MONSTER_SPRITE: &str = "sprites/monster.png";

/// Marks a monster.
#[derive(Component, Debug, Default)]
pub struct Monster;

/// Everything a monster needs, standing at `position`.
pub fn monster(position: Vec3) -> impl Bundle {
    (
        Name::new("Monster"),
        Unit,
        Monster,
        RunScoped,
        Transform::from_translation(position),
        UnitAppearance {
            sprite: Some(MONSTER_SPRITE),
            color: MONSTER_COLOR,
            // The sprite is square.
            size: Vec2::splat(MONSTER_HEIGHT),
            // The monster fills its sprite's full width.
            shadow_radius: MONSTER_HEIGHT / 2.0,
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

/// Points every monster at the castle in the center. Running into it is handled by
/// [`crate::castle`].
fn walk_to_castle(mut monsters: Query<(&Transform, &mut Velocity), With<Monster>>) {
    for (transform, mut velocity) in &mut monsters {
        velocity.0 = -transform.translation.with_y(0.0).normalize_or_zero() * MONSTER_SPEED;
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
}
