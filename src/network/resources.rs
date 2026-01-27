use bevy::prelude::*;
use uuid::Uuid;
use std::collections::HashMap;
use std::net::SocketAddr;

#[derive(Resource, Debug, PartialEq, Eq, Clone, Copy)]
pub enum NetworkRole {
    None,
    Server,
    Client,
}

impl Default for NetworkRole {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Resource, Default)]
pub struct DiscoveryState {
    pub found_servers: HashMap<Uuid, ServerInfo>,
    pub ping_timer: Timer,
}

#[derive(Debug, Clone)]
pub struct ServerInfo {
    pub name: String,
    pub addr: SocketAddr,
    pub last_seen: f64,
}

#[derive(Resource)]
pub struct LocalPlayerId(pub Uuid);

impl Default for LocalPlayerId {
    fn default() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Resource)]
pub struct DiscoverySocket(pub std::net::UdpSocket);

#[derive(Resource)]
pub struct TargetServer {
    pub addr: std::net::SocketAddr,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TankType {
    #[default]
    US,
    French,
    British,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NetworkGamePhase {
    #[default]
    None,
    Waiting,
    Playing,
}
