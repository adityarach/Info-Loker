//! Dunia 3D Kota Gemah Ripah (peta OSM nyata dengan normal `+Y` terverifikasi, karakter manusia CC0 Quaternius):
//! - Seluruh 933 segmen jalan aspal & 3.766 atap datar bangunan OSM tampil utuh tanpa culling / atap melayang.
//! - Fasad bervariasi khas Indonesia: rumah/kos plester hangat berjendela, ruko rolling-door, dak beton + toren air oranye.
//! - Pohon kelapa/palem, pohon rindang, semak, lampu jalan, rambu lalu lintas CC0 Quaternius asli.
//! - Pemain & 16 NPC warga menggunakan model manusia asli (`modular_men` & `modular_women`, CC0 1.0)
//!   dengan animasi tulang prosedural berbasis ruang karakter (idle napas + jalan + lari halus).
//! - Lalu lintas kendaraan & NPC berjalan mengikuti polyline jalan OSM asli (`session.world.road_paths`).

use crate::mesh_gen::{to_bevy_building_meshes, to_bevy_textured_mesh};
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
pub struct Player {
    pub move_blend: f32,
    pub sprint_blend: f32,
    pub walk_phase: f32,
}

#[derive(Component)]
pub struct CharacterRig {
    pub is_player: bool,
    pub phase_offset: f32,
    pub speed_factor: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoneRole {
    Hips,
    Torso,
    Head,
    UpperArmL,
    UpperArmR,
    LowerArmL,
    LowerArmR,
    UpperLegL,
    UpperLegR,
    LowerLegL,
    LowerLegR,
}

#[derive(Component)]
pub struct RigBone {
    pub rig_root: Entity,
    pub role: BoneRole,
    pub rest_pos: Vec3,
    pub rest_rot: Quat,
    /// Rotasi lokal-ke-ruang-karakter untuk mengubah pitch ayunan sumbu X secara tepat pada semua tulang.
    pub char_rest: Quat,
    pub char_rest_inv: Quat,
}

#[derive(Component)]
pub struct BoneScanned;

#[derive(Component)]
pub struct WalkingNpc {
    pub points: Vec<Vec2>,
    pub seg_idx: usize,
    pub seg_t: f32,
    pub speed: f32,
    pub forward_dir: f32,
    pub sidewalk_offset: f32,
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

const PLAYER_RADIUS: f32 = 0.50;
const CAM_RADIUS: f32 = 0.45;
const HUMAN_SCALE: f32 = 1.0;

#[allow(clippy::too_many_arguments)]
pub fn setup_world(
    mut commands: Commands,
    session: Res<GameSession>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut colliders = session.world.colliders.clone();
    let tex = build_textures(&mut images);

    // Tanah kota tropis (bukan hijau menyala polos)
    let ground_mesh = meshes.add(Plane3d::default().mesh().size(1800.0, 1800.0));
    let ground_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.ground_albedo.clone()),
        perceptual_roughness: 0.96,
        ..default()
    });
    commands.spawn((Mesh3d(ground_mesh), MeshMaterial3d(ground_mat)));

    // Jalan aspal tropis + normal map (semua normal kini menghadap +Y!)
    let road_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.asphalt_albedo.clone()),
        normal_map_texture: Some(tex.asphalt_normal.clone()),
        perceptual_roughness: 0.88,
        ..default()
    });
    let stripe_mat = materials.add(Color::srgb(0.94, 0.80, 0.24));
    let curb_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.conblock_albedo.clone()),
        perceptual_roughness: 0.90,
        ..default()
    });

    // Variasi fasad khas Indonesia: mayoritas dinding plester hangat berjendela, sebagian ruko komersial
    let wall_palette = [
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.house_cream.clone()),
            perceptual_roughness: 0.86,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.house_warm.clone()),
            perceptual_roughness: 0.86,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.house_cream.clone()),
            perceptual_roughness: 0.86,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_sage.clone()),
            normal_map_texture: Some(tex.ruko_normal.clone()),
            perceptual_roughness: 0.84,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_cream.clone()),
            normal_map_texture: Some(tex.ruko_normal.clone()),
            perceptual_roughness: 0.82,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color_texture: Some(tex.ruko_peach.clone()),
            normal_map_texture: Some(tex.ruko_normal.clone()),
            perceptual_roughness: 0.82,
            ..default()
        }),
    ];
    let roof_concrete_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.rooftop_concrete.clone()),
        perceptual_roughness: 0.92,
        ..default()
    });
    let genteng_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.roof_tile_albedo.clone()),
        normal_map_texture: Some(tex.roof_tile_normal.clone()),
        perceptual_roughness: 0.80,
        ..default()
    });
    let toren_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.42, 0.12),
        perceptual_roughness: 0.45,
        ..default()
    });
    let ac_mat = materials.add(Color::srgb(0.82, 0.82, 0.80));
    let toren_mesh = meshes.add(Cylinder::new(0.45, 0.95));
    let ac_mesh = meshes.add(Cuboid::new(0.75, 0.48, 0.34));

    // Bangun kota dari geometri OSM nyata: dinding & atap datar dipisah sehingga tidak pernah melayang!
    let mut roof_props = 0usize;
    for (i, ch) in session.world.chunks.iter().enumerate() {
        let (walls, roofs) = to_bevy_building_meshes(&ch.buildings, 4.4);
        if let Some(w_mesh) = walls {
            commands.spawn((
                Mesh3d(meshes.add(w_mesh)),
                MeshMaterial3d(wall_palette[i % wall_palette.len()].clone()),
            ));
        }
        if let Some(r_mesh) = roofs {
            // Campur dak beton & genteng hangat sesuai blok
            let rmat = if i % 3 == 0 {
                genteng_mat.clone()
            } else {
                roof_concrete_mat.clone()
            };
            commands.spawn((Mesh3d(meshes.add(r_mesh)), MeshMaterial3d(rmat)));
        }
        if let Some(rd_mesh) = to_bevy_textured_mesh(&ch.roads, 5.0) {
            commands.spawn((
                Mesh3d(meshes.add(rd_mesh)),
                MeshMaterial3d(road_mat.clone()),
            ));
        }
        // Tambahkan detail atap khas Indonesia (toren air oranye / unit AC) tepat di pusat atap nyata
        for (bi, b) in ch.building_boxes.iter().enumerate() {
            if roof_props > 160 || bi % 4 != 0 {
                continue;
            }
            let cx = (b.min_x + b.max_x) * 0.5;
            let cz = (b.min_z + b.max_z) * 0.5;
            let w = b.max_x - b.min_x;
            let d = b.max_z - b.min_z;
            if w < 5.0 || d < 5.0 {
                continue;
            }
            if roof_props.is_multiple_of(2) {
                commands.spawn((
                    Mesh3d(toren_mesh.clone()),
                    MeshMaterial3d(toren_mat.clone()),
                    Transform::from_xyz(cx + 0.6, b.height + 0.48, cz - 0.4),
                ));
            } else {
                commands.spawn((
                    Mesh3d(ac_mesh.clone()),
                    MeshMaterial3d(ac_mat.clone()),
                    Transform::from_xyz(cx - 0.8, b.height + 0.24, cz + 0.5),
                ));
            }
            roof_props += 1;
        }
    }

    // Marka tengah jalan putus-putus persis di atas aspal (`y = 0.095`)
    let dash_mesh = meshes.add(Cuboid::new(0.16, 0.02, 2.0));
    let mut dash_count = 0usize;
    for rp in &session.world.road_paths {
        if rp.width < 5.0 || dash_count > 260 {
            continue;
        }
        for seg in rp.points.windows(2) {
            let a = Vec2::new(seg[0][0], seg[0][1]);
            let b = Vec2::new(seg[1][0], seg[1][1]);
            let diff = b - a;
            let len = diff.length();
            if len < 5.5 || dash_count > 260 {
                continue;
            }
            let dir = diff / len;
            let rot = Quat::from_rotation_y(dir.x.atan2(dir.y));
            let steps = (len / 6.5).floor() as usize;
            for s in 1..steps {
                let p = a + dir * (s as f32 * 6.5);
                commands.spawn((
                    Mesh3d(dash_mesh.clone()),
                    MeshMaterial3d(stripe_mat.clone()),
                    Transform::from_xyz(p.x, 0.095, p.y).with_rotation(rot),
                ));
                dash_count += 1;
                if dash_count > 260 {
                    break;
                }
            }
        }
    }

    // Kos Mawar (rumah & tempat tidur pemain)
    spawn_kos_mawar(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut colliders,
        session.home_pos,
        curb_mat.clone(),
        genteng_mat,
    );

    // Prop slot gameplay: Papan Info Loker kayu/gabus + warung/pos Indonesia (bukan kotak biru polos!)
    let main_board = session.main_board_pos();
    spawn_gameplay_slots(
        &mut commands,
        &session,
        &mut meshes,
        &mut materials,
        &mut colliders,
        main_board,
    );

    // Pohon tropis, semak, lampu jalan, dan rambu CC0 Quaternius asli di sepanjang jalan sekitar
    spawn_quaternius_environment(
        &mut commands,
        &asset_server,
        &session,
        &mut colliders,
        main_board,
    );

    // Motor matic terparkir di depan Kos Mawar
    let hp = session.home_pos;
    for (mi, &(ox, oz, mc)) in [
        (3.0_f32, -1.6_f32, Color::srgb(0.84, 0.18, 0.18)),
        (4.2, -1.6, Color::srgb(0.16, 0.24, 0.36)),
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

    // Truk tambang kuning di dekat slot Tambang bila ada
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

    // Lalu lintas kendaraan mengikuti polyline jalan OSM asli
    spawn_osm_traffic(&mut commands, &session, &mut meshes, &mut materials);

    // 16 NPC manusia CC0 Quaternius asli (10 berjalan di tepi jalan + 6 warga di sekitar papan/kos)
    spawn_human_npcs(
        &mut commands,
        &asset_server,
        &session,
        &colliders,
        main_board,
    );

    // Penanda lantai tipis lokasi kerja aktif
    let (wp, _) = session.current_workplace();
    commands.spawn((
        WorkplaceMarker,
        Mesh3d(meshes.add(Torus::new(1.05, 1.22))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.18, 0.72, 0.98, 0.9),
            emissive: LinearRgba::new(0.15, 0.55, 1.0, 1.0),
            ..default()
        })),
        Transform::from_xyz(wp.x, 0.14, wp.y),
    ));

    // Penanda panah emas kecil di atas target misi aktif
    commands.spawn((
        ObjectiveBeacon,
        Mesh3d(meshes.add(Cone::new(0.48, 1.35).mesh().resolution(4).build())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.16),
            emissive: LinearRgba::new(2.4, 1.8, 0.15, 1.0),
            ..default()
        })),
        Transform::from_xyz(main_board.x, 5.4, main_board.y)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
    ));

    // Karakter pemain manusia asli (Quaternius CC0 `modular_men/Casual.glb`)
    let sp = session.player_spawn;
    let to_board = main_board - sp;
    let initial_yaw = if to_board.length_squared() > 0.1 {
        (-to_board.x).atan2(-to_board.y)
    } else {
        0.0
    };

    commands
        .spawn((
            Player {
                move_blend: 0.0,
                sprint_blend: 0.0,
                walk_phase: 0.0,
            },
            CharacterRig {
                is_player: true,
                phase_offset: 0.0,
                speed_factor: 1.0,
            },
            NearbyInteract(None),
            Transform::from_xyz(sp.x, 0.0, sp.y).with_rotation(Quat::from_rotation_y(initial_yaw)),
            Visibility::Visible,
        ))
        .with_children(|root| {
            // Quaternius menghadap +Z -> putar PI agar menghadap -Z (arah jalan Bevy)
            root.spawn((
                WorldAssetRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("models/chars/man_casual.glb")),
                ),
                Transform::from_scale(Vec3::splat(HUMAN_SCALE))
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
        });

    let initial_cam_pos = Vec3::new(sp.x, 0.0, sp.y)
        + Vec3::new(initial_yaw.sin() * 6.8, 3.3, initial_yaw.cos() * 6.8);

    commands.spawn((
        SunLight,
        DirectionalLight {
            illuminance: 28_000.0,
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
                start: 75.0,
                end: 260.0,
            },
            ..default()
        },
        FollowCamera {
            yaw: initial_yaw,
            pitch: 0.24,
            distance: 6.8,
        },
        Transform::from_translation(initial_cam_pos)
            .looking_at(Vec3::new(sp.x, 1.35, sp.y), Vec3::Y),
    ));

    commands.insert_resource(WorldColliders { boxes: colliders });
}

