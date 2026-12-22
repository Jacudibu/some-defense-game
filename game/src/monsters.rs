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

/// Points every monster at the castle in the center. Running into it is handled by
/// [`crate::castle`].
fn walk_to_castle(mut monsters: Query<(&Transform, &MonsterKind, &mut Velocity), With<Monster>>) {
    for (transform, kind, mut velocity) in &mut monsters {
        let speed = kind.definition().speed;
        velocity.0 = -transform.translation.with_y(0.0).normalize_or_zero() * speed;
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
    fn monsters_walk_at_the_same_speed_everywhere() {
        let mut app = app();
        let speeds = [5.0, 20.0, 30.0, 70.0].map(|distance| {
            let monster = monster(MonsterKind::GreenSlime, Vec3::X * distance);
            let monster = app.world_mut().spawn(monster).id();
            app.update();
            app.world().get::<Velocity>(monster).unwrap().length()
        });
        let expected = MonsterKind::GreenSlime.definition().speed;
        for speed in speeds {
            assert!((speed - expected).abs() < 1e-4, "{speed}");
        }
    }
}
