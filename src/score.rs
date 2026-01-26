use bevy::prelude::*;

use crate::loading::GameState;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Score>()
            .add_systems(OnEnter(GameState::InGame), reset_score);
    }
}

#[derive(Resource, Default, Debug)]
pub struct Score {
    pub value: u32,
}

fn reset_score(mut score: ResMut<Score>) {
    score.value = 0;
}
