//! What happens when a player unit and a monster collide (see `docs/gdd/combat.md`):
//! the monster takes damage, both are knocked away from each other, the monster flashes,
//! and the player unit needs a moment to recover.

use std::{collections::HashSet, time::Duration};

use bevy::prelude::*;

use crate::{
    GameSystems,
    billboard::HitFlash,
    collision::Collision,
    configure_game_systems,
    monster_kinds::MonsterKind,
    movement::{Knockback, Velocity},
    unit_info::Identity,
};

/// Hit points of a monster. It dies when they reach zero. Player units have no health.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Health(pub f32);

/// The most hit points a monster can have, the ones it starts with. Monsters with this get
/// a health bar once they've lost some.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct MaxHealth(pub f32);

/// Damage a player unit deals per hit.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Damage(pub f32);

/// How far this unit pushes whatever it collides with, in world units.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Knockback)]
pub struct KnockbackPower(pub f32);

/// How long a player unit recovers after dealing damage.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct RecoveryTime(pub Duration);

/// A player unit that has just dealt damage. Until the timer runs out it doesn't move,
/// attack or collide, so monsters can walk straight through it.
#[derive(Component, Debug, Clone)]
pub struct Recovering(pub Timer);

impl Recovering {
    pub fn for_duration(duration: Duration) -> Self {
        Self(Timer::new(duration, TimerMode::Once))
    }
}

/// A player-side attack that's used up when it hits, such as a bone. It hits one monster,
/// pushes it in the direction it flies, and disappears. It needs a [`Damage`] and a
/// [`KnockbackPower`] like any attacker.
#[derive(Component, Debug, Default)]
pub struct Projectile;

/// Who threw a projectile, and gets the credit for its kills.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThrownBy(pub Entity);

/// How many monsters a defender has killed this run.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Kills(pub u32);

/// Something was hit, such as a monster by a ghoul or a bone, or the castle by a
/// monster.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct HitLanded {
    pub position: Vec3,
}

/// A monster died. Its position is where it dropped its loot.
#[derive(Message, Debug, Clone, PartialEq)]
pub struct MonsterKilled {
    pub position: Vec3,
    /// The direction the killing blow would have knocked the monster, along the ground.
    pub direction: Vec3,
    /// How many souls it drops.
    pub souls: u32,
    /// What kind of monster it was.
    pub kind: Option<MonsterKind>,
    /// Who it was, if it had a name.
    pub victim: Option<Identity>,
    /// Who gets the credit. For a projectile, that's whoever threw it.
    pub killer: Entity,
}

/// How many souls a monster of `kind` drops. Monsters without a kind drop one.
pub fn souls_dropped(kind: Option<&MonsterKind>) -> u32 {
    kind.map_or(1, |kind| kind.definition().souls)
}

/// How much of any knockback a monster of `kind` feels.
pub fn knockback_taken(kind: Option<&MonsterKind>) -> f32 {
    kind.map_or(1.0, |kind| kind.definition().knockback_taken)
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<MonsterKilled>()
            .add_message::<HitLanded>()
            .add_systems(Update, tick_recovery.in_set(GameSystems::Move))
            .add_systems(
                Update,
                (
                    resolve_collisions.in_set(GameSystems::ResolveCollisions),
                    count_kills.after(GameSystems::ResolveCollisions),
                ),
            );
    }
}

