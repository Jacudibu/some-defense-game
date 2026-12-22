//! Souls (see `docs/gdd/economy.md`): monsters drop a soul where they die, souls stay until
//! someone picks them up. Collected souls swirl to the castle, and count once they arrive.
//!
//! Souls pop out of a dying monster, slightly in the direction the killing blow knocked it,
//! and bounce a few times before they settle. Nobody can pick them up while they bounce.
//!
//! The player character reaches a little beyond its own size for souls, and with the magnet
//! upgrade, souls nearby fly toward it.

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameState, GameSystems, RunScoped,
    billboard::UnitAppearance,
    combat::MonsterKilled,
    configure_game_systems,
    player::Player,
    random::GameRng,
    shop::Purchases,
    tiers::{CurrentTier, MovedUp, TierDefinition},
    upgrades::{Upgrade, level},
};

/// How much each collected soul adds to the player's souls.
pub const SOUL_VALUE: u32 = 1;
pub const SOUL_RADIUS: f32 = 0.25;
/// How far beyond its own size the player character picks up souls.
pub const PICKUP_REACH: f32 = 0.3;
/// Each level of the magnet upgrade pulls souls in from this much farther away. Without the
/// upgrade, there's no magnet.
pub const MAGNET_RANGE_PER_LEVEL: f32 = 1.5;
/// How fast pulled souls fly, in world units per second. Faster than the player character
/// walks, so they catch up.
pub const MAGNET_PULL_SPEED: f32 = 12.0;
/// How fast a soul jumps up out of a dying monster, in world units per second.
pub const SOUL_JUMP_SPEED: f32 = 5.0;
/// How fast it flies out along the ground, in the direction of the killing blow.
pub const SOUL_OUT_SPEED: f32 = 2.0;
/// How far, in radians, a soul's direction may stray from the killing blow's.
pub const SOUL_SPREAD: f32 = 0.4;
pub const SOUL_GRAVITY: f32 = 25.0;
/// How much of its upward speed a soul keeps after each bounce.
pub const SOUL_BOUNCINESS: f32 = 0.45;
/// How much of its speed along the ground a soul keeps after each bounce.
pub const SOUL_BOUNCE_FRICTION: f32 = 0.6;
/// Once a soul would bounce up slower than this, it settles.
const SOUL_SETTLE_SPEED: f32 = 1.0;
/// How long a collected soul takes to swirl to the castle, however far away it is.
pub const SWIRL_DURATION: f32 = 0.9;
/// How far around the castle a soul travels on its way there, in radians.
const SWIRL_ANGLE: f32 = 2.5;
/// How much higher than a straight path a soul rises halfway.
const SWIRL_LIFT: f32 = 1.5;
/// How far above the wall souls fly into the castle.
const SWIRL_CLEARANCE: f32 = 1.0;
/// Time between two souls that are sent home together, so they form a stream.
pub const SEND_INTERVAL: f32 = 0.06;
/// When all souls are gathered at once, they take off in this many groups.
const GATHER_GROUPS: usize = 12;
const SOUL_COLOR: Color = Color::srgb(0.55, 0.95, 0.90);
const SOUL_SPRITE: &str = "sprites/coin.png";

/// The player's souls.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Souls(pub u32);

/// A soul lying on the ground, waiting to be picked up.
#[derive(Component, Debug, Default)]
pub struct Soul;

/// A soul that is still bouncing. It can't be picked up yet.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Bouncing {
    pub velocity: Vec3,
}

/// A collected soul on its way to the castle. It's no longer a [`Soul`], so nobody can pick
/// it up again.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Swirling {
    from: Vec3,
    /// Seconds since it took off. Negative while it's still waiting to.
    elapsed: f32,
}

impl Swirling {
    /// A soul that takes off from `from` after `delay` seconds.
    fn new(from: Vec3, delay: f32) -> Self {
        Self {
            from,
            elapsed: -delay,
        }
    }

    /// Where it is right now, on its way over the walls of the given tier and down into the
    /// middle of the ritual circle.
    fn position(&self, tier: &TierDefinition) -> Vec3 {
        let progress = (self.elapsed / SWIRL_DURATION).clamp(0.0, 1.0);
        // It closes in slowly at first and then faster and faster, but rises right away, so
        // it's above the castle's wall by the time it gets there.
        let closing_in = progress * progress;
        let rising = 1.0 - (1.0 - progress).powi(3);
        let around = Quat::from_rotation_y(SWIRL_ANGLE * closing_in);
        let along_ground = around * self.from.with_y(0.0) * (1.0 - closing_in);
        let lift = SWIRL_LIFT * (progress * std::f32::consts::PI).sin();
        // Once it's past the wall, it dives.
        let inside = (along_ground.length() / tier.radius).min(1.0);
        let over_the_wall = (tier.wall_height + SWIRL_CLEARANCE) * inside;
        along_ground.with_y(self.from.y.lerp(over_the_wall, rising) + lift)
    }
}