fn spawn_gameplay_slots(
    commands: &mut Commands,
    session: &GameSession,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    colliders: &mut Vec<ColliderBox>,
    main_board: Vec2,
) {
    let pole_mesh = meshes.add(Cylinder::new(0.08, 3.4));
    let pole_mat = materials.add(Color::srgb(0.30, 0.22, 0.14));
    let frame_mesh = meshes.add(Cuboid::new(2.7, 1.85, 0.16));
    let cork_mesh = meshes.add(Cuboid::new(2.42, 1.56, 0.08));
    let flyer_mesh = meshes.add(Cuboid::new(0.46, 0.56, 0.03));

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
    let awning_green = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.42, 0.26),
        perceptual_roughness: 0.74,
        ..default()
    });
    let awning_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.38, 0.62),
        metallic: 0.25,
        perceptual_roughness: 0.58,
        ..default()
    });
    let awning_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.20, 0.18),
        perceptual_roughness: 0.65,
        ..default()
    });
    let awning_amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.52, 0.14),
        perceptual_roughness: 0.65,
        ..default()
    });
    let counter_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.40, 0.26),
        perceptual_roughness: 0.85,
        ..default()
    });
    let cream_wall = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.88, 0.80),
        perceptual_roughness: 0.84,
        ..default()
    });
    let flyer_colors = [
        materials.add(Color::srgb(0.97, 0.96, 0.92)),
        materials.add(Color::srgb(0.99, 0.91, 0.58)),
        materials.add(Color::srgb(0.78, 0.92, 0.98)),
        materials.add(Color::srgb(0.98, 0.80, 0.76)),
    ];

    for slot in &session.world.slots {
        let [x, _, z] = slot.pos;
        match slot.kind {
            SlotKind::InfoLokerBoard => {
                for ox in [-1.15_f32, 1.15] {
                    commands.spawn((
                        Mesh3d(pole_mesh.clone()),
                        MeshMaterial3d(pole_mat.clone()),
                        Transform::from_xyz(x + ox, 1.7, z),
                    ));
                }
                commands.spawn((
                    Mesh3d(frame_mesh.clone()),
                    MeshMaterial3d(wood_frame_mat.clone()),
                    Transform::from_xyz(x, 1.9, z),
                ));
                commands.spawn((
                    Mesh3d(cork_mesh.clone()),
                    MeshMaterial3d(cork_mat.clone()),
                    Transform::from_xyz(x, 1.9, z + 0.08),
                ));
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(3.05, 0.12, 0.95))),
                    MeshMaterial3d(awning_green.clone()),
                    Transform::from_xyz(x, 2.94, z + 0.12)
                        .with_rotation(Quat::from_rotation_x(0.16)),
                ));
                for (fi, &(fx, fy, deg)) in [
                    (-0.78_f32, 2.20_f32, -5.0_f32),
                    (-0.22, 2.15, 3.5),
                    (0.36, 2.22, -3.0),
                    (0.82, 1.62, 6.0),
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
                if Vec2::new(x, z).distance(main_board) < 12.0 {
                    commands.spawn((
                        NightLampLight,
                        PointLight {
                            color: Color::srgb(1.0, 0.88, 0.58),
                            intensity: 20_000.0,
                            range: 16.0,
                            ..default()
                        },
                        Transform::from_xyz(x, 3.1, z + 1.4),
                    ));
                }
                colliders.push(ColliderBox::from_center(x, z, 1.35, 0.35, 2.8));
            }
            SlotKind::Parking => {
                spawn_warung_pos(
                    commands,
                    meshes,
                    x,
                    z,
                    2.6,
                    2.0,
                    cream_wall.clone(),
                    counter_mat.clone(),
                    awning_amber.clone(),
                    pole_mat.clone(),
                );
                colliders.push(ColliderBox::from_center(x, z, 1.3, 1.0, 2.5));
            }
            SlotKind::Terminal => {
                spawn_warung_pos(
                    commands,
                    meshes,
                    x,
                    z,
                    4.2,
                    2.6,
                    cream_wall.clone(),
                    counter_mat.clone(),
                    awning_blue.clone(),
                    pole_mat.clone(),
                );
                colliders.push(ColliderBox::from_center(x, z, 2.0, 1.3, 2.6));
            }
            SlotKind::Market => {
                spawn_warung_pos(
                    commands,
                    meshes,
                    x,
                    z,
                    3.8,
                    2.4,
                    cream_wall.clone(),
                    counter_mat.clone(),
                    awning_green.clone(),
                    pole_mat.clone(),
                );
                colliders.push(ColliderBox::from_center(x, z, 1.8, 1.2, 2.4));
            }
            SlotKind::Hospital => {
                spawn_warung_pos(
                    commands,
                    meshes,
                    x,
                    z,
                    4.2,
                    2.6,
                    cream_wall.clone(),
                    counter_mat.clone(),
                    awning_red.clone(),
                    pole_mat.clone(),
                );
                colliders.push(ColliderBox::from_center(x, z, 2.0, 1.3, 2.6));
            }
            SlotKind::Mine => {
                spawn_warung_pos(
                    commands,
                    meshes,
                    x,
                    z,
                    4.4,
                    2.8,
                    cream_wall.clone(),
                    counter_mat.clone(),
                    awning_amber.clone(),
                    pole_mat.clone(),
                );
                colliders.push(ColliderBox::from_center(x, z, 2.1, 1.4, 2.8));
            }
            _ => {}
        }
    }
}

