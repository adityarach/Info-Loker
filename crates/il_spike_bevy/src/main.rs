//! Spike G0 (Minggu 1): adegan 3D low-poly third-person di Bevy 0.20.
//! Menampilkan blok fiktif "Terminal Gemah" dengan jalan, ruko/warung, papan INFO LOKER,
//! 1.000 prop berbagi mesh/material, kamera orbit-follow, dan HUD FPS untuk ukur Q1.

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct FollowCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

#[derive(Component)]
struct FpsText;

type FollowCamFilter = (With<Camera3d>, Without<Player>);

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "INFO LOKER — Spike G0 (Terminal Gemah)".into(),
                    resolution: (1280, 720).into(),
                    focused: true,
                    ..default()
                }),
                ..default()
            }),
            FrameTimeDiagnosticsPlugin::default(),
        ))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.96, 0.90),
            brightness: 260.0,
            ..default()
        })
        .add_systems(Startup, (setup_world, setup_hud))
        .add_systems(Update, (player_and_camera_system, update_fps_hud))
        .run();
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Tanah blok kota 100x100 m
    let ground_mesh = meshes.add(Plane3d::default().mesh().size(100.0, 100.0));
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.45, 0.36),
        perceptual_roughness: 0.95,
        ..default()
    });
    commands.spawn((Mesh3d(ground_mesh), MeshMaterial3d(ground_mat)));

    // Jalan aspal silang (persimpangan utama Terminal Gemah)
    let road_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.21, 0.23),
        perceptual_roughness: 0.9,
        ..default()
    });
    let road_ns = meshes.add(Cuboid::new(10.0, 0.06, 98.0));
    let road_ew = meshes.add(Cuboid::new(98.0, 0.06, 10.0));
    commands.spawn((
        Mesh3d(road_ns),
        MeshMaterial3d(road_mat.clone()),
        Transform::from_xyz(0.0, 0.03, 0.0),
    ));
    commands.spawn((
        Mesh3d(road_ew),
        MeshMaterial3d(road_mat),
        Transform::from_xyz(0.0, 0.03, 0.0),
    ));

    // Ruko / warung low-poly dengan atap terpal warna-warni (aset bersama)
    let building_mesh = meshes.add(Cuboid::new(6.0, 1.0, 6.0));
    let tarp_mesh = meshes.add(Cuboid::new(6.6, 0.25, 2.2));
    let wall_mats = [
        materials.add(Color::srgb(0.92, 0.85, 0.72)),
        materials.add(Color::srgb(0.82, 0.90, 0.84)),
        materials.add(Color::srgb(0.93, 0.79, 0.68)),
        materials.add(Color::srgb(0.78, 0.83, 0.90)),
    ];
    let tarp_mats = [
        materials.add(Color::srgb(0.16, 0.45, 0.78)), // biru terpal warung
        materials.add(Color::srgb(0.86, 0.34, 0.20)), // oranye terpal
        materials.add(Color::srgb(0.18, 0.62, 0.36)), // hijau terpal
    ];

    for (i, &(x, z, h)) in [
        (-14.0_f32, -14.0_f32, 7.0_f32),
        (-22.0, -14.0, 10.5),
        (-30.0, -14.0, 5.5),
        (14.0, -14.0, 8.0),
        (22.0, -14.0, 6.0),
        (-14.0, 14.0, 6.5),
        (14.0, 14.0, 9.0),
        (22.0, 14.0, 12.0),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            Mesh3d(building_mesh.clone()),
            MeshMaterial3d(wall_mats[i % wall_mats.len()].clone()),
            Transform::from_xyz(x, h * 0.5, z).with_scale(Vec3::new(1.0, h, 1.0)),
        ));
        let face_dir = if z < 0.0 { 3.5 } else { -3.5 };
        commands.spawn((
            Mesh3d(tarp_mesh.clone()),
            MeshMaterial3d(tarp_mats[i % tarp_mats.len()].clone()),
            Transform::from_xyz(x, 3.0, z + face_dir),
        ));
    }

    // Tiang listrik + Papan INFO LOKER (ikon game)
    let pole_mesh = meshes.add(Cylinder::new(0.14, 6.0));
    let pole_mat = materials.add(Color::srgb(0.32, 0.32, 0.34));
    commands.spawn((
        Mesh3d(pole_mesh),
        MeshMaterial3d(pole_mat),
        Transform::from_xyz(7.2, 3.0, -7.2),
    ));
    let board_mesh = meshes.add(Cuboid::new(1.6, 1.1, 0.12));
    let board_mat = materials.add(Color::srgb(0.98, 0.88, 0.25));
    commands.spawn((
        Mesh3d(board_mesh),
        MeshMaterial3d(board_mat),
        Transform::from_xyz(7.2, 2.0, -6.9),
    ));

    // Angkot placeholder (biru muda khas terminal)
    let angkot_mesh = meshes.add(Cuboid::new(2.0, 1.8, 4.2));
    let angkot_mat = materials.add(Color::srgb(0.20, 0.68, 0.86));
    commands.spawn((
        Mesh3d(angkot_mesh),
        MeshMaterial3d(angkot_mat),
        Transform::from_xyz(-2.6, 0.9, -12.0),
    ));

    // 1.000 prop ringan berbagi mesh & material untuk uji beban render (Q1 Spike G0)
    let prop_mesh = meshes.add(Cuboid::new(0.45, 0.9, 0.45));
    let prop_mat = materials.add(Color::srgb(0.30, 0.56, 0.28));
    let mut spawned = 0;
    for gx in 0..32 {
        for gz in 0..32 {
            if spawned >= 1000 {
                break;
            }
            let x = -46.0 + gx as f32 * 2.95;
            let z = -46.0 + gz as f32 * 2.95;
            if x.abs() < 6.5 || z.abs() < 6.5 {
                continue;
            }
            let h = 0.6 + ((gx * 7 + gz * 13) % 5) as f32 * 0.25;
            commands.spawn((
                Mesh3d(prop_mesh.clone()),
                MeshMaterial3d(prop_mat.clone()),
                Transform::from_xyz(x, h * 0.5, z).with_scale(Vec3::new(1.0, h, 1.0)),
            ));
            spawned += 1;
        }
    }

    // Karakter pemain (third-person capsule)
    let player_mesh = meshes.add(Capsule3d::new(0.35, 1.0));
    let player_mat = materials.add(Color::srgb(0.92, 0.45, 0.16)); // rompi oranye jukir
    commands.spawn((
        Player,
        Mesh3d(player_mesh),
        MeshMaterial3d(player_mat),
        Transform::from_xyz(0.0, 0.85, 6.0),
    ));

    // Cahaya matahari hangat (sore khas kota tropis)
    commands.spawn((
        DirectionalLight {
            illuminance: 14_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(18.0, 28.0, 14.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Kamera orbit third-person
    commands.spawn((
        Camera3d::default(),
        FollowCamera {
            yaw: 0.0,
            pitch: 0.35,
            distance: 9.0,
        },
        Transform::from_xyz(0.0, 4.5, 15.0).looking_at(Vec3::new(0.0, 1.0, 6.0), Vec3::Y),
    ));
}

fn setup_hud(mut commands: Commands) {
    commands.spawn((
        Text::new("FPS: -- | WASD jalan | Q/E atau Klik Kanan orbit"),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
        FpsText,
    ));
}

fn player_and_camera_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_btn: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut player_q: Query<&mut Transform, With<Player>>,
    mut cam_q: Query<(&mut Transform, &mut FollowCamera), FollowCamFilter>,
) {
    let dt = time.delta_secs();
    let Ok(mut player_tf) = player_q.single_mut() else {
        return;
    };
    let Ok((mut cam_tf, mut cam)) = cam_q.single_mut() else {
        return;
    };

    if keys.pressed(KeyCode::KeyQ) {
        cam.yaw += 1.6 * dt;
    }
    if keys.pressed(KeyCode::KeyE) {
        cam.yaw -= 1.6 * dt;
    }
    let mut delta = Vec2::ZERO;
    for ev in mouse_motion.read() {
        delta += ev.delta;
    }
    if mouse_btn.pressed(MouseButton::Right) {
        cam.yaw -= delta.x * 0.004;
        cam.pitch = (cam.pitch + delta.y * 0.003).clamp(0.12, 1.1);
    }

    let forward = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
    let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
    let mut move_dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        move_dir += forward;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        move_dir -= forward;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        move_dir += right;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        move_dir -= right;
    }
    if move_dir.length_squared() > 0.0 {
        let dir = move_dir.normalize();
        player_tf.translation += dir * 6.5 * dt;
        player_tf.translation.x = player_tf.translation.x.clamp(-46.0, 46.0);
        player_tf.translation.z = player_tf.translation.z.clamp(-46.0, 46.0);
        player_tf.look_to(dir, Vec3::Y);
    }

    let offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos() * cam.distance,
        cam.pitch.sin() * cam.distance + 1.4,
        cam.yaw.cos() * cam.pitch.cos() * cam.distance,
    );
    let target = player_tf.translation + Vec3::new(0.0, 1.0, 0.0);
    cam_tf.translation = target + offset;
    cam_tf.look_at(target, Vec3::Y);
}

fn update_fps_hud(diagnostics: Res<DiagnosticsStore>, mut q: Query<&mut Text, With<FpsText>>) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    if let Ok(mut text) = q.single_mut() {
        **text =
            format!("FPS: {fps:.0} | INFO LOKER Spike G0 | WASD jalan | Q/E / Klik Kanan orbit");
    }
}
