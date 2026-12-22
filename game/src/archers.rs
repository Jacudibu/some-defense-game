//! Archers and their arrows (see `docs/gdd/combat.md`).
//!
//! Archers stand on top of the castle wall and walk along it. Whenever their bow is ready and
//! a monster is in range, they shoot an arrow in an arc, aimed at where the monster will be
//! when the arrow comes down. Arrows fly at about the same speed along the ground, whatever
//! the distance, with a little random variation. Arrows only hit what they pass through on the way down
//! (see ADR 0002). Arrows point along their flight, with their tip at their position. Arrows
//! that miss stick in the ground, tip first, and no longer hit anything. They stay until too
//! many have piled up, and then the oldest ones make room.

use std::{collections::VecDeque, time::Duration};

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameState, GameSystems, RunScoped, Unit,
    billboard::{Lean, UnitAppearance},
    castle::{CASTLE_HEIGHT, CASTLE_RADIUS},
    collision::{Collider, Side},
    combat::{Damage, KnockbackPower, Projectile},
    configure_game_systems,
    monsters::Monster,
    movement::Velocity,
    random::GameRng,
    shop::Purchases,
    upgrades::{Upgrade, level, speed_factor},
};

/// Archers shoot at monsters up to this far away on the ground, in world units.
pub const ARCHER_RANGE: f32 = 14.0;
/// Average time between two shots of the same archer.
pub const ARCHER_FIRE_INTERVAL: Duration = Duration::from_millis(1200);
/// Each reload takes the average time times a random factor between 1 minus and 1 plus
/// this, so archers don't shoot in lockstep.
pub const ARCHER_FIRE_INTERVAL_VARIATION: f32 = 0.1;
/// Walking speed along the wall, in world units per second.
pub const ARCHER_PATROL_SPEED: f32 = 1.0;
pub const ARCHER_RADIUS: f32 = 0.4;
pub const ARCHER_HEIGHT: f32 = 1.4;
/// Archers walk on this circle on top of the castle, a little inside its outer edge.
pub const WALL_RADIUS: f32 = CASTLE_RADIUS - 0.6;
const ARCHER_COLOR: Color = Color::srgb(0.30, 0.75, 0.80);

/// Each level of the fire rate upgrade adds this much of the base fire rate.
pub const ARCHER_FIRE_RATE_PER_LEVEL: f32 = 0.1;

pub const ARROW_DAMAGE: f32 = 1.0;
/// Each level of the archers' damage upgrade adds this much damage to their arrows.
pub const ARROW_DAMAGE_PER_LEVEL: f32 = 1.0;
/// How far an arrow pushes the monster it hits, in world units.
pub const ARROW_KNOCKBACK: f32 = 1.0;
/// How fast arrows fly along the ground, in world units per second, however far away the
/// target is. Far shots take longer and fly higher.
pub const ARROW_SPEED: f32 = 14.0;
/// Each arrow's speed is the base speed times a random factor between 1 minus and 1 plus
/// this.
pub const ARROW_SPEED_VARIATION: f32 = 0.1;
/// Even point-blank shots stay in the air at least this long, so they still arc a little.
const MIN_FLIGHT_TIME: f32 = 0.1;
/// Downward acceleration of arrows, in world units per second squared.
pub const ARROW_GRAVITY: f32 = 20.0;
pub const ARROW_RADIUS: f32 = 0.15;
pub const ARROW_HEIGHT: f32 = 0.15;
/// At most this many arrows stay stuck in the ground at once. When another one lands, the
/// oldest one makes room, so long runs stay smooth.
pub const MAX_STUCK_ARROWS: usize = 1000;
const ARROW_COLOR: Color = Color::srgb(0.90, 0.88, 0.80);
/// Arrows leave the bow this high above the archer's feet.
const BOW_HEIGHT: f32 = 1.0;

/// An archer on the castle wall.
#[derive(Component, Debug)]
pub struct Archer {
    /// Where on the wall the archer is, as an angle around the castle.
    pub angle: f32,
    /// 1 to walk counterclockwise along the wall, -1 to walk clockwise.
    pub direction: f32,
}

/// Counts down until an archer can shoot again.
#[derive(Component, Debug)]
pub struct Reload(pub Timer);

