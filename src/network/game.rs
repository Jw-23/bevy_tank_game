use bevy::prelude::*;
use std::collections::HashMap;
use bincode;
use std::net::SocketAddr;
use crate::loading::{GameState, ImageAssets};
use crate::network::protocol::{NetworkPacket, NetPlayerState};
use crate::network::resources::{NetworkRole, LocalPlayerId};
use crate::network::socket::GameSocket;
use crate::network::lobby_ui::TargetServer;
use crate::player::Player;

struct RemotePlayerInfo {
    entity: Entity,
    addr: SocketAddr,
}

#[derive(Resource, Default)]
struct RemotePlayers {
    map: HashMap<uuid::Uuid, RemotePlayerInfo>,
}

#[derive(Component)]
struct RemotePlayerComponent {
    id: uuid::Uuid,
}

// 在此 Bevy 版本中，Event 也是 Message。
// 我们派生 Event 和 Message。
#[derive(Message)] 
pub struct ServerInputEvent {
    pub client_id: uuid::Uuid,
    pub move_axis: [f32; 2],
    pub rotation: [f32; 4],
    pub src_addr: SocketAddr,
}

pub struct NetworkGamePlugin;

impl Plugin for NetworkGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RemotePlayers>()
           .add_message::<ServerInputEvent>()
           .add_systems(Update, (
               server_receive_system.run_if(in_state(GameState::InGame).and(is_host)),
               server_process_input_system.run_if(in_state(GameState::InGame).and(is_host)),
               server_broadcast_system.run_if(in_state(GameState::InGame).and(is_host)),
               client_receive_system.run_if(in_state(GameState::InGame).and(is_client)),
               sync_local_input_to_server.run_if(in_state(GameState::InGame).and(is_client)),
           ));
    }
}

fn is_host(role: Res<NetworkRole>) -> bool { *role == NetworkRole::Server }
fn is_client(role: Res<NetworkRole>) -> bool { *role == NetworkRole::Client }

