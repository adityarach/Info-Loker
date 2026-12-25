//! Dunia 3D Kota Gemah Ripah v0.7 (Clean-Slate Curated Indonesian District).
//! Seluruh bangunan, kendaraan, tiang listrik, dan papan loker dibuat via **Sculta** (`.glb`).
//! Seluruh karakter manusia (pemain + 14 NPC) memakai animasi **`UAL1` hasil retarget Blender 5.3**.
//! Semua kaki karakter, ban motor, angkot, dan properti menapak tepat di `district::ground_height(x, z)`.

use crate::anims::{AnimClip, CharAnimState, load_char_anim_bank};
use crate::district::{
    ANGKOT_BAY_POS, ANGKOT_STOPS, BOARD_POS, BOARD_YAW, HOME_INTERACT_POS, KLINIK_POS, KOS_POS,
    PARKING_BAYS, PARKING_DUTY_POS, PARKING_MAX, PARKING_MIN, PARKING_Y, ROAD_HALF_W, ROAD_Y,
    SIDEWALK_OUTER, SIDEWALK_Y, TAMBANG_POS, WARUNG_POS, WORLD_MAX, WORLD_MIN,
    build_district_colliders, ground_height,
};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, Interact};
use crate::textures::build_textures;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::GltfAssetLabel;
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use il_world::ColliderBox;

const CHAR_MODELS: &[(&str, &str)] = &[
    ("man_casual", "models/chars/man_casual_anim.glb"),
    ("man_casual2", "models/chars/man_casual2_anim.glb"),
    ("man_worker", "models/chars/man_worker_anim.glb"),
    ("man_suit", "models/chars/man_suit_anim.glb"),
    ("woman_casual", "models/chars/woman_casual_anim.glb"),
    ("woman_worker", "models/chars/woman_worker_anim.glb"),
];

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerAngkot;

#[derive(Component)]
pub struct PlayerAmbulans;

#[derive(Component)]
pub struct SirenLight {
    pub is_red: bool,
}

#[derive(Component)]
pub struct AmbientTraffic {
    pub z_lane: f32,
    pub speed: f32,
    pub min_x: f32,
    pub max_x: f32,
}

