
use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use num_bigint::BigUint;
use num_traits::Zero;
use rand::prelude::*;
use rand::rngs::SmallRng;
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::fs;

const WINDOW_WIDTH: f32 = 1280.0;
const WINDOW_HEIGHT: f32 = 820.0;

const COMBAT_LEFT: f32 = -620.0;
const COMBAT_RIGHT: f32 = 620.0;
const COMBAT_BOTTOM: f32 = 24.0;
const COMBAT_TOP: f32 = 390.0;

const PLINKO_LEFT: f32 = -500.0;
const PLINKO_RIGHT: f32 = 500.0;
const PLINKO_TOP: f32 = -8.0;
const PLINKO_BOTTOM: f32 = -380.0;

const ASTEROID_SOFT_CAP: usize = 26;
const SAVE_FILE_PATH: &str = "savegame.json";

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
enum AppState {
    #[default]
    MainMenu,
    InGame,
    Prestige,
}

#[derive(Component)]
struct InGameEntity;

#[derive(Component)]
struct MainMenuEntity;

#[derive(Component)]
struct PrestigeEntity;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct PlayerWeapon {
    cooldown_left: f32,
    missile_cooldown_left: f32,
    laser_cooldown_left: f32,
}

#[derive(Component, Deref, DerefMut)]
struct Velocity(Vec2);

#[derive(Component)]
struct CombatMotion;

#[derive(Component)]
struct WrapCombat;

#[derive(Clone, Copy, Debug)]
enum AsteroidTier {
    Large,
    Medium,
    Small,
}

#[derive(Component)]
struct Asteroid {
    tier: AsteroidTier,
    hp: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProjectileKind {
    Gun,
    Missile,
}

#[derive(Component)]
struct Bullet {
    damage: f32,
    life_left: f32,
    radius: f32,
    speed: f32,
    turn_rate: f32,
    splash_radius: f32,
    kind: ProjectileKind,
}

#[derive(Component)]
struct OreDrop {
    amount: u32,
}

#[derive(Component)]
struct Boss {
    hp: f32,
    max_hp: f32,
}

#[derive(Component)]
struct PlinkoPin {
    radius: f32,
}

#[derive(Component)]
struct PlinkoBall {
    radius: f32,
    base_value: u32,
    bounces: u32,
}
#[derive(Component)]
struct PoolInactive;

#[derive(Component)]
struct LaserBeam {
    life_left: f32,
}

#[derive(Component)]
struct ThrusterFlame {
    base_size: Vec2,
}

#[derive(Component)]
struct HudText;

#[derive(Component)]
struct PrestigeText;

#[derive(Resource)]
struct Wallet {
    credits: BigUint,
    boss_tokens: u32,
}

impl Default for Wallet {
    fn default() -> Self {
        Self {
            credits: BigUint::from(250_u32),
            boss_tokens: 0,
        }
    }
}

#[derive(Resource, Default)]
struct MetaProgress {
    prestige_level: u32,
    artifacts: u32,
}

#[derive(Resource)]
struct RunState {
    stage: u32,
    kills_in_stage: u32,
    boss_active: bool,
    raw_ore_collected: u64,
    score: u64,
}

impl Default for RunState {
    fn default() -> Self {
        Self {
            stage: 1,
            kills_in_stage: 0,
            boss_active: false,
            raw_ore_collected: 0,
            score: 0,
        }
    }
}

#[derive(Resource, Default)]
struct Upgrades {
    damage: u32,
    fire_rate: u32,
    magnet: u32,
    processing: u32,
    auto_drop: u32,
    missile: u32,
    laser: u32,
}

#[derive(Resource, Default)]
struct OreQueue {
    pending: VecDeque<u32>,
}

#[derive(Resource, Default)]
struct LootCrates {
    count: u32,
    purchased: u32,
}

#[derive(Resource)]
struct SpawnControllers {
    asteroid_timer: Timer,
    plinko_spawn_timer: Timer,
}

impl Default for SpawnControllers {
    fn default() -> Self {
        Self {
            asteroid_timer: Timer::from_seconds(1.1, TimerMode::Repeating),
            plinko_spawn_timer: Timer::from_seconds(0.45, TimerMode::Repeating),
        }
    }
}

#[derive(Resource)]
struct GameRng(SmallRng);

impl Default for GameRng {
    fn default() -> Self {
        Self(SmallRng::from_entropy())
    }
}

#[derive(Resource)]
struct PlinkoConfig {
    multipliers: Vec<f32>,
}

impl Default for PlinkoConfig {
    fn default() -> Self {
        Self {
            multipliers: vec![50.0, 12.0, 5.0, 2.0, 1.0, 0.5, 1.0, 2.0, 5.0, 12.0, 50.0],
        }
    }
}

#[derive(Resource, Default)]
struct SessionFlags {
    fresh_run: bool,
    apply_prestige: bool,
    pending_prestige_gain: u32,
}
#[derive(Resource, Default)]
struct EntityPools {
    bullets: Vec<Entity>,
    ore: Vec<Entity>,
    plinko: Vec<Entity>,
}

#[derive(Event)]
struct LaserHitEvent {
    target: Entity,
    damage: f32,
    from: Vec2,
    to: Vec2,
}

#[derive(Serialize, Deserialize)]
struct SaveUpgrades {
    damage: u32,
    fire_rate: u32,
    magnet: u32,
    processing: u32,
    auto_drop: u32,
    missile: u32,
    laser: u32,
}

#[derive(Serialize, Deserialize)]
struct SaveData {
    credits: String,
    boss_tokens: u32,
    prestige_level: u32,
    artifacts: u32,
    stage: u32,
    kills_in_stage: u32,
    boss_active: bool,
    raw_ore_collected: u64,
    score: u64,
    upgrades: SaveUpgrades,
    loot_count: u32,
    loot_purchased: u32,
    ore_pending: Vec<u32>,
}

#[derive(Resource, Clone)]
struct GameAssets {
    background: Handle<Image>,
    panel: Handle<Image>,
    player_ship: Handle<Image>,
    thruster: Handle<Image>,
    asteroid_large: Handle<Image>,
    asteroid_medium: Handle<Image>,
    asteroid_small: Handle<Image>,
    boss: Handle<Image>,
    bullet: Handle<Image>,
    missile: Handle<Image>,
    ore: Handle<Image>,
    plinko_ball: Handle<Image>,
    plinko_pin: Handle<Image>,
    laser_beam: Handle<Image>,
    font: Handle<Font>,
}

fn build_game_assets(asset_server: &AssetServer) -> GameAssets {
    GameAssets {
        background: asset_server.load("space_shooter_redux/Backgrounds/darkPurple.png"),
        panel: asset_server.load("space_shooter_redux/Backgrounds/blue.png"),
        player_ship: asset_server.load("space_shooter_redux/PNG/playerShip1_blue.png"),
        thruster: asset_server.load("space_shooter_redux/PNG/Effects/fire16.png"),
        asteroid_large: asset_server.load("space_shooter_redux/PNG/Meteors/meteorGrey_big1.png"),
        asteroid_medium: asset_server.load("space_shooter_redux/PNG/Meteors/meteorGrey_med2.png"),
        asteroid_small: asset_server.load("space_shooter_redux/PNG/Meteors/meteorGrey_small2.png"),
        boss: asset_server.load("space_shooter_redux/PNG/ufoRed.png"),
        bullet: asset_server.load("space_shooter_redux/PNG/Lasers/laserBlue01.png"),
        missile: asset_server.load("space_shooter_redux/PNG/Lasers/laserRed12.png"),
        ore: asset_server.load("space_shooter_redux/PNG/Power-ups/star_gold.png"),
        plinko_ball: asset_server.load("space_shooter_redux/PNG/Power-ups/powerupBlue_star.png"),
        plinko_pin: asset_server.load("space_shooter_redux/PNG/Effects/star1.png"),
        laser_beam: asset_server.load("space_shooter_redux/PNG/Lasers/laserBlue14.png"),
        font: asset_server.load("space_shooter_redux/Bonus/kenvector_future.ttf"),
    }
}

fn ensure_game_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    assets: Option<Res<GameAssets>>,
) {
    if assets.is_none() {
        commands.insert_resource(build_game_assets(&asset_server));
    }
}
struct MenuPlugin;
struct CombatPlugin;
struct PlinkoPlugin;
struct EconomyPlugin;
struct UiPlugin;

fn main() {
    let asset_path = format!("{}/assets", env!("CARGO_MANIFEST_DIR"));

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.02, 0.03, 0.08)))
        .init_resource::<Wallet>()
        .init_resource::<MetaProgress>()
        .init_resource::<RunState>()
        .init_resource::<Upgrades>()
        .init_resource::<OreQueue>()
        .init_resource::<LootCrates>()
        .init_resource::<SpawnControllers>()
        .init_resource::<GameRng>()
        .init_resource::<PlinkoConfig>()
        .init_resource::<SessionFlags>()
        .init_resource::<EntityPools>()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: asset_path,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Space Rock Breaker - Hybrid Prototype".to_string(),
                        resolution: (WINDOW_WIDTH, WINDOW_HEIGHT).into(),
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .init_state::<AppState>()
        .add_event::<LaserHitEvent>()
        .add_plugins((MenuPlugin, CombatPlugin, PlinkoPlugin, EconomyPlugin, UiPlugin))
        .run();
}

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::MainMenu),
            (ensure_game_assets, setup_main_menu).chain(),
        )
            .add_systems(
                Update,
                (main_menu_input_system, save_load_input_system).run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(OnExit(AppState::MainMenu), cleanup_state::<MainMenuEntity>);
    }
}

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::InGame),
            (ensure_game_assets, prepare_ingame_session, setup_ingame_world).chain(),
        )
        .add_systems(OnExit(AppState::InGame), cleanup_state::<InGameEntity>)
        .add_systems(
            Update,
            (
                player_control_system,
                update_thruster_flame_system,
                apply_laser_hits_system,
                missile_guidance_system,
                ore_magnet_system,
                asteroid_spawner_system,
                ensure_boss_presence_system,
                apply_combat_velocity_system,
                wrap_combat_entities_system,
                bullet_lifetime_system,
                laser_beam_lifetime_system,
                projectile_hits_system,
                stage_progression_system,
                boss_movement_system,
                prestige_shortcut_system,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        );
    }
}

