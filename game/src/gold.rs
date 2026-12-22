//! Gold (see `docs/gdd/economy.md`): monsters drop a coin where they die, coins stay until
//! someone picks them up, and the player character's pickups count immediately.
//!
//! The player character reaches a little beyond its own size for coins, and with the magnet
//! upgrade, coins nearby fly toward it.

use bevy::prelude::*;

use crate::{
    GameState, GameSystems, RunScoped,
    billboard::UnitAppearance,
    combat::MonsterKilled,
    configure_game_systems,
    player::Player,
    shop::Purchases,
    upgrades::{Upgrade, level},
};

/// Gold each coin is worth.
pub const COIN_VALUE: u32 = 1;
pub const COIN_RADIUS: f32 = 0.25;
/// How far beyond its own size the player character picks up coins.
pub const PICKUP_REACH: f32 = 0.3;
/// Each level of the magnet upgrade pulls coins in from this much farther away. Without the
/// upgrade, there's no magnet.
pub const MAGNET_RANGE_PER_LEVEL: f32 = 1.5;
/// How fast pulled coins fly, in world units per second. Faster than the player character
/// walks, so they catch up.
pub const MAGNET_PULL_SPEED: f32 = 12.0;
const COIN_COLOR: Color = Color::srgb(1.0, 0.80, 0.15);
const COIN_SPRITE: &str = "sprites/coin.png";

/// The player's gold.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Gold(pub u32);

/// A coin lying on the ground, waiting to be picked up.
#[derive(Component, Debug, Default)]
pub struct Coin;

/// The player character picked up a coin.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoinCollected;

/// Marks the on-screen gold counter.
#[derive(Component)]
pub struct GoldText;

pub struct GoldPlugin;

impl Plugin for GoldPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<MonsterKilled>()
            .add_message::<CoinCollected>()
            .init_resource::<Gold>()
            .add_systems(Startup, spawn_gold_text)
            .add_systems(OnEnter(GameState::Playing), reset_gold)
            .add_systems(
                Update,
                (
                    drop_coins.in_set(GameSystems::Spawn),
                    (pull_coins, pick_up_coins)
                        .chain()
                        .after(GameSystems::Move)
                        .before(GameSystems::Feedback),
                    update_gold_text.after(GameSystems::Feedback),
                ),
            );
    }
}

pub fn coin(position: Vec3) -> impl Bundle {
    (
        Name::new("Coin"),
        Coin,
        RunScoped,
        Transform::from_translation(position.with_y(0.0)),
        UnitAppearance {
            sprite: Some(COIN_SPRITE),
            color: COIN_COLOR,
            size: Vec2::splat(COIN_RADIUS * 2.0),
            // The coin is 30 of its sprite's 64 pixels wide.
            shadow_radius: COIN_RADIUS * 30.0 / 64.0,
        },
    )
}

fn reset_gold(mut gold: ResMut<Gold>) {
    *gold = Gold::default();
}

fn drop_coins(mut commands: Commands, mut killed: MessageReader<MonsterKilled>) {
    for kill in killed.read() {
        commands.spawn(coin(kill.position));
    }
}

/// The player character picks up every coin it touches.
pub fn pick_up_coins(
    mut commands: Commands,
    mut gold: ResMut<Gold>,
    players: Query<(&Transform, &crate::collision::Collider), With<Player>>,
    coins: Query<(Entity, &Transform), With<Coin>>,
    mut collected: MessageWriter<CoinCollected>,
) {
    for (player, collider) in &players {
        let reach = collider.radius + COIN_RADIUS + PICKUP_REACH;
        for (coin, transform) in &coins {
            let distance = (transform.translation - player.translation).with_y(0.0);
            if distance.length_squared() < reach * reach {
                commands.entity(coin).despawn();
                gold.0 += COIN_VALUE;
                collected.write(CoinCollected);
            }
        }
    }
}

/// How far the magnet pulls coins at `level`.
pub fn magnet_range(level: u32) -> f32 {
    level as f32 * MAGNET_RANGE_PER_LEVEL
}

/// Pulls coins within the magnet's range toward the player character.
fn pull_coins(
    time: Res<Time>,
    purchases: Option<Res<Purchases>>,
    players: Query<&Transform, (With<Player>, Without<Coin>)>,
    mut coins: Query<&mut Transform, With<Coin>>,
) {
    let range = magnet_range(level(purchases.as_deref(), Upgrade::PlayerMagnet));
    if range <= 0.0 {
        return;
    }
    let step = MAGNET_PULL_SPEED * time.delta_secs();
    for player in &players {
        let target = player.translation.with_y(0.0);
        for mut coin in &mut coins {
            let offset = target - coin.translation;
            let distance = offset.length();
            if distance < range {
                coin.translation += offset.normalize_or_zero() * step.min(distance);
            }
        }
    }
}

fn spawn_gold_text(mut commands: Commands) {
    commands.spawn((
        Name::new("Gold text"),
        GoldText,
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            right: Val::Px(12.0),
            ..default()
        },
    ));
}

