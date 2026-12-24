//! Dunia 3D Kota Gemah Ripah (low-poly diorama hangat Indonesia):
//! - Bangunan hasil `osm-baker` + atap genteng, jendela, dan terpal warna-warni.
//! - Marka jalan kuning, zebra cross, trotoar, lampu jalan, pohon tropis, papan INFO LOKER.
//! - Angkot & ambulans ambient dengan roda, kaca, dan lampu sirene berkedip.
//! - Karakter third-person berartikulasi (animasi ayun kaki/tangan, seragam ikut berubah per karier).
//! - Free mouse look (CursorGrabMode::Locked saat bermain) + scroll zoom + anti-nembus pemain & kamera!

use crate::mesh_gen::to_bevy_flat_mesh;
use crate::state::{GamePhase, GameSession};
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use il_world::ColliderBox;
use osm_baker::model::SlotKind;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerTorso;

#[derive(Component)]
pub struct PlayerHat;

#[derive(Component)]
pub struct PlayerLimb {
    pub phase_offset: f32,
}

#[derive(Component)]
pub struct FollowCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

#[derive(Component)]
pub struct AmbientVehicle {
    pub lane_z: f32,
    pub speed: f32,
    pub bound_x: f32,
}

#[derive(Component)]
pub struct SirenLight;

#[derive(Component)]
pub struct NearbySlot(pub Option<(SlotKind, String)>);

#[derive(Resource, Default)]
pub struct WorldColliders {
    pub boxes: Vec<ColliderBox>,
}

const PLAYER_RADIUS: f32 = 0.55;
const CAM_RADIUS: f32 = 0.45;