impl Plugin for PlinkoPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                spawn_plinko_balls_system,
                plinko_ball_physics_system,
                plinko_pin_collision_system,
                resolve_plinko_slots_system,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        );
    }
}

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (upgrade_input_system, lootbox_input_system, save_load_input_system)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            OnEnter(AppState::Prestige),
            (ensure_game_assets, setup_prestige_menu).chain(),
        )
        .add_systems(
            Update,
            prestige_menu_input_system.run_if(in_state(AppState::Prestige)),
        )
        .add_systems(OnExit(AppState::Prestige), cleanup_state::<PrestigeEntity>);
    }
}

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update_hud_system.run_if(in_state(AppState::InGame)),
        );
    }
}

fn setup_main_menu(
    mut commands: Commands,
    assets: Res<GameAssets>,
    meta: Res<MetaProgress>,
    wallet: Res<Wallet>,
) {
    commands.spawn((Camera2dBundle::default(), MainMenuEntity));

    let text = format!(
        "SPACE ROCK BREAKER (BEVY)\n\nEnter: Start Run\nMouse: Move / Face Direction\nAuto Fire: nearest target in range\n1..7: Upgrades (6 Missile / 7 Laser)\nC: Buy Crate   L: Open One   O: Open All\nP: Prestige Menu   F5: Save   F9: Load\n\nCurrent Meta\nPrestige Lv: {}   Artifacts: {}   Boss Tokens: {}",
        meta.prestige_level, meta.artifacts, wallet.boss_tokens
    );

    commands.spawn((
        TextBundle {
            text: Text::from_section(
                text,
                TextStyle {
                    font: assets.font.clone(),
                    font_size: 30.0,
                    color: Color::srgb(0.88, 0.93, 1.0),
                    ..default()
                },
            ),
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(28.0),
                top: Val::Px(22.0),
                ..default()
            },
            ..default()
        },
        MainMenuEntity,
    ));
}

fn main_menu_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut session_flags: ResMut<SessionFlags>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        session_flags.fresh_run = true;
        next_state.set(AppState::InGame);
    }
}

