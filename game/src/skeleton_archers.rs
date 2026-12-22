//! Skeleton archers and their bones (see `docs/gdd/combat.md`).
//!
//! Skeleton archers walk around the ritual circle, and climb the corner towers once there are
//! some, which gives them more range. Whenever they have a bone ready
//! and a monster is in range, they throw it in an arc, aimed at where the monster
//! will be when the bone comes down. Bones fly at about the same speed along the ground,
//! whatever the distance, with a little random variation. Bones only hit what they pass
//! through on the way down (see ADR 0002). Bones spin while they fly. Bones that miss
//! bounce a little, stay lying on the ground and no longer hit anything. They stay until too many have piled up,
//! and then the oldest ones make room.

use std::{collections::VecDeque, time::Duration};

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameState, GameSystems, RunScoped, Unit,
    billboard::{Pose, UnitAppearance},
    collision::{Collider, Side},
    combat::{Damage, Kills, KnockbackPower, Projectile, ThrownBy},
    configure_game_systems,
    monsters::Monster,
    movement::Velocity,
    random::GameRng,
    shop::{Purchases, standing_towers},
    tiers::{
        CORNER_TOWER_PATROL_RADIUS, CORNER_TOWER_SPOTS, CORNER_TOWER_TOP, corner_tower_position,
    },
    upgrades::{Upgrade, level, speed_factor},
};

/// How far archers throw from the ground, in world units.
pub const CIRCLE_RANGE: f32 = 12.0;
/// How far they throw from a corner tower.
pub const CORNER_TOWER_RANGE: f32 = 16.0;
/// Archers on the ground walk on a circle with this radius.
pub const CIRCLE_PATROL_RADIUS: f32 = 2.4;
/// Average time between two throws of the same skeleton archer.
pub const SKELETON_ARCHER_FIRE_INTERVAL: Duration = Duration::from_millis(1200);
/// Each reload takes the average time times a random factor between 1 minus and 1 plus
/// this, so skeleton archers don't throw in lockstep.
pub const SKELETON_ARCHER_FIRE_INTERVAL_VARIATION: f32 = 0.1;
/// Walking speed along the wall, in world units per second.
pub const SKELETON_ARCHER_PATROL_SPEED: f32 = 1.0;
pub const SKELETON_ARCHER_RADIUS: f32 = 0.4;
pub const SKELETON_ARCHER_HEIGHT: f32 = 1.4;
const SKELETON_ARCHER_COLOR: Color = Color::srgb(0.30, 0.75, 0.80);

/// Each level of the fire rate upgrade adds this much of the base fire rate.
pub const SKELETON_ARCHER_FIRE_RATE_PER_LEVEL: f32 = 0.1;

pub const BONE_DAMAGE: f32 = 1.0;
/// Each level of the skeleton archers' damage upgrade adds this much damage to their bones.
pub const BONE_DAMAGE_PER_LEVEL: f32 = 1.0;
/// How far a bone pushes the monster it hits, in world units.
pub const BONE_KNOCKBACK: f32 = 1.0;
/// How fast bones fly along the ground, in world units per second, however far away the
/// target is. Far throws take longer and fly higher.
pub const BONE_SPEED: f32 = 14.0;
/// Each bone's speed is the base speed times a random factor between 1 minus and 1 plus
/// this.
pub const BONE_SPEED_VARIATION: f32 = 0.1;
/// Even point-blank throws stay in the air at least this long, so they still arc a little.
const MIN_FLIGHT_TIME: f32 = 0.1;
/// Downward acceleration of bones, in world units per second squared.
pub const BONE_GRAVITY: f32 = 20.0;
pub const BONE_RADIUS: f32 = 0.15;
pub const BONE_HEIGHT: f32 = 0.15;
/// At most this many bones stay on the ground at once. When another one lands, the
/// oldest one makes room, so long runs stay smooth.
pub const MAX_LANDED_BONES: usize = 1000;
/// How fast bones spin in flight, in radians per second. That's about two and a half turns.
pub const BONE_SPIN_SPEED: f32 = 16.0;
/// How much of its falling speed a bone keeps as upward speed when it bounces.
pub const BONE_BOUNCINESS: f32 = 0.35;
/// How much of its speed along the ground a bone keeps after each bounce.
pub const BONE_BOUNCE_FRICTION: f32 = 0.4;
/// Once a bone would bounce up slower than this, it settles.
const BONE_SETTLE_SPEED: f32 = 1.2;
const BONE_COLOR: Color = Color::srgb(0.90, 0.88, 0.80);
/// Bones leave the hand this high above the skeleton archer's feet.
const THROW_HEIGHT: f32 = 1.0;

/// A skeleton archer on the castle wall.
#[derive(Component, Debug)]
pub struct SkeletonArcher {
    /// Where on the wall the skeleton archer is, as an angle around the castle.
    pub angle: f32,
    /// 1 to walk counterclockwise along the wall, -1 to walk clockwise.
    pub direction: f32,
    /// Which building the skeleton archer stands on.
    pub post: Post,
}

/// Where a skeleton archer stands guard.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Post {
    /// On the ground, around the ritual circle.
    #[default]
    Circle,
    /// On top of the corner tower with this number.
    CornerTower(u32),
}

