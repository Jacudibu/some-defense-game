//! The player character (see `docs/gdd/economy.md`): steered with WASD, it fights exactly
//! like a ghoul and picks up souls.

use std::time::Duration;

use bevy::prelude::*;

use crate::{
    GameState, GameSystems, RunScoped, Unit,
    billboard::UnitAppearance,
    collision::{Collider, Side},
    combat::{Damage, Kills, KnockbackPower, RecoveryTime},
    configure_game_systems,
    game_over::clear_last_run,
    movement::Velocity,
    scene::{MainCamera, ground_depth, visible_ground_half_size},
    shop::Purchases,
    tiers::CASTLE,
    upgrades::{Upgrade, level, speed_factor},
};

/// Walking speed, in world units per second.
pub const PLAYER_SPEED: f32 = 6.0;
/// Each level of the speed upgrade adds this much of the base speed.
pub const PLAYER_SPEED_PER_LEVEL: f32 = 0.1;
pub const PLAYER_RADIUS: f32 = 0.5;
pub const PLAYER_HEIGHT: f32 = 1.7;
pub const PLAYER_DAMAGE: f32 = 2.0;
/// How far the player character pushes monsters, in world units.
pub const PLAYER_KNOCKBACK: f32 = 2.5;
pub const PLAYER_RECOVERY: Duration = Duration::from_millis(600);
const PLAYER_COLOR: Color = Color::srgb(0.50, 0.20, 0.70);
/// Where each run starts: in front of the castle, on the side facing the camera.
/// It's outside of every tier.
const START_POSITION: Vec3 = Vec3::new(0.0, 0.0, CASTLE.radius + 1.5);
/// How far from the center the player character can walk when the view is unknown, such as in
/// tests without a camera.
const MAX_DISTANCE: f32 = 39.0;

/// Marks the player character.
#[derive(Component, Debug, Default)]
pub struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(
            OnEnter(GameState::Playing),
            spawn_player.after(clear_last_run),
        )
        .add_systems(Update, steer_with_keyboard.in_set(GameSystems::Steer))
        .add_systems(
            Update,
            stay_on_screen
                .after(GameSystems::Move)
                .before(GameSystems::DetectCollisions),
        );
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Name::new("Player"),
        Unit,
        Player,
        RunScoped,
        Transform::from_translation(START_POSITION),
        UnitAppearance {
            sprite: None,
            color: PLAYER_COLOR,
            size: Vec2::new(PLAYER_RADIUS * 2.0, PLAYER_HEIGHT),
            shadow_radius: PLAYER_RADIUS,
        },
        Collider {
            radius: PLAYER_RADIUS,
            height: PLAYER_HEIGHT,
        },
        Side::Player,
        Damage(PLAYER_DAMAGE),
        Kills::default(),
        KnockbackPower(PLAYER_KNOCKBACK),
        RecoveryTime(PLAYER_RECOVERY),
        Velocity::default(),
    ));
}

/// How fast the player character walks, with the current upgrades.
pub fn player_speed(purchases: Option<&Purchases>) -> f32 {
    PLAYER_SPEED
        * speed_factor(
            level(purchases, Upgrade::PlayerSpeed),
            PLAYER_SPEED_PER_LEVEL,
        )
}

/// Sets the player character's velocity from WASD. The camera looks north, so W walks away
/// from the camera (toward -Z) and D walks to the right (toward +X).
fn steer_with_keyboard(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut players: Query<&mut Velocity, With<Player>>,
    purchases: Option<Res<Purchases>>,
) {
    let speed = player_speed(purchases.as_deref());
    let Some(keys) = keys else {
        return;
    };
    let mut direction = Vec3::ZERO;
    for (key, step) in [
        (KeyCode::KeyW, Vec3::NEG_Z),
        (KeyCode::KeyS, Vec3::Z),
        (KeyCode::KeyA, Vec3::NEG_X),
        (KeyCode::KeyD, Vec3::X),
    ] {
        if keys.pressed(key) {
            direction += step;
        }
    }
    for mut velocity in &mut players {
        velocity.0 = direction.normalize_or_zero() * speed;
    }
}