#[derive(Component)]
pub struct SidewalkNpc {
    pub z_walk: f32,
    pub speed: f32,
    pub dir: f32,
    pub min_x: f32,
    pub max_x: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParkState {
    Arriving,
    WaitingToPark,
    MovingIn,
    Parked,
    WaitingToExit,
    Leaving,
}

#[derive(Component)]
pub struct ParkableMotor {
    pub bay_idx: usize,
    pub state: ParkState,
    pub timer: f32,
    pub target_pos: Vec2,
    pub target_yaw: f32,
}

#[derive(Component)]
pub struct AngkotStopMarker;

#[derive(Component)]
pub struct FollowCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

#[derive(Component)]
pub struct ObjectiveBeacon;

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct NightLampLight;

#[derive(Component)]
pub struct NearbyInteract(pub Option<(Interact, String, Option<Entity>)>);

#[derive(Resource, Default)]
pub struct WorldColliders {
    pub boxes: Vec<ColliderBox>,
}

const PLAYER_RADIUS: f32 = 0.45;
const CAM_RADIUS: f32 = 0.40;

#[allow(clippy::too_many_arguments)]
pub fn setup_world(
    mut commands: Commands,
    session: Res<GameSession>,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let bank = load_char_anim_bank(&asset_server, &mut graphs, CHAR_MODELS);
    commands.insert_resource(bank);

    let tex = build_textures(&mut images);
    let colliders = build_district_colliders();
    commands.insert_resource(WorldColliders { boxes: colliders });

    // 1. Permukaan kota presisi (ground, aspal, trotoar kanstin hitam-putih, conblock parkir!)
    spawn_roads_and_ground(&mut commands, &mut meshes, &mut materials, &tex);

    // 2. Bangunan & properti Sculta `.glb` + signage nyata + properti hidup + awan + siluet kota
    spawn_sculta_district(&mut commands, &asset_server, &mut meshes, &mut materials);
    spawn_signage_and_life_props(&mut commands, &asset_server, &mut meshes, &mut materials);
    spawn_lowpoly_clouds(&mut commands, &mut meshes, &mut materials);
    spawn_horizon_backdrop(&mut commands, &mut meshes, &mut materials, &tex);

    // 3. Pohon kelapa, pohon rindang, semak & rambu CC0 Quaternius
    spawn_tropical_foliage(&mut commands, &asset_server);

    // 4. Kendaraan: Angkot biru (`[F]`), Ambulans (`[F]`/`[G]` sirene), 3 warna motor matic!
    let angkot_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/angkot.glb"));
    let amb_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/ambulans.glb"));
    let motor_red =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/motor_matic.glb"));
    let motor_white =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/motor_matic_white.glb"));
    let motor_teal =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/motor_matic_teal.glb"));
    let motor_variants = [motor_red, motor_white, motor_teal];

    let angkot_decal_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/angkot_rear.png")),
        emissive: LinearRgba::new(0.04, 0.12, 0.14, 1.0),
        perceptual_roughness: 0.55,
        ..default()
    });
    let angkot_decal_mesh = meshes.add(Rectangle::new(1.18, 0.36));

    let ay = ground_height(ANGKOT_BAY_POS.x, ANGKOT_BAY_POS.y);
    commands
        .spawn((
            PlayerAngkot,
            WorldAssetRoot(angkot_scene.clone()),
            Transform::from_xyz(ANGKOT_BAY_POS.x, ay, ANGKOT_BAY_POS.y)
                .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(angkot_decal_mesh.clone()),
                MeshMaterial3d(angkot_decal_mat.clone()),
                Transform::from_xyz(0.0, 1.60, 1.995),
            ));
        });

    // Ambulans interaktif di depan Klinik Harapan (dilengkapi lampu sirene merah/biru!)
    let ky = ground_height(KLINIK_POS.x, -8.5);
    commands
        .spawn((
            PlayerAmbulans,
            WorldAssetRoot(amb_scene),
            Transform::from_xyz(KLINIK_POS.x, ky, -8.6)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        ))
        .with_children(|r| {
            r.spawn((
                SirenLight { is_red: true },
                PointLight {
                    color: Color::srgb(1.0, 0.12, 0.12),
                    intensity: 0.0,
                    range: 16.0,
                    ..default()
                },
                Transform::from_xyz(-0.45, 2.55, 0.0),
            ));
            r.spawn((
                SirenLight { is_red: false },
                PointLight {
                    color: Color::srgb(0.14, 0.42, 1.0),
                    intensity: 0.0,
                    range: 16.0,
                    ..default()
                },
                Transform::from_xyz(0.45, 2.55, 0.0),
            ));
            let red_cross = materials.add(Color::srgb(0.84, 0.14, 0.14));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.18, 0.62, 0.04))),
                MeshMaterial3d(red_cross.clone()),
                Transform::from_xyz(0.0, 1.48, 2.02),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.62, 0.18, 0.04))),
                MeshMaterial3d(red_cross),
                Transform::from_xyz(0.0, 1.48, 2.02),
            ));
        });

    // Motor parkir hiasan beragam warna (merah, putih, teal) di depan Warung Bu Sari & Kos Putra
    for (idx, &(mx, mz, yaw)) in [
        (-15.2_f32, -8.8_f32, 0.35_f32),
        (-16.4, -8.9, 0.15),
        (-21.2, -9.8, -0.35),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            WorldAssetRoot(motor_variants[idx % motor_variants.len()].clone()),
            Transform::from_xyz(mx, ground_height(mx, mz), mz)
                .with_rotation(Quat::from_rotation_y(yaw)),
        ));
    }

    // 2 kendaraan lalu lintas ambient di Jalan Utama
    commands
        .spawn((
            AmbientTraffic {
                z_lane: 2.5,
                speed: 7.5,
                min_x: -95.0,
                max_x: 95.0,
            },
            WorldAssetRoot(angkot_scene),
            Transform::from_xyz(-32.0, ROAD_Y, 2.5)
                .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(angkot_decal_mesh),
                MeshMaterial3d(angkot_decal_mat),
                Transform::from_xyz(0.0, 1.60, 1.995),
            ));
        });

    // 3 motor aktif untuk misi GTA-style Tukang Parkir di Lahan Parkir Pasar!
    for (i, &(bay_pos, bay_yaw)) in PARKING_BAYS.iter().take(3).enumerate() {
        let start_z = 5.5 + i as f32 * 0.2;
        let state = if i < 2 {
            ParkState::WaitingToPark
        } else {
            ParkState::Arriving
        };
        let pos = Vec2::new(bay_pos.x, if i < 2 { 11.4 } else { start_z });
        commands.spawn((
            ParkableMotor {
                bay_idx: i,
                state,
                timer: 0.0,
                target_pos: bay_pos,
                target_yaw: bay_yaw,
            },
            WorldAssetRoot(motor_variants[i % motor_variants.len()].clone()),
            Transform::from_xyz(pos.x, ground_height(pos.x, pos.y), pos.y)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
    }

    // Penanda halte angkot (ring hijau pipih tepat di dalam trotoar, tidak tumpah ke kanstin!)
    let stop_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.16, 0.86, 0.48, 0.90),
        emissive: LinearRgba::new(0.10, 0.55, 0.28, 1.0),
        cull_mode: None,
        ..default()
    });
    let stop_mesh = meshes.add(Annulus::new(0.76, 0.96));
    for &(pos, _) in &ANGKOT_STOPS {
        commands.spawn((
            AngkotStopMarker,
            Mesh3d(stop_mesh.clone()),
            MeshMaterial3d(stop_mat.clone()),
            Transform::from_xyz(pos.x, SIDEWALK_Y + 0.015, pos.y)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        ));
    }

    // 5. 14 NPC manusia beranimasi asli (UAL1 baked clips!)
    spawn_animated_npcs(&mut commands, &asset_server);

    // 6. Penanda panah emas di atas target misi aktif
    commands.spawn((
        ObjectiveBeacon,
        Mesh3d(meshes.add(Cone::new(0.42, 1.15).mesh().resolution(4).build())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.16),
            emissive: LinearRgba::new(2.2, 1.6, 0.15, 1.0),
            ..default()
        })),
        Transform::from_xyz(BOARD_POS.x, 4.3, BOARD_POS.y)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
    ));

    // 7. Karakter pemain manusia asli (menapak tepat di trotoar depan Kos Mawar!)
    let sp = session.player_pos;
    let py = ground_height(sp.x, sp.y);
    commands
        .spawn((
            Player,
            CharAnimState::new("man_casual", AnimClip::Idle),
            NearbyInteract(None),
            Transform::from_xyz(sp.x, py, sp.y)
                .with_rotation(Quat::from_rotation_y(session.player_yaw)),
            Visibility::Visible,
        ))
        .with_children(|root| {
            root.spawn((
                WorldAssetRoot(
                    asset_server.load(
                        GltfAssetLabel::Scene(0).from_asset("models/chars/man_casual_anim.glb"),
                    ),
                ),
                Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
        });

    // Matahari pagi tropis hangat keemasan + bayangan lembut kebiruan!
    commands.spawn((
        SunLight,
        DirectionalLight {
            illuminance: 20_000.0,
            shadow_maps_enabled: true,
            color: Color::srgb(1.0, 0.92, 0.78),
            ..default()
        },
        Transform::from_xyz(34.0, 48.0, 38.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Hdr,
        Tonemapping::AcesFitted,
        DistanceFog {
            color: Color::srgb(0.68, 0.82, 0.96),
            falloff: FogFalloff::Linear {
                start: 46.0,
                end: 132.0,
            },
            ..default()
        },
        FollowCamera {
            yaw: -1.32,
            pitch: 0.15,
            distance: 5.5,
        },
        Transform::from_xyz(sp.x - 5.4, py + 2.3, sp.y + 1.4)
            .looking_at(Vec3::new(sp.x + 4.8, py + 1.55, sp.y - 1.5), Vec3::Y),
    ));
}

fn tile_cuboid_uv(sx: f32, sy: f32, sz: f32, tile_m: f32) -> Mesh {
    let mut mesh = Cuboid::new(sx, sy, sz).mesh().build();
    if let (
        Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)),
        Some(bevy::mesh::VertexAttributeValues::Float32x3(norm)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
    ) {
        let uvs: Vec<[f32; 2]> = pos
            .iter()
            .zip(norm.iter())
            .map(|(p, n)| {
                if n[1].abs() > 0.5 {
                    [p[0] / tile_m, p[2] / tile_m]
                } else if n[0].abs() > 0.5 {
                    [p[2] / tile_m, p[1] / tile_m]
                } else {
                    [p[0] / tile_m, p[1] / tile_m]
                }
            })
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    }
    mesh
}

fn spawn_roads_and_ground(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &crate::textures::ProceduralTextures,
) {
    // Tanah hijau/tanah tropis lembut (diperluas + UV berulang rapat)
    let mut ground_mesh = Plane3d::default().mesh().size(320.0, 320.0).build();
    if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
        ground_mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    {
        for uv in uvs.iter_mut() {
            uv[0] *= 24.0;
            uv[1] *= 24.0;
        }
    }
    commands.spawn((
        Mesh3d(meshes.add(ground_mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(tex.ground_albedo.clone()),
            perceptual_roughness: 0.96,
            ..default()
        })),
    ));

    let asphalt_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.asphalt_albedo.clone()),
        normal_map_texture: Some(tex.asphalt_normal.clone()),
        perceptual_roughness: 0.88,
        ..default()
    });
    let sidewalk_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.conblock_albedo.clone()),
        perceptual_roughness: 0.92,
        ..default()
    });
    let curb_black = materials.add(Color::srgb(0.14, 0.14, 0.15));
    let curb_white = materials.add(Color::srgb(0.88, 0.86, 0.82));
    let stripe_yellow = materials.add(Color::srgb(0.95, 0.78, 0.18));

    // Aspal Jalan Utama (East-West) & Jalan Pasar (North-South) menerus jauh ke kabut!
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(280.0, ROAD_Y, ROAD_HALF_W * 2.0, 4.0))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, ROAD_Y * 0.5, 0.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(ROAD_HALF_W * 2.0, ROAD_Y, 260.0, 4.0))),
        MeshMaterial3d(asphalt_mat),
        Transform::from_xyz(0.0, ROAD_Y * 0.5, 0.0),
    ));

    // Marka kuning putus-putus & zebra cross tepat di atas aspal
    let dash = meshes.add(Cuboid::new(2.8, 0.015, 0.22));
    for i in -17..=17 {
        let x = i as f32 * 6.5;
        if x.abs() > 7.5 {
            commands.spawn((
                Mesh3d(dash.clone()),
                MeshMaterial3d(stripe_yellow.clone()),
                Transform::from_xyz(x, ROAD_Y + 0.008, 0.0),
            ));
        }
        let z = i as f32 * 6.5;
        if z.abs() > 7.5 {
            commands.spawn((
                Mesh3d(dash.clone()),
                MeshMaterial3d(stripe_yellow.clone()),
                Transform::from_xyz(0.0, ROAD_Y + 0.008, z)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }
    let zebra = meshes.add(Cuboid::new(0.65, 0.015, 3.0));
    for j in -3..=3 {
        let off = j as f32 * 1.25;
        commands.spawn((
            Mesh3d(zebra.clone()),
            MeshMaterial3d(curb_white.clone()),
            Transform::from_xyz(off, ROAD_Y + 0.009, 6.8),
        ));
        commands.spawn((
            Mesh3d(zebra.clone()),
            MeshMaterial3d(curb_white.clone()),
            Transform::from_xyz(off, ROAD_Y + 0.009, -6.8),
        ));
    }

    // Trotoar paving (`y = 0.16`, UV proporsional 2.2 m!) di keempat sisi jalan + kanstin hitam-putih
    let sw_w = SIDEWALK_OUTER - ROAD_HALF_W;
    for &(cx, cz, sx, sz) in &[
        (-68.0_f32, -6.3_f32, 121.0_f32, sw_w),
        (68.0, -6.3, 121.0, sw_w),
        (-68.0, 6.3, 121.0, sw_w),
        (68.0, 6.3, 121.0, sw_w),
        (-6.3, -64.0, sw_w, 113.0),
        (6.3, -64.0, sw_w, 113.0),
        (-6.3, 64.0, sw_w, 113.0),
        (6.3, 64.0, sw_w, 113.0),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(sx, SIDEWALK_Y, sz, 2.2))),
            MeshMaterial3d(sidewalk_mat.clone()),
            Transform::from_xyz(cx, SIDEWALK_Y * 0.5, cz),
        ));
    }
    let curb_seg = meshes.add(Cuboid::new(1.8, SIDEWALK_Y + 0.02, 0.24));
    for i in -38..=38 {
        let x = i as f32 * 1.9;
        if x.abs() < 7.8 {
            continue;
        }
        let mat = if i % 2 == 0 {
            curb_black.clone()
        } else {
            curb_white.clone()
        };
        commands.spawn((
            Mesh3d(curb_seg.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(x, SIDEWALK_Y * 0.5, -ROAD_HALF_W - 0.12),
        ));
        commands.spawn((
            Mesh3d(curb_seg.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(x, SIDEWALK_Y * 0.5, ROAD_HALF_W + 0.12),
        ));
    }

    // Lahan Parkir Pasar (paving conblock rapi + garis putih 6 slot!)
    let pw = PARKING_MAX.x - PARKING_MIN.x;
    let pd = PARKING_MAX.y - PARKING_MIN.y;
    let pcx = (PARKING_MIN.x + PARKING_MAX.x) * 0.5;
    let pcz = (PARKING_MIN.y + PARKING_MAX.y) * 0.5;
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(pw, PARKING_Y, pd, 2.2))),
        MeshMaterial3d(sidewalk_mat),
        Transform::from_xyz(pcx, PARKING_Y * 0.5, pcz),
    ));
    let line_mesh = meshes.add(Cuboid::new(0.16, 0.018, 4.8));
    for i in 0..=6 {
        let lx = 11.75 + i as f32 * 3.5;
        commands.spawn((
            Mesh3d(line_mesh.clone()),
            MeshMaterial3d(curb_white.clone()),
            Transform::from_xyz(lx, PARKING_Y + 0.009, 13.8),
        ));
    }
}

