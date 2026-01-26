use bevy::prelude::*;

pub mod resources;
pub mod socket;
pub mod protocol;
pub mod discovery;
pub mod lobby_ui;
pub mod game;

pub struct FullNetworkPlugin;

impl Plugin for FullNetworkPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<resources::NetworkRole>()
            .init_resource::<resources::LocalPlayerId>()
            .add_plugins(discovery::DiscoveryPlugin)
            .add_plugins(lobby_ui::LobbyUiPlugin)
            .add_plugins(game::NetworkGamePlugin);
    }
}
