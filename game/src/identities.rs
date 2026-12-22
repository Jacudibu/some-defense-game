//! The names and ages units can have. Each group draws from its own pool, so nobody ends up
//! with a slime called Agnes.

use std::ops::RangeInclusive;

/// What the units of one group can be called, and how old they can be.
#[derive(Debug, PartialEq, Eq)]
pub struct IdentityPool {
    pub names: &'static [&'static str],
    /// In years.
    pub ages: RangeInclusive<u32>,
}

/// The dark lord's side. Some of them have been around for a while.
pub const DEFENDERS: IdentityPool = IdentityPool {
    names: &[
        "Grimbold",
        "Morwen",
        "Vexley",
        "Mordrac",
        "Hexa",
        "Bonewright",
        "Sable",
        "Duskwin",
        "Malgrim",
        "Ravenna",
        "Skarn",
        "Wormwood",
        "Nyx",
        "Grizelda",
        "Thorne",
        "Belladon",
    ],
    ages: 18..=666,
};

/// Slimes don't live long, especially around here.
pub const SLIMES: IdentityPool = IdentityPool {
    names: &[
        "Blorp", "Glib", "Squish", "Gloop", "Plop", "Bloop", "Oozy", "Splat", "Wobble", "Goober",
        "Jelbert", "Slurp", "Dribble", "Squelch", "Blub", "Gunther",
    ],
    ages: 1..=9,
};

/// Humans, for when the neighborhood notices the dark lord.
pub const HUMANS: IdentityPool = IdentityPool {
    names: &[
        "Bob", "Gerald", "Hilda", "Tobias", "Martha", "Pip", "Wilfred", "Agnes", "Barnaby", "Edna",
        "Cuthbert", "Mabel", "Ned", "Prudence", "Osric", "Winnie",
    ],
    ages: 16..=80,
};