fn spawn_horizon_backdrop(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &crate::textures::ProceduralTextures,
) {
    let wall_mats = [
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_cream.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_sage.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_peach.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.house_cream.clone()),
            perceptual_roughness: 0.92,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.house_warm.clone()),
            perceptual_roughness: 0.92,
            ..default()
        }),
    ];
    let roof_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.roof_tile_albedo.clone()),
        normal_map_texture: Some(tex.roof_tile_normal.clone()),
        perceptual_roughness: 0.85,
        ..default()
    });
    let fence_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.70, 0.67, 0.60),
        perceptual_roughness: 0.95,
        ..default()
    });

    // Tembok/pagar pembatas rendah di sekitar Lahan Parkir Pasar & sisi belakang
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.32, 1.15, 18.0))),
        MeshMaterial3d(fence_mat.clone()),
        Transform::from_xyz(PARKING_MAX.x + 0.16, 0.58, 18.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(24.0, 1.05, 0.32))),
        MeshMaterial3d(fence_mat),
        Transform::from_xyz(22.0, 0.52, PARKING_MAX.y + 0.16),
    ));

    // Blok bangunan latar belakang melingkari distrik sehingga ujung jalan & cakrawala terasa hidup!
    let blocks: &[(f32, f32, f32, f32, f32, usize)] = &[
        // Utara jauh (z = -28..-76)
        (-52.0, -34.0, 14.0, 9.0, 10.0, 0),
        (-34.0, -36.0, 16.0, 7.5, 11.0, 3),
        (-16.0, -34.0, 13.0, 8.5, 10.0, 4),
        (16.0, -34.0, 15.0, 10.0, 11.0, 1),
        (36.0, -35.0, 17.0, 8.0, 10.0, 2),
        (56.0, -33.0, 14.0, 9.5, 11.0, 0),
        (-28.0, -64.0, 18.0, 13.0, 14.0, 1),
        (24.0, -64.0, 20.0, 14.0, 14.0, 0),
        // Selatan jauh (z = 40..78)
        (-50.0, 42.0, 15.0, 8.5, 11.0, 2),
        (-28.0, 44.0, 17.0, 9.0, 12.0, 0),
        (18.0, 52.0, 16.0, 10.0, 12.0, 1),
        (40.0, 46.0, 15.0, 8.0, 11.0, 3),
        (60.0, 40.0, 14.0, 9.5, 10.0, 4),
        // Ujung Timur (x = 58..92)
        (62.0, -18.0, 14.0, 11.0, 14.0, 0),
        (64.0, 18.0, 14.0, 10.0, 14.0, 2),
        (84.0, -16.0, 16.0, 13.5, 16.0, 1),
        (84.0, 16.0, 16.0, 12.5, 16.0, 0),
        // Ujung Barat (x = -58..-92)
        (-62.0, -18.0, 14.0, 10.5, 14.0, 3),
        (-62.0, 18.0, 14.0, 9.5, 14.0, 1),
        (-84.0, -16.0, 16.0, 12.0, 16.0, 2),
        (-84.0, 16.0, 16.0, 13.0, 16.0, 4),
    ];
    for &(bx, bz, bw, bh, bd, mat_idx) in blocks {
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(bw, bh, bd, 6.0))),
            MeshMaterial3d(wall_mats[mat_idx % wall_mats.len()].clone()),
            Transform::from_xyz(bx, bh * 0.5, bz),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(bw + 0.8, 0.7, bd + 0.8))),
            MeshMaterial3d(roof_mat.clone()),
            Transform::from_xyz(bx, bh + 0.35, bz),
        ));
    }
}

fn spawn_sculta_district(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let kos = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/kos_mawar.glb"));
    let ruko = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/ruko_2lt.glb"));
    let warung =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/warung_pos.glb"));
    let board =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/papan_loker.glb"));
    let pole =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/tiang_listrik.glb"));

    // Kos Mawar (NW, menghadap Selatan +Z)
    commands.spawn((
        WorldAssetRoot(kos.clone()),
        Transform::from_xyz(KOS_POS.x, 0.0, KOS_POS.y),
    ));
    commands.spawn((WorldAssetRoot(kos), Transform::from_xyz(-41.0, 0.0, -14.0)));

    // Warung Bu Sari (tepat di sebelah Kos Putra agar terbingkai hero shot!) & Pos Parkir (SE)
    commands.spawn((
        WorldAssetRoot(warung.clone()),
        Transform::from_xyz(WARUNG_POS.x, 0.0, WARUNG_POS.y),
    ));
    commands.spawn((
        WorldAssetRoot(warung),
        Transform::from_xyz(11.6, 0.0, 29.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    ));

    // Papan Info Loker 3D (dimiringkan agar muka brosur menghadap pemain di koridor hero shot!)
    let board_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/papan_loker_face.png")),
        emissive: LinearRgba::new(0.12, 0.10, 0.06, 1.0),
        perceptual_roughness: 0.78,
        ..default()
    });
    commands
        .spawn((
            WorldAssetRoot(board),
            Transform::from_xyz(BOARD_POS.x, SIDEWALK_Y, BOARD_POS.y)
                .with_rotation(Quat::from_rotation_y(BOARD_YAW)),
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(2.38, 1.46))),
                MeshMaterial3d(board_mat),
                Transform::from_xyz(0.0, 1.80, 0.088),
            ));
        });

    // Deretan Ruko 2 lantai NE (menghadap Selatan +Z) + Klinik Harapan
    for &rx in &[14.0_f32, 21.0, 28.0, KLINIK_POS.x] {
        commands.spawn((
            WorldAssetRoot(ruko.clone()),
            Transform::from_xyz(rx, 0.0, -14.0),
        ));
    }

    // Deretan Ruko 2 lantai SW (menghadap Utara -Z) + Kantor Tambang
    for &rx in &[-15.0_f32, -22.0, -29.0, TAMBANG_POS.x] {
        commands.spawn((
            WorldAssetRoot(ruko.clone()),
            Transform::from_xyz(rx, 0.0, 14.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
    }

    // Ruko belakang Lahan Parkir Pasar (menghadap Utara -Z) & Timur
    for &rx in &[18.0_f32, 26.0, 46.0] {
        commands.spawn((
            WorldAssetRoot(ruko.clone()),
            Transform::from_xyz(rx, 0.0, if rx < 40.0 { 32.5 } else { 14.0 })
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
    }

    // Tiang listrik beton + kabel melintang khas jalanan Indonesia!
    let cable_mat = materials.add(Color::srgb(0.08, 0.08, 0.09));
    let pole_xs = [-42.0_f32, -24.0, -6.5, 11.5, 29.5, 47.5];
    for &px in &pole_xs {
        commands.spawn((
            WorldAssetRoot(pole.clone()),
            Transform::from_xyz(px, SIDEWALK_Y, -5.5),
        ));
        commands.spawn((
            NightLampLight,
            PointLight {
                color: Color::srgb(1.0, 0.88, 0.58),
                intensity: 12_000.0,
                range: 18.0,
                ..default()
            },
            Transform::from_xyz(px, 5.1, -4.5),
        ));
    }
    // Kabel listrik MELENGKUNG (catenary 8 segmen!) antar tiang listrik
    for pair in pole_xs.windows(2) {
        let x0 = pair[0];
        let x1 = pair[1];
        let segs = 8_usize;
        let sag = 0.62_f32;
        for &cz in &[-6.26_f32, -5.5, -4.74] {
            for s in 0..segs {
                let u0 = s as f32 / segs as f32;
                let u1 = (s + 1) as f32 / segs as f32;
                let p0 = Vec3::new(x0 + (x1 - x0) * u0, 7.04 - sag * 4.0 * u0 * (1.0 - u0), cz);
                let p1 = Vec3::new(x0 + (x1 - x0) * u1, 7.04 - sag * 4.0 * u1 * (1.0 - u1), cz);
                let delta = p1 - p0;
                let len = delta.length();
                let mid = (p0 + p1) * 0.5;
                let rot = Quat::from_rotation_arc(Vec3::Y, delta.normalize());
                commands.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.022, len + 0.02))),
                    MeshMaterial3d(cable_mat.clone()),
                    Transform::from_translation(mid).with_rotation(rot),
                ));
            }
        }
    }
}