/// Struktur pos/warung/shelter Indonesia bertiang kayu, meja konter, dinding separuh & kanopi seng miring.
#[allow(clippy::too_many_arguments)]
fn spawn_warung_pos(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    x: f32,
    z: f32,
    w: f32,
    d: f32,
    wall: Handle<StandardMaterial>,
    counter: Handle<StandardMaterial>,
    awning: Handle<StandardMaterial>,
    pole: Handle<StandardMaterial>,
) {
    let px = w * 0.46;
    let pz = d * 0.46;
    let post = meshes.add(Cylinder::new(0.06, 2.55));
    for &(ox, oz) in &[(-px, -pz), (px, -pz), (-px, pz), (px, pz)] {
        commands.spawn((
            Mesh3d(post.clone()),
            MeshMaterial3d(pole.clone()),
            Transform::from_xyz(x + ox, 1.28, z + oz),
        ));
    }
    // Dinding belakang & meja konter depan
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(w * 0.94, 1.9, 0.16))),
        MeshMaterial3d(wall),
        Transform::from_xyz(x, 0.95, z - pz + 0.08),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(w * 0.92, 0.92, 0.52))),
        MeshMaterial3d(counter),
        Transform::from_xyz(x, 0.46, z + pz - 0.25),
    ));
    // Kanopi seng miring dengan overhang rapi
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(w + 0.8, 0.12, d + 0.9))),
        MeshMaterial3d(awning),
        Transform::from_xyz(x, 2.62, z).with_rotation(Quat::from_rotation_x(0.14)),
    ));
}

