use std::net::UdpSocket;
use bevy::prelude::*;
use std::io;

#[derive(Resource)]
pub struct GameSocket {
    pub socket: UdpSocket,
}

impl GameSocket {
    pub fn new(port: u16) -> io::Result<Self> {
        let socket = UdpSocket::bind(format!("0.0.0.0:{}", port))?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket })
    }
    
    // 绑定到任意端口（客户端用）
    pub fn bind_any() -> io::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket })
    }
}
