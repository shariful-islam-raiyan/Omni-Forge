//! A minimal, real, original 3D third-person movement demo: one
//! capsule "player" walks on a ground plane (arrow keys), with a
//! camera that trails behind at a fixed offset and always looks at
//! the player. Deliberately small -- see this example's README for
//! exactly what "verified" means here.

use bevy::prelude::*;
use std::f32::consts::PI;

const MOVE_SPEED: f32 = 5.0;
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 4.0, 8.0);
const CAMERA_FOLLOW_LERP: f32 = 0.1;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct FollowCamera;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (move_player, follow_camera).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn(PbrBundle {
        mesh: meshes.add(Cuboid::new(50.0, 0.1, 50.0)),
        material: materials.add(Color::srgb(0.22, 0.32, 0.22)),
        ..default()
    });

    commands.spawn((
        Player,
        PbrBundle {
            mesh: meshes.add(Capsule3d::new(0.4, 1.0)),
            material: materials.add(Color::srgb(0.85, 0.5, 0.2)),
            transform: Transform::from_xyz(0.0, 0.9, 0.0),
            ..default()
        },
    ));

    commands.spawn((
        FollowCamera,
        Camera3dBundle {
            transform: Transform::from_translation(CAMERA_OFFSET)
                .looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
            ..default()
        },
    ));

    commands.spawn(DirectionalLightBundle {
        transform: Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.0, -0.5, 0.0)),
        directional_light: DirectionalLight {
            shadows_enabled: true,
            ..default()
        },
        ..default()
    });
}

fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    for mut transform in &mut query {
        let mut dir = Vec3::ZERO;
        if keys.pressed(KeyCode::ArrowUp) {
            dir.z -= 1.0;
        }
        if keys.pressed(KeyCode::ArrowDown) {
            dir.z += 1.0;
        }
        if keys.pressed(KeyCode::ArrowLeft) {
            dir.x -= 1.0;
        }
        if keys.pressed(KeyCode::ArrowRight) {
            dir.x += 1.0;
        }
        if dir != Vec3::ZERO {
            dir = dir.normalize();
            transform.translation += dir * MOVE_SPEED * time.delta_seconds();
            transform.rotation = Quat::from_rotation_y(dir.x.atan2(dir.z) + PI);
        }
    }
}

fn follow_camera(
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<&mut Transform, (With<FollowCamera>, Without<Player>)>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return;
    };
    let target = player_transform.translation + CAMERA_OFFSET;
    camera_transform.translation = camera_transform.translation.lerp(target, CAMERA_FOLLOW_LERP);
    let look_target = player_transform.translation + Vec3::Y;
    camera_transform.look_at(look_target, Vec3::Y);
}