fn resolve_collisions(
    mut commands: Commands,
    mut collisions: MessageReader<Collision>,
    mut attackers: Query<
        (
            &Transform,
            &KnockbackPower,
            &Damage,
            Option<&RecoveryTime>,
            Option<&mut Knockback>,
            Option<&Velocity>,
            Has<Projectile>,
            Option<&ThrownBy>,
        ),
        Without<Health>,
    >,
    mut monsters: Query<(
        &Transform,
        &KnockbackPower,
        &mut Health,
        &mut Knockback,
        Option<&MonsterKind>,
        Option<&Identity>,
    )>,
    mut killed: MessageWriter<MonsterKilled>,
    mut hits: MessageWriter<HitLanded>,
) {
    // A unit that deals damage goes into recovery, and a projectile is used up, so each
    // attacker hits only one monster per frame, even if it touches several.
    let mut attacked = HashSet::new();
    for collision in collisions.read() {
        if attacked.contains(&collision.player) {
            continue;
        }
        let Ok((transform, power, damage, recovery, knockback, velocity, is_projectile, thrown_by)) =
            attackers.get_mut(collision.player)
        else {
            continue;
        };
        let Ok((
            monster_transform,
            monster_power,
            mut health,
            mut monster_knockback,
            kind,
            identity,
        )) = monsters.get_mut(collision.monster)
        else {
            continue;
        };
        if health.0 <= 0.0 {
            // Already killed by another attacker this frame.
            continue;
        }

        // Units push each other apart along the ground. If they stand exactly on top of each
        // other, any direction will do. Projectiles push in the direction they fly.
        let apart = (monster_transform.translation - transform.translation)
            .with_y(0.0)
            .normalize_or(Vec3::X);
        let direction = match (is_projectile, velocity) {
            (true, Some(velocity)) => velocity.0.with_y(0.0).normalize_or(apart),
            _ => apart,
        };
        monster_knockback.push(direction, power.0 * knockback_taken(kind));
        if let Some(mut knockback) = knockback
            && !is_projectile
        {
            knockback.push(-direction, monster_power.0);
        }

        attacked.insert(collision.player);
        health.0 -= damage.0;
        hits.write(HitLanded {
            position: monster_transform.translation,
        });
        if is_projectile {
            commands.entity(collision.player).despawn();
        } else if let Some(recovery) = recovery {
            commands
                .entity(collision.player)
                .insert(Recovering::for_duration(recovery.0));
        }
        if health.0 <= 0.0 {
            commands.entity(collision.monster).despawn();
            killed.write(MonsterKilled {
                position: monster_transform.translation,
                direction,
                souls: souls_dropped(kind),
                kind: kind.copied(),
                victim: identity.cloned(),
                killer: thrown_by.map_or(collision.player, |thrown_by| thrown_by.0),
            });
        } else {
            commands
                .entity(collision.monster)
                .insert(HitFlash::default());
        }
    }
}

/// Adds each kill to its killer's count.
fn count_kills(mut killed: MessageReader<MonsterKilled>, mut killers: Query<&mut Kills>) {
    for kill in killed.read() {
        if let Ok(mut kills) = killers.get_mut(kill.killer) {
            kills.0 += 1;
        }
    }
}

