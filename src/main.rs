mod bound;
mod bullet;
mod loading;
mod map;
mod player;
mod wall;
mod menu;
mod enemy;
mod score;
mod game_over;
mod network;

use avian2d::{PhysicsPlugins, prelude::{ Gravity}};
use bevy::prelude::*;

use crate::{
    bound::ConfineBoundPlugin, bullet::BulletPlugin, enemy::EnemyPlugin, game_over::GameOverPlugin, loading::LoadingPlugin, map::MapPlugin, menu::MenuPlugin, player::PlayerPlugin, score::ScorePlugin,
    network::FullNetworkPlugin
};

fn main() {
    // 从环境变量获取值
    dotenv::dotenv().unwrap();

    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        // 添加物理引擎
        .add_plugins(PhysicsPlugins::default().with_length_unit(100.0))
        // 设置重力为0，因为这是2D游戏
        .insert_resource(Gravity(Vec2::ZERO))
        .add_plugins(bevy_egui::EguiPlugin::default())
        .add_plugins(ConfineBoundPlugin)
        // 加载资源插件
        .add_plugins(LoadingPlugin)
        // 加载菜单插件
        .add_plugins(MenuPlugin)
        .add_plugins(MapPlugin)
        .add_plugins(PlayerPlugin)
        .add_plugins(EnemyPlugin)
        .add_plugins(BulletPlugin)
        .add_plugins(ScorePlugin)
        .add_plugins(GameOverPlugin)
        .add_plugins(FullNetworkPlugin)
        .run();
}
