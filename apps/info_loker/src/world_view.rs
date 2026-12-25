//! Dunia 3D Kota Gemah Ripah (peta OSM nyata, karakter 3D beranimasi `CesiumMan.glb`):
//! - Karakter pemain menggunakan model glTF beranimasi (`WorldAssetRoot` + `AnimationGraph`)
//!   yang diputar saat berjalan & berhenti saat diam, dilengkapi penanda warna seragam profesi.
//! - Kos Mawar (rumah/tempat tidur pemain), Papan Info Loker fisik, penanda Tempat Kerja aktif.
//! - Lalu lintas kendaraan mengikuti polyline jalan asli `session.world.road_paths` hasil `osm-baker`.
//! - Siklus pencahayaan siang-sore-malam dinamis mengikuti jam kota (`session.clock_h`).
//! - Free mouse look aman (`window.focused`), scroll zoom, dan anti-nembus pemain & kamera.

use crate::mesh_gen::to_bevy_textured_mesh;
use crate::state::{GamePhase, GameSession, Interact};
use crate::textures::build_textures;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::GltfAssetLabel;
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use il_world::ColliderBox;
use osm_baker::model::SlotKind;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerJobBadge;

#[derive(Component)]
pub struct PlayerAnimLinked;

#[derive(Resource)]
pub struct PlayerAnimAsset {
    pub graph: Handle<AnimationGraph>,
    pub clip_node: AnimationNodeIndex,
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
pub struct RoadVehicle {
    pub points: Vec<Vec2>,
    pub seg_idx: usize,
    pub seg_t: f32,
    pub speed: f32,
    pub forward_dir: f32,
    pub lane_offset: f32,
}

#[derive(Component)]
pub struct SirenLight;

#[derive(Component)]
pub struct ObjectiveBeacon;

#[derive(Component)]
pub struct WorkplaceMarker;

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct NightLampLight;

#[derive(Component)]
pub struct NearbyInteract(pub Option<(Interact, String)>);

#[derive(Resource, Default)]
pub struct WorldColliders {
    pub boxes: Vec<ColliderBox>,
}

const PLAYER_RADIUS: f32 = 0.55;
const CAM_RADIUS: f32 = 0.45;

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
    let mut colliders = session.world.colliders.clone();
    let tex = build_textures(&mut images);

