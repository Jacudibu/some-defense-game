//! A bar at the top of the screen that shows the next waves approaching (see
//! `docs/gdd/progression.md`). Each wave is a marker that moves left, and starts when it
//! reaches the left end. Waves with a boss have a bigger marker, and a longer gap behind them.

use bevy::prelude::*;

use crate::{
    GameSystems, configure_game_systems,
    waves::{WAVE_INTERVAL, Waves},
};

/// How many waves the bar has room for, unless there's a longer break between them.
pub const SHOWN_WAVES: u32 = 3;
const BAR_WIDTH: f32 = 300.0;
const BAR_HEIGHT: f32 = 6.0;
/// The middle of the bar, in pixels from the top of the screen.
const BAR_MIDDLE: f32 = 23.0;
const MARKER_SIZE: f32 = 20.0;
const BOSS_MARKER_SIZE: f32 = 28.0;
const MARKER_COLOR: Color = Color::srgb(0.20, 0.42, 0.22);
const BOSS_MARKER_COLOR: Color = Color::srgb(0.72, 0.48, 0.10);

/// The marker of an upcoming wave. Number 1 is the next wave, 2 the one after it, and so on.
#[derive(Component, Debug, Clone, Copy)]
pub struct WaveMarker(pub u32);

pub struct WaveBarPlugin;

impl Plugin for WaveBarPlugin {
    fn build(&self, app: &mut App) {
        configure_game_systems(app);
        app.init_resource::<Waves>()
            .add_systems(Startup, spawn_wave_bar)
            .add_systems(Update, move_markers.in_set(GameSystems::Feedback));
    }
}

