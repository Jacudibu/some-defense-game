//! The shop (see `docs/gdd/economy.md`): buttons at the bottom of the screen buy defenders
//! and upgrades at any time. Every purchase makes the next one of the same item more
//! expensive. Each unit type has a column, with its upgrades below the unit's button.
//!
//! There's no limit on units, except for archers: the castle only has room for so many.
//!
//! Some items need a certain castle tier, and some tiers need a boss to be defeated first.
//! Until then, their buttons say so.
//!
//! Buttons and keyboard shortcuts both send a [`Purchase`] message, and a single system
//! decides whether the player can afford it.

use std::collections::HashMap;

use bevy::{
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::{Activate, Button},
};

use crate::{
    GameState, GameSystems,
    castle::CastleHealth,
    configure_game_systems,
    death_knights::death_knight,
    ghosts::ghost,
    ghouls::{Leaving, circle_position, ghoul},
    random::GameRng,
    skeleton_archers::{Post, SkeletonArcher, free_post, random_skeleton_archer},
    souls::Souls,
    tiers::{CORNER_TOWER_SPOTS, CurrentTier, DefeatedBosses, MAX_CORNER_TOWERS, MovingUp, Tier},
    upgrades::{Upgrade, UpgradeOwner},
};

/// How steeply prices rise: the price of the n-th purchase of an item is its base price
/// times n to this power. 1 would be linear. This is a placeholder until we tune it in play.
pub const PRICE_GROWTH: f32 = 1.3;

/// Small enough that all columns fit side by side in the default window, even with
/// three-digit prices.
const BUTTON_FONT_SIZE: f32 = 13.0;
const BUTTON_COLOR: Color = Color::srgb(0.20, 0.20, 0.25);
const DISABLED_BUTTON_COLOR: Color = Color::srgb(0.12, 0.12, 0.12);
const TEXT_COLOR: Color = Color::srgb(0.92, 0.92, 0.92);
const DISABLED_TEXT_COLOR: Color = Color::srgb(0.45, 0.45, 0.45);

/// A kind of defender the player can buy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Ghoul,
    SkeletonArcher,
    Ghost,
    DeathKnight,
}

impl UnitKind {
    pub const ALL: [UnitKind; 4] = [
        UnitKind::Ghoul,
        UnitKind::SkeletonArcher,
        UnitKind::Ghost,
        UnitKind::DeathKnight,
    ];

    pub fn name(self) -> &'static str {
        match self {
            UnitKind::Ghoul => "Ghoul",
            UnitKind::SkeletonArcher => "Skeleton archer",
            UnitKind::Ghost => "Ghost",
            UnitKind::DeathKnight => "Death knight",
        }
    }

    /// What's said about it when the first one is hired.
    pub fn introduction(self) -> &'static str {
        match self {
            UnitKind::Ghoul => {
                "Somehow, those guys started following you. But don't count on them to do the \
                 laundry or wash dishes for you."
            }
            UnitKind::SkeletonArcher => {
                "They throw what they have, and what they have is themselves. Please don't ask \
                 where the spare parts come from."
            }
            UnitKind::Ghost => {
                "Can't fight, can't lift, can't open doors. But very good at collecting what \
                 others leave behind."
            }
            UnitKind::DeathKnight => {
                "Sworn to serve you for all eternity. Would prefer not to share a table with \
                 the ghouls."
            }
        }
    }

    /// The price of the first unit of this kind.
    pub fn base_price(self) -> u32 {
        match self {
            UnitKind::Ghoul => 3,
            UnitKind::SkeletonArcher => 5,
            UnitKind::Ghost => 6,
            UnitKind::DeathKnight => 40,
        }
    }

    /// The castle tier it needs. Archers need something to hide behind.
    pub fn required_tier(self) -> Tier {
        match self {
            UnitKind::Ghoul | UnitKind::Ghost => Tier::RitualCircle,
            UnitKind::SkeletonArcher => Tier::FortifiedCircle,
            UnitKind::DeathKnight => Tier::Castle,
        }
    }

    /// The key that buys this kind. The number keys sit right above WASD.
    pub fn key(self) -> KeyCode {
        match self {
            UnitKind::Ghoul => KeyCode::Digit1,
            UnitKind::SkeletonArcher => KeyCode::Digit2,
            UnitKind::Ghost => KeyCode::Digit3,
            UnitKind::DeathKnight => KeyCode::Digit4,
        }
    }

    fn key_label(self) -> &'static str {
        match self {
            UnitKind::Ghoul => "1",
            UnitKind::SkeletonArcher => "2",
            UnitKind::Ghost => "3",
            UnitKind::DeathKnight => "4",
        }
    }
}