impl Post {
    /// How far away on the ground archers hit monsters from here, in world units. They see
    /// farther from higher up.
    pub fn range(self) -> f32 {
        match self {
            Post::Circle => CIRCLE_RANGE,
            Post::CornerTower(_) => CORNER_TOWER_RANGE,
        }
    }

    /// The middle of the circle archers walk on, and its radius.
    fn patrol(self) -> (Vec3, f32) {
        match self {
            Post::Circle => (Vec3::ZERO, CIRCLE_PATROL_RADIUS),
            Post::CornerTower(index) => (
                corner_tower_position(index) + Vec3::Y * CORNER_TOWER_TOP,
                CORNER_TOWER_PATROL_RADIUS,
            ),
        }
    }
}

/// The corner tower with the fewest archers that still has room, or the circle if there's
/// none. Archers stand at the posts in `taken`, and there are `towers` corner towers.
pub fn free_post(taken: &[Post], towers: u32) -> Post {
    let archers = |post: Post| taken.iter().filter(|taken| **taken == post).count() as u32;
    (0..towers)
        .map(Post::CornerTower)
        .filter(|post| archers(*post) < CORNER_TOWER_SPOTS)
        .min_by_key(|post| archers(*post))
        .unwrap_or(Post::Circle)
}

/// Counts down until a skeleton archer can throw again.
#[derive(Component, Debug)]
pub struct Reload(pub Timer);

impl Reload {
    /// A bone that can be thrown right away.
    fn ready() -> Self {
        let mut timer = Timer::new(SKELETON_ARCHER_FIRE_INTERVAL, TimerMode::Once);
        timer.tick(SKELETON_ARCHER_FIRE_INTERVAL);
        Self(timer)
    }
}

/// Marks a bone, in flight or lying on the ground.
#[derive(Component, Debug, Default)]
pub struct Bone;

/// Marks a bone lying on the ground.
#[derive(Component, Debug, Default)]
pub struct LandedBone;

/// The bones lying on the ground this run, oldest first.
#[derive(Resource, Debug, Default)]
pub struct LandedBones(pub VecDeque<Entity>);

/// Where at its post in the given tier a skeleton archer at `angle` stands.
pub fn wall_position(angle: f32, post: Post) -> Vec3 {
    let (center, radius) = post.patrol();
    center + Vec3::new(angle.cos(), 0.0, angle.sin()) * radius
}

/// Everything a skeleton archer at the ritual circle needs, standing at `angle`,
/// walking in `direction` (1 or -1).
pub fn skeleton_archer(angle: f32, direction: f32) -> impl Bundle + use<> {
    skeleton_archer_at(Post::Circle, angle, direction)
}

/// Like [`skeleton_archer`], but at any post.
pub fn skeleton_archer_at(post: Post, angle: f32, direction: f32) -> impl Bundle + use<> {
    (
        Name::new("Skeleton archer"),
        Unit,
        SkeletonArcher {
            angle,
            direction,
            post,
        },
        Reload::ready(),
        Kills::default(),
        RunScoped,
        Transform::from_translation(wall_position(angle, post)),
        UnitAppearance {
            sprite: None,
            color: SKELETON_ARCHER_COLOR,
            size: Vec2::new(SKELETON_ARCHER_RADIUS * 2.0, SKELETON_ARCHER_HEIGHT),
            shadow_radius: SKELETON_ARCHER_RADIUS,
        },
    )
}

/// A skeleton archer at a random spot of its `post`, walking in a random direction.
pub fn random_skeleton_archer(rng: &mut GameRng, post: Post) -> impl Bundle + use<> {
    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let direction = if rng.random_bool(0.5) { 1.0 } else { -1.0 };
    skeleton_archer_at(post, angle, direction)
}

pub fn bone(position: Vec3, velocity: Vec3, damage: f32) -> impl Bundle {
    (
        Name::new("Bone"),
        Bone,
        Projectile,
        RunScoped,
        Transform::from_translation(position),
        Velocity(velocity),
        Pose::Spinning(0.0),
        Collider {
            radius: BONE_RADIUS,
            height: BONE_HEIGHT,
        },
        Side::Player,
        Damage(damage),
        KnockbackPower(BONE_KNOCKBACK),
        UnitAppearance {
            sprite: None,
            color: BONE_COLOR,
            size: Vec2::new(0.15, 0.5),
            shadow_radius: 0.12,
        },
    )
}

/// How long a bone flying at `speed` along the ground takes from `from` to `to`.
pub fn flight_time(from: Vec3, to: Vec3, speed: f32) -> f32 {
    ((to - from).with_y(0.0).length() / speed).max(MIN_FLIGHT_TIME)
}

/// The velocity that takes a bone from `from` to `to` in `time` seconds, falling under
/// [`BONE_GRAVITY`] on the way.
pub fn launch_velocity(from: Vec3, to: Vec3, time: f32) -> Vec3 {
    let horizontal = (to - from).with_y(0.0) / time;
    let vertical = (to.y - from.y + 0.5 * BONE_GRAVITY * time * time) / time;
    horizontal.with_y(vertical)
}

pub struct SkeletonArchersPlugin;

