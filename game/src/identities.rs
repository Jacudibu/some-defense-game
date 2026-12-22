//! The names, ages and biographies units can have. Each group draws from its own pool, so
//! nobody ends up with a slime called Agnes.

use std::ops::RangeInclusive;

/// What the units of one group can be called, how old they can be, and what there is to say
/// about them.
#[derive(Debug, PartialEq, Eq)]
pub struct IdentityPool {
    pub names: &'static [&'static str],
    /// In years.
    pub ages: RangeInclusive<u32>,
    /// One line about a unit. It has to fit anyone in the group, whatever their name and age.
    pub biographies: &'static [&'static str],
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
    biographies: &[
        "Afraid of geese.",
        "Died once. Didn't care for it.",
        "Only here for the dental plan.",
        "Still owes the blacksmith money.",
        "Was told there would be a castle.",
        "Has not asked what the ritual is for.",
        "Misses soup.",
        "Practices an evil laugh when nobody is listening.",
        "Was somebody's favorite uncle.",
        "Left the oven on in 1342.",
        "Collects teeth. Won't say whose.",
        "Finds the candles relaxing.",
        "Haunted a bakery before this. Misses the smell.",
        "Sleeps with one eye open. Lost the other one.",
        "Writes poetry. Please don't ask.",
        "Thinks the skulls are a bit much.",
        "Allergic to holy water and cats.",
        "Applied for a different dark lord first.",
        "Has a cousin in the royal army. It's awkward.",
        "Knows a good joke about necromancers.",
    ],
};

/// Slimes don't live long, especially around here.
pub const SLIMES: IdentityPool = IdentityPool {
    names: &[
        "Blorp", "Glib", "Squish", "Gloop", "Plop", "Bloop", "Oozy", "Splat", "Wobble", "Goober",
        "Jelbert", "Slurp", "Dribble", "Squelch", "Blub", "Gunther",
    ],
    ages: 1..=9,
    biographies: &[
        "Mostly water.",
        "Ate a boot once. Would again.",
        "Has never seen the sea, but feels it.",
        "Doesn't know what a castle is.",
        "Is following the slime in front.",
        "Was two slimes until recently.",
        "Absorbed a spoon. Very proud of it.",
        "Hates candles. Can't explain it.",
        "Dreams of being a puddle.",
        "Has no bones to pick with anyone.",
        "Thinks this is the way to the pond.",
        "Tastes of lime. Nobody knows how we know.",
        "Best jumper in the whole swamp.",
        "Left a trail to find the way home.",
        "Scared of salt.",
        "Wants to be king someday.",
    ],
};

/// There's only one Slime King.
pub const SLIME_KING: IdentityPool = IdentityPool {
    names: &["The Slime King"],
    ages: 40..=40,
    biographies: &["Inherited the pond from his mother, the previous puddle."],
};

/// There's only one mayor, too.
pub const MAYOR: IdentityPool = IdentityPool {
    names: &["Mayor Crumb"],
    ages: 58..=58,
    biographies: &["Re-elected six times. Nobody else wanted to."],
};

/// Dogs without a home, but with opinions.
pub const DOGS: IdentityPool = IdentityPool {
    names: &[
        "Biscuit",
        "Rags",
        "Duke",
        "Muffin",
        "Scruff",
        "Bandit",
        "Pickles",
        "Growler",
        "Pudding",
        "Fang",
        "Button",
        "Rufus",
        "Mudge",
        "Gravy",
        "Patches",
        "Sir Barks",
        "Turnip",
        "Moss",
    ],
    ages: 1..=14,
    biographies: &[
        "Good boy. Wrong side.",
        "Smelled skeletons. Came running.",
        "Has buried something important. Forgot where.",
        "Is mostly here for the running.",
        "Bites first. Never asks questions.",
        "Was promised a ham.",
        "Barks at the moon. The moon has not replied.",
        "Chased a cart once. Caught it. Didn't know what to do.",
        "Not a wolf, but won't correct you.",
        "Sleeps under the mayor's porch.",
        "Has fleas. The fleas have opinions, too.",
        "Would leave for a sausage.",
        "Knows one trick, and this isn't it.",
        "Hates the postman. Hates you a bit more.",
    ],
};

/// Humans from the neighborhood.
pub const HUMANS: IdentityPool = IdentityPool {
    names: &[
        "Bob",
        "Gerald",
        "Hilda",
        "Tobias",
        "Martha",
        "Pip",
        "Wilfred",
        "Agnes",
        "Barnaby",
        "Edna",
        "Cuthbert",
        "Mabel",
        "Ned",
        "Prudence",
        "Osric",
        "Winnie",
        "Albert",
        "Beatrice",
        "Clem",
        "Dorothea",
        "Eustace",
        "Flora",
        "Godfrey",
        "Harriet",
        "Ivor",
        "Josephine",
        "Kenneth",
        "Lottie",
        "Mortimer",
        "Nell",
        "Oswin",
        "Philippa",
        "Rupert",
        "Sybil",
        "Ted",
        "Ursula",
        "Walter",
        "Yvette",
    ],
    ages: 16..=80,
    biographies: &[
        "Property values were fine before all this.",
        "Brought a pitchfork from home.",
        "Just wanted a quiet retirement.",
        "Told everyone this would happen.",
        "Has a strongly worded letter.",
        "Left soup on the stove for this.",
        "Is missing choir practice.",
        "Thought this was the queue for the market.",
        "Has never liked that circle.",
        "Is only here because the neighbors are.",
        "Owns three geese. They're worse.",
        "Will be complaining to the mayor.",
        "Has a goat waiting at home.",
        "Knows someone who knows a paladin.",
        "Won last year's turnip contest. Mentions it a lot.",
        "Borrowed the pitchfork. Has to return it by six.",
        "Thinks fences need a permit.",
        "Would have preferred a bakery here.",
        "Has been to a castle before. It was nicer.",
        "Brought sandwiches for everybody.",
        "Heard there would be a parade.",
        "Blames the circle for last year's harvest.",
        "Is too old for this, and says so.",
        "Practiced shouting the whole way here.",
        "Wore the good boots. Regrets it.",
        "Hasn't lost an argument since spring.",
        "Lent a neighbor a ladder in May. Is still angry.",
        "Signed the petition twice.",
    ],
};
