//! Upgrades (see `docs/gdd/economy.md`): each one improves one stat of a unit type, for all
//! units of that type, including ones bought later.
//!
//! Most upgrades improve a unit type; some improve the player character.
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
    ArcherFireRate,
    ArcherDamage,
    CollectorSpeed,
    CollectorCapacity,
    PlayerSpeed,
    PlayerMagnet,
}

impl Upgrade {
    pub const ALL: [Upgrade; 8] = [
        Upgrade::PlayerSpeed,
        Upgrade::PlayerMagnet,
        Upgrade::KnightSpeed,
        Upgrade::KnightDamage,
        Upgrade::ArcherFireRate,
        Upgrade::ArcherDamage,
        Upgrade::CollectorSpeed,
        Upgrade::CollectorCapacity,
    ];

    /// The unit type it improves, or `None` for the player character.
    pub fn unit(self) -> Option<UnitKind> {
        match self {
            Upgrade::KnightSpeed | Upgrade::KnightDamage => Some(UnitKind::Knight),
            Upgrade::ArcherFireRate | Upgrade::ArcherDamage => Some(UnitKind::Archer),
            Upgrade::CollectorSpeed | Upgrade::CollectorCapacity => Some(UnitKind::Collector),
            Upgrade::PlayerSpeed | Upgrade::PlayerMagnet => None,
        }
    }

    /// Who it improves, as shown in the shop.
    pub fn owner_name(self) -> &'static str {
        self.unit().map_or("Player", UnitKind::name)
    }

    /// The stat it improves.
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::KnightSpeed | Upgrade::CollectorSpeed | Upgrade::PlayerSpeed => "Speed",
            Upgrade::KnightDamage | Upgrade::ArcherDamage => "Damage",
            Upgrade::ArcherFireRate => "Fire rate",
            Upgrade::CollectorCapacity => "Capacity",
            Upgrade::PlayerMagnet => "Magnet",
        }
    }

    /// The price of the first level.
    pub fn base_price(self) -> u32 {
        match self {
            Upgrade::KnightSpeed => 8,
            Upgrade::KnightDamage => 10,
            Upgrade::ArcherFireRate => 12,
            Upgrade::ArcherDamage => 12,
            Upgrade::CollectorSpeed => 8,
            Upgrade::CollectorCapacity => 10,
            Upgrade::PlayerSpeed => 8,
            Upgrade::PlayerMagnet => 10,
        }
    }
}

/// The current level of `upgrade`, starting at 0. Without a shop, such as in tests of a
/// single unit type, nothing is upgraded.
pub fn level(purchases: Option<&Purchases>, upgrade: Upgrade) -> u32 {
    purchases.map_or(0, |purchases| purchases.bought(upgrade))
}

/// How much faster a unit is, or how much more often it acts, with `level` levels of an
/// upgrade that adds `per_level` of its base rate per level.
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