fn spawn_wave_bar(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Wave bar"),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(BAR_MIDDLE - BAR_HEIGHT / 2.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-BAR_WIDTH / 2.0)),
                width: Val::Px(BAR_WIDTH),
                height: Val::Px(BAR_HEIGHT),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        ))
        .with_children(|bar| {
            bar.spawn((
                Name::new("Wave bar end"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-2.0),
                    top: Val::Px((BAR_HEIGHT - MARKER_SIZE) / 2.0),
                    width: Val::Px(4.0),
                    height: Val::Px(MARKER_SIZE),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
            // The next wave is spawned last, so it's in front of the others.
            for ahead in (1..=SHOWN_WAVES).rev() {
                bar.spawn((
                    Name::new("Wave marker"),
                    WaveMarker(ahead),
                    Node {
                        position_type: PositionType::Absolute,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(MARKER_COLOR),
                    children![(Text::new(""), TextFont::from_font_size(12.0))],
                ));
            }
        });
}

/// How far along the bar the wave `ahead` waves from now is, from 0 on the left to 1. Waves
/// beyond that aren't on the bar yet.
fn marker_position(waves: &Waves, ahead: u32) -> f32 {
    waves
        .time_until(ahead)
        .div_duration_f32(WAVE_INTERVAL * SHOWN_WAVES)
}

fn move_markers(
    waves: Res<Waves>,
    mut markers: Query<(&WaveMarker, &mut Node, &mut BackgroundColor, &Children)>,
    mut texts: Query<&mut Text>,
) {
    for (marker, mut node, mut color, children) in &mut markers {
        let wave = waves.number + marker.0;
        let boss = waves.bosses(wave).next().is_some();
        let (size, marker_color) = if boss {
            (BOSS_MARKER_SIZE, BOSS_MARKER_COLOR)
        } else {
            (MARKER_SIZE, MARKER_COLOR)
        };
        let position = marker_position(&waves, marker.0);
        node.display = if position <= 1.0 {
            Display::Flex
        } else {
            Display::None
        };
        node.left = Val::Percent(position * 100.0);
        node.margin = UiRect::left(Val::Px(-size / 2.0));
        node.top = Val::Px((BAR_HEIGHT - size) / 2.0);
        node.width = Val::Px(size);
        node.height = Val::Px(size);
        color.set_if_neq(BackgroundColor(marker_color));
        for child in children {
            if let Ok(mut text) = texts.get_mut(*child) {
                text.set_if_neq(Text::new(wave.to_string()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        monster_kinds::MonsterKind,
        random::GameRng,
        waves::{BOSS_BREAK, WavesPlugin},
    };
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    const FRAME: Duration = Duration::from_millis(100);

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(GameRng::seeded(7))
            .add_plugins((MinimalPlugins, WavesPlugin, WaveBarPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app.update();
        app
    }

    /// The wave number, position in percent and width of each marker, the next wave first.
    fn markers(app: &mut App) -> Vec<(String, f32, f32)> {
        let mut markers: Vec<_> = app
            .world_mut()
            .query::<(&WaveMarker, &Node, &Children)>()
            .iter(app.world())
            .map(|(marker, node, children)| {
                let (Val::Percent(left), Val::Px(width)) = (node.left, node.width) else {
                    panic!("unexpected units");
                };
                let text = app.world().get::<Text>(children[0]).unwrap().0.clone();
                (marker.0, (text, left, width))
            })
            .collect();
        markers.sort_by_key(|(ahead, _)| *ahead);
        markers.into_iter().map(|(_, marker)| marker).collect()
    }

    #[test]
    fn waves_move_left_and_start_when_they_reach_the_end() {
        let mut app = app();
        let mut last = markers(&mut app);
        assert_eq!(last.len(), SHOWN_WAVES as usize);
        assert_eq!(last[0].0, "2", "the first wave has already started");

        for _ in 0..WAVE_INTERVAL.div_duration_f32(FRAME) as u32 * 2 {
            let wave = app.world().resource::<Waves>().number;
            app.update();
            let now = markers(&mut app);
            let step = 100.0 / SHOWN_WAVES as f32 * FRAME.div_duration_f32(WAVE_INTERVAL);
            if app.world().resource::<Waves>().number == wave {
                for (before, after) in last.iter().zip(&now) {
                    assert!((before.1 - after.1 - step).abs() < 1e-2);
                }
            } else {
                assert!(last[0].1 <= step + 1e-2, "it was at the left end");
                // The others move up without a jump.
                for (before, after) in last[1..].iter().zip(&now) {
                    assert_eq!(before.0, after.0);
                    assert!((before.1 - after.1 - step).abs() < 1e-2);
                }
            }
            last = now;
        }
        assert_eq!(app.world().resource::<Waves>().number, 3);
    }

    #[test]
    fn the_slime_kings_wave_stands_out() {
        let mut app = app();
        let wave = MonsterKind::SlimeKing.definition().first_wave;
        app.world_mut().resource_mut::<Waves>().number = wave - 2;
        app.update();
        let markers = markers(&mut app);
        assert_eq!(markers[1].0, wave.to_string());
        assert_eq!(markers[1].2, BOSS_MARKER_SIZE);
        assert_eq!(markers[0].2, MARKER_SIZE);
    }

    #[test]
    fn the_break_after_the_slime_king_shows_on_the_bar() {
        let mut app = app();
        let king = MonsterKind::SlimeKing.definition().first_wave;
        let shown = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Node, With<WaveMarker>>()
                .iter(app.world())
                .filter(|node| node.display != Display::None)
                .count()
        };
        app.world_mut().resource_mut::<Waves>().number = king - 1;
        app.update();
        let gap = |markers: &[(String, f32, f32)]| markers[1].1 - markers[0].1;
        let expected = BOSS_BREAK.div_duration_f32(WAVE_INTERVAL * SHOWN_WAVES) * 100.0;
        assert!((gap(&markers(&mut app)) - expected).abs() < 1e-2);
        assert_eq!(
            shown(&mut app),
            1,
            "the wave after him isn't on the bar yet"
        );

        while app.world().resource::<Waves>().number < king {
            app.update();
        }
        app.update();
        assert_eq!(shown(&mut app), 1, "now it is");
        assert_eq!(markers(&mut app)[0].0, (king + 1).to_string());
    }

    #[test]
    fn the_mayor_shows_up_three_waves_ahead() {
        let mut app = app();
        app.insert_resource(crate::tiers::CurrentTier(
            crate::tiers::Tier::FortifiedCircle,
        ));
        // The fence was built in wave 10.
        app.insert_resource(Waves::at(15, &[0, 10]));
        app.update();
        let markers = markers(&mut app);
        assert_eq!(markers[2].0, "18");
        assert_eq!(markers[2].2, BOSS_MARKER_SIZE);
        assert_eq!(markers[1].2, MARKER_SIZE);
    }
}
