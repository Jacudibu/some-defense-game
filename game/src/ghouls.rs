//! Ghouls (see `docs/gdd/vision.md`): they come out of a castle gate, wander around the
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
pub const GHOUL_SPEED: f32 = 3.5;
/// Speed when wandering around with nothing to fight.
pub const GHOUL_WANDER_SPEED: f32 = 1.3;
pub const GHOUL_RADIUS: f32 = 0.5;
pub const GHOUL_HEIGHT: f32 = 1.6;
pub const GHOUL_DAMAGE: f32 = 1.0;
/// Each level of the speed upgrade adds this much of the base speed.
pub const GHOUL_SPEED_PER_LEVEL: f32 = 0.2;
/// Each level of the damage upgrade adds this much damage.
pub const GHOUL_DAMAGE_PER_LEVEL: f32 = 1.0;
/// How far a ghoul pushes monsters, in world units.
pub const GHOUL_KNOCKBACK: f32 = 2.5;
pub const GHOUL_RECOVERY: Duration = Duration::from_millis(600);
/// Roaming units charge monsters closer than this.
pub const SIGHT: f32 = 12.0;
/// Wandering units stay at least this far away from the castle's wall.
pub const WANDER_CLEARANCE: f32 = 2.0;
/// The farthest they wander from the center of the castle.
pub const WANDER_MAX_DISTANCE: f32 = 16.0;
/// How many gates the castle has. They're spread evenly around the castle, starting at
/// the one facing the camera.
pub const GATE_COUNT: usize = 4;
const GHOUL_COLOR: Color = Color::srgb(0.25, 0.45, 0.95);
/// How close a wandering unit has to get to its destination before it picks a new one.
const ARRIVAL_DISTANCE: f32 = 0.5;

/// Marks a ghoul.
#[derive(Component, Debug, Default)]
#[require(Wander)]
pub struct Ghoul;

/// Where a unit that roams around the castle walks when there's no monster in sight. `None`
/// means it needs a new destination.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Wander(pub Option<Vec3>);

/// How a kind of unit roams around the castle, with its current speeds.
#[derive(Debug, Clone, Copy)]
pub struct Roamer {
    pub radius: f32,
    /// Speed when charging a monster, in world units per second.
    pub speed: f32,
    pub wander_speed: f32,
}

impl Roamer {
    /// The velocity of a unit at `position`: toward the nearest monster in sight, or
    /// wandering if there's none.
    pub fn steer<'a>(
        &self,
        position: Vec3,
        wander: &mut Wander,
        monsters: impl Iterator<Item = &'a Transform>,
        tier: &TierDefinition,
        rng: &mut GameRng,
    ) -> Vec3 {
        let position = position.with_y(0.0);
        let nearest = monsters
            .map(|monster| monster.translation.with_y(0.0))
            .filter(|monster| monster.distance_squared(position) < SIGHT * SIGHT)
            .min_by(|a, b| {
                a.distance_squared(position)
                    .total_cmp(&b.distance_squared(position))
            });

        if let Some(monster) = nearest {
            // Charging resets wandering, so the unit picks a fresh spot nearby afterwards.
            wander.0 = None;
            return direction_around_castle(position, monster, self.radius, tier) * self.speed;
        }

        let destination = match wander.0 {
            Some(destination) if destination.distance(position) > ARRIVAL_DISTANCE => destination,
            _ => {
                let angle = rng.random_range(0.0..std::f32::consts::TAU);
                let distance =
                    rng.random_range(tier.radius + WANDER_CLEARANCE..WANDER_MAX_DISTANCE);
                let destination = Vec3::new(angle.cos(), 0.0, angle.sin()) * distance;
                wander.0 = Some(destination);
                destination
            }
        };
        direction_around_castle(position, destination, self.radius, tier) * self.wander_speed
    }
}

/// Where gate number `index` is: just outside the wall of the given tier. Indices
/// wrap around.
pub fn gate_position(index: usize, tier: &TierDefinition) -> Vec3 {
    let angle = (index % GATE_COUNT) as f32 / GATE_COUNT as f32 * std::f32::consts::TAU;
    // Angle 0 is the gate facing the camera, which looks toward -Z.
    Vec3::new(angle.sin(), 0.0, angle.cos()) * (tier.radius + GHOUL_RADIUS + 0.2)
}