fn spawn_signage_and_life_props(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    // 1. Signage "WARUNG BU SARI" + awning garis teal + etalase gorengan + meja & bangku plastik!
    let warung_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/warung_sign.png")),
        emissive: LinearRgba::new(0.08, 0.06, 0.02, 1.0),
        perceptual_roughness: 0.65,
        ..default()
    });
    let etalase_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/etalase_gorengan.png")),
        perceptual_roughness: 0.25,
        ..default()
    });
    let awning_teal = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/awning_teal.png")),
        perceptual_roughness: 0.80,
        cull_mode: None,
        ..default()
    });
    let awning_red = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/awning_red.png")),
        perceptual_roughness: 0.80,
        cull_mode: None,
        ..default()
    });
    let awning_amber = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/awning_amber.png")),
        perceptual_roughness: 0.80,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(2.85, 1.02))),
        MeshMaterial3d(warung_mat),
        Transform::from_xyz(WARUNG_POS.x, 3.05, WARUNG_POS.y + 1.65),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.85, 0.08, 1.65))),
        MeshMaterial3d(awning_teal.clone()),
        Transform::from_xyz(WARUNG_POS.x, 2.28, WARUNG_POS.y + 1.88)
            .with_rotation(Quat::from_rotation_x(0.26)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(1.12, 0.56))),
        MeshMaterial3d(etalase_mat),
        Transform::from_xyz(WARUNG_POS.x - 0.92, 1.43, WARUNG_POS.y + 1.02),
    ));
    // Meja + bangku plastik khas warung Indonesia
    let wood_mat = materials.add(Color::srgb(0.46, 0.28, 0.14));
    let stool_blue = materials.add(Color::srgb(0.16, 0.48, 0.72));
    let stool_red = materials.add(Color::srgb(0.78, 0.22, 0.20));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.30, 0.07, 0.76))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_xyz(WARUNG_POS.x + 1.45, 0.76, WARUNG_POS.y + 2.15),
    ));
    for &(sx, sz) in &[(0.95, 1.90), (1.95, 1.90), (0.95, 2.40), (1.95, 2.40)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.06, 0.74, 0.06))),
            MeshMaterial3d(wood_mat.clone()),
            Transform::from_xyz(WARUNG_POS.x + sx, 0.37, WARUNG_POS.y + sz),
        ));
    }
    for (i, &(sx, sz)) in [(0.55_f32, 2.15_f32), (2.35, 2.15)].iter().enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.36, 0.44, 0.36))),
            MeshMaterial3d(if i == 0 {
                stool_blue.clone()
            } else {
                stool_red.clone()
            }),
            Transform::from_xyz(WARUNG_POS.x + sx, 0.22, WARUNG_POS.y + sz),
        ));
    }

    // 2. Signage "KLINIK HARAPAN", "KANTOR TAMBANG", dan poster tiang listrik!
    let klinik_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/klinik_sign.png")),
        emissive: LinearRgba::new(0.08, 0.06, 0.06, 1.0),
        perceptual_roughness: 0.68,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(3.10, 0.96))),
        MeshMaterial3d(klinik_mat),
        Transform::from_xyz(KLINIK_POS.x, 3.65, -9.90),
    ));
    let tambang_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/tambang_sign.png")),
        emissive: LinearRgba::new(0.08, 0.06, 0.02, 1.0),
        perceptual_roughness: 0.68,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(3.10, 0.96))),
        MeshMaterial3d(tambang_mat),
        Transform::from_xyz(TAMBANG_POS.x, 3.65, 9.90)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    ));
    let poster_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/poster_tiang.png")),
        perceptual_roughness: 0.85,
        ..default()
    });
    for &px in &[-6.5_f32, 11.5, 29.5] {
        commands.spawn((
            Mesh3d(meshes.add(Rectangle::new(0.32, 0.44))),
            MeshMaterial3d(poster_mat.clone()),
            Transform::from_xyz(px, 2.05, -5.32),
        ));
    }

    // 3. Signage "KOS PUTRA ->" + tali jemuran baju warna-warni di teras Kos!
    let kos_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/kos_sign.png")),
        perceptual_roughness: 0.78,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(2.08, 0.84))),
        MeshMaterial3d(kos_mat),
        Transform::from_xyz(KOS_POS.x - 1.35, 2.74, KOS_POS.y + 1.86),
    ));
    // Tali jemuran + 3 baju digantung di depan teras Kos
    let rope_mat = materials.add(Color::srgb(0.22, 0.20, 0.18));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.015, 2.5))),
        MeshMaterial3d(rope_mat),
        Transform::from_xyz(KOS_POS.x + 1.4, 2.38, KOS_POS.y + 3.28)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    ));
    for (i, col) in [
        Color::srgb(0.92, 0.88, 0.80),
        Color::srgb(0.84, 0.34, 0.28),
        Color::srgb(0.24, 0.56, 0.76),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.46, 0.62, 0.05))),
            MeshMaterial3d(materials.add(*col)),
            Transform::from_xyz(KOS_POS.x + 0.72 + i as f32 * 0.68, 2.05, KOS_POS.y + 3.28),
        ));
    }

    // 4. Signage "PASAR" + awning garis warna di deretan ruko NE & SW!
    let pasar_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/pasar_sign.png")),
        emissive: LinearRgba::new(0.08, 0.06, 0.04, 1.0),
        perceptual_roughness: 0.72,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(3.20, 1.02))),
        MeshMaterial3d(pasar_mat),
        Transform::from_xyz(14.0, 3.65, -9.92),
    ));
    let awnings = [awning_teal, awning_red, awning_amber];
    for (i, &rx) in [14.0_f32, 21.0, 28.0, KLINIK_POS.x].iter().enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(5.2, 0.09, 1.45))),
            MeshMaterial3d(awnings[i % awnings.len()].clone()),
            Transform::from_xyz(rx, 2.75, -9.65).with_rotation(Quat::from_rotation_x(0.24)),
        ));
    }
    for (i, &rx) in [-15.0_f32, -22.0, -29.0, TAMBANG_POS.x].iter().enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(5.2, 0.09, 1.45))),
            MeshMaterial3d(awnings[(i + 1) % awnings.len()].clone()),
            Transform::from_xyz(rx, 2.75, 9.65).with_rotation(Quat::from_rotation_x(-0.24)),
        ));
    }

    // 5. Pot tanaman terakota + daun hijau segar di depan Kos & Warung + bangku kayu trotoar!
    let pot_mat = materials.add(Color::srgb(0.72, 0.34, 0.20));
    let leaf_mat = materials.add(Color::srgb(0.32, 0.56, 0.24));
    for &(px, pz) in &[
        (-16.2_f32, -10.4_f32),
        (-19.8, -10.4),
        (-26.5, -10.2),
        (-31.4, -10.2),
        (11.4, -9.4),
        (16.6, -9.4),
    ] {
        let py = ground_height(px, pz);
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.22, 0.38))),
            MeshMaterial3d(pot_mat.clone()),
            Transform::from_xyz(px, py + 0.19, pz),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.30).mesh().ico(1).unwrap())),
            MeshMaterial3d(leaf_mat.clone()),
            Transform::from_xyz(px, py + 0.52, pz),
        ));
    }
    // Bangku kayu trotoar dekat ruko NE
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.85, 0.08, 0.50))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_xyz(9.8, SIDEWALK_Y + 0.44, -6.9),
    ));
    for &lx in &[9.1_f32, 10.5_f32] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.10, 0.44, 0.42))),
            MeshMaterial3d(wood_mat.clone()),
            Transform::from_xyz(lx, SIDEWALK_Y + 0.22, -6.9),
        ));
    }
}