fn spawn_quaternius_environment(
    commands: &mut Commands,
    asset_server: &AssetServer,
    session: &GameSession,
    colliders: &mut Vec<ColliderBox>,
    main_board: Vec2,
) {
    let palm1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/palm_1.glb"));
    let palm2 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/palm_2.glb"));
    let tree1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/tree_1.glb"));
    let tree2 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/tree_2.glb"));
    let bush1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/nature/bush_1.glb"));
    let lamp_sc =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/props/streetlight.glb"));
    let sign_sc =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/props/sign_noparking.glb"));

    let mut placed_trees = 0usize;
    let mut placed_lamps = 0usize;
    let hp = session.home_pos;

    // Pohon kelapa & pohon rindang di sepanjang pinggir jalan asli OSM
    for (pi, rp) in session.world.road_paths.iter().enumerate() {
        if rp.points.len() < 2 || placed_trees >= 72 {
            continue;
        }
        let a = Vec2::new(rp.points[0][0], rp.points[0][1]);
        let b = Vec2::new(rp.points[1][0], rp.points[1][1]);
        let diff = b - a;
        let len = diff.length();
        if len < 8.0 {
            continue;
        }
        let dir = diff / len;
        let perp = Vec2::new(-dir.y, dir.x);
        let side = if pi % 2 == 0 { 1.0 } else { -1.0 };
        let offset = rp.width * 0.5 + 1.8;
        let pos = a.lerp(b, 0.5) + perp * (side * offset);
        if pos.distance(hp) > 165.0
            || pos.distance(hp) < 5.0
            || colliders
                .iter()
                .any(|box_c| box_c.contains_point_xz(pos.x, pos.y, 1.3))
        {
            continue;
        }
        if placed_lamps < 16 && pi % 3 == 0 {
            let lpos = a.lerp(b, 0.25) - perp * (side * (rp.width * 0.5 + 0.9));
            if !colliders
                .iter()
                .any(|box_c| box_c.contains_point_xz(lpos.x, lpos.y, 0.7))
            {
                let yaw = (-dir.y).atan2(dir.x);
                commands.spawn((
                    WorldAssetRoot(lamp_sc.clone()),
                    Transform::from_xyz(lpos.x, 0.0, lpos.y)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::splat(1.2)),
                ));
                if placed_lamps < 6 {
                    commands.spawn((
                        NightLampLight,
                        PointLight {
                            color: Color::srgb(1.0, 0.86, 0.56),
                            intensity: 24_000.0,
                            range: 20.0,
                            ..default()
                        },
                        Transform::from_xyz(lpos.x, 4.4, lpos.y),
                    ));
                }
                placed_lamps += 1;
            }
        }

        let scene = match placed_trees % 4 {
            0 => palm1.clone(),
            1 => tree1.clone(),
            2 => palm2.clone(),
            _ => tree2.clone(),
        };
        let scale = if placed_trees.is_multiple_of(2) {
            1.45
        } else {
            1.15
        };
        commands.spawn((
            WorldAssetRoot(scene),
            Transform::from_xyz(pos.x, 0.0, pos.y)
                .with_rotation(Quat::from_rotation_y((pi as f32) * 1.1))
                .with_scale(Vec3::splat(scale)),
        ));
        if placed_trees.is_multiple_of(3) {
            commands.spawn((
                WorldAssetRoot(bush1.clone()),
                Transform::from_xyz(pos.x + 1.4, 0.0, pos.y + 0.8).with_scale(Vec3::splat(0.9)),
            ));
        }
        colliders.push(ColliderBox::from_center(pos.x, pos.y, 0.45, 0.45, 3.2));
        placed_trees += 1;
    }

    // Rambu dilarang parkir di dekat Papan Info Loker utama
    let sp = main_board + Vec2::new(-3.2, 1.4);
    if !colliders
        .iter()
        .any(|box_c| box_c.contains_point_xz(sp.x, sp.y, 0.6))
    {
        commands.spawn((
            WorldAssetRoot(sign_sc),
            Transform::from_xyz(sp.x, 0.0, sp.y).with_scale(Vec3::splat(1.2)),
        ));
    }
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
        emissive: LinearRgba::new(0.08, 0.24, 0.12, 1.0),
        ..default()
    });
    let house_z = home.y - 3.6;

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.8, 0.10, 3.0))),
        MeshMaterial3d(patio_mat),
        Transform::from_xyz(home.x, 0.05, home.y - 0.5),
    ));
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
    commands.spawn((
        NightLampLight,
        PointLight {
            color: Color::srgb(1.0, 0.85, 0.52),
            intensity: 16_000.0,
            range: 14.0,
            ..default()
        },
        Transform::from_xyz(home.x, 2.4, home.y - 1.2),
    ));
}

