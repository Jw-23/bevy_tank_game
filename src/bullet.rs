use avian2d::prelude::{
    Collider, CollisionEventsEnabled, CollisionLayers, CollisionStart, Friction, LayerMask,
    LinearDamping, LinearVelocity, RigidBody,
};
use bevy::{
    app::{Plugin, Update},
    ecs::{
        component::{Component, Mutable},
        entity::Entity,
        event::Event,
        message::MessageReader,
        observer::On,
        query::With,
        system::{Commands, Query, Res, ResMut},
    },
    math::{Quat, Vec2, Vec3},
    sprite::Sprite,
    state::{state::NextState, state_scoped::DespawnOnExit},
    transform::components::Transform,
};
// use tracing::info;

use crate::{
    bound::DespawnOnOffScreen,
    enemy::Enemy,
    loading::{GameLayer, GameState, ImageAssets},
    player::Player,
    score::Score,
    wall::{Wall, WallProperty},
    network::resources::NetworkGamePhase
};

#[derive(Clone, Component)]
struct Bullet;

pub struct BulletPlugin;
impl Plugin for BulletPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_observer(on_emit_bullet).add_systems(
            Update,
            (
                handle_bullet_hit_wall::<Wall>,
                handle_bullet_hit_player,
                handle_bullet_hit_enemy,
            ),
        );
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
        CollisionEventsEnabled,
        DespawnOnExit(GameState::InGame),
    ));
}
// 是否可以被歼灭
trait Breakable {
    fn breakable(&mut self) -> bool;
}
impl Breakable for Wall {
    fn breakable(&mut self) -> bool {
        match self.property {
            WallProperty::Armored => false,
            _ => true,
        }
    }
}
impl Breakable for Enemy {
    fn breakable(&mut self) -> bool {
        true
    }
}
impl Breakable for Player {
    fn breakable(&mut self) -> bool {
        self.health -= 1;
        if self.health == 0 {
            true
        } else {
            false
        }
    }
}
fn handle_bullet_hit_wall<T>(
    mut commands: Commands,
    // MessageReader比On更有效率
    mut collision_messages: MessageReader<CollisionStart>,
    bullets: Query<Entity, With<Bullet>>,
    mut walls: Query<(Entity, &mut T)>,
) where
    T: Component<Mutability = Mutable> + Breakable,
{
    for event in collision_messages.read() {
        let e1 = event.collider1;
        let e2 = event.collider2;
        // info!("变量碰撞事件",);
        let (bullet, other, mut data) = if let Ok(bullet) = bullets.get(e1) {
            if let Ok((wall, data)) = walls.get_mut(e2) {
                (bullet, wall, data)
            } else {
                continue;
            }
        } else if let Ok(bullet) = bullets.get(e2) {
            if let Ok((wall, data)) = walls.get_mut(e1) {
                (bullet, wall, data)
            } else {
                continue;
            }
        } else {
            continue;
        };
        commands.entity(bullet).despawn();
        if data.breakable() {
            commands.entity(other).despawn();
        }
    }
}

fn handle_bullet_hit_player(
    mut commands: Commands,
    mut collision_messages: MessageReader<CollisionStart>,
    bullets: Query<Entity, With<Bullet>>,
    mut players: Query<(Entity, &mut Player)>,
    mut next_state: ResMut<NextState<GameState>>,
    network_phase: Option<Res<NetworkGamePhase>>,
) {
    for event in collision_messages.read() {
        let e1 = event.collider1;
        let e2 = event.collider2;
        let (bullet, player_entity, mut player) = if let Ok(bullet) = bullets.get(e1) {
            if let Ok((p_entity, p_data)) = players.get_mut(e2) {
                (bullet, p_entity, p_data)
            } else {
                continue;
            }
        } else if let Ok(bullet) = bullets.get(e2) {
            if let Ok((p_entity, p_data)) = players.get_mut(e1) {
                (bullet, p_entity, p_data)
            } else {
                continue;
            }
        } else {
            continue;
        };
        commands.entity(bullet).despawn();

        if let Some(phase) = &network_phase {
            if **phase == NetworkGamePhase::Waiting {
                continue;
            }
        }

        if player.breakable() {
            commands.entity(player_entity).despawn();
            // 进入游戏结束状态
            next_state.set(GameState::GameOver);
        }
    }
}

fn handle_bullet_hit_enemy(
    mut commands: Commands,
    mut collision_messages: MessageReader<CollisionStart>,
    bullets: Query<Entity, With<Bullet>>,
    mut enemies: Query<(Entity, &mut Enemy)>,
    mut score: ResMut<Score>,
) {
    for event in collision_messages.read() {
        let e1 = event.collider1;
        let e2 = event.collider2;
        let (bullet, enemy_entity, mut enemy) = if let Ok(bullet) = bullets.get(e1) {
            if let Ok((e_entity, e_data)) = enemies.get_mut(e2) {
                (bullet, e_entity, e_data)
            } else {
                continue;
            }
        } else if let Ok(bullet) = bullets.get(e2) {
            if let Ok((e_entity, e_data)) = enemies.get_mut(e1) {
                (bullet, e_entity, e_data)
            } else {
                continue;
            }
        } else {
            continue;
        };
        commands.entity(bullet).despawn();
        if enemy.breakable() {
            commands.entity(enemy_entity).despawn();
            // 增加得分
            score.value += 100;
        }
    }
}