fn spawn_lowpoly_clouds(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.98, 0.99),
        emissive: LinearRgba::new(0.28, 0.30, 0.34, 1.0),
        perceptual_roughness: 0.95,
        ..default()
    });
    for &(cx, cy, cz, sc) in &[
        (38.0_f32, 34.0_f32, -26.0_f32, 1.2_f32),
        (68.0, 40.0, 12.0, 1.5),
        (-28.0, 38.0, -48.0, 1.3),
        (12.0, 42.0, -72.0, 1.4),
        (-62.0, 36.0, 18.0, 1.2),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(12.0 * sc, 2.2 * sc, 5.2 * sc))),
            MeshMaterial3d(cloud_mat.clone()),
            Transform::from_xyz(cx, cy, cz),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(7.2 * sc, 2.8 * sc, 4.4 * sc))),
            MeshMaterial3d(cloud_mat.clone()),
            Transform::from_xyz(cx + 0.8 * sc, cy + 1.6 * sc, cz),
        ));
    }
}

fn spawn_tropical_foliage(commands: &mut Commands, asset_server: &AssetServer) {
    let palm1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/palm_1.glb"));
    let palm2 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/palm_2.glb"));
    let tree1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/tree_1.glb"));
    let bush1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/bush_1.glb"));
    let sign_np =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/props/sign_noparking.glb"));

    for (i, &(x, z, kind, scale)) in [
        (-22.8_f32, -9.8_f32, 0_u8, 1.35_f32),
        (-35.5, -9.8, 1, 1.45),
        (-8.8, 9.2, 2, 1.15),
        (9.2, -9.0, 0, 1.35),
        (33.5, -9.6, 1, 1.40),
        (36.5, 11.2, 2, 1.20),
        (36.5, 24.0, 0, 1.40),
        (-34.5, 9.2, 1, 1.35),
        (-47.0, 9.5, 0, 1.45),
        (48.0, -9.5, 2, 1.20),
    ]
    .iter()
    .enumerate()
    {
        let sc = match kind {
            0 => palm1.clone(),
            1 => palm2.clone(),
            _ => tree1.clone(),
        };
        commands.spawn((
            WorldAssetRoot(sc),
            Transform::from_xyz(x, ground_height(x, z), z)
                .with_rotation(Quat::from_rotation_y(i as f32 * 0.9))
                .with_scale(Vec3::splat(scale)),
        ));
        commands.spawn((
            WorldAssetRoot(bush1.clone()),
            Transform::from_xyz(x + 1.1, ground_height(x + 1.1, z + 0.6), z + 0.6)
                .with_scale(Vec3::splat(0.85)),
        ));
    }

    commands.spawn((
        WorldAssetRoot(sign_np),
        Transform::from_xyz(9.2, SIDEWALK_Y, 6.2).with_scale(Vec3::splat(1.2)),
    ));
}