fn prepare_ingame_session(
    mut wallet: ResMut<Wallet>,
    meta: Res<MetaProgress>,
    mut run: ResMut<RunState>,
    mut upgrades: ResMut<Upgrades>,
    mut queue: ResMut<OreQueue>,
    mut crates: ResMut<LootCrates>,
    mut spawns: ResMut<SpawnControllers>,
    mut flags: ResMut<SessionFlags>,
    mut pools: ResMut<EntityPools>,
) {
    if flags.apply_prestige {
        wallet.boss_tokens = wallet.boss_tokens.saturating_add(flags.pending_prestige_gain);

        run.stage = 1;
        run.kills_in_stage = 0;
        run.boss_active = false;
        run.raw_ore_collected = 0;
        run.score = 0;

        upgrades.damage = 0;
        upgrades.fire_rate = 0;
        upgrades.magnet = 0;
        upgrades.processing = 0;
        upgrades.auto_drop = 0;
        upgrades.missile = 0;
        upgrades.laser = 0;

        queue.pending.clear();
        crates.count = 0;
        crates.purchased = 0;

        wallet.credits = starting_credits(&meta);

        flags.apply_prestige = false;
        flags.pending_prestige_gain = 0;
    }

    if flags.fresh_run {
        run.stage = 1;
        run.kills_in_stage = 0;
        run.boss_active = false;
        run.raw_ore_collected = 0;
        run.score = 0;

        upgrades.damage = 0;
        upgrades.fire_rate = 0;
        upgrades.magnet = 0;
        upgrades.processing = 0;
        upgrades.auto_drop = 0;
        upgrades.missile = 0;
        upgrades.laser = 0;

        queue.pending.clear();
        crates.count = 0;
        crates.purchased = 0;

        wallet.credits = starting_credits(&meta);

        flags.fresh_run = false;
    }

    pools.bullets.clear();
    pools.ore.clear();
    pools.plinko.clear();

    spawns.asteroid_timer = Timer::from_seconds(asteroid_spawn_interval(run.stage), TimerMode::Repeating);
    spawns.plinko_spawn_timer =
        Timer::from_seconds(plinko_spawn_interval(upgrades.auto_drop), TimerMode::Repeating);
}
fn setup_ingame_world(
    mut commands: Commands,
    mut rng: ResMut<GameRng>,
    mut pools: ResMut<EntityPools>,
    assets: Res<GameAssets>,
    run: Res<RunState>,
    plinko: Res<PlinkoConfig>,
) {
    commands.spawn((Camera2dBundle::default(), InGameEntity));

    commands.spawn((
        SpriteBundle {
            texture: assets.background.clone(),
            sprite: Sprite {
                color: Color::srgba(1.0, 1.0, 1.0, 0.95),
                custom_size: Some(Vec2::new(WINDOW_WIDTH + 120.0, WINDOW_HEIGHT + 120.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, -30.0),
            ..default()
        },
        InGameEntity,
    ));

    for i in 0..220 {
        let x = (i as f32 * 71.0).rem_euclid(1300.0) - 650.0;
        let y = (i as f32 * 197.0).rem_euclid(860.0) - 430.0;
        let size = 0.8 + (i % 4) as f32 * 0.9;

        commands.spawn((
            SpriteBundle {
                texture: assets.plinko_pin.clone(),
                sprite: Sprite {
                    color: Color::srgba(1.0, 1.0, 1.0, 0.5),
                    custom_size: Some(Vec2::splat(size * 4.0)),
                    ..default()
                },
                transform: Transform::from_xyz(x, y, -20.0),
                ..default()
            },
            InGameEntity,
        ));
    }

    commands.spawn((
        SpriteBundle {
            texture: assets.panel.clone(),
            sprite: Sprite {
                color: Color::srgba(0.85, 0.9, 1.0, 0.22),
                custom_size: Some(Vec2::new(COMBAT_RIGHT - COMBAT_LEFT, COMBAT_TOP - COMBAT_BOTTOM)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, (COMBAT_TOP + COMBAT_BOTTOM) * 0.5, -10.0),
            ..default()
        },
        InGameEntity,
    ));

    commands.spawn((
        SpriteBundle {
            texture: assets.panel.clone(),
            sprite: Sprite {
                color: Color::srgba(0.75, 0.85, 1.0, 0.3),
                custom_size: Some(Vec2::new(PLINKO_RIGHT - PLINKO_LEFT, PLINKO_TOP - PLINKO_BOTTOM)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, (PLINKO_TOP + PLINKO_BOTTOM) * 0.5, -9.0),
            ..default()
        },
        InGameEntity,
    ));

    spawn_player(&mut commands, &assets);
    initialize_entity_pools(&mut commands, &mut pools, &assets);

    for _ in 0..6 {
        let x = rng.0.gen_range(COMBAT_LEFT + 40.0..COMBAT_RIGHT - 40.0);
        let y = rng.0.gen_range(COMBAT_BOTTOM + 40.0..COMBAT_TOP - 40.0);
        let dir = Vec2::new(rng.0.gen_range(-1.0..1.0), rng.0.gen_range(-1.0..1.0)).normalize_or_zero();
        let vel = dir * rng.0.gen_range(50.0..130.0);
        spawn_asteroid(&mut commands, &assets, AsteroidTier::Large, Vec2::new(x, y), vel);
    }

    if run.boss_active {
        spawn_boss(&mut commands, &assets, run.stage);
    }

    spawn_plinko_board(&mut commands, &assets, &plinko);
    spawn_hud(&mut commands, &assets);
}
fn spawn_player(commands: &mut Commands, assets: &GameAssets) {
    let ship = commands
        .spawn((
            SpriteBundle {
                texture: assets.player_ship.clone(),
                sprite: Sprite {
                    color: Color::WHITE,
                    custom_size: Some(Vec2::new(50.0, 44.0)),
                    ..default()
                },
                transform: Transform::from_xyz(0.0, 210.0, 4.0),
                ..default()
            },
            Player,
            PlayerWeapon {
                cooldown_left: 0.0,
                missile_cooldown_left: 0.0,
                laser_cooldown_left: 0.0,
            },
            Velocity(Vec2::ZERO),
            CombatMotion,
            WrapCombat,
            InGameEntity,
        ))
        .id();

    commands.entity(ship).with_children(|parent| {
        parent.spawn((
            SpriteBundle {
                texture: assets.thruster.clone(),
                sprite: Sprite {
                    color: Color::srgba(1.0, 0.74, 0.34, 0.62),
                    custom_size: Some(Vec2::new(20.0, 26.0)),
                    ..default()
                },
                transform: Transform::from_xyz(0.0, -28.0, 0.2),
                ..default()
            },
            ThrusterFlame {
                base_size: Vec2::new(20.0, 26.0),
            },
        ));

        parent.spawn(SpriteBundle {
            texture: assets.bullet.clone(),
            sprite: Sprite {
                color: Color::srgba(0.7, 0.96, 1.0, 0.9),
                custom_size: Some(Vec2::new(8.0, 16.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 22.0, 0.3),
            ..default()
        });
    });
}

fn update_thruster_flame_system(
    time: Res<Time>,
    player_query: Query<&Velocity, With<Player>>,
    mut flame_query: Query<(&mut Sprite, &mut Transform, &ThrusterFlame)>,
) {
    let speed = player_query
        .get_single()
        .map(|velocity| velocity.length())
        .unwrap_or(0.0);
    let speed_factor = (speed / 320.0).clamp(0.0, 1.0);
    let pulse = 0.88 + (time.elapsed_seconds() * 18.0).sin().abs() * 0.38;

    for (mut sprite, mut transform, flame) in &mut flame_query {
        sprite.custom_size = Some(Vec2::new(
            flame.base_size.x * (0.9 + speed_factor * 0.24),
            flame.base_size.y * pulse * (0.85 + speed_factor * 0.95),
        ));
        sprite.color = Color::srgba(1.0, 0.74, 0.34, 0.35 + speed_factor * 0.62);
        transform.translation.y = -28.0 - speed_factor * 4.0;
    }
}
fn spawn_plinko_board(commands: &mut Commands, assets: &GameAssets, plinko: &PlinkoConfig) {
    let rows = 10;
    let spacing_x = 74.0;
    let spacing_y = 33.0;

    for row in 0..rows {
        let y = PLINKO_TOP - 52.0 - row as f32 * spacing_y;
        let offset = if row % 2 == 0 { 0.0 } else { spacing_x * 0.5 };

        for col in 0..12 {
            let x = PLINKO_LEFT + 78.0 + col as f32 * spacing_x + offset;
            if x > PLINKO_RIGHT - 52.0 {
                continue;
            }

            commands.spawn((
                SpriteBundle {
                    texture: assets.plinko_pin.clone(),
                    sprite: Sprite {
                        color: Color::srgba(0.9, 0.95, 1.0, 0.95),
                        custom_size: Some(Vec2::splat(11.0)),
                        ..default()
                    },
                    transform: Transform::from_xyz(x, y, 2.0),
                    ..default()
                },
                PlinkoPin { radius: 5.0 },
                InGameEntity,
            ));
        }
    }

    let slot_count = plinko.multipliers.len() as f32;
    let slot_width = (PLINKO_RIGHT - PLINKO_LEFT) / slot_count;

    for (index, multiplier) in plinko.multipliers.iter().enumerate() {
        let x = PLINKO_LEFT + slot_width * (index as f32 + 0.5);
        let intensity = (*multiplier / 50.0).clamp(0.0, 1.0);

        commands.spawn((
            SpriteBundle {
                texture: assets.panel.clone(),
                sprite: Sprite {
                    color: Color::srgba(0.3 + intensity * 0.6, 0.2 + intensity * 0.4, 0.15, 0.75),
                    custom_size: Some(Vec2::new(slot_width - 4.0, 22.0)),
                    ..default()
                },
                transform: Transform::from_xyz(x, PLINKO_BOTTOM + 10.0, 1.0),
                ..default()
            },
            InGameEntity,
        ));

        commands.spawn((
            Text2dBundle {
                text: Text::from_section(
                    format!("x{}", trim_multiplier(*multiplier)),
                    TextStyle {
                        font: assets.font.clone(),
                        font_size: 14.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ),
                transform: Transform::from_xyz(x - 16.0, PLINKO_BOTTOM + 24.0, 3.0),
                ..default()
            },
            InGameEntity,
        ));
    }
}
fn spawn_hud(commands: &mut Commands, assets: &GameAssets) {
    commands.spawn((
        TextBundle {
            text: Text::from_section(
                "",
                TextStyle {
                    font: assets.font.clone(),
                    font_size: 19.0,
                    color: Color::srgb(0.92, 0.95, 1.0),
                    ..default()
                },
            ),
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                top: Val::Px(8.0),
                ..default()
            },
            ..default()
        },
        HudText,
        InGameEntity,
    ));
}

fn player_control_system(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    upgrades: Res<Upgrades>,
    meta: Res<MetaProgress>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), (With<Camera2d>, With<InGameEntity>)>,
    asteroid_query: Query<(Entity, &Transform), (With<Asteroid>, Without<Player>)>,
    boss_query: Query<(Entity, &Transform), (With<Boss>, Without<Player>)>,
    mut pools: ResMut<EntityPools>,
    mut laser_events: EventWriter<LaserHitEvent>,
    mut player_query: Query<
        (&mut Transform, &mut Velocity, &mut PlayerWeapon),
        (With<Player>, Without<Asteroid>, Without<Boss>),
    >,
) {
    let Ok((mut transform, mut velocity, mut weapon)) = player_query.get_single_mut() else {
        return;
    };

    let dt = time.delta_seconds();
    let ship_pos = transform.translation.truncate();

    if let Some(cursor_world) = cursor_world_position(&windows, &camera_query) {
        let to_cursor = cursor_world - ship_pos;
        let distance = to_cursor.length();

        if distance > 2.0 {
            let move_dir = to_cursor / distance;
            let angle = move_dir.y.atan2(move_dir.x) - std::f32::consts::FRAC_PI_2;
            transform.rotation = Quat::from_rotation_z(angle);

            if distance > 10.0 {
                let thrust_scale = 420.0 + upgrades.magnet as f32 * 14.0 + meta.artifacts as f32 * 18.0;
                velocity.0 += move_dir * thrust_scale * dt;
            }
        }
    }

    let max_speed = 330.0 + upgrades.magnet as f32 * 20.0;
    if velocity.length() > max_speed {
        velocity.0 = velocity.normalize() * max_speed;
    }
    velocity.0 *= 0.988_f32.powf(dt * 60.0);

    weapon.cooldown_left = (weapon.cooldown_left - dt).max(0.0);
    weapon.missile_cooldown_left = (weapon.missile_cooldown_left - dt).max(0.0);
    weapon.laser_cooldown_left = (weapon.laser_cooldown_left - dt).max(0.0);

    let mut nearest_target: Option<(Entity, Vec2, f32)> = None;
    let mut nearest_dist_sq = 420.0_f32 * 420.0_f32;

    for (entity, target) in &asteroid_query {
        let target_pos = target.translation.truncate();
        let dist_sq = ship_pos.distance_squared(target_pos);
        if dist_sq < nearest_dist_sq {
            nearest_dist_sq = dist_sq;
            nearest_target = Some((entity, target_pos, dist_sq));
        }
    }

    for (entity, target) in &boss_query {
        let target_pos = target.translation.truncate();
        let dist_sq = ship_pos.distance_squared(target_pos);
        if dist_sq < nearest_dist_sq {
            nearest_dist_sq = dist_sq;
            nearest_target = Some((entity, target_pos, dist_sq));
        }
    }

    if let Some((target_entity, target_pos, target_dist_sq)) = nearest_target {
        let fire_dir = (target_pos - ship_pos).normalize_or_zero();
        if fire_dir.length_squared() > 0.0 {
            if weapon.cooldown_left <= 0.0 {
                let damage = player_damage(upgrades.damage, &meta);
                let angle = fire_dir.y.atan2(fire_dir.x) - std::f32::consts::FRAC_PI_2;

                activate_bullet_from_pool(
                    &mut commands,
                    &mut pools,
                    &assets,
                    transform.translation + fire_dir.extend(0.0) * 24.0,
                    Quat::from_rotation_z(angle),
                    velocity.0 + fire_dir * 640.0,
                    Bullet {
                        damage,
                        life_left: 1.4,
                        radius: 5.0,
                        speed: 640.0,
                        turn_rate: 0.0,
                        splash_radius: 0.0,
                        kind: ProjectileKind::Gun,
                    },
                );

                weapon.cooldown_left = fire_cooldown(upgrades.fire_rate);
            }

            if weapon.missile_cooldown_left <= 0.0 {
                let missile_damage = player_damage(upgrades.damage, &meta)
                    * (1.15 + upgrades.missile as f32 * 0.12);
                let missile_speed = missile_speed(upgrades.missile);
                let angle = fire_dir.y.atan2(fire_dir.x) - std::f32::consts::FRAC_PI_2;

                activate_bullet_from_pool(
                    &mut commands,
                    &mut pools,
                    &assets,
                    transform.translation + fire_dir.extend(0.0) * 18.0,
                    Quat::from_rotation_z(angle),
                    velocity.0 + fire_dir * missile_speed,
                    Bullet {
                        damage: missile_damage,
                        life_left: 2.8,
                        radius: 8.0,
                        speed: missile_speed,
                        turn_rate: missile_turn_rate(upgrades.missile),
                        splash_radius: missile_splash_radius(upgrades.missile),
                        kind: ProjectileKind::Missile,
                    },
                );

                weapon.missile_cooldown_left = missile_fire_cooldown(upgrades.missile);
            }

            if weapon.laser_cooldown_left <= 0.0 {
                let laser_range_sq = laser_range(upgrades.laser).powi(2);
                if target_dist_sq <= laser_range_sq {
                    let laser_damage = player_damage(upgrades.damage, &meta)
                        * (1.35 + upgrades.laser as f32 * 0.2);

                    laser_events.send(LaserHitEvent {
                        target: target_entity,
                        damage: laser_damage,
                        from: ship_pos,
                        to: target_pos,
                    });

                    weapon.laser_cooldown_left = laser_fire_cooldown(upgrades.laser);
                }
            }
        }
    }
}

fn cursor_world_position(
    windows: &Query<&Window, With<PrimaryWindow>>,
    camera_query: &Query<(&Camera, &GlobalTransform), (With<Camera2d>, With<InGameEntity>)>,
) -> Option<Vec2> {
    let window = windows.get_single().ok()?;
    let cursor_position = window.cursor_position()?;
    let (camera, camera_transform) = camera_query.get_single().ok()?;
    camera.viewport_to_world_2d(camera_transform, cursor_position)
}
fn asteroid_spawner_system(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<RunState>,
    assets: Res<GameAssets>,
    mut spawns: ResMut<SpawnControllers>,
    mut rng: ResMut<GameRng>,
) {
    if run.boss_active {
        return;
    }

    let interval = asteroid_spawn_interval(run.stage);
    spawns
        .asteroid_timer
        .set_duration(std::time::Duration::from_secs_f32(interval));
    spawns.asteroid_timer.tick(time.delta());

    if !spawns.asteroid_timer.just_finished() {
        return;
    }

    let side = rng.0.gen_range(0..4);
    let pos = match side {
        0 => Vec2::new(COMBAT_LEFT + 10.0, rng.0.gen_range(COMBAT_BOTTOM..COMBAT_TOP)),
        1 => Vec2::new(COMBAT_RIGHT - 10.0, rng.0.gen_range(COMBAT_BOTTOM..COMBAT_TOP)),
        2 => Vec2::new(rng.0.gen_range(COMBAT_LEFT..COMBAT_RIGHT), COMBAT_TOP - 10.0),
        _ => Vec2::new(rng.0.gen_range(COMBAT_LEFT..COMBAT_RIGHT), COMBAT_BOTTOM + 10.0),
    };

    let to_center = (Vec2::new(0.0, 200.0) - pos).normalize_or_zero();
    let jitter = Vec2::new(rng.0.gen_range(-0.7..0.7), rng.0.gen_range(-0.7..0.7));
    let speed = rng.0.gen_range(65.0..130.0) + run.stage as f32 * 4.0;
    let velocity = (to_center + jitter).normalize_or_zero() * speed;

    spawn_asteroid(&mut commands, &assets, AsteroidTier::Large, pos, velocity);
}

fn stage_progression_system(mut commands: Commands, assets: Res<GameAssets>, mut run: ResMut<RunState>) {
    if run.boss_active {
        return;
    }

    let stage_goal = 16 + run.stage * 4;
    if run.kills_in_stage < stage_goal {
        return;
    }

    run.kills_in_stage = 0;
    run.stage = run.stage.saturating_add(1);

    if run.stage % 5 == 0 {
        run.boss_active = true;
        spawn_boss(&mut commands, &assets, run.stage);
    }
}

fn apply_combat_velocity_system(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Velocity), (With<CombatMotion>, Without<PlinkoBall>, Without<PoolInactive>)>,
) {
    let dt = time.delta_seconds();
    for (mut transform, velocity) in &mut query {
        transform.translation += velocity.extend(0.0) * dt;
    }
}

fn wrap_combat_entities_system(mut query: Query<&mut Transform, (With<WrapCombat>, Without<PoolInactive>)>) {
    for mut transform in &mut query {
        if transform.translation.x > COMBAT_RIGHT {
            transform.translation.x = COMBAT_LEFT;
        }
        if transform.translation.x < COMBAT_LEFT {
            transform.translation.x = COMBAT_RIGHT;
        }
        if transform.translation.y > COMBAT_TOP {
            transform.translation.y = COMBAT_BOTTOM;
        }
        if transform.translation.y < COMBAT_BOTTOM {
            transform.translation.y = COMBAT_TOP;
        }
    }
}

fn bullet_lifetime_system(
    mut commands: Commands,
    time: Res<Time>,
    mut pools: ResMut<EntityPools>,
    mut query: Query<(Entity, &mut Bullet), Without<PoolInactive>>,
) {
    let dt = time.delta_seconds();
    for (entity, mut bullet) in &mut query {
        bullet.life_left -= dt;
        if bullet.life_left <= 0.0 {
            deactivate_bullet_to_pool(&mut commands, &mut pools, entity);
        }
    }
}

fn missile_guidance_system(
    time: Res<Time>,
    asteroid_query: Query<&Transform, (With<Asteroid>, Without<Bullet>)>,
    boss_query: Query<&Transform, (With<Boss>, Without<Bullet>)>,
    mut missile_query: Query<
        (&mut Transform, &mut Velocity, &Bullet),
        (Without<PoolInactive>, Without<Asteroid>, Without<Boss>),
    >,
) {
    let dt = time.delta_seconds();

    for (mut transform, mut velocity, bullet) in &mut missile_query {
        if bullet.kind != ProjectileKind::Missile {
            continue;
        }

        let missile_pos = transform.translation.truncate();
        let mut nearest: Option<Vec2> = None;
        let mut nearest_dist_sq = 720.0_f32 * 720.0_f32;

        for target in &asteroid_query {
            let target_pos = target.translation.truncate();
            let dist_sq = missile_pos.distance_squared(target_pos);
            if dist_sq < nearest_dist_sq {
                nearest_dist_sq = dist_sq;
                nearest = Some(target_pos);
            }
        }

        for target in &boss_query {
            let target_pos = target.translation.truncate();
            let dist_sq = missile_pos.distance_squared(target_pos);
            if dist_sq < nearest_dist_sq {
                nearest_dist_sq = dist_sq;
                nearest = Some(target_pos);
            }
        }

        if let Some(target_pos) = nearest {
            let desired_dir = (target_pos - missile_pos).normalize_or_zero();
            if desired_dir.length_squared() > 0.0 {
                let current_dir = velocity.normalize_or_zero();
                let steer = (bullet.turn_rate * dt).clamp(0.0, 1.0);
                let new_dir = current_dir.lerp(desired_dir, steer).normalize_or_zero();

                if new_dir.length_squared() > 0.0 {
                    velocity.0 = new_dir * bullet.speed;
                    let angle = new_dir.y.atan2(new_dir.x) - std::f32::consts::FRAC_PI_2;
                    transform.rotation = Quat::from_rotation_z(angle);
                }
            }
        }
    }
}

fn laser_beam_lifetime_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut LaserBeam)>,
) {
    let dt = time.delta_seconds();
    for (entity, mut beam) in &mut query {
        beam.life_left -= dt;
        if beam.life_left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn apply_laser_hits_system(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut events: EventReader<LaserHitEvent>,
    mut asteroid_query: Query<&mut Asteroid>,
    mut boss_query: Query<&mut Boss>,
) {
    for event in events.read() {
        if let Ok(mut asteroid) = asteroid_query.get_mut(event.target) {
            asteroid.hp -= event.damage;
        }

        if let Ok(mut boss) = boss_query.get_mut(event.target) {
            boss.hp -= event.damage;
        }

        let delta = event.to - event.from;
        let length = delta.length().max(2.0);
        let angle = delta.y.atan2(delta.x);
        let center = (event.from + event.to) * 0.5;

        commands.spawn((
            SpriteBundle {
                texture: assets.laser_beam.clone(),
                sprite: Sprite {
                    color: Color::srgba(0.55, 0.95, 1.0, 0.92),
                    custom_size: Some(Vec2::new(length, 7.0)),
                    ..default()
                },
                transform: Transform {
                    translation: Vec3::new(center.x, center.y, 5.5),
                    rotation: Quat::from_rotation_z(angle),
                    ..default()
                },
                ..default()
            },
            LaserBeam { life_left: 0.08 },
            InGameEntity,
        ));
    }
}

fn projectile_hits_system(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut rng: ResMut<GameRng>,
    mut pools: ResMut<EntityPools>,
    mut run: ResMut<RunState>,
    mut wallet: ResMut<Wallet>,
    mut crates: ResMut<LootCrates>,
    mut queue: ResMut<OreQueue>,
    bullet_query: Query<(Entity, &Transform, &Bullet), Without<PoolInactive>>,
    mut asteroid_query: Query<(Entity, &Transform, &Velocity, &mut Asteroid)>,
    mut boss_query: Query<(Entity, &Transform, &mut Boss)>,
) {
    let bullets: Vec<(Entity, Vec2, f32, f32, ProjectileKind, f32)> = bullet_query
        .iter()
        .map(|(entity, transform, bullet)| {
            (
                entity,
                transform.translation.truncate(),
                bullet.radius,
                bullet.damage,
                bullet.kind,
                bullet.splash_radius,
            )
        })
        .collect();

    if bullets.is_empty() && asteroid_query.iter().all(|(_, _, _, a)| a.hp > 0.0) {
        return;
    }

    let mut consumed_bullets: HashSet<Entity> = HashSet::new();
    let mut explosions: Vec<(Vec2, f32, f32)> = Vec::new();

    if let Ok((boss_entity, boss_transform, mut boss)) = boss_query.get_single_mut() {
        let boss_radius = 44.0;

        for (bullet_entity, bullet_pos, bullet_radius, damage, kind, splash_radius) in &bullets {
            if consumed_bullets.contains(bullet_entity) {
                continue;
            }

            let distance_sq = bullet_pos.distance_squared(boss_transform.translation.truncate());
            let hit_radius = boss_radius + *bullet_radius;

            if distance_sq <= hit_radius * hit_radius {
                consumed_bullets.insert(*bullet_entity);
                boss.hp -= *damage;

                if *kind == ProjectileKind::Missile && *splash_radius > 0.0 {
                    explosions.push((*bullet_pos, *splash_radius, *damage * 0.65));
                }
            }
        }

        for (center, radius, explosion_damage) in &explosions {
            let distance_sq = center.distance_squared(boss_transform.translation.truncate());
            let hit_radius = boss_radius + *radius;
            if distance_sq <= hit_radius * hit_radius {
                boss.hp -= *explosion_damage * 0.55;
            }
        }

        if boss.hp <= 0.0 {
            commands.entity(boss_entity).despawn();
            run.boss_active = false;
            run.stage = run.stage.saturating_add(1);
            wallet.boss_tokens = wallet.boss_tokens.saturating_add(1);
            crates.count = crates.count.saturating_add(1);
            queue.pending.push_back(8 + run.stage / 2);
        }
    }

    let asteroid_count = asteroid_query.iter().count();
    let mut destroyed: Vec<(Entity, AsteroidTier, Vec2, Vec2)> = Vec::new();
    let mut destroyed_entities: HashSet<Entity> = HashSet::new();

    for (entity, transform, velocity, mut asteroid) in &mut asteroid_query {
        let radius = asteroid_radius(asteroid.tier);
        let asteroid_pos = transform.translation.truncate();

        if asteroid.hp <= 0.0 {
            if destroyed_entities.insert(entity) {
                destroyed.push((entity, asteroid.tier, asteroid_pos, velocity.0));
            }
            continue;
        }

        for (bullet_entity, bullet_pos, bullet_radius, damage, kind, splash_radius) in &bullets {
            if consumed_bullets.contains(bullet_entity) {
                continue;
            }

            let distance_sq = asteroid_pos.distance_squared(*bullet_pos);
            let hit_radius = radius + *bullet_radius;

            if distance_sq <= hit_radius * hit_radius {
                consumed_bullets.insert(*bullet_entity);
                asteroid.hp -= *damage;

                if *kind == ProjectileKind::Missile && *splash_radius > 0.0 {
                    explosions.push((*bullet_pos, *splash_radius, *damage * 0.65));
                }

                if asteroid.hp <= 0.0 && destroyed_entities.insert(entity) {
                    destroyed.push((entity, asteroid.tier, asteroid_pos, velocity.0));
                }
                break;
            }
        }
    }

    for (center, radius, explosion_damage) in &explosions {
        for (entity, transform, velocity, mut asteroid) in &mut asteroid_query {
            if destroyed_entities.contains(&entity) {
                continue;
            }

            let asteroid_pos = transform.translation.truncate();
            let hit_radius = radius + asteroid_radius(asteroid.tier);
            let distance_sq = center.distance_squared(asteroid_pos);
            if distance_sq <= hit_radius * hit_radius {
                asteroid.hp -= *explosion_damage;
                if asteroid.hp <= 0.0 && destroyed_entities.insert(entity) {
                    destroyed.push((entity, asteroid.tier, asteroid_pos, velocity.0));
                }
            }
        }
    }

    for bullet_entity in consumed_bullets {
        deactivate_bullet_to_pool(&mut commands, &mut pools, bullet_entity);
    }

    for (entity, tier, position, inherited_velocity) in destroyed {
        commands.entity(entity).despawn();
        run.score = run.score.saturating_add(asteroid_score(tier));
        run.kills_in_stage = run.kills_in_stage.saturating_add(1);

        if let Some(next_tier) = next_asteroid_tier(tier) {
            let split_count = if asteroid_count >= ASTEROID_SOFT_CAP { 1 } else { 2 };

            for index in 0..split_count {
                let base_angle = rng.0.gen_range(0.0..std::f32::consts::TAU);
                let side = if index == 0 { -1.0 } else { 1.0 };
                let impulse = Vec2::from_angle(base_angle + side * 1.15) * rng.0.gen_range(70.0..140.0);
                let child_velocity = inherited_velocity * 0.8 + impulse;
                spawn_asteroid(
                    &mut commands,
                    &assets,
                    next_tier,
                    position + impulse.normalize_or_zero() * 16.0,
                    child_velocity,
                );
            }
        } else {
            let amount = 1 + (run.stage / 4) + rng.0.gen_range(0..=2);
            let impulse = Vec2::from_angle(rng.0.gen_range(0.0..std::f32::consts::TAU))
                * rng.0.gen_range(25.0..90.0);

            activate_ore_from_pool(
                &mut commands,
                &mut pools,
                &assets,
                Vec3::new(position.x, position.y, 4.0),
                impulse,
                amount,
            );
        }
    }
}

fn ensure_boss_presence_system(
    mut commands: Commands,
    assets: Res<GameAssets>,
    run: Res<RunState>,
    boss_query: Query<Entity, With<Boss>>,
) {
    if run.boss_active && boss_query.is_empty() {
        spawn_boss(&mut commands, &assets, run.stage.max(5));
    }
}

fn boss_movement_system(time: Res<Time>, mut boss_query: Query<&mut Transform, With<Boss>>) {
    let elapsed = time.elapsed_seconds();
    for mut transform in &mut boss_query {
        transform.translation.x = (elapsed * 0.75).sin() * 300.0;
        transform.translation.y = COMBAT_TOP - 70.0 + (elapsed * 1.3).cos() * 20.0;
    }
}

fn ore_magnet_system(
    mut commands: Commands,
    time: Res<Time>,
    upgrades: Res<Upgrades>,
    mut pools: ResMut<EntityPools>,
    mut run: ResMut<RunState>,
    mut queue: ResMut<OreQueue>,
    player_query: Query<&Transform, (With<Player>, Without<OreDrop>)>,
    mut ore_query: Query<(Entity, &Transform, &mut Velocity, &OreDrop), (With<OreDrop>, Without<PoolInactive>)>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };

    let dt = time.delta_seconds();
    let magnet_radius = 90.0 + upgrades.magnet as f32 * 28.0;

    for (entity, ore_transform, mut ore_velocity, ore) in &mut ore_query {
        let delta = player_transform.translation.truncate() - ore_transform.translation.truncate();
        let distance = delta.length();

        if distance <= magnet_radius {
            let attraction = delta.normalize_or_zero() * (140.0 + upgrades.magnet as f32 * 22.0) * dt;
            ore_velocity.0 += attraction;
            ore_velocity.0 *= 0.992;
        }

        if distance <= 14.0 {
            run.raw_ore_collected = run.raw_ore_collected.saturating_add(ore.amount as u64);
            queue.pending.push_back(ore.amount);
            deactivate_ore_to_pool(&mut commands, &mut pools, entity);
        }
    }
}

fn spawn_plinko_balls_system(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<RunState>,
    assets: Res<GameAssets>,
    upgrades: Res<Upgrades>,
    mut pools: ResMut<EntityPools>,
    mut queue: ResMut<OreQueue>,
    mut spawns: ResMut<SpawnControllers>,
    mut rng: ResMut<GameRng>,
) {
    let interval = plinko_spawn_interval(upgrades.auto_drop);
    spawns
        .plinko_spawn_timer
        .set_duration(std::time::Duration::from_secs_f32(interval));
    spawns.plinko_spawn_timer.tick(time.delta());

    if !spawns.plinko_spawn_timer.just_finished() {
        return;
    }

    let Some(raw_amount) = queue.pending.pop_front() else {
        return;
    };

    let base_value = raw_amount.saturating_mul(28 + run.stage.saturating_mul(5));

    let first_x = rng.0.gen_range(-170.0..170.0);
    activate_plinko_from_pool(&mut commands, &mut pools, &assets, &mut rng.0, base_value, first_x);

    let multiball_chance = (upgrades.processing as f32 * 0.02).clamp(0.0, 0.24);
    if rng.0.gen_bool(multiball_chance as f64) {
        let extra_value = (base_value as f32 * 0.6).max(1.0) as u32;
        let extra_x = rng.0.gen_range(-190.0..190.0);
        activate_plinko_from_pool(&mut commands, &mut pools, &assets, &mut rng.0, extra_value, extra_x);
    }
}

fn plinko_ball_physics_system(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Velocity, &PlinkoBall), Without<PoolInactive>>,
) {
    let dt = time.delta_seconds();
    for (mut transform, mut velocity, ball) in &mut query {
        velocity.y -= 900.0 * dt;
        velocity.x *= 0.998;
        transform.translation += velocity.extend(0.0) * dt;

        if transform.translation.x <= PLINKO_LEFT + ball.radius && velocity.x < 0.0 {
            transform.translation.x = PLINKO_LEFT + ball.radius;
            velocity.x = -velocity.x * 0.72;
        }

        if transform.translation.x >= PLINKO_RIGHT - ball.radius && velocity.x > 0.0 {
            transform.translation.x = PLINKO_RIGHT - ball.radius;
            velocity.x = -velocity.x * 0.72;
        }

        if transform.translation.y >= PLINKO_TOP - ball.radius && velocity.y > 0.0 {
            transform.translation.y = PLINKO_TOP - ball.radius;
            velocity.y = -velocity.y * 0.2;
        }
    }
}

fn plinko_pin_collision_system(
    pin_query: Query<(&Transform, &PlinkoPin), (Without<PlinkoBall>, Without<PoolInactive>)>,
    mut ball_query: Query<(&mut Transform, &mut Velocity, &mut PlinkoBall), (Without<PlinkoPin>, Without<PoolInactive>)>,
) {
    let pins: Vec<(Vec2, f32)> = pin_query
        .iter()
        .map(|(transform, pin)| (transform.translation.truncate(), pin.radius))
        .collect();

    for (mut ball_transform, mut ball_velocity, mut ball) in &mut ball_query {
        let mut ball_pos = ball_transform.translation.truncate();

        for (pin_pos, pin_radius) in &pins {
            let delta = ball_pos - *pin_pos;
            let min_distance = ball.radius + *pin_radius;
            let distance_sq = delta.length_squared();

            if distance_sq >= min_distance * min_distance {
                continue;
            }

            let distance = distance_sq.sqrt().max(0.0001);
            let normal = delta / distance;
            let penetration = min_distance - distance;

            ball_pos += normal * penetration;
            ball_transform.translation.x = ball_pos.x;
            ball_transform.translation.y = ball_pos.y;

            let normal_speed = ball_velocity.dot(normal);
            if normal_speed < 0.0 {
                ball_velocity.0 -= (1.0 + 0.75) * normal_speed * normal;
                ball.bounces = ball.bounces.saturating_add(1);
            }
        }
    }
}

fn resolve_plinko_slots_system(
    mut commands: Commands,
    plinko: Res<PlinkoConfig>,
    upgrades: Res<Upgrades>,
    meta: Res<MetaProgress>,
    mut pools: ResMut<EntityPools>,
    mut wallet: ResMut<Wallet>,
    ball_query: Query<(Entity, &Transform, &PlinkoBall), Without<PoolInactive>>,
) {
    let width = PLINKO_RIGHT - PLINKO_LEFT;

    for (entity, transform, ball) in &ball_query {
        if transform.translation.y > PLINKO_BOTTOM - ball.radius {
            continue;
        }

        let normalized = ((transform.translation.x - PLINKO_LEFT) / width).clamp(0.0, 0.9999);
        let index = (normalized * plinko.multipliers.len() as f32) as usize;
        let multiplier = plinko.multipliers[index] as f64;

        let processing_bonus = 1.0 + upgrades.processing as f64 * 0.35;
        let prestige_bonus = 1.0 + meta.prestige_level as f64 * 0.22 + meta.artifacts as f64 * 0.15;
        let bounce_bonus = 1.0 + (ball.bounces.min(40) as f64) * 0.025;

        let payout = ((ball.base_value as f64) * multiplier * processing_bonus * prestige_bonus * bounce_bonus)
            .max(1.0)
            .round() as u64;

        wallet.credits += BigUint::from(payout);
        deactivate_plinko_to_pool(&mut commands, &mut pools, entity);
    }
}

fn upgrade_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut wallet: ResMut<Wallet>,
    mut upgrades: ResMut<Upgrades>,
) {
    if keys.just_pressed(KeyCode::Digit1) {
        try_buy_upgrade(&mut wallet, &mut upgrades.damage, 50, (115, 100));
    }
    if keys.just_pressed(KeyCode::Digit2) {
        try_buy_upgrade(&mut wallet, &mut upgrades.fire_rate, 80, (120, 100));
    }
    if keys.just_pressed(KeyCode::Digit3) {
        try_buy_upgrade(&mut wallet, &mut upgrades.magnet, 75, (125, 100));
    }
    if keys.just_pressed(KeyCode::Digit4) {
        try_buy_upgrade(&mut wallet, &mut upgrades.processing, 120, (140, 100));
    }
    if keys.just_pressed(KeyCode::Digit5) {
        try_buy_upgrade(&mut wallet, &mut upgrades.auto_drop, 240, (150, 100));
    }
    if keys.just_pressed(KeyCode::Digit6) {
        try_buy_upgrade(&mut wallet, &mut upgrades.missile, 220, (135, 100));
    }
    if keys.just_pressed(KeyCode::Digit7) {
        try_buy_upgrade(&mut wallet, &mut upgrades.laser, 280, (145, 100));
    }

    if keys.just_pressed(KeyCode::KeyB) {
        buy_max_upgrade(&mut wallet, &mut upgrades.damage, 50, (115, 100), 80);
        buy_max_upgrade(&mut wallet, &mut upgrades.fire_rate, 80, (120, 100), 80);
        buy_max_upgrade(&mut wallet, &mut upgrades.magnet, 75, (125, 100), 80);
        buy_max_upgrade(&mut wallet, &mut upgrades.processing, 120, (140, 100), 80);
        buy_max_upgrade(&mut wallet, &mut upgrades.auto_drop, 240, (150, 100), 80);
        buy_max_upgrade(&mut wallet, &mut upgrades.missile, 220, (135, 100), 80);
        buy_max_upgrade(&mut wallet, &mut upgrades.laser, 280, (145, 100), 80);
    }
}

fn lootbox_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut wallet: ResMut<Wallet>,
    mut upgrades: ResMut<Upgrades>,
    mut meta: ResMut<MetaProgress>,
    mut crates: ResMut<LootCrates>,
    mut rng: ResMut<GameRng>,
) {
    if keys.just_pressed(KeyCode::KeyC) {
        let cost = exp_cost(700, 135, 100, crates.purchased);
        if wallet.credits >= cost {
            wallet.credits -= cost;
            crates.count = crates.count.saturating_add(1);
            crates.purchased = crates.purchased.saturating_add(1);
        }
    }

    if keys.just_pressed(KeyCode::KeyL) && crates.count > 0 {
        crates.count -= 1;
        roll_lootbox(&mut wallet, &mut upgrades, &mut meta, &mut rng.0);
    }

    if keys.just_pressed(KeyCode::KeyO) && crates.count > 0 {
        let amount = crates.count;
        crates.count = 0;
        for _ in 0..amount {
            roll_lootbox(&mut wallet, &mut upgrades, &mut meta, &mut rng.0);
        }
    }
}

