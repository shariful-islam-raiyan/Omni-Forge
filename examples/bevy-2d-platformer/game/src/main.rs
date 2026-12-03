//! A minimal, real, original 2D platformer: one player rectangle that
//! walks, jumps, and lands on a ground line. Deliberately small --
//! this exists to be a genuinely buildable/runnable Bevy starter
//! (see this example's README for exactly what "verified" means
//! here), not a feature-complete platformer.

use bevy::prelude::*;

const GRAVITY: f32 = -980.0;
const MOVE_SPEED: f32 = 220.0;
const JUMP_VELOCITY: f32 = 420.0;
const GROUND_Y: f32 = -150.0;
const PLAYER_SIZE: f32 = 32.0;

#[derive(Component)]
struct Player;

#[derive(Component, Default)]
struct Velocity(Vec2);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (movement_input, apply_gravity, apply_velocity, clamp_to_ground).chain(),
        )
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());

    commands.spawn((
        Player,
        Velocity::default(),
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.9, 0.6, 0.2),
                custom_size: Some(Vec2::splat(PLAYER_SIZE)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, GROUND_Y, 0.0),
            ..default()
        },
    ));

    commands.spawn(SpriteBundle {
        sprite: Sprite {
            color: Color::srgb(0.2, 0.25, 0.2),
            custom_size: Some(Vec2::new(800.0, 20.0)),
            ..default()
        },
        transform: Transform::from_xyz(0.0, GROUND_Y - PLAYER_SIZE / 2.0 - 10.0, -1.0),
        ..default()
    });
}

fn movement_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Velocity, &Transform), With<Player>>,
) {
    for (mut velocity, transform) in &mut query {
        let mut dx = 0.0;
        if keys.pressed(KeyCode::ArrowLeft) {
            dx -= MOVE_SPEED;
        }
        if keys.pressed(KeyCode::ArrowRight) {
            dx += MOVE_SPEED;
        }
        velocity.0.x = dx;

        let on_ground = transform.translation.y <= GROUND_Y + 0.01;
        if keys.just_pressed(KeyCode::Space) && on_ground {
            velocity.0.y = JUMP_VELOCITY;
        }
    }
}

fn apply_gravity(time: Res<Time>, mut query: Query<&mut Velocity, With<Player>>) {
    for mut velocity in &mut query {
        velocity.0.y += GRAVITY * time.delta_seconds();
    }
}

fn apply_velocity(time: Res<Time>, mut query: Query<(&Velocity, &mut Transform)>) {
    for (velocity, mut transform) in &mut query {
        transform.translation.x += velocity.0.x * time.delta_seconds();
        transform.translation.y += velocity.0.y * time.delta_seconds();
    }
}

fn clamp_to_ground(mut query: Query<(&mut Transform, &mut Velocity), With<Player>>) {
    for (mut transform, mut velocity) in &mut query {
        if transform.translation.y < GROUND_Y {
            transform.translation.y = GROUND_Y;
            velocity.0.y = 0.0;
        }
    }
}
