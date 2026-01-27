use bevy::prelude::*;
use uuid::Uuid;

use bincode;

use crate::loading::GameState;
use crate::network::protocol::{NetworkPacket, DISCOVERY_PORT, GAME_PORT};
use crate::network::resources::{DiscoveryState, NetworkRole, LocalPlayerId, ServerInfo, DiscoverySocket};

pub struct DiscoveryPlugin;

impl Plugin for DiscoveryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DiscoveryState>()
           .add_systems(Update, (
               discovery_server_system.run_if((in_state(GameState::Lobby).or(in_state(GameState::InGame))).and(is_host)),
               discovery_client_system.run_if(in_state(GameState::Lobby).and(is_client)),
           ));
    }
}

fn is_host(role: Res<NetworkRole>) -> bool {
    *role == NetworkRole::Server
}

fn is_client(role: Res<NetworkRole>) -> bool {
    *role == NetworkRole::Client
}

// 主机：监听 Ping，回复 Pong
fn discovery_server_system(
    socket: Option<Res<DiscoverySocket>>,
    player_id: Res<LocalPlayerId>,
) {
    let Some(socket) = socket else { return; };
    
    let mut buf = [0u8; 1024];
    loop {
        match socket.0.recv_from(&mut buf) {
            Ok((len, src_addr)) => {
                if let Ok(packet) = bincode::deserialize::<NetworkPacket>(&buf[..len]) {
                    if let NetworkPacket::DiscoveryPing { .. } = packet {
                        // 回复 Pong
                        let response = NetworkPacket::DiscoveryPong {
                            server_name: format!("Game of {}", player_id.0.to_string().chars().take(4).collect::<String>()),
                            server_id: player_id.0,
                        };
                        
                        if let Ok(bytes) = bincode::serialize(&response) {
                            let _ = socket.0.send_to(&bytes, src_addr);
                        }
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => break,
        }
    }
}

// 客户端：发送 Ping，收集 Pong
fn discovery_client_system(
    time: Res<Time>,
    mut discovery: ResMut<DiscoveryState>,
    socket: Option<Res<DiscoverySocket>>,
) {
    let Some(socket) = socket else { return; };
    
    // 定时发送 Ping 广播
    discovery.ping_timer.tick(time.delta());
    if discovery.ping_timer.is_finished() {
        let ping = NetworkPacket::DiscoveryPing { client_id: Uuid::new_v4() }; 
        if let Ok(bytes) = bincode::serialize(&ping) {
            // 广播到局域网
            socket.0.set_broadcast(true).ok();
            let _ = socket.0.send_to(&bytes, format!("255.255.255.255:{}", DISCOVERY_PORT));
        }
    }

    // 接收回复
    let mut buf = [0u8; 1024];
    loop {
        match socket.0.recv_from(&mut buf) {
            Ok((len, src_addr)) => {
                if let Ok(packet) = bincode::deserialize::<NetworkPacket>(&buf[..len]) {
                    if let NetworkPacket::DiscoveryPong { server_name, server_id } = packet {
                        // 记录发现的服务器
                        // 修正: DiscoveryPong 来自发现端口，但游戏通信需要用游戏端口
                        let mut game_addr = src_addr;
                        game_addr.set_port(GAME_PORT);

                        discovery.found_servers.insert(server_id, ServerInfo {
                            name: server_name,
                            addr: game_addr, // 使用修正后的游戏端口地址
                            last_seen: time.elapsed_secs_f64(),
                        });
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(_) => break,
        }
    }
}