pub fn setup_world(
    mut commands: Commands,
    session: Res<GameSession>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut colliders = session.world.colliders.clone();

    // Tanah tropis hangat
    let ground_mesh = meshes.add(Plane3d::default().mesh().size(360.0, 360.0));
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.41, 0.49, 0.35),
        perceptual_roughness: 0.96,
        ..default()
    });
    commands.spawn((Mesh3d(ground_mesh), MeshMaterial3d(ground_mat)));

    // Jalan utama dari osm-baker
    let road_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.19, 0.20, 0.23),
        perceptual_roughness: 0.92,
        ..default()
    });
    let stripe_mat = materials.add(Color::srgb(0.95, 0.80, 0.22));
    let zebra_mat = materials.add(Color::srgb(0.92, 0.92, 0.90));
    let curb_mat = materials.add(Color::srgb(0.72, 0.71, 0.67));

    // Marka garis putus-putus kuning & zebra cross di simpang utama
    let dash_mesh = meshes.add(Cuboid::new(3.2, 0.03, 0.28));
    let zebra_mesh = meshes.add(Cuboid::new(0.85, 0.035, 3.4));
    for i in -12..=12 {
        let x = i as f32 * 8.0;
        if x.abs() > 8.0 {
            commands.spawn((
                Mesh3d(dash_mesh.clone()),
                MeshMaterial3d(stripe_mat.clone()),
                Transform::from_xyz(x, 0.075, 0.0),
            ));
        }
        let z = i as f32 * 8.0;
        if z.abs() > 8.0 {
            commands.spawn((
                Mesh3d(dash_mesh.clone()),
                MeshMaterial3d(stripe_mat.clone()),
                Transform::from_xyz(0.0, 0.075, z)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }
    for j in -3..=3 {
        let off = j as f32 * 1.45;
        commands.spawn((
            Mesh3d(zebra_mesh.clone()),
            MeshMaterial3d(zebra_mat.clone()),
            Transform::from_xyz(off, 0.076, 8.6),
        ));
        commands.spawn((
            Mesh3d(zebra_mesh.clone()),
            MeshMaterial3d(zebra_mat.clone()),
            Transform::from_xyz(off, 0.076, -8.6),
        ));
    }

    // Trotoar tepi jalan utama
    let curb_mesh = meshes.add(Cuboid::new(110.0, 0.14, 2.2));
    for &(cx, cz) in &[
        (-62.0_f32, -7.4_f32),
        (62.0, -7.4),
        (-62.0, 7.4),
        (62.0, 7.4),
    ] {
        commands.spawn((
            Mesh3d(curb_mesh.clone()),
            MeshMaterial3d(curb_mat.clone()),
            Transform::from_xyz(cx, 0.07, cz),
        ));
    }

    // Bangunan hasil osm-baker + atap genteng terakota & strip jendela
    let bldg_palette = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.87, 0.74),
            perceptual_roughness: 0.88,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.90, 0.81),
            perceptual_roughness: 0.88,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.78, 0.68),
            perceptual_roughness: 0.90,
            ..default()
        }),
    ];
    let roof_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.30, 0.20),
        perceptual_roughness: 0.85,
        ..default()
    });
    let industrial_roof_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.39, 0.44),
        perceptual_roughness: 0.6,
        ..default()
    });
    let window_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.30, 0.40),
        emissive: LinearRgba::new(0.18, 0.14, 0.06, 1.0),
        perceptual_roughness: 0.25,
        ..default()
    });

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
        for b in &ch.building_boxes {
            let cx = (b.min_x + b.max_x) * 0.5;
            let cz = (b.min_z + b.max_z) * 0.5;
            let w = (b.max_x - b.min_x).max(2.0);
            let d = (b.max_z - b.min_z).max(2.0);
            let is_ind = b.kind == "industrial" || b.kind == "warehouse";
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(w + 0.9, 0.55, d + 0.9))),
                MeshMaterial3d(if is_ind {
                    industrial_roof_mat.clone()
                } else {
                    roof_mat.clone()
                }),
                Transform::from_xyz(cx, b.height + 0.28, cz),
            ));
            let floors = ((b.height / 3.0).floor() as i32).clamp(1, 5);
            for fl in 0..floors {
                let wy = 1.9 + fl as f32 * 3.0;
                if wy + 0.5 < b.height {
                    commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(w + 0.14, 0.9, d * 0.72))),
                        MeshMaterial3d(window_mat.clone()),
                        Transform::from_xyz(cx, wy, cz),
                    ));
                    commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(w * 0.72, 0.9, d + 0.14))),
                        MeshMaterial3d(window_mat.clone()),
                        Transform::from_xyz(cx, wy, cz),
                    ));
                }
            }
        }
    }

    // Prop slot gameplay + collider fisik
    let pole_mesh = meshes.add(Cylinder::new(0.12, 4.6));
    let pole_mat = materials.add(Color::srgb(0.28, 0.29, 0.32));
    let board_mesh = meshes.add(Cuboid::new(2.2, 1.4, 0.18));
    let flyer_mesh = meshes.add(Cuboid::new(0.45, 0.55, 0.04));
    let kiosk_mesh = meshes.add(Cuboid::new(3.6, 2.3, 2.8));
    let tarp_mesh = meshes.add(Cuboid::new(4.2, 0.24, 3.4));

    let board_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.84, 0.18),
        emissive: LinearRgba::new(0.55, 0.42, 0.04, 1.0),
        ..default()
    });
    let flyer_colors = [
        materials.add(Color::srgb(0.96, 0.96, 0.94)),
        materials.add(Color::srgb(0.98, 0.52, 0.36)),
        materials.add(Color::srgb(0.54, 0.86, 0.98)),
    ];
    let mat_blue = materials.add(Color::srgb(0.16, 0.48, 0.82));
    let mat_orange = materials.add(Color::srgb(0.90, 0.38, 0.16));
    let mat_red = materials.add(Color::srgb(0.84, 0.22, 0.22));
    let mat_green = materials.add(Color::srgb(0.20, 0.62, 0.36));
    let mat_amber = materials.add(Color::srgb(0.84, 0.60, 0.12));

    for slot in &session.world.slots {
        let [x, _, z] = slot.pos;
        match slot.kind {
            SlotKind::InfoLokerBoard => {
                commands.spawn((
                    Mesh3d(pole_mesh.clone()),
                    MeshMaterial3d(pole_mat.clone()),
                    Transform::from_xyz(x, 2.3, z),
                ));
                commands.spawn((
                    Mesh3d(board_mesh.clone()),
                    MeshMaterial3d(board_mat.clone()),
                    Transform::from_xyz(x, 2.15, z + 0.16),
                ));
                for (fi, fx) in [-0.62_f32, 0.0, 0.62].iter().enumerate() {
                    commands.spawn((
                        Mesh3d(flyer_mesh.clone()),
                        MeshMaterial3d(flyer_colors[fi % flyer_colors.len()].clone()),
                        Transform::from_xyz(x + fx, 2.18, z + 0.26),
                    ));
                }
                colliders.push(ColliderBox::from_center(x, z, 1.05, 0.35, 3.0));
            }
            SlotKind::Parking => {
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.8, 2.1, 1.8))),
                    MeshMaterial3d(mat_orange.clone()),
                    Transform::from_xyz(x, 1.05, z),
                ));
                commands.spawn((
                    Mesh3d(tarp_mesh.clone()),
                    MeshMaterial3d(mat_blue.clone()),
                    Transform::from_xyz(x, 2.25, z).with_scale(Vec3::new(0.65, 1.0, 0.75)),
                ));
                colliders.push(ColliderBox::from_center(x, z, 1.0, 1.0, 2.4));
            }
            SlotKind::Terminal => {
                commands.spawn((
                    Mesh3d(kiosk_mesh.clone()),
                    MeshMaterial3d(mat_blue.clone()),
                    Transform::from_xyz(x, 1.15, z),
                ));
                commands.spawn((
                    Mesh3d(tarp_mesh.clone()),
                    MeshMaterial3d(mat_blue.clone()),
                    Transform::from_xyz(x, 2.45, z),
                ));
                colliders.push(ColliderBox::from_center(x, z, 1.9, 1.5, 2.6));
            }
            SlotKind::Market => {
                commands.spawn((
                    Mesh3d(tarp_mesh.clone()),
                    MeshMaterial3d(mat_green.clone()),
                    Transform::from_xyz(x, 2.45, z),
                ));
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(2.8, 1.0, 1.2))),
                    MeshMaterial3d(mat_orange.clone()),
                    Transform::from_xyz(x, 0.5, z),
                ));
                colliders.push(ColliderBox::from_center(x, z, 1.5, 0.7, 1.2));
            }
            SlotKind::Hospital => {
                commands.spawn((
                    Mesh3d(kiosk_mesh.clone()),
                    MeshMaterial3d(mat_red.clone()),
                    Transform::from_xyz(x, 1.15, z),
                ));
                colliders.push(ColliderBox::from_center(x, z, 1.9, 1.5, 2.5));
            }
            SlotKind::Mine => {
                commands.spawn((
                    Mesh3d(kiosk_mesh.clone()),
                    MeshMaterial3d(mat_amber.clone()),
                    Transform::from_xyz(x, 1.15, z),
                ));
                colliders.push(ColliderBox::from_center(x, z, 1.9, 1.5, 2.5));
            }
            _ => {}
        }
    }

    // Pohon tropis + collider batang pohon
    let trunk_mesh = meshes.add(Cylinder::new(0.22, 2.8));
    let trunk_mat = materials.add(Color::srgb(0.42, 0.28, 0.16));
    let canopy_mesh = meshes.add(Cuboid::new(2.6, 2.0, 2.6));
    let canopy_mat = materials.add(Color::srgb(0.22, 0.54, 0.26));
    for &(tx, tz) in &[
        (-12.0_f32, -9.5_f32),
        (12.0, -9.5),
        (-28.0, 8.8),
        (36.0, 9.2),
        (-8.0, 38.0),
        (28.0, 38.0),
        (46.0, -20.0),
        (-46.0, -18.0),
    ] {
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_mat.clone()),
            Transform::from_xyz(tx, 1.4, tz),
        ));
        commands.spawn((
            Mesh3d(canopy_mesh.clone()),
            MeshMaterial3d(canopy_mat.clone()),
            Transform::from_xyz(tx, 3.6, tz).with_rotation(Quat::from_rotation_y(tx * 0.3)),
        ));
        colliders.push(ColliderBox::from_center(tx, tz, 0.45, 0.45, 3.0));
    }

    // Lampu jalan hangat di tepi simpang
    let lamp_bulb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.90, 0.55),
        emissive: LinearRgba::new(2.2, 1.6, 0.6, 1.0),
        ..default()
    });
    for &(lx, lz) in &[(-9.5_f32, 9.5_f32), (9.5, 9.5), (-9.5, -9.5), (9.5, -9.5)] {
        commands.spawn((
            Mesh3d(pole_mesh.clone()),
            MeshMaterial3d(pole_mat.clone()),
            Transform::from_xyz(lx, 2.3, lz),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.55, 0.22, 0.55))),
            MeshMaterial3d(lamp_bulb_mat.clone()),
            Transform::from_xyz(lx, 4.65, lz),
        ));
        colliders.push(ColliderBox::from_center(lx, lz, 0.3, 0.3, 4.6));
    }

    // Angkot & Ambulans ambient berdetail
    spawn_vehicle(
        &mut commands,
        &mut meshes,
        &mut materials,
        -30.0,
        -2.8,
        10.0,
        Color::srgb(0.18, 0.68, 0.88),
        false,
    );
    spawn_vehicle(
        &mut commands,
        &mut meshes,
        &mut materials,
        42.0,
        2.8,
        -12.5,
        Color::srgb(0.95, 0.95, 0.95),
        true,
    );

    // Karakter pemain berartikulasi
    let skin_mat = materials.add(Color::srgb(0.84, 0.64, 0.48));
    let pants_mat = materials.add(Color::srgb(0.16, 0.20, 0.28));
    let torso_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.44, 0.14),
        perceptual_roughness: 0.65,
        ..default()
    });
    let hat_mat = materials.add(Color::srgb(0.22, 0.22, 0.26));

    commands
        .spawn((
            Player,
            NearbySlot(None),
            Transform::from_xyz(0.0, 0.0, 12.0),
            Visibility::Visible,
        ))
        .with_children(|parent| {
            parent.spawn((
                PlayerTorso,
                Mesh3d(meshes.add(Cuboid::new(0.68, 0.78, 0.36))),
                MeshMaterial3d(torso_mat),
                Transform::from_xyz(0.0, 1.05, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.46, 0.46, 0.44))),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, 1.72, 0.0),
            ));
            parent.spawn((
                PlayerHat,
                Mesh3d(meshes.add(Cuboid::new(0.54, 0.16, 0.56))),
                MeshMaterial3d(hat_mat),
                Transform::from_xyz(0.0, 1.98, 0.04),
            ));
            for (sx, ph) in [(-0.46_f32, 0.0_f32), (0.46, std::f32::consts::PI)] {
                parent.spawn((
                    PlayerLimb { phase_offset: ph },
                    Mesh3d(meshes.add(Cuboid::new(0.20, 0.62, 0.20))),
                    MeshMaterial3d(skin_mat.clone()),
                    Transform::from_xyz(sx, 1.08, 0.0),
                ));
            }
            for (sx, ph) in [(-0.18_f32, std::f32::consts::PI), (0.18, 0.0_f32)] {
                parent.spawn((
                    PlayerLimb { phase_offset: ph },
                    Mesh3d(meshes.add(Cuboid::new(0.24, 0.66, 0.24))),
                    MeshMaterial3d(pants_mat.clone()),
                    Transform::from_xyz(sx, 0.34, 0.0),
                ));
            }
        });

    // Cahaya matahari sore tropis hangat
    commands.spawn((
        DirectionalLight {
            illuminance: 17_000.0,
            shadow_maps_enabled: true,
            color: Color::srgb(1.0, 0.92, 0.78),
            ..default()
        },
        Transform::from_xyz(35.0, 48.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Kamera third-person + DistanceFog sore hangat
    commands.spawn((
        Camera3d::default(),
        DistanceFog {
            color: Color::srgb(0.88, 0.77, 0.64),
            falloff: FogFalloff::Linear {
                start: 45.0,
                end: 175.0,
            },
            ..default()
        },
        FollowCamera {
            yaw: 0.25,
            pitch: 0.32,
            distance: 9.5,
        },
        Transform::from_xyz(2.5, 5.5, 21.0).looking_at(Vec3::new(0.0, 1.4, 12.0), Vec3::Y),
    ));

    commands.insert_resource(WorldColliders { boxes: colliders });
}

#[allow(clippy::too_many_arguments)]
fn spawn_vehicle(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    x: f32,
    lane_z: f32,
    speed: f32,
    body_color: Color,
    is_ambulance: bool,
) {
    let body_mat = materials.add(body_color);
    let glass_mat = materials.add(Color::srgb(0.16, 0.26, 0.36));
    let wheel_mat = materials.add(Color::srgb(0.08, 0.08, 0.10));

    commands
        .spawn((
            AmbientVehicle {
                lane_z,
                speed,
                bound_x: 105.0,
            },
            Transform::from_xyz(x, 0.0, lane_z),
            Visibility::Visible,
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.4, 1.45, 2.0))),
                MeshMaterial3d(body_mat),
                Transform::from_xyz(0.0, 1.05, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.6, 0.52, 2.06))),
                MeshMaterial3d(glass_mat),
                Transform::from_xyz(0.1, 1.38, 0.0),
            ));
            for &(wx, wz) in &[
                (-1.4_f32, -0.95_f32),
                (1.4, -0.95),
                (-1.4, 0.95),
                (1.4, 0.95),
            ] {
                p.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.36, 0.24))),
                    MeshMaterial3d(wheel_mat.clone()),
                    Transform::from_xyz(wx, 0.36, wz)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ));
            }
            if is_ambulance {
                p.spawn((
                    Mesh3d(meshes.add(Cuboid::new(4.44, 0.26, 2.04))),
                    MeshMaterial3d(materials.add(Color::srgb(0.86, 0.16, 0.16))),
                    Transform::from_xyz(0.0, 0.88, 0.0),
                ));
                p.spawn((
                    SirenLight,
                    Mesh3d(meshes.add(Cuboid::new(0.45, 0.20, 0.9))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(1.0, 0.2, 0.2),
                        emissive: LinearRgba::new(4.0, 0.4, 0.2, 1.0),
                        ..default()
                    })),
                    Transform::from_xyz(0.0, 1.88, 0.0),
                ));
            }
        });
}