impl Plugin for SkeletonArchersPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(
            Update,
            (
                (climb_towers, patrol, throw_bones)
                    .chain()
                    .in_set(GameSystems::Spawn),
                // Gravity is applied in two halves around the movement step, so that bones
                // follow their arc exactly, whatever the frame rate.
                apply_half_gravity.in_set(GameSystems::Steer),
                apply_half_gravity
                    .after(GameSystems::Move)
                    .before(GameSystems::DetectCollisions),
                land_bones.after(GameSystems::ResolveCollisions),
                spin_bones.in_set(GameSystems::Feedback),
            ),
        )
        .init_resource::<LandedBones>()
        .add_systems(OnEnter(GameState::Playing), forget_landed_bones);
    }
}

/// Archers on the ground climb corner towers as soon as there's room, such as on a new one.
fn climb_towers(mut archers: Query<&mut SkeletonArcher>, purchases: Option<Res<Purchases>>) {
    let towers = standing_towers(purchases.as_deref());
    let mut taken: Vec<Post> = archers.iter().map(|archer| archer.post).collect();
    for mut archer in &mut archers {
        if archer.post != Post::Circle {
            continue;
        }
        let post = free_post(&taken, towers);
        if post == Post::Circle {
            return;
        }
        archer.post = post;
        taken.push(post);
    }
}

fn patrol(time: Res<Time>, mut skeleton_archers: Query<(&mut SkeletonArcher, &mut Transform)>) {
    for (mut skeleton_archer, mut transform) in &mut skeleton_archers {
        let (_, radius) = skeleton_archer.post.patrol();
        let turn = SKELETON_ARCHER_PATROL_SPEED / radius * time.delta_secs();
        skeleton_archer.angle += skeleton_archer.direction * turn;
        transform.translation = wall_position(skeleton_archer.angle, skeleton_archer.post);
    }
}

/// How much more often than the base fire rate skeleton archers throw, with the current
/// upgrades.
pub fn skeleton_archer_fire_rate_factor(purchases: Option<&Purchases>) -> f32 {
    speed_factor(
        level(purchases, Upgrade::SkeletonArcherFireRate),
        SKELETON_ARCHER_FIRE_RATE_PER_LEVEL,
    )
}

/// The damage of a bone, with the current upgrades.
pub fn bone_damage(purchases: Option<&Purchases>) -> f32 {
    BONE_DAMAGE + level(purchases, Upgrade::SkeletonArcherDamage) as f32 * BONE_DAMAGE_PER_LEVEL
}

fn throw_bones(
    mut commands: Commands,
    time: Res<Time>,
    mut skeleton_archers: Query<(Entity, &Transform, &mut Reload, &SkeletonArcher)>,
    monsters: Query<(&Transform, Option<&Velocity>, Option<&Collider>), With<Monster>>,
    purchases: Option<Res<Purchases>>,
    mut rng: ResMut<GameRng>,
) {
    let purchases = purchases.as_deref();
    // A higher fire rate makes the next bone ready faster.
    let fire_rate = skeleton_archer_fire_rate_factor(purchases);
    let damage = bone_damage(purchases);
    for (thrower, transform, mut reload, archer) in &mut skeleton_archers {
        let range = archer.post.range();
        if !reload.0.tick(time.delta().mul_f32(fire_rate)).is_finished() {
            continue;
        }
        let skeleton_archer = transform.translation;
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
                (monster - skeleton_archer).with_y(0.0).length_squared() < range * range
            })
            .min_by(|(a, ..), (b, ..)| {
                a.distance_squared(skeleton_archer)
                    .total_cmp(&b.distance_squared(skeleton_archer))
            });
        let Some((position, velocity, height)) = target else {
            continue;
        };

        // Aim at the middle of the monster, where it will be when the bone arrives. Where
        // that is depends on how long the bone flies, which depends on where it's aimed, so
        // the aim is refined a few times.
        let speed =
            BONE_SPEED * rng.random_range(1.0 - BONE_SPEED_VARIATION..=1.0 + BONE_SPEED_VARIATION);
        let start = skeleton_archer + Vec3::Y * THROW_HEIGHT;
        let middle = position + Vec3::Y * height / 2.0;
        let mut aim = middle;
        let mut time = flight_time(start, aim, speed);
        for _ in 0..3 {
            aim = middle + velocity.with_y(0.0) * time;
            time = flight_time(start, aim, speed);
        }
        commands.spawn((
            bone(start, launch_velocity(start, aim, time), damage),
            ThrownBy(thrower),
        ));
        let variation = rng.random_range(
            1.0 - SKELETON_ARCHER_FIRE_INTERVAL_VARIATION
                ..=1.0 + SKELETON_ARCHER_FIRE_INTERVAL_VARIATION,
        );
        reload
            .0
            .set_duration(SKELETON_ARCHER_FIRE_INTERVAL.mul_f32(variation));
        reload.0.reset();
    }
}

fn apply_half_gravity(time: Res<Time>, mut bones: Query<&mut Velocity, With<Bone>>) {
    let change = BONE_GRAVITY * time.delta_secs() / 2.0;
    for mut velocity in &mut bones {
        velocity.y -= change;
    }
}

/// Spins flying bones forward: clockwise when they fly to the right, counterclockwise when
/// they fly to the left. The camera looks toward -Z, so right on screen is +X.
fn spin_bones(time: Res<Time>, mut bones: Query<(&Velocity, &mut Pose), With<Bone>>) {
    let turn = BONE_SPIN_SPEED * time.delta_secs();
    for (velocity, mut pose) in &mut bones {
        if let Pose::Spinning(angle) = &mut *pose {
            *angle -= turn.copysign(velocity.x);
        }
    }
}

