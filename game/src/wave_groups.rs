//! What waves are made of (see `docs/gdd/progression.md`): each wave is one group of attackers
//! that belong together, with titles that fit them.

use rand::RngExt;

use crate::{monster_kinds::MonsterKind, random::GameRng};

/// Attackers that arrive together.
#[derive(Debug, PartialEq)]
pub struct WaveGroup {
    /// Who's in it, and how common they are compared to the others. The group only comes once
    /// the first kind has arrived. The others join in once they have, too.
    pub members: &'static [(MonsterKind, u32)],
    /// How big its waves are compared to a wave of slimes, so that tougher attackers come in
    /// smaller numbers.
    pub size: f32,
    /// Titles for its waves, on top of [`ANY_GROUP_TITLES`].
    pub titles: &'static [&'static str],
}

impl WaveGroup {
    pub fn contains(&self, kind: MonsterKind) -> bool {
        self.members.iter().any(|(member, _)| *member == kind)
    }

    /// A random member out of those that have `arrived`.
    pub fn random_member(
        &self,
        arrived: impl Fn(MonsterKind) -> bool,
        rng: &mut GameRng,
    ) -> MonsterKind {
        let members = || self.members.iter().filter(|(kind, _)| arrived(*kind));
        let total: u32 = members().map(|(_, weight)| weight).sum();
        let mut pick = rng.random_range(0..total.max(1));
        for (kind, weight) in members() {
            if pick < *weight {
                return *kind;
            }
            pick -= weight;
        }
        self.members[0].0
    }
}

pub const SLIMES_ONLY: WaveGroup = WaveGroup {
    members: &[
        (MonsterKind::GreenSlime, 1),
        (MonsterKind::RedSlime, 1),
        (MonsterKind::BlueSlime, 1),
    ],
    size: 1.0,
    titles: &[
        "The Pond Must Be Empty by Now",
        "A Damp Surprise",
        "Nature Is Upset",
        "The Swamp Sends Its Regards",
        "Please Mind the Puddles",
        "It's Getting Sticky",
        "An Unreasonable Amount of Wildlife",
    ],
};

pub const VILLAGERS_ONLY: WaveGroup = WaveGroup {
    members: &[(MonsterKind::Villager, 1)],
    size: 0.6,
    titles: &[
        "The Farmers' Union",
        "A Strongly Worded Mob",
        "The Neighborhood Watch",
        "Pitchforks Were on Sale",
        "This Used to Be a Nice Field",
        "Choir Practice Is Cancelled",
        "They Voted on This",
    ],
};

pub const VILLAGERS_AND_SLIMES: WaveGroup = WaveGroup {
    members: &[
        (MonsterKind::Villager, 3),
        (MonsterKind::GreenSlime, 1),
        (MonsterKind::RedSlime, 1),
        (MonsterKind::BlueSlime, 1),
    ],
    size: 0.8,
    titles: &[
        "An Unlikely Alliance",
        "United by Dislike of You",
        "The Farmers Took a Shortcut Through the Swamp",
        "Everybody Hates the Circle",
    ],
};

pub const VILLAGERS_WITH_DOGS: WaveGroup = WaveGroup {
    members: &[(MonsterKind::StrayDog, 1), (MonsterKind::Villager, 3)],
    size: 0.6,
    titles: &[
        "They Brought the Dogs",
        "Walkies",
        "The Village and Its Best Friends",
        "Please Keep Dogs on a Leash",
    ],
};

/// They're over the plain in seconds, so there are fewer of them.
pub const DOG_PACK: WaveGroup = WaveGroup {
    members: &[(MonsterKind::StrayDog, 1)],
    size: 0.4,
    titles: &[
        "Release the Hounds",
        "Who's a Good Boy? None of Them",
        "Fetch",
        "It's Raining Dogs",
    ],
};

/// Every group there is.
pub const GROUPS: &[&WaveGroup] = &[
    &SLIMES_ONLY,
    &VILLAGERS_ONLY,
    &VILLAGERS_AND_SLIMES,
    &VILLAGERS_WITH_DOGS,
    &DOG_PACK,
];

/// Titles that fit everyone.
pub const ANY_GROUP_TITLES: &[&str] = &[
    "They Brought Friends",
    "More of the Same, but More",
    "Somebody Tell Them We're Closed",
    "Slightly Too Many",
    "Peace Talks Have Failed",
    "Not the Candles Again",
    "They Know Where You Live",
    "Evil Never Sleeps, Unfortunately",
    "This Is About the Circle, Isn't It",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_but_bosses_is_in_a_group() {
        for kind in MonsterKind::ALL {
            let grouped = GROUPS.iter().any(|group| group.contains(kind));
            assert_eq!(grouped, !kind.definition().boss, "{kind:?}");
        }
    }

    #[test]
    fn members_are_picked_by_weight_and_only_once_they_arrived() {
        let group = WaveGroup {
            members: &[
                (MonsterKind::GreenSlime, 3),
                (MonsterKind::RedSlime, 1),
                (MonsterKind::BlueSlime, 100),
            ],
            size: 1.0,
            titles: &[],
        };
        let mut rng = GameRng::seeded(5);
        let picked: Vec<_> = (0..4000)
            .map(|_| group.random_member(|kind| kind != MonsterKind::BlueSlime, &mut rng))
            .collect();
        let count = |kind| picked.iter().filter(|picked| **picked == kind).count();
        assert_eq!(count(MonsterKind::BlueSlime), 0);
        let red = count(MonsterKind::RedSlime);
        assert!((900..1100).contains(&red), "{red}");
    }
}
