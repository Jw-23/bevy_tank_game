use avian2d::prelude::{
    Collider, CollisionEventsEnabled, CollisionLayers, Friction, LinearDamping, LinearVelocity,
    LockedAxes, RigidBody,
};
use bevy::{prelude::*, state::state_scoped::DespawnOnExit};

use crate::{
    bound::KeepInWindow,
    bullet::BulletEmission,
    loading::{GameLayer, GameState, ImageAssets, MainCamera, INIT_STATE},
    network::resources::TankType,
};
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(INIT_STATE, spawn_palyer)
            .add_systems(Update, rotate_tank_to_cursor)
            .add_systems(Update, move_tank)
            .add_systems(Update, emit_bullet)
            .add_systems(Update, update_health_bar);
    }
}
// 坦克标签
#[derive(Debug, Component)]
pub struct Player {
    pub speed: f32,
    pub size: Vec2,
    pub health: usize,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            speed: 1.,
            size: Vec2::new(32., 32.),
            health: 5,
        }
    }
}

fn spawn_palyer(mut commands: Commands, images: Res<ImageAssets>, tank_type: Option<Res<TankType>>) {
    let tank_image = if let Some(t) = tank_type {
        match *t {
            TankType::French => images.tank_french.clone(),
            TankType::British => images.tank_british.clone(),
            _ => images.tank.clone(),
        }
    } else {
        images.tank.clone()
    };

    let tank = Player::default();
    let player_entity = commands
        .spawn((
            Sprite {
                image: tank_image,
                custom_size: Some(tank.size),
                color: Color::WHITE,
                ..default()
            },
            // 显式设置位置
            Transform::from_xyz(0., 0., 0.1),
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
            DespawnOnExit(GameState::InGame),
        ))
        .id();

    commands.spawn((
        Sprite {
            color: Color::srgb(0.0, 1.0, 0.0),
            custom_size: Some(Vec2::new(40.0, 5.0)),
            ..default()
        },
        Transform::from_xyz(0., 0., 10.),
        HealthBar {
            entity: player_entity,
            offset: Vec2::new(-20.0, 35.0),
            max_width: 40.0,
        },
        DespawnOnExit(GameState::InGame),
    ));
}

fn rotate_tank_to_cursor(
    // 需要拿到窗口来获取光标位置
    q_window: Query<&Window>,
    // 需要拿到摄像机来进行坐标转换
    q_camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    // 坦克的 Transform
    mut q_tank: Query<(&mut Transform, &Player)>,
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
    mut query: Query<(&mut LinearVelocity, &mut Transform, &Player)>,
) {
    for (mut velocity, mut transform, tank) in query.iter_mut() {
        let formard = (transform.rotation * Vec3::Y).normalize();
        if input.pressed(KeyCode::KeyW) {
            transform.translation += formard * tank.speed;
            velocity.0 = formard.truncate() * tank.speed;
        } else {
            // 核心：没有输入时，强制归零w
            velocity.0 = Vec2::ZERO;
        }
    }
}

// 发射子弹系统

fn emit_bullet(
    mut commands: Commands,
    key_code: Res<ButtonInput<MouseButton>>,
    tank: Single<(&Transform, &Player)>,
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

#[derive(Component)]
pub struct HealthBar {
    pub entity: Entity,
    pub offset: Vec2,
    pub max_width: f32,
}

fn update_health_bar(
    mut commands: Commands,
    mut q_health_bar: Query<(Entity, &mut Transform, &mut Sprite, &HealthBar)>,
    q_player: Query<(&Transform, &Player), (With<Player>, Without<HealthBar>)>,
) {
    for (bar_entity, mut transform, mut sprite, bar) in q_health_bar.iter_mut() {
        if let Ok((player_transform, player)) = q_player.get(bar.entity) {
            let health_pct = (player.health as f32 / 5.0).max(0.0);
            let current_width = bar.max_width * health_pct;

            if let Some(size) = sprite.custom_size.as_mut() {
                size.x = current_width;
            }

            // Calculate position to align left
            // Left edge relative to player is bar.offset.x
            // Center relative to player is bar.offset.x + current_width / 2.0
            let center_offset_x = bar.offset.x + current_width / 2.0;
            let center_offset_y = bar.offset.y;

            transform.translation =
                player_transform.translation + Vec3::new(center_offset_x, center_offset_y, 10.0);
        } else {
            commands.entity(bar_entity).despawn();
        }
    }
}
