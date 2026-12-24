//! Render 3D dunia low-poly Kota Gemah Ripah langsung dari chunk `il_world::LoadedWorld`.
//! Termasuk karakter pemain (warna seragam berubah per tier karier), Papan Info Loker fisik,
//! angkot keliling ambient, pohon tropis, dan kamera orbit third-person.

use crate::mesh_gen::to_bevy_flat_mesh;
use crate::state::{GamePhase, GameSession};
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use osm_baker::model::SlotKind;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct FollowCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

#[derive(Component)]
pub struct AmbientAngkot {
    pub lane_z: f32,
    pub speed: f32,
    pub bound_x: f32,
}

#[derive(Component)]
pub struct NearbySlot(pub Option<(SlotKind, String)>);

pub fn setup_world(
    mut commands: Commands,
    session: Res<GameSession>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Tanah tropis hangat
    let ground_mesh = meshes.add(Plane3d::default().mesh().size(320.0, 320.0));
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.40, 0.47, 0.34),
        perceptual_roughness: 0.96,
        ..default()
    });
    commands.spawn((Mesh3d(ground_mesh), MeshMaterial3d(ground_mat)));

    // Material bangunan & jalan low-poly
    let bldg_palette = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.93, 0.85, 0.72), // krem ruko
            perceptual_roughness: 0.88,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.89, 0.80), // hijau pastel kampung
            perceptual_roughness: 0.88,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.77, 0.66), // terakota muda
            perceptual_roughness: 0.90,
            ..default()
        }),
    ];
    let road_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.19, 0.22),
        perceptual_roughness: 0.92,
        ..default()
    });

    // Spawn seluruh chunk hasil pipeline osm-baker
    for (i, ch) in session.world.chunks.iter().enumerate() {
        if let Some(b_mesh) = to_bevy_flat_mesh(&ch.buildings) {
            commands.spawn((
                Mesh3d(meshes.add(b_mesh)),
                MeshMaterial3d(bldg_palette[i % bldg_palette.len()].clone()),
            ));
        }
        if let Some(r_mesh) = to_bevy_flat_mesh(&ch.roads) {
            commands.spawn((Mesh3d(meshes.add(r_mesh)), MeshMaterial3d(road_mat.clone())));
        }
    }

    // Spawn landmark prop untuk setiap slot gameplay (Papan INFO LOKER, Parkir, Terminal, Pasar, Klinik, Tambang)
    let pole_mesh = meshes.add(Cylinder::new(0.12, 4.5));
    let pole_mat = materials.add(Color::srgb(0.28, 0.28, 0.30));
    let board_mesh = meshes.add(Cuboid::new(1.8, 1.2, 0.16));
    let kiosk_mesh = meshes.add(Cuboid::new(3.2, 2.2, 2.4));
    let tarp_mesh = meshes.add(Cuboid::new(3.6, 0.22, 3.0));

    let board_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.86, 0.16),
        emissive: LinearRgba::new(0.45, 0.36, 0.02, 1.0),
        ..default()
    });
    let mat_blue = materials.add(Color::srgb(0.16, 0.48, 0.82));
    let mat_orange = materials.add(Color::srgb(0.90, 0.38, 0.16));
    let mat_red = materials.add(Color::srgb(0.84, 0.22, 0.22));
    let mat_green = materials.add(Color::srgb(0.20, 0.62, 0.36));
    let mat_amber = materials.add(Color::srgb(0.82, 0.58, 0.12));

    for slot in &session.world.slots {
        let [x, _, z] = slot.pos;
        match slot.kind {
            SlotKind::InfoLokerBoard => {
                commands.spawn((
                    Mesh3d(pole_mesh.clone()),
                    MeshMaterial3d(pole_mat.clone()),
                    Transform::from_xyz(x, 2.25, z),
                ));
                commands.spawn((
                    Mesh3d(board_mesh.clone()),
                    MeshMaterial3d(board_mat.clone()),
                    Transform::from_xyz(x, 2.1, z + 0.14),
                ));
            }
            SlotKind::Parking => {
                commands.spawn((
                    Mesh3d(pole_mesh.clone()),
                    MeshMaterial3d(mat_orange.clone()),
                    Transform::from_xyz(x, 1.6, z).with_scale(Vec3::new(1.2, 0.7, 1.2)),
                ));
            }
            SlotKind::Terminal => {
                commands.spawn((
                    Mesh3d(kiosk_mesh.clone()),
                    MeshMaterial3d(mat_blue.clone()),
                    Transform::from_xyz(x, 1.1, z),
                ));
                commands.spawn((
                    Mesh3d(tarp_mesh.clone()),
                    MeshMaterial3d(mat_blue.clone()),
                    Transform::from_xyz(x, 2.35, z),
                ));
            }
            SlotKind::Market => {
                commands.spawn((
                    Mesh3d(tarp_mesh.clone()),
                    MeshMaterial3d(mat_green.clone()),
                    Transform::from_xyz(x, 2.5, z),
                ));
            }
            SlotKind::Hospital => {
                commands.spawn((
                    Mesh3d(kiosk_mesh.clone()),
                    MeshMaterial3d(mat_red.clone()),
                    Transform::from_xyz(x, 1.1, z),
                ));
            }
            SlotKind::Mine => {
                commands.spawn((
                    Mesh3d(kiosk_mesh.clone()),
                    MeshMaterial3d(mat_amber.clone()),
                    Transform::from_xyz(x, 1.1, z),
                ));
            }
            _ => {}
        }
    }

    // Pohon tropis low-poly di pinggir jalan
    let trunk_mesh = meshes.add(Cylinder::new(0.18, 2.6));
    let trunk_mat = materials.add(Color::srgb(0.42, 0.28, 0.16));
    let canopy_mesh = meshes.add(Cuboid::new(2.2, 2.2, 2.2));
    let canopy_mat = materials.add(Color::srgb(0.24, 0.56, 0.28));
    for &(tx, tz) in &[
        (-12.0_f32, -8.0_f32),
        (12.0, -8.0),
        (-28.0, 6.0),
        (36.0, 8.0),
        (-8.0, 38.0),
        (28.0, 38.0),
        (46.0, -20.0),
        (-46.0, -18.0),
    ] {
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_mat.clone()),
            Transform::from_xyz(tx, 1.3, tz),
        ));
        commands.spawn((
            Mesh3d(canopy_mesh.clone()),
            MeshMaterial3d(canopy_mat.clone()),
            Transform::from_xyz(tx, 3.3, tz).with_rotation(Quat::from_rotation_y(tx * 0.3)),
        ));
    }

    // Dua angkot ambient melintas di jalan utama
    let angkot_mesh = meshes.add(Cuboid::new(4.2, 1.9, 2.0));
    let angkot_mat = materials.add(Color::srgb(0.18, 0.68, 0.88));
    commands.spawn((
        AmbientAngkot {
            lane_z: -2.8,
            speed: 9.5,
            bound_x: 95.0,
        },
        Mesh3d(angkot_mesh.clone()),
        MeshMaterial3d(angkot_mat),
        Transform::from_xyz(-30.0, 0.98, -2.8),
    ));
    let amb_mat = materials.add(Color::srgb(0.95, 0.95, 0.95));
    commands.spawn((
        AmbientAngkot {
            lane_z: 2.8,
            speed: -12.0,
            bound_x: 95.0,
        },
        Mesh3d(angkot_mesh),
        MeshMaterial3d(amb_mat),
        Transform::from_xyz(40.0, 0.98, 2.8),
    ));

    // Karakter pemain (third-person capsule dengan rompi oranye tukang parkir)
    let player_mesh = meshes.add(Capsule3d::new(0.38, 1.05));
    let player_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.44, 0.14),
        perceptual_roughness: 0.65,
        ..default()
    });
    commands.spawn((
        Player,
        NearbySlot(None),
        Mesh3d(player_mesh),
        MeshMaterial3d(player_mat),
        Transform::from_xyz(0.0, 0.9, 10.0),
    ));

    // Cahaya sore tropis hangat
    commands.spawn((
        DirectionalLight {
            illuminance: 16_000.0,
            shadow_maps_enabled: true,
            color: Color::srgb(1.0, 0.94, 0.82),
            ..default()
        },
        Transform::from_xyz(35.0, 48.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Kamera orbit third-person
    commands.spawn((
        Camera3d::default(),
        FollowCamera {
            yaw: 0.25,
            pitch: 0.40,
            distance: 11.5,
        },
        Transform::from_xyz(2.5, 6.0, 20.0).looking_at(Vec3::new(0.0, 1.0, 10.0), Vec3::Y),
    ));
}

type CamFilter = (With<Camera3d>, Without<Player>);

pub fn move_player_and_camera(
    time: Res<Time>,
    session: Res<GameSession>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_btn: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut player_q: Query<(&mut Transform, &mut NearbySlot), With<Player>>,
    mut cam_q: Query<(&mut Transform, &mut FollowCamera), CamFilter>,
) {
    let dt = time.delta_secs();
    let Ok((mut player_tf, mut nearby)) = player_q.single_mut() else {
        return;
    };
    let Ok((mut cam_tf, mut cam)) = cam_q.single_mut() else {
        return;
    };

    // Di menu, kamera mengorbit pelan mengelilingi karakter untuk latar hidup
    if session.phase == GamePhase::Menu {
        cam.yaw += 0.18 * dt;
    } else if session.phase == GamePhase::Playing {
        if keys.pressed(KeyCode::KeyQ) {
            cam.yaw += 1.65 * dt;
        }
        if keys.pressed(KeyCode::KeyE) && nearby.0.is_none() {
            cam.yaw -= 1.65 * dt;
        }
        let mut delta = Vec2::ZERO;
        for ev in mouse_motion.read() {
            delta += ev.delta;
        }
        if mouse_btn.pressed(MouseButton::Right) {
            cam.yaw -= delta.x * 0.004;
            cam.pitch = (cam.pitch + delta.y * 0.003).clamp(0.15, 1.15);
        }

        let forward = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
        let right = Vec3::new(cam.yaw.cos(), 0.0, -cam.yaw.sin());
        let mut dir = Vec3::ZERO;
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
            dir += forward;
        }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
            dir -= forward;
        }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
            dir += right;
        }
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
            dir -= right;
        }
        if dir.length_squared() > 0.0 {
            let n = dir.normalize();
            let (min_x, max_x, min_z, max_z) = session.world.world_bounds();
            player_tf.translation += n * 8.0 * dt;
            player_tf.translation.x = player_tf.translation.x.clamp(min_x + 4.0, max_x - 4.0);
            player_tf.translation.z = player_tf.translation.z.clamp(min_z + 4.0, max_z - 4.0);
            player_tf.look_to(n, Vec3::Y);
        }
    } else {
        // Konsumsi event gerak mouse agar tidak menumpuk saat panel HP/event terbuka
        for _ in mouse_motion.read() {}
    }

    // Perbarui slot interaksi terdekat (radius 10m agar nyaman dipakai)
    nearby.0 = session
        .world
        .nearest_slot(player_tf.translation.x, player_tf.translation.z, 10.0)
        .map(|(s, _)| (s.kind, s.label.clone()));

    let offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos() * cam.distance,
        cam.pitch.sin() * cam.distance + 1.8,
        cam.yaw.cos() * cam.pitch.cos() * cam.distance,
    );
    let target = player_tf.translation + Vec3::new(0.0, 1.0, 0.0);
    cam_tf.translation = target + offset;
    cam_tf.look_at(target, Vec3::Y);
}

