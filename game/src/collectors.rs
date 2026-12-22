//! Collectors (see `docs/gdd/economy.md`): they gather souls on their own and bring them back
//! to the castle. Those souls only count once they arrive there.
//!
//! Each collector heads for the nearest soul that no other collector is heading for, and
//! keeps collecting until it's full or no souls are left. Souls it walks over on the way
//! are picked up too. Then it walks back to the castle
//! wall and unloads. With nothing to do, it waits at the wall. Souls that are still bouncing
//! out of a monster are left alone until they settle.
//!
//! Collectors are on [`Side::Neutral`], so monsters pass through them, but the castle still
//! blocks them, and they walk around it like knights do.

use std::collections::HashSet;

use bevy::prelude::*;

use crate::{
    GameSystems, RunScoped, Unit,
    billboard::UnitAppearance,
    castle::{CASTLE_RADIUS, direction_around_castle},
    collision::{Collider, Side},
    configure_game_systems,
    movement::Velocity,
    shop::Purchases,
    souls::{Bouncing, SOUL_RADIUS, SOUL_VALUE, Soul, Souls, pick_up_souls},
    upgrades::{Upgrade, level, speed_factor},
};

pub const COLLECTOR_SPEED: f32 = 4.0;
pub const COLLECTOR_RADIUS: f32 = 0.35;
pub const COLLECTOR_HEIGHT: f32 = 1.0;
/// How many souls a collector carries before it returns to the castle.
pub const COLLECTOR_CAPACITY: u32 = 5;
/// Each level of the speed upgrade adds this much of the base speed.
pub const COLLECTOR_SPEED_PER_LEVEL: f32 = 0.1;
/// Each level of the capacity upgrade lets collectors carry this many more souls.
pub const COLLECTOR_CAPACITY_PER_LEVEL: u32 = 1;
const COLLECTOR_COLOR: Color = Color::srgb(0.80, 0.85, 0.95);
/// How close to the castle wall a collector has to be to unload.
const UNLOAD_DISTANCE: f32 = 0.3;

/// A collector handed over its souls at the castle.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HaulUnloaded {
    pub souls: u32,
}

/// A collector and what it's carrying.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Collector {
    /// Souls carried right now.
    pub carrying: u32,
    /// Souls it can carry at once.
    pub capacity: u32,
    /// The soul it's heading for. No other collector heads for the same soul.
    pub target: Option<Entity>,
}

impl Default for Collector {
    fn default() -> Self {
        Self {
            carrying: 0,
            capacity: COLLECTOR_CAPACITY,
            target: None,
        }
    }
}

impl Collector {
    fn is_full(&self) -> bool {
        self.carrying >= self.capacity
    }
}

/// Everything a collector needs, standing at `position`.
pub fn collector(position: Vec3) -> impl Bundle {
    (
        Name::new("Collector"),
        Unit,
        Collector::default(),
        RunScoped,
        Transform::from_translation(position),
        UnitAppearance {
            sprite: None,
            color: COLLECTOR_COLOR,
            size: Vec2::new(COLLECTOR_RADIUS * 2.0, COLLECTOR_HEIGHT),
            shadow_radius: COLLECTOR_RADIUS,
        },
        Collider {
            radius: COLLECTOR_RADIUS,
            height: COLLECTOR_HEIGHT,
        },
        Side::Neutral,
        Velocity::default(),
    )
}

pub struct CollectorsPlugin;

impl Plugin for CollectorsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.init_resource::<Souls>()
            .add_message::<HaulUnloaded>()
            .add_systems(
                Update,
                (
                    (upgrade_collector_capacity, steer_collectors)
                        .chain()
                        .in_set(GameSystems::Steer),
                    // After the player character, so that both never take the same soul.
                    (collect_souls, unload_at_castle)
                        .after(GameSystems::Move)
                        .after(pick_up_souls)
                        .before(GameSystems::Feedback),
                ),
            );
    }
}

/// Whether a collector at `position` stands at the castle wall.
fn at_castle(position: Vec3) -> bool {
    position.with_y(0.0).length() <= CASTLE_RADIUS + COLLECTOR_RADIUS + UNLOAD_DISTANCE
}

