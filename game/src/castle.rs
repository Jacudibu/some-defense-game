//! The castle in the center of the plain (see `docs/gdd/combat.md`).
//!
//! The castle is immovable and has health. A monster that runs into it damages it, bounces
//! off a fair distance and is stunned for a moment. The castle flashes and shakes when hit,
//! and the run ends when its health reaches zero.
//!
//! The castle can be upgraded: more HP, and thorns that hurt monsters running into it. A
//! repair, bought in the shop, heals it.
//!
//! Friendly ground units, such as ghouls and the player character, can't walk through
//! the castle either. They're stopped at its wall and slide along it. Units that steer
//! themselves use [`direction_around_castle`] to walk around it instead of into it.

use std::time::Duration;

use bevy::prelude::*;

use crate::{
    GameState, GameSystems,
    billboard::HitFlash,
    castle_models::{CastleGlow, CastleHit, CastleModelsPlugin},
    collision::{Collider, Collision, Side},
    combat::{
        Health, HitLanded, Kills, MonsterKilled, Projectile, Recovering, knockback_taken,
        souls_dropped,
    },
    configure_game_systems,
    ghouls::Leaving,
    monster_kinds::MonsterKind,
    movement::Knockback,
    shop::{Bought, Purchases, ShopItem},
    tiers::{CurrentTier, MovedUp, TierDefinition, reset_tier},
    unit_info::Identity,
    upgrades::{Upgrade, level},
};

/// The castle's collider is at least this tall, so attackers run into the ritual circle, too,
/// although it's flat.
const MIN_COLLIDER_HEIGHT: f32 = 1.0;
/// Each level of the HP upgrade adds this much maximum health, and heals as much.
pub const CASTLE_HEALTH_PER_LEVEL: f32 = 5.0;
/// Each level of the thorns upgrade adds this much damage to monsters running into the
/// castle. Without the upgrade, they take none.
pub const THORNS_DAMAGE_PER_LEVEL: f32 = 1.0;
/// How much health a repair restores, up to the maximum.
pub const REPAIR_AMOUNT: f32 = 5.0;
/// Damage a monster deals to the castle when it runs into it.
pub const MONSTER_CASTLE_DAMAGE: f32 = 1.0;
/// How far the castle pushes a monster that runs into it, in world units.
pub const CASTLE_KNOCKBACK: f32 = 4.0;
/// How far the shockwave pushes monsters when the castle moves up, in world units.
pub const SHOCKWAVE_KNOCKBACK: f32 = 9.0;
/// Even bosses feel at least this much of the shockwave, however well they hold their ground.
const SHOCKWAVE_MIN_TAKEN: f32 = 0.25;
/// How long the shockwave stuns monsters.
pub const SHOCKWAVE_RECOVERY: Duration = Duration::from_millis(1500);
/// How long a monster is stunned after bouncing off the castle. While stunned, it doesn't
/// walk or collide, so it can't hit the castle twice in one bounce.
pub const MONSTER_BOUNCE_RECOVERY: Duration = Duration::from_millis(400);

const HEALTH_BAR_WIDTH: f32 = 300.0;
const HEALTH_BAR_HEIGHT: f32 = 14.0;

/// Marks the castle. It stands at the origin, and its model is a child entity, see
/// [`castle_models`](crate::castle_models).
#[derive(Component, Debug, Default)]
#[require(Transform, Visibility)]
pub struct Castle;

/// The castle's health. The run ends when it reaches zero.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct CastleHealth {
    pub current: f32,
    pub max: f32,
}

/// The inner, colored part of the castle's health bar.
#[derive(Component)]
pub struct HealthBarFill;

pub struct CastlePlugin;

impl Plugin for CastlePlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<Collision>()
            .add_message::<HitLanded>()
            .add_message::<MonsterKilled>()
            .add_message::<CastleFell>()
            .add_message::<Bought>()
            .add_plugins(CastleModelsPlugin)
            .add_systems(Startup, (spawn_castle, spawn_health_bar))
            .add_systems(OnEnter(GameState::Playing), reset_castle.after(reset_tier))
            .add_systems(
                Update,
                (
                    resolve_castle_hits.in_set(GameSystems::ResolveCollisions),
                    (upgrade_castle_health, repair_with_purchases)
                        .chain()
                        .in_set(GameSystems::Spawn),
                    fit_castle_to_tier
                        .run_if(resource_changed::<CurrentTier>)
                        .after(GameSystems::Spawn)
                        .before(GameSystems::Steer),
                    update_health_bar,
                    shockwave.in_set(GameSystems::Steer),
                    // After all movement, and before collisions, so that units are never
                    // seen inside the castle.
                    keep_friendly_units_outside
                        .after(GameSystems::Move)
                        .before(GameSystems::DetectCollisions),
                ),
            );
    }
}

