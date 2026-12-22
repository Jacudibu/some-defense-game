//! Death knights (see `docs/gdd/vision.md`): an elite unit for the late game. They behave
//! like ghouls, but they're few and expensive, slower, and hit much harder.

use std::time::Duration;

use bevy::prelude::*;

use crate::{
    GameSystems, RunScoped, Unit,
    billboard::UnitAppearance,
    collision::{Collider, Side},
    combat::{Damage, Kills, KnockbackPower, RecoveryTime},
    configure_game_systems,
    ghouls::{Leaving, Roamer, Wander},
    monsters::Monster,
    movement::Velocity,
    random::GameRng,
    shop::Purchases,
    tiers::CurrentTier,
    upgrades::{Upgrade, level, speed_factor},
};

/// Speed when charging a monster, in world units per second.
pub const DEATH_KNIGHT_SPEED: f32 = 2.5;
/// Speed when wandering around with nothing to fight.
pub const DEATH_KNIGHT_WANDER_SPEED: f32 = 1.0;
pub const DEATH_KNIGHT_RADIUS: f32 = 0.7;
pub const DEATH_KNIGHT_HEIGHT: f32 = 2.2;
pub const DEATH_KNIGHT_DAMAGE: f32 = 6.0;
/// Each level of the speed upgrade adds this much of the base speed.
pub const DEATH_KNIGHT_SPEED_PER_LEVEL: f32 = 0.2;
/// Each level of the damage upgrade adds this much damage.
pub const DEATH_KNIGHT_DAMAGE_PER_LEVEL: f32 = 3.0;
/// How far a death knight pushes monsters, in world units.
pub const DEATH_KNIGHT_KNOCKBACK: f32 = 5.0;
pub const DEATH_KNIGHT_RECOVERY: Duration = Duration::from_millis(800);
const DEATH_KNIGHT_COLOR: Color = Color::srgb(0.16, 0.15, 0.22);

/// Marks a death knight.
#[derive(Component, Debug, Default)]
#[require(Wander)]
pub struct DeathKnight;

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

fn steer_death_knights(
    mut rng: ResMut<GameRng>,
    purchases: Option<Res<Purchases>>,
    tier: Res<CurrentTier>,
    mut death_knights: Query<
        (&Transform, &mut Velocity, &mut Wander, Option<&mut Leaving>),
        With<DeathKnight>,
    >,
    monsters: Query<&Transform, With<Monster>>,
) {
    let speed_up = death_knight_speed_factor(purchases.as_deref());
    let roamer = Roamer {
        radius: DEATH_KNIGHT_RADIUS,
        speed: DEATH_KNIGHT_SPEED * speed_up,
        wander_speed: DEATH_KNIGHT_WANDER_SPEED * speed_up,
    };
    for (transform, mut velocity, mut wander, mut leaving) in &mut death_knights {
        velocity.0 = roamer.steer(
            transform.translation,
            &mut wander,
            leaving.as_deref_mut(),
            monsters.iter(),
            tier.definition(),
            &mut rng,
        );
    }
}

/// Gives every death knight the damage of the current upgrade level: existing ones when the
/// level changes, and new ones when they arrive.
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
    use crate::{
        collision::CollisionPlugin,
        combat::{CombatPlugin, Health},
        ghouls::ghoul,
        monster_kinds::{MonsterKind, THE_SLIME_KING},
        monsters::monster,
        movement::MovementPlugin,
        tiers::{CASTLE, StartingTier, Tier},
    };
    use bevy::time::TimeUpdateStrategy;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(3))
            .insert_resource(StartingTier(Tier::Castle))
            .init_resource::<Purchases>()
            .add_plugins((
                MinimalPlugins,
                MovementPlugin,
                CollisionPlugin,
                CombatPlugin,
                DeathKnightsPlugin,
            ))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )));
        app
    }

    #[test]
    fn a_death_knight_charges_a_nearby_monster() {
        let mut app = app();
        let start = Vec3::X * (CASTLE.radius + 2.0);
        let death_knight = app.world_mut().spawn(death_knight(start)).id();
        let target = monster(MonsterKind::GreenSlime, start + Vec3::X * 5.0);
        app.world_mut().spawn(target);
        app.update();

        let velocity = app.world().get::<Velocity>(death_knight).unwrap().0;
        assert!(velocity.abs_diff_eq(Vec3::X * DEATH_KNIGHT_SPEED, 1e-4));
    }

    #[test]
    fn death_knights_hit_harder_and_push_farther_than_ghouls() {
        // Hits the Slime King once, and returns the damage and how far he was pushed.
        fn hit(attacker: impl Bundle) -> (f32, f32) {
            let mut app = app();
            let start = Vec3::X * 20.0;
            let king = app
                .world_mut()
                .spawn(monster(MonsterKind::SlimeKing, start))
                .id();
            let attacker = app.world_mut().spawn(attacker).id();
            app.update();
            app.world_mut().entity_mut(attacker).despawn();
            for _ in 0..20 {
                app.update();
            }
            let health = app.world().get::<Health>(king).unwrap().0;
            let position = app.world().get::<Transform>(king).unwrap().translation;
            (THE_SLIME_KING.health - health, position.distance(start))
        }

        let position = Vec3::X * 19.0;
        let (ghoul_damage, ghoul_push) = hit(ghoul(position));
        let (knight_damage, knight_push) = hit(death_knight(position));
        assert!(ghoul_damage > 0.0 && ghoul_push > 0.0);
        assert!(knight_damage > ghoul_damage * 3.0);
        assert!(knight_push > ghoul_push);
    }

    #[test]
    fn upgrades_apply_to_existing_and_new_death_knights() {
        let mut app = app();
        let position = Vec3::X * 10.0;
        let old = app.world_mut().spawn(death_knight(position)).id();
        app.update();
        let mut purchases = app.world_mut().resource_mut::<Purchases>();
        purchases.set_bought(Upgrade::DeathKnightDamage, 2);
        purchases.set_bought(Upgrade::DeathKnightSpeed, 1);
        let new = app.world_mut().spawn(death_knight(position)).id();
        app.update();

        let expected = DEATH_KNIGHT_DAMAGE + 2.0 * DEATH_KNIGHT_DAMAGE_PER_LEVEL;
        for death_knight in [old, new] {
            assert_eq!(app.world().get::<Damage>(death_knight).unwrap().0, expected);
            let speed = app.world().get::<Velocity>(death_knight).unwrap().length();
            let wandering = DEATH_KNIGHT_WANDER_SPEED * (1.0 + DEATH_KNIGHT_SPEED_PER_LEVEL);
            assert!((speed - wandering).abs() < 1e-4, "{speed}");
        }
    }
}