fn spawn_animated_npcs(commands: &mut Commands, asset_server: &AssetServer) {
    // 8 NPC berjalan di trotoar Utara & Selatan dengan klip Walk asli!
    let walk_defs: &[(&str, &str, f32, f32, f32)] = &[
        (
            "man_casual2",
            "models/chars/man_casual2_anim.glb",
            -6.3,
            1.45,
            1.0,
        ),
        (
            "woman_casual",
            "models/chars/woman_casual_anim.glb",
            -6.9,
            1.30,
            -1.0,
        ),
        (
            "man_worker",
            "models/chars/man_worker_anim.glb",
            6.3,
            1.55,
            1.0,
        ),
        (
            "woman_worker",
            "models/chars/woman_worker_anim.glb",
            6.8,
            1.35,
            -1.0,
        ),
        (
            "man_suit",
            "models/chars/man_suit_anim.glb",
            -6.1,
            1.50,
            -1.0,
        ),
        (
            "man_casual2",
            "models/chars/man_casual2_anim.glb",
            6.1,
            1.40,
            1.0,
        ),
        (
            "woman_casual",
            "models/chars/woman_casual_anim.glb",
            -6.5,
            1.25,
            1.0,
        ),
        (
            "man_worker",
            "models/chars/man_worker_anim.glb",
            6.6,
            1.60,
            -1.0,
        ),
    ];
    for (i, &(key, path, z, spd, dir)) in walk_defs.iter().enumerate() {
        let start_x = -38.0 + i as f32 * 10.5;
        commands
            .spawn((
                CharAnimState::new(key, AnimClip::Walk),
                SidewalkNpc {
                    z_walk: z,
                    speed: spd,
                    dir,
                    min_x: -48.0,
                    max_x: 48.0,
                },
                Transform::from_xyz(start_x, ground_height(start_x, z), z).with_rotation(
                    Quat::from_rotation_y(if dir > 0.0 {
                        -std::f32::consts::FRAC_PI_2
                    } else {
                        std::f32::consts::FRAC_PI_2
                    }),
                ),
                Visibility::Visible,
            ))
            .with_children(|r| {
                r.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
    }

    // 6 warga mengobrol/menunggu di dekat Warung, Halte Angkot, & Kos Mawar (tidak menghalangi belakang Papan Info Loker!)
    let idle_defs: &[(&str, &str, f32, f32, f32, AnimClip)] = &[
        (
            "woman_casual",
            "models/chars/woman_casual_anim.glb",
            -14.2,
            -9.4,
            2.1,
            AnimClip::IdleTalk,
        ),
        (
            "man_worker",
            "models/chars/man_worker_anim.glb",
            -12.9,
            -9.6,
            -1.4,
            AnimClip::Idle,
        ),
        (
            "man_suit",
            "models/chars/man_suit_anim.glb",
            16.0,
            -6.9,
            0.0,
            AnimClip::Wave,
        ),
        (
            "woman_worker",
            "models/chars/woman_worker_anim.glb",
            -36.0,
            -6.9,
            0.0,
            AnimClip::Wave,
        ),
        (
            "man_casual2",
            "models/chars/man_casual2_anim.glb",
            WARUNG_POS.x + 0.55,
            WARUNG_POS.y + 2.15,
            -1.57,
            AnimClip::Sit,
        ),
        (
            "man_worker",
            "models/chars/man_worker_anim.glb",
            WARUNG_POS.x + 2.35,
            WARUNG_POS.y + 2.15,
            1.57,
            AnimClip::Sit,
        ),
        (
            "woman_casual",
            "models/chars/woman_casual_anim.glb",
            11.6,
            27.6,
            3.1,
            AnimClip::IdleTalk,
        ),
    ];
    for &(key, path, x, z, yaw, clip) in idle_defs {
        commands
            .spawn((
                CharAnimState::new(key, clip),
                Transform::from_xyz(x, ground_height(x, z), z)
                    .with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|r| {
                r.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
    }
}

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

type AngkotFilter = (
    With<PlayerAngkot>,
    Without<Player>,
    Without<Camera3d>,
    Without<PlayerAmbulans>,
);
type AmbFilter = (
    With<PlayerAmbulans>,
    Without<Player>,
    Without<Camera3d>,
    Without<PlayerAngkot>,
);
type CamFilter = (
    With<Camera3d>,
    Without<Player>,
    Without<PlayerAngkot>,
    Without<PlayerAmbulans>,
);
type MotorReadFilter = (
    Without<Player>,
    Without<Camera3d>,
    Without<PlayerAngkot>,
    Without<PlayerAmbulans>,
);
type MotorLifeFilter = (Without<AmbientTraffic>, Without<SidewalkNpc>);
type BeaconLifeFilter = (
    With<ObjectiveBeacon>,
    Without<AmbientTraffic>,
    Without<SidewalkNpc>,
    Without<ParkableMotor>,
);

#[allow(clippy::too_many_arguments)]
pub fn move_player_angkot_and_camera(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    colliders: Res<WorldColliders>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut sfx: ResMut<SfxQueue>,
    mut player_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut CharAnimState,
            &mut NearbyInteract,
        ),
        With<Player>,
    >,
    mut angkot_q: Query<&mut Transform, AngkotFilter>,
    mut amb_q: Query<&mut Transform, AmbFilter>,
    mut cam_q: Query<(&mut Transform, &mut FollowCamera), CamFilter>,
    motors_q: Query<(Entity, &Transform, &ParkableMotor), MotorReadFilter>,
) {
    let dt = time.delta_secs();
    session.tick_clock(dt);

    let Ok((mut player_tf, mut player_vis, mut anim, mut nearby)) = player_q.single_mut() else {
        return;
    };
    let Ok(mut angkot_tf) = angkot_q.single_mut() else {
        return;
    };
    let Ok(mut amb_tf) = amb_q.single_mut() else {
        return;
    };
    let Ok((mut cam_tf, mut cam)) = cam_q.single_mut() else {
        return;
    };

    // Sinkronkan posisi pemain/kendaraan jika baru tidur / debug mode
    if !session.driving_angkot
        && !session.driving_ambulans
        && player_tf.translation.xz().distance(session.player_pos) > 3.5
    {
        let p = session.player_pos;
        player_tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
    }
    if session.driving_ambulans {
        *player_vis = Visibility::Hidden;
        amb_tf.translation = Vec3::new(
            session.amb_pos.x,
            ground_height(session.amb_pos.x, session.amb_pos.y),
            session.amb_pos.y,
        );
        amb_tf.rotation = Quat::from_rotation_y(session.amb_yaw);
    }
    if session.driving_angkot {
        *player_vis = Visibility::Hidden;
        angkot_tf.translation = Vec3::new(
            session.angkot_pos.x,
            ground_height(session.angkot_pos.x, session.angkot_pos.y),
            session.angkot_pos.y,
        );
        angkot_tf.rotation = Quat::from_rotation_y(session.angkot_yaw);
    }

    if session.phase == GamePhase::Menu {
        cam.yaw += 0.14 * dt;
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    } else if session.phase == GamePhase::Playing {
        let mut delta = Vec2::ZERO;
        for ev in mouse_motion.read() {
            delta += ev.delta;
        }
        cam.yaw -= delta.x * 0.0032;
        cam.pitch = (cam.pitch + delta.y * 0.0028).clamp(-0.04, 1.05);
        for ev in mouse_wheel.read() {
            let step = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.85,
                MouseScrollUnit::Pixel => ev.y * 0.02,
            };
            cam.distance = (cam.distance - step).clamp(3.6, 20.0);
        }

        // Masuk / turun angkot atau ambulans dengan [F]
        if keys.just_pressed(KeyCode::KeyF) {
            if session.driving_ambulans {
                session.driving_ambulans = false;
                session.amb_speed = 0.0;
                session.amb_siren = false;
                let ex = (session.amb_pos.x + 2.2).clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
                let ez = (session.amb_pos.y + 1.5).clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
                player_tf.translation = Vec3::new(ex, ground_height(ex, ez), ez);
                session.player_pos = Vec2::new(ex, ez);
                *player_vis = Visibility::Visible;
                session.toast = "Turun dari ambulans.".into();
                sfx.0.push(SfxKind::Click);
            } else if session.driving_angkot {
                session.driving_angkot = false;
                session.angkot_speed = 0.0;
                let exit_off = Vec2::new(session.angkot_yaw.cos(), -session.angkot_yaw.sin()) * 2.2;
                let ex =
                    (session.angkot_pos.x + exit_off.x).clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
                let ez =
                    (session.angkot_pos.y + exit_off.y).clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
                player_tf.translation = Vec3::new(ex, ground_height(ex, ez), ez);
                session.player_pos = Vec2::new(ex, ez);
                *player_vis = Visibility::Visible;
                session.toast = "Turun dari angkot.".into();
                sfx.0.push(SfxKind::Click);
            } else if session.player_pos.distance(session.amb_pos) <= 5.0 {
                session.driving_ambulans = true;
                *player_vis = Visibility::Hidden;
                session.toast =
                    "Mengemudi Ambulans! [G] Sirene, jemput pasien lalu antar ke Klinik Harapan!"
                        .into();
                sfx.0.push(SfxKind::Siren);
            } else if session.player_pos.distance(session.angkot_pos) <= 4.8 {
                session.driving_angkot = true;
                *player_vis = Visibility::Hidden;
                session.toast = "Mengemudi Angkot! WASD gas/belok, berhenti di halte hijau!".into();
                sfx.0.push(SfxKind::Whistle);
            }
        }

        if session.driving_ambulans {
            if keys.just_pressed(KeyCode::KeyG) {
                session.amb_siren = !session.amb_siren;
                if session.amb_siren {
                    sfx.0.push(SfxKind::Siren);
                    session.toast = "Sirene ambulans AKTIF!".into();
                } else {
                    session.toast = "Sirene ambulans dimatikan.".into();
                }
            }
            let accel = if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
                16.0
            } else if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
                -12.0
            } else {
                0.0
            };
            if accel != 0.0 {
                session.amb_speed = (session.amb_speed + accel * dt).clamp(-7.0, 19.0);
            } else {
                session.amb_speed *= (1.0 - dt * 3.5).max(0.0);
            }
            let steer = if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
                1.0
            } else if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
                -1.0
            } else {
                0.0
            };
            if session.amb_speed.abs() > 0.4 {
                session.amb_yaw += steer * 2.0 * session.amb_speed.signum() * dt;
            }
            let fwd = Vec2::new(-session.amb_yaw.sin(), -session.amb_yaw.cos());
            let mut next = session.amb_pos + fwd * session.amb_speed * dt;
            for b in &colliders.boxes {
                b.push_circle_out(&mut next.x, &mut next.y, 1.6);
            }
            next.x = next.x.clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
            next.y = next.y.clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
            session.amb_pos = next;
            session.player_pos = next;
            amb_tf.translation = Vec3::new(next.x, ground_height(next.x, next.y), next.y);
            amb_tf.rotation = Quat::from_rotation_y(session.amb_yaw);
            cam.yaw += (session.amb_yaw - cam.yaw) * (dt * 3.5).min(1.0);

            if !session.amb_has_patient && next.distance(session.amb_call_pos) <= 6.5 {
                session.amb_has_patient = true;
                session.toast = "Pasien naik! Segera bawa ke Klinik Harapan!".into();
                sfx.0.push(SfxKind::Siren);
            } else if session.amb_has_patient
                && next.distance(KLINIK_POS + Vec2::new(0.0, 6.0)) <= 7.0
            {
                session.complete_ambulans_delivery();
                sfx.0.push(SfxKind::Cash);
            }
        } else if session.driving_angkot {
            // Fisika mengemudi angkot + konsumsi BBM nyata!
            let accel = if session.angkot_fuel <= 0.1 {
                0.0
            } else if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
                12.0
            } else if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
                -10.0
            } else {
                0.0
            };
            if accel != 0.0 {
                session.angkot_speed = (session.angkot_speed + accel * dt).clamp(-6.0, 14.5);
                session.angkot_fuel = (session.angkot_fuel - dt * 0.65).max(0.0);
            } else {
                session.angkot_speed *= (1.0 - dt * 3.5).max(0.0);
                if session.angkot_speed.abs() < 0.1 {
                    session.angkot_speed = 0.0;
                }
            }
            let steer = if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
                1.0
            } else if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
                -1.0
            } else {
                0.0
            };
            if session.angkot_speed.abs() > 0.4 {
                let sign = session.angkot_speed.signum();
                session.angkot_yaw += steer * 1.9 * sign * dt;
            }
            let fwd = Vec2::new(-session.angkot_yaw.sin(), -session.angkot_yaw.cos());
            let mut next = session.angkot_pos + fwd * session.angkot_speed * dt;
            for b in &colliders.boxes {
                b.push_circle_out(&mut next.x, &mut next.y, 1.45);
            }
            next.x = next.x.clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
            next.y = next.y.clamp(WORLD_MIN + 4.0, WORLD_MAX - 4.0);
            session.angkot_pos = next;
            session.player_pos = next;
            angkot_tf.translation = Vec3::new(next.x, ground_height(next.x, next.y), next.y);
            angkot_tf.rotation = Quat::from_rotation_y(session.angkot_yaw);
            cam.yaw += (session.angkot_yaw - cam.yaw) * (dt * 3.5).min(1.0);

            // Cek berhenti di halte tujuan!
            let (stop_pos, stop_name) = ANGKOT_STOPS[session.angkot_target_stop];
            if next.distance(stop_pos) <= 5.5 && session.angkot_speed.abs() < 3.5 {
                let next_stop = (session.angkot_target_stop + 1) % ANGKOT_STOPS.len();
                session.angkot_target_stop = next_stop;
                let fare = 5_000_i64 + (session.angkot_passengers.min(4) as i64 * 1_500);
                session.angkot_passengers = (session.angkot_passengers + 1).min(10);
                session.angkot_quote = match session.angkot_passengers % 3 {
                    0 => "\"Kiri di depan, Bang!\"".into(),
                    1 => "\"Bang, kembaliannya tadi belum!\"".into(),
                    _ => "\"Udah penuh, Bang, gas terus!\"".into(),
                };
                let quote = session.angkot_quote.clone();
                session.record_angkot_fare(
                    fare,
                    format!(
                        "{stop_name}: +Rp {}! {quote} -> {}",
                        crate::state::fmt_rp(fare),
                        ANGKOT_STOPS[next_stop].1
                    ),
                );
                sfx.0.push(SfxKind::Cash);
            }
        } else {
            // Jalan kaki normal dengan bonus sepatu kerja!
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
                let sprinting =
                    keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
                let shoe_mul = if session.has_shoes { 1.15 } else { 1.0 };
                let spd = (if sprinting { 7.6 } else { 3.8 }) * shoe_mul;
                anim.set_locomotion(if sprinting {
                    AnimClip::Sprint
                } else {
                    AnimClip::Walk
                });
                let n = dir.normalize();
                let mut nx = player_tf.translation.x + n.x * spd * dt;
                let mut nz = player_tf.translation.z + n.z * spd * dt;
                for _ in 0..2 {
                    for b in &colliders.boxes {
                        b.push_circle_out(&mut nx, &mut nz, PLAYER_RADIUS);
                    }
                }
                nx = nx.clamp(WORLD_MIN + 3.0, WORLD_MAX - 3.0);
                nz = nz.clamp(WORLD_MIN + 3.0, WORLD_MAX - 3.0);
                player_tf.translation = Vec3::new(nx, ground_height(nx, nz), nz);
                let target_yaw = (-n.x).atan2(-n.z);
                player_tf.rotation = player_tf
                    .rotation
                    .slerp(Quat::from_rotation_y(target_yaw), (dt * 12.0).min(1.0));
                session.player_yaw = target_yaw;
            } else {
                anim.set_locomotion(AnimClip::Idle);
                let px = player_tf.translation.x;
                let pz = player_tf.translation.z;
                player_tf.translation.y = ground_height(px, pz);
            }
            session.player_pos = Vec2::new(player_tf.translation.x, player_tf.translation.z);
        }
    } else {
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
        anim.set_locomotion(AnimClip::Idle);
    }

    // Deteksi interaksi terdekat (motor parkir, angkot, papan loker, kos!)
    nearby.0 = find_nearest_interact(&session, &motors_q);

    // Kamera: dolly/zoom halus langsung ke depan muka Papan Info Loker yang miring!
    if session.phase == GamePhase::Board {
        let board_normal = Vec3::new(BOARD_YAW.sin(), 0.0, BOARD_YAW.cos());
        let board_center = Vec3::new(BOARD_POS.x, SIDEWALK_Y + 1.80, BOARD_POS.y);
        let board_cam = board_center + board_normal * 4.2 + Vec3::new(0.0, 0.1, 0.0);
        cam_tf.translation = cam_tf.translation.lerp(board_cam, (dt * 6.0).min(1.0));
        cam_tf.look_at(board_center, Vec3::Y);
    } else if session.phase == GamePhase::Menu {
        // Sudut sinematik menu utama: menampilkan Kos Putra, Warung Bu Sari, Papan Info Loker, dan Angkot!
        let sway = (time.elapsed_secs() * 0.18).sin() * 1.1;
        cam_tf.translation = Vec3::new(-19.5 + sway, 3.0, -2.5);
        cam_tf.look_at(Vec3::new(-9.6, 2.0, -9.2), Vec3::Y);
    } else {
        let focus_pos = if session.driving_ambulans {
            amb_tf.translation + Vec3::new(0.0, 1.9, 0.0)
        } else if session.driving_angkot {
            angkot_tf.translation + Vec3::new(0.0, 1.8, 0.0)
        } else {
            player_tf.translation + Vec3::new(0.0, 1.38, 0.0)
        };
        let dist = if session.driving_angkot || session.driving_ambulans {
            cam.distance.max(9.2)
        } else {
            cam.distance
        };
        let offset = Vec3::new(
            cam.yaw.sin() * cam.pitch.cos() * dist,
            cam.pitch.sin() * dist + 0.45,
            cam.yaw.cos() * cam.pitch.cos() * dist,
        );
        let mut frac = 1.0_f32;
        for step in 1..=20 {
            let f = step as f32 / 20.0;
            let sample = focus_pos + offset * f;
            let hit = colliders.boxes.iter().any(|b| {
                sample.y < b.max_y + 0.3 && b.contains_point_xz(sample.x, sample.z, CAM_RADIUS)
            });
            if hit {
                frac = ((step - 1) as f32 / 20.0).max(0.32);
                break;
            }
        }
        let target_cam = focus_pos + offset * frac;
        cam_tf.translation = Vec3::new(target_cam.x, target_cam.y.max(0.75), target_cam.z);
        cam_tf.look_at(focus_pos, Vec3::Y);
    }
}