fn update_gold_text(gold: Res<Gold>, mut texts: Query<&mut Text, With<GoldText>>) {
    if !gold.is_changed() {
        return;
    }
    for mut text in &mut texts {
        text.0 = format!("Gold: {}", gold.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        collision::Collider, game_over::GameOverPlugin, random::GameRng, waves::WavesPlugin,
    };
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(1))
            .add_plugins((MinimalPlugins, GoldPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app.update();
        app
    }

    fn coins(app: &mut App) -> Vec<Vec3> {
        app.world_mut()
            .query_filtered::<&Transform, With<Coin>>()
            .iter(app.world())
            .map(|transform| transform.translation)
            .collect()
    }

    fn kill_monster_at(app: &mut App, position: Vec3) {
        app.world_mut().write_message(MonsterKilled { position });
        app.update();
    }

    fn spawn_player_at(app: &mut App, position: Vec3) {
        app.world_mut().spawn((
            Player,
            Transform::from_translation(position),
            Collider {
                radius: 0.5,
                height: 1.7,
            },
        ));
    }

    #[test]
    fn a_dead_monster_leaves_a_coin() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);

        kill_monster_at(&mut app, position);

        assert_eq!(coins(&mut app), vec![position]);
    }

    #[test]
    fn coins_never_disappear_on_their_own() {
        let mut app = app();
        kill_monster_at(&mut app, Vec3::new(3.0, 0.0, -2.0));

        for _ in 0..600 {
            app.update();
        }

        assert_eq!(coins(&mut app).len(), 1);
    }

    #[test]
    fn touching_a_coin_removes_it_and_increases_gold() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);
        kill_monster_at(&mut app, position);
        kill_monster_at(&mut app, Vec3::new(-10.0, 0.0, 10.0));

        spawn_player_at(&mut app, position + Vec3::new(0.3, 0.0, 0.0));
        app.update();

        assert_eq!(*app.world().resource::<Gold>(), Gold(COIN_VALUE));
        assert_eq!(
            app.world()
                .resource::<Messages<CoinCollected>>()
                .iter_current_update_messages()
                .count(),
            1,
            "reported for sound"
        );
        assert_eq!(coins(&mut app), vec![Vec3::new(-10.0, 0.0, 10.0)]);
    }

    #[test]
    fn the_gold_counter_shows_the_gold() {
        let mut app = app();
        app.world_mut().resource_mut::<Gold>().0 = 42;

        app.update();

        let text = app
            .world_mut()
            .query_filtered::<&Text, With<GoldText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(text, "Gold: 42");
    }

    #[test]
    fn a_new_run_starts_without_gold_or_coins() {
        let mut app = app();
        app.add_plugins((WavesPlugin, GameOverPlugin));
        kill_monster_at(&mut app, Vec3::ZERO);
        app.world_mut().resource_mut::<Gold>().0 = 7;

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert_eq!(*app.world().resource::<Gold>(), Gold(0));
        assert!(coins(&mut app).is_empty());
    }

    fn set_magnet(app: &mut App, level: u32) {
        let mut purchases = Purchases::default();
        purchases.set_bought(Upgrade::PlayerMagnet, level);
        app.insert_resource(purchases);
    }

    #[test]
    fn the_player_reaches_a_little_beyond_its_size_for_coins() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);
        kill_monster_at(&mut app, position);

        // Just out of touch, but within reach.
        let touching = 0.5 + COIN_RADIUS;
        spawn_player_at(
            &mut app,
            position + Vec3::X * (touching + PICKUP_REACH / 2.0),
        );
        app.update();

        assert_eq!(*app.world().resource::<Gold>(), Gold(COIN_VALUE));
    }

    #[test]
    fn without_the_magnet_coins_stay_put() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, 0.0);
        kill_monster_at(&mut app, position);
        spawn_player_at(&mut app, Vec3::new(1.0, 0.0, 0.0));
        app.update();

        assert_eq!(coins(&mut app), vec![position]);
    }

    #[test]
    fn the_magnet_pulls_coins_in_range_and_leaves_the_rest() {
        let mut app = app();
        set_magnet(&mut app, 2);
        let near = Vec3::new(0.0, 0.0, magnet_range(2) - 0.5);
        let far = Vec3::new(magnet_range(2) + 0.5, 0.0, 0.0);
        kill_monster_at(&mut app, near);
        kill_monster_at(&mut app, far);
        spawn_player_at(&mut app, Vec3::ZERO);

        for _ in 0..10 {
            app.update();
        }

        assert_eq!(coins(&mut app), vec![far]);
        assert_eq!(*app.world().resource::<Gold>(), Gold(COIN_VALUE));
    }

    #[test]
    fn the_magnet_reaches_farther_with_each_level() {
        assert_eq!(magnet_range(0), 0.0);
        assert!(magnet_range(2) > magnet_range(1));
        assert_eq!(magnet_range(3), 3.0 * MAGNET_RANGE_PER_LEVEL);
    }
}