impl Reload {
    /// A bow that can shoot right away.
    fn ready() -> Self {
        let mut timer = Timer::new(ARCHER_FIRE_INTERVAL, TimerMode::Once);
        timer.tick(ARCHER_FIRE_INTERVAL);
        Self(timer)
    }
}

/// Marks an arrow, in flight or stuck in the ground.
#[derive(Component, Debug, Default)]
pub struct Arrow;

/// Marks an arrow stuck in the ground.
#[derive(Component, Debug, Default)]
pub struct StuckArrow;

/// The arrows stuck in the ground this run, oldest first.
#[derive(Resource, Debug, Default)]
pub struct StuckArrows(pub VecDeque<Entity>);

/// Where on the wall an archer at `angle` stands.
pub fn wall_position(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0.0, angle.sin()) * WALL_RADIUS + Vec3::Y * CASTLE_HEIGHT
}

/// Everything an archer needs, standing on the wall at `angle`, walking in `direction`
/// (1 or -1).
pub fn archer(angle: f32, direction: f32) -> impl Bundle {
    (
        Name::new("Archer"),
        Unit,
        Archer { angle, direction },
        Reload::ready(),
        RunScoped,
        Transform::from_translation(wall_position(angle)),
        UnitAppearance {
            sprite: None,
            color: ARCHER_COLOR,
            size: Vec2::new(ARCHER_RADIUS * 2.0, ARCHER_HEIGHT),
            shadow_radius: ARCHER_RADIUS,
        },
    )
}

/// An archer at a random spot on the wall, walking in a random direction.
pub fn random_archer(rng: &mut GameRng) -> impl Bundle + use<> {
    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let direction = if rng.random_bool(0.5) { 1.0 } else { -1.0 };
    archer(angle, direction)
}

pub fn arrow(position: Vec3, velocity: Vec3, damage: f32) -> impl Bundle {
    (
        Name::new("Arrow"),
        Arrow,
        Projectile,
        RunScoped,
        Transform::from_translation(position),
        Velocity(velocity),
        // The billboard stands on the tip and reaches back along the flight.
        Lean(-velocity),
        Collider {
            radius: ARROW_RADIUS,
            height: ARROW_HEIGHT,
        },
        Side::Player,
        Damage(damage),
        KnockbackPower(ARROW_KNOCKBACK),
        UnitAppearance {
            sprite: None,
            color: ARROW_COLOR,
            size: Vec2::new(0.15, 0.5),
            shadow_radius: 0.12,
        },
    )
}

/// How long an arrow flying at `speed` along the ground takes from `from` to `to`.
pub fn flight_time(from: Vec3, to: Vec3, speed: f32) -> f32 {
    ((to - from).with_y(0.0).length() / speed).max(MIN_FLIGHT_TIME)
}

/// The velocity that takes an arrow from `from` to `to` in `time` seconds, falling under
/// [`ARROW_GRAVITY`] on the way.
pub fn launch_velocity(from: Vec3, to: Vec3, time: f32) -> Vec3 {
    let horizontal = (to - from).with_y(0.0) / time;
    let vertical = (to.y - from.y + 0.5 * ARROW_GRAVITY * time * time) / time;
    horizontal.with_y(vertical)
}

pub struct ArchersPlugin;

impl Plugin for ArchersPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(
            Update,
            (
                (patrol, shoot).chain().in_set(GameSystems::Spawn),
                // Gravity is applied in two halves around the movement step, so that arrows
                // follow their arc exactly, whatever the frame rate.
                apply_half_gravity.in_set(GameSystems::Steer),
                apply_half_gravity
                    .after(GameSystems::Move)
                    .before(GameSystems::DetectCollisions),
                stick_landed_arrows.after(GameSystems::ResolveCollisions),
                point_arrows_along_their_flight.in_set(GameSystems::Feedback),
            ),
        )
        .init_resource::<StuckArrows>()
        .add_systems(OnEnter(GameState::Playing), forget_stuck_arrows);
    }
}

