//! Stray dogs can't resist bones (see `docs/gdd/combat.md`). A dog that comes close to a bone
//! lying on the ground runs to it, grabs it and runs off with it. Once it's out of view, it's
//! gone for good, without leaving a soul. Some dogs are too determined to fall for it.
//!
//! A dog that's hit on its way out drops the bone, and has had enough of bones after that.

use std::collections::HashSet;

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameSystems,
    combat::Health,
    configure_game_systems,
    monster_kinds::{MonsterKind, STRAY_DOG},
    monsters::walk_to_castle,
    movement::Velocity,
    random::GameRng,
    scene::{MainCamera, visible_ground_half_size},
    skeleton_archers::{CarriedBone, LandedBone, LandedBones, drop_bone, pick_up_bone},
    tiers::CurrentTier,
    waves::{SPAWN_DISTANCE, SPAWN_MARGIN},
};

/// This share of all dogs never cares about bones.
pub const DETERMINED_SHARE: f64 = 1.0 / 3.0;
/// How far away dogs smell a bone, in world units.
pub const SMELL_RANGE: f32 = 5.0;
/// How close a dog has to get to grab a bone.
const GRAB_DISTANCE: f32 = 0.4;
/// Where a dog's mouth is: how far in front of its middle, and how high.
const MOUTH_REACH: f32 = 0.6;
const MOUTH_HEIGHT: f32 = 0.45;

/// What a stray dog has on its mind.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DogMood {
    /// Attacks the castle, unless it smells a bone.
    Curious,
    /// Attacks the castle, whatever it smells.
    Determined,
    /// Runs to this bone.
    Chasing(Entity),
    /// Runs off with this bone.
    Leaving(Entity),
}

pub struct DogsPlugin;

impl Plugin for DogsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.init_resource::<LandedBones>()
            .add_observer(give_mood)
            .add_systems(
                Update,
                (
                    (smell_bones, steer_dogs)
                        .chain()
                        .after(walk_to_castle)
                        .in_set(GameSystems::Steer),
                    (grab_bones, leave_for_good, carry_bones)
                        .chain()
                        .after(GameSystems::Move)
                        .before(GameSystems::DetectCollisions),
                    (startle_hit_dogs, drop_lost_bones)
                        .chain()
                        .after(GameSystems::ResolveCollisions)
                        .before(GameSystems::Feedback),
                ),
            );
    }
}

fn give_mood(
    add: On<Add<MonsterKind>>,
    mut commands: Commands,
    kinds: Query<&MonsterKind>,
    mut rng: ResMut<GameRng>,
) {
    if kinds.get(add.entity) != Ok(&MonsterKind::StrayDog) {
        return;
    }
    let mood = if rng.random_bool(DETERMINED_SHARE) {
        DogMood::Determined
    } else {
        DogMood::Curious
    };
    commands.entity(add.entity).insert(mood);
}

/// Curious dogs pick the nearest bone they smell. Each bone only tempts one dog.
fn smell_bones(
    mut dogs: Query<(&Transform, &mut DogMood)>,
    bones: Query<(Entity, &Transform), With<LandedBone>>,
    tier: Res<CurrentTier>,
) {
    if dogs.is_empty() {
        return;
    }
    let mut claimed = HashSet::new();
    for (_, mut mood) in &mut dogs {
        if let DogMood::Chasing(bone) = *mood {
            if bones.contains(bone) {
                claimed.insert(bone);
            } else {
                *mood = DogMood::Curious;
            }
        }
    }
    // Bones behind the walls are out of reach.
    let walls = tier.definition().radius + STRAY_DOG.radius + GRAB_DISTANCE;
    for (dog, mut mood) in &mut dogs {
        if *mood != DogMood::Curious {
            continue;
        }
        let nearest = bones
            .iter()
            .map(|(bone, transform)| {
                let distance = transform.translation.distance_squared(dog.translation);
                (bone, transform, distance)
            })
            .filter(|(bone, transform, distance)| {
                *distance < SMELL_RANGE * SMELL_RANGE
                    && transform.translation.length_squared() > walls * walls
                    && !claimed.contains(bone)
            })
            .min_by(|(.., a), (.., b)| a.total_cmp(b));
        if let Some((bone, ..)) = nearest {
            claimed.insert(bone);
            *mood = DogMood::Chasing(bone);
        }
    }
}