/// Bones that reach the ground can no longer hit anything. They bounce a little, and then
/// lie flat where they are, turned however they were spinning.
fn land_bones(
    mut commands: Commands,
    mut bones: Query<
        (Entity, &mut Transform, &mut Velocity, &mut Pose),
        (With<Bone>, Without<LandedBone>, Without<CarriedBone>),
    >,
    mut landed: ResMut<LandedBones>,
) {
    for (bone, mut transform, mut velocity, mut pose) in &mut bones {
        if transform.translation.y > 0.0 || velocity.y > 0.0 {
            continue;
        }
        transform.translation.y = 0.0;
        commands
            .entity(bone)
            .remove::<(Collider, Side, Projectile)>();

        let up = -velocity.y * BONE_BOUNCINESS;
        if up >= BONE_SETTLE_SPEED {
            velocity.0 = (velocity.0 * BONE_BOUNCE_FRICTION).with_y(up);
            continue;
        }

        if let Pose::Spinning(angle) = *pose {
            *pose = Pose::Lying(angle);
        }
        commands
            .entity(bone)
            .remove::<Velocity>()
            .insert(LandedBone);
        landed.0.push_back(bone);
        // Make room by removing the oldest.
        while landed.0.len() > MAX_LANDED_BONES {
            if let Some(oldest) = landed.0.pop_front() {
                commands.entity(oldest).try_despawn();
            }
        }
    }
}

/// A bone that something carries around.
#[derive(Component, Debug)]
pub struct CarriedBone;

/// Takes a landed bone off the ground, for whoever carries it to move it along.
pub fn pick_up_bone(commands: &mut Commands, landed: &mut LandedBones, bone: Entity) {
    landed.0.retain(|other| *other != bone);
    commands
        .entity(bone)
        .remove::<LandedBone>()
        // It isn't moving on its own, so it doesn't spin. This just holds it sideways.
        .insert((CarriedBone, Pose::Spinning(std::f32::consts::FRAC_PI_2)));
}

/// Puts a carried bone back on the ground below `position`.
pub fn drop_bone(commands: &mut Commands, landed: &mut LandedBones, bone: Entity, position: Vec3) {
    landed.0.push_back(bone);
    commands.entity(bone).remove::<CarriedBone>().insert((
        LandedBone,
        Pose::Lying(std::f32::consts::FRAC_PI_2),
        Transform::from_translation(position.with_y(0.0)),
    ));
}

