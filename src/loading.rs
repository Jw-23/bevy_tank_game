use avian2d::prelude::PhysicsLayer;
use bevy::{asset::LoadState, prelude::*};

#[derive(Debug)]
pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .add_systems(OnEnter(GameState::AssetLoading), (start_loading,))
            .add_systems(
                Update,
                check_assets_ready.run_if(in_state(GameState::AssetLoading)),
            )
            .add_systems(OnExit(GameState::AssetLoading), cleanup_loading_ui)
            .init_resource::<ImageAssets>()
            .init_resource::<FontAssets>();
    }
}

#[derive(Resource, Default)]
pub struct ImageAssets {
    pub tank: Handle<Image>,
    pub tank_french: Handle<Image>,
    pub tank_british: Handle<Image>,
    pub metal_bullet: Handle<Image>,
    pub bush: Handle<Image>,
    pub china_base: Handle<Image>,
    pub eagle_base: Handle<Image>,
    pub land: Handle<Image>,
    pub water: Handle<Image>,
    pub brick_wall: Handle<Image>,
    pub metal_wall: Handle<Image>,
}
#[derive(Default, Resource)]
pub struct FontAssets {
    pub pingfang: Handle<Font>,
}

#[derive(Component)]
pub struct MainCamera;
#[derive(Clone, Eq, PartialEq, Debug, Hash, Default, States)]
pub enum GameState {
    #[default]
    AssetLoading, // 1. 先进入加载状态
    Menu,
    Lobby,
    InGame,
    GameOver,
}
pub const INIT_STATE: OnEnter<GameState> = OnEnter(GameState::InGame);
#[derive(Component, Debug)]
struct LoadingUiRoot;

fn start_loading(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut image_assets: ResMut<ImageAssets>,
    mut font_assets: ResMut<FontAssets>,
) {
    trace!("开始加载资源");
    commands.spawn((Camera2d::default(), MainCamera));
    image_assets.tank = asset_server.load("tank.png");
    image_assets.tank_french = asset_server.load("tank_french.png");
    image_assets.tank_british = asset_server.load("tank_british.png");
    image_assets.metal_bullet = asset_server.load("metal_bullet.png");
    image_assets.brick_wall = asset_server.load("brick_wall.png");
    image_assets.metal_wall = asset_server.load("metal_wall.png");
    image_assets.land = asset_server.load("land.png");
    image_assets.bush = asset_server.load("bush.png");
    image_assets.water = asset_server.load("water.png");
    image_assets.china_base = asset_server.load("china_base.png");
    image_assets.eagle_base = asset_server.load("eagle_base.png");
    // 加载苹果平方字体
    let font_pingfang = asset_server.load("fonts/PingFang-Regular.ttf");
    font_assets.pingfang = font_pingfang.clone();
    commands.spawn((
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..Default::default()
        },
        BackgroundColor(Color::BLACK),
        children![(
            TextFont {
                font: font_pingfang,
                font_size: 100.,
                ..Default::default()
            },
            Text::new("加载中......"),
            TextLayout {
                justify: Justify::Center,
                ..Default::default()
            },
        )],
        LoadingUiRoot,
    ));
}
// 每帧都检查资源是否加载完毕
fn check_assets_ready(
    asset_server: Res<AssetServer>,
    image_assets: Res<ImageAssets>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let tank_state = asset_server.load_state(image_assets.tank.id());
    let metal_bullet = asset_server.load_state(image_assets.metal_bullet.id());
    let metal_wall = asset_server.load_state(image_assets.metal_wall.id());
    let brick_wall = asset_server.load_state(image_assets.brick_wall.id());
    let land = asset_server.load_state(image_assets.land.id());
    let bush = asset_server.load_state(image_assets.bush.id());
    let water = asset_server.load_state(image_assets.water.id());
    let eagle_base = asset_server.load_state(image_assets.eagle_base.id());
    let china_base = asset_server.load_state(image_assets.china_base.id());
    // 检查是否全部加载完毕
    let pass = matches!(tank_state, LoadState::Loaded)
        && matches!(metal_bullet, LoadState::Loaded)
        && matches!(land, LoadState::Loaded)
        && matches!(bush, LoadState::Loaded)
        && matches!(eagle_base, LoadState::Loaded)
        && matches!(china_base, LoadState::Loaded)
        && matches!(metal_wall, LoadState::Loaded)
        && matches!(brick_wall, LoadState::Loaded)
        && matches!(water, LoadState::Loaded);
    if pass {
        info!("资源加载完毕");
        next_state.set(GameState::Menu);
    }
}
fn cleanup_loading_ui(mut commands: Commands, query: Query<Entity, With<LoadingUiRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

#[derive(Default, Clone, Copy, PhysicsLayer)]
pub enum GameLayer {
    #[default]
    Default,
    Player,
    Enemy,
    PlayerBullet,
    EnemyBullet,
    Water,
    Wall,
}
