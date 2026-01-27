use bevy::prelude::*;
use std::collections::HashMap;
use bincode;
use std::net::SocketAddr;
use crate::loading::{GameState, ImageAssets};
use crate::network::protocol::{NetworkPacket, NetPlayerState};
use crate::network::resources::{NetworkRole, LocalPlayerId, TankType, NetworkGamePhase};
use crate::network::socket::GameSocket;
use crate::network::lobby_ui::{TargetServer, HostUiRoot};
use crate::player::Player;

struct RemotePlayerInfo {
    entity: Entity,
    addr: SocketAddr,
    tank_type: u8,
}

#[derive(Resource, Default)]
pub struct RemotePlayers {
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
    pub tank_type: u8,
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
    phase: ResMut<NetworkGamePhase>,
    mut commands: Commands,
    host_ui: Query<Entity, With<HostUiRoot>>,
) {
    let mut buf = [0u8; 1024];
    loop {
        match socket.socket.recv_from(&mut buf) {
            Ok((len, src_addr)) => {
                if let Ok(packet) = bincode::deserialize::<NetworkPacket>(&buf[..len]) {
                    match packet {
                        NetworkPacket::PlayerInput { client_id, move_axis, rotation, tank_type, .. } => {
                            events.write(ServerInputEvent {
                                client_id,
                                move_axis,
                                rotation,
                                src_addr,
                                tank_type,
                            });
                        },
                        _ => {}
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => break,
        }
    }
    
    // Check if phase changed to Playing (by UI), if so broadcast start?
    // Handled in broadcast system maybe or here.
    if phase.is_changed() && *phase == NetworkGamePhase::Playing {
        // Cleaning up UI here as well to be safe
        for e in host_ui.iter() {
            commands.entity(e).despawn();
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
             info!("新玩家加入: {}", event.client_id);
             
             let tank_image = match event.tank_type {
                 1 => images.tank_french.clone(),
                 2 => images.tank_british.clone(),
                 _ => images.tank.clone(),
             };

             let new_player = commands.spawn((
                Sprite {
                    image: tank_image,
                    custom_size: Some(Vec2::new(32., 32.)),
                    color: Color::srgb(0.5, 0.5, 1.0),
                    ..Default::default()
                },
                Transform::from_xyz(0., 0., 0.1),
                GlobalTransform::default(),
                Visibility::default(),
                RemotePlayerComponent { id: event.client_id },
            )).id();
            
            // 为远程玩家添加血条
            commands.spawn((
                Sprite {
                    color: Color::srgb(1.0, 0.0, 0.0), // 敌人（远程玩家）显示为红色血条
                    custom_size: Some(Vec2::new(40.0, 5.0)),
                    ..default()
                },
                Transform::from_xyz(0., 0., 10.),
                crate::player::HealthBar {
                    entity: new_player,
                    offset: Vec2::new(-20.0, 35.0),
                    max_width: 40.0,
                },
            ));

            remote_players.map.insert(event.client_id, RemotePlayerInfo {
                entity: new_player,
                addr: event.src_addr,
                tank_type: event.tank_type,
            });
        }
        
        // 处理移动逻辑
        if let Some(info) = remote_players.map.get_mut(&event.client_id) {
            info.addr = event.src_addr;
            info.tank_type = event.tank_type; // 更新坦克类型以防万一
            if let Ok((mut transform, _)) = player_query.get_mut(info.entity) {
                transform.rotation = Quat::from_array(event.rotation);
                // 简单的位置同步，这里假设输入是权威的，实际应该由服务器校验
                transform.translation.x += event.move_axis[0] * 2.0; 
                transform.translation.y += event.move_axis[1] * 2.0;
            }
        } 
    }
}

// 服务器：广播世界状态
fn server_broadcast_system(
    socket: Res<GameSocket>,
    remote_players: ResMut<RemotePlayers>, // 获取 RemotePlayers 资源
    player_query: Query<(&Transform, &RemotePlayerComponent)>, 
    local_player: Query<(&Transform, &Player)>, 
    local_id: Res<LocalPlayerId>,
    phase: Res<NetworkGamePhase>,
    local_tank_type: Res<TankType>,
) {
    let mut states = Vec::new();
    
    // 主机状态
    if let Ok((t, _)) = local_player.single() {
         let type_packet = match *local_tank_type {
             TankType::US => 0,
             TankType::French => 1,
             TankType::British => 2,
         };
         states.push(NetPlayerState {
             id: local_id.0,
             translation: t.translation.to_array(),
             rotation: t.rotation.to_array(),
             tank_type: type_packet,
         });
    }
    
    // 远程玩家状态
    for (t, rp) in player_query.iter() {
        // 需要从 RemotePlayerInfo 获取坦克类型
        // 这种方式效率一般 (O(N))，但 N 很小所以没问题。
        let t_type = if let Some(info) = remote_players.map.get(&rp.id) {
            info.tank_type
        } else {
            0
        };

        states.push(NetPlayerState {
            id: rp.id,
            translation: t.translation.to_array(),
            rotation: t.rotation.to_array(),
            tank_type: t_type, 
        });
    }
    
    // 广播世界状态
    let world_packet = NetworkPacket::WorldState { players: states };
    if let Ok(bytes) = bincode::serialize(&world_packet) {
        for info in remote_players.map.values() {
            let _ = socket.socket.send_to(&bytes, info.addr);
        }
    }

    // 如果处于游戏进行中阶段，持续广播 StartGame 指令，确保所有客户端收到
    if *phase == NetworkGamePhase::Playing {
         let start_packet = NetworkPacket::StartGame;
         if let Ok(bytes) = bincode::serialize(&start_packet) {
              for info in remote_players.map.values() {
                   let _ = socket.socket.send_to(&bytes, info.addr);
              }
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
    mut phase: ResMut<NetworkGamePhase>,
) {
    let mut buf = [0u8; 4096];
    loop {
        match socket.socket.recv_from(&mut buf) {
            Ok((len, _)) => {
                if let Ok(packet) = bincode::deserialize::<NetworkPacket>(&buf[..len]) {
                     match packet {
                         NetworkPacket::StartGame => {
                             if *phase != NetworkGamePhase::Playing {
                                 info!("收到房主开始游戏指令!");
                                 *phase = NetworkGamePhase::Playing;
                             }
                         },
                         NetworkPacket::WorldState { players } => {
                             for p_state in players {
                                 if p_state.id == player_id.0 { continue; }
                                 
                                 if let Some(info) = remote_players.map.get(&p_state.id) {
                                     // 更新信息
                                     if let Ok(mut t) = transforms.get_mut(info.entity) {
                                         t.translation = Vec3::from_array(p_state.translation);
                                         t.rotation = Quat::from_array(p_state.rotation);
                                     }
                                 } else {
                                     let tank_image = match p_state.tank_type {
                                         1 => images.tank_french.clone(),
                                         2 => images.tank_british.clone(),
                                         _ => images.tank.clone(),
                                     };

                                     let new_entity = commands.spawn((
                                         Sprite {
                                             image: tank_image,
                                             custom_size: Some(Vec2::new(32., 32.)),
                                             color: Color::srgb(0.5, 1.0, 0.5),
                                             ..Default::default()
                                         },
                                         Transform::from_translation(Vec3::from_array(p_state.translation)),
                                         GlobalTransform::default(),
                                         Visibility::default(),
                                         RemotePlayerComponent { id: p_state.id },
                                     )).id();
                                     
                                     // 添加血条
                                     commands.spawn((
                                        Sprite {
                                            color: Color::srgb(1.0, 0.0, 0.0), 
                                            custom_size: Some(Vec2::new(40.0, 5.0)),
                                            ..default()
                                        },
                                        Transform::from_xyz(0., 0., 10.),
                                        crate::player::HealthBar {
                                            entity: new_entity,
                                            offset: Vec2::new(-20.0, 35.0),
                                            max_width: 40.0,
                                        },
                                    ));

                                     remote_players.map.insert(p_state.id, RemotePlayerInfo {
                                         entity: new_entity,
                                         addr: "0.0.0.0:0".parse().unwrap(), 
                                         tank_type: p_state.tank_type,
                                     });
                                 }
                             }
                        },
                         _ => {}
                     }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => break,
        }
    }
}

fn sync_local_input_to_server(
    socket: Res<GameSocket>,
    target: Res<TargetServer>,
    player_id: Res<LocalPlayerId>,
    input: Res<ButtonInput<KeyCode>>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    transform: Query<&Transform, With<Player>>,
    mut last_time: Local<f64>,
    time: Res<Time>,
    tank_type: Res<TankType>,
) {
    // 限制发送频率 (当前约 30Hz)
    if time.elapsed_secs_f64() - *last_time < 0.03 { 
        return;
    }
    *last_time = time.elapsed_secs_f64();

    let Ok(t) = transform.single() else { return; };
    
    let mut move_axis = [0.0; 2];
    if input.pressed(KeyCode::KeyW) {
        let forward = (t.rotation * Vec3::Y).truncate();
        move_axis = forward.to_array();
    }
    
    // 转换坦克类型为 u8
    let type_packet = match *tank_type {
        TankType::US => 0,
        TankType::French => 1,
        TankType::British => 2,
    };

    let packet = NetworkPacket::PlayerInput {
        client_id: player_id.0,
        move_axis,
        rotation: t.rotation.to_array(),
        shoot: mouse_input.just_pressed(MouseButton::Left),
        tank_type: type_packet,
    };
    
    if let Ok(bytes) = bincode::serialize(&packet) {
        let _ = socket.socket.send_to(&bytes, target.addr);
    }
}
