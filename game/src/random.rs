//! The game's random number generator.
//!
//! All randomness goes through [`GameRng`], so tests can make it predictable by inserting a
//! seeded one before adding the plugins.

use bevy::prelude::*;
use rand::{SeedableRng, rngs::SmallRng};

/// The random number generator for gameplay. Use it through [`rand::RngExt`].
#[derive(Resource, Deref, DerefMut)]
pub struct GameRng(pub SmallRng);

impl GameRng {
    /// A generator that always produces the same numbers for the same seed.
    pub fn seeded(seed: u64) -> Self {
        Self(SmallRng::seed_from_u64(seed))
    }
}

/// Adds a [`GameRng`] seeded from the clock, unless one was inserted already.
pub struct RandomPlugin;

impl Plugin for RandomPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<GameRng>() {
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |time| time.as_nanos() as u64);
            app.insert_resource(GameRng::seeded(seed));
        }
    }
}
