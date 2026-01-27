use bevy::prelude::*;

use crate::loading::{FontAssets, GameState};
use crate::network::resources::{DiscoveryState, NetworkRole, DiscoverySocket, TankType, NetworkGamePhase};
use crate::network::socket::GameSocket;
use crate::network::protocol::{DISCOVERY_PORT, GAME_PORT, NetworkPacket};
use uuid::Uuid;
use std::net::UdpSocket;

pub struct LobbyUiPlugin;

impl Plugin for LobbyUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DiscoveryState>()
           .init_resource::<TankType>()
           .init_resource::<NetworkGamePhase>()
           .add_systems(OnEnter(GameState::Lobby), setup_lobby_ui)
           .add_systems(Update, (
               update_server_list,
               handle_lobby_buttons,
               update_tank_select_ui,
           ).run_if(in_state(GameState::Lobby)))
           .add_systems(OnExit(GameState::Lobby), cleanup_lobby)
           // Host UI in Game
           .add_systems(OnEnter(GameState::InGame), setup_host_ui.run_if(is_host))
           .add_systems(Update, handle_host_ui.run_if(in_state(GameState::InGame).and(is_host)))
           .add_systems(OnExit(GameState::InGame), cleanup_host_ui);
    }
}

fn is_host(role: Res<NetworkRole>) -> bool { *role == NetworkRole::Server }

#[derive(Component)]
struct LobbyUiRoot;

#[derive(Component)]
pub struct HostUiRoot;

#[derive(Component)]
enum LobbyButton {
    HostGame,
    JoinGame(Uuid),
    Refresh,
    Back,
    SelectTank(TankType),
    StartGame,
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

        // Tank Selection
        parent.spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(20.0),
                align_items: AlignItems::Center,
                margin: UiRect::bottom(Val::Px(20.0)),
                ..Default::default()
            },
        )).with_children(|row| {
             row.spawn((
                Text::new("选择坦克: "),
                TextFont {
                    font: font_assets.pingfang.clone(),
                    font_size: 24.0,
                    ..Default::default()
                },
                TextColor(Color::WHITE),
             ));
             
             for (tank_type, label) in [
                 (TankType::US, "美国 (默认)"), 
                 (TankType::French, "法国"), 
                 (TankType::British, "英国")
             ] {
                 row.spawn((
                    Button,
                    Node {
                        padding: UiRect::all(Val::Px(10.0)),
                        ..Default::default()
                    },
                    BackgroundColor(button_bg),
                    LobbyButton::SelectTank(tank_type),
                 )).with_child((
                    Text::new(label),
                    TextFont {
                        font: font_assets.pingfang.clone(),
                        font_size: 20.0,
                        ..Default::default()
                    },
                    TextColor(Color::WHITE),
                 ));
             }
        });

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

// 更新服务器显示列表
fn update_server_list(
    mut commands: Commands,
    discovery: Res<DiscoveryState>,
    container_q: Query<(Entity, Option<&Children>), With<ServerListContainer>>,
    font_assets: Res<FontAssets>,
    mut last_count: Local<usize>,
) {
    // 如果服务器数量没有变化，则不用更新 UI
    if discovery.found_servers.len() == *last_count {
        return;
    }
    *last_count = discovery.found_servers.len();

    // 获取列表容器
    if let Some((container, children)) = container_q.iter().next() {
        // 清理旧的子元素
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child.clone()).despawn(); 
            }
        }
        
        // 重新生成新的服务器条目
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

// 获取坦克选择按钮颜色
fn get_tank_color(is_selected: bool) -> Color {
    if is_selected {
        Color::srgb(0.2, 0.8, 0.2) // 选中为亮绿色
    } else {
        Color::srgb(0.3, 0.3, 0.3) // 未选中为深灰色
    }
}

// 更新坦克选择高亮
fn update_tank_select_ui(
    selected_tank: Res<TankType>,
    mut query: Query<(&LobbyButton, &mut BackgroundColor), With<Button>>,
) {
    for (btn, mut bg) in query.iter_mut() {
        if let LobbyButton::SelectTank(t) = btn {
            bg.0 = get_tank_color(*t == *selected_tank);
        }
    }
}

