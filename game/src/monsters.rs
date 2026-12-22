//! Monsters: they walk straight toward the castle (see `docs/gdd/vision.md`). Every monster
//! has a [`MonsterKind`], whose definition in [`monster_kinds`](crate::monster_kinds) sets
//! its stats and look. The behavior here is the same for every kind.

use bevy::prelude::*;

use crate::{
    GameSystems, RunScoped, Unit,
    billboard::UnitAppearance,
    collision::{Collider, Side},
    combat::{Health, KnockbackPower, MaxHealth},
    configure_game_systems,
    monster_kinds::MonsterKind,
    movement::Velocity,
};

/// Farther away from the castle than this, monsters hurry, in world units. That's about where
/// they appear in the first tier. It keeps waves from piling up when the view gets bigger.
pub const HURRY_DISTANCE: f32 = 22.0;
/// How much faster monsters walk while they hurry.
pub const HURRY_FACTOR: f32 = 2.0;

/// Marks a monster.
#[derive(Component, Debug, Default)]
pub struct Monster;

/// Everything a monster of `kind` needs, standing at `position`.
pub fn monster(kind: MonsterKind, position: Vec3) -> impl Bundle {
    let definition = kind.definition();
    (
        Name::new(definition.name),
        Unit,
        Monster,
        kind,
        RunScoped,
        Transform::from_translation(position),
        UnitAppearance {
            sprite: Some(definition.sprite),
            color: definition.color,
            // Slime sprites are square, and the slime fills their full width.
            size: Vec2::splat(definition.height),
            shadow_radius: definition.height / 2.0,
        },
        Collider {
            radius: definition.radius,
            height: definition.height,
        },
        Side::Monster,
        Health(definition.health),
        MaxHealth(definition.health),
        KnockbackPower(definition.knockback),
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

/// How fast a monster of `kind` walks at `distance` from the center of the castle.
pub fn walking_speed(kind: MonsterKind, distance: f32) -> f32 {
    let speed = kind.definition().speed;
    if distance > HURRY_DISTANCE {
        speed * HURRY_FACTOR
    } else {
        speed
    }
}

/// Points every monster at the castle in the center. Running into it is handled by
/// [`crate::castle`].
fn walk_to_castle(mut monsters: Query<(&Transform, &MonsterKind, &mut Velocity), With<Monster>>) {
    for (transform, kind, mut velocity) in &mut monsters {
        let position = transform.translation.with_y(0.0);
        let speed = walking_speed(*kind, position.length());
        velocity.0 = -position.normalize_or_zero() * speed;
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
        let monster = app
            .world_mut()
            .spawn(monster(MonsterKind::GreenSlime, start))
            .id();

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
    fn monsters_dont_take_much_longer_in_bigger_views() {
        // How long the way from the side of a 16:9 view takes.
        let arrival = |view_height: f32| {
            let mut distance = view_height * 16.0 / 9.0 / 2.0;
            let mut seconds = 0.0;
            while distance > 4.0 {
                distance -= walking_speed(MonsterKind::GreenSlime, distance) * 0.1;
                seconds += 0.1;
            }
            seconds
        };
        let [first, last] = [crate::tiers::RITUAL_CIRCLE, crate::tiers::CASTLE]
            .map(|tier| arrival(tier.view_height));
        assert!(
            last < first * 1.5,
            "{first} s in the first tier, {last} s in the last"
        );
    }
}