fn save_load_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut wallet: ResMut<Wallet>,
    mut meta: ResMut<MetaProgress>,
    mut run: ResMut<RunState>,
    mut upgrades: ResMut<Upgrades>,
    mut crates: ResMut<LootCrates>,
    mut queue: ResMut<OreQueue>,
    mut flags: ResMut<SessionFlags>,
) {
    if keys.just_pressed(KeyCode::F5) {
        let save_data = SaveData {
            credits: wallet.credits.to_string(),
            boss_tokens: wallet.boss_tokens,
            prestige_level: meta.prestige_level,
            artifacts: meta.artifacts,
            stage: run.stage,
            kills_in_stage: run.kills_in_stage,
            boss_active: run.boss_active,
            raw_ore_collected: run.raw_ore_collected,
            score: run.score,
            upgrades: SaveUpgrades {
                damage: upgrades.damage,
                fire_rate: upgrades.fire_rate,
                magnet: upgrades.magnet,
                processing: upgrades.processing,
                auto_drop: upgrades.auto_drop,
                missile: upgrades.missile,
                laser: upgrades.laser,
            },
            loot_count: crates.count,
            loot_purchased: crates.purchased,
            ore_pending: queue.pending.iter().copied().collect(),
        };

        match serde_json::to_string_pretty(&save_data) {
            Ok(json) => match fs::write(SAVE_FILE_PATH, json) {
                Ok(_) => println!("[Save] saved to {}", SAVE_FILE_PATH),
                Err(err) => println!("[Save] write failed: {}", err),
            },
            Err(err) => println!("[Save] serialize failed: {}", err),
        }
    }

    if keys.just_pressed(KeyCode::F9) {
        match fs::read_to_string(SAVE_FILE_PATH) {
            Ok(raw) => match serde_json::from_str::<SaveData>(&raw) {
                Ok(data) => {
                    wallet.credits =
                        BigUint::parse_bytes(data.credits.as_bytes(), 10).unwrap_or_else(|| BigUint::from(0_u32));
                    wallet.boss_tokens = data.boss_tokens;

                    meta.prestige_level = data.prestige_level;
                    meta.artifacts = data.artifacts;

                    run.stage = data.stage.max(1);
                    run.kills_in_stage = data.kills_in_stage;
                    run.boss_active = data.boss_active;
                    run.raw_ore_collected = data.raw_ore_collected;
                    run.score = data.score;

                    upgrades.damage = data.upgrades.damage;
                    upgrades.fire_rate = data.upgrades.fire_rate;
                    upgrades.magnet = data.upgrades.magnet;
                    upgrades.processing = data.upgrades.processing;
                    upgrades.auto_drop = data.upgrades.auto_drop;
                    upgrades.missile = data.upgrades.missile;
                    upgrades.laser = data.upgrades.laser;

                    crates.count = data.loot_count;
                    crates.purchased = data.loot_purchased;

                    queue.pending = VecDeque::from(data.ore_pending);

                    flags.fresh_run = false;
                    flags.apply_prestige = false;
                    flags.pending_prestige_gain = 0;

                    println!("[Save] loaded from {}", SAVE_FILE_PATH);
                }
                Err(err) => println!("[Save] parse failed: {}", err),
            },
            Err(err) => println!("[Save] read failed: {}", err),
        }
    }
}
fn prestige_shortcut_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::KeyP) {
        next_state.set(AppState::Prestige);
    }
}