/// Everything a ghoul needs, standing at `position`.
pub fn ghoul(position: Vec3) -> impl Bundle {
    (
        Name::new("Ghoul"),
        Unit,
        Ghoul,
        RunScoped,
        Transform::from_translation(position),
        UnitAppearance {
            sprite: None,
            color: GHOUL_COLOR,
            size: Vec2::new(GHOUL_RADIUS * 2.0, GHOUL_HEIGHT),
            shadow_radius: GHOUL_RADIUS,
        },
        Collider {
            radius: GHOUL_RADIUS,
            height: GHOUL_HEIGHT,
        },
        Side::Player,
        Damage(GHOUL_DAMAGE),
        Kills::default(),
        KnockbackPower(GHOUL_KNOCKBACK),
        RecoveryTime(GHOUL_RECOVERY),
        Velocity::default(),
    )
}

pub struct GhoulsPlugin;

impl Plugin for GhoulsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(
            Update,
            (steer_ghouls, upgrade_ghoul_damage).in_set(GameSystems::Steer),
        );
    }
}

/// How much faster than their base speeds ghouls move, with the current upgrades.
pub fn ghoul_speed_factor(purchases: Option<&Purchases>) -> f32 {
    speed_factor(level(purchases, Upgrade::GhoulSpeed), GHOUL_SPEED_PER_LEVEL)
}

/// Sends each ghoul after the nearest monster in sight, or wandering if there's none.
fn steer_ghouls(
    mut rng: ResMut<GameRng>,
    purchases: Option<Res<Purchases>>,
    tier: Res<CurrentTier>,
    mut ghouls: Query<(&Transform, &mut Velocity, &mut Wander), With<Ghoul>>,
    monsters: Query<&Transform, With<Monster>>,
) {
    let speed_up = ghoul_speed_factor(purchases.as_deref());
    let roamer = Roamer {
        radius: GHOUL_RADIUS,
        speed: GHOUL_SPEED * speed_up,
        wander_speed: GHOUL_WANDER_SPEED * speed_up,
    };
    for (transform, mut velocity, mut wander) in &mut ghouls {
        velocity.0 = roamer.steer(
            transform.translation,
            &mut wander,
            monsters.iter(),
            tier.definition(),
            &mut rng,
        );
    }
}