fn patrol(time: Res<Time>, mut archers: Query<(&mut Archer, &mut Transform)>) {
    let turn = ARCHER_PATROL_SPEED / WALL_RADIUS * time.delta_secs();
    for (mut archer, mut transform) in &mut archers {
        archer.angle += archer.direction * turn;
        transform.translation = wall_position(archer.angle);
    }
}

/// How much more often than the base fire rate archers shoot, with the current upgrades.
pub fn archer_fire_rate_factor(purchases: Option<&Purchases>) -> f32 {
    speed_factor(
        level(purchases, Upgrade::ArcherFireRate),
        ARCHER_FIRE_RATE_PER_LEVEL,
    )
}

/// The damage of an arrow, with the current upgrades.
pub fn arrow_damage(purchases: Option<&Purchases>) -> f32 {
    ARROW_DAMAGE + level(purchases, Upgrade::ArcherDamage) as f32 * ARROW_DAMAGE_PER_LEVEL
}

fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    mut archers: Query<(&Transform, &mut Reload), With<Archer>>,
    monsters: Query<(&Transform, Option<&Velocity>, Option<&Collider>), With<Monster>>,
    purchases: Option<Res<Purchases>>,
    mut rng: ResMut<GameRng>,
) {
    let purchases = purchases.as_deref();
    // A higher fire rate makes bows reload faster.
    let fire_rate = archer_fire_rate_factor(purchases);
    let damage = arrow_damage(purchases);
    for (transform, mut reload) in &mut archers {
        if !reload.0.tick(time.delta().mul_f32(fire_rate)).is_finished() {
            continue;
        }
        let archer = transform.translation;
        let target = monsters
            .iter()
            .map(|(monster, velocity, collider)| {
                (
                    monster.translation,
                    velocity.map_or(Vec3::ZERO, |v| v.0),
                    collider.map_or(0.0, |collider| collider.height),
                )
            })
            .filter(|(monster, ..)| {
                (monster - archer).with_y(0.0).length_squared() < ARCHER_RANGE * ARCHER_RANGE
            })
            .min_by(|(a, ..), (b, ..)| {
                a.distance_squared(archer)
                    .total_cmp(&b.distance_squared(archer))
            });
        let Some((position, velocity, height)) = target else {
            continue;
        };

        // Aim at the middle of the monster, where it will be when the arrow arrives. Where
        // that is depends on how long the arrow flies, which depends on where it's aimed, so
        // the aim is refined a few times.
        let speed = ARROW_SPEED
            * rng.random_range(1.0 - ARROW_SPEED_VARIATION..=1.0 + ARROW_SPEED_VARIATION);
        let start = archer + Vec3::Y * BOW_HEIGHT;
        let middle = position + Vec3::Y * height / 2.0;
        let mut aim = middle;
        let mut time = flight_time(start, aim, speed);
        for _ in 0..3 {
            aim = middle + velocity.with_y(0.0) * time;
            time = flight_time(start, aim, speed);
        }
        commands.spawn(arrow(start, launch_velocity(start, aim, time), damage));
        let variation = rng.random_range(
            1.0 - ARCHER_FIRE_INTERVAL_VARIATION..=1.0 + ARCHER_FIRE_INTERVAL_VARIATION,
        );
        reload
            .0
            .set_duration(ARCHER_FIRE_INTERVAL.mul_f32(variation));
        reload.0.reset();
    }
}

fn apply_half_gravity(time: Res<Time>, mut arrows: Query<&mut Velocity, With<Arrow>>) {
    let change = ARROW_GRAVITY * time.delta_secs() / 2.0;
    for mut velocity in &mut arrows {
        velocity.y -= change;
    }
}

/// Turns flying arrows to follow their arc.
fn point_arrows_along_their_flight(mut arrows: Query<(&Velocity, &mut Lean), With<Arrow>>) {
    for (velocity, mut lean) in &mut arrows {
        lean.0 = -velocity.0;
    }
}