fn spawn_castle(mut commands: Commands, tier: Res<CurrentTier>) {
    let tier = tier.definition();
    commands.spawn((
        Name::new("Castle"),
        Castle,
        Kills::default(),
        CastleGlow::default(),
        castle_collider(tier),
        Side::Player,
        CastleHealth {
            current: tier.health,
            max: tier.health,
        },
    ));
}

fn castle_collider(tier: &TierDefinition) -> Collider {
    Collider {
        radius: tier.radius,
        height: tier.wall_height.max(MIN_COLLIDER_HEIGHT),
    }
}

/// Gives the castle the size of its new tier. Friendly units that end up inside are moved out
/// in the same frame, by [`keep_friendly_units_outside`].
fn fit_castle_to_tier(tier: Res<CurrentTier>, mut castles: Query<&mut Collider, With<Castle>>) {
    let tier = tier.definition();
    for mut collider in &mut castles {
        *collider = castle_collider(tier);
    }
}

/// Restores the castle to its starting health at the start of every run, and forgets its
/// kills. Upgrades start over with each run, too.
fn reset_castle(
    mut commands: Commands,
    mut castles: Query<(Entity, &mut CastleHealth, &mut Kills)>,
    tier: Res<CurrentTier>,
) {
    for (castle, mut health, mut kills) in &mut castles {
        *kills = Kills::default();
        health.max = tier.definition().health;
        health.current = health.max;
        commands.entity(castle).remove::<CastleHit>();
    }
}

/// Gives the castle the maximum health of its tier and the current HP upgrade level. Raising
/// it heals the castle by as much.
fn upgrade_castle_health(
    purchases: Option<Res<Purchases>>,
    tier: Res<CurrentTier>,
    mut castles: Query<&mut CastleHealth>,
) {
    let max = tier.definition().health
        + level(purchases.as_deref(), Upgrade::CastleHealth) as f32 * CASTLE_HEALTH_PER_LEVEL;
    for mut health in &mut castles {
        if health.max == max {
            continue;
        }
        let gained = (max - health.max).max(0.0);
        health.max = max;
        health.current = (health.current + gained).min(max);
    }
}

/// Heals the castle for every repair bought.
fn repair_with_purchases(mut bought: MessageReader<Bought>, mut castles: Query<&mut CastleHealth>) {
    let repairs = bought
        .read()
        .filter(|Bought(item)| *item == ShopItem::Repair)
        .count();
    if repairs == 0 {
        return;
    }
    for mut health in &mut castles {
        health.current = (health.current + repairs as f32 * REPAIR_AMOUNT).min(health.max);
    }
}

/// When the castle moves up, every monster is thrown outward and stunned.
fn shockwave(
    mut commands: Commands,
    mut moved_up: MessageReader<MovedUp>,
    mut monsters: Query<(Entity, &Transform, &mut Knockback, Option<&MonsterKind>), With<Health>>,
) {
    if moved_up.read().count() == 0 {
        return;
    }
    for (monster, transform, mut knockback, kind) in &mut monsters {
        let outward = transform.translation.with_y(0.0).normalize_or(Vec3::X);
        let taken = knockback_taken(kind).max(SHOCKWAVE_MIN_TAKEN);
        knockback.push(outward, SHOCKWAVE_KNOCKBACK * taken);
        commands
            .entity(monster)
            .insert(Recovering::for_duration(SHOCKWAVE_RECOVERY));
    }
}

/// The castle's health reached zero. The attacker may be dead by now too, so this says who it
/// was.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct CastleFell {
    /// Who landed the final blow, if they have a name.
    pub by: Option<Identity>,
    pub kind: Option<MonsterKind>,
}