/// How fast collectors move, with the current upgrades.
pub fn collector_speed(purchases: Option<&Purchases>) -> f32 {
    COLLECTOR_SPEED
        * speed_factor(
            level(purchases, Upgrade::CollectorSpeed),
            COLLECTOR_SPEED_PER_LEVEL,
        )
}

/// Picks each collector's next soul, and steers it there or back to the castle.
fn steer_collectors(
    mut collectors: Query<(&Transform, &mut Velocity, &mut Collector)>,
    souls: Query<(Entity, &Transform), (With<Soul>, Without<Bouncing>)>,
    purchases: Option<Res<Purchases>>,
) {
    let speed = collector_speed(purchases.as_deref());
    // Souls that were picked up by someone else are gone, so their collectors look again.
    // Full collectors, such as ones that filled up on souls they walked over, give up their
    // soul for another collector and head home.
    for (_, _, mut collector) in &mut collectors {
        let gone = collector.target.is_some_and(|soul| !souls.contains(soul));
        if collector.target.is_some() && (gone || collector.is_full()) {
            collector.target = None;
        }
    }
    let mut claimed: HashSet<Entity> = collectors
        .iter()
        .filter_map(|(_, _, collector)| collector.target)
        .collect();

    for (transform, mut velocity, mut collector) in &mut collectors {
        let position = transform.translation.with_y(0.0);
        if collector.target.is_none() && !collector.is_full() {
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
                collector.target = Some(soul);
            }
        }

        let destination = match collector.target {
            Some(soul) => souls.get(soul).ok().map(|(_, soul)| soul.translation),
            // Full, or nothing left to collect: back to the nearest point of the wall.
            None if !at_castle(position) => {
                Some(position.normalize_or(Vec3::Z) * (CASTLE_RADIUS + COLLECTOR_RADIUS))
            }
            None => None,
        };
        velocity.0 = destination.map_or(Vec3::ZERO, |destination| {
            direction_around_castle(position, destination, COLLECTOR_RADIUS) * speed
        });
    }
}

/// Gives every collector the capacity of the current upgrade level: existing collectors when
/// the level changes, and new collectors when they arrive.
fn upgrade_collector_capacity(
    purchases: Option<Res<Purchases>>,
    mut collectors: Query<Mut<Collector>>,
) {
    let changed = purchases
        .as_ref()
        .is_some_and(|purchases| purchases.is_changed());
    let capacity = COLLECTOR_CAPACITY
        + level(purchases.as_deref(), Upgrade::CollectorCapacity) * COLLECTOR_CAPACITY_PER_LEVEL;
    for mut collector in &mut collectors {
        if (changed || collector.is_added()) && collector.capacity != capacity {
            collector.capacity = capacity;
        }
    }
}

/// Collectors pick up every soul they touch, not only the one they're heading for, until
/// they're full.
fn collect_souls(
    mut commands: Commands,
    mut collectors: Query<(&Transform, &mut Collector)>,
    souls: Query<(Entity, &Transform), (With<Soul>, Without<Bouncing>)>,
) {
    let reach = COLLECTOR_RADIUS + SOUL_RADIUS;
    let mut taken = HashSet::new();
    for (transform, mut collector) in &mut collectors {
        for (soul, soul_transform) in &souls {
            if collector.is_full() {
                break;
            }
            let distance = (soul_transform.translation - transform.translation).with_y(0.0);
            if distance.length_squared() >= reach * reach || !taken.insert(soul) {
                continue;
            }
            commands.entity(soul).despawn();
            collector.carrying += 1;
            if collector.target == Some(soul) {
                collector.target = None;
            }
        }
    }
}

