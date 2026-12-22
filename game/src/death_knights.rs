//! Death knights (see `docs/gdd/vision.md`): they come out of a castle gate, wander around the
//! castle, and charge any monster that comes close.

use std::time::Duration;

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameSystems, RunScoped, Unit,
    billboard::UnitAppearance,
    castle::direction_around_castle,
    collision::{Collider, Side},
    combat::{Damage, Kills, KnockbackPower, RecoveryTime},
    configure_game_systems,
    monsters::Monster,
    movement::Velocity,
    random::GameRng,
    shop::Purchases,
    tiers::{CurrentTier, TierDefinition},
    upgrades::{Upgrade, level, speed_factor},
};

/// Speed when charging a monster, in world units per second.
pub const DEATH_KNIGHT_SPEED: f32 = 4.0;
/// Speed when wandering around with nothing to fight.
pub const DEATH_KNIGHT_WANDER_SPEED: f32 = 1.5;
pub const DEATH_KNIGHT_RADIUS: f32 = 0.5;
pub const DEATH_KNIGHT_HEIGHT: f32 = 1.6;
pub const DEATH_KNIGHT_DAMAGE: f32 = 1.0;
/// Each level of the speed upgrade adds this much of the base speed.
pub const DEATH_KNIGHT_SPEED_PER_LEVEL: f32 = 0.2;
/// Each level of the damage upgrade adds this much damage.
pub const DEATH_KNIGHT_DAMAGE_PER_LEVEL: f32 = 1.0;
/// How far a death knight pushes monsters, in world units.
pub const DEATH_KNIGHT_KNOCKBACK: f32 = 2.5;
pub const DEATH_KNIGHT_RECOVERY: Duration = Duration::from_millis(600);
/// Monsters closer than this to a death knight get charged.
pub const DEATH_KNIGHT_SIGHT: f32 = 12.0;
/// Wandering death knights stay at least this far away from the castle's wall.
pub const WANDER_CLEARANCE: f32 = 2.0;
/// The farthest they wander from the center of the castle.
pub const WANDER_MAX_DISTANCE: f32 = 16.0;
/// How many gates the castle has. They're spread evenly around the castle, starting at
/// the one facing the camera.
pub const GATE_COUNT: usize = 4;
const DEATH_KNIGHT_COLOR: Color = Color::srgb(0.25, 0.45, 0.95);
/// How close a wandering death knight has to get to its destination before it picks a new one.
const ARRIVAL_DISTANCE: f32 = 0.5;

/// Marks a death knight.
#[derive(Component, Debug, Default)]
#[require(Wander)]
pub struct DeathKnight;

/// Where a death knight walks when there's no monster in sight. `None` means it needs a new
/// destination.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Wander(pub Option<Vec3>);

/// Where gate number `index` is: just outside the wall of the given tier. Indices
/// wrap around.
pub fn gate_position(index: usize, tier: &TierDefinition) -> Vec3 {
    let angle = (index % GATE_COUNT) as f32 / GATE_COUNT as f32 * std::f32::consts::TAU;
    // Angle 0 is the gate facing the camera, which looks toward -Z.
    Vec3::new(angle.sin(), 0.0, angle.cos()) * (tier.radius + DEATH_KNIGHT_RADIUS + 0.2)
}

/// Everything a death knight needs, standing at `position`.
pub fn death_knight(position: Vec3) -> impl Bundle {
    (
        Name::new("Death knight"),
        Unit,
        DeathKnight,
        RunScoped,
        Transform::from_translation(position),
        UnitAppearance {
            sprite: None,
            color: DEATH_KNIGHT_COLOR,
            size: Vec2::new(DEATH_KNIGHT_RADIUS * 2.0, DEATH_KNIGHT_HEIGHT),
            shadow_radius: DEATH_KNIGHT_RADIUS,
        },
        Collider {
            radius: DEATH_KNIGHT_RADIUS,
            height: DEATH_KNIGHT_HEIGHT,
        },
        Side::Player,
        Damage(DEATH_KNIGHT_DAMAGE),
        Kills::default(),
        KnockbackPower(DEATH_KNIGHT_KNOCKBACK),
        RecoveryTime(DEATH_KNIGHT_RECOVERY),
        Velocity::default(),
    )
}

pub struct DeathKnightsPlugin;