fn find_nearest_interact(
    session: &GameSession,
    motors: &Query<(Entity, &Transform, &ParkableMotor), MotorReadFilter>,
) -> Option<(Interact, String, Option<Entity>)> {
    if session.driving_angkot || session.driving_ambulans {
        return None;
    }
    let p = session.player_pos;
    let mut best: Option<(Interact, String, Option<Entity>, f32)> = None;
    let mut consider =
        |kind: Interact, label: String, ent: Option<Entity>, pos: Vec2, radius: f32| {
            let d = pos.distance(p);
            if d <= radius && best.as_ref().is_none_or(|(_, _, _, bd)| d < *bd) {
                best = Some((kind, label, ent, d));
            }
        };

    for (ent, tf, m) in motors {
        match m.state {
            ParkState::WaitingToPark => {
                consider(
                    Interact::ParkVehicle,
                    "Aba-aba Parkir (+Rp 2.000)".into(),
                    Some(ent),
                    tf.translation.xz(),
                    4.5,
                );
            }
            ParkState::WaitingToExit => {
                consider(
                    Interact::HelpExitVehicle,
                    "Bantu Keluar Motor (Tip +Rp 1.000)".into(),
                    Some(ent),
                    tf.translation.xz(),
                    4.5,
                );
            }
            _ => {}
        }
    }
    consider(
        Interact::Board,
        "Papan Info Loker".into(),
        None,
        BOARD_POS,
        4.5,
    );
    consider(
        Interact::Home,
        "Kos Putra (Tidur & Gajian)".into(),
        None,
        HOME_INTERACT_POS,
        3.2,
    );
    consider(
        Interact::WarungMeal,
        "Makan Warung Bu Sari (Rp 10rb)".into(),
        None,
        WARUNG_POS + Vec2::new(0.0, 2.2),
        3.6,
    );
    consider(
        Interact::RefuelStation,
        "Isi BBM Angkot (Rp 15rb)".into(),
        None,
        ANGKOT_BAY_POS + Vec2::new(-3.0, -3.2),
        3.6,
    );
    consider(
        Interact::KlinikCheckIn,
        "Absen Shift Klinik".into(),
        None,
        KLINIK_POS + Vec2::new(0.0, 5.2),
        3.5,
    );
    consider(
        Interact::TambangShift,
        "Inspeksi Kantor Tambang".into(),
        None,
        TAMBANG_POS + Vec2::new(0.0, -5.2),
        4.2,
    );
    consider(
        Interact::EnterAmbulans,
        "Naik Ambulans [F]".into(),
        None,
        session.amb_pos,
        4.8,
    );
    consider(
        Interact::EnterAngkot,
        "Naik Angkot Biru [F]".into(),
        None,
        session.angkot_pos,
        4.8,
    );
    drop(consider);
    if best.is_none() && p.distance(PARKING_DUTY_POS) < 5.0 {
        best = Some((
            Interact::StartParkingDuty,
            "Lahan Parkir Pasar".into(),
            None,
            p.distance(PARKING_DUTY_POS),
        ));
    }

    best.map(|(k, l, e, _)| (k, l, e))
}

