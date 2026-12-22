//! Castle Defenders: defend a castle in the middle of a plain against swarms of monsters.
//!
//! See `docs/gdd/` for the game design and `docs/adr/` for technical decisions.

use bevy::{prelude::*, state::app::StatesPlugin};

pub mod announcements;
pub mod billboard;
pub mod castle;
pub mod castle_models;
pub mod collision;
pub mod combat;
pub mod death_knights;
pub mod dogs;
pub mod game_over;
pub mod ghosts;
pub mod ghouls;
pub mod health_bars;
pub mod identities;
pub mod introductions;
pub mod monster_kinds;
pub mod monsters;
pub mod movement;
pub mod player;
pub mod random;
pub mod scene;
pub mod shop;
pub mod skeleton_archers;
pub mod souls;
pub mod sounds;
pub mod tiers;
pub mod unit_info;
pub mod unit_sizes;
pub mod upgrades;
pub mod wave_bar;
pub mod wave_groups;
pub mod waves;

/// Adds all of the game's systems. `main` combines it with Bevy's `DefaultPlugins`.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Core systems and the world.
        app.add_plugins((
            random::RandomPlugin,
            scene::ScenePlugin,
            movement::MovementPlugin,
            billboard::BillboardPlugin,
            health_bars::HealthBarsPlugin,
            collision::CollisionPlugin,
            combat::CombatPlugin,
            castle::CastlePlugin,
            unit_sizes::UnitSizesPlugin,
        ));
        // Units, the economy and the flow of a run.
        app.add_plugins((
            (
                monsters::MonstersPlugin,
                dogs::DogsPlugin,
                waves::WavesPlugin,
            ),
            wave_bar::WaveBarPlugin,
            announcements::AnnouncementsPlugin,
            introductions::IntroductionsPlugin,
            player::PlayerPlugin,
            ghouls::GhoulsPlugin,
            death_knights::DeathKnightsPlugin,
            skeleton_archers::SkeletonArchersPlugin,
            ghosts::GhostsPlugin,
            souls::SoulsPlugin,
            shop::ShopPlugin,
            sounds::SoundsPlugin,
            unit_info::UnitInfoPlugin,
            game_over::GameOverPlugin,
        ));
    }
}

/// The order of the game's systems within each frame, in [`Update`].
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameSystems {
    /// New units appear.
    Spawn,
    /// Units decide where to go by setting their velocity.
    Steer,
    /// Units move: walking, knockback, and timers that free them up again.
    Move,
    /// Overlapping colliders are found and reported as messages.
    DetectCollisions,
    /// Collisions are turned into damage, knockback and recovery.
    ResolveCollisions,
    /// Visual feedback for what happened this frame, such as hit flashes.
    Feedback,
}

/// Whether a run is going on or the castle has fallen.
#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Playing,
    /// The castle has fallen. The game is frozen and shows the game over screen.
    GameOver,
}

/// Marks a unit: the player character, a defender or a monster. Souls and bones aren't
/// units. Units get a random size and a name when they appear.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Unit;

/// Marks entities that belong to a single run, such as monsters. They're removed when a new
/// run starts.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct RunScoped;