fn tick_recovery(
    mut commands: Commands,
    time: Res<Time>,
    mut units: Query<(Entity, &mut Recovering)>,
) {
    for (unit, mut recovering) in &mut units {
        if recovering.0.tick(time.delta()).is_finished() {
            commands.entity(unit).remove::<Recovering>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        collision::{Collider, CollisionPlugin, Side},
        movement::MovementPlugin,
    };
    use bevy::time::TimeUpdateStrategy;

    const COLLIDER: Collider = Collider {
        radius: 0.5,
        height: 1.5,
    };
    const RECOVERY: Duration = Duration::from_millis(500);

    #[derive(Resource, Default)]
    struct Killed(Vec<MonsterKilled>);

    fn record_kills(mut reader: MessageReader<MonsterKilled>, mut killed: ResMut<Killed>) {
        killed.0.extend(reader.read().cloned());
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            MovementPlugin,
            CollisionPlugin,
            CombatPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .init_resource::<Killed>()
        .add_systems(Update, record_kills.after(GameSystems::ResolveCollisions));
        app
    }

    fn spawn_ghoul(app: &mut App, x: f32) -> Entity {
        app.world_mut()
            .spawn((
                Transform::from_xyz(x, 0.0, 0.0),
                COLLIDER,
                Side::Player,
                Damage(1.0),
                KnockbackPower(3.0),
                RecoveryTime(RECOVERY),
            ))
            .id()
    }

    fn spawn_monster(app: &mut App, x: f32, health: f32) -> Entity {
        app.world_mut()
            .spawn((
                Transform::from_xyz(x, 0.0, 0.0),
                COLLIDER,
                Side::Monster,
                Health(health),
                KnockbackPower(1.0),
            ))
            .id()
    }

    fn x(app: &App, entity: Entity) -> f32 {
        app.world().get::<Transform>(entity).unwrap().translation.x
    }

    #[test]
    fn a_collision_damages_the_monster_once_and_pushes_both_apart() {
        let mut app = app();
        let ghoul = spawn_ghoul(&mut app, 0.0);
        let monster = spawn_monster(&mut app, 0.5, 5.0);

        for _ in 0..10 {
            app.update();
        }

        assert_eq!(app.world().get::<Health>(monster), Some(&Health(4.0)));
        assert!(x(&app, ghoul) < 0.0, "ghoul is pushed back");
        assert!(x(&app, monster) > 0.5, "monster is pushed back");
        // The ghoul's push is stronger, so the monster travels further.
        assert!(x(&app, monster) - 0.5 > -x(&app, ghoul));
    }

    #[test]
    fn hits_make_the_monster_flash_and_the_ghoul_recover() {
        let mut app = app();
        let ghoul = spawn_ghoul(&mut app, 0.0);
        let monster = spawn_monster(&mut app, 0.5, 5.0);

        app.update();

        assert!(app.world().get::<HitFlash>(monster).is_some());
        assert!(app.world().get::<Recovering>(ghoul).is_some());
    }

    #[test]
    fn recovery_ends_after_the_recovery_time() {
        let mut app = app();
        let ghoul = spawn_ghoul(&mut app, 0.0);
        spawn_monster(&mut app, 0.5, 5.0);

        app.update();
        assert!(app.world().get::<Recovering>(ghoul).is_some());

        let frames = RECOVERY.as_millis() / 20 + 2;
        for _ in 0..frames {
            app.update();
        }
        assert!(app.world().get::<Recovering>(ghoul).is_none());
    }

    #[test]
    fn every_hit_is_reported_for_sound() {
        let mut app = app();
        spawn_ghoul(&mut app, 0.0);
        let monster = spawn_monster(&mut app, 0.5, 5.0);

        app.update();

        let hits: Vec<_> = app
            .world()
            .resource::<Messages<HitLanded>>()
            .iter_current_update_messages()
            .copied()
            .collect();
        let position = app.world().get::<Transform>(monster).unwrap().translation;
        assert_eq!(hits.len(), 1);
        assert!(hits[0].position.distance(position) < 0.5);
    }

    #[test]
    fn a_killed_monster_reports_the_souls_of_its_kind() {
        let mut app = app();
        spawn_ghoul(&mut app, 0.0);
        let monster = spawn_monster(&mut app, 0.5, 1.0);
        app.world_mut()
            .entity_mut(monster)
            .insert(MonsterKind::BlueSlime);

        app.update();

        let killed = &app.world().resource::<Killed>().0;
        assert_eq!(killed.len(), 1);
        assert_eq!(killed[0].souls, 3);
    }

    #[test]
    fn monsters_die_at_zero_health() {
        let mut app = app();
        let ghoul = spawn_ghoul(&mut app, 0.0);
        let monster = spawn_monster(&mut app, 0.5, 1.0);

        app.update();

        assert!(app.world().get_entity(monster).is_err());
        assert_eq!(
            app.world().resource::<Killed>().0,
            vec![MonsterKilled {
                position: Vec3::new(0.5, 0.0, 0.0),
                direction: Vec3::X,
                kind: None,
                victim: None,
                souls: 1,
                killer: ghoul,
            }]
        );
    }

    #[test]
    fn a_ghoul_touching_two_monsters_hits_only_one() {
        let mut app = app();
        spawn_ghoul(&mut app, 0.0);
        let first = spawn_monster(&mut app, 0.5, 5.0);
        let second = spawn_monster(&mut app, -0.5, 5.0);

        app.update();

        let damaged = [first, second]
            .into_iter()
            .filter(|&monster| app.world().get::<Health>(monster) != Some(&Health(5.0)))
            .count();
        assert_eq!(damaged, 1);
    }

    #[test]
    fn a_monster_hit_by_two_ghouls_at_once_dies_only_once() {
        let mut app = app();
        let ghouls = [0.0, 1.0].map(|x| {
            let ghoul = spawn_ghoul(&mut app, x);
            app.world_mut().entity_mut(ghoul).insert(Kills::default());
            ghoul
        });
        spawn_monster(&mut app, 0.5, 1.0);

        app.update();

        assert_eq!(app.world().resource::<Killed>().0.len(), 1);
        let kills = ghouls.map(|entity| app.world().get::<Kills>(entity).unwrap().0);
        assert_eq!(
            kills.iter().sum::<u32>(),
            1,
            "one of them scores it: {kills:?}"
        );
    }
}