fn spawn_human_npcs(
    commands: &mut Commands,
    asset_server: &AssetServer,
    session: &GameSession,
    colliders: &[ColliderBox],
    main_board: Vec2,
) {
    // Daftar model khusus NPC (berbeda dari pemain `man_casual.glb` agar pemain mudah dikenali!)
    let char_models = [
        "models/chars/man_casual2.glb",
        "models/chars/woman_casual.glb",
        "models/chars/man_worker.glb",
        "models/chars/woman_worker.glb",
        "models/chars/man_suit.glb",
    ];

    // 1. 10 NPC berjalan santai di tepi jalan asli OSM
    let mut paths: Vec<(f32, Vec<Vec2>)> = session
        .world
        .road_paths
        .iter()
        .filter(|rp| rp.points.len() >= 2 && rp.width >= 3.2)
        .map(|rp| {
            let pts: Vec<Vec2> = rp.points.iter().map(|p| Vec2::new(p[0], p[1])).collect();
            let total: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
            (total, pts)
        })
        .filter(|(len, _)| *len >= 24.0)
        .collect();
    paths.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    for (i, (_, pts)) in paths.into_iter().take(10).enumerate() {
        let model = char_models[i % char_models.len()];
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let start = pts[0];
        let speed = 1.4 + (i % 4) as f32 * 0.28;
        let offset = if i % 2 == 0 { 2.6 } else { -2.6 };
        commands
            .spawn((
                CharacterRig {
                    is_player: false,
                    phase_offset: i as f32 * 0.9,
                    speed_factor: speed / 1.8,
                },
                WalkingNpc {
                    points: pts,
                    seg_idx: 0,
                    seg_t: (i as f32 * 0.17) % 0.9,
                    speed,
                    forward_dir: dir,
                    sidewalk_offset: offset,
                },
                Transform::from_xyz(start.x, 0.0, start.y),
                Visibility::Visible,
            ))
            .with_children(|root| {
                root.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model))),
                    Transform::from_scale(Vec3::splat(HUMAN_SCALE))
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
    }

    // 2. 6 warga berdiri / mengobrol di dekat Papan Info Loker & Kos Mawar
    let hp = session.home_pos;
    for (i, &(anchor, ox, oz, yaw)) in [
        (main_board, 2.8_f32, 1.4_f32, -2.1_f32),
        (main_board, -2.6, 1.9, 2.3),
        (main_board, 1.1, 3.0, 0.2),
        (hp, -3.2, 2.2, 1.2),
        (hp, 4.6, 2.8, -1.6),
        (main_board, -4.5, -1.8, 0.8),
    ]
    .iter()
    .enumerate()
    {
        let px = anchor.x + ox;
        let pz = anchor.y + oz;
        if colliders.iter().any(|b| b.contains_point_xz(px, pz, 0.8)) {
            continue;
        }
        let model = char_models[(i + 1) % char_models.len()];
        commands
            .spawn((
                CharacterRig {
                    is_player: false,
                    phase_offset: i as f32 * 1.5,
                    speed_factor: 0.0, // idle berdiri
                },
                Transform::from_xyz(px, 0.0, pz).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|root| {
                root.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model))),
                    Transform::from_scale(Vec3::splat(HUMAN_SCALE))
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
    }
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
        (Color::srgb(0.18, 0.68, 0.88), false, 8.5_f32),
        (Color::srgb(0.95, 0.95, 0.95), true, 10.5),
        (Color::srgb(0.88, 0.36, 0.16), false, 7.2),
        (Color::srgb(0.24, 0.68, 0.38), false, 8.0),
        (Color::srgb(0.92, 0.78, 0.22), false, 9.0),
    ];

    if paths.is_empty() {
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
            Transform::from_xyz(start_pos.x, 0.08, start_pos.y),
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

type BoneQuery<'w, 's> =
    Query<'w, 's, (Entity, &'static Name, &'static Transform), (Added<Name>, Without<BoneScanned>)>;

/// Deteksi tulang manusia Quaternius (`Hips`, `UpperArm`, `UpperLeg`, dll.) saat scene glTF siap.
pub fn tag_character_bones(
    mut commands: Commands,
    q: BoneQuery,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    rigs: Query<(), With<CharacterRig>>,
) {
    for (entity, name, tf) in &q {
        let role = match name.as_str() {
            "Hips" => Some(BoneRole::Hips),
            "Torso" => Some(BoneRole::Torso),
            "Head" => Some(BoneRole::Head),
            "UpperArm.L" => Some(BoneRole::UpperArmL),
            "UpperArm.R" => Some(BoneRole::UpperArmR),
            "LowerArm.L" => Some(BoneRole::LowerArmL),
            "LowerArm.R" => Some(BoneRole::LowerArmR),
            "UpperLeg.L" => Some(BoneRole::UpperLegL),
            "UpperLeg.R" => Some(BoneRole::UpperLegR),
            "LowerLeg.L" => Some(BoneRole::LowerLegL),
            "LowerLeg.R" => Some(BoneRole::LowerLegR),
            _ => None,
        };
        let Some(role) = role else {
            continue;
        };

        // Telusuri ke atas untuk menemukan `CharacterRig` dan akumulasi rotasi relatif ke ruang karakter
        let mut cur = entity;
        let mut acc_rot = tf.rotation;
        let mut found_rig = None;
        while let Ok(child_of) = parents.get(cur) {
            let p = child_of.parent();
            if rigs.get(p).is_ok() {
                found_rig = Some(p);
                break;
            }
            if let Ok(ptf) = transforms.get(p) {
                acc_rot = ptf.rotation * acc_rot;
            }
            cur = p;
        }
        if let Some(rig_root) = found_rig {
            commands.entity(entity).insert((
                RigBone {
                    rig_root,
                    role,
                    rest_pos: tf.translation,
                    rest_rot: tf.rotation,
                    char_rest: acc_rot,
                    char_rest_inv: acc_rot.inverse(),
                },
                BoneScanned,
            ));
        }
    }
}

/// Animasikan seluruh tulang pemain & NPC manusia secara alami dalam ruang karakter (bebas T-pose & bebas patah).
pub fn animate_human_bones(
    time: Res<Time>,
    player_q: Query<&Player>,
    rigs_q: Query<&CharacterRig>,
    mut bones_q: Query<(&mut Transform, &RigBone)>,
) {
    let t = time.elapsed_secs();
    let player_state = player_q
        .single()
        .ok()
        .map(|p| (p.move_blend, p.sprint_blend, p.walk_phase));

    for (mut tf, bone) in &mut bones_q {
        let Ok(rig) = rigs_q.get(bone.rig_root) else {
            continue;
        };
        let (blend, sprint, phase) = if rig.is_player {
            player_state.unwrap_or((0.0, 0.0, t * 7.5))
        } else if rig.speed_factor > 0.05 {
            (
                1.0,
                0.0,
                t * 6.2 * rig.speed_factor.clamp(0.7, 1.5) + rig.phase_offset,
            )
        } else {
            (0.0, 0.0, t * 1.8 + rig.phase_offset)
        };

        let s = phase.sin();
        let c = phase.cos();
        let leg_amp = (0.48 + sprint * 0.22) * blend;
        let arm_amp = (0.42 + sprint * 0.26) * blend;
        let breathe = (t * 2.1 + rig.phase_offset).sin();

        // Ubah sudut sumbu karakter (X = ayun depan/belakang, Z = turunkan lengan dari T-pose!)
        let world_delta = match bone.role {
            BoneRole::Hips => {
                let bob = (s.abs() * 0.00028 * blend) + (breathe * 0.00004 * (1.0 - blend));
                tf.translation = bone.rest_pos + Vec3::new(0.0, bob, 0.0);
                Quat::from_rotation_y(s * 0.06 * blend)
            }
            BoneRole::Torso => {
                Quat::from_rotation_x(0.06 * blend + 0.08 * sprint + breathe * 0.015)
                    * Quat::from_rotation_y(-s * 0.07 * blend)
            }
            BoneRole::Head => {
                Quat::from_rotation_y((t * 0.7 + rig.phase_offset).sin() * 0.08 * (1.0 - blend))
                    * Quat::from_rotation_x(-breathe * 0.02)
            }
            BoneRole::UpperArmL => {
                // Tanda +Z menurunkan lengan kiri ke samping tubuh (tanda -Z mengangkatnya ke atas!)
                Quat::from_rotation_z(1.36) * Quat::from_rotation_x(-s * arm_amp)
            }
            BoneRole::UpperArmR => {
                Quat::from_rotation_z(-1.36) * Quat::from_rotation_x(s * arm_amp)
            }
            BoneRole::LowerArmL => {
                let bend = 0.14 + (0.28 + sprint * 0.35) * blend + (-s).max(0.0) * 0.22 * blend;
                Quat::from_rotation_x(-bend)
            }
            BoneRole::LowerArmR => {
                let bend = 0.14 + (0.28 + sprint * 0.35) * blend + s.max(0.0) * 0.22 * blend;
                Quat::from_rotation_x(-bend)
            }
            BoneRole::UpperLegL => Quat::from_rotation_x(s * leg_amp),
            BoneRole::UpperLegR => Quat::from_rotation_x(-s * leg_amp),
            BoneRole::LowerLegL => {
                let knee = ((-c).max(0.0) * 0.62 + 0.06) * blend;
                Quat::from_rotation_x(-knee)
            }
            BoneRole::LowerLegR => {
                let knee = (c.max(0.0) * 0.62 + 0.06) * blend;
                Quat::from_rotation_x(-knee)
            }
        };

        let delta_local = bone.char_rest_inv * world_delta * bone.char_rest;
        tf.rotation = delta_local * bone.rest_rot;
    }
}

type CamFilter = (With<Camera3d>, Without<Player>);
type NpcFilter = (
    With<WalkingNpc>,
    Without<RoadVehicle>,
    Without<ObjectiveBeacon>,
    Without<WorkplaceMarker>,
);
type BeaconFilter = (
    With<ObjectiveBeacon>,
    Without<RoadVehicle>,
    Without<WalkingNpc>,
    Without<WorkplaceMarker>,
);
type WorkplaceFilter = (
    With<WorkplaceMarker>,
    Without<RoadVehicle>,
    Without<WalkingNpc>,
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
    mut player_q: Query<(&mut Transform, &mut NearbyInteract, &mut Player)>,
    mut cam_q: Query<(&mut Transform, &mut FollowCamera), CamFilter>,
) {
    let dt = time.delta_secs();
    session.tick_clock(dt);

    let Ok((mut player_tf, mut nearby, mut player)) = player_q.single_mut() else {
        return;
    };
    let Ok((mut cam_tf, mut cam)) = cam_q.single_mut() else {
        return;
    };

    if player_tf.translation.xz().distance(session.player_pos) > 3.5 {
        player_tf.translation.x = session.player_pos.x;
        player_tf.translation.z = session.player_pos.y;
    }

    let mut is_moving = false;
    let mut is_sprinting = false;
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
        cam.pitch = (cam.pitch + delta.y * 0.0028).clamp(-0.08, 1.15);

        for ev in mouse_wheel.read() {
            let step = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.85,
                MouseScrollUnit::Pixel => ev.y * 0.02,
            };
            cam.distance = (cam.distance - step).clamp(3.8, 22.0);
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
            is_sprinting = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let move_speed = if is_sprinting { 9.2 } else { 5.4 };
            let n = dir.normalize();
            let (min_x, max_x, min_z, max_z) = session.world.world_bounds();
            let mut next_x = player_tf.translation.x + n.x * move_speed * dt;
            let mut next_z = player_tf.translation.z + n.z * move_speed * dt;

            for _ in 0..2 {
                for b in &colliders.boxes {
                    b.push_circle_out(&mut next_x, &mut next_z, PLAYER_RADIUS);
                }
            }
            player_tf.translation.x = next_x.clamp(min_x + 4.0, max_x - 4.0);
            player_tf.translation.z = next_z.clamp(min_z + 4.0, max_z - 4.0);

            let target_yaw = (-n.x).atan2(-n.z);
            player_tf.rotation = player_tf
                .rotation
                .slerp(Quat::from_rotation_y(target_yaw), (dt * 12.0).min(1.0));
            session.player_yaw = target_yaw;
        }
    } else {
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    }

    let blend_rate = (dt * 10.0).min(1.0);
    let target_move = if is_moving { 1.0 } else { 0.0 };
    let target_sprint = if is_sprinting { 1.0 } else { 0.0 };
    player.move_blend += (target_move - player.move_blend) * blend_rate;
    player.sprint_blend += (target_sprint - player.sprint_blend) * blend_rate;
    if player.move_blend > 0.05 {
        player.walk_phase += dt * (7.2 + player.sprint_blend * 4.4);
    }

    session.player_pos = Vec2::new(player_tf.translation.x, player_tf.translation.z);
    nearby.0 = session
        .interaction_near(session.player_pos)
        .map(|(k, l, _)| (k, l));

    let target = player_tf.translation + Vec3::new(0.0, 1.45, 0.0);
    let desired_offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos() * cam.distance,
        cam.pitch.sin() * cam.distance + 0.45,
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
    mut npcs: Query<(&mut Transform, &mut WalkingNpc), NpcFilter>,
    mut beacons: Query<&mut Transform, BeaconFilter>,
    mut workplaces: Query<&mut Transform, WorkplaceFilter>,
    mut sirens: Query<&mut MeshMaterial3d<StandardMaterial>, With<SirenLight>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    for (mut tf, mut v) in &mut vehicles {
        let v = &mut *v;
        let (pos, dir) = advance_polyline(
            &v.points,
            &mut v.seg_idx,
            &mut v.seg_t,
            &mut v.forward_dir,
            v.speed,
            v.lane_offset,
            dt,
        );
        tf.translation.x = pos.x;
        tf.translation.z = pos.y;
        let yaw = (-dir.y).atan2(dir.x);
        tf.rotation = tf
            .rotation
            .slerp(Quat::from_rotation_y(yaw), (dt * 10.0).min(1.0));
    }

    for (mut tf, mut n) in &mut npcs {
        let n = &mut *n;
        let (pos, dir) = advance_polyline(
            &n.points,
            &mut n.seg_idx,
            &mut n.seg_t,
            &mut n.forward_dir,
            n.speed,
            n.sidewalk_offset,
            dt,
        );
        tf.translation.x = pos.x;
        tf.translation.z = pos.y;
        let yaw = (-dir.x).atan2(-dir.y);
        tf.rotation = tf
            .rotation
            .slerp(Quat::from_rotation_y(yaw), (dt * 8.0).min(1.0));
    }

    let (wp, _) = session.current_workplace();
    if let Ok(mut wtf) = workplaces.single_mut() {
        wtf.translation = Vec3::new(wp.x, 0.14 + (t * 2.5).sin() * 0.03, wp.y);
    }

    let obj = session.current_objective();
    if let Ok(mut btf) = beacons.single_mut() {
        if let Some(pos) = obj.target_pos {
            btf.translation = Vec3::new(pos.x, 5.4 + (t * 3.0).sin() * 0.45, pos.y);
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

fn advance_polyline(
    points: &[Vec2],
    seg_idx: &mut usize,
    seg_t: &mut f32,
    forward_dir: &mut f32,
    speed: f32,
    offset: f32,
    dt: f32,
) -> (Vec2, Vec2) {
    if points.len() < 2 {
        return (points.first().copied().unwrap_or(Vec2::ZERO), Vec2::X);
    }
    let max_seg = points.len() - 2;
    let idx = (*seg_idx).min(max_seg);
    let seg_len = points[idx].distance(points[idx + 1]).max(0.1);
    *seg_t += (speed * dt / seg_len) * *forward_dir;

    if *seg_t > 1.0 {
        if *seg_idx < max_seg {
            *seg_idx += 1;
            *seg_t -= 1.0;
        } else {
            *forward_dir = -1.0;
            *seg_t = 1.0;
        }
    } else if *seg_t < 0.0 {
        if *seg_idx > 0 {
            *seg_idx -= 1;
            *seg_t += 1.0;
        } else {
            *forward_dir = 1.0;
            *seg_t = 0.0;
        }
    }

    let cur = (*seg_idx).min(max_seg);
    let p0 = points[cur];
    let p1 = points[cur + 1];
    let dir = ((p1 - p0) * *forward_dir).normalize_or(Vec2::X);
    let perp = Vec2::new(-dir.y, dir.x);
    let pos = p0.lerp(p1, (*seg_t).clamp(0.0, 1.0)) + perp * offset;
    (pos, dir)
}

/// Siklus pencahayaan tropis alami (pagi cerah -> siang -> senja -> malam).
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
        (
            Color::srgb(0.68, 0.82, 0.94),
            Color::srgb(1.0, 0.96, 0.88),
            28_000.0,
            760.0,
            0.15,
        )
    } else if h < 15.5 {
        (
            Color::srgb(0.58, 0.78, 0.95),
            Color::srgb(1.0, 0.98, 0.92),
            34_000.0,
            900.0,
            0.0,
        )
    } else if h < 18.8 {
        (
            Color::srgb(0.86, 0.64, 0.48),
            Color::srgb(1.0, 0.76, 0.48),
            16_000.0,
            480.0,
            0.9,
        )
    } else {
        (
            Color::srgb(0.14, 0.18, 0.30),
            Color::srgb(0.62, 0.72, 0.92),
            4_500.0,
            280.0,
            2.1,
        )
    };

    clear.0 = sky;
    ambient.brightness = amb_lux;
    if let Ok((mut sun, mut tf)) = sun_q.single_mut() {
        sun.illuminance = sun_lux;
        sun.color = sun_col;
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
