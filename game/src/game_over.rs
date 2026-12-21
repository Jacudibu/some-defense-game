//! The end of a run: when the castle falls, the game freezes and shows how far the player
//! got. Pressing R or Enter starts a new run.

use bevy::prelude::*;

use crate::{GameState, RunScoped, configure_game_systems, waves::Waves};

/// Marks the game over screen.
#[derive(Component)]
pub struct GameOverScreen;

pub struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.add_systems(OnEnter(GameState::Playing), clear_last_run)
            .add_systems(OnEnter(GameState::GameOver), show_game_over_screen)
            .add_systems(
                Update,
                restart_on_key_press.run_if(in_state(GameState::GameOver)),
            );
    }
}

/// Removes everything left over from the last run when a new one starts. Systems that set up
/// a new run on [`OnEnter`]`(GameState::Playing)` run after it.
pub fn clear_last_run(mut commands: Commands, entities: Query<Entity, With<RunScoped>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

fn show_game_over_screen(mut commands: Commands, waves: Res<Waves>) {
    commands
        .spawn((
            Name::new("Game over screen"),
            GameOverScreen,
            DespawnOnExit(GameState::GameOver),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        ))
        .with_children(|screen| {
            screen.spawn((
                Text::new("The castle has fallen"),
                TextFont::from_font_size(48.0),
            ));
            screen.spawn(Text::new(format!(
                "You held out until wave {}",
                waves.number
            )));
            screen.spawn(Text::new("Press R or Enter to play again"));
        });
}

fn restart_on_key_press(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.is_some_and(|keys| keys.any_just_pressed([KeyCode::KeyR, KeyCode::Enter])) {
        next_state.set(GameState::Playing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{random::GameRng, waves::WavesPlugin};

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(1)).add_plugins((
            MinimalPlugins,
            WavesPlugin,
            GameOverPlugin,
        ));
        app.update();
        app
    }

    fn set_state(app: &mut App, state: GameState) {
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(state);
        app.update();
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), F>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn the_game_over_screen_appears_and_goes_away_on_restart() {
        let mut app = app();

        set_state(&mut app, GameState::GameOver);
        assert_eq!(count::<With<GameOverScreen>>(&mut app), 1);

        set_state(&mut app, GameState::Playing);
        assert_eq!(count::<With<GameOverScreen>>(&mut app), 0);
    }

    #[test]
    fn a_new_run_clears_the_last_one() {
        let mut app = app();
        app.world_mut().spawn(RunScoped);
        app.world_mut().spawn(RunScoped);
        let kept = app.world_mut().spawn_empty().id();

        set_state(&mut app, GameState::GameOver);
        assert_eq!(
            count::<With<RunScoped>>(&mut app),
            2,
            "kept while game over"
        );

        set_state(&mut app, GameState::Playing);
        assert_eq!(count::<With<RunScoped>>(&mut app), 0);
        assert!(app.world().get_entity(kept).is_ok());
    }
}
