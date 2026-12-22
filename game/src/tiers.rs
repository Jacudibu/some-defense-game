//! The castle's tiers (see `docs/gdd/progression.md`). A run starts with a ritual circle, and
//! the player buys the next tier in the shop, up to a proper castle.
//!
//! Everything that depends on the castle's size asks the [`CurrentTier`] for it.

use bevy::prelude::*;

use crate::GameState;

/// Everything that sets one tier apart from another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierDefinition {
    pub name: &'static str,
    /// Where attackers run into it, in world units from its center. It's always round,
    /// because collisions only support cylinders (see ADR 0002).
    pub radius: f32,
    /// Height of whatever stands at that radius.
    pub wall_height: f32,
    /// Whether friendly units have to walk around it, instead of straight across.
    pub blocks_units: bool,
    /// Height of its highest platform. Archers stand there, and souls swirl to it.
    pub top: f32,
    /// Archers walk on a circle with this radius up there.
    pub patrol_radius: f32,
    /// Maximum health, before upgrades.
    pub health: f32,
    /// How many souls it costs to move up to it.
    pub price: u32,
}

pub const RITUAL_CIRCLE: TierDefinition = TierDefinition {
    name: "Ritual circle",
    radius: 3.0,
    wall_height: 0.0,
    blocks_units: false,
    top: 0.0,
    patrol_radius: 2.0,
    health: 20.0,
    price: 0,
};

pub const FORTIFIED_CIRCLE: TierDefinition = TierDefinition {
    name: "Fortified circle",
    radius: 3.4,
    wall_height: 1.0,
    blocks_units: true,
    top: 0.0,
    patrol_radius: 2.4,
    health: 30.0,
    price: 60,
};

pub const TOWER: TierDefinition = TierDefinition {
    name: "Tower",
    radius: 3.7,
    wall_height: 1.0,
    blocks_units: true,
    top: 5.0,
    patrol_radius: 1.1,
    health: 40.0,
    price: 150,
};

pub const CASTLE: TierDefinition = TierDefinition {
    name: "Castle",
    radius: 4.0,
    wall_height: 3.0,
    blocks_units: true,
    top: 3.0,
    patrol_radius: 3.4,
    health: 60.0,
    price: 400,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    #[default]
    RitualCircle,
    FortifiedCircle,
    Tower,
    Castle,
}

impl Tier {
    /// Every tier, from the first to the last.
    pub const ALL: [Tier; 4] = [
        Tier::RitualCircle,
        Tier::FortifiedCircle,
        Tier::Tower,
        Tier::Castle,
    ];

    pub fn definition(self) -> &'static TierDefinition {
        match self {
            Tier::RitualCircle => &RITUAL_CIRCLE,
            Tier::FortifiedCircle => &FORTIFIED_CIRCLE,
            Tier::Tower => &TOWER,
            Tier::Castle => &CASTLE,
        }
    }

    /// The tier after this one, unless it's the last.
    pub fn next(self) -> Option<Tier> {
        Self::ALL.into_iter().find(|tier| *tier > self)
    }
}

/// The tier the castle has right now.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CurrentTier(pub Tier);

impl CurrentTier {
    pub fn definition(self) -> &'static TierDefinition {
        self.0.definition()
    }
}

/// The tier every run starts with. Tests and examples can skip ahead with it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StartingTier(pub Tier);

/// Keeps track of the tier. Every plugin that uses the game's systems brings it along, see
/// `configure_game_systems`.
pub struct TiersPlugin;

impl Plugin for TiersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StartingTier>()
            .init_resource::<CurrentTier>()
            .add_systems(OnEnter(GameState::Playing), reset_tier);
    }
}

/// Every run starts over at the starting tier. Systems that need the tier on
/// [`OnEnter`]`(GameState::Playing)` run after it.
pub fn reset_tier(starting: Res<StartingTier>, mut current: ResMut<CurrentTier>) {
    current.0 = starting.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_each_other_and_get_bigger() {
        assert_eq!(Tier::default(), Tier::RitualCircle);
        assert_eq!(Tier::Castle.next(), None);
        for pair in Tier::ALL.windows(2) {
            assert_eq!(pair[0].next(), Some(pair[1]));
            let [smaller, bigger] = [pair[0].definition(), pair[1].definition()];
            assert!(bigger.radius > smaller.radius);
            assert!(bigger.health > smaller.health);
            assert!(bigger.price > smaller.price);
        }
    }

    #[test]
    fn archers_stand_inside_every_tier() {
        for tier in Tier::ALL.map(Tier::definition) {
            assert!(tier.patrol_radius < tier.radius, "{}", tier.name);
        }
    }
}
