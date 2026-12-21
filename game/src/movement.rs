//! Movement on the ground plane.
//!
//! The game takes place on the XZ plane (see ADR 0004). A unit's [`Transform`] is its position
//! in the world. Units on the ground keep Y at 0, and projectiles or flying units may use Y
//! for their height. Rendering lives on child entities (see [`crate::billboard`]), so gameplay
//! code only ever touches the unit entity itself.
//!
//! A unit moves for two reasons, which are kept apart:
//! - its [`Velocity`], which is where it wants to go,
//! - its [`Knockback`], which is how hard it was pushed and fades out on its own.

use bevy::prelude::*;

use crate::{GameSystems, combat::Recovering, configure_game_systems};

/// Speed and direction in world units per second. For units on the ground, `y` is 0.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Deref, DerefMut)]
pub struct Velocity(pub Vec3);

/// How fast knockback fades out. Higher values make knockback shorter and snappier
/// without changing how far it pushes.
pub const KNOCKBACK_DAMPING: f32 = 10.0;

/// The speed at which a unit is being pushed. It fades out over time.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Knockback(pub Vec3);

impl Knockback {
    /// Pushes the unit `distance` world units in `direction` (a unit vector), on top of any
    /// knockback it already has. The push plays out over a short time.
    pub fn push(&mut self, direction: Vec3, distance: f32) {
        self.0 += direction * distance * KNOCKBACK_DAMPING;
    }
}

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(
            Update,
            (apply_velocity, apply_knockback).in_set(GameSystems::Move),
        );
    }
}

/// Moves units along their velocity. Recovering units don't move on their own.
fn apply_velocity(
    time: Res<Time>,
    mut units: Query<(&mut Transform, &Velocity), Without<Recovering>>,
) {
    let delta = time.delta_secs();
    for (mut transform, velocity) in &mut units {
        transform.translation += velocity.0 * delta;
    }
}

/// Moves units along their knockback and lets it fade out.
///
/// The knockback speed decays exponentially. Integrating it exactly over each frame means a
/// push covers the same total distance no matter the frame rate.
fn apply_knockback(time: Res<Time>, mut units: Query<(&mut Transform, &mut Knockback)>) {
    let decay = (-KNOCKBACK_DAMPING * time.delta_secs()).exp();
    for (mut transform, mut knockback) in &mut units {
        if knockback.0 == Vec3::ZERO {
            continue;
        }
        transform.translation += knockback.0 * (1.0 - decay) / KNOCKBACK_DAMPING;
        knockback.0 *= decay;
        if knockback.0.length_squared() < 1e-6 {
            knockback.0 = Vec3::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, MovementPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app
    }

    #[test]
    fn velocity_moves_units_on_the_ground_plane() {
        let mut app = app();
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
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn(Transform::from_xyz(1.0, 0.0, 2.0))
            .id();

        app.update();
        app.update();

        let translation = app.world().get::<Transform>(unit).unwrap().translation;
        assert_eq!(translation, Vec3::new(1.0, 0.0, 2.0));
    }

    #[test]
    fn recovering_units_ignore_their_velocity() {
        let mut app = app();
        let unit = app
            .world_mut()
            .spawn((
                Transform::default(),
                Velocity(Vec3::X),
                Recovering::for_duration(Duration::from_secs(10)),
            ))
            .id();

        app.update();
        app.update();

        assert_eq!(
            app.world().get::<Transform>(unit).unwrap().translation,
            Vec3::ZERO
        );
    }

    #[test]
    fn knockback_pushes_the_given_distance_and_fades_out() {
        let mut app = app();
        let mut knockback = Knockback::default();
        knockback.push(Vec3::Z, 2.0);
        let unit = app
            .world_mut()
            .spawn((Transform::default(), knockback))
            .id();

        for _ in 0..50 {
            app.update();
        }

        let translation = app.world().get::<Transform>(unit).unwrap().translation;
        assert!(
            translation.abs_diff_eq(Vec3::new(0.0, 0.0, 2.0), 1e-3),
            "{translation}"
        );
        assert_eq!(app.world().get::<Knockback>(unit).unwrap().0, Vec3::ZERO);
    }
}
