use bevy::{
    app::Plugin,
    ecs::system::{Commands, ResMut},
    state::state::{NextState, OnEnter},
};

use crate::loading::GameState;

pub struct MenuPlugin;
impl Plugin for MenuPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(GameState::Menu), setup_main_menu);
    }
}

fn setup_main_menu(mut commands: Commands, mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::InGame);
}
