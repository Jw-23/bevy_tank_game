use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const DISCOVERY_PORT: u16 = 47890;
pub const GAME_PORT: u16 = 47891;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum NetworkPacket {
    // 发现协议
    DiscoveryPing { client_id: Uuid },
    DiscoveryPong { server_name: String, server_id: Uuid },
    
    // 游戏协议
    JoinRequest { client_id: Uuid },
    JoinAck { server_id: Uuid },
    StartGame,
    
    // 客户端 -> 服务器
    PlayerInput {
        client_id: Uuid,
        move_axis: [f32; 2], // x, y
        rotation: [f32; 4], // x, y, z, w
        shoot: bool,
        tank_type: u8,
    },
    
    // 服务器 -> 客户端
    WorldState {
        players: Vec<NetPlayerState>,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetPlayerState {
    pub id: Uuid,
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
    pub tank_type: u8,
}