fn setup_prestige_menu(
    mut commands: Commands,
    assets: Res<GameAssets>,
    run: Res<RunState>,
    wallet: Res<Wallet>,
    meta: Res<MetaProgress>,
) {
    let gain = prestige_gain(&run, &wallet);

    let info = format!(
        "PRESTIGE CHAMBER\n\nCurrent Stage: {}\nCredits: {}\nEstimated Prestige Gain: +{}\n\nY: Confirm Prestige\nEsc: Back\n\nCurrent Meta\nPrestige Lv: {}   Artifacts: {}\n(Confirm resets current run resources/upgrades)",
        run.stage,
        format_biguint(&wallet.credits),
        gain,
        meta.prestige_level,
        meta.artifacts,
    );

    commands.spawn((Camera2dBundle::default(), PrestigeEntity));
    commands.spawn((
        TextBundle {
            text: Text::from_section(
                info,
                TextStyle {
                    font: assets.font.clone(),
                    font_size: 30.0,
                    color: Color::srgb(0.92, 0.96, 1.0),
                    ..default()
                },
            ),
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(34.0),
                top: Val::Px(24.0),
                ..default()
            },
            ..default()
        },
        PrestigeEntity,
        PrestigeText,
    ));
}

fn prestige_menu_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    run: Res<RunState>,
    wallet: Res<Wallet>,
    mut meta: ResMut<MetaProgress>,
    mut flags: ResMut<SessionFlags>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::InGame);
        return;
    }

    if keys.just_pressed(KeyCode::KeyY) {
        let gain = prestige_gain(&run, &wallet);
        meta.prestige_level = meta.prestige_level.saturating_add(gain);

        flags.apply_prestige = true;
        flags.pending_prestige_gain = gain;
        next_state.set(AppState::InGame);
    }
}

