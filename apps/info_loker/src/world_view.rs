//! Dunia 3D Kota Gemah Ripah (low-poly halus, bulat & hidup):
//! - Karakter berartikulasi halus: Sphere kepala, Capsule3d torso/lengan/kaki, topi/helm bundar,
//!   animasi napas idle, ayun langkah + hip bobbing, serta belok halus (`Quat::slerp`).
//! - Pohon tropis multi-kanopi bulat, atap genteng limasan (pitched), NPC warga di sekitar terminal/pasar.
//! - Angkot & ambulans ambient dengan roda, kaca, lampu depan/belakang, sirene berkedip.
//! - Free mouse look aman (`window.focused`), scroll zoom, dan anti-nembus pemain & kamera.

use crate::mesh_gen::to_bevy_textured_mesh;
use crate::state::{GamePhase, GameSession};
use crate::textures::build_textures;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use il_world::ColliderBox;
use osm_baker::model::SlotKind;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerRig;

#[derive(Component)]
pub struct PlayerTorso;

#[derive(Component)]
pub struct PlayerHat;

#[derive(Component)]
pub struct PlayerLimb {
    pub phase_offset: f32,
    pub is_leg: bool,
}

#[derive(Component)]
pub struct NpcBody {
    pub phase: f32,
    pub base_y: f32,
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
pub struct ObjectiveBeacon;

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
    mut images: ResMut<Assets<Image>>,
) {
    let mut colliders = session.world.colliders.clone();
    let tex = build_textures(&mut images);

    // Tanah tropis bertekstur (bukan warna datar)
    let ground_mesh = meshes.add(Plane3d::default().mesh().size(1800.0, 1800.0));
    let ground_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.ground_albedo.clone()),
        perceptual_roughness: 0.94,
        ..default()
    });
    commands.spawn((Mesh3d(ground_mesh), MeshMaterial3d(ground_mat)));

    // Jalan bertekstur aspal tropis + normal map!
    let road_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.asphalt_albedo.clone()),
        normal_map_texture: Some(tex.asphalt_normal.clone()),
        perceptual_roughness: 0.86,
        ..default()
    });
    let stripe_mat = materials.add(Color::srgb(0.95, 0.80, 0.22));
    let zebra_mat = materials.add(Color::srgb(0.92, 0.92, 0.90));
    let curb_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.conblock_albedo.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });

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

    // Bangunan osm-baker bertekstur fasad ruko Indonesia + normal map + atap genteng terakota!
    let bldg_palette = [
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_cream.clone()),
            normal_map_texture: Some(tex.ruko_normal.clone()),
            perceptual_roughness: 0.80,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_sage.clone()),
            normal_map_texture: Some(tex.ruko_normal.clone()),
            perceptual_roughness: 0.82,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_peach.clone()),
            normal_map_texture: Some(tex.ruko_normal.clone()),
            perceptual_roughness: 0.80,
            ..default()
        }),
    ];
    let roof_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.roof_tile_albedo.clone()),
        normal_map_texture: Some(tex.roof_tile_normal.clone()),
        perceptual_roughness: 0.78,
        ..default()
    });
    let industrial_roof_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.39, 0.45),
        metallic: 0.45,
        perceptual_roughness: 0.48,
        ..default()
    });

    for (i, ch) in session.world.chunks.iter().enumerate() {
        if let Some(b_mesh) = to_bevy_textured_mesh(&ch.buildings, 6.5) {
            commands.spawn((
                Mesh3d(meshes.add(b_mesh)),
                MeshMaterial3d(bldg_palette[i % bldg_palette.len()].clone()),
            ));
        }
        if let Some(r_mesh) = to_bevy_textured_mesh(&ch.roads, 5.0) {
            commands.spawn((Mesh3d(meshes.add(r_mesh)), MeshMaterial3d(road_mat.clone())));
        }
        // Batasi jumlah mesh atap tambahan pada peta OSM besar agar FPS tetap tajam
        for (bi, b) in ch.building_boxes.iter().enumerate() {
            if bi > 220 {
                break;
            }
            let cx = (b.min_x + b.max_x) * 0.5;
            let cz = (b.min_z + b.max_z) * 0.5;
            let w = (b.max_x - b.min_x).max(2.0);
            let d = (b.max_z - b.min_z).max(2.0);
            let is_ind = b.kind == "industrial" || b.kind == "warehouse";
            let roof_h = if is_ind {
                1.8
            } else {
                (w.min(d) * 0.28).clamp(1.6, 3.8)
            };
            let r_mesh = meshes.add(Cone::new(0.74, roof_h));
            commands.spawn((
                Mesh3d(r_mesh),
                MeshMaterial3d(if is_ind {
                    industrial_roof_mat.clone()
                } else {
                    roof_mat.clone()
                }),
                Transform::from_xyz(cx, b.height + roof_h * 0.5, cz)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4))
                    .with_scale(Vec3::new(w + 1.1, 1.0, d + 1.1)),
            ));
        }
    }

    // Prop slot gameplay + collider
    let pole_mesh = meshes.add(Cylinder::new(0.11, 4.6));
    let pole_mat = materials.add(Color::srgb(0.28, 0.29, 0.32));
    let board_mesh = meshes.add(Cuboid::new(2.2, 1.4, 0.18));
    let flyer_mesh = meshes.add(Cuboid::new(0.45, 0.55, 0.04));
    let kiosk_mesh = meshes.add(Cuboid::new(3.6, 2.3, 2.8));
    let tarp_mesh = meshes.add(Cuboid::new(4.2, 0.22, 3.4));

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

    // Pohon tropis bulat multi-kanopi (halus, bukan kotak!)
    let trunk_mesh = meshes.add(Cylinder::new(0.20, 2.9));
    let trunk_mat = materials.add(Color::srgb(0.42, 0.27, 0.16));
    let leaf_main = meshes.add(Sphere::new(1.35));
    let leaf_side = meshes.add(Sphere::new(0.95));
    let leaf_mats = [
        materials.add(Color::srgb(0.22, 0.56, 0.26)),
        materials.add(Color::srgb(0.28, 0.64, 0.30)),
        materials.add(Color::srgb(0.18, 0.48, 0.22)),
    ];
    for (ti, &(tx, tz)) in [
        (-12.0_f32, -9.5_f32),
        (12.0, -9.5),
        (-28.0, 8.8),
        (36.0, 9.2),
        (-8.0, 38.0),
        (28.0, 38.0),
        (46.0, -20.0),
        (-46.0, -18.0),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_mat.clone()),
            Transform::from_xyz(tx, 1.45, tz),
        ));
        commands.spawn((
            Mesh3d(leaf_main.clone()),
            MeshMaterial3d(leaf_mats[ti % leaf_mats.len()].clone()),
            Transform::from_xyz(tx, 3.6, tz),
        ));
        commands.spawn((
            Mesh3d(leaf_side.clone()),
            MeshMaterial3d(leaf_mats[(ti + 1) % leaf_mats.len()].clone()),
            Transform::from_xyz(tx + 0.85, 3.25, tz + 0.4),
        ));
        commands.spawn((
            Mesh3d(leaf_side.clone()),
            MeshMaterial3d(leaf_mats[(ti + 2) % leaf_mats.len()].clone()),
            Transform::from_xyz(tx - 0.8, 3.15, tz - 0.5),
        ));
        colliders.push(ColliderBox::from_center(tx, tz, 0.45, 0.45, 3.2));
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
            Mesh3d(meshes.add(Sphere::new(0.28))),
            MeshMaterial3d(lamp_bulb_mat.clone()),
            Transform::from_xyz(lx, 4.68, lz),
        ));
        colliders.push(ColliderBox::from_center(lx, lz, 0.3, 0.3, 4.6));
    }

    // NPC warga di sekitar Kota Gemah Ripah (animasi napas idle agar kota hidup!)
    for (ni, &(nx, nz, col)) in [
        (9.5_f32, 8.8_f32, Color::srgb(0.22, 0.66, 0.58)),
        (-10.2, -10.5, Color::srgb(0.84, 0.38, 0.56)),
        (22.0, -9.2, Color::srgb(0.36, 0.50, 0.86)),
        (-22.5, 9.0, Color::srgb(0.82, 0.62, 0.24)),
    ]
    .iter()
    .enumerate()
    {
        spawn_npc(
            &mut commands,
            &mut meshes,
            &mut materials,
            nx,
            nz,
            col,
            ni as f32 * 1.4,
        );
    }

    // Angkot & Ambulans ambient berdetail (lampu depan/belakang + sirene)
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

    // Deretan motor matic/bebek terparkir di dekat Pos Parkir
    let sp = session.spawn_pos;
    for (mi, &(ox, oz, mc)) in [
        (3.5_f32, -2.5_f32, Color::srgb(0.84, 0.18, 0.18)),
        (5.0, -2.5, Color::srgb(0.16, 0.22, 0.34)),
        (6.5, -2.5, Color::srgb(0.92, 0.92, 0.90)),
    ]
    .iter()
    .enumerate()
    {
        spawn_motor(
            &mut commands,
            &mut meshes,
            &mut materials,
            sp.x + ox,
            sp.y + oz,
            mc,
            mi as f32 * 0.15,
        );
    }

    // Truk tambang kuning-hitam (ciri khas Bumi Rata) di dekat slot Mine bila ada
    if let Some(mine_slot) = session
        .world
        .slots
        .iter()
        .find(|s| s.kind == SlotKind::Mine)
    {
        spawn_dump_truck(
            &mut commands,
            &mut meshes,
            &mut materials,
            mine_slot.pos[0] + 5.5,
            mine_slot.pos[2] + 3.0,
        );
    }

    // Beacon misi 3D berputar di atas target objektif saat ini!
    commands.spawn((
        ObjectiveBeacon,
        Mesh3d(meshes.add(Cone::new(0.85, 2.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.12),
            emissive: LinearRgba::new(3.5, 2.4, 0.2, 1.0),
            ..default()
        })),
        Transform::from_xyz(sp.x, 8.0, sp.y)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
    ));

    // Karakter pemain halus di titik spawn AMAN (tidak pernah di dalam gedung OSM!)
    let skin_mat = materials.add(Color::srgb(0.86, 0.66, 0.50));
    let pants_mat = materials.add(Color::srgb(0.16, 0.20, 0.28));
    let torso_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.44, 0.14),
        perceptual_roughness: 0.58,
        ..default()
    });
    let hat_mat = materials.add(Color::srgb(0.22, 0.22, 0.26));

    commands
        .spawn((
            Player,
            NearbySlot(None),
            Transform::from_xyz(sp.x, 0.0, sp.y),
            Visibility::Visible,
        ))
        .with_children(|root| {
            root.spawn((PlayerRig, Transform::default(), Visibility::Visible))
                .with_children(|rig| {
                    rig.spawn((
                        PlayerTorso,
                        Mesh3d(meshes.add(Capsule3d::new(0.28, 0.46))),
                        MeshMaterial3d(torso_mat),
                        Transform::from_xyz(0.0, 1.05, 0.0),
                    ));
                    rig.spawn((
                        Mesh3d(meshes.add(Sphere::new(0.24))),
                        MeshMaterial3d(skin_mat.clone()),
                        Transform::from_xyz(0.0, 1.72, 0.0),
                    ));
                    // Topi/helm bundar dengan brim
                    rig.spawn((
                        PlayerHat,
                        Mesh3d(meshes.add(Cylinder::new(0.27, 0.14))),
                        MeshMaterial3d(hat_mat.clone()),
                        Transform::from_xyz(0.0, 1.90, 0.0),
                    ));
                    rig.spawn((
                        Mesh3d(meshes.add(Cylinder::new(0.32, 0.04))),
                        MeshMaterial3d(hat_mat),
                        Transform::from_xyz(0.0, 1.84, 0.04),
                    ));
                    // Lengan kapsul
                    for (sx, ph) in [(-0.38_f32, 0.0_f32), (0.38, std::f32::consts::PI)] {
                        rig.spawn((
                            PlayerLimb {
                                phase_offset: ph,
                                is_leg: false,
                            },
                            Mesh3d(meshes.add(Capsule3d::new(0.095, 0.40))),
                            MeshMaterial3d(skin_mat.clone()),
                            Transform::from_xyz(sx, 1.08, 0.0),
                        ));
                    }
                    // Kaki kapsul
                    for (sx, ph) in [(-0.14_f32, std::f32::consts::PI), (0.14, 0.0_f32)] {
                        rig.spawn((
                            PlayerLimb {
                                phase_offset: ph,
                                is_leg: true,
                            },
                            Mesh3d(meshes.add(Capsule3d::new(0.11, 0.44))),
                            MeshMaterial3d(pants_mat.clone()),
                            Transform::from_xyz(sx, 0.36, 0.0),
                        ));
                    }
                });
        });

    commands.spawn((
        DirectionalLight {
            illuminance: 17_000.0,
            shadow_maps_enabled: true,
            color: Color::srgb(1.0, 0.92, 0.78),
            ..default()
        },
        Transform::from_xyz(35.0, 48.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Hdr,
        Tonemapping::AcesFitted,
        DistanceFog {
            color: Color::srgb(0.86, 0.78, 0.68),
            falloff: FogFalloff::Linear {
                start: 55.0,
                end: 210.0,
            },
            ..default()
        },
        FollowCamera {
            yaw: 0.25,
            pitch: 0.30,
            distance: 9.0,
        },
        Transform::from_xyz(sp.x + 2.5, 5.5, sp.y + 9.0)
            .looking_at(Vec3::new(sp.x, 1.4, sp.y), Vec3::Y),
    ));

    commands.insert_resource(WorldColliders { boxes: colliders });
}

