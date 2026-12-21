//! Movement on the ground plane.
//!
//! The game takes place on the XZ plane (see ADR 0004). A unit's [`Transform`] is its position
//! in the world. Units on the ground keep Y at 0, and projectiles or flying units may use Y
//! for their height. Rendering lives on child entities
//! (see [`crate::billboard`]), so gameplay code only ever touches the unit entity itself.

use bevy::prelude::*;

/// Speed and direction in world units per second. For units on the ground, `y` is 0.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Deref, DerefMut)]
pub struct Velocity(pub Vec3);

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_velocity);
    }
}

fn apply_velocity(time: Res<Time>, mut units: Query<(&mut Transform, &Velocity)>) {
    let delta = time.delta_secs();
    for (mut transform, velocity) in &mut units {
        transform.translation += velocity.0 * delta;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    #[test]
    fn velocity_moves_units_on_the_ground_plane() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, MovementPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        let unit = app
            .world_mut()
            .spawn((
                Transform::from_xyz(1.0, 0.0, 2.0),
                Velocity(Vec3::new(3.0, 0.0, -4.0)),
            ))
            .id();

        for _ in 0..5 {
            app.update();
        }

        let elapsed = app.world().resource::<Time>().elapsed_secs();
        assert!(elapsed > 0.0);
        let translation = app.world().get::<Transform>(unit).unwrap().translation;
        let expected = Vec3::new(1.0 + 3.0 * elapsed, 0.0, 2.0 - 4.0 * elapsed);
        assert!(
            translation.abs_diff_eq(expected, 1e-4),
            "{translation} != {expected}"
        );
    }

    #[test]
    fn units_without_velocity_stay_put() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, MovementPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        let unit = app
            .world_mut()
            .spawn(Transform::from_xyz(1.0, 0.0, 2.0))
            .id();

        app.update();
        app.update();

        let translation = app.world().get::<Transform>(unit).unwrap().translation;
        assert_eq!(translation, Vec3::new(1.0, 0.0, 2.0));
    }
}
