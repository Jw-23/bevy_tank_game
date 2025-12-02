use bevy::{
    app::Plugin,
    ecs::{resource::Resource, system::{Commands, Res}},
    math::{Vec2, Vec3},
};

use crate::{
    loading::{ImageAssets, INIT_STATE},
    wall::{spawn_wall, WallProperty},
};

pub static MAP_LAYOUT: &[&str] = &[
    "@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@", // 0
    "@%%%%%%@%%%%%%%@%%%%%%%@%%%%%%%@", // 1: 敌方出生缓冲带
    "@%####%@%~~~~~%#%%%%%%%@%####%%@", // 2: 左右防守点
    "@%#..#%@%~~~~~%#%.###.%@%#..#%%@", // 3: 少量草丛(.)用于埋伏
    "@%####%@%~~~~~%#%##~##%@%####%%@", // 4: 混合地形
    "@%%%%%%@%%%%%%%@%%~~~%%@%%%%%%%@", // 5: 开阔地
    "@%@@@@%@%@@@@@%@%%%%%%%@%@@@@%#@", // 6: 铁墙强制分流
    "@%#%%%%%%#####%%%%%%%%%%%#####%@", // 7
    "@%#%~~~~%#...#%@@@@@@@%#...#%~%@", // 8: 中部核心阻挡区
    "@%#%~~~~%#...#%.......%#...#%~%@", // 9: 中路对射区
    "@%#%~~~~%#...#%@@@@@@@%#...#%~%@", // 10
    "@%%%%%%@%%%%%%%.......%%%%%%%#%@", // 11
    "@%####%@%#####%@@#@#@@%#####%#%@", // 12: 复杂巷战
    "@%#..#%@%#...#%@%...%@%#...#%#%@", // 13
    "@%####%%%%...%%%%%%%%%%%...%%%%@", // 14
    "@%%%%%%@%#####%@@@@@@@%#####%@%@", // 15: 基地前最后防线
    "@%@@@@%@%#...#%.......%#...#%@%@", // 16: 铁墙保护侧翼
    "@%#..#%@%#%#%#%###%###%#%#%#%@%@", // 17: 基地外围迷宫
    "@%####%........#%b%#.........#%@", // 18: 基地(b)被红砖(#)包围
    "@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@", // 19
];

#[derive(Resource)]
pub struct MapLayout {
    pub map_layout: &'static [&'static str],
}
impl Default for MapLayout {
    fn default() -> Self {
        Self { map_layout: MAP_LAYOUT }
    }
}
pub const GRID_SIZE: f32 = 40.;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app
        .init_resource::<MapLayout>()
        .add_systems(INIT_STATE, setup);
    }
}

fn setup(mut command: Commands, images: Res<ImageAssets>,map:Res<MapLayout>) {
    let map_layout=map.map_layout;
    // 1. 获取行数 (Rows / Height) -> 对应 Y 轴
    let rows = map_layout.len() as f32;
    // 2. 获取列数 (Cols / Width)  -> 对应 X 轴
    let cols = map_layout[0].len() as f32;

    let offset_x = -(cols * GRID_SIZE) / 2. + GRID_SIZE / 2.;

    let offset_y = (rows * GRID_SIZE) / 2. - GRID_SIZE / 2.;
    for (row_idx, row_str) in MAP_LAYOUT.iter().enumerate() {
        for (col_idx, char) in row_str.chars().enumerate() {
            let x = (col_idx as f32) * GRID_SIZE + offset_x;
            // 注意, bevy的Y轴向上
            let y = -(row_idx as f32) * GRID_SIZE + offset_y;
            let pos = Vec3::new(x, y, 0.0);
            let grid_size = Vec2::new(GRID_SIZE, GRID_SIZE);
            match char {
                // 红砖墙壁
                '#' => {
                    spawn_wall(
                        &mut command,
                        pos,
                        grid_size,
                        crate::wall::WallProperty::Breakable,
                        images.brick_wall.clone(),
                    );
                }
                // 金属墙壁
                '@' => {
                    spawn_wall(
                        &mut command,
                        pos,
                        grid_size,
                        crate::wall::WallProperty::Armored,
                        images.metal_wall.clone(),
                    );
                }
                // 水域
                '~' => {
                    spawn_wall(
                        &mut command,
                        pos,
                        grid_size,
                        crate::wall::WallProperty::Water,
                        images.water.clone(),
                    );
                }
                // 草坪
                '.' => {
                    spawn_wall(
                        &mut command,
                        pos.with_z(1.),
                        grid_size,
                        crate::wall::WallProperty::Hidden,
                        images.bush.clone(),
                    );
                }
                'b' => {
                    spawn_wall(
                        &mut command,
                        pos,
                        grid_size,
                        crate::wall::WallProperty::Armored,
                        images.eagle_base.clone(),
                    );
                }
                _ => {
                    spawn_wall(
                        &mut command,
                        pos,
                        grid_size,
                        WallProperty::default(),
                        images.land.clone(),
                    );
                }
            }
        }
    }
}
