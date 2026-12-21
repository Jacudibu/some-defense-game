//! The shop (see `docs/gdd/economy.md`): buttons at the bottom of the screen buy defenders
//! at any time. Every purchase makes the next unit of the same kind more expensive.
//!
//! Buttons and keyboard shortcuts both send a [`Purchase`] message, and a single system
//! decides whether the player can afford it.

use std::collections::HashMap;

use bevy::{
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::{Activate, Button},
};
use rand::RngExt;

use crate::{
    GameState, GameSystems,
    archers::random_archer,
    collectors::collector,
    configure_game_systems,
    gold::Gold,
    knights::{GATE_COUNT, gate_position, knight},
    random::GameRng,
};

/// How steeply prices rise: the price of the n-th unit of a kind is its base price times
/// n to this power. 1 would be linear. This is a placeholder until we tune it in play.
pub const PRICE_GROWTH: f32 = 1.3;

const BUTTON_COLOR: Color = Color::srgb(0.20, 0.20, 0.25);
const DISABLED_BUTTON_COLOR: Color = Color::srgb(0.12, 0.12, 0.12);
const TEXT_COLOR: Color = Color::srgb(0.92, 0.92, 0.92);
const DISABLED_TEXT_COLOR: Color = Color::srgb(0.45, 0.45, 0.45);

/// A kind of defender the player can buy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Knight,
    Archer,
    Collector,
}

impl UnitKind {
    pub const ALL: [UnitKind; 3] = [UnitKind::Knight, UnitKind::Archer, UnitKind::Collector];

    pub fn name(self) -> &'static str {
        match self {
            UnitKind::Knight => "Knight",
            UnitKind::Archer => "Archer",
            UnitKind::Collector => "Collector",
        }
    }

    /// The price of the first unit of this kind.
    pub fn base_price(self) -> u32 {
        match self {
            UnitKind::Knight => 3,
            UnitKind::Archer => 5,
            UnitKind::Collector => 6,
        }
    }

    /// The key that buys this kind. The number keys sit right above WASD.
    pub fn key(self) -> KeyCode {
        match self {
            UnitKind::Knight => KeyCode::Digit1,
            UnitKind::Archer => KeyCode::Digit2,
            UnitKind::Collector => KeyCode::Digit3,
        }
    }

    fn key_label(self) -> &'static str {
        match self {
            UnitKind::Knight => "1",
            UnitKind::Archer => "2",
            UnitKind::Collector => "3",
        }
    }
}

/// The price of the next unit of `kind`, when `bought` of them have been bought already.
pub fn price(kind: UnitKind, bought: u32) -> u32 {
    (kind.base_price() as f32 * ((bought + 1) as f32).powf(PRICE_GROWTH)).round() as u32
}

/// How many units of each kind were bought this run.
#[derive(Resource, Debug, Default)]
pub struct Purchases(HashMap<UnitKind, u32>);

impl Purchases {
    pub fn bought(&self, kind: UnitKind) -> u32 {
        self.0.get(&kind).copied().unwrap_or(0)
    }

    /// The price of the next unit of `kind`.
    pub fn price(&self, kind: UnitKind) -> u32 {
        price(kind, self.bought(kind))
    }
}

/// The player wants to buy a unit. It's only bought if they can afford it.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Purchase(pub UnitKind);

/// A shop button and the kind of unit it buys.
#[derive(Component, Debug)]
pub struct ShopButton(pub UnitKind);

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_message::<Purchase>()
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
            purchases.write(Purchase(kind));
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