fn spawn_motor(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    x: f32,
    z: f32,
    color: Color,
    yaw: f32,
) {
    let body = materials.add(StandardMaterial {
        base_color: color,
        metallic: 0.25,
        perceptual_roughness: 0.35,
        ..default()
    });
    let dark = materials.add(Color::srgb(0.10, 0.10, 0.12));
    commands
        .spawn((
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
        ))
        .with_children(|p| {
            // Bodi & jok motor matic
            p.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.24, 1.05))),
                MeshMaterial3d(body),
                Transform::from_xyz(0.0, 0.62, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.32, 0.14, 0.65))),
                MeshMaterial3d(dark.clone()),
                Transform::from_xyz(0.0, 0.84, -0.1),
            ));
            // Stang
            p.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.035, 0.68))),
                MeshMaterial3d(dark.clone()),
                Transform::from_xyz(0.0, 1.06, 0.42)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ));
            // Roda depan & belakang
            for wz in [-0.55_f32, 0.55] {
                p.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.24, 0.12))),
                    MeshMaterial3d(dark.clone()),
                    Transform::from_xyz(0.0, 0.24, wz)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ));
            }
        });
}

fn spawn_dump_truck(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    x: f32,
    z: f32,
) {
    let yellow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.72, 0.12),
        metallic: 0.30,
        perceptual_roughness: 0.48,
        ..default()
    });
    let dark = materials.add(Color::srgb(0.11, 0.12, 0.14));
    let glass = materials.add(Color::srgb(0.16, 0.26, 0.36));
    commands
        .spawn((Transform::from_xyz(x, 0.0, z), Visibility::Visible))
        .with_children(|p| {
            // Kabin depan truk tambang
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.2, 2.0, 2.4))),
                MeshMaterial3d(yellow.clone()),
                Transform::from_xyz(2.1, 1.8, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.26, 0.7, 2.1))),
                MeshMaterial3d(glass),
                Transform::from_xyz(2.12, 2.25, 0.0),
            ));
            // Bak muatan besar
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.6, 1.85, 2.7))),
                MeshMaterial3d(yellow),
                Transform::from_xyz(-1.4, 1.95, 0.0),
            ));
            // Sasis & 6 roda raksasa
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.8, 0.45, 1.8))),
                MeshMaterial3d(dark.clone()),
                Transform::from_xyz(0.2, 0.9, 0.0),
            ));
            for &(wx, wz) in &[
                (2.0_f32, -1.25_f32),
                (2.0, 1.25),
                (-0.7, -1.25),
                (-0.7, 1.25),
                (-2.4, -1.25),
                (-2.4, 1.25),
            ] {
                p.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.68, 0.42))),
                    MeshMaterial3d(dark.clone()),
                    Transform::from_xyz(wx, 0.68, wz)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ));
            }
        });
}

