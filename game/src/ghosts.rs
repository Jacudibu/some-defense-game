//! Ghosts (see `docs/gdd/economy.md`): they gather souls on their own.
//!
//! Each ghost heads for the nearest soul that no other ghost is heading for. When it touches
//! souls, it sends all of them home at once, and they swirl to the castle on their own. Then
//! it rests for a moment. With nothing to do, it goes back to the castle wall and waits.
//! Souls that are still bouncing out of a monster are left alone until they settle.
//!
//! New ghosts rise from the ritual circle and leave through the gate closest to the nearest
//! soul. They're on [`Side::Neutral`], so monsters pass through them, but the castle still
//! blocks them, and they walk around it like ghouls do.

use std::collections::HashSet;

use bevy::prelude::*;

use crate::{
    GameSystems, RunScoped, Unit,
    billboard::UnitAppearance,
    castle::direction_around_castle,
    collision::{Collider, Side},
    configure_game_systems,
    ghouls::Leaving,
    movement::Velocity,
    random::GameRng,
    shop::Purchases,
    souls::{Bouncing, SOUL_RADIUS, Soul, pick_up_souls, send_home},
    tiers::{CurrentTier, TierDefinition},
    upgrades::{Upgrade, level, speed_factor},
};

pub const GHOST_SPEED: f32 = 4.0;
pub const GHOST_RADIUS: f32 = 0.35;
pub const GHOST_HEIGHT: f32 = 1.0;
/// How long a ghost rests after sending souls home, in seconds.
pub const GHOST_REST: f32 = 1.0;
/// Each level of the speed upgrade adds this much of the base speed.
pub const GHOST_SPEED_PER_LEVEL: f32 = 0.1;
/// Each level of the stamina upgrade makes ghosts recover faster by this much of the base rate.
pub const GHOST_STAMINA_PER_LEVEL: f32 = 0.25;
/// Slightly see-through.
const GHOST_COLOR: Color = Color::srgba(0.80, 0.85, 0.95, 0.6);
/// How close to the castle wall ghosts wait.
const WAITING_DISTANCE: f32 = 0.3;

/// A ghost and what it's up to.
#[derive(Component, Debug, Default, Clone, PartialEq)]
pub struct Ghost {
    /// Souls it has sent home so far.
    pub collected: u32,
    /// The soul it's heading for. No other ghost heads for the same soul.
    pub target: Option<Entity>,
    /// Seconds until it's done resting.
    pub resting: f32,
}

/// Everything a ghost needs, standing at `position`.
pub fn ghost(position: Vec3) -> impl Bundle {
    (
        Name::new("Ghost"),
        Unit,
        Ghost::default(),
        RunScoped,
        Transform::from_translation(position),
        UnitAppearance {
            sprite: None,
            color: GHOST_COLOR,
            size: Vec2::new(GHOST_RADIUS * 2.0, GHOST_HEIGHT),
            shadow_radius: GHOST_RADIUS,
        },
        Collider {
            radius: GHOST_RADIUS,
            height: GHOST_HEIGHT,
        },
        Side::Neutral,
        Velocity::default(),
    )
}

pub struct GhostsPlugin;

impl Plugin for GhostsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(
            Update,
            (
                steer_ghosts.in_set(GameSystems::Steer),
                // After the player character, so that both never take the same soul.
                collect_souls
                    .after(GameSystems::Move)
                    .after(pick_up_souls)
                    .before(GameSystems::Feedback),
            ),
        );
    }
}

/// Whether a ghost at `position` stands at the castle wall.
fn at_castle(position: Vec3, tier: &TierDefinition) -> bool {
    position.with_y(0.0).length() <= tier.radius + GHOST_RADIUS + WAITING_DISTANCE
}

/// How fast ghosts move, with the current upgrades.
pub fn ghost_speed(purchases: Option<&Purchases>) -> f32 {
    GHOST_SPEED * speed_factor(level(purchases, Upgrade::GhostSpeed), GHOST_SPEED_PER_LEVEL)
}

/// How long ghosts rest after sending souls home, in seconds, with the current upgrades.
pub fn ghost_rest(purchases: Option<&Purchases>) -> f32 {
    GHOST_REST
        / speed_factor(
            level(purchases, Upgrade::GhostStamina),
            GHOST_STAMINA_PER_LEVEL,
        )
}