/// Gives every ghoul the damage of the current upgrade level: existing ghouls
/// when the level changes, and new ghouls when they arrive.
fn upgrade_ghoul_damage(
    purchases: Option<Res<Purchases>>,
    mut ghouls: Query<(&mut Damage, Ref<Ghoul>)>,
) {
    let changed = purchases
        .as_ref()
        .is_some_and(|purchases| purchases.is_changed());
    let damage = GHOUL_DAMAGE
        + level(purchases.as_deref(), Upgrade::GhoulDamage) as f32 * GHOUL_DAMAGE_PER_LEVEL;
    for (mut ghoul_damage, ghoul) in &mut ghouls {
        if changed || ghoul.is_added() {
            ghoul_damage.0 = damage;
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
            .add_plugins((MinimalPlugins, MovementPlugin, GhoulsPlugin))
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
            assert!(gate.length() > CASTLE_RADIUS + GHOUL_RADIUS);
            assert!(gate.length() < CASTLE_RADIUS + GHOUL_RADIUS + 1.0);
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
    fn a_ghoul_moves_toward_a_nearby_monster() {
        let mut app = app();
        let start = Vec3::new(7.0, 0.0, 0.0);
        let ghoul = app.world_mut().spawn(ghoul(start)).id();
        let target = Vec3::new(13.0, 0.0, 4.0);
        spawn_monster(&mut app, target);

        for _ in 0..10 {
            app.update();
        }

        let moved = position(&app, ghoul) - start;
        assert!(
            moved
                .normalize()
                .abs_diff_eq((target - start).normalize(), 1e-3),
            "{moved}"
        );
        let elapsed = app.world().resource::<Time>().elapsed_secs();
        assert!(
            (moved.length() - GHOUL_SPEED * elapsed).abs() < 1e-3,
            "{moved}"
        );
    }

    #[test]
    fn a_ghoul_charges_the_nearest_monster() {
        let mut app = app();
        let start = Vec3::new(7.0, 0.0, 0.0);
        let ghoul = app.world_mut().spawn(ghoul(start)).id();
        spawn_monster(&mut app, Vec3::new(7.0, 0.0, -8.0));
        spawn_monster(&mut app, Vec3::new(10.0, 0.0, 0.0));

        app.update();
        app.update();

        let moved = position(&app, ghoul) - start;
        assert!(moved.normalize().abs_diff_eq(Vec3::X, 1e-3), "{moved}");
    }

    #[test]
    fn without_monsters_in_sight_ghouls_wander_around_the_castle() {
        let mut app = app();
        let ghoul = app.world_mut().spawn(ghoul(gate_position(0, &CASTLE))).id();
        spawn_monster(&mut app, Vec3::new(0.0, 0.0, -35.0));

        let mut destinations = Vec::new();
        for _ in 0..1200 {
            app.update();
            if let Some(destination) = app.world().get::<Wander>(ghoul).unwrap().0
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
        let distance = position(&app, ghoul).length();
        assert!(
            distance < WANDER_MAX_DISTANCE + 1.0,
            "stays near the castle"
        );
    }

    /// A ghoul walking to a spot behind the castle, from straight behind it and from a
    /// little to the side, gets there instead of getting stuck at the wall.
    #[test]
    fn ghouls_walk_around_the_castle() {
        for start in [Vec3::new(0.0, 0.0, 8.0), Vec3::new(0.3, 0.0, 8.0)] {
            let mut app = app();
            app.add_plugins(AssetPlugin::default())
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .add_plugins(crate::castle::CastlePlugin);
            let destination = Vec3::new(0.0, 0.0, -8.0);
            let ghoul = app.world_mut().spawn(ghoul(start)).id();
            app.world_mut().get_mut::<Wander>(ghoul).unwrap().0 = Some(destination);

            let mut arrived = false;
            for _ in 0..400 {
                app.update();
                let position = position(&app, ghoul);
                assert!(position.length() >= CASTLE_RADIUS + GHOUL_RADIUS - 1e-3);
                if position.distance(destination) < 1.0 {
                    arrived = true;
                    break;
                }
            }
            assert!(arrived, "from {start}: stuck at {}", position(&app, ghoul));
        }
    }

    #[test]
    fn a_ghoul_at_the_castle_wall_walks_away_from_it() {
        let mut app = app();
        app.add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(crate::castle::CastlePlugin);
        let ghoul = app
            .world_mut()
            .spawn(ghoul(Vec3::new(0.0, 0.0, CASTLE_RADIUS + GHOUL_RADIUS)))
            .id();
        let destination = Vec3::new(2.0, 0.0, 12.0);
        app.world_mut().get_mut::<Wander>(ghoul).unwrap().0 = Some(destination);

        for _ in 0..40 {
            app.update();
        }

        assert!(position(&app, ghoul).length() > CASTLE_RADIUS + 2.0);
    }

    /// Monsters gather at the castle wall, because they bounce off it. A ghoul on the
    /// same side has to charge straight at them, not circle the castle.
    #[test]
    fn ghouls_attack_monsters_at_the_castle_wall() {
        let mut app = app();
        app.add_plugins((AssetPlugin::default(), CollisionPlugin, CombatPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins(crate::castle::CastlePlugin);
        let monster = spawn_monster(
            &mut app,
            Vec3::new(CASTLE_RADIUS + GREEN_SLIME.radius, 0.0, 1.0),
        );
        app.world_mut().spawn(ghoul(Vec3::new(9.0, 0.0, 2.0)));

        for _ in 0..60 {
            app.update();
        }

        let health = app
            .world()
            .get::<Health>(monster)
            .map_or(0.0, |health| health.0);
        assert!(
            health < GREEN_SLIME.health,
            "the ghoul never reached the monster"
        );
    }

    #[test]
    fn a_ghoul_fights_monsters_it_reaches() {
        let mut app = app();
        app.add_plugins((CollisionPlugin, CombatPlugin));
        app.world_mut().spawn(ghoul(Vec3::new(6.0, 0.0, 0.0)));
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
    fn speed_upgrades_make_ghouls_faster() {
        let mut app = app_with_shop();
        upgrade(&mut app, Upgrade::GhoulSpeed, 2);
        let ghoul = app.world_mut().spawn(ghoul(Vec3::new(0.0, 0.0, 6.0))).id();
        spawn_monster(&mut app, Vec3::new(0.0, 0.0, 15.0));
        app.update();

        let speed = app.world().get::<Velocity>(ghoul).unwrap().0.length();
        let expected = GHOUL_SPEED * (1.0 + 2.0 * GHOUL_SPEED_PER_LEVEL);
        assert!((speed - expected).abs() < 1e-4, "{speed}");
    }

    #[test]
    fn damage_upgrades_apply_to_existing_and_new_ghouls() {
        let mut app = app_with_shop();
        let existing = app.world_mut().spawn(ghoul(Vec3::new(0.0, 0.0, 6.0))).id();
        app.update();

        upgrade(&mut app, Upgrade::GhoulDamage, 3);
        let new = app.world_mut().spawn(ghoul(Vec3::new(0.0, 0.0, -6.0))).id();
        app.update();

        for ghoul in [existing, new] {
            let damage = app.world().get::<Damage>(ghoul).unwrap().0;
            assert_eq!(damage, GHOUL_DAMAGE + 3.0 * GHOUL_DAMAGE_PER_LEVEL);
        }
    }
}