fn resolve_castle_hits(
    mut commands: Commands,
    mut collisions: MessageReader<Collision>,
    mut castles: Query<(&Transform, &mut CastleHealth), With<Castle>>,
    mut monsters: Query<
        (
            &Transform,
            &mut Knockback,
            Option<&mut Health>,
            Option<&MonsterKind>,
            Option<&Identity>,
        ),
        Without<Castle>,
    >,
    mut next_state: ResMut<NextState<GameState>>,
    mut hits: MessageWriter<HitLanded>,
    mut killed: MessageWriter<MonsterKilled>,
    mut fell: MessageWriter<CastleFell>,
    purchases: Option<Res<Purchases>>,
) {
    let thorns =
        level(purchases.as_deref(), Upgrade::CastleThorns) as f32 * THORNS_DAMAGE_PER_LEVEL;
    for collision in collisions.read() {
        let Ok((castle_transform, mut health)) = castles.get_mut(collision.player) else {
            continue;
        };
        let Ok((monster_transform, mut knockback, monster_health, kind, identity)) =
            monsters.get_mut(collision.monster)
        else {
            continue;
        };
        if monster_health
            .as_ref()
            .is_some_and(|health| health.0 <= 0.0)
        {
            // Already killed by someone else this frame.
            continue;
        }

        let direction = (monster_transform.translation - castle_transform.translation)
            .with_y(0.0)
            .normalize_or(Vec3::X);
        knockback.push(direction, CASTLE_KNOCKBACK * knockback_taken(kind));
        commands
            .entity(collision.monster)
            .insert(Recovering::for_duration(MONSTER_BOUNCE_RECOVERY));

        let was_standing = health.current > 0.0;
        health.current = (health.current - MONSTER_CASTLE_DAMAGE).max(0.0);
        commands
            .entity(collision.player)
            .insert(CastleHit::default());
        hits.write(HitLanded {
            position: monster_transform.translation,
        });
        if health.current <= 0.0 {
            next_state.set(GameState::GameOver);
            // Only the first of several blows in the same frame is the final one.
            if was_standing {
                fell.write(CastleFell {
                    by: identity.cloned(),
                    kind: kind.copied(),
                });
            }
        }

        // Thorns hurt the monster, and can kill it like any other blow.
        if let Some(mut monster_health) = monster_health
            && thorns > 0.0
        {
            monster_health.0 -= thorns;
            if monster_health.0 <= 0.0 {
                commands.entity(collision.monster).despawn();
                killed.write(MonsterKilled {
                    position: monster_transform.translation,
                    direction,
                    souls: souls_dropped(kind),
                    kind: kind.copied(),
                    victim: identity.cloned(),
                    killer: collision.player,
                });
            } else {
                commands
                    .entity(collision.monster)
                    .insert(HitFlash::default());
            }
        }
    }
}

/// Extra room that units steering around the castle keep from its wall, in world units.
const STEERING_CLEARANCE: f32 = 0.3;
/// How far a path may dip into the castle before the castle counts as in the way. Without it,
/// rounding errors would trap units that stand exactly against the wall.
const WALL_TOLERANCE: f32 = 0.05;

/// The direction a ground unit at `from` with the given `radius` should walk to reach `to`
/// without running into the castle, which has the given `tier`. The result is a unit vector on the ground, or zero if
/// `from` and `to` are the same point.
///
/// If the castle isn't in the way, that's straight at `to`. Otherwise it's toward the point
/// where the unit's path touches the castle on the side closer to `to`, or along the wall if
/// the unit is already standing against it. The castle stands at the origin. Tiers that don't
/// block units are never in the way.
pub fn direction_around_castle(from: Vec3, to: Vec3, radius: f32, tier: &TierDefinition) -> Vec3 {
    let from = from.with_y(0.0);
    let to = to.with_y(0.0);
    let straight = (to - from).normalize_or_zero();
    if !tier.blocks_units {
        return straight;
    }
    // Units can't get closer to the center than this, because the castle pushes them out.
    let blocked_radius = tier.radius + radius;
    // When going around, units keep a little more room, so they don't scrape along the wall.
    let clear_radius = blocked_radius + STEERING_CLEARANCE;

    // Is the castle in the way? Only if the path crosses into the castle. A target at the
    // wall, such as a monster that just bounced off it, counts as standing at the wall.
    let goal = if to.length() < blocked_radius {
        to.normalize_or(Vec3::Z) * blocked_radius
    } else {
        to
    };
    let path = goal - from;
    let along = (-from).dot(path) / path.length_squared().max(f32::EPSILON);
    let closest = from + path * along.clamp(0.0, 1.0);
    // The tolerance lets a unit that's pressed against the wall walk away from it.
    if closest.length() >= blocked_radius - WALL_TOLERANCE {
        return straight;
    }

    let distance = from.length();
    let outward = from.normalize_or(Vec3::Z);
    // Of the two ways around, take the one that leads closer to the target. If both are
    // equally good, any choice works, as long as it's the same every frame.
    let pick = |candidates: [Vec3; 2]| {
        let [a, b] = candidates;
        if a.distance_squared(to) <= b.distance_squared(to) {
            a
        } else {
            b
        }
    };

    if distance <= clear_radius {
        // Close to the wall: walk along it.
        let along_wall = Vec3::new(-outward.z, 0.0, outward.x);
        let step = pick([from + along_wall, from - along_wall]) - from;
        return step.normalize();
    }

    // Head for the point where the path just touches the castle, with some room to spare.
    // Seen from the castle's center, it's at this angle from the unit.
    let angle = (clear_radius / distance).acos();
    let tangent_points =
        [angle, -angle].map(|angle| Quat::from_rotation_y(angle).mul_vec3(outward) * clear_radius);
    (pick(tangent_points) - from).normalize()
}

