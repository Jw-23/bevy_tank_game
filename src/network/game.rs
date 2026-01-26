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

pub struct NetworkGamePlugin;

impl Plugin for NetworkGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RemotePlayers>()
           .add_systems(Update, (
               server_receive_system.run_if(in_state(GameState::InGame).and(is_host)),
               server_broadcast_system.run_if(in_state(GameState::InGame).and(is_host)),
               client_receive_system.run_if(in_state(GameState::InGame).and(is_client)),
               sync_local_input_to_server.run_if(in_state(GameState::InGame).and(is_client)),
           ));
    }
}

fn is_host(role: Res<NetworkRole>) -> bool { *role == NetworkRole::Server }
fn is_client(role: Res<NetworkRole>) -> bool { *role == NetworkRole::Client }

// Server: Receive Inputs
fn server_receive_system(
    mut commands: Commands,
    socket: Res<GameSocket>,
    mut remote_players: ResMut<RemotePlayers>,
    mut player_query: Query<(&mut Transform, &RemotePlayerComponent)>, 
    images: Res<ImageAssets>,
) {
    let mut buf = [0u8; 1024];
    loop {
        match socket.socket.recv_from(&mut buf) {
            Ok((len, src_addr)) => {
                if let Ok(packet) = bincode::deserialize::<NetworkPacket>(&buf[..len]) {
                    if let NetworkPacket::PlayerInput { client_id, move_axis, rotation, .. } = packet {
                        if let Some(info) = remote_players.map.get_mut(&client_id) {
                            // Update Address in case it changed (NAT etc)
                            info.addr = src_addr;
                            
                            if let Ok((mut transform, _)) = player_query.get_mut(info.entity) {
                                transform.rotation = Quat::from_array(rotation);
                                transform.translation.x += move_axis[0] * 2.0; // Speed 2.0 hack
                                transform.translation.y += move_axis[1] * 2.0;
                            }
                        } else {
                            info!("New Player Joined: {}", client_id);
                            let new_player = commands.spawn((
                                Sprite {
                                    image: images.tank.clone(),
                                    custom_size: Some(Vec2::new(32., 32.)),
                                    color: Color::srgb(0.5, 0.5, 1.0),
                                    ..Default::default()
                                },
                                Transform::from_xyz(0., 0., 0.1),
                                RemotePlayerComponent { id: client_id },
                            )).id();
                            remote_players.map.insert(client_id, RemotePlayerInfo {
                                entity: new_player,
                                addr: src_addr,
                            });
                        }
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => break,
        }
    }
}

// Server: Broadcast World State
fn server_broadcast_system(
    socket: Res<GameSocket>,
    remote_players: Res<RemotePlayers>,
    player_query: Query<(&Transform, &RemotePlayerComponent)>, 
    local_player: Query<(&Transform, &Player)>, 
    local_id: Res<LocalPlayerId>,
) {
    let mut states = Vec::new();
    
    // Host State
    if let Some((t, _)) = local_player.iter().next() {
         states.push(NetPlayerState {
             id: local_id.0,
             translation: t.translation.to_array(),
             rotation: t.rotation.to_array(),
         });
    }
    
    // Remote States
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

// Client: Receive World State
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
                                     // Lerp? Direct set for MVP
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
                                 // Client doesn't need to know remote Addr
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

// Client: Send Input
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
    
    let rotation;
    if let Some(t) = query.iter().next() {
        rotation = t.rotation.to_array();
    } else {
        rotation = [0.0, 0.0, 0.0, 1.0];
    }
    
    if move_axis != [0.0; 2] || true { // Always send for keepalive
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
