//! Upgrades (see `docs/gdd/economy.md`): each one improves one stat of a unit type, for all
//! units of that type, including ones bought later.
//!
//! An upgrade's level is how often it was bought this run, so the shop's [`Purchases`]
//! keep track of it, and levels reset with a new run like unit prices do. Unit modules read
//! the levels with [`level`] and apply them to their own stats.

use crate::shop::{Purchases, UnitKind};

/// An upgrade the player can buy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Upgrade {
    KnightSpeed,
    KnightDamage,
}

impl Upgrade {
    pub const ALL: [Upgrade; 2] = [Upgrade::KnightSpeed, Upgrade::KnightDamage];

    /// The unit type it improves.
    pub fn unit(self) -> UnitKind {
        match self {
            Upgrade::KnightSpeed | Upgrade::KnightDamage => UnitKind::Knight,
        }
    }

    /// The stat it improves.
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::KnightSpeed => "Speed",
            Upgrade::KnightDamage => "Damage",
        }
    }

    /// The price of the first level.
    pub fn base_price(self) -> u32 {
        match self {
            Upgrade::KnightSpeed => 8,
            Upgrade::KnightDamage => 10,
        }
    }
}

/// The current level of `upgrade`, starting at 0. Without a shop, such as in tests of a
/// single unit type, nothing is upgraded.
pub fn level(purchases: Option<&Purchases>, upgrade: Upgrade) -> u32 {
    purchases.map_or(0, |purchases| purchases.bought(upgrade))
}

/// How much faster a unit is with `level` levels of a speed upgrade that adds `per_level`
/// of its base speed per level.
pub fn speed_factor(level: u32, per_level: f32) -> f32 {
    1.0 + level as f32 * per_level
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_shop_nothing_is_upgraded() {
        assert_eq!(level(None, Upgrade::KnightSpeed), 0);
    }

    #[test]
    fn speed_grows_linearly_with_the_level() {
        assert_eq!(speed_factor(0, 0.1), 1.0);
        assert!((speed_factor(3, 0.1) - 1.3).abs() < 1e-6);
    }
}
