#[allow(dead_code)]
use avian2d::prelude::{Collider, CollisionLayers, Restitution, RigidBody, Sensor};
use avian2d::prelude::{CollisionEventsEnabled, Friction};
use bevy::{
    asset::Handle,
    ecs::{component::Component, system::Commands},
    image::Image,
    math::{Vec2, Vec3},
    sprite::Sprite,
    state::state_scoped::DespawnOnExit,
    transform::components::Transform,
};

use crate::loading::{GameLayer, GameState};

#[derive(Component)]

pub struct Wall {
    pub property: WallProperty,
}

#[derive(Component)]
pub struct HidingSpot;
#[derive(Debug, Default, Clone)]
pub enum WallProperty {
    // 能直接穿过
    #[default]
    GoThrough,
    // 在墙壁中隐藏
    Hidden,
    /// 可破坏的墙 (红砖)：子弹撞击后，墙和子弹都销毁
    Breakable,

    /// 不可破坏的墙 (钢铁)：子弹撞击后，只有子弹销毁
    Armored,
    // 弹性墙壁,反弹物理实体，能够设置弹性系数
    Elasticity(f32),
    // 水域，坦克不可穿过，子弹可以
    Water,
}

pub fn spawn_wall(
    command: &mut Commands,
    position: Vec3,
    size: Vec2,
    property: WallProperty,
    image: Handle<Image>,
) {
    let mut entity_commands = command.spawn((
        Sprite {
            image: image,
            custom_size: Some(size),
            ..Default::default()
        },
        Transform::from_translation(position),
        Collider::rectangle(size.x, size.y),
        Wall {
            property: property.clone(),
        },
        CollisionEventsEnabled,
        DespawnOnExit(GameState::InGame),
    ));
    // 基础物理五星，不受任何力的影响，有矩形的形状
    entity_commands.insert((RigidBody::Static, Collider::rectangle(size.x, size.y)));
    // 这两种墙壁不能穿透
    if matches!(property, WallProperty::Armored)
        || matches!(property, WallProperty::Elasticity(_))
        || matches!(property, WallProperty::Breakable)
    {
        entity_commands.insert(CollisionLayers::new(
            GameLayer::Wall,
            [
                GameLayer::Enemy,
                GameLayer::PlayerBullet,
                GameLayer::EnemyBullet,
                GameLayer::Player,
            ],
        ));
    }
    match property {
        WallProperty::GoThrough => {
            // 能够触发事件
            entity_commands.insert((
                Sensor,
                Friction::new(0.0),
                CollisionLayers::new(GameLayer::Default, [GameLayer::Default]),
            ));
        }
        WallProperty::Hidden => {
            // 阻尼设为0
            entity_commands.insert((
                Sensor,
                HidingSpot,
                Friction::new(0.0),
                CollisionLayers::new(GameLayer::Default, [GameLayer::Default]),
            ));
        }
        WallProperty::Armored | WallProperty::Breakable => {}
        WallProperty::Elasticity(k) => {
            entity_commands.insert(Restitution::new(k));
        }
        WallProperty::Water => {
            entity_commands.insert(CollisionLayers::new(
                GameLayer::Water,
                [GameLayer::Player, GameLayer::Enemy],
            ));
        }
    }
}