/// A new run starts without landed bones: the last run's were cleared with everything else.
fn forget_landed_bones(mut landed: ResMut<LandedBones>) {
    landed.0.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monster_kinds::{GREEN_SLIME, MonsterKind};
    use crate::{
        collision::CollisionPlugin,
        combat::{CombatPlugin, Health},
        ghouls::ghoul,
        monsters::monster,
        movement::{Knockback, MovementPlugin},
        tiers::{StartingTier, Tier},
    };
    use bevy::time::TimeUpdateStrategy;

    const FRAME: Duration = Duration::from_millis(20);

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(5))
            .insert_resource(StartingTier(Tier::Castle))
            .add_plugins((MinimalPlugins, SkeletonArchersPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app
    }

    fn bones(app: &mut App) -> Vec<Vec3> {
        app.world_mut()
            .query_filtered::<&Transform, With<Bone>>()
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
    fn skeleton_archers_walk_around_the_circle() {
        let mut app = app();
        let skeleton_archer = app.world_mut().spawn(skeleton_archer(0.0, 1.0)).id();

        run_for(&mut app, Duration::from_secs(2));

        let position = app
            .world()
            .get::<Transform>(skeleton_archer)
            .unwrap()
            .translation;
        assert!((position.with_y(0.0).length() - CIRCLE_PATROL_RADIUS).abs() < 1e-4);
        assert_eq!(position.y, 0.0);
        assert!(position.z > 0.5, "walked counterclockwise: {position}");
    }

    #[test]
    fn skeleton_archers_dont_throw_without_a_monster_in_range() {
        let mut app = app();
        app.world_mut().spawn(skeleton_archer(0.0, 1.0));
        spawn_monster(&mut app, Vec3::new(30.0, 0.0, 0.0));

        run_for(&mut app, Duration::from_secs(3));

        assert!(bones(&mut app).is_empty());
    }

    #[test]
    fn skeleton_archers_throw_at_their_fire_rate() {
        let mut app = app();
        app.world_mut().spawn(skeleton_archer(0.0, 1.0));
        spawn_monster(&mut app, Vec3::new(10.0, 0.0, 0.0));

        app.update();
        assert_eq!(
            bones(&mut app).len(),
            1,
            "a ready bone is thrown right away"
        );

        // Without movement, bones hang in the air, so every bone thrown is still there.
        let shortest =
            SKELETON_ARCHER_FIRE_INTERVAL.mul_f32(1.0 - SKELETON_ARCHER_FIRE_INTERVAL_VARIATION);
        let longest =
            SKELETON_ARCHER_FIRE_INTERVAL.mul_f32(1.0 + SKELETON_ARCHER_FIRE_INTERVAL_VARIATION);
        run_for(&mut app, shortest - FRAME * 2);
        assert_eq!(
            bones(&mut app).len(),
            1,
            "no second throw before the shortest interval"
        );

        run_for(&mut app, longest - shortest + FRAME * 3);
        assert_eq!(
            bones(&mut app).len(),
            2,
            "second throw by the longest interval"
        );
    }

    #[test]
    fn bones_fly_at_the_same_speed_whatever_the_distance() {
        let from = Vec3::new(0.0, 4.0, 0.0);
        for distance in [3.0, 8.0, 14.0] {
            let to = Vec3::new(distance, 0.6, 0.0);
            let time = flight_time(from, to, BONE_SPEED);
            let velocity = launch_velocity(from, to, time);
            assert!((velocity.with_y(0.0).length() - BONE_SPEED).abs() < 1e-3);
        }
    }

    #[test]
    fn bone_speeds_vary_a_little() {
        let mut app = app();
        spawn_monster(&mut app, Vec3::new(12.0, 0.0, 0.0));
        for i in 0..20 {
            app.world_mut().spawn(skeleton_archer(i as f32 * 0.01, 0.0));
        }
        app.update();

        let speeds: Vec<f32> = app
            .world_mut()
            .query_filtered::<&Velocity, With<Bone>>()
            .iter(app.world())
            .map(|velocity| velocity.0.with_y(0.0).length())
            .collect();
        assert_eq!(speeds.len(), 20);
        let range = BONE_SPEED * (1.0 - BONE_SPEED_VARIATION) - 1e-3
            ..=BONE_SPEED * (1.0 + BONE_SPEED_VARIATION) + 1e-3;
        assert!(
            speeds.iter().all(|speed| range.contains(speed)),
            "{speeds:?}"
        );
        let lowest = speeds.iter().copied().fold(f32::MAX, f32::min);
        let highest = speeds.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            highest - lowest > BONE_SPEED * BONE_SPEED_VARIATION,
            "{speeds:?}"
        );
    }

    #[test]
    fn bones_land_on_a_standing_monster() {
        let mut app = app();
        app.add_plugins(MovementPlugin);
        app.world_mut().spawn(skeleton_archer(0.0, 0.0));
        let target = Vec3::new(12.0, 0.0, 3.0);
        spawn_monster(&mut app, target);

        let mut lowest_over_target = None;
        for _ in 0..60 {
            app.update();
            for position in bones(&mut app) {
                if position.with_y(0.0).distance(target) < 0.5 {
                    lowest_over_target = Some(position.y);
                }
            }
        }

        let height = lowest_over_target.expect("a bone passed over the target");
        assert!(
            height < GREEN_SLIME.height,
            "comes down low enough to hit: {height}"
        );
    }

    #[test]
    fn bones_hit_a_moving_monster() {
        let mut app = app();
        app.add_plugins((MovementPlugin, CollisionPlugin, CombatPlugin));
        app.world_mut().spawn(skeleton_archer(0.0, 0.0));
        let monster = spawn_monster(&mut app, Vec3::new(10.0, 0.0, -4.0));
        app.world_mut().get_mut::<Velocity>(monster).unwrap().0 = Vec3::new(0.0, 0.0, 1.5);

        // The slowest bone's flight to the edge of the range, and a little more.
        let longest = CORNER_TOWER_RANGE / (BONE_SPEED * (1.0 - BONE_SPEED_VARIATION));
        run_for(&mut app, Duration::from_secs_f32(longest + 0.2));

        let health = app.world().get::<Health>(monster).unwrap().0;
        assert_eq!(health, GREEN_SLIME.health - BONE_DAMAGE);
    }

    #[test]
    fn an_bone_damages_and_pushes_a_monster_and_is_used_up() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let monster = spawn_monster(&mut app, Vec3::new(5.0, 0.0, 0.0));
        let bone = app
            .world_mut()
            .spawn(bone(
                Vec3::new(5.0, 0.5, 0.0),
                Vec3::new(10.0, -5.0, 0.0),
                BONE_DAMAGE,
            ))
            .id();

        app.update();

        assert_eq!(
            app.world().get::<Health>(monster).unwrap().0,
            GREEN_SLIME.health - BONE_DAMAGE
        );
        let push = app.world().get::<Knockback>(monster).unwrap().0;
        assert!(
            push.x > 0.0 && push.z == 0.0,
            "pushed along the flight: {push}"
        );
        assert!(app.world().get_entity(bone).is_err());
    }

    #[test]
    fn a_bones_kill_counts_for_whoever_threw_it() {
        let mut app = app();
        app.add_plugins((MovementPlugin, CollisionPlugin, CombatPlugin));
        let thrower = app.world_mut().spawn(skeleton_archer(0.0, 0.0)).id();
        // Too far away to throw anything.
        let other = app
            .world_mut()
            .spawn(skeleton_archer(std::f32::consts::PI, 0.0))
            .id();
        let monster = spawn_monster(&mut app, Vec3::new(12.0, 0.0, 0.0));
        app.world_mut().get_mut::<Health>(monster).unwrap().0 = BONE_DAMAGE;

        run_for(&mut app, Duration::from_secs(2));

        assert!(app.world().get_entity(monster).is_err(), "it died");
        assert_eq!(app.world().get::<Kills>(thrower), Some(&Kills(1)));
        assert_eq!(app.world().get::<Kills>(other), Some(&Kills(0)));
    }

    #[test]
    fn bones_fly_through_player_units() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let ghoul = app.world_mut().spawn(ghoul(Vec3::new(5.0, 0.0, 0.0))).id();
        let bone = app
            .world_mut()
            .spawn(bone(
                Vec3::new(5.0, 0.5, 0.0),
                Vec3::new(10.0, 0.0, 0.0),
                BONE_DAMAGE,
            ))
            .id();

        app.update();

        assert!(app.world().get_entity(bone).is_ok());
        assert_eq!(app.world().get::<Knockback>(ghoul).unwrap().0, Vec3::ZERO);
    }

    #[test]
    fn an_bone_high_above_a_monster_passes_over_it() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let monster = spawn_monster(&mut app, Vec3::new(5.0, 0.0, 0.0));
        let bone = app
            .world_mut()
            .spawn(bone(
                Vec3::new(5.0, 3.0, 0.0),
                Vec3::new(10.0, 0.0, 0.0),
                BONE_DAMAGE,
            ))
            .id();

        app.update();

        assert_eq!(
            app.world().get::<Health>(monster).unwrap().0,
            GREEN_SLIME.health
        );
        assert!(app.world().get_entity(bone).is_ok());
    }

    fn landed_bone(app: &mut App) -> Entity {
        app.add_plugins(MovementPlugin);
        let bone = app
            .world_mut()
            .spawn(bone(
                Vec3::new(5.0, 0.5, 0.0),
                Vec3::new(1.0, -5.0, 0.0),
                BONE_DAMAGE,
            ))
            .id();
        run_for(app, Duration::from_secs(1));
        bone
    }

    fn pose(app: &App, bone: Entity) -> Pose {
        *app.world().get::<Pose>(bone).unwrap()
    }

    #[test]
    fn bones_spin_while_flying_and_stop_once_they_land() {
        let mut app = app();
        app.add_plugins(MovementPlugin);
        let bone = app
            .world_mut()
            .spawn(bone(
                Vec3::new(0.0, 2.0, 0.0),
                Vec3::new(5.0, 0.0, 0.0),
                BONE_DAMAGE,
            ))
            .id();
        // The first frame has no time step.
        app.update();

        let mut last = 0.0;
        let mut flying_frames = 0;
        let landed = loop {
            app.update();
            match pose(&app, bone) {
                Pose::Spinning(angle) => {
                    assert!(angle < last, "keeps turning clockwise: {angle}");
                    last = angle;
                    flying_frames += 1;
                    assert!(flying_frames < 100, "never landed");
                }
                lying => break lying,
            }
        };
        assert!(flying_frames > 5, "{flying_frames}");
        // It may turn once more in the frame it lands.
        let step = BONE_SPIN_SPEED * FRAME.as_secs_f32() + 1e-3;
        assert!(
            matches!(landed, Pose::Lying(angle) if (last - step..=last).contains(&angle)),
            "lies the way it was turned: {landed:?} after {last}"
        );

        run_for(&mut app, Duration::from_millis(500));
        assert_eq!(pose(&app, bone), landed, "no longer spins");
    }

    #[test]
    fn missed_bones_bounce_without_hitting_anything() {
        let mut app = app();
        app.add_plugins((MovementPlugin, CollisionPlugin, CombatPlugin));
        let bone = app
            .world_mut()
            .spawn(bone(
                Vec3::new(5.0, 0.1, 0.0),
                Vec3::new(1.0, -10.0, 0.0),
                BONE_DAMAGE,
            ))
            .id();
        let velocity = |app: &App| app.world().get::<Velocity>(bone).map(|v| v.0);
        // The first frame has no time step, and the second takes it to the ground.
        app.update();
        app.update();
        assert!(
            velocity(&app).is_some_and(|velocity| velocity.y > 0.0),
            "bounces up"
        );

        let monster = spawn_monster(&mut app, Vec3::new(5.0, 0.0, 0.0));
        let mut highest: f32 = 0.0;
        for _ in 0..100 {
            app.update();
            let position = app.world().get::<Transform>(bone).unwrap().translation;
            highest = highest.max(position.y);
        }

        assert!((0.1..1.0).contains(&highest), "hops a little: {highest}");
        assert_eq!(velocity(&app), None, "settles");
        assert!(matches!(pose(&app, bone), Pose::Lying(_)));
        assert_eq!(
            app.world().get::<Health>(monster).unwrap().0,
            GREEN_SLIME.health
        );
    }

    #[test]
    fn bones_thrown_to_the_left_spin_the_other_way() {
        let mut app = app();
        let bone = app
            .world_mut()
            .spawn(bone(Vec3::Y * 5.0, Vec3::NEG_X * 5.0, BONE_DAMAGE))
            .id();
        run_for(&mut app, Duration::from_millis(100));

        assert!(matches!(pose(&app, bone), Pose::Spinning(angle) if angle > 0.0));
    }

    #[test]
    fn missed_bones_stay_where_they_land() {
        let mut app = app();
        let bone = landed_bone(&mut app);
        let landed = app.world().get::<Transform>(bone).unwrap().translation;

        run_for(&mut app, Duration::from_secs(1));

        let position = app.world().get::<Transform>(bone).unwrap().translation;
        assert_eq!(position, landed);
        assert_eq!(position.y, 0.0);
        assert!(app.world().get::<LandedBone>(bone).is_some());
        assert!(matches!(pose(&app, bone), Pose::Lying(_)));
    }

    #[test]
    fn landed_bones_dont_hit_monsters() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        let bone = landed_bone(&mut app);
        let position = app.world().get::<Transform>(bone).unwrap().translation;
        let monster = spawn_monster(&mut app, position);

        run_for(&mut app, Duration::from_millis(200));

        assert_eq!(
            app.world().get::<Health>(monster).unwrap().0,
            GREEN_SLIME.health
        );
        assert!(app.world().get_entity(bone).is_ok());
    }

    fn landed_count(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<LandedBone>>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn landed_bones_stay() {
        let mut app = app();
        let bone = landed_bone(&mut app);
        let step = Duration::from_millis(250);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step));

        // Ten minutes later, twice as long as bones used to last.
        for _ in 0..4 * 60 * 10 {
            app.update();
        }

        assert!(app.world().get_entity(bone).is_ok());
    }

    #[test]
    fn a_new_run_starts_without_landed_bones() {
        let mut app = app();
        landed_bone(&mut app);
        assert_eq!(app.world().resource::<LandedBones>().0.len(), 1);

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert!(app.world().resource::<LandedBones>().0.is_empty());
    }

    #[test]
    fn the_oldest_landed_bones_make_room_for_new_ones() {
        let mut app = app();
        app.add_plugins(MovementPlugin);
        let landing = |x: f32| {
            bone(
                Vec3::new(x, 0.0, 0.0),
                // Too slow to bounce.
                Vec3::new(1.0, -1.0, 0.0),
                BONE_DAMAGE,
            )
        };
        // A full field of landed bones, landing a few at a time.
        let mut first = Vec::new();
        for batch in 0..MAX_LANDED_BONES / 100 {
            let bones: Vec<Entity> = (0..100)
                .map(|i| {
                    app.world_mut()
                        .spawn(landing((batch * 100 + i) as f32 * 0.01))
                        .id()
                })
                .collect();
            first.extend(bones);
            app.update();
        }
        assert_eq!(landed_count(&mut app), MAX_LANDED_BONES);

        // Two more land.
        app.world_mut().spawn(landing(-1.0));
        app.world_mut().spawn(landing(-2.0));
        app.update();

        assert_eq!(landed_count(&mut app), MAX_LANDED_BONES);
        let gone: Vec<usize> = (0..MAX_LANDED_BONES)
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

    fn throws_in(app: &mut App, duration: Duration) -> usize {
        spawn_monster(app, Vec3::new(10.0, 0.0, 0.0));
        app.world_mut().spawn(skeleton_archer(0.0, 0.0));
        let mut bones = std::collections::HashSet::new();
        for _ in 0..duration.div_duration_f32(FRAME).ceil() as u32 {
            app.update();
            bones.extend(
                app.world_mut()
                    .query_filtered::<Entity, With<Bone>>()
                    .iter(app.world()),
            );
        }
        bones.len()
    }

    #[test]
    fn reload_times_vary_a_little() {
        let mut app = app();
        spawn_monster(&mut app, Vec3::new(10.0, 0.0, 0.0));
        let skeleton_archers: Vec<Entity> = (0..20)
            .map(|i| {
                app.world_mut()
                    .spawn(skeleton_archer(i as f32 * 0.01, 0.0))
                    .id()
            })
            .collect();
        app.update();

        let reloads: Vec<Duration> = skeleton_archers
            .iter()
            .map(|&skeleton_archer| {
                app.world()
                    .get::<Reload>(skeleton_archer)
                    .unwrap()
                    .0
                    .duration()
            })
            .collect();
        let shortest =
            SKELETON_ARCHER_FIRE_INTERVAL.mul_f32(1.0 - SKELETON_ARCHER_FIRE_INTERVAL_VARIATION);
        let longest =
            SKELETON_ARCHER_FIRE_INTERVAL.mul_f32(1.0 + SKELETON_ARCHER_FIRE_INTERVAL_VARIATION);
        assert!(
            reloads
                .iter()
                .all(|reload| (shortest..=longest).contains(reload))
        );
        let spread = *reloads.iter().max().unwrap() - *reloads.iter().min().unwrap();
        assert!(spread > SKELETON_ARCHER_FIRE_INTERVAL / 10, "{reloads:?}");
    }

    #[test]
    fn fire_rate_upgrades_make_skeleton_archers_throw_more_often() {
        let duration = SKELETON_ARCHER_FIRE_INTERVAL * 10;
        let mut base = app();
        let base_throws = throws_in(&mut base, duration);
        let mut upgraded = app();
        set_level(&mut upgraded, Upgrade::SkeletonArcherFireRate, 5);
        let upgraded_throws = throws_in(&mut upgraded, duration);

        // 50% faster: about 15 throws instead of 10, plus the first throw right away. Reloads
        // vary a little, so the counts do too.
        assert!((9..=12).contains(&base_throws), "{base_throws}");
        assert!(upgraded_throws >= 14, "{upgraded_throws}");
    }

    #[test]
    fn damage_upgrades_make_bones_hit_harder() {
        let mut app = app();
        set_level(&mut app, Upgrade::SkeletonArcherDamage, 2);
        spawn_monster(&mut app, Vec3::new(10.0, 0.0, 0.0));
        app.world_mut().spawn(skeleton_archer(0.0, 0.0));
        app.update();

        let damage = app
            .world_mut()
            .query_filtered::<&Damage, With<Bone>>()
            .single(app.world())
            .unwrap()
            .0;
        assert_eq!(damage, BONE_DAMAGE + 2.0 * BONE_DAMAGE_PER_LEVEL);
    }

    #[test]
    fn archers_behind_the_fence_hit_near_and_far_monsters() {
        let fence = &crate::tiers::FORTIFIED_CIRCLE;
        let nearest = fence.radius + GREEN_SLIME.radius;
        let farthest = CIRCLE_PATROL_RADIUS + CIRCLE_RANGE - 0.5;
        for distance in [nearest, 6.0, 9.0, farthest] {
            let mut app = app();
            app.insert_resource(StartingTier(Tier::FortifiedCircle))
                .add_plugins((MovementPlugin, CollisionPlugin, CombatPlugin));
            app.world_mut().spawn(skeleton_archer(0.0, 0.0));
            let monster = spawn_monster(&mut app, Vec3::X * distance);

            run_for(&mut app, Duration::from_millis(1100));

            let health = app.world().get::<Health>(monster).unwrap().0;
            assert!(health < GREEN_SLIME.health, "missed at {distance}");
        }
    }

    #[test]
    fn corner_towers_give_archers_more_range() {
        for (post, throws) in [(Post::Circle, false), (Post::CornerTower(0), true)] {
            let mut app = app();
            let archer = skeleton_archer_at(post, 0.0, 0.0);
            let start = wall_position(0.0, post).with_y(0.0);
            app.world_mut().spawn(archer);
            spawn_monster(&mut app, start + Vec3::X * 14.0);
            app.update();
            assert_eq!(!bones(&mut app).is_empty(), throws, "{post:?}");
        }
    }

    #[test]
    fn archers_fill_all_towers_evenly_before_they_stay_on_the_ground() {
        let mut taken = Vec::new();
        for _ in 0..2 * CORNER_TOWER_SPOTS {
            taken.push(free_post(&taken, 2));
        }
        assert_eq!(taken[..2], [Post::CornerTower(0), Post::CornerTower(1)]);
        let count = |post| taken.iter().filter(|taken| **taken == post).count() as u32;
        assert_eq!(count(Post::CornerTower(0)), CORNER_TOWER_SPOTS);
        assert_eq!(count(Post::CornerTower(1)), CORNER_TOWER_SPOTS);
        assert_eq!(free_post(&taken, 2), Post::Circle);
    }

    #[test]
    fn archers_climb_the_first_tower_when_its_built() {
        let mut app = app();
        app.insert_resource(StartingTier(Tier::FortifiedCircle));
        for _ in 0..CORNER_TOWER_SPOTS + 1 {
            let archer = skeleton_archer(0.0, 1.0);
            app.world_mut().spawn(archer);
        }
        let on_the_ground = |app: &mut App| {
            app.world_mut()
                .query::<&SkeletonArcher>()
                .iter(app.world())
                .filter(|archer| archer.post == Post::Circle)
                .count()
        };
        app.update();
        assert_eq!(on_the_ground(&mut app), CORNER_TOWER_SPOTS as usize + 1);

        let mut purchases = Purchases::default();
        purchases.set_bought(crate::shop::ShopItem::CornerTower, 1);
        app.insert_resource(purchases);
        app.update();
        assert_eq!(on_the_ground(&mut app), 1, "there's no room for the last");
    }

    #[test]
    fn archers_walk_around_on_their_corner_tower() {
        let mut app = app();
        let archer = skeleton_archer_at(Post::CornerTower(3), 0.0, 1.0);
        let archer = app.world_mut().spawn(archer).id();
        run_for(&mut app, Duration::from_secs(1));

        let position = app.world().get::<Transform>(archer).unwrap().translation;
        assert_eq!(position.y, CORNER_TOWER_TOP);
        let from_tower = position.with_y(0.0).distance(corner_tower_position(3));
        assert!((from_tower - CORNER_TOWER_PATROL_RADIUS).abs() < 1e-4);
    }

    #[test]
    fn archers_hit_running_dogs() {
        use crate::{monster_kinds::STRAY_DOG, monsters::MonstersPlugin};
        for distance in [9.0, 11.0, 13.0] {
            let mut app = app();
            app.add_plugins((
                MovementPlugin,
                CollisionPlugin,
                CombatPlugin,
                MonstersPlugin,
            ));
            let dog = crate::monsters::monster(MonsterKind::StrayDog, Vec3::X * distance);
            let dog = app.world_mut().spawn(dog).id();
            app.update();
            app.world_mut().spawn(skeleton_archer(0.0, 0.0));
            // Long enough for one bone to arrive, but not for a second throw.
            run_for(&mut app, Duration::from_millis(1000));
            let health = app
                .world()
                .get::<Health>(dog)
                .map_or(0.0, |health| health.0);
            assert!(health < STRAY_DOG.health, "missed from {distance}");
        }
    }
}