    // Tanah tropis bertekstur
    let ground_mesh = meshes.add(Plane3d::default().mesh().size(1800.0, 1800.0));
    let ground_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.ground_albedo.clone()),
        perceptual_roughness: 0.94,
        ..default()
    });
    commands.spawn((Mesh3d(ground_mesh), MeshMaterial3d(ground_mat)));

    // Jalan bertekstur aspal tropis + normal map
    let road_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.asphalt_albedo.clone()),
        normal_map_texture: Some(tex.asphalt_normal.clone()),
        perceptual_roughness: 0.86,
        ..default()
    });
    let stripe_mat = materials.add(Color::srgb(0.95, 0.80, 0.22));
    let curb_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.conblock_albedo.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });

    // Bangunan OSM bertekstur fasad ruko + normal map + atap genteng terakota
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
            let r_mesh = meshes.add(Cone::new(0.72, roof_h).mesh().resolution(4).build());
            commands.spawn((
                Mesh3d(r_mesh),
                MeshMaterial3d(if is_ind {
                    industrial_roof_mat.clone()
                } else {
                    roof_mat.clone()
                }),
                Transform::from_xyz(cx, b.height + roof_h * 0.5, cz)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4))
                    .with_scale(Vec3::new(w + 0.55, 1.0, d + 0.55)),
            ));
        }
    }

    // Marka tengah jalan tipis sepanjang segmen jalan utama OSM
    let dash_mesh = meshes.add(Cuboid::new(0.20, 0.03, 2.2));
    let mut dash_count = 0usize;
    for rp in &session.world.road_paths {
        if rp.width < 5.5 || dash_count > 180 {
            continue;
        }
        for seg in rp.points.windows(2) {
            let a = Vec2::new(seg[0][0], seg[0][1]);
            let b = Vec2::new(seg[1][0], seg[1][1]);
            let diff = b - a;
            let len = diff.length();
            if len < 6.0 || dash_count > 180 {
                continue;
            }
            let dir = diff / len;
            let rot = Quat::from_rotation_y(dir.x.atan2(dir.y));
            let steps = (len / 7.5).floor() as usize;
            for s in 1..steps {
                let p = a + dir * (s as f32 * 7.5);
                commands.spawn((
                    Mesh3d(dash_mesh.clone()),
                    MeshMaterial3d(stripe_mat.clone()),
                    Transform::from_xyz(p.x, 0.09, p.y).with_rotation(rot),
                ));
                dash_count += 1;
                if dash_count > 180 {
                    break;
                }
            }
        }
    }

    // Kos Mawar (rumah & tempat tidur pemain) di `session.home_pos`
    spawn_kos_mawar(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut colliders,
        session.home_pos,
        curb_mat,
        roof_mat.clone(),
    );

    // Prop slot gameplay (Papan Info Loker kayu/gabus realistis + kios/pos kerja)
    let pole_mesh = meshes.add(Cylinder::new(0.11, 3.8));
    let pole_mat = materials.add(Color::srgb(0.28, 0.24, 0.20));
    let frame_mesh = meshes.add(Cuboid::new(2.7, 1.85, 0.16));
    let cork_mesh = meshes.add(Cuboid::new(2.42, 1.56, 0.08));
    let flyer_mesh = meshes.add(Cuboid::new(0.46, 0.56, 0.03));
    let kiosk_mesh = meshes.add(Cuboid::new(3.6, 2.3, 2.8));
    let tarp_mesh = meshes.add(Cuboid::new(4.2, 0.22, 3.4));

    let wood_frame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.22, 0.12),
        perceptual_roughness: 0.78,
        ..default()
    });
    let cork_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.50, 0.30),
        perceptual_roughness: 0.92,
        ..default()
    });
    let board_roof_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.44, 0.28),
        perceptual_roughness: 0.72,
        ..default()
    });
    let flyer_colors = [
        materials.add(Color::srgb(0.97, 0.96, 0.92)),
        materials.add(Color::srgb(0.99, 0.91, 0.58)),
        materials.add(Color::srgb(0.78, 0.92, 0.98)),
        materials.add(Color::srgb(0.98, 0.80, 0.76)),
    ];
    let mat_blue = materials.add(Color::srgb(0.16, 0.48, 0.82));
    let mat_orange = materials.add(Color::srgb(0.90, 0.38, 0.16));
    let mat_red = materials.add(Color::srgb(0.84, 0.22, 0.22));
    let mat_green = materials.add(Color::srgb(0.20, 0.62, 0.36));
    let mat_amber = materials.add(Color::srgb(0.84, 0.60, 0.12));

    let main_board = session.main_board_pos();
    for slot in &session.world.slots {
        let [x, _, z] = slot.pos;
        match slot.kind {
            SlotKind::InfoLokerBoard => {
                // Dua tiang kayu + papan gabus + atap seng kecil + brosur miring!
                for ox in [-1.15_f32, 1.15] {
                    commands.spawn((
                        Mesh3d(pole_mesh.clone()),
                        MeshMaterial3d(pole_mat.clone()),
                        Transform::from_xyz(x + ox, 1.9, z),
                    ));
                }
                commands.spawn((
                    Mesh3d(frame_mesh.clone()),
                    MeshMaterial3d(wood_frame_mat.clone()),
                    Transform::from_xyz(x, 1.95, z),
                ));
                commands.spawn((
                    Mesh3d(cork_mesh.clone()),
                    MeshMaterial3d(cork_mat.clone()),
                    Transform::from_xyz(x, 1.95, z + 0.08),
                ));
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(3.05, 0.14, 0.95))),
                    MeshMaterial3d(board_roof_mat.clone()),
                    Transform::from_xyz(x, 2.98, z + 0.12)
                        .with_rotation(Quat::from_rotation_x(0.16)),
                ));
                for (fi, &(fx, fy, deg)) in [
                    (-0.78_f32, 2.26_f32, -6.0_f32),
                    (-0.22, 2.20, 4.0),
                    (0.36, 2.28, -3.5),
                    (0.82, 1.66, 7.0),
                ]
                .iter()
                .enumerate()
                {
                    commands.spawn((
                        Mesh3d(flyer_mesh.clone()),
                        MeshMaterial3d(flyer_colors[fi % flyer_colors.len()].clone()),
                        Transform::from_xyz(x + fx, fy, z + 0.13)
                            .with_rotation(Quat::from_rotation_z(deg.to_radians())),
                    ));
                }
                // Lampu sorot kecil di papan utama agar langsung terlihat dari kos
                if Vec2::new(x, z).distance(main_board) < 12.0 {
                    commands.spawn((
                        NightLampLight,
                        PointLight {
                            color: Color::srgb(1.0, 0.88, 0.58),
                            intensity: 22_000.0,
                            range: 14.0,
                            ..default()
                        },
                        Transform::from_xyz(x, 3.1, z + 1.4),
                    ));
                }
                colliders.push(ColliderBox::from_center(x, z, 1.35, 0.35, 2.8));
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

    // Pohon tropis bulat di sekitar kos dan papan info
    let trunk_mesh = meshes.add(Cylinder::new(0.20, 2.9));
    let trunk_mat = materials.add(Color::srgb(0.42, 0.27, 0.16));
    let leaf_main = meshes.add(Sphere::new(1.35));
    let leaf_side = meshes.add(Sphere::new(0.95));
    let leaf_mats = [
        materials.add(Color::srgb(0.22, 0.56, 0.26)),
        materials.add(Color::srgb(0.28, 0.64, 0.30)),
        materials.add(Color::srgb(0.18, 0.48, 0.22)),
    ];
    let hp = session.home_pos;
    for (ti, &(ox, oz)) in [(-7.5_f32, -6.5_f32), (8.0, -5.5), (-9.0, 9.0), (11.5, 10.0)]
        .iter()
        .enumerate()
    {
        let tx = hp.x + ox;
        let tz = hp.y + oz;
        if colliders.iter().any(|b| b.contains_point_xz(tx, tz, 1.8)) {
            continue;
        }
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
        colliders.push(ColliderBox::from_center(tx, tz, 0.45, 0.45, 3.2));
    }

    // Lampu jalan hangat di dekat kos & papan info
    let lamp_bulb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.90, 0.55),
        emissive: LinearRgba::new(2.2, 1.6, 0.6, 1.0),
        ..default()
    });
    for &(lx, lz) in &[
        (hp.x + 4.5, hp.y + 3.0),
        (main_board.x - 3.2, main_board.y + 2.5),
    ] {
        commands.spawn((
            Mesh3d(pole_mesh.clone()),
            MeshMaterial3d(pole_mat.clone()),
            Transform::from_xyz(lx, 1.9, lz),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.24))),
            MeshMaterial3d(lamp_bulb_mat.clone()),
            Transform::from_xyz(lx, 3.9, lz),
        ));
        commands.spawn((
            NightLampLight,
            PointLight {
                color: Color::srgb(1.0, 0.84, 0.50),
                intensity: 18_000.0,
                range: 18.0,
                ..default()
            },
            Transform::from_xyz(lx, 3.8, lz),
        ));
        colliders.push(ColliderBox::from_center(lx, lz, 0.25, 0.25, 3.8));
    }

    // NPC warga di sekitar papan info & kos
    for (ni, &(ox, oz, col)) in [
        (3.8_f32, 1.5_f32, Color::srgb(0.22, 0.66, 0.58)),
        (-4.0, 2.2, Color::srgb(0.84, 0.38, 0.56)),
        (6.5, -2.5, Color::srgb(0.36, 0.50, 0.86)),
    ]
    .iter()
    .enumerate()
    {
        let nx = main_board.x + ox;
        let nz = main_board.y + oz;
        if colliders.iter().any(|b| b.contains_point_xz(nx, nz, 1.0)) {
            continue;
        }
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

    // Lalu lintas mengikuti jalan OSM asli (`session.world.road_paths`)
    spawn_osm_traffic(&mut commands, &session, &mut meshes, &mut materials);

    // Deretan motor matic terparkir di depan Kos Mawar
    let sp = session.player_spawn;
    for (mi, &(ox, oz, mc)) in [
        (2.8_f32, -1.8_f32, Color::srgb(0.84, 0.18, 0.18)),
        (4.1, -1.8, Color::srgb(0.16, 0.22, 0.34)),
    ]
    .iter()
    .enumerate()
    {
        let mx = hp.x + ox;
        let mz = hp.y + oz;
        if !colliders.iter().any(|b| b.contains_point_xz(mx, mz, 0.9)) {
            spawn_motor(
                &mut commands,
                &mut meshes,
                &mut materials,
                mx,
                mz,
                mc,
                mi as f32 * 0.25,
            );
        }
    }

    // Truk tambang kuning di dekat slot Mine bila ada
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

    // Penanda tiang bendera di lokasi kerja aktif
    let (wp, _) = session.current_workplace();
    commands.spawn((
        WorkplaceMarker,
        Mesh3d(meshes.add(Cylinder::new(1.4, 0.08))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.18, 0.72, 0.98, 0.75),
            emissive: LinearRgba::new(0.2, 0.8, 1.5, 1.0),
            ..default()
        })),
        Transform::from_xyz(wp.x, 0.12, wp.y),
    ));

    // Beacon panah emas berputar di atas target misi aktif
    commands.spawn((
        ObjectiveBeacon,
        Mesh3d(meshes.add(Cone::new(0.80, 2.1))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.12),
            emissive: LinearRgba::new(3.5, 2.4, 0.2, 1.0),
            ..default()
        })),
        Transform::from_xyz(main_board.x, 7.6, main_board.y)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
    ));

    // Karakter pemain 3D nyata beranimasi (`CesiumMan.glb`, CC BY 4.0)
    let anim_clip: Handle<AnimationClip> =
        asset_server.load(GltfAssetLabel::Animation(0).from_asset("models/CesiumMan.glb"));
    let (graph, nodes) = AnimationGraph::from_clips([anim_clip]);
    let graph_handle = graphs.add(graph);
    commands.insert_resource(PlayerAnimAsset {
        graph: graph_handle,
        clip_node: nodes[0],
    });

    let badge_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.44, 0.14),
        emissive: LinearRgba::new(0.35, 0.14, 0.02, 1.0),
        ..default()
    });

    commands
        .spawn((
            Player,
            NearbyInteract(None),
            Transform::from_xyz(sp.x, 0.0, sp.y),
            Visibility::Visible,
        ))
        .with_children(|root| {
            // Skala 1.15 -> tinggi karakter ~1.73m; rotasi Y 180° menyesuaikan arah hadap jalan
            root.spawn((
                WorldAssetRoot(
                    asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/CesiumMan.glb")),
                ),
                Transform::from_scale(Vec3::splat(1.15))
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
            // Lencana cincin warna profesi tipis di bawah kaki (Torus::new(inner, outer))
            root.spawn((
                PlayerJobBadge,
                Mesh3d(meshes.add(Torus::new(0.42, 0.48))),
                MeshMaterial3d(badge_mat),
                Transform::from_xyz(0.0, 0.03, 0.0),
            ));
        });

    // Hitung arah dari kos/spawn menuju Papan Info Loker agar frame pertama langsung mengarah ke kota & misi!
    let to_board = main_board - sp;
    let initial_yaw = if to_board.length_squared() > 0.1 {
        (-to_board.x).atan2(-to_board.y)
    } else {
        0.35
    };
    let initial_cam_pos = Vec3::new(sp.x, 0.0, sp.y)
        + Vec3::new(initial_yaw.sin() * 8.2, 4.4, initial_yaw.cos() * 8.2);

    commands.spawn((
        SunLight,
        DirectionalLight {
            illuminance: 26_000.0,
            shadow_maps_enabled: true,
            color: Color::srgb(1.0, 0.96, 0.88),
            ..default()
        },
        Transform::from_xyz(35.0, 58.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Hdr,
        Tonemapping::AcesFitted,
        DistanceFog {
            color: Color::srgb(0.68, 0.82, 0.94),
            falloff: FogFalloff::Linear {
                start: 70.0,
                end: 260.0,
            },
            ..default()
        },
        FollowCamera {
            yaw: initial_yaw,
            pitch: 0.34,
            distance: 8.6,
        },
        Transform::from_translation(initial_cam_pos)
            .looking_at(Vec3::new(sp.x, 1.5, sp.y), Vec3::Y),
    ));

    commands.insert_resource(WorldColliders { boxes: colliders });
}

fn spawn_kos_mawar(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    colliders: &mut Vec<ColliderBox>,
    home: Vec2,
    patio_mat: Handle<StandardMaterial>,
    roof_mat: Handle<StandardMaterial>,
) {
    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.89, 0.76),
        perceptual_roughness: 0.85,
        ..default()
    });
    let door_mat = materials.add(Color::srgb(0.36, 0.22, 0.12));
    let sign_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.46, 0.28),
        emissive: LinearRgba::new(0.08, 0.30, 0.16, 1.0),
        ..default()
    });
    let house_z = home.y - 3.6;

    // Teras paving depan pintu kos (titik interaksi `home_pos`)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.8, 0.10, 3.0))),
        MeshMaterial3d(patio_mat),
        Transform::from_xyz(home.x, 0.05, home.y - 0.5),
    ));
    // Bila tidak menabrak gedung OSM, bangun rumah kecil Kos Mawar
    if !colliders
        .iter()
        .any(|b| b.contains_point_xz(home.x, house_z, 1.2))
    {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(5.2, 3.0, 3.6))),
            MeshMaterial3d(wall_mat),
            Transform::from_xyz(home.x, 1.5, house_z),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cone::new(0.72, 1.75).mesh().resolution(4).build())),
            MeshMaterial3d(roof_mat),
            Transform::from_xyz(home.x, 3.85, house_z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4))
                .with_scale(Vec3::new(5.6, 1.0, 4.1)),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.05, 2.0, 0.12))),
            MeshMaterial3d(door_mat),
            Transform::from_xyz(home.x, 1.0, house_z + 1.82),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.2, 0.52, 0.10))),
            MeshMaterial3d(sign_mat),
            Transform::from_xyz(home.x, 2.55, house_z + 1.86),
        ));
        colliders.push(ColliderBox::from_center(home.x, house_z, 2.6, 1.8, 3.0));
    }
    // Lampu teras kos hangat
    commands.spawn((
        NightLampLight,
        PointLight {
            color: Color::srgb(1.0, 0.85, 0.52),
            intensity: 14_000.0,
            range: 12.0,
            ..default()
        },
        Transform::from_xyz(home.x, 2.4, home.y - 1.2),
    ));
}