/// A soul arrived at the castle and counts from now on.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoulArrived;

/// Marks the on-screen soul counter.
#[derive(Component)]
pub struct SoulsText;

pub struct SoulsPlugin;

impl Plugin for SoulsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<MonsterKilled>()
            .add_message::<SoulArrived>()
            .init_resource::<Souls>()
            .add_systems(Startup, spawn_souls_text)
            .add_systems(OnEnter(GameState::Playing), reset_souls)
            .add_systems(
                Update,
                (
                    drop_souls.in_set(GameSystems::Spawn),
                    gather_souls.in_set(GameSystems::Steer),
                    (bounce_souls, swirl_souls).in_set(GameSystems::Move),
                    (pull_souls, pick_up_souls)
                        .chain()
                        .after(GameSystems::Move)
                        .before(GameSystems::Feedback),
                    update_souls_text.after(GameSystems::Feedback),
                ),
            );
    }
}

/// A soul lying at `position`.
pub fn soul(position: Vec3) -> impl Bundle {
    (Soul, soul_body(position))
}

/// Sends a loose soul lying at `from` to the castle. If several are sent at once, a higher
/// `index` takes off later, so they form a stream.
pub fn send_home(commands: &mut Commands, soul: Entity, from: Vec3, index: usize) {
    commands
        .entity(soul)
        .remove::<(Soul, Bouncing)>()
        .insert(Swirling::new(from, index as f32 * SEND_INTERVAL));
}

fn soul_body(position: Vec3) -> impl Bundle {
    (
        Name::new("Soul"),
        RunScoped,
        Transform::from_translation(position.with_y(0.0)),
        UnitAppearance {
            sprite: Some(SOUL_SPRITE),
            color: SOUL_COLOR,
            size: Vec2::splat(SOUL_RADIUS * 2.0),
            // The soul is 30 of its sprite's 64 pixels wide.
            shadow_radius: SOUL_RADIUS * 30.0 / 64.0,
        },
    )
}

fn reset_souls(mut owned: ResMut<Souls>) {
    *owned = Souls::default();
}

/// Drops souls out of each dead monster, as many as its kind carries.
fn drop_souls(
    mut commands: Commands,
    mut killed: MessageReader<MonsterKilled>,
    mut rng: ResMut<GameRng>,
) {
    for kill in killed.read() {
        // Each soul flies off in a slightly different direction, so several souls spread out.
        for _ in 0..kill.souls {
            let spread = rng.random_range(-SOUL_SPREAD..=SOUL_SPREAD);
            let out =
                Quat::from_rotation_y(spread) * kill.direction.with_y(0.0).normalize_or_zero();
            let velocity = out * SOUL_OUT_SPEED + Vec3::Y * SOUL_JUMP_SPEED;
            commands.spawn((soul(kill.position), Bouncing { velocity }));
        }
    }
}

/// Moves bouncing souls along their arc. Each bounce is lower and shorter, until the soul
/// settles on the ground.
fn bounce_souls(
    mut commands: Commands,
    time: Res<Time>,
    mut souls: Query<(Entity, &mut Transform, &mut Bouncing)>,
) {
    let delta = time.delta_secs();
    for (soul, mut transform, mut bouncing) in &mut souls {
        // Half the gravity before moving and half after, so the arc doesn't depend on the
        // frame rate.
        bouncing.velocity.y -= SOUL_GRAVITY * delta / 2.0;
        transform.translation += bouncing.velocity * delta;
        bouncing.velocity.y -= SOUL_GRAVITY * delta / 2.0;
        if transform.translation.y > 0.0 || bouncing.velocity.y > 0.0 {
            continue;
        }

        transform.translation.y = 0.0;
        let up = -bouncing.velocity.y * SOUL_BOUNCINESS;
        if up < SOUL_SETTLE_SPEED {
            commands.entity(soul).remove::<Bouncing>();
            continue;
        }
        let along_ground = bouncing.velocity.with_y(0.0) * SOUL_BOUNCE_FRICTION;
        bouncing.velocity = along_ground + Vec3::Y * up;
    }
}