/// Stops arrows that reach the ground where they land. They keep pointing the way they flew,
/// so they look stuck in the ground, and they no longer collide with anything.
fn stick_landed_arrows(
    mut commands: Commands,
    mut arrows: Query<(Entity, &mut Transform, &Velocity), (With<Arrow>, Without<StuckArrow>)>,
    mut stuck: ResMut<StuckArrows>,
) {
    for (arrow, mut transform, velocity) in &mut arrows {
        if transform.translation.y > 0.0 {
            continue;
        }
        transform.translation.y = 0.0;
        commands
            .entity(arrow)
            .remove::<(Velocity, Collider, Side, Projectile)>()
            .insert((Lean(-velocity.0), StuckArrow));
        stuck.0.push_back(arrow);
        // Make room by removing the oldest.
        while stuck.0.len() > MAX_STUCK_ARROWS {
            if let Some(oldest) = stuck.0.pop_front() {
                commands.entity(oldest).try_despawn();
            }
        }
    }
}

/// A new run starts without stuck arrows: the last run's were cleared with everything else.
fn forget_stuck_arrows(mut stuck: ResMut<StuckArrows>) {
    stuck.0.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monster_kinds::{GREEN_SLIME, MonsterKind};
    use crate::{
        collision::CollisionPlugin,
        combat::{CombatPlugin, Health},
        knights::knight,
        monsters::monster,
        movement::{Knockback, MovementPlugin},
    };
    use bevy::time::TimeUpdateStrategy;

    const FRAME: Duration = Duration::from_millis(20);

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(5))
            .add_plugins((MinimalPlugins, ArchersPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app
    }

    fn arrows(app: &mut App) -> Vec<Vec3> {
        app.world_mut()
            .query_filtered::<&Transform, With<Arrow>>()
            .iter(app.world())
            .map(|transform| transform.translation)
            .collect()
    }

    fn run_for(app: &mut App, duration: Duration) {
        for _ in 0..duration.div_duration_f32(FRAME).ceil() as u32 {
            app.update();
        }
    }

    /// A monster that stands still, because the monsters' own steering isn't loaded.
    fn spawn_monster(app: &mut App, position: Vec3) -> Entity {
        app.world_mut()
            .spawn(monster(MonsterKind::GreenSlime, position))
            .id()
    }

    #[test]
    fn archers_walk_along_the_top_of_the_wall() {
        let mut app = app();
        let archer = app.world_mut().spawn(archer(0.0, 1.0)).id();

        run_for(&mut app, Duration::from_secs(2));

        let position = app.world().get::<Transform>(archer).unwrap().translation;
        assert!((position.with_y(0.0).length() - WALL_RADIUS).abs() < 1e-4);
        assert_eq!(position.y, CASTLE_HEIGHT);
        assert!(position.z > 0.5, "walked counterclockwise: {position}");
    }

    #[test]
    fn archers_dont_shoot_without_a_monster_in_range() {
        let mut app = app();
        app.world_mut().spawn(archer(0.0, 1.0));
        spawn_monster(&mut app, Vec3::new(30.0, 0.0, 0.0));

        run_for(&mut app, Duration::from_secs(3));

        assert!(arrows(&mut app).is_empty());
    }

    #[test]
    fn archers_shoot_at_their_fire_rate() {
        let mut app = app();
        app.world_mut().spawn(archer(0.0, 1.0));
        spawn_monster(&mut app, Vec3::new(10.0, 0.0, 0.0));

        app.update();
        assert_eq!(arrows(&mut app).len(), 1, "a ready bow shoots right away");

        // Without movement, arrows hang in the air, so every arrow shot is still there.
        let shortest = ARCHER_FIRE_INTERVAL.mul_f32(1.0 - ARCHER_FIRE_INTERVAL_VARIATION);
        let longest = ARCHER_FIRE_INTERVAL.mul_f32(1.0 + ARCHER_FIRE_INTERVAL_VARIATION);
        run_for(&mut app, shortest - FRAME * 2);
        assert_eq!(
            arrows(&mut app).len(),
            1,
            "no second shot before the shortest interval"
        );

        run_for(&mut app, longest - shortest + FRAME * 3);
        assert_eq!(
            arrows(&mut app).len(),
            2,
            "second shot by the longest interval"
        );
    }

    #[test]
    fn arrows_fly_at_the_same_speed_whatever_the_distance() {
        let from = Vec3::new(0.0, 4.0, 0.0);
        for distance in [3.0, 8.0, 14.0] {
            let to = Vec3::new(distance, 0.6, 0.0);
            let time = flight_time(from, to, ARROW_SPEED);
            let velocity = launch_velocity(from, to, time);
            assert!((velocity.with_y(0.0).length() - ARROW_SPEED).abs() < 1e-3);
        }
    }

    #[test]
    fn arrow_speeds_vary_a_little() {
        let mut app = app();
        spawn_monster(&mut app, Vec3::new(12.0, 0.0, 0.0));
        for i in 0..20 {
            app.world_mut().spawn(archer(i as f32 * 0.01, 0.0));
        }
        app.update();

        let speeds: Vec<f32> = app
            .world_mut()
            .query_filtered::<&Velocity, With<Arrow>>()
            .iter(app.world())
            .map(|velocity| velocity.0.with_y(0.0).length())
            .collect();
        assert_eq!(speeds.len(), 20);
        let range = ARROW_SPEED * (1.0 - ARROW_SPEED_VARIATION) - 1e-3
            ..=ARROW_SPEED * (1.0 + ARROW_SPEED_VARIATION) + 1e-3;
        assert!(
            speeds.iter().all(|speed| range.contains(speed)),
            "{speeds:?}"
        );
        let lowest = speeds.iter().copied().fold(f32::MAX, f32::min);
        let highest = speeds.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            highest - lowest > ARROW_SPEED * ARROW_SPEED_VARIATION,
            "{speeds:?}"
        );
    }

    #[test]
    fn arrows_land_on_a_standing_monster() {
        let mut app = app();
        app.add_plugins(MovementPlugin);
        app.world_mut().spawn(archer(0.0, 0.0));
        let target = Vec3::new(12.0, 0.0, 3.0);
        spawn_monster(&mut app, target);

        let mut lowest_over_target = None;
        for _ in 0..60 {
            app.update();
            for position in arrows(&mut app) {
                if position.with_y(0.0).distance(target) < 0.5 {
                    lowest_over_target = Some(position.y);
                }
            }
        }

        let height = lowest_over_target.expect("an arrow passed over the target");
        assert!(
            height < GREEN_SLIME.height,
            "comes down low enough to hit: {height}"
        );
    }

    #[test]
    fn arrows_hit_a_moving_monster() {
        let mut app = app();
        app.add_plugins((MovementPlugin, CollisionPlugin, CombatPlugin));
        app.world_mut().spawn(archer(0.0, 0.0));
        let monster = spawn_monster(&mut app, Vec3::new(10.0, 0.0, -4.0));
        app.world_mut().get_mut::<Velocity>(monster).unwrap().0 = Vec3::new(0.0, 0.0, 1.5);

        // The slowest arrow's flight to the edge of the range, and a little more.
        let longest = ARCHER_RANGE / (ARROW_SPEED * (1.0 - ARROW_SPEED_VARIATION));
        run_for(&mut app, Duration::from_secs_f32(longest + 0.2));

        let health = app.world().get::<Health>(monster).unwrap().0;
        assert_eq!(health, GREEN_SLIME.health - ARROW_DAMAGE);
    }

    #[test]
    fn an_arrow_damages_and_pushes_a_monster_and_is_used_up() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let monster = spawn_monster(&mut app, Vec3::new(5.0, 0.0, 0.0));
        let arrow = app
            .world_mut()
            .spawn(arrow(
                Vec3::new(5.0, 0.5, 0.0),
                Vec3::new(10.0, -5.0, 0.0),
                ARROW_DAMAGE,
            ))
            .id();

        app.update();

        assert_eq!(
            app.world().get::<Health>(monster).unwrap().0,
            GREEN_SLIME.health - ARROW_DAMAGE
        );
        let push = app.world().get::<Knockback>(monster).unwrap().0;
        assert!(
            push.x > 0.0 && push.z == 0.0,
            "pushed along the flight: {push}"
        );
        assert!(app.world().get_entity(arrow).is_err());
    }

    #[test]
    fn arrows_fly_through_player_units() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let knight = app.world_mut().spawn(knight(Vec3::new(5.0, 0.0, 0.0))).id();
        let arrow = app
            .world_mut()
            .spawn(arrow(
                Vec3::new(5.0, 0.5, 0.0),
                Vec3::new(10.0, 0.0, 0.0),
                ARROW_DAMAGE,
            ))
            .id();

        app.update();

        assert!(app.world().get_entity(arrow).is_ok());
        assert_eq!(app.world().get::<Knockback>(knight).unwrap().0, Vec3::ZERO);
    }

    #[test]
    fn an_arrow_high_above_a_monster_passes_over_it() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let monster = spawn_monster(&mut app, Vec3::new(5.0, 0.0, 0.0));
        let arrow = app
            .world_mut()
            .spawn(arrow(
                Vec3::new(5.0, 3.0, 0.0),
                Vec3::new(10.0, 0.0, 0.0),
                ARROW_DAMAGE,
            ))
            .id();

        app.update();

        assert_eq!(
            app.world().get::<Health>(monster).unwrap().0,
            GREEN_SLIME.health
        );
        assert!(app.world().get_entity(arrow).is_ok());
    }

    fn landed_arrow(app: &mut App) -> Entity {
        app.add_plugins(MovementPlugin);
        let arrow = app
            .world_mut()
            .spawn(arrow(
                Vec3::new(5.0, 0.5, 0.0),
                Vec3::new(1.0, -5.0, 0.0),
                ARROW_DAMAGE,
            ))
            .id();
        run_for(app, Duration::from_millis(300));
        arrow
    }

    #[test]
    fn flying_arrows_point_along_their_flight() {
        let mut app = app();
        app.add_plugins(MovementPlugin);
        let arrow = app
            .world_mut()
            .spawn(arrow(
                Vec3::new(0.0, 5.0, 0.0),
                Vec3::new(10.0, 5.0, 0.0),
                ARROW_DAMAGE,
            ))
            .id();

        for _ in 0..20 {
            app.update();
            let velocity = app.world().get::<Velocity>(arrow).unwrap().0;
            let lean = app.world().get::<Lean>(arrow).unwrap().0;
            assert_eq!(lean, -velocity, "the tail trails behind the tip");
        }
    }

    #[test]
    fn missed_arrows_stick_where_they_land() {
        let mut app = app();
        let arrow = landed_arrow(&mut app);
        let landed = app.world().get::<Transform>(arrow).unwrap().translation;

        run_for(&mut app, Duration::from_secs(1));

        let position = app.world().get::<Transform>(arrow).unwrap().translation;
        assert_eq!(position, landed);
        assert_eq!(position.y, 0.0);
        assert!(app.world().get::<StuckArrow>(arrow).is_some());
        let lean = app.world().get::<Lean>(arrow).unwrap().0;
        assert!(
            lean.x < 0.0 && lean.y > 0.0,
            "leans back the way it came: {lean}"
        );
    }

    #[test]
    fn stuck_arrows_dont_hit_monsters() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let arrow = landed_arrow(&mut app);
        let position = app.world().get::<Transform>(arrow).unwrap().translation;
        let monster = spawn_monster(&mut app, position);

        run_for(&mut app, Duration::from_millis(200));

        assert_eq!(
            app.world().get::<Health>(monster).unwrap().0,
            GREEN_SLIME.health
        );
        assert!(app.world().get_entity(arrow).is_ok());
    }

    fn stuck_count(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<StuckArrow>>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn stuck_arrows_stay() {
        let mut app = app();
        let arrow = landed_arrow(&mut app);
        let step = Duration::from_millis(250);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step));

        // Ten minutes later, twice as long as arrows used to last.
        for _ in 0..4 * 60 * 10 {
            app.update();
        }

        assert!(app.world().get_entity(arrow).is_ok());
    }

    #[test]
    fn a_new_run_starts_without_stuck_arrows() {
        let mut app = app();
        landed_arrow(&mut app);
        assert_eq!(app.world().resource::<StuckArrows>().0.len(), 1);

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert!(app.world().resource::<StuckArrows>().0.is_empty());
    }

    #[test]
    fn the_oldest_stuck_arrows_make_room_for_new_ones() {
        let mut app = app();
        app.add_plugins(MovementPlugin);
        let landing = |x: f32| {
            arrow(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, -5.0, 0.0),
                ARROW_DAMAGE,
            )
        };
        // A full field of stuck arrows, landing a few at a time.
        let mut first = Vec::new();
        for batch in 0..MAX_STUCK_ARROWS / 100 {
            let arrows: Vec<Entity> = (0..100)
                .map(|i| {
                    app.world_mut()
                        .spawn(landing((batch * 100 + i) as f32 * 0.01))
                        .id()
                })
                .collect();
            first.extend(arrows);
            app.update();
        }
        assert_eq!(stuck_count(&mut app), MAX_STUCK_ARROWS);

        // Two more land.
        app.world_mut().spawn(landing(-1.0));
        app.world_mut().spawn(landing(-2.0));
        app.update();

        assert_eq!(stuck_count(&mut app), MAX_STUCK_ARROWS);
        let gone: Vec<usize> = (0..MAX_STUCK_ARROWS)
            .filter(|&i| app.world().get_entity(first[i]).is_err())
            .collect();
        // Two of the first batch, which landed together before all others.
        assert_eq!(gone.len(), 2);
        assert!(gone.iter().all(|&i| i < 100), "the oldest go: {gone:?}");
    }

    fn set_level(app: &mut App, upgrade: Upgrade, level: u32) {
        let mut purchases = Purchases::default();
        purchases.set_bought(upgrade, level);
        app.insert_resource(purchases);
    }

    fn shots_in(app: &mut App, duration: Duration) -> usize {
        spawn_monster(app, Vec3::new(10.0, 0.0, 0.0));
        app.world_mut().spawn(archer(0.0, 0.0));
        let mut arrows = std::collections::HashSet::new();
        for _ in 0..duration.div_duration_f32(FRAME).ceil() as u32 {
            app.update();
            arrows.extend(
                app.world_mut()
                    .query_filtered::<Entity, With<Arrow>>()
                    .iter(app.world()),
            );
        }
        arrows.len()
    }

    #[test]
    fn reload_times_vary_a_little() {
        let mut app = app();
        spawn_monster(&mut app, Vec3::new(10.0, 0.0, 0.0));
        let archers: Vec<Entity> = (0..20)
            .map(|i| app.world_mut().spawn(archer(i as f32 * 0.01, 0.0)).id())
            .collect();
        app.update();

        let reloads: Vec<Duration> = archers
            .iter()
            .map(|&archer| app.world().get::<Reload>(archer).unwrap().0.duration())
            .collect();
        let shortest = ARCHER_FIRE_INTERVAL.mul_f32(1.0 - ARCHER_FIRE_INTERVAL_VARIATION);
        let longest = ARCHER_FIRE_INTERVAL.mul_f32(1.0 + ARCHER_FIRE_INTERVAL_VARIATION);
        assert!(
            reloads
                .iter()
                .all(|reload| (shortest..=longest).contains(reload))
        );
        let spread = *reloads.iter().max().unwrap() - *reloads.iter().min().unwrap();
        assert!(spread > ARCHER_FIRE_INTERVAL / 10, "{reloads:?}");
    }

    #[test]
    fn fire_rate_upgrades_make_archers_shoot_more_often() {
        let duration = ARCHER_FIRE_INTERVAL * 10;
        let mut base = app();
        let base_shots = shots_in(&mut base, duration);
        let mut upgraded = app();
        set_level(&mut upgraded, Upgrade::ArcherFireRate, 5);
        let upgraded_shots = shots_in(&mut upgraded, duration);

        // 50% faster: about 15 shots instead of 10, plus the first shot right away. Reloads
        // vary a little, so the counts do too.
        assert!((9..=12).contains(&base_shots), "{base_shots}");
        assert!(upgraded_shots >= 14, "{upgraded_shots}");
    }

    #[test]
    fn damage_upgrades_make_arrows_hit_harder() {
        let mut app = app();
        set_level(&mut app, Upgrade::ArcherDamage, 2);
        spawn_monster(&mut app, Vec3::new(10.0, 0.0, 0.0));
        app.world_mut().spawn(archer(0.0, 0.0));
        app.update();

        let damage = app
            .world_mut()
            .query_filtered::<&Damage, With<Arrow>>()
            .single(app.world())
            .unwrap()
            .0;
        assert_eq!(damage, ARROW_DAMAGE + 2.0 * ARROW_DAMAGE_PER_LEVEL);
    }
}
