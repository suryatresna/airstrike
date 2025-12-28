pub use bevy::prelude::*;
pub use bevy::window::WindowResolution;
pub use rand::Rng;
pub use serde::{Deserialize, Serialize};
pub use std::fs;

// Constants
pub const PLAYER_SPEED: f32 = 10.0;
const LASER_SPEED: f32 = 30.0;
const LASER_LIFETIME: f32 = 3.0;
const ENEMY_SPEED_BASE: f32 = 5.0;
const SPAWN_DISTANCE: f32 = 50.0;
const MAX_AMMO: u32 = 30;
const RELOAD_TIME: f32 = 2.0;
const POINTS_PER_KILL: u32 = 100;
const DIFFICULTY_THRESHOLD: u32 = 500;

// Game States
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

// Components
#[derive(Component)]
struct Player {
    health: f32,
    ammo: u32,
    reload_timer: f32,
    is_reloading: bool,
}

#[derive(Component)]
struct Enemy {
    speed: f32,
    points_value: u32,
}

#[derive(Component)]
struct Laser {
    lifetime: f32,
    from_player: bool,
}

#[derive(Component)]
struct MainCamera;

// Resources
#[derive(Resource)]
struct GameScore {
    current: u32,
    high_score: u32,
    enemies_destroyed: u32,
    shots_fired: u32,
    shots_hit: u32,
    survival_time: f32,
}

#[derive(Resource)]
struct DifficultyLevel {
    level: u32,
    enemy_spawn_timer: Timer,
    enemies_per_wave: u32,
}

#[derive(Resource, Serialize, Deserialize)]
struct Leaderboard {
    scores: Vec<LeaderboardEntry>,
}

#[derive(Serialize, Deserialize, Clone)]
struct LeaderboardEntry {
    score: u32,
    enemies: u32,
    accuracy: f32,
    survival_time: f32,
}

// UI Components
#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct AmmoText;

#[derive(Component)]
struct HealthText;

#[derive(Component)]
struct MenuUI;

#[derive(Component)]
struct GameOverUI;

pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "AirFighter - Minimalist 3D Combat".to_string(),
                resolution: WindowResolution::new(720, 1280), // Mobile portrait
                ..default()
            }),
            ..default()
        }))
        .init_state::<GameState>()
        .insert_resource(GameScore {
            current: 0,
            high_score: load_high_score(),
            enemies_destroyed: 0,
            shots_fired: 0,
            shots_hit: 0,
            survival_time: 0.0,
        })
        .insert_resource(DifficultyLevel {
            level: 1,
            enemy_spawn_timer: Timer::from_seconds(3.0, TimerMode::Repeating),
            enemies_per_wave: 1,
        })
        .add_systems(Startup, setup)
        .add_systems(OnEnter(GameState::Menu), setup_menu)
        .add_systems(OnExit(GameState::Menu), cleanup_menu)
        .add_systems(OnEnter(GameState::Playing), setup_game)
        .add_systems(OnExit(GameState::Playing), cleanup_game)
        .add_systems(OnEnter(GameState::GameOver), setup_game_over)
        .add_systems(OnExit(GameState::GameOver), cleanup_game_over)
        .add_systems(
            Update,
            menu_system.run_if(in_state(GameState::Menu)),
        )
        .add_systems(
            Update,
            (
                player_movement,
                touch_movement,
                player_shooting,
                player_reload,
                laser_movement,
                laser_cleanup,
                enemy_spawning,
                enemy_movement,
                collision_detection,
                update_difficulty,
                update_ui,
                camera_follow,
                check_game_over,
            )
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(
            Update,
            game_over_system.run_if(in_state(GameState::GameOver)),
        )
        .run();
}