// 服务器：接收输入 -> 发送事件
fn server_receive_system(
    socket: Res<GameSocket>,
    mut events: MessageWriter<ServerInputEvent>,
) {
    let mut buf = [0u8; 1024];
    loop {
        match socket.socket.recv_from(&mut buf) {
            Ok((len, src_addr)) => {
                if let Ok(packet) = bincode::deserialize::<NetworkPacket>(&buf[..len]) {
                    if let NetworkPacket::PlayerInput { client_id, move_axis, rotation, .. } = packet {
                        events.write(ServerInputEvent {
                            client_id,
                            move_axis,
                            rotation,
                            src_addr,
                        });
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => break,
        }
    }
}

// 服务器：处理事件 -> 更新世界
fn server_process_input_system(
    mut events: MessageReader<ServerInputEvent>,
    mut commands: Commands,
    mut remote_players: ResMut<RemotePlayers>,
    mut player_query: Query<(&mut Transform, &RemotePlayerComponent)>,
    images: Res<ImageAssets>,
) {
    for event in events.read() {
        // 处理新玩家加入逻辑
        if !remote_players.map.contains_key(&event.client_id) {
             info!("New Player Joined: {}", event.client_id);
             let new_player = commands.spawn((
                Sprite {
                    image: images.tank.clone(),
                    custom_size: Some(Vec2::new(32., 32.)),
                    color: Color::srgb(0.5, 0.5, 1.0),
                    ..Default::default()
                },
                Transform::from_xyz(0., 0., 0.1),
                RemotePlayerComponent { id: event.client_id },
            )).id();
            remote_players.map.insert(event.client_id, RemotePlayerInfo {
                entity: new_player,
                addr: event.src_addr,
            });
        }
        
        // 处理移动逻辑
        if let Some(info) = remote_players.map.get_mut(&event.client_id) {
            info.addr = event.src_addr;
            if let Ok((mut transform, _)) = player_query.get_mut(info.entity) {
                transform.rotation = Quat::from_array(event.rotation);
                transform.translation.x += event.move_axis[0] * 2.0; 
                transform.translation.y += event.move_axis[1] * 2.0;
            }
        } 
    }
}

// 服务器：广播世界状态
fn server_broadcast_system(
    socket: Res<GameSocket>,
    remote_players: Res<RemotePlayers>,
    player_query: Query<(&Transform, &RemotePlayerComponent)>, 
    local_player: Query<(&Transform, &Player)>, 
    local_id: Res<LocalPlayerId>,
) {
    let mut states = Vec::new();
    
    // 主机状态：使用 returning Result 的 single()
    if let Ok((t, _)) = local_player.single() {
         states.push(NetPlayerState {
             id: local_id.0,
             translation: t.translation.to_array(),
             rotation: t.rotation.to_array(),
         });
    }
    
    // 远程玩家状态
    for (t, rp) in player_query.iter() {
        states.push(NetPlayerState {
            id: rp.id,
            translation: t.translation.to_array(),
            rotation: t.rotation.to_array(),
        });
    }
    
    let world_packet = NetworkPacket::WorldState { players: states };
    if let Ok(bytes) = bincode::serialize(&world_packet) {
        for info in remote_players.map.values() {
            let _ = socket.socket.send_to(&bytes, info.addr);
        }
    }
}

// 客户端：接收世界状态
fn client_receive_system(
    mut commands: Commands,
    socket: Res<GameSocket>,
    mut remote_players: ResMut<RemotePlayers>, 
    mut transforms: Query<&mut Transform>, 
    player_id: Res<LocalPlayerId>,
    images: Res<ImageAssets>,
) {
    let mut buf = [0u8; 4096];
    loop {
        match socket.socket.recv_from(&mut buf) {
            Ok((len, _)) => {
                if let Ok(packet) = bincode::deserialize::<NetworkPacket>(&buf[..len]) {
                     if let NetworkPacket::WorldState { players } = packet {
                         for p_state in players {
                             if p_state.id == player_id.0 { continue; }
                             
                             if let Some(info) = remote_players.map.get(&p_state.id) {
                                 if let Ok(mut t) = transforms.get_mut(info.entity) {
                                     // 插值？暂时直接设置
                                     t.translation = Vec3::from_array(p_state.translation);
                                     t.rotation = Quat::from_array(p_state.rotation);
                                 }
                             } else {
                                 let new_entity = commands.spawn((
                                     Sprite {
                                         image: images.tank.clone(),
                                         custom_size: Some(Vec2::new(32., 32.)),
                                         color: Color::srgb(0.5, 1.0, 0.5),
                                         ..Default::default()
                                     },
                                     Transform::from_translation(Vec3::from_array(p_state.translation)),
                                     RemotePlayerComponent { id: p_state.id },
                                 )).id();
                                 // 客户端不需要知道远程地址
                                 remote_players.map.insert(p_state.id, RemotePlayerInfo {
                                     entity: new_entity,
                                     addr: "0.0.0.0:0".parse().unwrap(), 
                                 });
                             }
                         }
                     }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => break,
        }
    }
}

// 客户端：发送输入
fn sync_local_input_to_server(
    socket: Res<GameSocket>,
    target: Res<TargetServer>,
    local_id: Res<LocalPlayerId>,
    input: Res<ButtonInput<KeyCode>>,
    query: Query<&Transform, With<Player>>,
) {
    let mut move_axis = [0.0; 2];
    if input.pressed(KeyCode::KeyW) { move_axis[1] += 1.0; }
    if input.pressed(KeyCode::KeyS) { move_axis[1] -= 1.0; }
    if input.pressed(KeyCode::KeyA) { move_axis[0] -= 1.0; }
    if input.pressed(KeyCode::KeyD) { move_axis[0] += 1.0; }
    
    // 在 Result 检查中使用 single()
    let rotation;
    if let Ok(t) = query.single() {
        rotation = t.rotation.to_array();
    } else {
        rotation = [0.0, 0.0, 0.0, 1.0];
    }
    
    // 始终发送以保持更新
    if true { 
        let packet = NetworkPacket::PlayerInput {
            client_id: local_id.0,
            move_axis,
            rotation,
            shoot: false,
        };
        
        if let Ok(bytes) = bincode::serialize(&packet) {
            let _ = socket.socket.send_to(&bytes, target.addr);
        }
    }
}