fn spawn_osm_traffic(
    commands: &mut Commands,
    session: &GameSession,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut paths: Vec<(f32, Vec<Vec2>)> = session
        .world
        .road_paths
        .iter()
        .filter(|rp| rp.points.len() >= 2 && rp.width >= 4.0)
        .map(|rp| {
            let pts: Vec<Vec2> = rp.points.iter().map(|p| Vec2::new(p[0], p[1])).collect();
            let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
            (total, pts)
        })
        .filter(|(len, _)| *len >= 32.0)
        .collect();

    paths.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    paths.truncate(10);

    let palette = [
        (Color::srgb(0.18, 0.68, 0.88), false, 8.5_f32), // Angkot biru muda
        (Color::srgb(0.95, 0.95, 0.95), true, 10.5),     // Ambulans
        (Color::srgb(0.88, 0.36, 0.16), false, 7.2),     // Angkot oranye
        (Color::srgb(0.24, 0.68, 0.38), false, 8.0),     // Angkot hijau
        (Color::srgb(0.92, 0.78, 0.22), false, 9.0),     // Taksi/angkot kuning
    ];

    if paths.is_empty() {
        let fallback = vec![Vec2::new(-80.0, 0.0), Vec2::new(80.0, 0.0)];
        spawn_vehicle(
            commands,
            meshes,
            materials,
            fallback.clone(),
            9.0,
            1.0,
            -2.4,
            palette[0].0,
            false,
        );
        spawn_vehicle(
            commands,
            meshes,
            materials,
            fallback,
            10.5,
            -1.0,
            2.4,
            palette[1].0,
            true,
        );
        return;
    }

    for (i, (_, pts)) in paths.into_iter().enumerate() {
        let (col, is_amb, spd) = palette[i % palette.len()];
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lane = if dir > 0.0 { 1.5 } else { -1.5 };
        spawn_vehicle(
            commands, meshes, materials, pts, spd, dir, lane, col, is_amb,
        );
    }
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
    let headlight = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.96, 0.72),
        emissive: LinearRgba::new(2.0, 1.8, 0.8, 1.0),
        ..default()
    });
    commands
        .spawn((
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
        ))
        .with_children(|p| {
            // Dek kaki, sayap depan, & bodi belakang ramping (siluet motor matic)
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.46, 0.14, 0.85))),
                MeshMaterial3d(dark.clone()),
                Transform::from_xyz(0.0, 0.34, 0.02),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.42, 0.42, 0.72))),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(0.0, 0.58, -0.26),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.46, 0.62, 0.30))),
                MeshMaterial3d(body),
                Transform::from_xyz(0.0, 0.68, 0.42).with_rotation(Quat::from_rotation_x(-0.22)),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.32, 0.12, 0.62))),
                MeshMaterial3d(dark.clone()),
                Transform::from_xyz(0.0, 0.80, -0.22),
            ));
            p.spawn((
                Mesh3d(meshes.add(Sphere::new(0.11))),
                MeshMaterial3d(headlight),
                Transform::from_xyz(0.0, 0.90, 0.52),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.03, 0.66))),
                MeshMaterial3d(dark.clone()),
                Transform::from_xyz(0.0, 1.04, 0.36)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ));
            for wz in [-0.56_f32, 0.56] {
                p.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.24, 0.11))),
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
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.6, 1.85, 2.7))),
                MeshMaterial3d(yellow),
                Transform::from_xyz(-1.4, 1.95, 0.0),
            ));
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
    points: Vec<Vec2>,
    speed: f32,
    forward_dir: f32,
    lane_offset: f32,
    body_color: Color,
    is_ambulance: bool,
) {
    let start_pos = points.first().copied().unwrap_or(Vec2::ZERO);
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

    // Orientasi lokal: +X adalah depan kendaraan
    commands
        .spawn((
            RoadVehicle {
                points,
                seg_idx: 0,
                seg_t: 0.0,
                speed,
                forward_dir,
                lane_offset,
            },
            Transform::from_xyz(start_pos.x, 0.0, start_pos.y),
            Visibility::Visible,
        ))
        .with_children(|p| {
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
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.5, 0.44, 2.04))),
                MeshMaterial3d(glass_mat),
                Transform::from_xyz(0.05, 1.42, 0.0),
            ));
            for wz in [-0.65_f32, 0.65] {
                p.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.14))),
                    MeshMaterial3d(head_mat.clone()),
                    Transform::from_xyz(2.22, 0.85, wz),
                ));
                p.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.12))),
                    MeshMaterial3d(tail_mat.clone()),
                    Transform::from_xyz(-2.22, 0.85, wz),
                ));
            }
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