fn setup(mut commands: Commands) {
    // Spawn camera - third-person view behind player
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 8.0, 15.0).looking_at(Vec3::new(0.0, 0.0, -10.0), Vec3::Y),
        MainCamera,
    ));

    // Spawn directional light
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 10.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn setup_menu(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            MenuUI,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("🛩️ AIRFIGHTER\n\nMinimalist 3D\nCombat Simulator\n\nPress SPACE to Start\n\nControls:\nWASD/Arrows - Move\nSpace/Click - Fire\nR - Reload"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(Justify::Center),
            ));
        });
}

fn cleanup_menu(mut commands: Commands, query: Query<Entity, With<MenuUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn menu_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(GameState::Playing);
    }
}

fn setup_game(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut score: ResMut<GameScore>,
    mut difficulty: ResMut<DifficultyLevel>,
) {
    // Reset game state
    score.current = 0;
    score.enemies_destroyed = 0;
    score.shots_fired = 0;
    score.shots_hit = 0;
    score.survival_time = 0.0;
    difficulty.level = 1;
    difficulty.enemies_per_wave = 1;
    difficulty.enemy_spawn_timer = Timer::from_seconds(3.0, TimerMode::Repeating);

    // Spawn player (blue cube)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 0.5, 2.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.2, 0.5, 1.0))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Player {
            health: 100.0,
            ammo: MAX_AMMO,
            reload_timer: 0.0,
            is_reloading: false,
        },
    ));

    // Setup UI - Mobile optimized
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new("Score: 0"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                ScoreText,
            ));
            parent.spawn((
                Text::new("Ammo: 30/30"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                AmmoText,
            ));
            parent.spawn((
                Text::new("Health: 100"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.0, 1.0, 0.0)),
                HealthText,
            ));
        });
}

fn cleanup_game(
    mut commands: Commands,
    player_query: Query<Entity, With<Player>>,
    enemy_query: Query<Entity, With<Enemy>>,
    laser_query: Query<Entity, With<Laser>>,
    ui_query: Query<Entity, Or<(With<ScoreText>, With<AmmoText>, With<HealthText>)>>,
) {
    for entity in player_query.iter() {
        commands.entity(entity).despawn();
    }
    for entity in enemy_query.iter() {
        commands.entity(entity).despawn();
    }
    for entity in laser_query.iter() {
        commands.entity(entity).despawn();
    }
    for entity in ui_query.iter() {
        commands.entity(entity).despawn();
    }
}

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    if let Ok(mut transform) = query.single_mut() {
        let mut direction = Vec3::ZERO;
        let mut horizontal_input = 0.0;

        // WASD controls
        if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
            direction.z -= 1.0;
        }
        if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
            direction.z += 1.0;
        }
        if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.0;
            horizontal_input = -1.0;
        }
        if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
            horizontal_input = 1.0;
        }

        // Move the aircraft
        if direction.length() > 0.0 {
            direction = direction.normalize();
            transform.translation += direction * PLAYER_SPEED * time.delta_secs();
        }

        // Aircraft banking: Roll left/right when moving horizontally (like real aircraft)
        let bank_angle = horizontal_input * 0.3; // 0.3 radians (~17 degrees) max bank
        let target_rotation = Quat::from_rotation_z(bank_angle);
        transform.rotation = transform.rotation.lerp(target_rotation, 5.0 * time.delta_secs());

        // Constrain player to play area
        transform.translation.x = transform.translation.x.clamp(-40.0, 40.0);
        transform.translation.z = transform.translation.z.clamp(-40.0, 40.0);
    }
}