/// Collectors at the castle hand over what they carry, unless they're still collecting.
fn unload_at_castle(
    mut owned: ResMut<Souls>,
    mut collectors: Query<(&Transform, &mut Collector)>,
    mut unloaded: MessageWriter<HaulUnloaded>,
) {
    for (transform, mut collector) in &mut collectors {
        let collecting = collector.target.is_some() && !collector.is_full();
        if collector.carrying == 0 || collecting || !at_castle(transform.translation) {
            continue;
        }
        owned.0 += collector.carrying * SOUL_VALUE;
        unloaded.write(HaulUnloaded {
            souls: collector.carrying,
        });
        collector.carrying = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monster_kinds::MonsterKind;
    use crate::{
        castle::CastlePlugin,
        collision::{Collision, CollisionPlugin},
        monsters::monster,
        movement::MovementPlugin,
        random::GameRng,
        souls::{SoulsPlugin, soul},
    };
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(4))
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins((
                MovementPlugin,
                CollisionPlugin,
                CastlePlugin,
                SoulsPlugin,
                CollectorsPlugin,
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

    fn carrying(app: &App, collector: Entity) -> u32 {
        app.world().get::<Collector>(collector).unwrap().carrying
    }

    fn souls_left(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<Soul>>()
            .iter(app.world())
            .count()
    }

    fn spawn_collector(app: &mut App) -> Entity {
        app.world_mut()
            .spawn(collector(Vec3::new(
                0.0,
                0.0,
                CASTLE_RADIUS + COLLECTOR_RADIUS,
            )))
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
    fn collectors_bring_souls_back_and_they_count_on_arrival() {
        let mut app = app();
        let collector = spawn_collector(&mut app);
        for x in [-2.0, 0.0, 2.0] {
            app.world_mut().spawn(soul(Vec3::new(x, 0.0, 12.0)));
        }

        run_until(&mut app, |app| souls_left(app) == 0);
        assert_eq!(carrying(&app, collector), 3);
        assert_eq!(
            owned(&app),
            0,
            "nothing counts before the collector is back"
        );

        run_until(&mut app, |app| carrying(app, collector) == 0);
        assert_eq!(owned(&app), 3 * SOUL_VALUE);
        let position = app.world().get::<Transform>(collector).unwrap().translation;
        assert!(at_castle(position));
    }

    fn unloads(app: &App) -> Vec<HaulUnloaded> {
        app.world()
            .resource::<Messages<HaulUnloaded>>()
            .iter_current_update_messages()
            .copied()
            .collect()
    }

    #[test]
    fn unloading_is_reported_once_per_trip() {
        let mut app = app();
        let collector = spawn_collector(&mut app);
        for x in [-1.0, 1.0] {
            app.world_mut().spawn(soul(Vec3::new(x, 0.0, 10.0)));
        }

        let mut reports = Vec::new();
        for _ in 0..1000 {
            app.update();
            reports.extend(unloads(&app));
            if owned(&app) > 0 {
                break;
            }
        }
        assert_eq!(reports, vec![HaulUnloaded { souls: 2 }]);

        // Waiting at the castle empty-handed reports nothing.
        for _ in 0..20 {
            app.update();
            assert!(unloads(&app).is_empty());
        }
        assert_eq!(carrying(&app, collector), 0);
    }

    #[test]
    fn full_collectors_return_without_picking_up_more() {
        let mut app = app();
        let collector = spawn_collector(&mut app);
        let total = COLLECTOR_CAPACITY + 2;
        for i in 0..total {
            app.world_mut()
                .spawn(soul(Vec3::new(i as f32 * 0.5, 0.0, 10.0)));
        }

        run_until(&mut app, |app| {
            carrying(app, collector) == COLLECTOR_CAPACITY
        });
        assert_eq!(souls_left(&mut app), 2);
        run_until(&mut app, |app| owned(app) > 0);
        assert_eq!(owned(&app), COLLECTOR_CAPACITY * SOUL_VALUE);
    }

    #[test]
    fn two_collectors_never_head_for_the_same_soul() {
        let mut app = app();
        let first = spawn_collector(&mut app);
        let second = spawn_collector(&mut app);
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 10.0)));
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 14.0)));
        app.update();

        let target = |entity| app.world().get::<Collector>(entity).unwrap().target;
        assert!(target(first).is_some());
        assert!(target(second).is_some());
        assert_ne!(target(first), target(second));
    }

    #[test]
    fn collectors_pick_up_souls_they_walk_over() {
        let mut app = app();
        let collector = spawn_collector(&mut app);
        let far = app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 14.0))).id();
        app.update();
        assert_eq!(
            app.world().get::<Collector>(collector).unwrap().target,
            Some(far)
        );

        // A soul that drops right in the collector's way.
        let position = app.world().get::<Transform>(collector).unwrap().translation;
        let on_the_way = app.world_mut().spawn(soul(position + Vec3::Z * 1.5)).id();

        run_until(&mut app, |app| app.world().get_entity(on_the_way).is_err());
        assert_eq!(carrying(&app, collector), 1);
        assert_eq!(
            app.world().get::<Collector>(collector).unwrap().target,
            Some(far)
        );
    }

    /// A collector that fills up on a soul it walks over must give up the soul it was
    /// heading for and bring its haul home, instead of waiting on that soul forever.
    #[test]
    fn collectors_filled_on_the_way_go_home() {
        let mut app = app();
        let collector = spawn_collector(&mut app);
        let far = app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 14.0))).id();
        app.update();
        app.world_mut()
            .get_mut::<Collector>(collector)
            .unwrap()
            .carrying = COLLECTOR_CAPACITY - 1;
        let position = app.world().get::<Transform>(collector).unwrap().translation;
        app.world_mut().spawn(soul(position + Vec3::Z * 1.5));

        run_until(&mut app, |app| owned(app) > 0);

        assert_eq!(owned(&app), COLLECTOR_CAPACITY * SOUL_VALUE);
        assert!(
            app.world().get_entity(far).is_ok(),
            "the far soul is left for later"
        );
    }

    #[test]
    fn collectors_dont_pick_up_souls_once_full() {
        let mut app = app();
        let position = Vec3::new(0.0, 0.0, 12.0);
        let collector = app.world_mut().spawn(collector(position)).id();
        app.world_mut()
            .get_mut::<Collector>(collector)
            .unwrap()
            .carrying = COLLECTOR_CAPACITY;
        app.world_mut().spawn(soul(position));
        app.update();

        assert_eq!(souls_left(&mut app), 1);
        assert_eq!(carrying(&app, collector), COLLECTOR_CAPACITY);
    }

    #[test]
    fn idle_collectors_wait_at_the_castle() {
        let mut app = app();
        let collector = spawn_collector(&mut app);
        app.update();

        assert_eq!(
            app.world().get::<Velocity>(collector).unwrap().0,
            Vec3::ZERO
        );
    }

    #[test]
    fn monsters_pass_through_collectors() {
        let mut app = app();
        app.world_mut().spawn(collector(Vec3::new(0.0, 0.0, 10.0)));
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
    fn the_castle_blocks_collectors() {
        let mut app = app();
        let collector = app
            .world_mut()
            .spawn(collector(Vec3::new(1.0, 0.0, 0.0)))
            .id();
        app.update();

        let position = app.world().get::<Transform>(collector).unwrap().translation;
        assert!(position.length() >= CASTLE_RADIUS + COLLECTOR_RADIUS - 1e-4);
    }

    fn set_level(app: &mut App, upgrade: Upgrade, level: u32) {
        let mut purchases = Purchases::default();
        purchases.set_bought(upgrade, level);
        app.insert_resource(purchases);
    }

    #[test]
    fn speed_upgrades_make_collectors_faster() {
        let mut app = app();
        set_level(&mut app, Upgrade::CollectorSpeed, 3);
        let collector = spawn_collector(&mut app);
        app.world_mut().spawn(soul(Vec3::new(0.0, 0.0, 14.0)));
        app.update();

        let speed = app.world().get::<Velocity>(collector).unwrap().0.length();
        assert!((speed - COLLECTOR_SPEED * 1.3).abs() < 1e-4, "{speed}");
    }

    #[test]
    fn capacity_upgrades_let_collectors_carry_more() {
        let mut app = app();
        let existing = spawn_collector(&mut app);
        app.update();
        set_level(&mut app, Upgrade::CollectorCapacity, 2);
        let new = spawn_collector(&mut app);
        app.update();

        for collector in [existing, new] {
            let capacity = app.world().get::<Collector>(collector).unwrap().capacity;
            assert_eq!(
                capacity,
                COLLECTOR_CAPACITY + 2 * COLLECTOR_CAPACITY_PER_LEVEL
            );
        }
    }

    #[test]
    fn collectors_ignore_souls_that_are_still_bouncing() {
        let mut app = app();
        let collector = spawn_collector(&mut app);
        app.world_mut().spawn((
            soul(Vec3::new(0.0, 0.0, 10.0)),
            Bouncing {
                velocity: Vec3::Y * 100.0,
            },
        ));
        app.update();

        assert_eq!(
            app.world().get::<Collector>(collector).unwrap().target,
            None
        );
    }
}