type CamFilter = (With<Camera3d>, Without<Player>);
type LimbFilter = (Without<Player>, Without<Camera3d>);

/// Kunci kursor mouse otomatis saat bermain (free mouse look) & lepaskan di seluruh UI/menu.
pub fn sync_cursor_grab(
    session: Res<GameSession>,
    mouse_btn: Res<ButtonInput<MouseButton>>,
    mut cursor: Single<&mut CursorOptions>,
) {
    if session.phase == GamePhase::Playing {
        if mouse_btn.just_pressed(MouseButton::Left) || cursor.grab_mode != CursorGrabMode::Locked {
            cursor.grab_mode = CursorGrabMode::Locked;
            cursor.visible = false;
        }
    } else if cursor.grab_mode != CursorGrabMode::None {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn move_player_and_camera(
    time: Res<Time>,
    session: Res<GameSession>,
    colliders: Res<WorldColliders>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut player_q: Query<(&mut Transform, &mut NearbySlot), With<Player>>,
    mut cam_q: Query<(&mut Transform, &mut FollowCamera), CamFilter>,
    mut limbs_q: Query<(&mut Transform, &PlayerLimb), LimbFilter>,
) {
    let dt = time.delta_secs();
    let Ok((mut player_tf, mut nearby)) = player_q.single_mut() else {
        return;
    };
    let Ok((mut cam_tf, mut cam)) = cam_q.single_mut() else {
        return;
    };

    let mut is_moving = false;
    if session.phase == GamePhase::Menu {
        cam.yaw += 0.16 * dt;
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    } else if session.phase == GamePhase::Playing {
        // Free mouse look (atas/bawah/kanan/kiri langsung tanpa tahan klik kanan!)
        let mut delta = Vec2::ZERO;
        for ev in mouse_motion.read() {
            delta += ev.delta;
        }
        cam.yaw -= delta.x * 0.0032;
        cam.pitch = (cam.pitch + delta.y * 0.0028).clamp(-0.08, 1.18);

        // Scroll zoom kamera
        for ev in mouse_wheel.read() {
            let step = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.85,
                MouseScrollUnit::Pixel => ev.y * 0.02,
            };
            cam.distance = (cam.distance - step).clamp(4.2, 22.0);
        }

        // Cadangan keyboard Q / E untuk putar kamera
        if keys.pressed(KeyCode::KeyQ) {
            cam.yaw += 1.65 * dt;
        }
        if keys.pressed(KeyCode::KeyE) && nearby.0.is_none() {
            cam.yaw -= 1.65 * dt;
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
            is_moving = true;
            let n = dir.normalize();
            let (min_x, max_x, min_z, max_z) = session.world.world_bounds();
            let mut next_x = player_tf.translation.x + n.x * 8.2 * dt;
            let mut next_z = player_tf.translation.z + n.z * 8.2 * dt;

            for _ in 0..2 {
                for b in &colliders.boxes {
                    b.push_circle_out(&mut next_x, &mut next_z, PLAYER_RADIUS);
                }
            }
            player_tf.translation.x = next_x.clamp(min_x + 4.0, max_x - 4.0);
            player_tf.translation.z = next_z.clamp(min_z + 4.0, max_z - 4.0);
            player_tf.look_to(n, Vec3::Y);
        }
    } else {
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    }

    let t = time.elapsed_secs();
    for (mut ltf, limb) in &mut limbs_q {
        let angle = if is_moving {
            (t * 10.5 + limb.phase_offset).sin() * 0.52
        } else {
            0.0
        };
        ltf.rotation = Quat::from_rotation_x(angle);
    }

    nearby.0 = session
        .world
        .nearest_slot(player_tf.translation.x, player_tf.translation.z, 10.0)
        .map(|(s, _)| (s.kind, s.label.clone()));

    // Spring-arm camera anti-nembus dinding bangunan
    let target = player_tf.translation + Vec3::new(0.0, 1.65, 0.0);
    let desired_offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos() * cam.distance,
        cam.pitch.sin() * cam.distance + 0.55,
        cam.yaw.cos() * cam.pitch.cos() * cam.distance,
    );
    let mut safe_fraction = 1.0_f32;
    for step in 1..=24 {
        let frac = step as f32 / 24.0;
        let sample = target + desired_offset * frac;
        let hit = colliders.boxes.iter().any(|b| {
            sample.y < b.max_y + 0.35 && b.contains_point_xz(sample.x, sample.z, CAM_RADIUS)
        });
        if hit {
            safe_fraction = ((step - 1) as f32 / 24.0).max(0.18);
            break;
        }
    }
    let final_pos = target + desired_offset * safe_fraction;
    cam_tf.translation = Vec3::new(final_pos.x, final_pos.y.max(0.75), final_pos.z);
    cam_tf.look_at(target, Vec3::Y);
}