pub fn update_ambient_traffic(time: Res<Time>, mut q: Query<(&mut Transform, &AmbientAngkot)>) {
    let dt = time.delta_secs();
    for (mut tf, a) in &mut q {
        tf.translation.x += a.speed * dt;
        tf.translation.z = a.lane_z;
        if tf.translation.x > a.bound_x {
            tf.translation.x = -a.bound_x;
        } else if tf.translation.x < -a.bound_x {
            tf.translation.x = a.bound_x;
        }
    }
}

/// Warna seragam pemain berubah sesuai tier karier (rompi parkir -> bos tambang emas!).
pub fn sync_player_uniform_color(
    session: Res<GameSession>,
    player_q: Query<&MeshMaterial3d<StandardMaterial>, With<Player>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !session.is_changed() {
        return;
    }
    let color = match session.run.job_id.as_str() {
        "tukang_parkir" | "juru_parkir_resmi" => Color::srgb(0.94, 0.44, 0.14), // oranye jukir
        "kenek_angkot" | "supir_angkot" | "supir_travel" => Color::srgb(0.18, 0.62, 0.88), // biru angkot
        "supir_ambulans" => Color::srgb(0.92, 0.22, 0.22), // merah ambulans
        "supir_truk_tambang" | "operator_alat_berat" | "mandor_tambang" => {
            Color::srgb(0.95, 0.78, 0.14) // kuning tambang
        }
        "manajer_tambang" | "pemilik_rental" => Color::srgb(0.24, 0.34, 0.56), // jas navy
        "bos_tambang" => Color::srgb(0.96, 0.82, 0.28),                        // emas bos tambang
        _ => Color::srgb(0.90, 0.50, 0.20),
    };
    if let Ok(mat_h) = player_q.single()
        && let Some(mut mat) = materials.get_mut(&mat_h.0)
    {
        mat.base_color = color;
    }
}