impl Plugin for DeathKnightsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(
            Update,
            (steer_death_knights, upgrade_death_knight_damage).in_set(GameSystems::Steer),
        );
    }
}

/// How much faster than their base speeds death knights move, with the current upgrades.
pub fn death_knight_speed_factor(purchases: Option<&Purchases>) -> f32 {
    speed_factor(
        level(purchases, Upgrade::DeathKnightSpeed),
        DEATH_KNIGHT_SPEED_PER_LEVEL,
    )
}

/// Sends each death knight after the nearest monster in sight, or wandering if there's none.
fn steer_death_knights(
    mut rng: ResMut<GameRng>,
    purchases: Option<Res<Purchases>>,
    tier: Res<CurrentTier>,
    mut death_knights: Query<(&Transform, &mut Velocity, &mut Wander), With<DeathKnight>>,
    monsters: Query<&Transform, With<Monster>>,
) {
    let speed_up = death_knight_speed_factor(purchases.as_deref());
    let tier = tier.definition();
    let wander_distances = tier.radius + WANDER_CLEARANCE..WANDER_MAX_DISTANCE;
    for (transform, mut velocity, mut wander) in &mut death_knights {
        let position = transform.translation.with_y(0.0);
        let nearest = monsters
            .iter()
            .map(|monster| monster.translation.with_y(0.0))
            .filter(|monster| {
                monster.distance_squared(position) < DEATH_KNIGHT_SIGHT * DEATH_KNIGHT_SIGHT
            })
            .min_by(|a, b| {
                a.distance_squared(position)
                    .total_cmp(&b.distance_squared(position))
            });

        if let Some(monster) = nearest {
            // Charging resets wandering, so the death knight picks a fresh spot nearby
            // afterwards.
            wander.0 = None;
            velocity.0 = direction_around_castle(position, monster, DEATH_KNIGHT_RADIUS, tier)
                * DEATH_KNIGHT_SPEED
                * speed_up;
            continue;
        }

        let destination = match wander.0 {
            Some(destination) if destination.distance(position) > ARRIVAL_DISTANCE => destination,
            _ => {
                let angle = rng.random_range(0.0..std::f32::consts::TAU);
                let distance = rng.random_range(wander_distances.clone());
                let destination = Vec3::new(angle.cos(), 0.0, angle.sin()) * distance;
                wander.0 = Some(destination);
                destination
            }
        };
        velocity.0 = direction_around_castle(position, destination, DEATH_KNIGHT_RADIUS, tier)
            * DEATH_KNIGHT_WANDER_SPEED
            * speed_up;
    }
}