/// The price of the first castle repair.
pub const REPAIR_BASE_PRICE: u32 = 5;
/// Each repair costs this much more than the last. Repairs keep a run alive, so their price
/// rises much more slowly than others.
pub const REPAIR_PRICE_STEP: u32 = 1;

/// The price of the first corner tower.
pub const CORNER_TOWER_BASE_PRICE: u32 = 80;

/// Something the shop sells: a unit, a level of an upgrade, or a castle repair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShopItem {
    Unit(UnitKind),
    Upgrade(Upgrade),
    /// Heals the castle. It can't be bought while the castle is at full health.
    Repair,
    /// Moves the castle up to its next tier. Its price comes from that tier.
    NextTier,
    /// Adds a corner tower to the castle, up to [`MAX_CORNER_TOWERS`].
    CornerTower,
}

impl From<UnitKind> for ShopItem {
    fn from(kind: UnitKind) -> Self {
        ShopItem::Unit(kind)
    }
}

impl From<Upgrade> for ShopItem {
    fn from(upgrade: Upgrade) -> Self {
        ShopItem::Upgrade(upgrade)
    }
}

impl ShopItem {
    /// The price of the first purchase.
    pub fn base_price(self) -> u32 {
        match self {
            ShopItem::Unit(kind) => kind.base_price(),
            ShopItem::Upgrade(upgrade) => upgrade.base_price(),
            ShopItem::Repair => REPAIR_BASE_PRICE,
            ShopItem::NextTier => 0,
            ShopItem::CornerTower => CORNER_TOWER_BASE_PRICE,
        }
    }

    /// The castle tier it needs.
    pub fn required_tier(self) -> Tier {
        match self {
            ShopItem::Unit(kind) => kind.required_tier(),
            ShopItem::Upgrade(upgrade) => upgrade.required_tier(),
            ShopItem::Repair | ShopItem::NextTier => Tier::default(),
            ShopItem::CornerTower => Tier::Castle,
        }
    }
}

/// The price of the next purchase of `item`, when it was bought `bought` times already.
pub fn price(item: impl Into<ShopItem>, bought: u32) -> u32 {
    let item = item.into();
    if item == ShopItem::Repair {
        return REPAIR_BASE_PRICE + bought * REPAIR_PRICE_STEP;
    }
    let base = item.base_price() as f32;
    (base * ((bought + 1) as f32).powf(PRICE_GROWTH)).round() as u32
}

/// How often each item was bought this run. For an upgrade, that's its level.
#[derive(Resource, Debug, Default)]
pub struct Purchases(HashMap<ShopItem, u32>);

impl Purchases {
    pub fn bought(&self, item: impl Into<ShopItem>) -> u32 {
        self.0.get(&item.into()).copied().unwrap_or(0)
    }

    /// Pretends `item` was bought `times` times, such as to set an upgrade's level in tests.
    #[cfg(test)]
    pub fn set_bought(&mut self, item: impl Into<ShopItem>, times: u32) {
        self.0.insert(item.into(), times);
    }

    /// The price of the next purchase of `item`.
    pub fn price(&self, item: impl Into<ShopItem>) -> u32 {
        let item = item.into();
        price(item, self.bought(item))
    }
}

/// What `item` costs right now, or `None` if it isn't for sale.
fn current_price(item: ShopItem, purchases: &Purchases, tier: CurrentTier) -> Option<u32> {
    match item {
        ShopItem::NextTier => tier.0.next().map(|next| next.definition().price),
        // Its button takes the place of the next tier's once there's none left.
        ShopItem::CornerTower
            if tier.0 < item.required_tier()
                || standing_towers(Some(purchases)) >= MAX_CORNER_TOWERS =>
        {
            None
        }
        _ => Some(purchases.price(item)),
    }
}

/// How many corner towers the castle has.
pub fn standing_towers(purchases: Option<&Purchases>) -> u32 {
    purchases.map_or(0, |purchases| purchases.bought(ShopItem::CornerTower))
}

/// How many archers the castle has room for.
pub fn archer_spots(tier: CurrentTier, purchases: &Purchases) -> u32 {
    tier.definition().archer_spots + standing_towers(Some(purchases)) * CORNER_TOWER_SPOTS
}