// 处理大厅按钮点击
fn handle_lobby_buttons(
    mut commands: Commands,
    mut interaction_query: Query<
        (&Interaction, &LobbyButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
    mut role: ResMut<NetworkRole>,
    mut discovery: ResMut<DiscoveryState>,
    mut selected_tank: ResMut<TankType>, 
    mut game_phase: ResMut<NetworkGamePhase>,
) {
    for (interaction, action) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match action {
                LobbyButton::SelectTank(t) => {
                    *selected_tank = *t;
                    info!("选择了坦克: {:?}", t);
                },
                LobbyButton::HostGame => {
                    *role = NetworkRole::Server;
                    *game_phase = NetworkGamePhase::Waiting; // 初始为等待状态
                    
                    // 绑定游戏端口
                    if let Ok(socket) = GameSocket::new(GAME_PORT) { 
                        commands.insert_resource(socket);
                    } else {
                         error!("无法绑定游戏端口 {}", GAME_PORT);
                    }
                    
                    // 绑定广播端口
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
                        // 客户端只有进入游戏后才应该停止搜索？或者可以继续搜索但没必要
                        // 这里我们移除发现 socket
                        commands.remove_resource::<DiscoverySocket>();
                        next_state.set(GameState::InGame);
                    }
                },
                LobbyButton::Refresh => {
                    *role = NetworkRole::Client;
                    discovery.found_servers.clear();
                    // 重新绑定随机端口来作为发现客户端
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
                },
                _ => {}
            }
        }
    }
}

// 设置游戏内房主 UI (开始按钮)
fn setup_host_ui(mut commands: Commands, font_assets: Res<FontAssets>, phase: Res<NetworkGamePhase>) {
    // 只有在等待阶段显示
    if *phase != NetworkGamePhase::Waiting { return; }

    commands.spawn((
        Node {
             position_type: PositionType::Absolute,
             top: Val::Px(10.0),
             right: Val::Px(10.0),
             padding: UiRect::all(Val::Px(10.0)),
             ..Default::default()
        },
        HostUiRoot,
    )).with_child((
         Button,
         Node {
             padding: UiRect::all(Val::Px(15.0)),
             ..Default::default()
         },
         BackgroundColor(Color::srgb(0.2, 0.8, 0.2)),
         LobbyButton::StartGame,
    )).with_child((
        Text::new("开始游戏"),
        TextFont {
            font: font_assets.pingfang.clone(),
            font_size: 24.0,
            ..Default::default()
        },
        TextColor(Color::WHITE),
    ));
}

// 处理房主 UI 操作
fn handle_host_ui(
    mut commands: Commands,
    mut interaction_query: Query<
        (&Interaction, &LobbyButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut game_phase: ResMut<NetworkGamePhase>,
    host_ui_root: Query<Entity, With<HostUiRoot>>,
) {
    for (interaction, action) in interaction_query.iter_mut() {
         if *interaction == Interaction::Pressed {
             if let LobbyButton::StartGame = action {
                 *game_phase = NetworkGamePhase::Playing;
                 
                 // 清理房主 UI
                 // 我们也可以在其他地方监听 phase 变化来清理，但这里处理最直接。
                 // 注意：如果在 server_receive_system 也处理了，这里可能重复清理，但 Command 不怕重复。
                 for e in host_ui_root.iter() {
                     commands.entity(e).despawn();
                 }
                 info!("房主已开始游戏！");
             }
         }
    }
}

// 清理房主 UI (离开游戏时)
fn cleanup_host_ui(mut commands: Commands, root: Query<Entity, With<HostUiRoot>>) {
    for e in root.iter() {
        commands.entity(e).despawn();
    }
}

// 清理大厅 UI
fn cleanup_lobby(mut commands: Commands, root: Query<Entity, With<LobbyUiRoot>>) {
    if let Some(e) = root.iter().next() {
        commands.entity(e).despawn();
    }
}

#[derive(Resource)]
pub struct TargetServer {
    pub addr: std::net::SocketAddr,
}