/// Gives every death knight the damage of the current upgrade level: existing death knights
/// when the level changes, and new death knights when they arrive.
fn upgrade_death_knight_damage(
    purchases: Option<Res<Purchases>>,
    mut death_knights: Query<(&mut Damage, Ref<DeathKnight>)>,
) {
    let changed = purchases
        .as_ref()
        .is_some_and(|purchases| purchases.is_changed());
    let damage = DEATH_KNIGHT_DAMAGE
        + level(purchases.as_deref(), Upgrade::DeathKnightDamage) as f32
            * DEATH_KNIGHT_DAMAGE_PER_LEVEL;
    for (mut death_knight_damage, death_knight) in &mut death_knights {
        if changed || death_knight.is_added() {
            death_knight_damage.0 = damage;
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
        monsters::monster,
        movement::MovementPlugin,
        tiers::{CASTLE, StartingTier, Tier},
    };
    use bevy::time::TimeUpdateStrategy;

    const CASTLE_RADIUS: f32 = CASTLE.radius;
    const WANDER_MIN_DISTANCE: f32 = CASTLE_RADIUS + WANDER_CLEARANCE;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(3))
            .insert_resource(StartingTier(Tier::Castle))
            .add_plugins((MinimalPlugins, MovementPlugin, DeathKnightsPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )));
        app
    }

    fn position(app: &App, entity: Entity) -> Vec3 {
        app.world().get::<Transform>(entity).unwrap().translation
    }

    /// A monster that stands still, because the monsters' own steering isn't loaded.
    fn spawn_monster(app: &mut App, position: Vec3) -> Entity {
        app.world_mut()
            .spawn(monster(MonsterKind::GreenSlime, position))
            .id()
    }

    #[test]
    fn gates_are_just_outside_the_castle_wall() {
        for index in 0..GATE_COUNT {
            let gate = gate_position(index, &CASTLE);
            assert!(gate.length() > CASTLE_RADIUS + DEATH_KNIGHT_RADIUS);
            assert!(gate.length() < CASTLE_RADIUS + DEATH_KNIGHT_RADIUS + 1.0);
            assert_eq!(gate.y, 0.0);
        }
        // The first gate faces the camera.
        assert!(gate_position(0, &CASTLE).z > 0.0);
        assert_eq!(
            gate_position(GATE_COUNT, &CASTLE),
            gate_position(0, &CASTLE)
        );
    }

    #[test]
    fn a_death_knight_moves_toward_a_nearby_monster() {
        let mut app = app();
        let start = Vec3::new(6.0, 0.0, 0.0);
        let death_knight = app.world_mut().spawn(death_knight(start)).id();
        let target = Vec3::new(12.0, 0.0, 4.0);
        spawn_monster(&mut app, target);

        for _ in 0..10 {
            app.update();
        }

        let moved = position(&app, death_knight) - start;
        assert!(
            moved
                .normalize()
                .abs_diff_eq((target - start).normalize(), 1e-3),
            "{moved}"
        );
        let elapsed = app.world().resource::<Time>().elapsed_secs();
        assert!(
            (moved.length() - DEATH_KNIGHT_SPEED * elapsed).abs() < 1e-3,
            "{moved}"
        );
    }

    #[test]
    fn a_death_knight_charges_the_nearest_monster() {
        let mut app = app();
        let start = Vec3::new(6.0, 0.0, 0.0);
        let death_knight = app.world_mut().spawn(death_knight(start)).id();
        spawn_monster(&mut app, Vec3::new(6.0, 0.0, -8.0));
        spawn_monster(&mut app, Vec3::new(9.0, 0.0, 0.0));

        app.update();
        app.update();

        let moved = position(&app, death_knight) - start;
        assert!(moved.normalize().abs_diff_eq(Vec3::X, 1e-3), "{moved}");
    }

    #[test]
    fn without_monsters_in_sight_death_knights_wander_around_the_castle() {
        let mut app = app();
        let death_knight = app
            .world_mut()
            .spawn(death_knight(gate_position(0, &CASTLE)))
            .id();
        spawn_monster(&mut app, Vec3::new(0.0, 0.0, -35.0));

        let mut destinations = Vec::new();
        for _ in 0..1200 {
            app.update();
            if let Some(destination) = app.world().get::<Wander>(death_knight).unwrap().0
                && destinations.last() != Some(&destination)
            {
                destinations.push(destination);
            }
        }

        assert!(
            destinations.len() > 2,
            "picks new destinations: {destinations:?}"
        );
        for destination in destinations {
            let distance = destination.length();
            assert!((WANDER_MIN_DISTANCE..WANDER_MAX_DISTANCE).contains(&distance));
        }
        let distance = position(&app, death_knight).length();
        assert!(
            distance < WANDER_MAX_DISTANCE + 1.0,
            "stays near the castle"
        );
    }

    /// A death knight walking to a spot behind the castle, from straight behind it and from a
    /// little to the side, gets there instead of getting stuck at the wall.
    #[test]
    fn death_knights_walk_around_the_castle() {
        for start in [Vec3::new(0.0, 0.0, 8.0), Vec3::new(0.3, 0.0, 8.0)] {
            let mut app = app();
            app.add_plugins(AssetPlugin::default())
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .add_plugins(crate::castle::CastlePlugin);
            let destination = Vec3::new(0.0, 0.0, -8.0);
            let death_knight = app.world_mut().spawn(death_knight(start)).id();
            app.world_mut().get_mut::<Wander>(death_knight).unwrap().0 = Some(destination);

            let mut arrived = false;
            for _ in 0..400 {
                app.update();
                let position = position(&app, death_knight);
                assert!(position.length() >= CASTLE_RADIUS + DEATH_KNIGHT_RADIUS - 1e-3);
                if position.distance(destination) < 1.0 {
                    arrived = true;
                    break;
                }
            }
            assert!(
                arrived,
                "from {start}: stuck at {}",
                position(&app, death_knight)
            );
        }
    }

    #[test]
    fn a_death_knight_at_the_castle_wall_walks_away_from_it() {
        let mut app = app();
        app.add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(crate::castle::CastlePlugin);
        let death_knight = app
            .world_mut()
            .spawn(death_knight(Vec3::new(
                0.0,
                0.0,
                CASTLE_RADIUS + DEATH_KNIGHT_RADIUS,
            )))
            .id();
        let destination = Vec3::new(2.0, 0.0, 12.0);
        app.world_mut().get_mut::<Wander>(death_knight).unwrap().0 = Some(destination);

        for _ in 0..40 {
            app.update();
        }

        assert!(position(&app, death_knight).length() > CASTLE_RADIUS + 2.0);
    }

    /// Monsters gather at the castle wall, because they bounce off it. A death knight on the
    /// same side has to charge straight at them, not circle the castle.
    #[test]
    fn death_knights_attack_monsters_at_the_castle_wall() {
        let mut app = app();
        app.add_plugins((AssetPlugin::default(), CollisionPlugin, CombatPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(crate::castle::CastlePlugin);
        let monster = spawn_monster(
            &mut app,
            Vec3::new(CASTLE_RADIUS + GREEN_SLIME.radius, 0.0, 1.0),
        );
        app.world_mut()
            .spawn(death_knight(Vec3::new(9.0, 0.0, 2.0)));

        for _ in 0..60 {
            app.update();
        }

        let health = app
            .world()
            .get::<Health>(monster)
            .map_or(0.0, |health| health.0);
        assert!(
            health < GREEN_SLIME.health,
            "the death knight never reached the monster"
        );
    }

    #[test]
    fn a_death_knight_fights_monsters_it_reaches() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        app.world_mut()
            .spawn(death_knight(Vec3::new(6.0, 0.0, 0.0)));
        let monster = spawn_monster(&mut app, Vec3::new(9.0, 0.0, 0.0));

        for _ in 0..40 {
            app.update();
        }

        let health = app
            .world()
            .get::<Health>(monster)
            .map_or(0.0, |health| health.0);
        assert!(health < GREEN_SLIME.health);
    }

    fn upgrade(app: &mut App, upgrade: Upgrade, levels: u32) {
        let mut souls = app.world_mut().resource_mut::<crate::souls::Souls>();
        souls.0 += 10_000;
        for _ in 0..levels {
            app.world_mut()
                .write_message(crate::shop::Purchase(upgrade.into()));
            app.update();
        }
    }

    fn app_with_shop() -> App {
        let mut app = app();
        app.add_plugins((crate::souls::SoulsPlugin, crate::shop::ShopPlugin));
        app.update();
        app
    }

    #[test]
    fn speed_upgrades_make_death_knights_faster() {
        let mut app = app_with_shop();
        upgrade(&mut app, Upgrade::DeathKnightSpeed, 2);
        let death_knight = app
            .world_mut()
            .spawn(death_knight(Vec3::new(0.0, 0.0, 6.0)))
            .id();
        spawn_monster(&mut app, Vec3::new(0.0, 0.0, 15.0));
        app.update();

        let speed = app
            .world()
            .get::<Velocity>(death_knight)
            .unwrap()
            .0
            .length();
        let expected = DEATH_KNIGHT_SPEED * (1.0 + 2.0 * DEATH_KNIGHT_SPEED_PER_LEVEL);
        assert!((speed - expected).abs() < 1e-4, "{speed}");
    }

    #[test]
    fn damage_upgrades_apply_to_existing_and_new_death_knights() {
        let mut app = app_with_shop();
        let existing = app
            .world_mut()
            .spawn(death_knight(Vec3::new(0.0, 0.0, 6.0)))
            .id();
        app.update();

        upgrade(&mut app, Upgrade::DeathKnightDamage, 3);
        let new = app
            .world_mut()
            .spawn(death_knight(Vec3::new(0.0, 0.0, -6.0)))
            .id();
        app.update();

        for death_knight in [existing, new] {
            let damage = app.world().get::<Damage>(death_knight).unwrap().0;
            assert_eq!(
                damage,
                DEATH_KNIGHT_DAMAGE + 3.0 * DEATH_KNIGHT_DAMAGE_PER_LEVEL
            );
        }
    }
}