fn spawn_npc(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    x: f32,
    z: f32,
    shirt: Color,
    phase: f32,
) {
    let skin = materials.add(Color::srgb(0.84, 0.64, 0.48));
    let body = materials.add(shirt);
    let pants = materials.add(Color::srgb(0.20, 0.22, 0.28));
    commands
        .spawn((
            NpcBody { phase, base_y: 0.0 },
            Transform::from_xyz(x, 0.0, z),
            Visibility::Visible,
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.25, 0.44))),
                MeshMaterial3d(body),
                Transform::from_xyz(0.0, 1.0, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Sphere::new(0.22))),
                MeshMaterial3d(skin),
                Transform::from_xyz(0.0, 1.62, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.14, 0.42))),
                MeshMaterial3d(pants),
                Transform::from_xyz(0.0, 0.38, 0.0),
            ));
        });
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
    let body_mat = materials.add(StandardMaterial {
        base_color: body_color,
        perceptual_roughness: 0.40,
        ..default()
    });
    let glass_mat = materials.add(Color::srgb(0.16, 0.26, 0.38));
    let wheel_mat = materials.add(Color::srgb(0.08, 0.08, 0.10));
    let head_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.94, 0.65),
        emissive: LinearRgba::new(2.5, 2.2, 1.0, 1.0),
        ..default()
    });
    let tail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.15, 0.15),
        emissive: LinearRgba::new(2.2, 0.2, 0.2, 1.0),
        ..default()
    });
    let front_x = if speed >= 0.0 { 2.22 } else { -2.22 };
    let back_x = -front_x;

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
            // Bodi bawah & atap membulat
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.4, 1.15, 2.0))),
                MeshMaterial3d(body_mat.clone()),
                Transform::from_xyz(0.0, 0.92, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.88, 2.4))),
                MeshMaterial3d(body_mat),
                Transform::from_xyz(0.0, 1.48, 0.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.45, 1.0, 1.0)),
            ));
            // Kaca depan/samping
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.5, 0.44, 2.04))),
                MeshMaterial3d(glass_mat),
                Transform::from_xyz(0.05, 1.42, 0.0),
            ));
            // Lampu depan & belakang
            for wz in [-0.65_f32, 0.65] {
                p.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.14))),
                    MeshMaterial3d(head_mat.clone()),
                    Transform::from_xyz(front_x, 0.85, wz),
                ));
                p.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.12))),
                    MeshMaterial3d(tail_mat.clone()),
                    Transform::from_xyz(back_x, 0.85, wz),
                ));
            }
            // 4 roda
            for &(wx, wz) in &[
                (-1.4_f32, -0.96_f32),
                (1.4, -0.96),
                (-1.4, 0.96),
                (1.4, 0.96),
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
                    Mesh3d(meshes.add(Cuboid::new(4.44, 0.24, 2.05))),
                    MeshMaterial3d(materials.add(Color::srgb(0.86, 0.16, 0.16))),
                    Transform::from_xyz(0.0, 0.88, 0.0),
                ));
                p.spawn((
                    SirenLight,
                    Mesh3d(meshes.add(Capsule3d::new(0.10, 0.65))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(1.0, 0.2, 0.2),
                        emissive: LinearRgba::new(4.0, 0.4, 0.2, 1.0),
                        ..default()
                    })),
                    Transform::from_xyz(0.0, 1.94, 0.0)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ));
            }
        });
}