/// Moves collected souls toward the castle, and counts them when they arrive.
fn swirl_souls(
    mut commands: Commands,
    time: Res<Time>,
    mut owned: ResMut<Souls>,
    mut souls: Query<(Entity, &mut Transform, &mut Swirling)>,
    mut arrived: MessageWriter<SoulArrived>,
    tier: Res<CurrentTier>,
) {
    for (soul, mut transform, mut swirling) in &mut souls {
        swirling.elapsed += time.delta_secs();
        transform.translation = swirling.position(tier.definition());
        if swirling.elapsed >= SWIRL_DURATION {
            commands.entity(soul).despawn();
            owned.0 += SOUL_VALUE;
            arrived.write(SoulArrived);
        }
    }
}

/// The player character picks up every soul it touches, and they swirl to the castle.
pub fn pick_up_souls(
    mut commands: Commands,
    players: Query<(&Transform, &crate::collision::Collider), With<Player>>,
    souls: Query<(Entity, &Transform), (With<Soul>, Without<Bouncing>)>,
) {
    for (player, collider) in &players {
        let reach = collider.radius + SOUL_RADIUS + PICKUP_REACH;
        for (soul, transform) in &souls {
            let distance = (transform.translation - player.translation).with_y(0.0);
            if distance.length_squared() < reach * reach {
                send_home(&mut commands, soul, transform.translation, 0);
            }
        }
    }
}

/// When the castle moves up, all loose souls swirl to it, even ones that are still bouncing.
fn gather_souls(
    mut commands: Commands,
    mut moved_up: MessageReader<MovedUp>,
    souls: Query<(Entity, &Transform), With<Soul>>,
) {
    if moved_up.read().count() == 0 {
        return;
    }
    for (index, (soul, transform)) in souls.iter().enumerate() {
        // They take off a few at a time, but nobody has to wait long.
        let group = index % GATHER_GROUPS;
        send_home(&mut commands, soul, transform.translation, group);
    }
}

/// How far the magnet pulls souls at `level`.
pub fn magnet_range(level: u32) -> f32 {
    level as f32 * MAGNET_RANGE_PER_LEVEL
}

/// Pulls souls within the magnet's range toward the player character.
fn pull_souls(
    time: Res<Time>,
    purchases: Option<Res<Purchases>>,
    players: Query<&Transform, (With<Player>, Without<Soul>)>,
    mut souls: Query<&mut Transform, (With<Soul>, Without<Bouncing>)>,
) {
    let range = magnet_range(level(purchases.as_deref(), Upgrade::PlayerMagnet));
    if range <= 0.0 {
        return;
    }
    let step = MAGNET_PULL_SPEED * time.delta_secs();
    for player in &players {
        let target = player.translation.with_y(0.0);
        for mut soul in &mut souls {
            let offset = target - soul.translation;
            let distance = offset.length();
            if distance < range {
                soul.translation += offset.normalize_or_zero() * step.min(distance);
            }
        }
    }
}

fn spawn_souls_text(mut commands: Commands) {
    commands.spawn((
        Name::new("Souls text"),
        SoulsText,
        Text::new(""),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            right: Val::Px(12.0),
            ..default()
        },
    ));
}

