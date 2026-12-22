//! Sound effects: a hit sound for every hit, and a soul sound for every soul the player
//! picks up and for every haul a collector brings to the castle. Each sound plays at a slightly random pitch, so repeated sounds don't feel mechanical.

use bevy::prelude::*;
use rand::RngExt;

use crate::{
    GameSystems, collectors::HaulUnloaded, combat::HitLanded, configure_game_systems,
    random::GameRng, souls::SoulCollected,
};

/// Sounds play at a random speed between 1 minus and 1 plus this. Playing faster also
/// raises the pitch, so this varies the pitch by about the same amount.
pub const PITCH_VARIATION: f32 = 0.1;

/// The loaded sound effects.
#[derive(Resource, Debug, Clone)]
pub struct Sounds {
    pub hit: Handle<AudioSource>,
    pub soul: Handle<AudioSource>,
}

/// Marks an entity that plays a sound effect. It despawns itself when the sound ends.
#[derive(Component, Debug)]
pub struct SoundEffect;

pub struct SoundsPlugin;

impl Plugin for SoundsPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<HitLanded>()
            .add_message::<SoulCollected>()
            .add_message::<HaulUnloaded>()
            .add_systems(Startup, load_sounds)
            .add_systems(Update, play_sounds.after(GameSystems::Feedback));
    }
}

/// Loads the sound files, unless sounds were provided already, such as in tests. Without
/// Bevy's audio plugin, such as in headless tests, the game simply stays silent.
fn load_sounds(
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    audio: Option<Res<Assets<AudioSource>>>,
    sounds: Option<Res<Sounds>>,
) {
    if sounds.is_some() || audio.is_none() {
        return;
    }
    let Some(assets) = assets else {
        return;
    };
    commands.insert_resource(Sounds {
        hit: assets.load("sounds/hit.ogg"),
        soul: assets.load("sounds/coin.ogg"),
    });
}

fn play_sounds(
    mut commands: Commands,
    sounds: Option<Res<Sounds>>,
    mut rng: ResMut<GameRng>,
    mut hits: MessageReader<HitLanded>,
    mut souls: MessageReader<SoulCollected>,
    mut hauls: MessageReader<HaulUnloaded>,
) {
    let Some(sounds) = sounds else {
        return;
    };
    let to_play = hits
        .read()
        .map(|_| &sounds.hit)
        .chain(souls.read().map(|_| &sounds.soul))
        // For now, collectors unloading use the soul sound too, once per trip.
        .chain(hauls.read().map(|_| &sounds.soul));
    for sound in to_play {
        let speed = rng.random_range(1.0 - PITCH_VARIATION..=1.0 + PITCH_VARIATION);
        commands.spawn((
            Name::new("Sound effect"),
            SoundEffect,
            AudioPlayer::new(sound.clone()),
            PlaybackSettings::DESPAWN.with_speed(speed),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::uuid_handle;

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(2))
            .insert_resource(Sounds {
                hit: uuid_handle!("6c1bd3a8-3d4f-4f5e-9d3a-2a1f6a7b8c01"),
                soul: uuid_handle!("6c1bd3a8-3d4f-4f5e-9d3a-2a1f6a7b8c02"),
            })
            .add_plugins((MinimalPlugins, SoundsPlugin));
        app.update();
        app
    }

    fn playing(app: &mut App) -> Vec<(Handle<AudioSource>, f32)> {
        app.world_mut()
            .query_filtered::<(&AudioPlayer, &PlaybackSettings), With<SoundEffect>>()
            .iter(app.world())
            .map(|(player, settings)| (player.0.clone(), settings.speed))
            .collect()
    }

    #[test]
    fn every_hit_plays_the_hit_sound() {
        let mut app = app();
        for _ in 0..3 {
            app.world_mut().write_message(HitLanded {
                position: Vec3::ZERO,
            });
        }
        app.update();

        let hit = app.world().resource::<Sounds>().hit.clone();
        let playing = playing(&mut app);
        assert_eq!(playing.len(), 3);
        assert!(playing.iter().all(|(sound, _)| *sound == hit));
    }

    #[test]
    fn picking_up_a_soul_plays_the_soul_sound() {
        let mut app = app();
        app.world_mut().write_message(SoulCollected);
        app.update();

        let soul = app.world().resource::<Sounds>().soul.clone();
        assert_eq!(
            playing(&mut app)
                .into_iter()
                .map(|(sound, _)| sound)
                .collect::<Vec<_>>(),
            vec![soul]
        );
    }

    #[test]
    fn collectors_unloading_play_the_soul_sound_once() {
        let mut app = app();
        app.world_mut().write_message(HaulUnloaded { souls: 5 });
        app.update();

        let soul = app.world().resource::<Sounds>().soul.clone();
        let playing: Vec<_> = playing(&mut app)
            .into_iter()
            .map(|(sound, _)| sound)
            .collect();
        assert_eq!(playing, vec![soul]);
    }

    #[test]
    fn sounds_play_at_slightly_different_pitches() {
        let mut app = app();
        for _ in 0..20 {
            app.world_mut().write_message(HitLanded {
                position: Vec3::ZERO,
            });
        }
        app.update();

        let speeds: Vec<f32> = playing(&mut app)
            .into_iter()
            .map(|(_, speed)| speed)
            .collect();
        for speed in &speeds {
            assert!((1.0 - PITCH_VARIATION..=1.0 + PITCH_VARIATION).contains(speed));
        }
        let lowest = speeds.iter().copied().fold(f32::MAX, f32::min);
        let highest = speeds.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            highest - lowest > PITCH_VARIATION,
            "pitches vary: {speeds:?}"
        );
    }

    #[test]
    fn without_hits_nothing_plays() {
        let mut app = app();
        app.update();
        assert!(playing(&mut app).is_empty());
    }
}