/// Hubungkan klip animasi `CesiumMan.glb` begitu scene glTF selesai dimuat.
pub fn link_player_animations(
    mut commands: Commands,
    anim_asset: Option<Res<PlayerAnimAsset>>,
    mut players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
) {
    let Some(anim_asset) = anim_asset else {
        return;
    };
    for (entity, mut player) in &mut players {
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut player, anim_asset.clip_node, std::time::Duration::ZERO)
            .repeat();
        commands.entity(entity).insert((
            AnimationGraphHandle(anim_asset.graph.clone()),
            transitions,
            PlayerAnimLinked,
        ));
    }
}

type CamFilter = (With<Camera3d>, Without<Player>);
type NpcFilter = (
    Without<RoadVehicle>,
    Without<ObjectiveBeacon>,
    Without<WorkplaceMarker>,
);
type BeaconFilter = (
    With<ObjectiveBeacon>,
    Without<RoadVehicle>,
    Without<NpcBody>,
    Without<WorkplaceMarker>,
);
type WorkplaceFilter = (
    With<WorkplaceMarker>,
    Without<RoadVehicle>,
    Without<NpcBody>,
    Without<ObjectiveBeacon>,
);

/// Kunci kursor mouse HANYA saat bermain bebas & window sedang aktif.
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
    mut player_q: Query<(&mut Transform, &mut NearbyInteract), With<Player>>,
    mut cam_q: Query<(&mut Transform, &mut FollowCamera), CamFilter>,
    mut anim_q: Query<&mut AnimationPlayer, With<PlayerAnimLinked>>,
) {
    let dt = time.delta_secs();
    session.tick_clock(dt);

    let Ok((mut player_tf, mut nearby)) = player_q.single_mut() else {
        return;
    };
    let Ok((mut cam_tf, mut cam)) = cam_q.single_mut() else {
        return;
    };

    // Sinkronkan posisi pemain bila baru tidur/reset hari
    if player_tf.translation.xz().distance(session.player_pos) > 3.5 {
        player_tf.translation.x = session.player_pos.x;
        player_tf.translation.z = session.player_pos.y;
    }

    let mut is_moving = false;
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
        cam.pitch = (cam.pitch + delta.y * 0.0028).clamp(-0.08, 1.18);

        for ev in mouse_wheel.read() {
            let step = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.85,
                MouseScrollUnit::Pixel => ev.y * 0.02,
            };
            cam.distance = (cam.distance - step).clamp(4.0, 22.0);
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
            let mut next_x = player_tf.translation.x + n.x * 7.5 * dt;
            let mut next_z = player_tf.translation.z + n.z * 7.5 * dt;

            for _ in 0..2 {
                for b in &colliders.boxes {
                    b.push_circle_out(&mut next_x, &mut next_z, PLAYER_RADIUS);
                }
            }
            player_tf.translation.x = next_x.clamp(min_x + 4.0, max_x - 4.0);
            player_tf.translation.z = next_z.clamp(min_z + 4.0, max_z - 4.0);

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

    // Atur kecepatan klip jalan `CesiumMan.glb` (jalan halus / diam saat berhenti)
    for mut anim in &mut anim_q {
        for (_, active) in anim.playing_animations_mut() {
            if is_moving {
                active.resume();
                active.set_speed(1.25);
            } else {
                active.pause();
            }
        }
    }

    nearby.0 = session
        .interaction_near(session.player_pos)
        .map(|(k, l, _)| (k, l));

    let target = player_tf.translation + Vec3::new(0.0, 1.55, 0.0);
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
            // Pastikan kamera selalu berada di belakang karakter, bukan menempel kepala
            safe_fraction = ((step - 1) as f32 / 24.0).max(0.32);
            break;
        }
    }
    let final_pos = target + desired_offset * safe_fraction;
    cam_tf.translation = Vec3::new(final_pos.x, final_pos.y.max(0.75), final_pos.z);
    cam_tf.look_at(target, Vec3::Y);
}

