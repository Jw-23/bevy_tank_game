use avian2d::prelude::{
    Collider, CollisionEventsEnabled, CollisionLayers, Friction, LinearDamping, LinearVelocity,
    LockedAxes, RigidBody,
};
use bevy::{prelude::*, state::state_scoped::DespawnOnExit};
use rand::Rng;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use crate::{
    bullet::BulletEmission,
    loading::{GameLayer, GameState, ImageAssets},
    map::{GRID_SIZE, MAP_LAYOUT},
    player::Player,
};

use crate::network::resources::NetworkRole;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnemySpawner>().add_systems(
            Update,
            (
                spawn_enemies.run_if(should_spawn_enemies),
                enemy_pathfinding,
                enemy_movement,
                enemy_shoot,
            
            ).run_if(in_state(GameState::InGame)),
        );
    }
}

fn should_spawn_enemies(role: Option<Res<NetworkRole>>) -> bool {
    if let Some(role) = role {
        *role == NetworkRole::None
    } else {
        true
    }
}

#[derive(Component)]
pub struct Enemy {
    pub speed: f32,
}

#[derive(Component)]
pub struct EnemyShootTimer(Timer);

#[derive(Component)]
pub struct EnemyPathTimer(Timer);

#[derive(Component, Default)]
pub struct Path(Vec<Vec3>);

#[derive(Resource)]
struct EnemySpawner {
    timer: Timer,
    spawn_radius: f32,
}

impl Default for EnemySpawner {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(2.0, TimerMode::Repeating),
            spawn_radius: 300.0,
        }
    }
}

fn spawn_enemies(
    mut commands: Commands,
    time: Res<Time>,
    mut spawner: ResMut<EnemySpawner>,
    player_query: Query<&Transform, With<Player>>,
    images: Res<ImageAssets>,
) {
    spawner.timer.tick(time.delta());
    if !spawner.timer.is_finished() {
        return;
    }

    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let mut rng = rand::rng();
    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let distance = spawner.spawn_radius + rng.random_range(0.0..100.0);
    let offset_x = distance * angle.cos();
    let offset_y = distance * angle.sin();

    let spawn_pos = player_transform.translation + Vec3::new(offset_x, offset_y, 0.0);

    commands.spawn((
        Sprite {
            image: images.tank.clone(),
            color: Color::srgb(1.0, 0.3, 0.3),
            custom_size: Some(Vec2::new(30.0, 30.0)),
            ..Default::default()
        },
        Transform::from_translation(spawn_pos),
        RigidBody::Dynamic,
        Collider::rectangle(30.0, 30.0),
        LinearVelocity::default(),
        LinearDamping(5.0),
        LockedAxes::ROTATION_LOCKED,
        Friction::new(0.0),
        Enemy { speed: 50.0 },
        EnemyShootTimer(Timer::from_seconds(1.5, TimerMode::Repeating)),
        EnemyPathTimer(Timer::from_seconds(0.5, TimerMode::Repeating)),
        Path::default(),
        CollisionLayers::new(
            GameLayer::Enemy,
            [
                GameLayer::Enemy,
                GameLayer::Player,
                GameLayer::Wall,
                GameLayer::Water,
                GameLayer::PlayerBullet,
            ],
        ),
        // 允许检测碰撞事件
        CollisionEventsEnabled,
        DespawnOnExit(GameState::InGame),
    ));
}