fn update_souls_text(owned: Res<Souls>, mut texts: Query<&mut Text, With<SoulsText>>) {
    if !owned.is_changed() {
        return;
    }
    for mut text in &mut texts {
        text.0 = format!("Souls: {}", owned.0);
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
            .add_plugins((MinimalPlugins, SoulsPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app.update();
        app
    }

    fn souls(app: &mut App) -> Vec<Vec3> {
        app.world_mut()
            .query_filtered::<&Transform, With<Soul>>()
            .iter(app.world())
            .map(|transform| transform.translation)
            .collect()
    }

    /// Kills a monster with a blow straight down, so its soul bounces in place, and waits
    /// until the soul settles.
    fn kill_monster_at(app: &mut App, position: Vec3) {
        app.world_mut().write_message(MonsterKilled {
            kind: None,
            victim: None,
            position,
            direction: Vec3::ZERO,
            souls: 1,
            killer: Entity::PLACEHOLDER,
        });
        app.update();
        settle(app);
    }

    fn bouncing(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<Bouncing>>()
            .iter(app.world())
            .count()
    }

    fn settle(app: &mut App) {
        for _ in 0..100 {
            if bouncing(app) == 0 {
                return;
            }
            app.update();
        }
        panic!("souls never settled");
    }

    fn owned(app: &App) -> u32 {
        app.world().resource::<Souls>().0
    }

    /// Runs long enough for collected souls to arrive at the castle.
    fn wait_for_arrival(app: &mut App) {
        for _ in 0..(SWIRL_DURATION / 0.1) as u32 + 2 {
            app.update();
        }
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
    fn richer_monsters_drop_more_souls() {
        let mut app = app();
        app.world_mut().write_message(MonsterKilled {
            kind: None,
            victim: None,
            position: Vec3::ZERO,
            direction: Vec3::X,
            souls: 3,
            killer: Entity::PLACEHOLDER,
        });
        app.update();

        assert_eq!(souls(&mut app).len(), 3);
    }

    #[test]
    fn a_dead_monster_leaves_a_soul() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);

        kill_monster_at(&mut app, position);

        assert_eq!(souls(&mut app), vec![position]);
    }

    #[test]
    fn souls_never_disappear_on_their_own() {
        let mut app = app();
        kill_monster_at(&mut app, Vec3::new(3.0, 0.0, -2.0));

        for _ in 0..600 {
            app.update();
        }

        assert_eq!(souls(&mut app).len(), 1);
    }

    #[test]
    fn a_touched_soul_swirls_to_the_castle_and_counts_once_on_arrival() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);
        kill_monster_at(&mut app, position);
        kill_monster_at(&mut app, Vec3::new(-10.0, 0.0, 10.0));

        spawn_player_at(&mut app, position + Vec3::new(0.3, 0.0, 0.0));
        app.update();

        let elsewhere = vec![Vec3::new(-10.0, 0.0, 10.0)];
        assert_eq!(souls(&mut app), elsewhere, "nobody can pick it up again");
        assert_eq!(owned(&app), 0, "it doesn't count yet");

        let mut arrivals = 0;
        for _ in 0..30 {
            app.update();
            arrivals += app
                .world()
                .resource::<Messages<SoulArrived>>()
                .iter_current_update_messages()
                .count();
        }
        assert_eq!(arrivals, 1);
        assert_eq!(owned(&app), SOUL_VALUE);
        assert_eq!(souls(&mut app), elsewhere);
    }

    #[test]
    fn the_counter_shows_the_souls() {
        let mut app = app();
        app.world_mut().resource_mut::<Souls>().0 = 42;

        app.update();

        let text = app
            .world_mut()
            .query_filtered::<&Text, With<SoulsText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(text, "Souls: 42");
    }

    #[test]
    fn a_new_run_starts_without_souls() {
        let mut app = app();
        app.add_plugins((WavesPlugin, GameOverPlugin));
        kill_monster_at(&mut app, Vec3::ZERO);
        app.world_mut().resource_mut::<Souls>().0 = 7;

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert_eq!(*app.world().resource::<Souls>(), Souls(0));
        assert!(souls(&mut app).is_empty());
    }

    fn set_magnet(app: &mut App, level: u32) {
        let mut purchases = Purchases::default();
        purchases.set_bought(Upgrade::PlayerMagnet, level);
        app.insert_resource(purchases);
    }

    #[test]
    fn souls_arrive_in_time_from_anywhere_and_never_pass_through_the_wall() {
        for tier in crate::tiers::Tier::ALL.map(crate::tiers::Tier::definition) {
            // From right at the wall to the far edge of the plain.
            for distance in [tier.radius + 0.4, 10.0, 60.0] {
                let mut swirling = Swirling::new(Vec3::X * distance, 0.0);
                assert_eq!(swirling.position(tier), Vec3::X * distance);
                for step in 0..=100 {
                    swirling.elapsed = SWIRL_DURATION * step as f32 / 100.0;
                    let position = swirling.position(tier);
                    // Right behind the wall, it's still above it.
                    let from_wall = tier.radius - position.with_y(0.0).length();
                    if (0.0..0.4).contains(&from_wall) {
                        assert!(
                            position.y > tier.wall_height,
                            "{} from {distance}: in the wall at {position}",
                            tier.name
                        );
                    }
                    if step == 100 {
                        assert!(position.abs_diff_eq(Vec3::ZERO, 1e-3), "{position}");
                    }
                }
            }
        }
        const { assert!(SWIRL_DURATION <= 1.0) };
    }

    #[test]
    fn souls_sent_together_arrive_one_after_another() {
        let mut app = app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )));
        for index in 0..5 {
            let delay = index as f32 * SEND_INTERVAL;
            let from = Vec3::X * 5.0;
            app.world_mut()
                .spawn((Swirling::new(from, delay), soul_body(from)));
        }

        let mut counts = Vec::new();
        for _ in 0..100 {
            app.update();
            if counts.last() != Some(&owned(&app)) {
                counts.push(owned(&app));
            }
        }
        assert_eq!(counts, [0, 1, 2, 3, 4, 5].map(|count| count * SOUL_VALUE));
    }

    #[test]
    fn the_player_reaches_a_little_beyond_its_size_for_souls() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);
        kill_monster_at(&mut app, position);

        // Just out of touch, but within reach.
        let touching = 0.5 + SOUL_RADIUS;
        spawn_player_at(
            &mut app,
            position + Vec3::X * (touching + PICKUP_REACH / 2.0),
        );
        app.update();
        wait_for_arrival(&mut app);

        assert_eq!(*app.world().resource::<Souls>(), Souls(SOUL_VALUE));
    }

    #[test]
    fn without_the_magnet_souls_stay_put() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, 0.0);
        kill_monster_at(&mut app, position);
        spawn_player_at(&mut app, Vec3::new(1.0, 0.0, 0.0));
        app.update();

        assert_eq!(souls(&mut app), vec![position]);
    }

    #[test]
    fn the_magnet_pulls_souls_in_range_and_leaves_the_rest() {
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

        wait_for_arrival(&mut app);
        assert_eq!(souls(&mut app), vec![far]);
        assert_eq!(*app.world().resource::<Souls>(), Souls(SOUL_VALUE));
    }

    #[test]
    fn the_magnet_reaches_farther_with_each_level() {
        assert_eq!(magnet_range(0), 0.0);
        assert!(magnet_range(2) > magnet_range(1));
        assert_eq!(magnet_range(3), 3.0 * MAGNET_RANGE_PER_LEVEL);
    }

    #[test]
    fn souls_bounce_out_in_the_direction_of_the_killing_blow() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);
        app.world_mut().write_message(MonsterKilled {
            kind: None,
            victim: None,
            position,
            direction: Vec3::X,
            souls: 1,
            killer: Entity::PLACEHOLDER,
        });
        app.update();
        assert_eq!(bouncing(&mut app), 1);

        let mut highest: f32 = 0.0;
        for _ in 0..100 {
            app.update();
            highest = highest.max(souls(&mut app)[0].y);
            if bouncing(&mut app) == 0 {
                break;
            }
        }

        assert_eq!(bouncing(&mut app), 0, "the soul settles");
        assert!(highest > 0.3, "the soul jumped: {highest}");
        let moved = souls(&mut app)[0] - position;
        assert_eq!(moved.y, 0.0, "it lies on the ground");
        assert!(
            moved.x > 0.5,
            "it moved in the direction of the blow: {moved}"
        );
        assert!(
            moved.z.abs() < moved.x,
            "roughly in that direction: {moved}"
        );
    }

    #[test]
    fn bouncing_souls_cant_be_picked_up() {
        let mut app = app();
        let position = Vec3::new(3.0, 0.0, -2.0);
        spawn_player_at(&mut app, position);
        app.world_mut().write_message(MonsterKilled {
            kind: None,
            victim: None,
            position,
            direction: Vec3::ZERO,
            souls: 1,
            killer: Entity::PLACEHOLDER,
        });
        app.update();
        app.update();
        assert_eq!(souls(&mut app).len(), 1, "not while bouncing");

        settle(&mut app);
        app.update();
        assert!(souls(&mut app).is_empty(), "once it settles");
    }

    #[test]
    fn the_magnet_leaves_bouncing_souls_alone() {
        let mut app = app();
        set_magnet(&mut app, 5);
        spawn_player_at(&mut app, Vec3::ZERO);
        let position = Vec3::new(3.0, 0.0, 0.0);
        app.world_mut().write_message(MonsterKilled {
            kind: None,
            victim: None,
            position,
            direction: Vec3::ZERO,
            souls: 1,
            killer: Entity::PLACEHOLDER,
        });
        app.update();
        app.update();

        let soul = souls(&mut app)[0];
        assert_eq!(soul.with_y(0.0), position);
    }

    #[test]
    fn all_loose_souls_swirl_in_when_the_castle_moves_up() {
        let mut app = app();
        kill_monster_at(&mut app, Vec3::X * 20.0);
        app.world_mut().write_message(MonsterKilled {
            kind: None,
            victim: None,
            position: Vec3::Z * -15.0,
            direction: Vec3::X,
            souls: 30,
            killer: Entity::PLACEHOLDER,
        });
        app.update();
        assert!(bouncing(&mut app) > 0);
        assert_eq!(souls(&mut app).len(), 31);

        app.world_mut()
            .write_message(MovedUp(crate::tiers::Tier::Keep));
        app.update();
        assert!(souls(&mut app).is_empty(), "nobody can pick them up");
        for _ in 0..3 {
            wait_for_arrival(&mut app);
        }
        assert_eq!(owned(&app), 31, "every soul counts once");
    }
}
