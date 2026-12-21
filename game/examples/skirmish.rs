//! Knights chase the monsters that the waves send toward the castle, to check collisions,
//! knockback, recovery and hit flashes by eye. The knights' steering here is a throwaway
//! stand-in for the real knight behavior (task 0007).
//!
//! Run with `cargo run --example skirmish`.

use std::time::Duration;

use bevy::prelude::*;
use castle_defenders::{
    GamePlugin,
    billboard::UnitAppearance,
    castle::CASTLE_RADIUS,
    collision::{Collider, Side},
    combat::{Damage, KnockbackPower, Recovering, RecoveryTime},
    monsters::Monster,
    movement::Velocity,
};

const KNIGHT_SPEED: f32 = 4.0;

#[derive(Component)]
struct Knight;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GamePlugin)
        .add_systems(Startup, spawn_knights)
        .add_systems(Update, steer_knights)
        .run();
}

fn spawn_knights(mut commands: Commands) {
    for i in 0..6 {
        let angle = i as f32 / 6.0 * std::f32::consts::TAU;
        let position = Vec3::new(angle.cos(), 0.0, angle.sin()) * (CASTLE_RADIUS + 2.0);
        commands.spawn((
            Name::new("Knight"),
            Knight,
            Transform::from_translation(position),
            UnitAppearance {
                color: Color::srgb(0.25, 0.45, 0.95),
                size: Vec2::new(1.0, 1.6),
                shadow_radius: 0.5,
            },
            Collider {
                radius: 0.5,
                height: 1.6,
            },
            Side::Player,
            Damage(1.0),
            KnockbackPower(2.5),
            RecoveryTime(Duration::from_millis(600)),
            Velocity::default(),
        ));
    }
}

fn steer_knights(
    mut knights: Query<(&Transform, &mut Velocity), (With<Knight>, Without<Recovering>)>,
    monsters: Query<&Transform, With<Monster>>,
) {
    for (transform, mut velocity) in &mut knights {
        let nearest = monsters.iter().min_by(|a, b| {
            let da = a.translation.distance_squared(transform.translation);
            let db = b.translation.distance_squared(transform.translation);
            da.total_cmp(&db)
        });
        velocity.0 = match nearest {
            Some(monster) => {
                (monster.translation - transform.translation)
                    .with_y(0.0)
                    .normalize_or_zero()
                    * KNIGHT_SPEED
            }
            None => Vec3::ZERO,
        };
    }
}