/// Picks each ghost's next soul, and steers it there or back to the castle.
fn steer_ghosts(
    time: Res<Time>,
    mut rng: ResMut<GameRng>,
    mut ghosts: Query<(&Transform, &mut Velocity, &mut Ghost, Option<&mut Leaving>)>,
    souls: Query<(Entity, &Transform), (With<Soul>, Without<Bouncing>)>,
    purchases: Option<Res<Purchases>>,
    tier: Res<CurrentTier>,
) {
    let tier = tier.definition();
    let speed = ghost_speed(purchases.as_deref());
    // Souls that were picked up by someone else are gone, so their ghosts look again.
    for (_, _, mut ghost, _) in &mut ghosts {
        if ghost.target.is_some_and(|soul| !souls.contains(soul)) {
            ghost.target = None;
        }
    }
    let mut claimed: HashSet<Entity> = ghosts
        .iter()
        .filter_map(|(_, _, ghost, _)| ghost.target)
        .collect();

    for (transform, mut velocity, mut ghost, leaving) in &mut ghosts {
        if ghost.resting > 0.0 {
            ghost.resting -= time.delta_secs();
            velocity.0 = Vec3::ZERO;
            continue;
        }

        let position = transform.translation.with_y(0.0);
        if ghost.target.is_none() {
            let nearest = souls
                .iter()
                .filter(|(soul, _)| !claimed.contains(soul))
                .min_by(|(_, a), (_, b)| {
                    a.translation
                        .distance_squared(position)
                        .total_cmp(&b.translation.distance_squared(position))
                });
            if let Some((soul, _)) = nearest {
                claimed.insert(soul);
                ghost.target = Some(soul);
            }
        }
        let target = ghost
            .target
            .and_then(|soul| souls.get(soul).ok())
            .map(|(_, soul)| soul.translation);

        if let Some(mut leaving) = leaving
            && tier.blocks_units
        {
            velocity.0 = leaving.direction(position, GHOST_RADIUS, target, tier, &mut rng) * speed;
            continue;
        }

        let destination = target.or_else(|| {
            // Nothing left to collect: back to the nearest point of the wall.
            (!at_castle(position, tier))
                .then(|| position.normalize_or(Vec3::Z) * (tier.radius + GHOST_RADIUS))
        });
        velocity.0 = destination.map_or(Vec3::ZERO, |destination| {
            direction_around_castle(position, destination, GHOST_RADIUS, tier) * speed
        });
    }
}

