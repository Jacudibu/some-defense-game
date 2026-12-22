//! Upgrades (see `docs/gdd/economy.md`): each one improves one stat of a unit type, for all
//! units of that type, including ones bought later.
//!
//! Most upgrades improve a unit type; some improve the player character or the castle.
//!
//! An upgrade's level is how often it was bought this run, so the shop's [`Purchases`]
//! keep track of it, and levels reset with a new run like unit prices do. Unit modules read
//! the levels with [`level`] and apply them to their own stats.

use crate::shop::{Purchases, UnitKind};

/// Who an upgrade improves. The shop has a column for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpgradeOwner {
    Player,
    Castle,
    Unit(UnitKind),
}

impl UpgradeOwner {
    /// Every owner, in the order of the shop's columns.
    pub const ALL: [UpgradeOwner; 5] = [
        UpgradeOwner::Player,
        UpgradeOwner::Castle,
        UpgradeOwner::Unit(UnitKind::Knight),
        UpgradeOwner::Unit(UnitKind::Archer),
        UpgradeOwner::Unit(UnitKind::Collector),
    ];

    pub fn name(self) -> &'static str {
        match self {
            UpgradeOwner::Player => "Player",
            UpgradeOwner::Castle => "Castle",
            UpgradeOwner::Unit(kind) => kind.name(),
        }
    }
}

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
    CastleHealth,
    CastleThorns,
}

impl Upgrade {
    pub const ALL: [Upgrade; 10] = [
        Upgrade::PlayerSpeed,
        Upgrade::PlayerMagnet,
        Upgrade::CastleHealth,
        Upgrade::CastleThorns,
        Upgrade::KnightSpeed,
        Upgrade::KnightDamage,
        Upgrade::ArcherFireRate,
        Upgrade::ArcherDamage,
        Upgrade::CollectorSpeed,
        Upgrade::CollectorCapacity,
    ];

    /// Who it improves.
    pub fn owner(self) -> UpgradeOwner {
        match self {
            Upgrade::KnightSpeed | Upgrade::KnightDamage => UpgradeOwner::Unit(UnitKind::Knight),
            Upgrade::ArcherFireRate | Upgrade::ArcherDamage => UpgradeOwner::Unit(UnitKind::Archer),
            Upgrade::CollectorSpeed | Upgrade::CollectorCapacity => {
                UpgradeOwner::Unit(UnitKind::Collector)
            }
            Upgrade::PlayerSpeed | Upgrade::PlayerMagnet => UpgradeOwner::Player,
            Upgrade::CastleHealth | Upgrade::CastleThorns => UpgradeOwner::Castle,
        }
    }

    /// The stat it improves.
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::KnightSpeed | Upgrade::CollectorSpeed | Upgrade::PlayerSpeed => "Speed",
            Upgrade::KnightDamage | Upgrade::ArcherDamage => "Damage",
            Upgrade::ArcherFireRate => "Fire rate",
            Upgrade::CollectorCapacity => "Capacity",
            Upgrade::PlayerMagnet => "Magnet",
            Upgrade::CastleHealth => "HP",
            Upgrade::CastleThorns => "Thorns",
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
            Upgrade::CastleHealth => 10,
            Upgrade::CastleThorns => 15,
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