/// Moves friendly ground units that ended up inside the castle back out to its wall.
///
/// Only the part of their movement that points into the castle is undone, so a unit
/// walking into the wall at an angle slides along it. Units above the castle, and
/// projectiles, aren't affected, and neither are new units that are still [`Leaving`].
fn keep_friendly_units_outside(
    mut units: Query<
        (&mut Transform, &Collider, &Side),
        (Without<Castle>, Without<Projectile>, Without<Leaving>),
    >,
    castles: Query<&Transform, With<Castle>>,
    tier: Res<CurrentTier>,
) {
    let tier = tier.definition();
    let Ok(castle) = castles.single() else {
        return;
    };
    if !tier.blocks_units {
        return;
    }
    let center = castle.translation.with_y(0.0);
    for (mut transform, collider, side) in &mut units {
        if *side == Side::Monster || transform.translation.y >= tier.wall_height {
            continue;
        }
        let offset = transform.translation.with_y(0.0) - center;
        let min_distance = tier.radius + collider.radius;
        if offset.length_squared() >= min_distance * min_distance {
            continue;
        }
        // A unit exactly in the center goes out toward the camera.
        let outward = offset.normalize_or(Vec3::Z);
        let outside = center + outward * min_distance;
        transform.translation = outside.with_y(transform.translation.y);
    }
}

fn spawn_health_bar(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Castle health bar"),
            Node {
                position_type: PositionType::Absolute,
                // Below the wave bar.
                top: Val::Px(44.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-HEALTH_BAR_WIDTH / 2.0)),
                width: Val::Px(HEALTH_BAR_WIDTH),
                height: Val::Px(HEALTH_BAR_HEIGHT),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        ))
        .with_child((
            HealthBarFill,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.80, 0.15, 0.15)),
        ));
}

