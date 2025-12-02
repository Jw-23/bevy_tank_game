use bevy::{ecs::{query::With, system::Query}, window::{PrimaryWindow, Window}};
use bevy::prelude::*;

pub struct ConfineBoundPlugin;
impl Plugin for ConfineBoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, confine_to_window)
        .add_systems(Update, despawn_off_screen);
    }
}

#[derive(Component)]
pub struct KeepInWindow;
fn confine_to_window(
    q_window: Query<&Window, With<PrimaryWindow>>,
    // 查询所有带有 KeepInWindow 组件的实体
    // 这样坦克、敌人、甚至掉落物都能用
    mut query: Query<(&mut Transform, &Sprite), With<KeepInWindow>>,
) {
    let window = q_window.single().unwrap();
    let width = window.width();
    let height = window.height();

    for (mut transform, sprite) in query.iter_mut() {
        // 自动获取物体的大小（如果有自定义尺寸组件更好，这里假设用 Sprite 的 custom_size）
        // 如果没有 custom_size，默认给一个半径比如 20.0
        let size = sprite.custom_size.unwrap_or(Vec2::splat(40.0));
        let half_size = size / 2.0;

        let x_min = -width / 2.0 + half_size.x;
        let x_max = width / 2.0 - half_size.x;
        let y_min = -height / 2.0 + half_size.y;
        let y_max = height / 2.0 - half_size.y;

        // 限制坐标
        transform.translation.x = transform.translation.x.clamp(x_min, x_max);
        transform.translation.y = transform.translation.y.clamp(y_min, y_max);
    }
}


#[derive(Component)]
pub struct DespawnOnOffScreen;
fn despawn_off_screen(
    mut commands: Commands,
    // 获取窗口大小
    q_window: Query<&Window, With<PrimaryWindow>>,
    // 查询带有 DespawnOnOffScreen 的物体
    // 同时读取 Transform (位置) 和 Sprite (大小，用于计算边缘)
    q_projectiles: Query<(Entity, &Transform, Option<&Sprite>), With<DespawnOnOffScreen>>,
) {
    let window = q_window.single().unwrap();
    let half_width = window.width() / 2.0;
    let half_height = window.height() / 2.0;

    for (entity, transform, sprite) in q_projectiles.iter() {
        // 获取物体尺寸，如果没有 Sprite (或者没有 custom_size)，给一个默认的安全边距 (比如 20.0)
        // 这一步是为了确保物体"完全"离开屏幕才销毁
        let margin = sprite
            .and_then(|s| s.custom_size)
            .map(|size| size.max_element() / 2.0) // 取长宽中最大的一半作为半径
            .unwrap_or(20.0);

        let pos = transform.translation;

        // 判断逻辑：
        // 只有当位置 > 屏幕边缘 + 自身一半大小，才算"完全出去"
        if pos.x < -half_width - margin
            || pos.x > half_width + margin
            || pos.y < -half_height - margin
            || pos.y > half_height + margin
        {
            commands.entity(entity).despawn();
            // 如果你想看效果，可以加个日志
            // info!("Entity despawned off screen"); 
        }
    }
}