// A* Node
#[derive(Copy, Clone, Eq, PartialEq)]
struct Node {
    cost: i32,
    pos: (usize, usize),
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn world_to_grid(pos: Vec3) -> Option<(usize, usize)> {
    let rows = MAP_LAYOUT.len() as f32;
    let cols = MAP_LAYOUT[0].len() as f32;
    let offset_x = -(cols * GRID_SIZE) / 2. + GRID_SIZE / 2.;
    let offset_y = (rows * GRID_SIZE) / 2. - GRID_SIZE / 2.;

    let col = ((pos.x - offset_x) / GRID_SIZE).round();
    let row = (-(pos.y - offset_y) / GRID_SIZE).round();

    if col >= 0.0 && col < cols && row >= 0.0 && row < rows {
        Some((row as usize, col as usize))
    } else {
        None
    }
}

fn grid_to_world(row: usize, col: usize) -> Vec3 {
    let rows = MAP_LAYOUT.len() as f32;
    let cols = MAP_LAYOUT[0].len() as f32;
    let offset_x = -(cols * GRID_SIZE) / 2. + GRID_SIZE / 2.;
    let offset_y = (rows * GRID_SIZE) / 2. - GRID_SIZE / 2.;

    let x = (col as f32) * GRID_SIZE + offset_x;
    let y = -(row as f32) * GRID_SIZE + offset_y;
    Vec3::new(x, y, 0.0)
}

fn is_passable(row: usize, col: usize) -> bool {
    let char = MAP_LAYOUT[row].chars().nth(col).unwrap();
    match char {
        '#' | '@' | '~' | 'b' => false,
        _ => true,
    }
}

fn find_path(start: Vec3, end: Vec3) -> Vec<Vec3> {
    let Some(start_grid) = world_to_grid(start) else {
        return vec![];
    };
    let Some(end_grid) = world_to_grid(end) else {
        return vec![];
    };

    let mut open_set = BinaryHeap::new();
    open_set.push(Node {
        cost: 0,
        pos: start_grid,
    });

    let mut came_from: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut cost_so_far: HashMap<(usize, usize), i32> = HashMap::new();
    cost_so_far.insert(start_grid, 0);

    while let Some(Node {
        cost: _,
        pos: current,
    }) = open_set.pop()
    {
        if current == end_grid {
            break;
        }

        let (r, c) = current;
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];

        for &(next_r, next_c) in &neighbors {
            if next_r >= MAP_LAYOUT.len() || next_c >= MAP_LAYOUT[0].len() {
                continue;
            }
            if !is_passable(next_r, next_c) {
                continue;
            }

            let new_cost = cost_so_far[&current] + 1;
            if !cost_so_far.contains_key(&(next_r, next_c))
                || new_cost < cost_so_far[&(next_r, next_c)]
            {
                cost_so_far.insert((next_r, next_c), new_cost);
                let priority = new_cost
                    + (next_r as i32 - end_grid.0 as i32).abs()
                    + (next_c as i32 - end_grid.1 as i32).abs();
                open_set.push(Node {
                    cost: priority,
                    pos: (next_r, next_c),
                });
                came_from.insert((next_r, next_c), current);
            }
        }
    }

    let mut path = vec![];
    let mut current = end_grid;
    if !came_from.contains_key(&end_grid) && start_grid != end_grid {
        return vec![];
    }

    while current != start_grid {
        path.push(grid_to_world(current.0, current.1));
        match came_from.get(&current) {
            Some(&prev) => current = prev,
            None => break,
        }
    }
    path.reverse();
    path
}

fn enemy_pathfinding(
    time: Res<Time>,
    mut query: Query<(&Transform, &mut Path, &mut EnemyPathTimer), With<Enemy>>,
    player_query: Query<&Transform, With<Player>>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    for (transform, mut path, mut timer) in query.iter_mut() {
        timer.0.tick(time.delta());
        if timer.0.is_finished() {
            let new_path = find_path(transform.translation, player_transform.translation);
            if !new_path.is_empty() {
                path.0 = new_path;
            }
        }
    }
}

fn enemy_movement(mut query: Query<(&mut Transform, &mut LinearVelocity, &mut Path, &Enemy)>) {
    for (mut transform, mut velocity, mut path, enemy) in query.iter_mut() {
        if let Some(target) = path.0.first() {
            let diff = *target - transform.translation;
            let distance = diff.length();

            if distance < 5.0 {
                path.0.remove(0);
                velocity.0 = Vec2::ZERO;
            } else {
                let direction = diff.normalize();

                let angle = direction.truncate().to_angle();
                transform.rotation = Quat::from_rotation_z(angle - std::f32::consts::FRAC_PI_2);

                velocity.0 = direction.truncate() * enemy.speed;
            }
        } else {
            velocity.0 = Vec2::ZERO;
        }
    }
}

fn enemy_shoot(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(&Transform, &mut EnemyShootTimer, &Enemy)>,
) {
    for (transform, mut timer, enemy) in query.iter_mut() {
        timer.0.tick(time.delta());
        if timer.0.is_finished() {
            let forward = transform.rotation * Vec3::Y;
            let bullet_start = transform.translation + forward * 30.0;

            commands.trigger(BulletEmission {
                rotation: transform.rotation,
                center: bullet_start,
                size: Some(Vec2::new(10., 30.)),
                layer: GameLayer::EnemyBullet,
                speed: 2.*enemy.speed/60.,
            });
        }
    }
}