fn touch_movement(
    touches: Res<Touches>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
    windows: Query<&Window>,
) {
    if let Ok(window) = windows.single() {
        if let Ok(mut transform) = query.single_mut() {
            for touch in touches.iter() {
                let touch_pos = touch.position();
                let window_width = window.width();
                let window_height = window.height();

                // Normalize touch position to -1.0 to 1.0 range
                let normalized_x = (touch_pos.x / window_width) * 2.0 - 1.0;
                let normalized_y = (touch_pos.y / window_height) * 2.0 - 1.0;

                // Move player based on touch position
                let mut direction = Vec3::ZERO;
                direction.x = normalized_x;
                direction.z = -normalized_y; // Inverted Y for forward/backward

                if direction.length() > 0.1 {
                    direction = direction.normalize();
                    transform.translation += direction * PLAYER_SPEED * time.delta_secs();

                    // Banking based on horizontal movement
                    let bank_angle = normalized_x * 0.3;
                    let target_rotation = Quat::from_rotation_z(bank_angle);
                    transform.rotation = transform.rotation.lerp(target_rotation, 5.0 * time.delta_secs());
                }

                // Constrain player to play area
                transform.translation.x = transform.translation.x.clamp(-40.0, 40.0);
                transform.translation.z = transform.translation.z.clamp(-40.0, 40.0);
            }
        }
    }
}

fn player_shooting(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut score: ResMut<GameScore>,
) {
    if let Ok((transform, mut player)) = player_query.single_mut() {
        if player.is_reloading {
            return;
        }

        // Support keyboard, mouse, and touch input
        let should_fire = keyboard.just_pressed(KeyCode::Space)
            || mouse.just_pressed(MouseButton::Left)
            || touches.any_just_pressed();

        if should_fire && player.ammo > 0 {
            player.ammo -= 1;
            score.shots_fired += 1;

            // Spawn laser bullet - shoots straight forward (in -Z direction)
            let laser_pos = transform.translation + Vec3::new(0.0, 0.0, -2.0);

            // Create rotation that points the cylinder in -Z direction (forward)
            let laser_rotation = Quat::from_rotation_x(std::f32::consts::PI / 2.0);

            commands.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.15, 1.5))),
                MeshMaterial3d(materials.add(Color::srgb(1.0, 0.8, 0.0))),
                Transform::from_translation(laser_pos).with_rotation(laser_rotation),
                Laser {
                    lifetime: LASER_LIFETIME,
                    from_player: true,
                },
            ));
        }
    }
}

fn player_reload(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Player>,
) {
    if let Ok(mut player) = query.single_mut() {
        if keyboard.just_pressed(KeyCode::KeyR) && !player.is_reloading && player.ammo < MAX_AMMO {
            player.is_reloading = true;
            player.reload_timer = RELOAD_TIME;
        }

        if player.is_reloading {
            player.reload_timer -= time.delta_secs();
            if player.reload_timer <= 0.0 {
                player.ammo = MAX_AMMO;
                player.is_reloading = false;
            }
        }
    }
}

fn laser_movement(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Laser>>,
) {
    for mut transform in query.iter_mut() {
        // Move straight forward in -Z direction (precise shooting)
        transform.translation.z -= LASER_SPEED * time.delta_secs();
    }
}

fn laser_cleanup(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Laser)>,
) {
    for (entity, mut laser) in query.iter_mut() {
        laser.lifetime -= time.delta_secs();
        if laser.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn enemy_spawning(
    mut commands: Commands,
    time: Res<Time>,
    mut difficulty: ResMut<DifficultyLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player_query: Query<&Transform, With<Player>>,
) {
    difficulty.enemy_spawn_timer.tick(time.delta());

    if difficulty.enemy_spawn_timer.just_finished() {
        let mut rng = rand::thread_rng();

        if let Ok(player_transform) = player_query.single() {
            for _ in 0..difficulty.enemies_per_wave {
                // Spawn enemies in front of the player (in the -Z direction)
                // Random horizontal spread (left to right)
                let x_offset = rng.gen_range(-20.0..20.0);
                let z_front = player_transform.translation.z - SPAWN_DISTANCE;

                let spawn_x = player_transform.translation.x + x_offset;
                let spawn_z = z_front;

                let speed = ENEMY_SPEED_BASE + (difficulty.level as f32 * 0.5);
                let points = POINTS_PER_KILL + (difficulty.level * 50);

                // Spawn enemy (red cube)
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.0, 0.5, 2.0))),
                    MeshMaterial3d(materials.add(Color::srgb(1.0, 0.2, 0.2))),
                    Transform::from_xyz(spawn_x, 0.0, spawn_z),
                    Enemy {
                        speed,
                        points_value: points,
                    },
                ));
            }
        }
    }
}