/// Buys every requested unit the player can afford, and places it at the castle.
fn buy(
    mut commands: Commands,
    mut requests: MessageReader<Purchase>,
    mut gold: ResMut<Gold>,
    mut purchases: ResMut<Purchases>,
    mut rng: ResMut<GameRng>,
) {
    for Purchase(kind) in requests.read().copied() {
        let price = purchases.price(kind);
        if gold.0 < price {
            continue;
        }
        gold.0 -= price;
        *purchases.0.entry(kind).or_default() += 1;
        match kind {
            UnitKind::Knight => {
                let gate = rng.random_range(0..GATE_COUNT);
                commands.spawn(knight(gate_position(gate)));
            }
            UnitKind::Archer => {
                commands.spawn(random_archer(&mut rng));
            }
            UnitKind::Collector => {
                let gate = rng.random_range(0..GATE_COUNT);
                commands.spawn(collector(gate_position(gate)));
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
                column_gap: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|shop| {
            for kind in UnitKind::ALL {
                shop.spawn((
                    Name::new(format!("{} button", kind.name())),
                    Button,
                    ShopButton(kind),
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(BUTTON_COLOR),
                ))
                .with_child((Text::new(""), TextColor(TEXT_COLOR)));
            }
        });
}

/// Shows each button's current price, and disables the buttons the player can't afford.
fn update_shop_buttons(
    mut commands: Commands,
    gold: Res<Gold>,
    purchases: Res<Purchases>,
    mut buttons: Query<(
        Entity,
        &ShopButton,
        &Children,
        &mut BackgroundColor,
        Has<InteractionDisabled>,
    )>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    if !gold.is_changed() && !purchases.is_changed() {
        return;
    }
    for (button, shop_button, children, mut background, disabled) in &mut buttons {
        let kind = shop_button.0;
        let price = purchases.price(kind);
        let affordable = gold.0 >= price;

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
                text.0 = format!("[{}] {}: {} gold", kind.key_label(), kind.name(), price);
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
        archers::Archer, game_over::GameOverPlugin, gold::GoldPlugin, knights::Knight,
        waves::WavesPlugin,
    };

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(9))
            .add_plugins((MinimalPlugins, GoldPlugin, ShopPlugin))
            .init_resource::<ButtonInput<KeyCode>>();
        app.update();
        app
    }

    fn set_gold(app: &mut App, gold: u32) {
        app.world_mut().resource_mut::<Gold>().0 = gold;
    }

    fn gold(app: &App) -> u32 {
        app.world().resource::<Gold>().0
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), F>()
            .iter(app.world())
            .count()
    }

    fn request(app: &mut App, kind: UnitKind) {
        app.world_mut().write_message(Purchase(kind));
        app.update();
    }

    fn button_text(app: &mut App, kind: UnitKind) -> (String, bool) {
        let (children, disabled) = app
            .world_mut()
            .query::<(&ShopButton, &Children, Has<InteractionDisabled>)>()
            .iter(app.world())
            .find(|(button, ..)| button.0 == kind)
            .map(|(_, children, disabled)| (children.to_vec(), disabled))
            .unwrap();
        let text = app.world().get::<Text>(children[0]).unwrap().0.clone();
        (text, disabled)
    }

    #[test]
    fn prices_rise_a_bit_faster_than_linearly() {
        for kind in UnitKind::ALL {
            assert_eq!(price(kind, 0), kind.base_price());
            for bought in 0..20 {
                assert!(price(kind, bought + 1) > price(kind, bought));
            }
            // Linear prices would make the 10th unit cost 10 times the base price.
            assert!(price(kind, 9) > 10 * kind.base_price());
            assert!(price(kind, 9) < 30 * kind.base_price());
        }
    }

    #[test]
    fn buying_deducts_gold_spawns_the_unit_and_raises_its_price() {
        let mut app = app();
        set_gold(&mut app, 100);

        for kind in UnitKind::ALL {
            request(&mut app, kind);
        }

        let spent: u32 = UnitKind::ALL.iter().map(|kind| kind.base_price()).sum();
        assert_eq!(gold(&app), 100 - spent);
        assert_eq!(count::<With<Knight>>(&mut app), 1);
        assert_eq!(count::<With<Archer>>(&mut app), 1);
        assert_eq!(count::<With<crate::collectors::Collector>>(&mut app), 1);
        let purchases = app.world().resource::<Purchases>();
        assert_eq!(
            purchases.price(UnitKind::Knight),
            price(UnitKind::Knight, 1)
        );
        assert!(purchases.price(UnitKind::Knight) > UnitKind::Knight.base_price());
    }

    #[test]
    fn a_purchase_without_enough_gold_does_nothing() {
        let mut app = app();
        set_gold(&mut app, UnitKind::Knight.base_price() - 1);

        request(&mut app, UnitKind::Knight);

        assert_eq!(gold(&app), UnitKind::Knight.base_price() - 1);
        assert_eq!(count::<With<Knight>>(&mut app), 0);
        assert_eq!(
            app.world().resource::<Purchases>().bought(UnitKind::Knight),
            0
        );
    }

    #[test]
    fn number_keys_buy_units() {
        let mut app = app();
        set_gold(&mut app, 100);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit1);
        app.update();

        assert_eq!(count::<With<Knight>>(&mut app), 1);
    }

    #[test]
    fn buttons_show_prices_and_are_disabled_when_unaffordable() {
        let mut app = app();

        set_gold(&mut app, 0);
        app.update();
        let (text, disabled) = button_text(&mut app, UnitKind::Knight);
        assert_eq!(text, "[1] Knight: 3 gold");
        assert!(disabled);

        set_gold(&mut app, UnitKind::Knight.base_price());
        app.update();
        let (_, disabled) = button_text(&mut app, UnitKind::Knight);
        assert!(!disabled);
        let (_, archer_disabled) = button_text(&mut app, UnitKind::Archer);
        assert!(archer_disabled, "the archer costs more");
    }

    #[test]
    fn a_new_run_resets_prices() {
        let mut app = app();
        app.add_plugins((WavesPlugin, GameOverPlugin));
        set_gold(&mut app, 100);
        request(&mut app, UnitKind::Knight);

        for state in [GameState::GameOver, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        assert_eq!(
            app.world().resource::<Purchases>().price(UnitKind::Knight),
            UnitKind::Knight.base_price()
        );
        assert_eq!(count::<With<Knight>>(&mut app), 0, "bought units are gone");
    }
}
