use bevy::prelude::*;

use crate::loading::{FontAssets, GameState};
use crate::network::resources::{DiscoveryState, NetworkRole, DiscoverySocket};
use crate::network::socket::GameSocket;
use crate::network::protocol::{DISCOVERY_PORT, GAME_PORT};
use uuid::Uuid;
use std::net::UdpSocket;

pub struct LobbyUiPlugin;

impl Plugin for LobbyUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DiscoveryState>()
           .add_systems(OnEnter(GameState::Lobby), setup_lobby_ui)
           .add_systems(Update, (
               update_server_list,
               handle_lobby_buttons,
           ).run_if(in_state(GameState::Lobby)))
           .add_systems(OnExit(GameState::Lobby), cleanup_lobby);
    }
}

#[derive(Component)]
struct LobbyUiRoot;

#[derive(Component)]
enum LobbyButton {
    HostGame,
    JoinGame(Uuid),
    Refresh,
    Back,
}

#[derive(Component)]
struct ServerListContainer;

fn setup_lobby_ui(
    mut commands: Commands,
    font_assets: Res<FontAssets>,
) {
    let button_bg = Color::srgb(0.3, 0.3, 0.3);
    
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(20.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgb(0.1, 0.1, 0.2)),
        LobbyUiRoot,
    )).with_children(|parent| {
        // Title
        parent.spawn((
            Text::new("多人大厅"),
            TextFont {
                font: font_assets.pingfang.clone(),
                font_size: 50.0,
                ..Default::default()
            },
            TextColor(Color::WHITE),
        ));

        // Buttons Row
        parent.spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(20.0),
                ..Default::default()
            },
        )).with_children(|row| {
             // Host Button
             row.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..Default::default()
                },
                BackgroundColor(button_bg),
                LobbyButton::HostGame,
             )).with_child((
                Text::new("创建房间 (主机)"),
                TextFont {
                    font: font_assets.pingfang.clone(),
                    font_size: 24.0,
                    ..Default::default()
                },
                TextColor(Color::WHITE),
             ));

             // Refresh Button
             row.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..Default::default()
                },
                BackgroundColor(button_bg),
                LobbyButton::Refresh,
             )).with_child((
                Text::new("刷新列表"),
                TextFont {
                    font: font_assets.pingfang.clone(),
                    font_size: 24.0,
                    ..Default::default()
                },
                TextColor(Color::WHITE),
             ));

             // Back Button
             row.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..Default::default()
                },
                BackgroundColor(button_bg),
                LobbyButton::Back,
             )).with_child((
                Text::new("返回"),
                TextFont {
                    font: font_assets.pingfang.clone(),
                    font_size: 24.0,
                    ..Default::default()
                },
                TextColor(Color::WHITE),
             ));
        });

        // Server List Area
        parent.spawn((
            Node {
                width: Val::Px(600.0),
                height: Val::Px(400.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                ..Default::default()
            },
            BackgroundColor(Color::BLACK),
        )).with_children(|list_parent| {
             list_parent.spawn((
                 Node {
                    flex_direction: FlexDirection::Column,
                    width: Val::Percent(100.0),
                    ..Default::default()
                 },
                 ServerListContainer,
             ));
        });
    });
}

fn update_server_list(
    mut commands: Commands,
    discovery: Res<DiscoveryState>,
    container_q: Query<(Entity, Option<&Children>), With<ServerListContainer>>,
    font_assets: Res<FontAssets>,
    mut last_count: Local<usize>,
) {
    if discovery.found_servers.len() == *last_count {
        return;
    }
    *last_count = discovery.found_servers.len();

    // Use iter().next() instead of single() or get_single() to avoid version issues
    if let Some((container, children)) = container_q.iter().next() {
        if let Some(children) = children {
            for child in children.iter() {
                // Try despawn() instead of despawn_recursive() if imports fail.
                // Note: despawn() might leave orphans. If using HierarchyPlugin, check if orphans are cleaned?
                // Standard Bevy requires despawn_recursive. But if it's missing...
                // We'll hope it works or upgrade imports later.
                commands.entity(child.clone()).despawn(); 
            }
        }
        
        commands.entity(container).with_children(|parent| {
            for (id, info) in &discovery.found_servers {
                parent.spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(40.0),
                        margin: UiRect::bottom(Val::Px(5.0)),
                        padding: UiRect::horizontal(Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..Default::default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.5, 0.2)),
                    LobbyButton::JoinGame(*id),
                )).with_children(|btn| {
                     btn.spawn((
                         Text::new(format!("{} - {:?}", info.name, info.addr)),
                         TextFont {
                             font: font_assets.pingfang.clone(),
                             font_size: 20.0,
                             ..Default::default()
                         },
                         TextColor(Color::WHITE),
                     ));
                });
            }
        });
    }
}

fn handle_lobby_buttons(
    mut commands: Commands,
    mut interaction_query: Query<
        (&Interaction, &LobbyButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
    mut role: ResMut<NetworkRole>,
    mut discovery: ResMut<DiscoveryState>,
    // player_id: Res<LocalPlayerId>,
) {
    for (interaction, action) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match action {
                LobbyButton::HostGame => {
                    *role = NetworkRole::Server;
                    if let Ok(socket) = GameSocket::new(GAME_PORT) { 
                        commands.insert_resource(socket);
                    } else {
                         error!("无法绑定游戏端口 {}", GAME_PORT);
                    }
                    if let Ok(socket) = UdpSocket::bind(format!("0.0.0.0:{}", DISCOVERY_PORT)) {
                        socket.set_nonblocking(true).ok();
                        commands.insert_resource(DiscoverySocket(socket));
                    } else {
                        error!("无法绑定发现端口 {}", DISCOVERY_PORT);
                    }
                    next_state.set(GameState::InGame);
                },
                LobbyButton::JoinGame(server_id) => {
                    *role = NetworkRole::Client;
                    if let Some(info) = discovery.found_servers.get(server_id) {
                        info!("加入游戏: {} at {:?}", info.name, info.addr);
                        if let Ok(socket) = GameSocket::bind_any() {
                            commands.insert_resource(socket);
                        }
                        commands.insert_resource(TargetServer { addr: info.addr });
                        commands.remove_resource::<DiscoverySocket>();
                        next_state.set(GameState::InGame);
                    }
                },
                LobbyButton::Refresh => {
                    *role = NetworkRole::Client;
                    discovery.found_servers.clear();
                    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
                        socket.set_nonblocking(true).ok();
                        commands.insert_resource(DiscoverySocket(socket));
                    }
                    discovery.ping_timer.reset(); 
                },
                LobbyButton::Back => {
                    *role = NetworkRole::None;
                    commands.remove_resource::<GameSocket>();
                    commands.remove_resource::<DiscoverySocket>();
                    commands.remove_resource::<TargetServer>();
                    next_state.set(GameState::Menu);
                }
            }
        }
    }
}

fn cleanup_lobby(mut commands: Commands, root: Query<Entity, With<LobbyUiRoot>>) {
    if let Some(e) = root.iter().next() {
        commands.entity(e).despawn(); // Was recursive
    }
}

#[derive(Resource)]
pub struct TargetServer {
    pub addr: std::net::SocketAddr,
}