fn enemy_movement(
    time: Res<Time>,
    player_query: Query<&Transform, With<Player>>,
    mut enemy_query: Query<(&mut Transform, &Enemy), Without<Player>>,
) {
    if let Ok(player_transform) = player_query.single() {
        for (mut transform, enemy) in enemy_query.iter_mut() {
            // Move towards player
            let direction = (player_transform.translation - transform.translation).normalize();
            transform.translation += direction * enemy.speed * time.delta_secs();

            // Rotate to face player
            let target_rotation = Quat::from_rotation_y(direction.x.atan2(-direction.z));
            transform.rotation = transform.rotation.lerp(target_rotation, 2.0 * time.delta_secs());
        }
    }
}

fn collision_detection(
    mut commands: Commands,
    laser_query: Query<(Entity, &Transform, &Laser)>,
    enemy_query: Query<(Entity, &Transform, &Enemy)>,
    player_query: Query<(Entity, &Transform), With<Player>>,
    mut score: ResMut<GameScore>,
    mut player_health: Query<&mut Player>,
) {
    // Laser vs Enemy collision
    for (laser_entity, laser_transform, laser) in laser_query.iter() {
        if !laser.from_player {
            continue;
        }

        for (enemy_entity, enemy_transform, enemy) in enemy_query.iter() {
            let distance = laser_transform.translation.distance(enemy_transform.translation);
            if distance < 1.5 {
                // Hit!
                commands.entity(laser_entity).despawn();
                commands.entity(enemy_entity).despawn();
                score.current += enemy.points_value;
                score.enemies_destroyed += 1;
                score.shots_hit += 1;
                break;
            }
        }
    }

    // Enemy vs Player collision
    if let Ok((_player_entity, player_transform)) = player_query.single() {
        if let Ok(mut player) = player_health.single_mut() {
            for (enemy_entity, enemy_transform, _enemy) in enemy_query.iter() {
                let distance = player_transform.translation.distance(enemy_transform.translation);
                if distance < 2.0 {
                    player.health -= 20.0;
                    commands.entity(enemy_entity).despawn();
                }
            }
        }
    }
}

fn update_difficulty(
    score: Res<GameScore>,
    mut difficulty: ResMut<DifficultyLevel>,
) {
    let new_level = (score.current / DIFFICULTY_THRESHOLD) + 1;
    if new_level != difficulty.level {
        difficulty.level = new_level;
        difficulty.enemies_per_wave = 1 + (new_level / 2).min(5);

        let spawn_interval = (3.0 - (new_level as f32 * 0.2)).max(0.8);
        difficulty.enemy_spawn_timer = Timer::from_seconds(spawn_interval, TimerMode::Repeating);
    }
}

fn update_ui(
    score: Res<GameScore>,
    difficulty: Res<DifficultyLevel>,
    player_query: Query<&Player>,
    mut score_text: Query<&mut Text, (With<ScoreText>, Without<AmmoText>, Without<HealthText>)>,
    mut ammo_text: Query<&mut Text, (With<AmmoText>, Without<ScoreText>, Without<HealthText>)>,
    mut health_text: Query<&mut Text, (With<HealthText>, Without<ScoreText>, Without<AmmoText>)>,
) {
    if let Ok(player) = player_query.single() {
        if let Ok(mut text) = score_text.single_mut() {
            **text = format!("Score: {} | Level: {} | Enemies: {}",
                score.current, difficulty.level, score.enemies_destroyed);
        }

        if let Ok(mut text) = ammo_text.single_mut() {
            if player.is_reloading {
                **text = format!("RELOADING... {:.1}s", player.reload_timer);
            } else {
                **text = format!("Ammo: {}/{}", player.ammo, MAX_AMMO);
            }
        }

        if let Ok(mut text) = health_text.single_mut() {
            **text = format!("Health: {:.0}", player.health);
        }
    }
}