/// Ghosts send every soul they touch home, not only the one they're heading for, and then
/// rest.
fn collect_souls(
    mut commands: Commands,
    mut ghosts: Query<(&Transform, &mut Ghost)>,
    souls: Query<(Entity, &Transform), (With<Soul>, Without<Bouncing>)>,
    purchases: Option<Res<Purchases>>,
) {
    let reach = GHOST_RADIUS + SOUL_RADIUS;
    let mut taken = HashSet::new();
    for (transform, mut ghost) in &mut ghosts {
        if ghost.resting > 0.0 {
            continue;
        }
        let mut sent = 0;
        for (soul, soul_transform) in &souls {
            let distance = (soul_transform.translation - transform.translation).with_y(0.0);
            if distance.length_squared() >= reach * reach || !taken.insert(soul) {
                continue;
            }
            send_home(&mut commands, soul, soul_transform.translation, sent);
            sent += 1;
        }
        if sent > 0 {
            ghost.collected += sent as u32;
            // It gives up a soul that's farther away, so others can take it in the meantime.
            ghost.target = None;
            ghost.resting = ghost_rest(purchases.as_deref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monster_kinds::MonsterKind;
    use crate::{
        castle::CastlePlugin,
        collision::{Collision, CollisionPlugin},
        ghouls::{GhoulsPlugin, gate_position},
        monsters::monster,
        movement::MovementPlugin,
        souls::{SOUL_VALUE, Souls, SoulsPlugin, soul},
        tiers::{CASTLE, StartingTier, Tier},
    };
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    const CASTLE_RADIUS: f32 = CASTLE.radius;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(4))
            .insert_resource(StartingTier(Tier::Castle))
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins((
                MovementPlugin,
                CollisionPlugin,
                CastlePlugin,
                SoulsPlugin,
                GhoulsPlugin,
                GhostsPlugin,
            ))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )));
        app.update();
        app
    }

    fn owned(app: &App) -> u32 {
        app.world().resource::<Souls>().0
    }

    fn state(app: &App, ghost: Entity) -> &Ghost {
        app.world().get::<Ghost>(ghost).unwrap()
    }

    fn souls_left(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<Soul>>()
            .iter(app.world())
            .count()
    }

    fn spawn_ghost(app: &mut App) -> Entity {
        app.world_mut()
            .spawn(ghost(Vec3::new(0.0, 0.0, CASTLE_RADIUS + GHOST_RADIUS)))
            .id()
    }

    fn run_until(app: &mut App, done: impl Fn(&mut App) -> bool) {
        for _ in 0..1000 {
            app.update();
            if done(app) {
                return;
            }
        }
        panic!("timed out");
    }

    #[test]
    fn ghosts_send_souls_home_and_they_count_on_arrival() {
        let mut app = app();
        let ghost = spawn_ghost(&mut app);
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 12.0)));

        run_until(&mut app, |app| souls_left(app) == 0);
        assert_eq!(state(&app, ghost).collected, 1);
        assert_eq!(owned(&app), 0, "nothing counts before the soul arrives");
        let position = app.world().get::<Transform>(ghost).unwrap().translation;
        assert!(
            !at_castle(position, &CASTLE),
            "the ghost is still out there"
        );

        run_until(&mut app, |app| owned(app) == SOUL_VALUE);
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 14.0)));
        run_until(&mut app, |app| owned(app) == 2 * SOUL_VALUE);
    }

    #[test]
    fn ghosts_send_all_souls_they_touch_at_once_and_then_rest() {
        let mut app = app();
        let position = Vec3::new(0.0, 0.0, 12.0);
        let ghost = app.world_mut().spawn(ghost(position)).id();
        for x in [-0.3, 0.0, 0.3, 2.0] {
            app.world_mut().spawn(soul(position + Vec3::X * x));
        }
        app.update();
        assert_eq!(state(&app, ghost).collected, 3);
        assert_eq!(souls_left(&mut app), 1);

        // Another soul right on top of it has to wait.
        let resting_at = app.world().get::<Transform>(ghost).unwrap().translation;
        app.world_mut().spawn(soul(resting_at));
        let mut rested = 0.0;
        while state(&app, ghost).collected == 3 {
            app.update();
            rested += 0.05;
            assert!(rested < 5.0, "it never woke up");
        }
        assert!((rested - GHOST_REST).abs() < 0.11, "{rested}");
    }

    #[test]
    fn new_ghosts_leave_through_the_gate_closest_to_the_nearest_soul() {
        let mut app = app();
        let ghost = (ghost(Vec3::new(0.2, 0.0, 0.1)), Leaving::default());
        let ghost = app.world_mut().spawn(ghost).id();
        app.world_mut().spawn(soul(Vec3::new(-15.0, 0.0, 4.0)));
        run_until(&mut app, |app| app.world().get::<Leaving>(ghost).is_none());

        let left_at = app.world().get::<Transform>(ghost).unwrap().translation;
        assert!(
            left_at.distance(gate_position(3, &CASTLE)) < 0.8,
            "{left_at}"
        );
        run_until(&mut app, |app| owned(app) == SOUL_VALUE);
    }

    #[test]
    fn two_ghosts_never_head_for_the_same_soul() {
        let mut app = app();
        let first = spawn_ghost(&mut app);
        let second = spawn_ghost(&mut app);
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 10.0)));
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 14.0)));
        app.update();

        let target = |entity| app.world().get::<Ghost>(entity).unwrap().target;
        assert!(target(first).is_some());
        assert!(target(second).is_some());
        assert_ne!(target(first), target(second));
    }

    #[test]
    fn idle_ghosts_wait_at_the_castle() {
        let mut app = app();
        let ghost = spawn_ghost(&mut app);
        app.update();

        assert_eq!(app.world().get::<Velocity>(ghost).unwrap().0, Vec3::ZERO);
    }

    #[test]
    fn monsters_pass_through_ghosts() {
        let mut app = app();
        app.world_mut().spawn(ghost(Vec3::new(0.0, 0.0, 10.0)));
        app.world_mut()
            .spawn(monster(MonsterKind::GreenSlime, Vec3::new(0.2, 0.0, 10.0)));
        app.update();

        assert_eq!(
            app.world()
                .resource::<Messages<Collision>>()
                .iter_current_update_messages()
                .count(),
            0
        );
    }

    #[test]
    fn the_castle_blocks_ghosts() {
        let mut app = app();
        let ghost = app.world_mut().spawn(ghost(Vec3::new(1.0, 0.0, 0.0))).id();
        app.update();

        let position = app.world().get::<Transform>(ghost).unwrap().translation;
        assert!(position.length() >= CASTLE_RADIUS + GHOST_RADIUS - 1e-4);
    }

    fn set_level(app: &mut App, upgrade: Upgrade, level: u32) {
        let mut purchases = Purchases::default();
        purchases.set_bought(upgrade, level);
        app.insert_resource(purchases);
    }

    #[test]
    fn speed_upgrades_make_ghosts_faster() {
        let mut app = app();
        set_level(&mut app, Upgrade::GhostSpeed, 3);
        let ghost = spawn_ghost(&mut app);
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 14.0)));
        app.update();

        let speed = app.world().get::<Velocity>(ghost).unwrap().0.length();
        assert!((speed - GHOST_SPEED * 1.3).abs() < 1e-4, "{speed}");
    }

    #[test]
    fn stamina_upgrades_shorten_the_rest() {
        let mut app = app();
        set_level(&mut app, Upgrade::GhostStamina, 4);
        let position = Vec3::new(0.0, 0.0, 12.0);
        let ghost = app.world_mut().spawn(ghost(position)).id();
        app.world_mut().spawn(soul(position));
        app.update();

        assert!((state(&app, ghost).resting - GHOST_REST / 2.0).abs() < 1e-4);
    }

    #[test]
    fn ghosts_ignore_souls_that_are_still_bouncing() {
        let mut app = app();
        let ghost = spawn_ghost(&mut app);
        app.world_mut().spawn((
            soul(Vec3::new(0.0, 0.0, 10.0)),
            Bouncing {
                velocity: Vec3::Y * 100.0,
            },
        ));
        app.update();

        assert_eq!(app.world().get::<Ghost>(ghost).unwrap().target, None);
    }
}