/// Keeps the whole player character in view, whether it walks or gets knocked back.
fn stay_on_screen(
    mut players: Query<(&mut Transform, &Collider), With<Player>>,
    cameras: Query<&Projection, With<MainCamera>>,
) {
    let view = cameras.single().ok().and_then(visible_ground_half_size);
    for (mut transform, collider) in &mut players {
        let position = transform.translation;
        let allowed = match view {
            Some(half_size) => {
                let side = half_size.x - collider.radius;
                // Its feet are at its position, so it needs more room at the top.
                let top = half_size.y - ground_depth(collider.height);
                let bottom = half_size.y - collider.radius;
                Vec3::new(
                    position.x.clamp(-side, side),
                    position.y,
                    position.z.clamp(-top, bottom),
                )
            }
            None => position.clamp_length_max(MAX_DISTANCE),
        };
        if allowed != position {
            transform.translation = allowed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monster_kinds::{GREEN_SLIME, MonsterKind};
    use crate::{
        collision::CollisionPlugin,
        combat::{CombatPlugin, Health},
        game_over::GameOverPlugin,
        monsters::monster,
        movement::MovementPlugin,
        random::GameRng,
        waves::WavesPlugin,
    };
    use bevy::time::TimeUpdateStrategy;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(1))
            .add_plugins((MinimalPlugins, MovementPlugin, PlayerPlugin))
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app.update();
        app
    }

    fn player(app: &mut App) -> Entity {
        app.world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    fn position(app: &App, entity: Entity) -> Vec3 {
        app.world().get::<Transform>(entity).unwrap().translation
    }

    /// Holds `keys` for a few frames and returns how far the player character moved.
    fn walk(app: &mut App, keys: &[KeyCode]) -> Vec3 {
        let player = player(app);
        let start = position(app, player);
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for &key in keys {
            input.press(key);
        }
        for _ in 0..5 {
            app.update();
        }
        position(app, player) - start
    }

    #[test]
    fn a_run_starts_with_the_player_at_the_castle_gate() {
        let mut app = app();
        let player = player(&mut app);
        assert_eq!(position(&app, player), START_POSITION);
    }

    #[test]
    fn wasd_moves_the_player_on_the_ground() {
        for (key, expected) in [
            (KeyCode::KeyW, Vec3::NEG_Z),
            (KeyCode::KeyS, Vec3::Z),
            (KeyCode::KeyA, Vec3::NEG_X),
            (KeyCode::KeyD, Vec3::X),
        ] {
            let mut app = app();
            let moved = walk(&mut app, &[key]);
            assert!(
                moved.normalize().abs_diff_eq(expected, 1e-5),
                "{key:?} moved {moved}"
            );
        }
    }

    #[test]
    fn diagonal_movement_is_not_faster() {
        let straight = walk(&mut app(), &[KeyCode::KeyD]).length();
        let diagonal = walk(&mut app(), &[KeyCode::KeyD, KeyCode::KeyW]).length();
        assert!((straight - diagonal).abs() < 1e-4);
    }

    #[test]
    fn the_player_stands_still_without_input() {
        let mut app = app();
        assert_eq!(walk(&mut app, &[]), Vec3::ZERO);
    }

    #[test]
    fn the_player_cant_leave_the_view() {
        // Zoomed in, then zoomed out.
        for size in [Vec2::new(40.0, 30.0), Vec2::new(64.0, 48.0)] {
            let mut app = app();
            let projection = Projection::from(OrthographicProjection {
                area: Rect::from_center_size(Vec2::ZERO, size),
                ..OrthographicProjection::default_3d()
            });
            let half_size = visible_ground_half_size(&projection).unwrap();
            app.world_mut().spawn((MainCamera, projection));
            let player = player(&mut app);
            for (key, edge) in [
                (KeyCode::KeyD, half_size.x),
                (KeyCode::KeyA, half_size.x),
                (KeyCode::KeyS, half_size.y),
                (KeyCode::KeyW, half_size.y),
            ] {
                app.world_mut()
                    .get_mut::<Transform>(player)
                    .unwrap()
                    .translation = Vec3::ZERO;
                for _ in 0..20 {
                    walk(&mut app, &[key]);
                }
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .reset_all();
                let distance = position(&app, player).length();
                assert!(distance < edge, "{key:?} left the view");
                assert!(distance > edge - 3.0, "{key:?} stopped too early");
            }
        }
    }

    #[test]
    fn the_player_cant_leave_the_ground_without_a_camera() {
        let mut app = app();
        let player = player(&mut app);
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation = Vec3::new(0.0, 0.0, MAX_DISTANCE - 0.1);
        walk(&mut app, &[KeyCode::KeyS]);
        assert!(position(&app, player).length() <= MAX_DISTANCE + 1e-4);
    }

    #[test]
    fn the_player_fights_like_a_ghoul() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let player = player(&mut app);
        let monster = app
            .world_mut()
            .spawn(monster(
                MonsterKind::GreenSlime,
                START_POSITION + Vec3::new(0.5, 0.0, 0.0),
            ))
            .id();

        app.update();

        assert!(app.world().get::<Health>(monster).unwrap().0 < GREEN_SLIME.health);
        assert!(
            app.world()
                .get::<crate::combat::Recovering>(player)
                .is_some()
        );
    }

    #[test]
    fn a_new_run_puts_the_player_back_at_the_gate() {
        let mut app = app();
        app.add_plugins((WavesPlugin, GameOverPlugin));
        walk(&mut app, &[KeyCode::KeyD]);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release_all();

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        let player = player(&mut app);
        assert_eq!(position(&app, player), START_POSITION);
    }

    #[test]
    fn speed_upgrades_make_the_player_faster() {
        let base = walk(&mut app(), &[KeyCode::KeyD]).length();

        let mut app = app();
        let mut purchases = Purchases::default();
        purchases.set_bought(Upgrade::PlayerSpeed, 2);
        app.insert_resource(purchases);
        let upgraded = walk(&mut app, &[KeyCode::KeyD]).length();

        assert!((upgraded / base - 1.2).abs() < 1e-3, "{base} {upgraded}");
    }
}