/// Points dogs with a bone on their mind where they want to go. All others attack the castle
/// like any other monster.
fn steer_dogs(
    mut dogs: Query<(&Transform, &DogMood, &mut Velocity)>,
    bones: Query<&Transform, With<LandedBone>>,
) {
    for (transform, mood, mut velocity) in &mut dogs {
        let position = transform.translation.with_y(0.0);
        let direction = match mood {
            DogMood::Curious | DogMood::Determined => continue,
            DogMood::Chasing(bone) => bones
                .get(*bone)
                .map_or(Vec3::ZERO, |bone| bone.translation - position),
            DogMood::Leaving(_) => position,
        };
        velocity.0 = direction.with_y(0.0).normalize_or_zero() * STRAY_DOG.speed;
    }
}

fn grab_bones(
    mut commands: Commands,
    mut dogs: Query<(&Transform, &mut DogMood)>,
    bones: Query<&Transform, With<LandedBone>>,
    mut landed: ResMut<LandedBones>,
) {
    for (dog, mut mood) in &mut dogs {
        let DogMood::Chasing(bone) = *mood else {
            continue;
        };
        let in_reach = bones.get(bone).is_ok_and(|bone| {
            (bone.translation - dog.translation).with_y(0.0).length() < GRAB_DISTANCE
        });
        if in_reach {
            pick_up_bone(&mut commands, &mut landed, bone);
            *mood = DogMood::Leaving(bone);
        }
    }
}

/// Dogs that made it out of view with their bone are gone. Nobody killed them, so they keep
/// their souls.
fn leave_for_good(
    mut commands: Commands,
    dogs: Query<(Entity, &Transform, &DogMood)>,
    cameras: Query<&Projection, With<MainCamera>>,
) {
    let view = cameras.single().ok().and_then(visible_ground_half_size);
    for (dog, transform, mood) in &dogs {
        let DogMood::Leaving(bone) = *mood else {
            continue;
        };
        let position = transform.translation.with_y(0.0);
        let gone = match view {
            Some(half_size) => {
                position.x.abs() > half_size.x + SPAWN_MARGIN
                    || position.z.abs() > half_size.y + SPAWN_MARGIN
            }
            None => position.length() > SPAWN_DISTANCE,
        };
        if gone {
            commands.entity(dog).despawn();
            commands.entity(bone).try_despawn();
        }
    }
}

/// Keeps bones in the mouths of the dogs that carry them.
fn carry_bones(
    dogs: Query<(&Transform, &DogMood, &Velocity), Without<CarriedBone>>,
    mut bones: Query<&mut Transform, With<CarriedBone>>,
) {
    for (dog, mood, velocity) in &dogs {
        if let DogMood::Leaving(bone) = *mood
            && let Ok(mut bone) = bones.get_mut(bone)
        {
            let front = Vec3::X * MOUTH_REACH.copysign(velocity.x);
            // A little closer to the camera than the dog, so it isn't hidden.
            bone.translation = dog.translation + front + Vec3::new(0.0, MOUTH_HEIGHT, 0.1);
        }
    }
}

/// A dog that's hit on its way out forgets about bones.
fn startle_hit_dogs(mut dogs: Query<&mut DogMood, Changed<Health>>) {
    for mut mood in &mut dogs {
        if matches!(*mood, DogMood::Leaving(_)) {
            *mood = DogMood::Determined;
        }
    }
}