/// Sets up [`GameState`] and the castle's tier, and orders the [`GameSystems`] sets, which only
/// run while [`GameState::Playing`], and not while the castle is [moving up](tiers::MovingUp). Every plugin that uses them calls this, so plugins also work on
/// their own, such as in tests.
pub(crate) fn configure_game_systems(app: &mut App) {
    if !app.is_plugin_added::<StatesPlugin>() {
        app.add_plugins(StatesPlugin);
    }
    if !app.world().contains_resource::<State<GameState>>() {
        app.init_state::<GameState>();
    }
    if !app.is_plugin_added::<tiers::TiersPlugin>() {
        app.add_plugins(tiers::TiersPlugin);
    }
    app.configure_sets(
        Update,
        (
            GameSystems::Spawn,
            GameSystems::Steer,
            GameSystems::Move,
            GameSystems::DetectCollisions,
            GameSystems::ResolveCollisions,
            GameSystems::Feedback,
        )
            .chain()
            .run_if(in_state(GameState::Playing))
            .run_if(not(tiers::holding_breath)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{monsters::Monster, random::GameRng};
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// Runs the whole game without a window for a while, to catch problems that only show
    /// up when all plugins work together, such as missing resources or conflicting systems.
    #[test]
    fn the_whole_game_runs_headless() {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(1))
            .add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_plugins(GamePlugin);

        // 60 seconds of game time: the first wave arrives and reaches the castle.
        for _ in 0..1200 {
            app.update();
        }

        let monsters = app
            .world_mut()
            .query_filtered::<(), With<Monster>>()
            .iter(app.world())
            .count();
        assert!(monsters > 0);
    }

    /// Lets 20 dogs loose on a fortified circle, and returns its health after `seconds`.
    fn dog_attack(ghouls: u32, archers: u32, seconds: u32) -> f32 {
        use crate::{
            castle::CastleHealth, monster_kinds::MonsterKind, monsters::monster, tiers::Tier,
        };
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(8))
            .insert_resource(tiers::StartingTier(Tier::FortifiedCircle))
            .add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .add_plugins(GamePlugin);
        app.update();
        for i in 0..ghouls {
            let direction = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X;
            app.world_mut().spawn(ghouls::ghoul(direction * 6.0));
        }
        for i in 0..archers {
            let archer = skeleton_archers::skeleton_archer(i as f32 * 2.0, 1.0);
            app.world_mut().spawn(archer);
        }
        for i in 0..20 {
            let direction = Quat::from_rotation_y(i as f32 * 0.7) * Vec3::X;
            let position = direction * (30.0 + i as f32);
            app.world_mut()
                .spawn(monster(MonsterKind::StrayDog, position));
        }
        for _ in 0..seconds * 50 {
            app.update();
        }
        let mut castles = app.world_mut().query::<&CastleHealth>();
        castles.single(app.world()).unwrap().current
    }

    #[test]
    fn a_pack_of_dogs_hurts_but_a_small_army_stops_it() {
        let full = tiers::FORTIFIED_CIRCLE.health;
        let undefended = dog_attack(0, 0, 10);
        assert!(undefended < full / 2.0, "{undefended}");
        let defended = dog_attack(8, 3, 20);
        assert!(defended > full / 2.0, "{defended}");
    }

    /// Fifteen ghouls and three levels of upgrades cost about 800 souls. That's less than what
    /// a run brings in until the mayor shows up.
    #[test]
    fn a_sensible_army_defeats_the_mayor() {
        use crate::{
            monster_kinds::MonsterKind,
            shop::Purchases,
            tiers::{DefeatedBosses, StartingTier, Tier},
            upgrades::Upgrade,
            waves::Waves,
        };
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(8))
            .insert_resource(StartingTier(Tier::FortifiedCircle))
            .add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                30,
            )))
            .add_plugins(GamePlugin);
        app.update();

        // The fence was built in wave 9, so the mayor comes with wave 17.
        app.insert_resource(Waves::at(16, &[0, 9]));
        let mut purchases = Purchases::default();
        for upgrade in [
            Upgrade::GhoulDamage,
            Upgrade::GhoulSpeed,
            Upgrade::SkeletonArcherDamage,
            Upgrade::SkeletonArcherFireRate,
            Upgrade::CastleHealth,
        ] {
            purchases.set_bought(upgrade, 3);
        }
        app.insert_resource(purchases);
        for i in 0..15 {
            let direction = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X;
            app.world_mut().spawn(ghouls::ghoul(direction * 6.0));
        }
        for i in 0..3 {
            let archer = skeleton_archers::skeleton_archer(i as f32 * 2.0, 1.0);
            app.world_mut().spawn(archer);
        }

        // Up to four waves after the mayor arrived.
        while app.world().resource::<Waves>().number <= 21 {
            app.update();
            let state = app.world().resource::<State<GameState>>();
            assert_eq!(*state.get(), GameState::Playing, "the castle fell");
            let defeated = app.world().resource::<DefeatedBosses>();
            if defeated.contains(MonsterKind::AngryMayor) {
                return;
            }
        }
        panic!("the mayor is still standing");
    }

    #[test]
    fn three_ghouls_cant_keep_a_boss_away_from_the_castle() {
        use crate::{
            castle::CastleHealth,
            monster_kinds::MonsterKind,
            monsters::monster,
            tiers::{StartingTier, Tier},
        };
        for (tier, boss) in [
            (Tier::RitualCircle, MonsterKind::SlimeKing),
            (Tier::FortifiedCircle, MonsterKind::AngryMayor),
        ] {
            let mut app = App::new();
            app.insert_resource(GameRng::seeded(8))
                .insert_resource(StartingTier(tier))
                .add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .init_resource::<ButtonInput<KeyCode>>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    20,
                )))
                .add_plugins(GamePlugin);
            app.update();
            app.world_mut()
                .spawn(monster(boss, Vec3::new(14.0, 0.0, 1.0)));
            for i in 0..3 {
                let direction = Quat::from_rotation_y(i as f32 * 2.4) * Vec3::X;
                app.world_mut().spawn(ghouls::ghoul(direction * 6.0));
            }
            // Nobody else arrives within this minute.
            for _ in 0..3000 {
                app.update();
            }
            let mut castles = app.world_mut().query::<&CastleHealth>();
            let health = castles.single(app.world()).unwrap().current;
            let full = tier.definition().health;
            assert!(health < full / 2.0, "{boss:?} only got it to {health}");
        }
    }
}