type CamFilter = (
    With<Camera3d>,
    Without<Player>,
    Without<PlayerRig>,
    Without<PlayerLimb>,
);
type RigFilter = (
    With<PlayerRig>,
    Without<Player>,
    Without<Camera3d>,
    Without<PlayerLimb>,
);
type LimbFilter = (
    With<PlayerLimb>,
    Without<Player>,
    Without<Camera3d>,
    Without<PlayerRig>,
);
type NpcFilter = (Without<AmbientVehicle>, Without<ObjectiveBeacon>);
type BeaconFilter = (
    With<ObjectiveBeacon>,
    Without<AmbientVehicle>,
    Without<NpcBody>,
);

/// Kunci kursor mouse HANYA saat bermain & window sedang aktif; lepas di seluruh menu/UI.
pub fn sync_cursor_grab(
    session: Res<GameSession>,
    window: Single<&Window>,
    mut cursor: Single<&mut CursorOptions>,
) {
    if session.phase == GamePhase::Playing && window.focused {
        if cursor.grab_mode != CursorGrabMode::Locked {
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
    mut session: ResMut<GameSession>,
    colliders: Res<WorldColliders>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut player_q: Query<(&mut Transform, &mut NearbySlot), With<Player>>,
    mut rig_q: Query<&mut Transform, RigFilter>,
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
        let mut delta = Vec2::ZERO;
        for ev in mouse_motion.read() {
            delta += ev.delta;
        }
        cam.yaw -= delta.x * 0.0032;
        cam.pitch = (cam.pitch + delta.y * 0.0028).clamp(-0.08, 1.18);

        for ev in mouse_wheel.read() {
            let step = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.85,
                MouseScrollUnit::Pixel => ev.y * 0.02,
            };
            cam.distance = (cam.distance - step).clamp(4.2, 22.0);
        }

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

            // Belok halus (`Quat::slerp`) — tidak patah/kaku!
            let target_yaw = (-n.x).atan2(-n.z);
            let target_rot = Quat::from_rotation_y(target_yaw);
            player_tf.rotation = player_tf.rotation.slerp(target_rot, (dt * 12.0).min(1.0));
            session.player_yaw = target_yaw;
        }
    } else {
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    }

    session.player_pos = Vec2::new(player_tf.translation.x, player_tf.translation.z);

    // Animasi halus: napas idle + bobbing pinggul & condong ke depan saat jalan
    let t = time.elapsed_secs();
    if let Ok(mut rig) = rig_q.single_mut() {
        if is_moving {
            rig.translation.y = (t * 21.0).sin().abs() * 0.09;
            rig.rotation = Quat::from_rotation_x(-0.08);
        } else {
            rig.translation.y = (t * 2.4).sin() * 0.025;
            rig.rotation = rig.rotation.slerp(Quat::IDENTITY, (dt * 10.0).min(1.0));
        }
    }
    for (mut ltf, limb) in &mut limbs_q {
        let target_ang = if is_moving {
            let amp = if limb.is_leg { 0.62 } else { 0.48 };
            (t * 10.5 + limb.phase_offset).sin() * amp
        } else {
            0.0
        };
        let target_q = Quat::from_rotation_x(target_ang);
        ltf.rotation = ltf.rotation.slerp(target_q, (dt * 14.0).min(1.0));
    }

    nearby.0 = session
        .world
        .nearest_slot(player_tf.translation.x, player_tf.translation.z, 10.0)
        .map(|(s, _)| (s.kind, s.label.clone()));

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
    session: Res<GameSession>,
    mut q: Query<(&mut Transform, &AmbientVehicle)>,
    mut npcs: Query<(&mut Transform, &NpcBody), NpcFilter>,
    mut beacons: Query<&mut Transform, BeaconFilter>,
    mut sirens: Query<&mut MeshMaterial3d<StandardMaterial>, With<SirenLight>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    for (mut tf, a) in &mut q {
        tf.translation.x += a.speed * dt;
        tf.translation.z = a.lane_z;
        if tf.translation.x > a.bound_x {
            tf.translation.x = -a.bound_x;
        } else if tf.translation.x < -a.bound_x {
            tf.translation.x = a.bound_x;
        }
    }
    for (mut tf, npc) in &mut npcs {
        tf.translation.y = npc.base_y + (t * 2.1 + npc.phase).sin().abs() * 0.04;
    }
    let obj = session.current_objective();
    if let Ok(mut btf) = beacons.single_mut() {
        if let Some(pos) = obj.target_pos {
            btf.translation = Vec3::new(pos.x, 7.6 + (t * 3.0).sin() * 0.8, pos.y);
            btf.rotation =
                Quat::from_rotation_x(std::f32::consts::PI) * Quat::from_rotation_y(t * 2.2);
        } else {
            btf.translation = Vec3::new(0.0, -50.0, 0.0);
        }
    }
    let flash = (t * 7.0).sin() > 0.0;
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
