use bevy::{
    color::Color,
    ecs::{
        observer::On,
        system::{Commands, Res, ResMut},
    },
    picking::events::{Click, Pointer},
    state::{
        state::{NextState, OnEnter},
        state_scoped::DespawnOnExit,
    },
    text::{TextColor, TextFont},
    ui::{
        widget::{Button, Text},
        AlignItems, BackgroundColor, BorderRadius, FlexDirection, JustifyContent, Node, Val,
    },
};
use bevy::prelude::*;

use crate::{
    loading::{FontAssets, GameState},
    score::Score,
};

pub struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::GameOver), setup_game_over_menu);
    }
}

fn setup_game_over_menu(
    mut commands: Commands,
    font_assets: Res<FontAssets>,
    score: Res<Score>,
) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(20.0),
                ..Default::default()
            },
            BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
            DespawnOnExit(GameState::GameOver),
        ))
        .with_children(|parent| {
            // 标题
            parent.spawn((
                Text::new("游戏结束"),
                TextFont {
                    font_size: 60.0,
                    font: font_assets.pingfang.clone(),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));

            // 得分
            parent.spawn((
                Text::new(format!("得分: {}", score.value)),
                TextFont {
                    font_size: 40.0,
                    font: font_assets.pingfang.clone(),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));

            // 再来一局按钮
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..Default::default()
                    },
                    BackgroundColor(Color::srgb(0.3, 0.5, 0.3)),
                    BorderRadius::all(Val::Px(10.0)),
                ))
                .with_child((
                    Text::new("再来一局"),
                    TextFont {
                        font_size: 30.0,
                        font: font_assets.pingfang.clone(),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ))
                .observe(
                    |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                        next_state.set(GameState::InGame);
                    },
                );

            // 回到主菜单按钮
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..Default::default()
                    },
                    BackgroundColor(Color::srgb(0.3, 0.3, 0.5)),
                    BorderRadius::all(Val::Px(10.0)),
                ))
                .with_child((
                    Text::new("回到主菜单"),
                    TextFont {
                        font_size: 30.0,
                        font: font_assets.pingfang.clone(),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ))
                .observe(
                    |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                        next_state.set(GameState::Menu);
                    },
                );
        });
}
