use avian2d::prelude::{
    Collider, CollisionEventsEnabled, CollisionLayers, Friction, LinearDamping, LinearVelocity,
    LockedAxes, RigidBody,
};
use bevy::prelude::*;

use crate::{
    bound::KeepInWindow,
    bullet::BulletEmission,
    loading::{GameLayer, ImageAssets, MainCamera, INIT_STATE},
};
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(INIT_STATE, spawn_palyer)
            .add_systems(Update, rotate_tank_to_cursor)
            .add_systems(Update, move_tank)
            .add_systems(Update, emit_bullet);
    }
}
// 坦克标签
#[derive(Debug, Component)]
pub struct Tank {
    pub speed: f32,
    pub size: Vec2,
}
impl Default for Tank {
    fn default() -> Self {
        Self {
            speed: 1.,
            size: Vec2::new(32., 32.),
        }
    }
}

fn spawn_palyer(mut commands: Commands, images: Res<ImageAssets>) {
    let tank = Tank::default();
    commands.spawn((
        Sprite {
            image: images.tank.clone(),
            custom_size: Some(tank.size),
            color: Color::WHITE,
            ..default()
        },
        // 显式设置位置
        Transform::from_xyz(0., 0., 0.),
        Collider::rectangle(tank.size.x, tank.size.y),
        RigidBody::Dynamic,
        // 阻尼设为0
        LinearDamping(0.0),
        // 摩擦力设为 0，防止蹭墙时减速
        Friction::new(0.0),
        LockedAxes::ROTATION_LOCKED,
        tank,
        KeepInWindow,
        CollisionLayers::new(
            GameLayer::Player,
            [
                GameLayer::Enemy,
                GameLayer::Wall,
                GameLayer::Water,
                GameLayer::EnemyBullet,
            ],
        ),
        CollisionEventsEnabled,
    ));
}

fn rotate_tank_to_cursor(
    // 需要拿到窗口来获取光标位置
    q_window: Query<&Window>,
    // 需要拿到摄像机来进行坐标转换 (GlobalTransform 用于获取摄像机位置)
    q_camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    // 坦克的 Transform
    mut q_tank: Query<(&mut Transform, &Tank)>,
) {
    trace!("更新坦克坐标");
    let window = q_window.single().unwrap();
    let (camera, camera_transform) = q_camera.single().unwrap();

    // 1. 获取鼠标在屏幕上的位置
    if let Some(world_position) = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(camera_transform, cursor).ok())
    {
        // world_position 就是鼠标在游戏世界里的 XY 坐标

        for (mut tank_transform, tank) in q_tank.iter_mut() {
            let diff = world_position - tank_transform.translation.xy();
            if !world_position.abs_diff_eq(tank_transform.translation.truncate(), tank.size.x) {
                let angle = diff.to_angle();

                tank_transform.rotation =
                    Quat::from_rotation_z(angle - std::f32::consts::FRAC_PI_2);
            }
        }
    }
}
fn move_tank(
    input: Res<ButtonInput<KeyCode>>,
    // 注意：查询的是 &mut LinearVelocity，而不是 Transform
    mut query: Query<(&mut LinearVelocity, &mut Transform, &Tank)>,
) {
    for (mut velocity, mut transform, tank) in query.iter_mut() {
        let formard = (transform.rotation * Vec3::Y).normalize();
        if input.pressed(KeyCode::KeyW) {
            transform.translation += formard * tank.speed;
            velocity.0 = formard.truncate() * tank.speed;
        } else {
            // 核心：没有输入时，强制归零
            velocity.0 = Vec2::ZERO;
        }
    }
}

// 发射子弹系统

fn emit_bullet(
    mut commands: Commands,
    key_code: Res<ButtonInput<MouseButton>>,
    tank: Single<(&Transform, &Tank)>,
) {
    let (transform, tank) = tank.into_inner();
    let forward = transform.rotation * Vec3::Y.normalize();
    let bullet_start = transform.translation + forward * tank.size.y;
    if key_code.just_pressed(MouseButton::Left) {
        commands.trigger(BulletEmission {
            rotation: transform.rotation,
            center: bullet_start,
            size: Some(Vec2::new(10., 30.)),
            layer: GameLayer::PlayerBullet,
            speed: tank.speed * 2.,
        });
    }
}