#[allow(clippy::too_many_arguments)]
pub fn update_ambient_traffic(
    time: Res<Time>,
    session: Res<GameSession>,
    mut vehicles: Query<(&mut Transform, &mut RoadVehicle)>,
    mut npcs: Query<(&mut Transform, &NpcBody), NpcFilter>,
    mut beacons: Query<&mut Transform, BeaconFilter>,
    mut workplaces: Query<&mut Transform, WorkplaceFilter>,
    mut sirens: Query<&mut MeshMaterial3d<StandardMaterial>, With<SirenLight>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    for (mut tf, mut v) in &mut vehicles {
        if v.points.len() < 2 {
            continue;
        }
        let max_seg = v.points.len() - 2;
        let idx = v.seg_idx.min(max_seg);
        let a = v.points[idx];
        let b = v.points[idx + 1];
        let seg_len = a.distance(b).max(0.1);
        let delta_t = (v.speed * dt) / seg_len;
        v.seg_t += delta_t * v.forward_dir;

        if v.seg_t > 1.0 {
            if v.seg_idx < max_seg {
                v.seg_idx += 1;
                v.seg_t -= 1.0;
            } else {
                v.forward_dir = -1.0;
                v.seg_t = 1.0;
            }
        } else if v.seg_t < 0.0 {
            if v.seg_idx > 0 {
                v.seg_idx -= 1;
                v.seg_t += 1.0;
            } else {
                v.forward_dir = 1.0;
                v.seg_t = 0.0;
            }
        }

        let cur_idx = v.seg_idx.min(max_seg);
        let p0 = v.points[cur_idx];
        let p1 = v.points[cur_idx + 1];
        let dir = ((p1 - p0) * v.forward_dir).normalize_or(Vec2::X);
        let perp = Vec2::new(-dir.y, dir.x);
        let pos = p0.lerp(p1, v.seg_t.clamp(0.0, 1.0)) + perp * v.lane_offset;
        tf.translation.x = pos.x;
        tf.translation.z = pos.y;
        let yaw = (-dir.y).atan2(dir.x);
        tf.rotation = tf
            .rotation
            .slerp(Quat::from_rotation_y(yaw), (dt * 10.0).min(1.0));
    }

    for (mut tf, npc) in &mut npcs {
        tf.translation.y = npc.base_y + (t * 2.1 + npc.phase).sin().abs() * 0.04;
    }

    let (wp, _) = session.current_workplace();
    if let Ok(mut wtf) = workplaces.single_mut() {
        wtf.translation = Vec3::new(wp.x, 0.12 + (t * 2.5).sin() * 0.04, wp.y);
    }

    let obj = session.current_objective();
    if let Ok(mut btf) = beacons.single_mut() {
        if let Some(pos) = obj.target_pos {
            btf.translation = Vec3::new(pos.x, 7.2 + (t * 3.0).sin() * 0.7, pos.y);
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

/// Siklus pencahayaan tropis alami mengikuti `session.clock_h` (pagi cerah -> siang -> senja -> malam).
pub fn update_daylight(
    session: Res<GameSession>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut fog_q: Query<&mut DistanceFog, With<Camera3d>>,
    mut lamps_q: Query<&mut PointLight, With<NightLampLight>>,
) {
    let h = session.clock_h.rem_euclid(24.0);
    let (sky, sun_col, sun_lux, amb_lux, lamp_mult) = if h < 9.5 {
        // Pagi tropis cerah & segar
        (
            Color::srgb(0.68, 0.82, 0.94),
            Color::srgb(1.0, 0.96, 0.88),
            26_000.0,
            720.0,
            0.15,
        )
    } else if h < 15.5 {
        // Siang tropis terang
        (
            Color::srgb(0.58, 0.78, 0.95),
            Color::srgb(1.0, 0.98, 0.92),
            32_000.0,
            880.0,
            0.0,
        )
    } else if h < 18.8 {
        // Senja hangat keemasan
        (
            Color::srgb(0.86, 0.64, 0.48),
            Color::srgb(1.0, 0.76, 0.48),
            16_000.0,
            460.0,
            0.9,
        )
    } else {
        // Malam tropis dengan lampu kos & papan menyala terang
        (
            Color::srgb(0.14, 0.18, 0.30),
            Color::srgb(0.62, 0.72, 0.92),
            4_500.0,
            260.0,
            1.9,
        )
    };

    clear.0 = sky;
    ambient.brightness = amb_lux;
    if let Ok((mut sun, mut tf)) = sun_q.single_mut() {
        sun.illuminance = sun_lux;
        sun.color = sun_col;
        // Matahari dijaga cukup tinggi agar gang kota tetap terbaca jelas (bukan gelap total)
        let angle = ((h - 4.0) / 16.0).clamp(0.18, 0.85) * std::f32::consts::PI;
        tf.translation = Vec3::new(angle.cos() * 48.0, (angle.sin() * 64.0).max(26.0), 32.0);
        tf.look_at(Vec3::ZERO, Vec3::Y);
    }
    if let Ok(mut fog) = fog_q.single_mut() {
        fog.color = sky;
    }
    for mut light in &mut lamps_q {
        light.intensity = 22_000.0 * lamp_mult;
    }
}

pub fn sync_player_uniform_color(
    session: Res<GameSession>,
    badge_q: Query<&MeshMaterial3d<StandardMaterial>, With<PlayerJobBadge>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !session.is_changed() {
        return;
    }
    let badge = match session.run.job_id.as_str() {
        "tukang_parkir" | "juru_parkir_resmi" => Color::srgb(0.94, 0.44, 0.14),
        "kenek_angkot" | "supir_angkot" | "supir_travel" => Color::srgb(0.18, 0.62, 0.88),
        "supir_ambulans" => Color::srgb(0.92, 0.22, 0.22),
        "supir_truk_tambang" | "operator_alat_berat" | "mandor_tambang" => {
            Color::srgb(0.95, 0.78, 0.14)
        }
        "manajer_tambang" | "pemilik_rental" => Color::srgb(0.24, 0.34, 0.56),
        "bos_tambang" => Color::srgb(0.98, 0.84, 0.24),
        _ => Color::srgb(0.90, 0.50, 0.20),
    };
    if let Ok(mh) = badge_q.single()
        && let Some(mut mat) = materials.get_mut(&mh.0)
    {
        mat.base_color = badge;
        mat.emissive = LinearRgba::from(badge) * 0.45;
    }
}