fn update_hud_system(
    run: Res<RunState>,
    wallet: Res<Wallet>,
    meta: Res<MetaProgress>,
    upgrades: Res<Upgrades>,
    queue: Res<OreQueue>,
    crates: Res<LootCrates>,
    plinko: Res<PlinkoConfig>,
    boss_query: Query<&Boss>,
    mut hud_query: Query<&mut Text, With<HudText>>,
) {
    let Ok(mut text) = hud_query.get_single_mut() else {
        return;
    };

    let damage_cost = exp_cost(50, 115, 100, upgrades.damage);
    let fire_rate_cost = exp_cost(80, 120, 100, upgrades.fire_rate);
    let magnet_cost = exp_cost(75, 125, 100, upgrades.magnet);
    let processing_cost = exp_cost(120, 140, 100, upgrades.processing);
    let auto_cost = exp_cost(240, 150, 100, upgrades.auto_drop);
    let missile_cost = exp_cost(220, 135, 100, upgrades.missile);
    let laser_cost = exp_cost(280, 145, 100, upgrades.laser);
    let crate_cost = exp_cost(700, 135, 100, crates.purchased);

    let boss_line = if let Ok(boss) = boss_query.get_single() {
        format!("Boss HP: {:.0}/{:.0}", boss.hp.max(0.0), boss.max_hp)
    } else {
        "Boss HP: -".to_string()
    };

    let center_multiplier = plinko.multipliers[plinko.multipliers.len() / 2];

    text.sections[0].value = format!(
        "Stage: {}   Kills: {}   Score: {}\nCredits: {}   Boss Tokens: {}   Artifacts: {}   Crates: {}\nRaw Ore: {}   Pending Plinko Balls: {}   {}\nPlinko Center Multiplier: x{}\n\n[Upgrade] 1 Damage Lv{} (cost {})  |  2 Fire Lv{} (cost {})\n[Upgrade] 3 Magnet Lv{} (cost {})  |  4 Processing Lv{} (cost {})  |  5 AutoDrop Lv{} (cost {})\n[Weapon ] 6 Missile Lv{} (cost {})  |  7 Laser Lv{} (cost {})\n[B] Buy Max  |  [C] Buy Crate (cost {})  |  [L] Open One  |  [O] Open All  |  [P] Prestige\n[F5] Save  |  [F9] Load\nMove: Mouse follow  |  Attack: Auto-target / Missile / Laser Hitscan",
        run.stage,
        run.kills_in_stage,
        run.score,
        format_biguint(&wallet.credits),
        wallet.boss_tokens,
        meta.artifacts,
        crates.count,
        run.raw_ore_collected,
        queue.pending.len(),
        boss_line,
        trim_multiplier(center_multiplier),
        upgrades.damage,
        format_biguint(&damage_cost),
        upgrades.fire_rate,
        format_biguint(&fire_rate_cost),
        upgrades.magnet,
        format_biguint(&magnet_cost),
        upgrades.processing,
        format_biguint(&processing_cost),
        upgrades.auto_drop,
        format_biguint(&auto_cost),
        upgrades.missile,
        format_biguint(&missile_cost),
        upgrades.laser,
        format_biguint(&laser_cost),
        format_biguint(&crate_cost),
    );
}