fn camera_follow(
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<&mut Transform, (With<MainCamera>, Without<Player>)>,
    time: Res<Time>,
) {
    if let Ok(player_transform) = player_query.single() {
        if let Ok(mut camera_transform) = camera_query.single_mut() {
            // Position camera behind and above the player (third-person)
            let camera_offset = Vec3::new(0.0, 8.0, 15.0);
            let target_pos = player_transform.translation + camera_offset;
            camera_transform.translation = camera_transform.translation.lerp(target_pos, 3.0 * time.delta_secs());

            // Look at a point in front of the player
            let look_target = player_transform.translation + Vec3::new(0.0, 0.0, -10.0);
            let target_rotation = camera_transform.looking_at(look_target, Vec3::Y).rotation;
            camera_transform.rotation = camera_transform.rotation.lerp(target_rotation, 3.0 * time.delta_secs());
        }
    }
}

fn check_game_over(
    player_query: Query<&Player>,
    mut next_state: ResMut<NextState<GameState>>,
    mut score: ResMut<GameScore>,
    time: Res<Time>,
) {
    if let Ok(player) = player_query.single() {
        score.survival_time += time.delta_secs();

        if player.health <= 0.0 {
            // Save high score
            if score.current > score.high_score {
                score.high_score = score.current;
                save_high_score(score.current);
            }
            save_leaderboard_entry(&score);
            next_state.set(GameState::GameOver);
        }
    }
}

fn setup_game_over(
    mut commands: Commands,
    score: Res<GameScore>,
) {
    let accuracy = if score.shots_fired > 0 {
        (score.shots_hit as f32 / score.shots_fired as f32) * 100.0
    } else {
        0.0
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.9)),
            GameOverUI,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(format!(
                    "GAME OVER\n\n\
                    Score: {}\n\
                    High Score: {}\n\
                    Enemies: {}\n\
                    Accuracy: {:.1}%\n\
                    Time: {:.1}s\n\n\
                    Press SPACE\nfor Menu",
                    score.current,
                    score.high_score,
                    score.enemies_destroyed,
                    accuracy,
                    score.survival_time
                )),
                TextFont {
                    font_size: 22.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(Justify::Center),
            ));
        });
}

fn cleanup_game_over(mut commands: Commands, query: Query<Entity, With<GameOverUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn game_over_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(GameState::Menu);
    }
}

// Persistence functions
fn load_high_score() -> u32 {
    if let Ok(contents) = fs::read_to_string("high_score.txt") {
        contents.trim().parse().unwrap_or(0)
    } else {
        0
    }
}

fn save_high_score(score: u32) {
    let _ = fs::write("high_score.txt", score.to_string());
}

fn save_leaderboard_entry(score: &GameScore) {
    let mut leaderboard = load_leaderboard();

    let accuracy = if score.shots_fired > 0 {
        (score.shots_hit as f32 / score.shots_fired as f32) * 100.0
    } else {
        0.0
    };

    let entry = LeaderboardEntry {
        score: score.current,
        enemies: score.enemies_destroyed,
        accuracy,
        survival_time: score.survival_time,
    };

    leaderboard.scores.push(entry);
    leaderboard.scores.sort_by(|a, b| b.score.cmp(&a.score));
    leaderboard.scores.truncate(10); // Keep top 10

    if let Ok(json) = serde_json::to_string_pretty(&leaderboard) {
        let _ = fs::write("leaderboard.json", json);
    }
}

fn load_leaderboard() -> Leaderboard {
    if let Ok(contents) = fs::read_to_string("leaderboard.json") {
        serde_json::from_str(&contents).unwrap_or(Leaderboard { scores: Vec::new() })
    } else {
        Leaderboard { scores: Vec::new() }
    }
}
