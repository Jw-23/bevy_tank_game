use bevy::{
    app::{AppExit, Plugin},
    color::Color,
    ecs::{
        message::MessageWriter,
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

use crate::loading::{FontAssets, GameState};

pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(GameState::Menu), setup_main_menu);
    }
}

fn setup_main_menu(mut commands: Commands, font_assets: Res<FontAssets>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,         // 垂直居中
                justify_content: JustifyContent::Center, // 水平居中
                flex_direction: FlexDirection::Column,   // 按钮垂直排列
                row_gap: Val::Px(20.0),                  // 按钮间距
                ..Default::default()
            },
            BackgroundColor(Color::srgb(0.2, 0.2, 0.2)), // 深灰色背景
            // 核心魔法：标记这个实体（及其子实体）只在 MainMenu 状态下存在
            // 离开 MainMenu 时，它们会被自动清除！
            DespawnOnExit(GameState::Menu),
        ))
        .with_children(|parent| {
            // --- 标题 ---
            parent.spawn((
                Text::new("坦克大战"),
                TextFont {
                    font_size: 60.0,
                    font: font_assets.pingfang.clone(),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ));

            // --- "开始游戏" 按钮 ---
            parent
                .spawn((
                    Button, // 标记为按钮，使其可交互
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
                    Text::new("开始游戏"),
                    TextFont {
                        font_size: 30.0,
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ))
                // 核心魔法：Observer (观察者)
                // 直接在这里定义点击行为，不需要要在 Update 中写 query
                .observe(
                    |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                        println!("Start Game clicked!");
                        next_state.set(GameState::InGame);
                    },
                );
            // 生成推出按钮
            // --- 多人游戏 按钮 ---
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
                    Text::new("多人联机"),
                    TextFont {
                        font_size: 30.0,
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ))
                .observe(
                    |_trigger: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>| {
                        next_state.set(GameState::Lobby);
                    },
                );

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
                    BackgroundColor(Color::srgb(0.5, 0.3, 0.3)),
                    BorderRadius::all(Val::Px(10.0)),
                ))
                .with_child((
                    Text::new("退出"),
                    TextFont {
                        font_size: 30.0,
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                ))
                // 点击退出
                .observe(
                    |_trigger: On<Pointer<Click>>, mut app_exit: MessageWriter<AppExit>| {
                        println!("Quit clicked!");
                        app_exit.write(AppExit::Success);
                    },
                );
        });
}