fn cleanup_state<T: Component>(mut commands: Commands, query: Query<Entity, With<T>>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}

fn initialize_entity_pools(commands: &mut Commands, pools: &mut EntityPools, assets: &GameAssets) {
    for _ in 0..220 {
        let entity = commands
            .spawn((
                SpriteBundle {
                    texture: assets.bullet.clone(),
                    sprite: Sprite {
                        color: Color::WHITE,
                        custom_size: Some(Vec2::new(8.0, 20.0)),
                        ..default()
                    },
                    transform: Transform::from_xyz(9999.0, 9999.0, -50.0),
                    visibility: Visibility::Hidden,
                    ..default()
                },
                Bullet {
                    damage: 0.0,
                    life_left: 0.0,
                    radius: 5.0,
                    speed: 0.0,
                    turn_rate: 0.0,
                    splash_radius: 0.0,
                    kind: ProjectileKind::Gun,
                },
                Velocity(Vec2::ZERO),
                CombatMotion,
                WrapCombat,
                PoolInactive,
                InGameEntity,
            ))
            .id();
        pools.bullets.push(entity);
    }

    for _ in 0..180 {
        let entity = commands
            .spawn((
                SpriteBundle {
                    texture: assets.ore.clone(),
                    sprite: Sprite {
                        color: Color::WHITE,
                        custom_size: Some(Vec2::new(20.0, 20.0)),
                        ..default()
                    },
                    transform: Transform::from_xyz(9999.0, 9999.0, -50.0),
                    visibility: Visibility::Hidden,
                    ..default()
                },
                OreDrop { amount: 0 },
                Velocity(Vec2::ZERO),
                CombatMotion,
                WrapCombat,
                PoolInactive,
                InGameEntity,
            ))
            .id();
        pools.ore.push(entity);
    }

    for _ in 0..260 {
        let entity = commands
            .spawn((
                SpriteBundle {
                    texture: assets.plinko_ball.clone(),
                    sprite: Sprite {
                        color: Color::WHITE,
                        custom_size: Some(Vec2::splat(14.0)),
                        ..default()
                    },
                    transform: Transform::from_xyz(9999.0, 9999.0, -50.0),
                    visibility: Visibility::Hidden,
                    ..default()
                },
                PlinkoBall {
                    radius: 5.5,
                    base_value: 0,
                    bounces: 0,
                },
                Velocity(Vec2::ZERO),
                PoolInactive,
                InGameEntity,
            ))
            .id();
        pools.plinko.push(entity);
    }
}
fn activate_bullet_from_pool(
    commands: &mut Commands,
    pools: &mut EntityPools,
    assets: &GameAssets,
    position: Vec3,
    rotation: Quat,
    velocity: Vec2,
    bullet: Bullet,
) {
    let (texture, size, color) = match bullet.kind {
        ProjectileKind::Gun => (assets.bullet.clone(), Vec2::new(8.0, 22.0), Color::WHITE),
        ProjectileKind::Missile => (
            assets.missile.clone(),
            Vec2::new(16.0, 26.0),
            Color::srgba(1.0, 0.95, 0.95, 1.0),
        ),
    };

    if let Some(entity) = pools.bullets.pop() {
        commands.entity(entity).insert((
            Transform {
                translation: position,
                rotation,
                ..default()
            },
            Visibility::Visible,
            texture,
            Sprite {
                color,
                custom_size: Some(size),
                ..default()
            },
            Velocity(velocity),
            bullet,
        ));
        commands.entity(entity).remove::<PoolInactive>();
        return;
    }

    commands.spawn((
        SpriteBundle {
            texture,
            sprite: Sprite {
                color,
                custom_size: Some(size),
                ..default()
            },
            transform: Transform {
                translation: position,
                rotation,
                ..default()
            },
            ..default()
        },
        bullet,
        Velocity(velocity),
        CombatMotion,
        WrapCombat,
        InGameEntity,
    ));
}
fn deactivate_bullet_to_pool(commands: &mut Commands, pools: &mut EntityPools, entity: Entity) {
    if pools.bullets.contains(&entity) {
        return;
    }

    commands.entity(entity).insert((
        PoolInactive,
        Visibility::Hidden,
        Transform::from_xyz(9999.0, 9999.0, -50.0),
        Velocity(Vec2::ZERO),
    ));
    pools.bullets.push(entity);
}