fn update_health_bar(
    castles: Query<&CastleHealth, Changed<CastleHealth>>,
    mut fills: Query<&mut Node, With<HealthBarFill>>,
) {
    let Ok(health) = castles.single() else {
        return;
    };
    for mut node in &mut fills {
        node.width = Val::Percent(health.current / health.max * 100.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monster_kinds::{GREEN_SLIME, MonsterKind};
    use crate::{
        collision::CollisionPlugin,
        combat::CombatPlugin,
        ghouls::ghoul,
        monsters::{MonstersPlugin, monster},
        movement::{Knockback, MovementPlugin},
        player::{PLAYER_RADIUS, Player, PlayerPlugin},
        tiers::{CASTLE, StartingTier, Tier},
    };
    use bevy::time::TimeUpdateStrategy;

    const CASTLE_RADIUS: f32 = CASTLE.radius;
    const CASTLE_MAX_HEALTH: f32 = CASTLE.health;

    fn app() -> App {
        let mut app = base_app();
        app.update();
        app
    }

    fn base_app() -> App {
        let mut app = App::new();
        app.insert_resource(StartingTier(Tier::Castle))
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .add_plugins((
                MovementPlugin,
                CollisionPlugin,
                CombatPlugin,
                MonstersPlugin,
                CastlePlugin,
            ));
        app
    }

    fn castle(app: &mut App) -> Entity {
        app.world_mut()
            .query_filtered::<Entity, With<Castle>>()
            .single(app.world())
            .unwrap()
    }

    fn health(app: &mut App) -> f32 {
        let castle = castle(app);
        app.world().get::<CastleHealth>(castle).unwrap().current
    }

    /// Spawns a monster touching the castle wall.
    fn spawn_monster_at_wall(app: &mut App) -> Entity {
        app.world_mut()
            .spawn(monster(
                MonsterKind::GreenSlime,
                Vec3::new(CASTLE_RADIUS + 0.3, 0.0, 0.0),
            ))
            .id()
    }

    #[test]
    fn spawns_one_castle_at_the_center() {
        let mut app = app();
        let castle = castle(&mut app);

        let transform = app.world().get::<Transform>(castle).unwrap();
        assert_eq!(transform.translation, Vec3::ZERO);
    }

    #[test]
    fn a_monster_hitting_the_castle_damages_it_and_bounces_off() {
        let mut app = app();
        let castle = castle(&mut app);
        let monster = spawn_monster_at_wall(&mut app);

        for _ in 0..10 {
            app.update();
        }

        assert_eq!(health(&mut app), CASTLE_MAX_HEALTH - MONSTER_CASTLE_DAMAGE);
        let distance = app.world().get::<Transform>(monster).unwrap().translation.x;
        assert!(
            distance > CASTLE_RADIUS + 2.0,
            "pushed far away: {distance}"
        );
        assert_eq!(
            app.world().get::<Transform>(castle).unwrap().translation,
            Vec3::ZERO,
            "the castle doesn't move"
        );
        assert!(app.world().get::<CastleHit>(castle).is_some());
    }

    fn set_level(app: &mut App, upgrade: Upgrade, level: u32) {
        let mut purchases = app
            .world_mut()
            .remove_resource::<Purchases>()
            .unwrap_or_default();
        purchases.set_bought(upgrade, level);
        app.insert_resource(purchases);
    }

    fn set_health(app: &mut App, current: f32) {
        let castle = castle(app);
        app.world_mut()
            .get_mut::<CastleHealth>(castle)
            .unwrap()
            .current = current;
    }

    fn max_health(app: &mut App) -> f32 {
        let castle = castle(app);
        app.world().get::<CastleHealth>(castle).unwrap().max
    }

    fn monster_health(app: &App, monster: Entity) -> Option<f32> {
        app.world().get::<Health>(monster).map(|health| health.0)
    }

    #[test]
    fn hp_upgrades_raise_the_maximum_and_heal_as_much() {
        let mut app = app();
        set_health(&mut app, 10.0);

        set_level(&mut app, Upgrade::CastleHealth, 2);
        app.update();

        assert_eq!(
            max_health(&mut app),
            CASTLE_MAX_HEALTH + 2.0 * CASTLE_HEALTH_PER_LEVEL
        );
        assert_eq!(health(&mut app), 10.0 + 2.0 * CASTLE_HEALTH_PER_LEVEL);
    }

    #[test]
    fn without_thorns_monsters_hitting_the_castle_are_unharmed() {
        let mut app = app();
        let monster = spawn_monster_at_wall(&mut app);
        app.update();

        assert_eq!(monster_health(&app, monster), Some(GREEN_SLIME.health));
    }

    #[test]
    fn thorns_hurt_monsters_hitting_the_castle() {
        let mut app = app();
        set_level(&mut app, Upgrade::CastleThorns, 1);
        let monster = spawn_monster_at_wall(&mut app);
        app.update();

        assert_eq!(
            monster_health(&app, monster),
            Some(GREEN_SLIME.health - THORNS_DAMAGE_PER_LEVEL)
        );
    }

    #[test]
    fn thorns_can_kill() {
        let mut app = app();
        set_level(&mut app, Upgrade::CastleThorns, GREEN_SLIME.health as u32);
        let monster = spawn_monster_at_wall(&mut app);
        app.update();

        assert!(app.world().get_entity(monster).is_err());
        let kills: Vec<_> = app
            .world()
            .resource::<Messages<MonsterKilled>>()
            .iter_current_update_messages()
            .cloned()
            .collect();
        assert_eq!(kills.len(), 1, "it drops its soul like any other");
        assert!(kills[0].direction.x > 0.9, "knocked away from the castle");
        assert!(
            app.world().get::<Castle>(kills[0].killer).is_some(),
            "credited to the castle"
        );
    }

    #[test]
    fn the_final_blow_is_reported_once_even_if_the_attacker_dies() {
        let mut app = app();
        set_level(&mut app, Upgrade::CastleThorns, GREEN_SLIME.health as u32);
        // Raising the level heals the castle, so let that happen first.
        app.update();
        set_health(&mut app, MONSTER_CASTLE_DAMAGE);
        let blorp = Identity {
            name: "Blorp".to_string(),
            age: 3,
            biography: "Mostly water.",
        };
        let first = spawn_monster_at_wall(&mut app);
        let second = spawn_monster_at_wall(&mut app);
        for monster in [first, second] {
            app.world_mut().entity_mut(monster).insert(blorp.clone());
        }
        app.update();

        assert!(app.world().get_entity(first).is_err(), "thorns killed it");
        let fell: Vec<_> = app
            .world()
            .resource::<Messages<CastleFell>>()
            .iter_current_update_messages()
            .cloned()
            .collect();
        assert_eq!(
            fell,
            [CastleFell {
                by: Some(blorp),
                kind: Some(MonsterKind::GreenSlime),
            }]
        );
    }

    #[test]
    fn a_new_run_forgets_the_castles_kills() {
        let mut app = app();
        let castle = castle(&mut app);
        app.world_mut().get_mut::<Kills>(castle).unwrap().0 = 5;

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert_eq!(app.world().get::<Kills>(castle), Some(&Kills(0)));
    }

    #[test]
    fn repairs_heal_the_castle_up_to_its_maximum() {
        let mut app = app();
        set_health(&mut app, CASTLE_MAX_HEALTH - 30.0);
        app.world_mut().write_message(Bought(ShopItem::Repair));
        app.update();
        assert_eq!(health(&mut app), CASTLE_MAX_HEALTH - 30.0 + REPAIR_AMOUNT);

        for _ in 0..10 {
            app.world_mut().write_message(Bought(ShopItem::Repair));
        }
        app.update();
        assert_eq!(health(&mut app), CASTLE_MAX_HEALTH);
    }

    #[test]
    fn a_new_run_starts_with_the_starting_health() {
        let mut app = app();
        set_level(&mut app, Upgrade::CastleHealth, 3);
        app.update();
        app.insert_resource(Purchases::default());
        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert_eq!(max_health(&mut app), CASTLE_MAX_HEALTH);
        assert_eq!(health(&mut app), CASTLE_MAX_HEALTH);
    }

    #[test]
    fn a_monster_keeps_coming_back_and_hits_again() {
        let mut app = app();
        spawn_monster_at_wall(&mut app);

        // Bounce, recover, and walk back: 5 seconds is plenty.
        for _ in 0..250 {
            app.update();
        }

        assert!(health(&mut app) <= CASTLE_MAX_HEALTH - 2.0 * MONSTER_CASTLE_DAMAGE);
    }

    #[test]
    fn zero_health_ends_the_run() {
        let mut app = app();
        let castle = castle(&mut app);
        app.world_mut()
            .get_mut::<CastleHealth>(castle)
            .unwrap()
            .current = MONSTER_CASTLE_DAMAGE;
        spawn_monster_at_wall(&mut app);

        app.update();
        app.update();

        assert_eq!(health(&mut app), 0.0);
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::GameOver
        );
    }

    #[test]
    fn the_health_bar_shows_the_castle_health() {
        let mut app = app();
        let castle = castle(&mut app);
        app.world_mut()
            .get_mut::<CastleHealth>(castle)
            .unwrap()
            .current = CASTLE_MAX_HEALTH / 4.0;

        app.update();

        let width = app
            .world_mut()
            .query_filtered::<&Node, With<HealthBarFill>>()
            .single(app.world())
            .unwrap()
            .width;
        assert_eq!(width, Val::Percent(25.0));
    }

    fn ground_distance(app: &App, entity: Entity) -> f32 {
        app.world()
            .get::<Transform>(entity)
            .unwrap()
            .translation
            .with_y(0.0)
            .length()
    }

    /// The castle test app plus the player character, steered by held-down keys.
    fn app_with_player() -> (App, Entity) {
        let mut app = base_app();
        app.init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(PlayerPlugin);
        app.update();
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<Player>>()
            .single(app.world())
            .unwrap();
        (app, player)
    }

    fn hold(app: &mut App, key: KeyCode, frames: u32) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        for _ in 0..frames {
            app.update();
        }
    }

    #[test]
    fn units_walk_straight_when_the_castle_isnt_in_the_way() {
        let from = Vec3::new(10.0, 0.0, 0.0);
        let to = Vec3::new(10.0, 0.0, -10.0);
        assert_eq!(direction_around_castle(from, to, 0.5, &CASTLE), Vec3::NEG_Z);
    }

    #[test]
    fn units_head_around_the_castle_on_the_side_closer_to_the_target() {
        let from = Vec3::new(0.0, 0.0, 10.0);
        let to = Vec3::new(-1.0, 0.0, -10.0);

        let direction = direction_around_castle(from, to, 0.5, &CASTLE);

        assert!(direction.x < 0.0, "goes around the left: {direction}");
        assert!(direction.z < 0.0, "still makes progress: {direction}");
        // Walking that way doesn't hit the castle: the path stays outside of it.
        let closest_approach = from - direction * from.dot(direction);
        assert!(closest_approach.length() >= CASTLE_RADIUS + 0.5);
    }

    #[test]
    fn units_against_the_wall_can_walk_away_from_it() {
        let from = Vec3::new(0.0, 0.0, CASTLE_RADIUS + 0.5);
        let to = Vec3::new(3.0, 0.0, 12.0);

        let direction = direction_around_castle(from, to, 0.5, &CASTLE);

        assert!(
            direction.abs_diff_eq((to - from).normalize(), 1e-5),
            "straight to the target: {direction}"
        );
    }

    #[test]
    fn units_head_straight_for_targets_at_the_wall_on_their_side() {
        let from = Vec3::new(9.0, 0.0, 2.0);
        let to = Vec3::new(CASTLE_RADIUS + 0.45, 0.0, 1.0);

        let direction = direction_around_castle(from, to, 0.5, &CASTLE);

        assert!(
            direction.abs_diff_eq((to - from).normalize(), 1e-5),
            "{direction}"
        );
    }

    #[test]
    fn units_against_the_wall_walk_along_it() {
        let from = Vec3::new(0.0, 0.0, CASTLE_RADIUS + 0.5);
        let to = Vec3::new(0.5, 0.0, -10.0);

        let direction = direction_around_castle(from, to, 0.5, &CASTLE);

        assert!(direction.z.abs() < 1e-5, "along the wall: {direction}");
        assert!(direction.x > 0.0, "toward the target's side: {direction}");
    }

    #[test]
    fn the_player_walking_into_the_castle_stops_at_its_wall() {
        let (mut app, player) = app_with_player();
        let wall = CASTLE_RADIUS + PLAYER_RADIUS;

        // The player starts at the gate facing the camera. W walks straight at the castle.
        hold(&mut app, KeyCode::KeyW, 100);

        let distance = ground_distance(&app, player);
        assert!((distance - wall).abs() < 1e-3, "{distance}");
    }

    #[test]
    fn a_unit_walking_into_the_wall_at_an_angle_slides_along_it() {
        let (mut app, player) = app_with_player();
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation = Vec3::new(1.0, 0.0, CASTLE_RADIUS + 3.0);

        // Walking north for 4 seconds would cross the castle if it weren't there.
        hold(&mut app, KeyCode::KeyW, 200);

        let position = app.world().get::<Transform>(player).unwrap().translation;
        assert!(position.z < 0.0, "got around the castle: {position}");
        assert!(
            position.x > 0.0,
            "around the side it was closer to: {position}"
        );
        assert!(ground_distance(&app, player) >= CASTLE_RADIUS + PLAYER_RADIUS - 1e-3);
    }

    #[test]
    fn a_ghoul_knocked_back_into_the_castle_ends_up_outside() {
        let mut app = app();
        let ghoul = app
            .world_mut()
            .spawn(ghoul(Vec3::new(CASTLE_RADIUS + 1.0, 0.0, 0.0)))
            .id();
        app.world_mut()
            .get_mut::<Knockback>(ghoul)
            .unwrap()
            .push(Vec3::NEG_X, 6.0);

        for _ in 0..50 {
            app.update();
            assert!(ground_distance(&app, ghoul) >= CASTLE_RADIUS + 0.5 - 1e-3);
        }
    }

    #[test]
    fn moving_up_makes_the_castle_bigger_and_pushes_units_out() {
        let mut app = base_app();
        app.insert_resource(StartingTier(Tier::FortifiedCircle));
        app.update();
        let castle = castle(&mut app);
        app.world_mut()
            .get_mut::<CastleHealth>(castle)
            .unwrap()
            .current = 7.0;
        let radius = |app: &App| app.world().get::<Collider>(castle).unwrap().radius;
        assert_eq!(radius(&app), Tier::FortifiedCircle.definition().radius);
        let at_the_wall = Vec3::X * (Tier::FortifiedCircle.definition().radius + 0.5);
        let ghoul = app.world_mut().spawn(ghoul(at_the_wall)).id();

        app.insert_resource(CurrentTier(Tier::Castle));
        app.update();

        assert_eq!(radius(&app), CASTLE_RADIUS);
        assert!(ground_distance(&app, ghoul) >= CASTLE_RADIUS + 0.5 - 1e-3);
        let gained = CASTLE_MAX_HEALTH - Tier::FortifiedCircle.definition().health;
        assert_eq!(health(&mut app), 7.0 + gained, "health carries over");
    }

    #[test]
    fn units_walk_across_the_ritual_circle() {
        let from = Vec3::new(0.0, 0.0, 10.0);
        let to = Vec3::new(0.0, 0.0, -10.0);
        let tier = Tier::RitualCircle.definition();
        assert_eq!(direction_around_castle(from, to, 0.5, tier), Vec3::NEG_Z);

        let mut app = base_app();
        app.insert_resource(StartingTier(Tier::RitualCircle));
        app.update();
        let ghoul = app.world_mut().spawn(ghoul(Vec3::X)).id();
        app.update();
        assert_eq!(ground_distance(&app, ghoul), 1.0, "not pushed out");
    }

    #[test]
    fn attackers_bounce_off_the_ritual_circle() {
        let mut app = base_app();
        app.insert_resource(StartingTier(Tier::RitualCircle));
        app.update();
        let full = health(&mut app);
        let edge = Tier::RitualCircle.definition().radius + 0.3;
        let monster = app
            .world_mut()
            .spawn(monster(MonsterKind::GreenSlime, Vec3::X * edge))
            .id();
        for _ in 0..10 {
            app.update();
        }

        assert_eq!(health(&mut app), full - MONSTER_CASTLE_DAMAGE);
        assert!(ground_distance(&app, monster) > edge + 1.0);
    }

    #[test]
    fn a_new_run_starts_at_the_first_tier_again() {
        let mut app = base_app();
        app.insert_resource(StartingTier::default());
        app.update();
        app.insert_resource(CurrentTier(Tier::Castle));
        app.update();

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        let first = Tier::RitualCircle.definition();
        let castle = castle(&mut app);
        assert_eq!(
            app.world().get::<Collider>(castle).unwrap().radius,
            first.radius
        );
        assert_eq!(health(&mut app), first.health);
    }

    #[test]
    fn the_slime_king_barely_bounces_off() {
        let mut app = app();
        let start = CASTLE_RADIUS + MonsterKind::SlimeKing.definition().radius - 0.1;
        let king = app
            .world_mut()
            .spawn(monster(MonsterKind::SlimeKing, Vec3::X * start))
            .id();
        let slime = spawn_monster_at_wall(&mut app);
        let slime_start = ground_distance(&app, slime);

        for _ in 0..15 {
            app.update();
        }

        let bounced = ground_distance(&app, king) - start;
        assert!(bounced > 0.0);
        assert!(bounced < (ground_distance(&app, slime) - slime_start) / 2.0);
    }

    #[test]
    fn moving_up_throws_attackers_outward_and_stuns_them() {
        let mut app = app();
        let monsters: Vec<Entity> = [
            (MonsterKind::GreenSlime, Vec3::X * 6.0),
            (MonsterKind::BlueSlime, Vec3::new(-8.0, 0.0, 12.0)),
            (MonsterKind::SlimeKing, Vec3::Z * -10.0),
        ]
        .map(|(kind, position)| app.world_mut().spawn(monster(kind, position)).id())
        .to_vec();
        let distances = |app: &App| -> Vec<f32> {
            let distance = |monster: &Entity| ground_distance(app, *monster);
            monsters.iter().map(distance).collect()
        };
        let before = distances(&app);
        let health = |app: &App| *app.world().get::<Health>(monsters[0]).unwrap();
        let healthy = health(&app);

        app.world_mut().write_message(MovedUp(Tier::Castle));
        app.update();
        for monster in &monsters {
            assert!(app.world().get::<Recovering>(*monster).is_some());
        }
        for _ in 0..50 {
            app.update();
        }

        for (after, before) in distances(&app).iter().zip(before) {
            assert!(*after > before + 1.0, "{before} -> {after}");
        }
        assert_eq!(health(&app), healthy, "it doesn't hurt");
    }
}
