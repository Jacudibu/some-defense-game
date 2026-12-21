//! Knights chase monsters that walk toward the castle, to check collisions, knockback,
//! recovery and hit flashes by eye. Steering and spawning here are throwaway stand-ins for
//! the real monster, wave and knight behavior.
//!
//! Run with `cargo run --example skirmish`.

use std::time::Duration;

use bevy::prelude::*;
use castle_defenders::{
    GamePlugin,
    billboard::UnitAppearance,
    collision::{Collider, Side},
    combat::{Damage, Health, KnockbackPower, Recovering, RecoveryTime},
    movement::Velocity,
    scene::CASTLE_RADIUS,
};

const KNIGHT_SPEED: f32 = 4.0;
const MONSTER_SPEED: f32 = 1.5;
const MONSTER_SPAWN_DISTANCE: f32 = 22.0;

#[derive(Component)]
struct Knight;

#[derive(Component)]
struct Monster;

#[derive(Resource)]
struct SpawnTimer(Timer);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(GamePlugin)
        .insert_resource(SpawnTimer(Timer::from_seconds(0.4, TimerMode::Repeating)))
        .add_systems(Startup, spawn_knights)
        .add_systems(
            Update,
            (
                spawn_monsters,
                steer_monsters,
                steer_knights,
                remove_monsters_at_castle,
            ),
        )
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

fn spawn_monsters(mut commands: Commands, time: Res<Time>, mut timer: ResMut<SpawnTimer>) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    let angle = time.elapsed_secs() * 2.39;
    let position = Vec3::new(angle.cos(), 0.0, angle.sin()) * MONSTER_SPAWN_DISTANCE;
    commands.spawn((
        Name::new("Monster"),
        Monster,
        Transform::from_translation(position),
        UnitAppearance {
            color: Color::srgb(0.85, 0.25, 0.20),
            size: Vec2::new(0.9, 1.2),
            shadow_radius: 0.45,
        },
        Collider {
            radius: 0.45,
            height: 1.2,
        },
        Side::Monster,
        Health(3.0),
        KnockbackPower(0.8),
        Velocity::default(),
    ));
}

fn steer_monsters(mut monsters: Query<(&Transform, &mut Velocity), With<Monster>>) {
    for (transform, mut velocity) in &mut monsters {
        velocity.0 = -transform.translation.with_y(0.0).normalize_or_zero() * MONSTER_SPEED;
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

/// Stands in for castle damage (task 0005): monsters that reach the castle just vanish.
fn remove_monsters_at_castle(
    mut commands: Commands,
    monsters: Query<(Entity, &Transform), With<Monster>>,
) {
    for (monster, transform) in &monsters {
        if transform.translation.length() < CASTLE_RADIUS {
            commands.entity(monster).despawn();
        }
    }
}