fn activate_ore_from_pool(
    commands: &mut Commands,
    pools: &mut EntityPools,
    assets: &GameAssets,
    position: Vec3,
    velocity: Vec2,
    amount: u32,
) {
    if let Some(entity) = pools.ore.pop() {
        commands.entity(entity).insert((
            Transform {
                translation: position,
                ..default()
            },
            Visibility::Visible,
            assets.ore.clone(),
            Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::new(20.0, 20.0)),
                ..default()
            },
            Velocity(velocity),
            OreDrop { amount },
        ));
        commands.entity(entity).remove::<PoolInactive>();
        return;
    }

    commands.spawn((
        SpriteBundle {
            texture: assets.ore.clone(),
            sprite: Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::new(20.0, 20.0)),
                ..default()
            },
            transform: Transform::from_translation(position),
            ..default()
        },
        OreDrop { amount },
        Velocity(velocity),
        CombatMotion,
        WrapCombat,
        InGameEntity,
    ));
}
fn deactivate_ore_to_pool(commands: &mut Commands, pools: &mut EntityPools, entity: Entity) {
    if pools.ore.contains(&entity) {
        return;
    }

    commands.entity(entity).insert((
        PoolInactive,
        Visibility::Hidden,
        Transform::from_xyz(9999.0, 9999.0, -50.0),
        Velocity(Vec2::ZERO),
    ));
    pools.ore.push(entity);
}

fn activate_plinko_from_pool(
    commands: &mut Commands,
    pools: &mut EntityPools,
    assets: &GameAssets,
    rng: &mut SmallRng,
    base_value: u32,
    x_offset: f32,
) {
    let velocity = Vec2::new(rng.gen_range(-20.0..20.0), rng.gen_range(-15.0..0.0));

    if let Some(entity) = pools.plinko.pop() {
        commands.entity(entity).insert((
            Transform::from_xyz(x_offset, PLINKO_TOP - 10.0, 4.0),
            Visibility::Visible,
            assets.plinko_ball.clone(),
            Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::splat(14.0)),
                ..default()
            },
            Velocity(velocity),
            PlinkoBall {
                radius: 5.5,
                base_value,
                bounces: 0,
            },
        ));
        commands.entity(entity).remove::<PoolInactive>();
        return;
    }

    commands.spawn((
        SpriteBundle {
            texture: assets.plinko_ball.clone(),
            sprite: Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::splat(14.0)),
                ..default()
            },
            transform: Transform::from_xyz(x_offset, PLINKO_TOP - 10.0, 4.0),
            ..default()
        },
        PlinkoBall {
            radius: 5.5,
            base_value,
            bounces: 0,
        },
        Velocity(velocity),
        InGameEntity,
    ));
}
fn deactivate_plinko_to_pool(commands: &mut Commands, pools: &mut EntityPools, entity: Entity) {
    if pools.plinko.contains(&entity) {
        return;
    }

    commands.entity(entity).insert((
        PoolInactive,
        Visibility::Hidden,
        Transform::from_xyz(9999.0, 9999.0, -50.0),
        Velocity(Vec2::ZERO),
    ));
    pools.plinko.push(entity);
}
fn spawn_asteroid(commands: &mut Commands, assets: &GameAssets, tier: AsteroidTier, position: Vec2, velocity: Vec2) {
    let radius = asteroid_radius(tier);
    let texture = match tier {
        AsteroidTier::Large => assets.asteroid_large.clone(),
        AsteroidTier::Medium => assets.asteroid_medium.clone(),
        AsteroidTier::Small => assets.asteroid_small.clone(),
    };

    commands.spawn((
        SpriteBundle {
            texture,
            sprite: Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::splat(radius * 2.0)),
                ..default()
            },
            transform: Transform::from_xyz(position.x, position.y, 3.0),
            ..default()
        },
        Asteroid {
            tier,
            hp: asteroid_hp(tier),
        },
        Velocity(velocity),
        CombatMotion,
        WrapCombat,
        InGameEntity,
    ));
}
fn spawn_boss(commands: &mut Commands, assets: &GameAssets, stage: u32) {
    let hp = 480.0 + stage as f32 * 80.0;
    commands.spawn((
        SpriteBundle {
            texture: assets.boss.clone(),
            sprite: Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::new(104.0, 76.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, COMBAT_TOP - 70.0, 3.5),
            ..default()
        },
        Boss { hp, max_hp: hp },
        InGameEntity,
    ));
}
fn asteroid_radius(tier: AsteroidTier) -> f32 {
    match tier {
        AsteroidTier::Large => 36.0,
        AsteroidTier::Medium => 24.0,
        AsteroidTier::Small => 14.0,
    }
}

fn asteroid_hp(tier: AsteroidTier) -> f32 {
    match tier {
        AsteroidTier::Large => 52.0,
        AsteroidTier::Medium => 26.0,
        AsteroidTier::Small => 12.0,
    }
}

fn asteroid_score(tier: AsteroidTier) -> u64 {
    match tier {
        AsteroidTier::Large => 20,
        AsteroidTier::Medium => 40,
        AsteroidTier::Small => 80,
    }
}

fn next_asteroid_tier(tier: AsteroidTier) -> Option<AsteroidTier> {
    match tier {
        AsteroidTier::Large => Some(AsteroidTier::Medium),
        AsteroidTier::Medium => Some(AsteroidTier::Small),
        AsteroidTier::Small => None,
    }
}

fn asteroid_spawn_interval(stage: u32) -> f32 {
    (1.6 - stage as f32 * 0.04).clamp(0.34, 1.6)
}

fn plinko_spawn_interval(level: u32) -> f32 {
    (0.45 * 0.9_f32.powi(level as i32)).clamp(0.07, 0.45)
}

fn player_damage(level: u32, meta: &MetaProgress) -> f32 {
    12.0 + level as f32 * 4.5 + meta.prestige_level as f32 * 2.0 + meta.artifacts as f32 * 3.0
}

fn fire_cooldown(level: u32) -> f32 {
    (0.34 * 0.92_f32.powi(level as i32)).clamp(0.06, 0.34)
}

fn missile_fire_cooldown(level: u32) -> f32 {
    (1.9 * 0.92_f32.powi(level as i32)).clamp(0.28, 1.9)
}

fn missile_speed(level: u32) -> f32 {
    360.0 + level as f32 * 18.0
}

fn missile_turn_rate(level: u32) -> f32 {
    2.2 + level as f32 * 0.33
}

fn missile_splash_radius(level: u32) -> f32 {
    26.0 + level as f32 * 4.0
}

fn laser_fire_cooldown(level: u32) -> f32 {
    (1.15 * 0.9_f32.powi(level as i32)).clamp(0.12, 1.15)
}

fn laser_range(level: u32) -> f32 {
    420.0 + level as f32 * 36.0
}
fn starting_credits(meta: &MetaProgress) -> BigUint {
    BigUint::from(250_u32 + meta.prestige_level * 140 + meta.artifacts * 220)
}

fn prestige_gain(run: &RunState, wallet: &Wallet) -> u32 {
    let digits = wallet.credits.to_string().len() as u32;
    let from_stage = run.stage / 5;
    let from_digits = digits.saturating_sub(3) / 2;
    (from_stage + from_digits).max(1)
}

fn exp_cost(base: u64, ratio_num: u32, ratio_den: u32, level: u32) -> BigUint {
    let mut cost = BigUint::from(base);
    let numerator = BigUint::from(ratio_num).pow(level);
    let denominator = BigUint::from(ratio_den).pow(level);
    cost *= numerator;
    cost /= denominator;
    if cost.is_zero() {
        BigUint::from(1_u32)
    } else {
        cost
    }
}

fn try_buy_upgrade(
    wallet: &mut Wallet,
    level: &mut u32,
    base: u64,
    ratio: (u32, u32),
) -> bool {
    let cost = exp_cost(base, ratio.0, ratio.1, *level);
    if wallet.credits < cost {
        return false;
    }

    wallet.credits -= cost;
    *level = level.saturating_add(1);
    true
}

fn buy_max_upgrade(
    wallet: &mut Wallet,
    level: &mut u32,
    base: u64,
    ratio: (u32, u32),
    max_iterations: u32,
) {
    for _ in 0..max_iterations {
        if !try_buy_upgrade(wallet, level, base, ratio) {
            break;
        }
    }
}

fn roll_lootbox(
    wallet: &mut Wallet,
    upgrades: &mut Upgrades,
    meta: &mut MetaProgress,
    rng: &mut SmallRng,
) {
    let roll = rng.gen_range(0.0..1.0);

    if roll < 0.55 {
        let bonus = rng.gen_range(200_u64..2200_u64);
        wallet.credits += BigUint::from(bonus);
    } else if roll < 0.8 {
        upgrades.damage = upgrades.damage.saturating_add(1);
    } else if roll < 0.95 {
        upgrades.processing = upgrades.processing.saturating_add(1);
    } else {
        meta.artifacts = meta.artifacts.saturating_add(1);
    }
}

fn trim_multiplier(multiplier: f32) -> String {
    if (multiplier.fract() - 0.0).abs() < f32::EPSILON {
        format!("{:.0}", multiplier)
    } else {
        format!("{:.1}", multiplier)
    }
}

fn format_biguint(value: &BigUint) -> String {
    let raw = value.to_string();
    if raw.len() <= 3 {
        return raw;
    }

    let units = [
        "", "K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "De", "Ud",
    ];
    let group = (raw.len() - 1) / 3;

    if group >= units.len() {
        let head = &raw[..3.min(raw.len())];
        return format!("{}e{}", head, raw.len() - 1);
    }

    let lead_len = raw.len() - group * 3;
    let lead = &raw[..lead_len];
    let decimals_end = (lead_len + 2).min(raw.len());
    let decimals = &raw[lead_len..decimals_end];

    if decimals.is_empty() {
        format!("{}{}", lead, units[group])
    } else {
        format!("{}.{}{}", lead, decimals, units[group])
    }
}




































