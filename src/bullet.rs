use avian2d::prelude::{
    Collider, CollisionLayers, Friction, LayerMask, LinearDamping, LinearVelocity, RigidBody,
};
use bevy::{
    app::Plugin,
    ecs::{
        component::Component,
        event::Event,
        observer::On,
        system::{Commands, Res},
    },
    math::{Quat, Vec2, Vec3},
    sprite::Sprite,
    transform::components::Transform,
};
use tracing::info;

use crate::{
    bound::DespawnOnOffScreen,
    loading::{GameLayer, ImageAssets},
};

#[derive(Clone, Component)]
struct Bullet;

pub struct BulletPlugin;
impl Plugin for BulletPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_observer(on_emit_bullet);
    }
}
#[derive(Event)]
pub struct BulletEmission {
    // 子弹发射方向
    pub rotation: Quat,
    // 子弹发射中心
    pub center: Vec3,
    //子弹大小
    pub size: Option<Vec2>,
    pub layer: GameLayer,
    pub speed: f32,
}

fn on_emit_bullet(emit: On<BulletEmission>, mut command: Commands, images: Res<ImageAssets>) {
    // info!("发射子弹事件被触发");
    let event = emit.event();
    let bullet_size = event.size.unwrap_or(Vec2::new(5., 20.));
    let mut filters = vec![GameLayer::Wall];
    if matches!(event.layer, GameLayer::PlayerBullet) {
        filters.push(GameLayer::Enemy);
    } else if matches!(event.layer, GameLayer::EnemyBullet) {
        filters.push(GameLayer::Player);
    }
    let mask = filters
        .into_iter()
        .fold(LayerMask::NONE, |acc, layer| acc | layer);
    let bullet = Bullet;
    let forward = event.rotation * Vec3::Y;
    command.spawn((
        Sprite {
            image: images.metal_bullet.clone(),
            custom_size: Some(bullet_size),
            ..Default::default()
        },
        Transform::from_xyz(event.center.x, event.center.y, 0.).with_rotation(event.rotation),
        bullet.clone(),
        RigidBody::Dynamic,
        LinearVelocity(forward.truncate() * event.speed * 60.),
        // 阻尼设为0
        LinearDamping(0.0),
        // 摩擦力设为 0，防止蹭墙时减速
        Friction::new(0.0),
        Collider::rectangle(bullet_size.x, bullet_size.y),
        DespawnOnOffScreen,
        CollisionLayers::new(event.layer, mask),
    ));
}

// fn bullet_fly(mut bullets: Query<(&mut Transform, &Bullet)>) {
//     bullets.iter_mut().for_each(|(mut transform, bullet)| {
//         let forword = transform.rotation * Vec3::Y.normalize();
//         transform.translation += forword * bullet.speed;
//     });
// }
