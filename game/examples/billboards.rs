//! Spawns a few placeholder units of different colors and sizes, some of them moving,
//! to check billboards and shadows by eye.
//!
//! Run with `cargo run --example billboards`.

use bevy::prelude::*;
use castle_defenders::{GamePlugin, billboard::UnitAppearance, movement::Velocity};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GamePlugin)
        .add_systems(Startup, spawn_units)
        .add_systems(Update, turn_around_at_edges)
        .run();
}

fn spawn_units(mut commands: Commands) {
    let colors = [
        Color::srgb(0.85, 0.20, 0.20),
        Color::srgb(0.20, 0.45, 0.90),
        Color::srgb(0.95, 0.80, 0.20),
        Color::srgb(0.60, 0.25, 0.80),
    ];
    for i in 0..24 {
        let angle = i as f32 / 24.0 * std::f32::consts::TAU;
        let distance = 8.0 + (i % 3) as f32 * 3.0;
        let position = Vec2::from_angle(angle) * distance;
        let height = 1.2 + (i % 4) as f32 * 0.3;
        commands.spawn((
            Transform::from_xyz(position.x, 0.0, position.y),
            UnitAppearance {
                color: colors[i % colors.len()],
                size: Vec2::new(height * 0.7, height),
                shadow_radius: height * 0.35,
            },
            Velocity(Vec2::from_angle(angle + 1.0) * 2.0),
        ));
    }
}

fn turn_around_at_edges(mut units: Query<(&Transform, &mut Velocity)>) {
    for (transform, mut velocity) in &mut units {
        if transform.translation.xz().length() > 16.0
            && transform.translation.xz().dot(velocity.0) > 0.0
        {
            velocity.0 = -velocity.0;
        }
    }
}