/// Sistem gameplay nyata Tukang Parkir + lalu lintas jalan + NPC trotoar + beacon misi!
#[allow(clippy::too_many_arguments)]
pub fn update_world_life(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut traffic_q: Query<(&mut Transform, &AmbientTraffic), Without<SidewalkNpc>>,
    mut npcs_q: Query<(&mut Transform, &mut SidewalkNpc), Without<AmbientTraffic>>,
    mut motors_q: Query<(&mut Transform, &mut ParkableMotor), MotorLifeFilter>,
    mut beacon_q: Query<&mut Transform, BeaconLifeFilter>,
    mut siren_q: Query<(&mut PointLight, &SirenLight)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    // Lampu sirene ambulans merah/biru berkedip!
    let flash = (t * 8.0).sin() > 0.0;
    for (mut pl, sl) in &mut siren_q {
        pl.intensity = if session.amb_siren && (flash == sl.is_red) {
            85_000.0
        } else {
            0.0
        };
    }

    for (mut tf, tr) in &mut traffic_q {
        tf.translation.x += tr.speed * dt;
        if tf.translation.x > tr.max_x {
            tf.translation.x = tr.min_x;
        }
        tf.translation.y = ROAD_Y;
        tf.translation.z = tr.z_lane;
    }

    for (mut tf, mut n) in &mut npcs_q {
        tf.translation.x += n.speed * n.dir * dt;
        if tf.translation.x > n.max_x {
            n.dir = -1.0;
        } else if tf.translation.x < n.min_x {
            n.dir = 1.0;
        }
        let target_yaw = if n.dir > 0.0 {
            -std::f32::consts::FRAC_PI_2
        } else {
            std::f32::consts::FRAC_PI_2
        };
        tf.rotation = tf
            .rotation
            .slerp(Quat::from_rotation_y(target_yaw), (dt * 8.0).min(1.0));
        tf.translation.y = ground_height(tf.translation.x, n.z_walk);
        tf.translation.z = n.z_walk;
    }

    // Update motor yang datang/parkir/keluar di Lahan Parkir Pasar!
    for (mut tf, mut m) in &mut motors_q {
        match m.state {
            ParkState::Arriving => {
                let wait_pos = Vec2::new(m.target_pos.x, 11.4);
                let cur = tf.translation.xz();
                let diff = wait_pos - cur;
                if diff.length() < 0.25 {
                    m.state = ParkState::WaitingToPark;
                } else {
                    let step = diff.normalize() * (2.6 * dt);
                    let np = cur + step;
                    tf.translation = Vec3::new(np.x, ground_height(np.x, np.y), np.y);
                }
            }
            ParkState::WaitingToPark => {}
            ParkState::WaitingToExit => {
                m.timer += dt;
                if m.timer > 42.0 {
                    m.timer = 0.0;
                    m.state = ParkState::Leaving;
                    if session.is_parking_job() {
                        session.record_parking_complaint();
                    }
                }
            }
            ParkState::MovingIn => {
                let cur = tf.translation.xz();
                let diff = m.target_pos - cur;
                if diff.length() < 0.2 {
                    m.state = ParkState::Parked;
                    m.timer = 9.0 + m.bay_idx as f32 * 3.0;
                } else {
                    let np = cur + diff.normalize() * (2.8 * dt);
                    tf.translation = Vec3::new(np.x, ground_height(np.x, np.y), np.y);
                    tf.rotation = tf
                        .rotation
                        .slerp(Quat::from_rotation_y(m.target_yaw), (dt * 6.0).min(1.0));
                }
            }
            ParkState::Parked => {
                m.timer -= dt;
                if m.timer <= 0.0 {
                    m.state = ParkState::WaitingToExit;
                }
            }
            ParkState::Leaving => {
                let exit_pos = Vec2::new(m.target_pos.x, 6.2);
                let cur = tf.translation.xz();
                let diff = exit_pos - cur;
                if diff.length() < 0.35 {
                    m.state = ParkState::Arriving;
                } else {
                    let np = cur + diff.normalize() * (3.0 * dt);
                    tf.translation = Vec3::new(np.x, ground_height(np.x, np.y), np.y);
                    tf.rotation = tf
                        .rotation
                        .slerp(Quat::from_rotation_y(0.0), (dt * 6.0).min(1.0));
                }
            }
        }
    }

    if let Ok(mut btf) = beacon_q.single_mut() {
        if let Some(pos) = session.current_objective().target_pos {
            btf.translation = Vec3::new(pos.x, 4.3 + (t * 2.8).sin() * 0.32, pos.y);
            btf.rotation =
                Quat::from_rotation_x(std::f32::consts::PI) * Quat::from_rotation_y(t * 2.0);
        } else {
            btf.translation = Vec3::new(0.0, -50.0, 0.0);
        }
    }
}

fn lerp_color(a: [f32; 3], b: [f32; 3], t: f32) -> Color {
    let f = t.clamp(0.0, 1.0);
    Color::srgb(
        a[0] + (b[0] - a[0]) * f,
        a[1] + (b[1] - a[1]) * f,
        a[2] + (b[2] - a[2]) * f,
    )
}

pub fn update_daylight(
    session: Res<GameSession>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut fog_q: Query<&mut DistanceFog, With<Camera3d>>,
    mut lamps_q: Query<&mut PointLight, With<NightLampLight>>,
) {
    let h = session.clock_h.rem_euclid(24.0);
    // Interpolasi halus antar waktu (pagi keemasan -> siang cerah -> sore hangat -> malam biru).
    let (sky, sun_col, sun_lux, amb_lux, lamp_mult) = if h < 12.0 {
        let t = ((h - 6.0) / 6.0).clamp(0.0, 1.0);
        (
            lerp_color([0.66, 0.80, 0.94], [0.46, 0.72, 0.95], t),
            lerp_color([1.0, 0.90, 0.74], [1.0, 0.97, 0.88], t),
            19_500.0 + 3_500.0 * t,
            660.0 + 120.0 * t,
            0.05 * (1.0 - t),
        )
    } else if h < 17.5 {
        let t = ((h - 12.0) / 5.5).clamp(0.0, 1.0);
        (
            lerp_color([0.46, 0.72, 0.95], [0.84, 0.62, 0.44], t),
            lerp_color([1.0, 0.97, 0.88], [1.0, 0.72, 0.42], t),
            23_000.0 - 9_000.0 * t,
            780.0 - 260.0 * t,
            0.9 * t * t,
        )
    } else if h < 20.0 {
        let t = ((h - 17.5) / 2.5).clamp(0.0, 1.0);
        (
            lerp_color([0.84, 0.62, 0.44], [0.14, 0.19, 0.32], t),
            lerp_color([1.0, 0.72, 0.42], [0.58, 0.68, 0.90], t),
            14_000.0 - 9_500.0 * t,
            520.0 - 200.0 * t,
            0.9 + 1.1 * t,
        )
    } else {
        (
            Color::srgb(0.14, 0.19, 0.32),
            Color::srgb(0.58, 0.68, 0.90),
            4_500.0,
            320.0,
            2.0,
        )
    };
    clear.0 = sky;
    ambient.brightness = amb_lux;
    if let Ok((mut sun, mut tf)) = sun_q.single_mut() {
        sun.illuminance = sun_lux;
        sun.color = sun_col;
        let angle = ((h - 4.0) / 16.0).clamp(0.22, 0.80) * std::f32::consts::PI;
        tf.translation = Vec3::new(angle.cos() * 44.0, (angle.sin() * 58.0).max(28.0), 38.0);
        tf.look_at(Vec3::ZERO, Vec3::Y);
    }
    if let Ok(mut fog) = fog_q.single_mut() {
        fog.color = sky;
    }
    for mut light in &mut lamps_q {
        light.intensity = 14_000.0 * lamp_mult;
    }
}