/// What still has to happen before `item` can be bought at all, or `None` if it's unlocked.
fn missing_requirement(
    item: ShopItem,
    tier: CurrentTier,
    defeated: &DefeatedBosses,
    purchases: &Purchases,
) -> Option<String> {
    // These go on two lines, or they'd make their buttons too wide.
    if item == ShopItem::NextTier {
        let boss = tier.0.next()?.definition().boss?;
        let name = boss.definition().identities.names[0].replacen("The ", "the ", 1);
        return (!defeated.contains(boss)).then(|| format!("beat\n{name}"));
    }
    let required = item.required_tier();
    if tier.0 < required {
        return Some(format!("needs\n{}", required.definition().name));
    }
    let archer = ShopItem::Unit(UnitKind::SkeletonArcher);
    // Archers can't die, so all that were bought are still there.
    (item == archer && purchases.bought(archer) >= archer_spots(tier, purchases))
        .then(|| "no room".into())
}

/// The player wants to buy something. It's only bought if it's unlocked and they can
/// afford it.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Purchase(pub ShopItem);

/// Something was bought, for systems that react to purchases, such as the castle healing
/// when it's repaired.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bought(pub ShopItem);

/// A shop button and what it buys.
#[derive(Component, Debug)]
pub struct ShopButton(pub ShopItem);

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<Purchase>()
            .add_message::<Bought>()
            .init_resource::<Purchases>()
            .add_systems(Startup, spawn_shop)
            .add_systems(OnEnter(GameState::Playing), reset_purchases)
            .add_systems(
                Update,
                (
                    (buy_with_keys, buy).chain().in_set(GameSystems::Spawn),
                    update_shop_buttons,
                ),
            )
            .add_observer(buy_with_button);
    }
}

fn reset_purchases(mut purchases: ResMut<Purchases>) {
    *purchases = Purchases::default();
}

fn buy_with_keys(keys: Option<Res<ButtonInput<KeyCode>>>, mut purchases: MessageWriter<Purchase>) {
    let Some(keys) = keys else {
        return;
    };
    for kind in UnitKind::ALL {
        if keys.just_pressed(kind.key()) {
            purchases.write(Purchase(kind.into()));
        }
    }
}

fn buy_with_button(
    activate: On<Activate>,
    buttons: Query<&ShopButton>,
    mut purchases: MessageWriter<Purchase>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        purchases.write(Purchase(button.0));
    }
}

/// Buys everything requested that the player can afford, and places new units at the castle.
/// Upgrades need nothing else: their level is the number of purchases.
fn buy(
    mut commands: Commands,
    mut requests: MessageReader<Purchase>,
    mut souls: ResMut<Souls>,
    mut purchases: ResMut<Purchases>,
    mut rng: ResMut<GameRng>,
    castles: Query<&CastleHealth>,
    mut bought: MessageWriter<Bought>,
    tier: Res<CurrentTier>,
    mut moving_up: ResMut<MovingUp>,
    defeated: Res<DefeatedBosses>,
    archers: Query<&SkeletonArcher>,
) {
    let castle_repairable = can_repair(&castles);
    let mut posts: Vec<Post> = archers.iter().map(|archer| archer.post).collect();
    for Purchase(item) in requests.read().copied() {
        if moving_up.is_active() {
            // The game holds its breath. Nothing else can be bought until it's over.
            break;
        }
        let Some(price) = current_price(item, &purchases, *tier) else {
            continue;
        };
        if souls.0 < price
            || (item == ShopItem::Repair && !castle_repairable)
            || missing_requirement(item, *tier, &defeated, &purchases).is_some()
        {
            continue;
        }
        souls.0 -= price;
        *purchases.0.entry(item).or_default() += 1;
        bought.write(Bought(item));
        if item == ShopItem::NextTier
            && let Some(next) = tier.0.next()
        {
            moving_up.start(next);
        }
        let ShopItem::Unit(kind) = item else {
            continue;
        };
        match kind {
            UnitKind::Ghoul => {
                commands.spawn((ghoul(circle_position(&mut rng)), Leaving::default()));
            }
            UnitKind::SkeletonArcher => {
                let post = free_post(&posts, standing_towers(Some(&purchases)));
                posts.push(post);
                commands.spawn(random_skeleton_archer(&mut rng, post));
            }
            UnitKind::Ghost => {
                commands.spawn((ghost(circle_position(&mut rng)), Leaving::default()));
            }
            UnitKind::DeathKnight => {
                commands.spawn((death_knight(circle_position(&mut rng)), Leaving::default()));
            }
        }
    }
}