pub fn update_ambient_traffic(
    time: Res<Time>,
    mut q: Query<(&mut Transform, &AmbientVehicle)>,
    mut sirens: Query<&mut MeshMaterial3d<StandardMaterial>, With<SirenLight>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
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
    let flash = (time.elapsed_secs() * 7.0).sin() > 0.0;
    for mh in &mut sirens {
        if let Some(mut mat) = materials.get_mut(&mh.0) {
            if flash {
                mat.base_color = Color::srgb(1.0, 0.2, 0.2);
                mat.emissive = LinearRgba::new(4.5, 0.3, 0.2, 1.0);
            } else {
                mat.base_color = Color::srgb(0.2, 0.45, 1.0);
                mat.emissive = LinearRgba::new(0.2, 0.9, 4.5, 1.0);
            }
        }
    }
}

/// Warna seragam & helm pemain berubah mengikuti karier aktif.
pub fn sync_player_uniform_color(
    session: Res<GameSession>,
    torso_q: Query<&MeshMaterial3d<StandardMaterial>, With<PlayerTorso>>,
    hat_q: Query<&MeshMaterial3d<StandardMaterial>, With<PlayerHat>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !session.is_changed() {
        return;
    }
    let (vest, hat) = match session.run.job_id.as_str() {
        "tukang_parkir" | "juru_parkir_resmi" => {
            (Color::srgb(0.94, 0.44, 0.14), Color::srgb(0.22, 0.22, 0.26))
        }
        "kenek_angkot" | "supir_angkot" | "supir_travel" => {
            (Color::srgb(0.18, 0.62, 0.88), Color::srgb(0.14, 0.26, 0.42))
        }
        "supir_ambulans" => (Color::srgb(0.92, 0.22, 0.22), Color::srgb(0.95, 0.95, 0.95)),
        "supir_truk_tambang" | "operator_alat_berat" | "mandor_tambang" => {
            (Color::srgb(0.95, 0.78, 0.14), Color::srgb(0.98, 0.84, 0.12))
        }
        "manajer_tambang" | "pemilik_rental" => {
            (Color::srgb(0.24, 0.34, 0.56), Color::srgb(0.16, 0.18, 0.24))
        }
        "bos_tambang" => (Color::srgb(0.96, 0.82, 0.28), Color::srgb(0.14, 0.12, 0.10)),
        _ => (Color::srgb(0.90, 0.50, 0.20), Color::srgb(0.22, 0.22, 0.26)),
    };
    if let Ok(mh) = torso_q.single()
        && let Some(mut mat) = materials.get_mut(&mh.0)
    {
        mat.base_color = vest;
    }
    if let Ok(mh) = hat_q.single()
        && let Some(mut mat) = materials.get_mut(&mh.0)
    {
        mat.base_color = hat;
    }
}