/// Bones fall to the ground when nobody carries them anymore, because their dog is dead or
/// was startled.
fn drop_lost_bones(
    mut commands: Commands,
    dogs: Query<&DogMood>,
    bones: Query<(Entity, &Transform), With<CarriedBone>>,
    mut landed: ResMut<LandedBones>,
) {
    if bones.is_empty() {
        return;
    }
    let carried: HashSet<Entity> = dogs
        .iter()
        .filter_map(|mood| match mood {
            DogMood::Leaving(bone) => Some(*bone),
            _ => None,
        })
        .collect();
    for (bone, transform) in &bones {
        if !carried.contains(&bone) {
            drop_bone(&mut commands, &mut landed, bone, transform.translation);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        collision::CollisionPlugin,
        combat::{CombatPlugin, MonsterKilled},
        ghouls::ghoul,
        monsters::{Monster, MonstersPlugin, monster},
        movement::MovementPlugin,
        skeleton_archers::{SkeletonArchersPlugin, bone},
    };
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(5))
            .add_plugins((
                MinimalPlugins,
                MovementPlugin,
                CollisionPlugin,
                CombatPlugin,
                MonstersPlugin,
                SkeletonArchersPlugin,
                DogsPlugin,
            ))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )));
        app.update();
        app
    }

    fn spawn_dog(app: &mut App, position: Vec3, mood: DogMood) -> Entity {
        let dog = app
            .world_mut()
            .spawn(monster(MonsterKind::StrayDog, position))
            .id();
        app.world_mut().entity_mut(dog).insert(mood);
        dog
    }

    /// Drops a bone at `position` and lets it settle.
    fn lay_bone(app: &mut App, position: Vec3) -> Entity {
        let bone = app.world_mut().spawn(bone(position, Vec3::ZERO, 1.0)).id();
        run(app, 5);
        assert!(app.world().get::<LandedBone>(bone).is_some());
        bone
    }

    fn run(app: &mut App, frames: u32) {
        for _ in 0..frames {
            app.update();
        }
    }

    fn mood(app: &App, dog: Entity) -> DogMood {
        *app.world().get::<DogMood>(dog).unwrap()
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), F>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn a_dog_grabs_a_bone_and_leaves_for_good() {
        let mut app = app();
        let bone = lay_bone(&mut app, Vec3::new(12.0, 0.0, 3.0));
        let dog = spawn_dog(&mut app, Vec3::X * 15.0, DogMood::Curious);

        run(&mut app, 2);
        assert_eq!(mood(&app, dog), DogMood::Chasing(bone));
        run(&mut app, 75);
        assert_eq!(mood(&app, dog), DogMood::Leaving(bone));
        let at = |entity| app.world().get::<Transform>(entity).unwrap().translation;
        assert!(at(bone).distance(at(dog)) < 1.0, "it's in its mouth");
        assert!(at(bone).y > 0.0);

        run(&mut app, 1000);
        assert_eq!(count::<With<Monster>>(&mut app), 0);
        assert!(app.world().get_entity(bone).is_err());
        let killed = app.world().resource::<Messages<MonsterKilled>>();
        assert!(killed.is_empty(), "it keeps its soul");
    }

    #[test]
    fn dogs_ignore_bones_that_are_far_away_flying_or_uninteresting() {
        let mut app = app();
        lay_bone(&mut app, Vec3::Z * 15.0);
        app.world_mut()
            .spawn(bone(Vec3::new(15.0, 0.5, 1.0), Vec3::Y * 30.0, 1.0));
        let curious = spawn_dog(&mut app, Vec3::X * 15.0, DogMood::Curious);
        let determined = spawn_dog(&mut app, Vec3::Z * 16.0, DogMood::Determined);
        run(&mut app, 10);
        assert_eq!(mood(&app, curious), DogMood::Curious);
        assert_eq!(mood(&app, determined), DogMood::Determined);
        let velocity = app.world().get::<Velocity>(determined).unwrap().0;
        assert!(velocity.abs_diff_eq(Vec3::NEG_Z * STRAY_DOG.speed, 1e-3));
    }

    #[test]
    fn dogs_never_go_for_the_same_bone_or_one_behind_the_walls() {
        let mut app = app();
        lay_bone(&mut app, Vec3::X * 2.0);
        let bone = lay_bone(&mut app, Vec3::X * 7.0);
        let dogs =
            [0.0, 1.0, -1.0].map(|z| spawn_dog(&mut app, Vec3::new(9.0, 0.0, z), DogMood::Curious));
        run(&mut app, 2);
        let chasing = dogs
            .iter()
            .filter(|dog| mood(&app, **dog) == DogMood::Chasing(bone))
            .count();
        assert_eq!(chasing, 1);
        let curious = dogs
            .iter()
            .filter(|dog| mood(&app, **dog) == DogMood::Curious)
            .count();
        assert_eq!(curious, 2);
    }

    #[test]
    fn a_dog_thats_hit_or_killed_drops_its_bone() {
        for health in [2.0, 1.0] {
            let mut app = app();
            let bone = lay_bone(&mut app, Vec3::X * 12.0);
            let dog = spawn_dog(&mut app, Vec3::X * 13.0, DogMood::Curious);
            app.world_mut().get_mut::<Health>(dog).unwrap().0 = health;
            run(&mut app, 12);
            assert_eq!(mood(&app, dog), DogMood::Leaving(bone));

            let ahead = app.world().get::<Transform>(dog).unwrap().translation;
            app.world_mut().spawn(ghoul(ahead + Vec3::X * 1.0));
            run(&mut app, 20);
            if health > 1.0 {
                assert_eq!(mood(&app, dog), DogMood::Determined);
            } else {
                assert!(app.world().get_entity(dog).is_err());
            }
            assert!(app.world().get::<LandedBone>(bone).is_some());
            let height = app.world().get::<Transform>(bone).unwrap().translation.y;
            assert_eq!(height, 0.0);
        }
    }

    #[test]
    fn about_two_out_of_three_dogs_are_curious() {
        let mut app = app();
        for _ in 0..600 {
            app.world_mut()
                .spawn(monster(MonsterKind::StrayDog, Vec3::X * 40.0));
        }
        app.update();
        let curious = app
            .world_mut()
            .query::<&DogMood>()
            .iter(app.world())
            .filter(|mood| **mood == DogMood::Curious)
            .count();
        assert!((350..450).contains(&curious), "{curious}");
    }
}