fn spawn_shop(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Shop"),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(16.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::End,
                column_gap: Val::Px(5.0),
                ..default()
            },
        ))
        .with_children(|shop| {
            for owner in UpgradeOwner::ALL {
                let upgrades = Upgrade::ALL
                    .into_iter()
                    .filter(|upgrade| upgrade.owner() == owner)
                    .map(ShopItem::Upgrade);
                // Upgrades on top, so units and the repair stay in one row at the bottom.
                let bottom = match owner {
                    UpgradeOwner::Player => None,
                    UpgradeOwner::Castle => Some(ShopItem::Repair),
                    UpgradeOwner::Unit(kind) => Some(ShopItem::Unit(kind)),
                };
                let top = [ShopItem::NextTier, ShopItem::CornerTower]
                    .into_iter()
                    .filter(|_| owner == UpgradeOwner::Castle);
                let items: Vec<ShopItem> = top.chain(upgrades).chain(bottom).collect();
                let name = owner.name();
                shop.spawn((
                    Name::new(format!("{name} column")),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|column| {
                    for item in items {
                        column
                            .spawn((
                                Name::new(format!("{} button", button_name(item))),
                                Button,
                                ShopButton(item),
                                Node {
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(9.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(BUTTON_COLOR),
                            ))
                            .with_child((
                                Text::new(""),
                                TextLayout::justify(Justify::Center),
                                TextFont::from_font_size(BUTTON_FONT_SIZE),
                                TextColor(TEXT_COLOR),
                            ));
                    }
                });
            }
        });
}

fn button_name(item: ShopItem) -> String {
    match item {
        ShopItem::Unit(kind) => kind.name().to_string(),
        ShopItem::Upgrade(upgrade) => format!("{} {}", upgrade.owner().name(), upgrade.name()),
        ShopItem::Repair => "Castle repair".to_string(),
        ShopItem::NextTier => "Next tier".to_string(),
        ShopItem::CornerTower => "Corner tower".to_string(),
    }
}

/// What a button says, after these `purchases` and while the castle has the given `tier`. `cost` is its price, or what's still missing to unlock it.
fn button_label(item: ShopItem, purchases: &Purchases, cost: &str, tier: CurrentTier) -> String {
    let bought = purchases.bought(item);
    let name = match item {
        ShopItem::Unit(kind) => {
            let name = format!("[{}] {}", kind.key_label(), kind.name());
            if kind == UnitKind::SkeletonArcher && tier.0 >= kind.required_tier() {
                format!("{name} {bought}/{}", archer_spots(tier, purchases))
            } else {
                name
            }
        }
        ShopItem::Upgrade(upgrade) if tier.0 < upgrade.required_tier() => {
            upgrade.name().to_string()
        }
        ShopItem::Upgrade(upgrade) => format!("{} lv. {}", upgrade.name(), bought + 1),
        ShopItem::Repair => format!("Repair +{}", crate::castle::REPAIR_AMOUNT),
        ShopItem::CornerTower => "Corner tower".to_string(),
        ShopItem::NextTier => {
            let next = tier.0.next();
            next.map_or("", |next| next.definition().name).to_string()
        }
    };
    // Units have the longest names, so what they cost goes on a second line.
    match item {
        ShopItem::Unit(_) => format!("{name}\n{}", cost.replace('\n', " ")),
        _ => format!("{name}: {cost}"),
    }
}

/// Whether the castle is damaged, so a repair would help.
fn can_repair(castles: &Query<&CastleHealth>) -> bool {
    castles.iter().any(|health| health.current < health.max)
}

/// Shows each button's current price, and disables the buttons the player can't afford or
/// hasn't unlocked, and the repair button while the castle is at full health. The button for the next tier
/// disappears after the last one.
fn update_shop_buttons(
    mut commands: Commands,
    souls: Res<Souls>,
    purchases: Res<Purchases>,
    mut buttons: Query<(
        Entity,
        &ShopButton,
        &Children,
        &mut BackgroundColor,
        &mut Node,
        Has<InteractionDisabled>,
    )>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
    castles: Query<&CastleHealth>,
    changed_castles: Query<(), Changed<CastleHealth>>,
    tier: Res<CurrentTier>,
    defeated: Res<DefeatedBosses>,
) {
    let changed = souls.is_changed()
        || purchases.is_changed()
        || tier.is_changed()
        || defeated.is_changed()
        || !changed_castles.is_empty();
    if !changed {
        return;
    }
    let castle_repairable = can_repair(&castles);
    for (button, shop_button, children, mut background, mut node, disabled) in &mut buttons {
        let item = shop_button.0;
        let Some(price) = current_price(item, &purchases, *tier) else {
            node.display = Display::None;
            continue;
        };
        node.display = Display::Flex;
        let missing = missing_requirement(item, *tier, &defeated, &purchases);
        let affordable = souls.0 >= price
            && (item != ShopItem::Repair || castle_repairable)
            && missing.is_none();
        let cost = missing.unwrap_or_else(|| format!("{price} souls"));

        if affordable && disabled {
            commands.entity(button).remove::<InteractionDisabled>();
        } else if !affordable && !disabled {
            commands.entity(button).insert(InteractionDisabled);
        }
        background.0 = if affordable {
            BUTTON_COLOR
        } else {
            DISABLED_BUTTON_COLOR
        };

        for child in children.iter() {
            if let Ok((mut text, mut color)) = texts.get_mut(child) {
                text.0 = button_label(item, &purchases, &cost, *tier);
                color.0 = if affordable {
                    TEXT_COLOR
                } else {
                    DISABLED_TEXT_COLOR
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        death_knights::DeathKnight,
        game_over::GameOverPlugin,
        ghouls::Ghoul,
        monster_kinds::MonsterKind,
        souls::SoulsPlugin,
        tiers::{HOLD, StartingTier},
        waves::WavesPlugin,
    };
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    const FRAME: Duration = Duration::from_millis(100);

    /// Waits until the castle has moved up.
    fn wait_for_tier(app: &mut App) {
        for _ in 0..=HOLD.div_duration_f32(FRAME).ceil() as u32 {
            app.update();
        }
    }

    /// With everything unlocked.
    fn app() -> App {
        app_at(Tier::Castle)
    }

    fn app_at(tier: Tier) -> App {
        let mut app = App::new();
        app.insert_resource(StartingTier(tier))
            .insert_resource(GameRng::seeded(9))
            .add_plugins((MinimalPlugins, SoulsPlugin, ShopPlugin))
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app.update();
        app
    }

    fn set_souls(app: &mut App, souls: u32) {
        app.world_mut().resource_mut::<Souls>().0 = souls;
    }

    fn souls(app: &App) -> u32 {
        app.world().resource::<Souls>().0
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), F>()
            .iter(app.world())
            .count()
    }

    fn request(app: &mut App, item: impl Into<ShopItem>) {
        app.world_mut().write_message(Purchase(item.into()));
        app.update();
    }

    /// A button's text, and whether it's disabled.
    fn button_text(app: &mut App, item: impl Into<ShopItem>) -> (String, bool) {
        let item = item.into();
        let (children, disabled) = app
            .world_mut()
            .query::<(&ShopButton, &Children, Has<InteractionDisabled>)>()
            .iter(app.world())
            .find(|(button, ..)| button.0 == item)
            .map(|(_, children, disabled)| (children.to_vec(), disabled))
            .unwrap();
        let text = app.world().get::<Text>(children[0]).unwrap().0.clone();
        (text, disabled)
    }

    #[test]
    fn prices_rise_a_bit_faster_than_linearly() {
        let items = UnitKind::ALL
            .map(ShopItem::from)
            .into_iter()
            .chain(Upgrade::ALL.map(ShopItem::from));
        for item in items {
            assert_eq!(price(item, 0), item.base_price());
            for bought in 0..20 {
                assert!(price(item, bought + 1) > price(item, bought));
            }
            // Linear prices would make the 10th purchase cost 10 times the base price.
            assert!(price(item, 9) > 10 * item.base_price());
            assert!(price(item, 9) < 30 * item.base_price());
        }
    }

    #[test]
    fn repairs_only_get_a_little_more_expensive() {
        let prices = [0, 1, 2, 3, 10].map(|bought| price(ShopItem::Repair, bought));
        assert_eq!(prices, [5, 6, 7, 8, 15]);
    }

    #[test]
    fn buying_deducts_souls_spawns_the_unit_and_raises_its_price() {
        let mut app = app();
        set_souls(&mut app, 1000);

        for kind in UnitKind::ALL {
            request(&mut app, kind);
        }

        let spent: u32 = UnitKind::ALL.iter().map(|kind| kind.base_price()).sum();
        assert_eq!(souls(&app), 1000 - spent);
        assert_eq!(count::<With<Ghoul>>(&mut app), 1);
        assert_eq!(count::<With<SkeletonArcher>>(&mut app), 1);
        assert_eq!(count::<With<crate::ghosts::Ghost>>(&mut app), 1);
        assert_eq!(count::<With<DeathKnight>>(&mut app), 1);
        let purchases = app.world().resource::<Purchases>();
        assert_eq!(purchases.price(UnitKind::Ghoul), price(UnitKind::Ghoul, 1));
        assert!(purchases.price(UnitKind::Ghoul) > UnitKind::Ghoul.base_price());
    }

    #[test]
    fn a_purchase_without_enough_souls_does_nothing() {
        let mut app = app();
        set_souls(&mut app, UnitKind::Ghoul.base_price() - 1);

        request(&mut app, UnitKind::Ghoul);

        assert_eq!(souls(&app), UnitKind::Ghoul.base_price() - 1);
        assert_eq!(count::<With<Ghoul>>(&mut app), 0);
        assert_eq!(
            app.world().resource::<Purchases>().bought(UnitKind::Ghoul),
            0
        );
    }

    #[test]
    fn number_keys_buy_units() {
        let mut app = app();
        set_souls(&mut app, 100);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit1);
        app.update();

        assert_eq!(count::<With<Ghoul>>(&mut app), 1);
    }

    #[test]
    fn buttons_show_prices_and_are_disabled_when_unaffordable() {
        let mut app = app();

        set_souls(&mut app, 0);
        app.update();
        let (text, disabled) = button_text(&mut app, UnitKind::Ghoul);
        assert_eq!(text, "[1] Ghoul\n3 souls");
        assert!(disabled);

        set_souls(&mut app, UnitKind::Ghoul.base_price());
        app.update();
        let (_, disabled) = button_text(&mut app, UnitKind::Ghoul);
        assert!(!disabled);
        let (_, skeleton_archer_disabled) = button_text(&mut app, UnitKind::SkeletonArcher);
        assert!(skeleton_archer_disabled, "the skeleton archer costs more");
    }

    #[test]
    fn buying_an_upgrade_raises_its_level_and_price() {
        let mut app = app();
        let upgrade = Upgrade::GhoulDamage;
        set_souls(&mut app, 100);

        request(&mut app, upgrade);

        assert_eq!(souls(&app), 100 - upgrade.base_price());
        let purchases = app.world().resource::<Purchases>();
        assert_eq!(crate::upgrades::level(Some(purchases), upgrade), 1);
        assert_eq!(purchases.price(upgrade), price(upgrade, 1));
        assert_eq!(count::<With<Ghoul>>(&mut app), 0, "no unit comes with it");
    }

    #[test]
    fn an_upgrade_without_enough_souls_does_nothing() {
        let mut app = app();
        let upgrade = Upgrade::GhoulSpeed;
        set_souls(&mut app, upgrade.base_price() - 1);

        request(&mut app, upgrade);

        assert_eq!(souls(&app), upgrade.base_price() - 1);
        assert_eq!(app.world().resource::<Purchases>().bought(upgrade), 0);
    }

    #[test]
    fn upgrade_buttons_show_the_next_level_and_its_price() {
        let mut app = app();
        let upgrade = Upgrade::GhoulSpeed;
        set_souls(&mut app, 100);
        request(&mut app, upgrade);
        app.update();

        let (text, disabled) = button_text(&mut app, upgrade);
        assert_eq!(text, format!("Speed lv. 2: {} souls", price(upgrade, 1)));
        assert!(!disabled);
    }

    #[test]
    fn a_new_run_resets_prices() {
        let mut app = app();
        app.add_plugins((WavesPlugin, GameOverPlugin));
        set_souls(&mut app, 100);
        request(&mut app, UnitKind::Ghoul);
        request(&mut app, Upgrade::GhoulSpeed);

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert_eq!(
            app.world().resource::<Purchases>().price(UnitKind::Ghoul),
            UnitKind::Ghoul.base_price()
        );
        assert_eq!(
            app.world()
                .resource::<Purchases>()
                .bought(Upgrade::GhoulSpeed),
            0,
            "upgrades are gone"
        );
        assert_eq!(count::<With<Ghoul>>(&mut app), 0, "bought units are gone");
    }

    fn spawn_castle_with_health(app: &mut App, current: f32) {
        app.world_mut().spawn(CastleHealth {
            current,
            max: crate::tiers::CASTLE.health,
        });
    }

    #[test]
    fn a_damaged_castle_can_be_repaired() {
        let mut app = app();
        spawn_castle_with_health(&mut app, 5.0);
        set_souls(&mut app, 100);
        app.update();
        assert!(
            !button_text(&mut app, ShopItem::Repair).1,
            "the button is usable"
        );

        request(&mut app, ShopItem::Repair);

        assert_eq!(souls(&app), 100 - REPAIR_BASE_PRICE);
        assert_eq!(
            app.world().resource::<Purchases>().bought(ShopItem::Repair),
            1
        );
    }

    #[test]
    fn a_castle_at_full_health_cant_be_repaired() {
        let mut app = app();
        spawn_castle_with_health(&mut app, crate::tiers::CASTLE.health);
        set_souls(&mut app, 100);
        app.update();
        assert!(
            button_text(&mut app, ShopItem::Repair).1,
            "the button is disabled"
        );

        request(&mut app, ShopItem::Repair);

        assert_eq!(souls(&app), 100, "no souls spent");
    }

    #[test]
    fn each_tier_can_be_bought_once_until_the_last() {
        let mut app = app_at(Tier::RitualCircle);
        set_souls(&mut app, 10_000);
        for tier in &Tier::ALL[1..] {
            if let Some(boss) = tier.definition().boss {
                let before = app.world().resource::<CurrentTier>().0;
                app.update();
                let (text, disabled) = button_text(&mut app, ShopItem::NextTier);
                assert!(disabled && text.contains("beat"), "{text}");
                request(&mut app, ShopItem::NextTier);
                wait_for_tier(&mut app);
                assert_eq!(app.world().resource::<CurrentTier>().0, before);
                app.world_mut().resource_mut::<DefeatedBosses>().add(boss);
            }
            app.update();
            let before = souls(&app);
            let (text, disabled) = button_text(&mut app, ShopItem::NextTier);
            let definition = tier.definition();
            assert_eq!(
                text,
                format!("{}: {} souls", definition.name, definition.price)
            );
            assert!(!disabled);

            request(&mut app, ShopItem::NextTier);
            // A second click while the castle moves up is ignored.
            request(&mut app, ShopItem::NextTier);
            wait_for_tier(&mut app);

            assert_eq!(app.world().resource::<CurrentTier>().0, *tier);
            assert_eq!(souls(&app), before - definition.price);
        }

        let before = souls(&app);
        request(&mut app, ShopItem::NextTier);
        app.update();
        assert_eq!(souls(&app), before, "nothing left to buy");
        let hidden = app
            .world_mut()
            .query::<(&ShopButton, &Node)>()
            .iter(app.world())
            .find(|(button, _)| button.0 == ShopItem::NextTier)
            .map(|(_, node)| node.display);
        assert_eq!(hidden, Some(Display::None));
    }

    #[test]
    fn locked_items_cant_be_bought_until_their_tier_is_reached() {
        let mut app = app_at(Tier::RitualCircle);
        set_souls(&mut app, 1000);
        app.update();
        let locked: [(ShopItem, &str); 4] = [
            (
                UnitKind::DeathKnight.into(),
                "[4] Death knight\nneeds Castle",
            ),
            (
                UnitKind::SkeletonArcher.into(),
                "[2] Skeleton archer\nneeds Fortified circle",
            ),
            (
                Upgrade::SkeletonArcherDamage.into(),
                "Damage: needs\nFortified circle",
            ),
            (Upgrade::CastleThorns.into(), "Thorns: needs\nKeep"),
        ];
        for (item, label) in locked {
            assert_eq!(button_text(&mut app, item), (label.to_string(), true));
            request(&mut app, item);
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit2);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        assert_eq!(souls(&app), 1000);
        assert_eq!(count::<With<SkeletonArcher>>(&mut app), 0);

        app.insert_resource(CurrentTier(Tier::FortifiedCircle));
        app.update();
        assert!(!button_text(&mut app, UnitKind::SkeletonArcher).1);
        assert!(button_text(&mut app, Upgrade::CastleThorns).1);
        request(&mut app, UnitKind::SkeletonArcher);
        assert_eq!(count::<With<SkeletonArcher>>(&mut app), 1);

        app.insert_resource(CurrentTier(Tier::Keep));
        app.update();
        assert!(!button_text(&mut app, Upgrade::CastleThorns).1);
    }

    #[test]
    fn a_new_run_locks_everything_again() {
        let mut app = app_at(Tier::RitualCircle);
        app.insert_resource(CurrentTier(Tier::Castle));
        app.update();

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        set_souls(&mut app, 1000);
        app.update();
        assert!(button_text(&mut app, UnitKind::SkeletonArcher).1);
        assert!(button_text(&mut app, Upgrade::CastleThorns).1);
    }

    #[test]
    fn the_fortified_circle_needs_the_slime_king_to_be_defeated() {
        let mut app = app_at(Tier::RitualCircle);
        set_souls(&mut app, 1000);
        app.update();
        let (label, disabled) = button_text(&mut app, ShopItem::NextTier);
        assert_eq!(label, "Fortified circle: beat\nthe Slime King");
        assert!(disabled);
        request(&mut app, ShopItem::NextTier);
        assert_eq!(app.world().resource::<CurrentTier>().0, Tier::RitualCircle);
        assert_eq!(souls(&app), 1000);

        app.world_mut()
            .resource_mut::<DefeatedBosses>()
            .add(MonsterKind::SlimeKing);
        app.update();
        assert!(!button_text(&mut app, ShopItem::NextTier).1);
        request(&mut app, ShopItem::NextTier);
        wait_for_tier(&mut app);
        assert_eq!(
            app.world().resource::<CurrentTier>().0,
            Tier::FortifiedCircle
        );
    }

    #[test]
    fn the_castle_only_has_room_for_so_many_archers() {
        let mut app = app_at(Tier::FortifiedCircle);
        let archers = |app: &mut App| count::<With<SkeletonArcher>>(app);
        let spots = Tier::FortifiedCircle.definition().archer_spots;
        set_souls(&mut app, 1000);
        app.update();
        assert_eq!(
            button_text(&mut app, UnitKind::SkeletonArcher),
            (format!("[2] Skeleton archer 0/{spots}\n5 souls"), false)
        );

        // Even all at once.
        for _ in 0..spots + 3 {
            app.world_mut()
                .write_message(Purchase(UnitKind::SkeletonArcher.into()));
        }
        app.update();
        app.update();
        assert_eq!(archers(&mut app), spots as usize);
        assert_eq!(
            button_text(&mut app, UnitKind::SkeletonArcher),
            (
                format!("[2] Skeleton archer {spots}/{spots}\nno room"),
                true
            )
        );
        let before = souls(&app);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit2);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        assert_eq!(archers(&mut app), spots as usize);
        assert_eq!(souls(&app), before);

        app.insert_resource(CurrentTier(Tier::Keep));
        app.update();
        assert!(!button_text(&mut app, UnitKind::SkeletonArcher).1);
        request(&mut app, UnitKind::SkeletonArcher);
        assert_eq!(archers(&mut app), spots as usize + 1);

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }
        set_souls(&mut app, 1000);
        app.update();
        let (label, disabled) = button_text(&mut app, UnitKind::SkeletonArcher);
        assert!(
            label.contains(&format!("0/{spots}")) && !disabled,
            "{label}"
        );
    }

    #[test]
    fn the_castle_sells_corner_towers_until_there_are_four() {
        let visible = |app: &mut App| {
            app.world_mut()
                .query::<(&ShopButton, &Node)>()
                .iter(app.world())
                .any(|(button, node)| {
                    button.0 == ShopItem::CornerTower && node.display == Display::Flex
                })
        };
        let towers = |app: &App| {
            app.world()
                .resource::<Purchases>()
                .bought(ShopItem::CornerTower)
        };
        let mut app = app_at(Tier::Keep);
        set_souls(&mut app, 100_000);
        request(&mut app, ShopItem::CornerTower);
        assert_eq!(towers(&app), 0);
        assert!(!visible(&mut app), "only the castle has corner towers");

        app.insert_resource(CurrentTier(Tier::Castle));
        app.update();
        assert!(visible(&mut app));
        for bought in 1..=MAX_CORNER_TOWERS {
            request(&mut app, ShopItem::CornerTower);
            app.update();
            let spots = Tier::Castle.definition().archer_spots + bought * CORNER_TOWER_SPOTS;
            let (label, _) = button_text(&mut app, UnitKind::SkeletonArcher);
            assert!(label.contains(&format!("0/{spots}")), "{label}");
        }
        assert!(!visible(&mut app));
        request(&mut app, ShopItem::CornerTower);
        assert_eq!(towers(&app), MAX_CORNER_TOWERS);

        // There's room for everyone, and every tower gets its archers.
        for _ in 0..30 {
            app.world_mut()
                .write_message(Purchase(UnitKind::SkeletonArcher.into()));
        }
        app.update();
        let archers: Vec<Post> = app
            .world_mut()
            .query::<&SkeletonArcher>()
            .iter(app.world())
            .map(|archer| archer.post)
            .collect();
        assert_eq!(archers.len(), 13);
        for tower in 0..MAX_CORNER_TOWERS {
            assert!(archers.contains(&Post::CornerTower(tower)));
        }
    }
}
