//! Arsitektur fisik berbeda untuk tiap **4 distrik** Kota Gemah Ripah:
//! - `PasarManggaMuda`: tenda terpal pasar warna-warni, peti dagangan, gerobak kaki lima ekstra.
//! - `SimpangKemakmuran`: separator beton busway/tol, jembatan penyeberangan (JPO), menara kaca ekstra & kerucut jalan.
//! - `GangSempitHarapan`: gapura RT 04/RW 09, polisi tidur hitam-kuning, jemuran warga & bangku pos kamling.
//! - `ArteriMedikaJaya`: kanopi portico IGD 24 JAM merah-putih, bollard darurat & rambu apotek neon.
use crate::district::{ROAD_HALF_W, ROAD_Y, SIDEWALK_Y};
use crate::state::{DistrictId, GameSession};
use crate::world_view::{DistrictCrowd, DistrictHidden, DistrictTraffic};
use bevy::prelude::*;

#[derive(Component)]
pub struct DistrictThemeProp(pub DistrictId);

pub(crate) const TENTS: &[(f32, f32)] = &[
    (-16.5_f32, 9.2_f32),
    (-29.2, 9.2),
    (-38.8, 9.2),
    (15.2, -9.2),
    (20.5, -9.2),
    (24.0, -9.0),
    (41.8, 9.2),
    (46.0, 9.2),
];
const BRIDGE_X: f32 = -30.9;
const SEPARATORS: [f32; 6] = [-44., -32., -20., 22., 34., 46.];
const BOLLARDS: [f32; 4] = [28.5, 31.8, 43.8, 46.8];
/// Klaster menara perkantoran CBD Timur Laut (terpusat di kawasan komersial, tidak acak di kampung/bukit).
pub(crate) const TOWERS: [(f32, f32, f32, f32, f32); 3] = [
    (28., -112., 14., 12., 48.),
    (52., -116., 15., 12., 56.),
    (78., -112., 14., 12., 46.),
];

pub fn district_boxes(id: DistrictId) -> Vec<il_world::ColliderBox> {
    let mut boxes = crate::district::build_district_colliders();
    let mut add = |x, z, w, d, h| boxes.push(il_world::ColliderBox::from_center(x, z, w, d, h));
    let stop = crate::local::stop(id);
    add(stop.center.x, stop.center.y, 2.7, 1.83, 4.25);
    let flag = stop.flag();
    add(flag.x, flag.y, 0.16, 0.16, 3.95);
    let host = stop.vendor();
    add(host.x, host.y, 0.32, 0.32, 1.85);
    match id {
        DistrictId::PasarManggaMuda => {
            for &(x, z) in TENTS {
                add(x, z, 1.32, 0.31, 0.65);
                for dx in [-1.55, 1.55] {
                    for dz in [-1.05, 1.05] {
                        add(x + dx, z + dz, 0.06, 0.06, 2.4);
                    }
                }
            }
        }
        DistrictId::SimpangKemakmuran => {
            for z in [-6.8, 6.8] {
                add(BRIDGE_X, z, 0.55, 0.55, 6.4);
            }
            for x in SEPARATORS {
                add(x, 0., 1.3, 0.18, 0.68);
                add(x + 1.8, 0., 0.18, 0.18, 0.71);
            }
            for (x, z, w, d, h) in TOWERS {
                add(x, z, w * 0.5, d * 0.5, h);
            }
        }
        DistrictId::GangSempitHarapan => {
            for z in [-5.6, 5.6] {
                add(-32.5, z, 0.325, 0.325, 5.);
            }
        }
        DistrictId::ArteriMedikaJaya => {
            for x in [34., 42.] {
                add(x, -5.5, 0.18, 0.18, 4.4);
            }
            for x in BOLLARDS {
                add(x, -5.25, 0.11, 0.11, 0.97);
            }
        }
    }
    boxes
}

pub fn setup_district_themes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // === 1. PASAR MANGGA MUDA (Tenda pedagang terpal warna-warni + peti sayur/buah) ===
    let tent_mats = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.22, 0.18),
            perceptual_roughness: 0.85,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.46, 0.82),
            perceptual_roughness: 0.85,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.68, 0.14),
            perceptual_roughness: 0.85,
            ..default()
        }),
    ];
    let pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.40, 0.36),
        metallic: 0.5,
        perceptual_roughness: 0.6,
        ..default()
    });
    let crate_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.58, 0.38, 0.20),
        perceptual_roughness: 0.92,
        ..default()
    });
    let tent_roof = meshes.add(Cuboid::new(3.4, 0.14, 2.5));
    let tent_leg = meshes.add(Cylinder::new(0.055, 2.35));
    let crate_mesh = meshes.add(Cuboid::new(0.72, 0.52, 0.56));
    for (i, &(tx, tz)) in TENTS.iter().enumerate() {
        commands
            .spawn((
                DistrictThemeProp(DistrictId::PasarManggaMuda),
                Transform::from_xyz(tx, SIDEWALK_Y, tz),
                Visibility::Visible,
            ))
            .with_children(|r| {
                r.spawn((
                    Mesh3d(tent_roof.clone()),
                    MeshMaterial3d(tent_mats[i % 3].clone()),
                    Transform::from_xyz(0.0, 2.38, 0.0).with_rotation(Quat::from_rotation_x(0.09)),
                ));
                for (lx, lz) in [(-1.55, -1.05), (1.55, -1.05), (-1.55, 1.05), (1.55, 1.05)] {
                    r.spawn((
                        Mesh3d(tent_leg.clone()),
                        MeshMaterial3d(pole_mat.clone()),
                        Transform::from_xyz(lx, 1.18, lz),
                    ));
                }
                for cx in [-0.95_f32, 0.0, 0.95] {
                    r.spawn((
                        Mesh3d(crate_mesh.clone()),
                        MeshMaterial3d(crate_mat.clone()),
                        Transform::from_xyz(cx, 0.26, 0.0),
                    ));
                }
            });
    }

    // === 2. SIMPANG KEMAKMURAN (JPO penyeberangan tinggi + separator beton median + menara kaca dekat + cone) ===
    let conc_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.62, 0.60),
        perceptual_roughness: 0.90,
        ..default()
    });
    let glass_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.30, 0.44),
        emissive: LinearRgba::new(0.22, 0.28, 0.38, 1.0),
        metallic: 0.72,
        perceptual_roughness: 0.18,
        ..default()
    });
    let cone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.42, 0.08),
        emissive: LinearRgba::new(0.35, 0.12, 0.02, 1.0),
        perceptual_roughness: 0.6,
        ..default()
    });
    // Jembatan Penyeberangan Orang (JPO) melintas di atas koridor Simpang (dengan tiang kanopi utuh!).
    commands
        .spawn((
            DistrictThemeProp(DistrictId::SimpangKemakmuran),
            Transform::from_xyz(BRIDGE_X, 0.0, 0.0),
            Visibility::Hidden,
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.8, 0.45, ROAD_HALF_W * 2.0 + 4.4))),
                MeshMaterial3d(conc_mat.clone()),
                Transform::from_xyz(0.0, 6.2, 0.0),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.9, 1.05, ROAD_HALF_W * 2.0 + 4.4))),
                MeshMaterial3d(glass_mat.clone()),
                Transform::from_xyz(0.0, 6.95, 0.0),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.1, 0.22, ROAD_HALF_W * 2.0 + 4.8))),
                MeshMaterial3d(pole_mat.clone()),
                Transform::from_xyz(0.0, 8.95, 0.0),
            ));
            for px in [-1.25_f32, 1.25] {
                for pz in [-6.8_f32, -2.2, 2.2, 6.8] {
                    r.spawn((
                        Mesh3d(meshes.add(Cylinder::new(0.08, 2.6))),
                        MeshMaterial3d(pole_mat.clone()),
                        Transform::from_xyz(px, 7.65, pz),
                    ));
                }
            }
            for pz in [-6.8_f32, 6.8] {
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.1, 6.4, 1.1))),
                    MeshMaterial3d(conc_mat.clone()),
                    Transform::from_xyz(0.0, 3.2, pz),
                ));
            }
        });
    // Separator beton median jalan + traffic cones
    let sep_mesh = meshes.add(Cuboid::new(2.6, 0.62, 0.36));
    let cone_mesh = meshes.add(Cone::new(0.20, 0.65).mesh().resolution(10).build());
    for sx in SEPARATORS {
        commands.spawn((
            DistrictThemeProp(DistrictId::SimpangKemakmuran),
            Mesh3d(sep_mesh.clone()),
            MeshMaterial3d(conc_mat.clone()),
            Transform::from_xyz(sx, ROAD_Y + 0.31, 0.0),
            Visibility::Hidden,
        ));
        commands.spawn((
            DistrictThemeProp(DistrictId::SimpangKemakmuran),
            Mesh3d(cone_mesh.clone()),
            MeshMaterial3d(cone_mat.clone()),
            Transform::from_xyz(sx + 1.8, ROAD_Y + 0.32, 0.0),
            Visibility::Hidden,
        ));
    }
    // Menara kaca CBD tinggi di sisi Utara & Selatan koridor
    for (tx, tz, w, d, h) in TOWERS {
        commands.spawn((
            DistrictThemeProp(DistrictId::SimpangKemakmuran),
            Mesh3d(meshes.add(Cuboid::new(w, h, d))),
            MeshMaterial3d(glass_mat.clone()),
            Transform::from_xyz(tx, h * 0.5, tz),
            Visibility::Hidden,
        ));
    }

    // Gapura kampung merah-putih di pintu masuk jalan barat (polisi tidur parabolis aktif di district.rs/world_view.rs)
    let gapura_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.16, 0.16),
        perceptual_roughness: 0.78,
        ..default()
    });
    let gapura_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.94, 0.90),
        perceptual_roughness: 0.80,
        ..default()
    });
    // Gapura kampung merah-putih di pintu masuk jalan barat (bebas papan Info Loker!)
    commands
        .spawn((
            DistrictThemeProp(DistrictId::GangSempitHarapan),
            Transform::from_xyz(-32.5, 0.0, 0.0),
            Visibility::Hidden,
        ))
        .with_children(|r| {
            for pz in [-5.6_f32, 5.6] {
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.65, 5.0, 0.65))),
                    MeshMaterial3d(gapura_white.clone()),
                    Transform::from_xyz(0.0, 2.5, pz),
                ));
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.78, 0.65, 0.78))),
                    MeshMaterial3d(gapura_red.clone()),
                    Transform::from_xyz(0.0, 4.7, pz),
                ));
            }
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.85, 0.92, 12.2))),
                MeshMaterial3d(gapura_red.clone()),
                Transform::from_xyz(0.0, 5.15, 0.0),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.92, 0.30, 12.6))),
                MeshMaterial3d(gapura_white.clone()),
                Transform::from_xyz(0.0, 5.72, 0.0),
            ));
        });
    // Tali jemuran warna-warni bertiang bambu/kayu di tepi halaman kampung (bebas gapura -25.8 & pohon -35.5!)
    let cloth_mats = [
        materials.add(Color::srgb(0.92, 0.36, 0.42)),
        materials.add(Color::srgb(0.28, 0.68, 0.92)),
        materials.add(Color::srgb(0.96, 0.84, 0.24)),
        materials.add(Color::srgb(0.96, 0.96, 0.96)),
    ];
    let jemuran_pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.30, 0.18),
        perceptual_roughness: 0.88,
        ..default()
    });
    let jemuran_rope_mat = materials.add(Color::srgb(0.18, 0.17, 0.16));
    let cloth_mesh = meshes.add(Cuboid::new(0.64, 0.84, 0.05));
    commands
        .spawn((
            DistrictThemeProp(DistrictId::GangSempitHarapan),
            Transform::from_xyz(-30.6, SIDEWALK_Y, -9.65),
            Visibility::Hidden,
        ))
        .with_children(|r| {
            for px in [-2.05_f32, 2.05] {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.045, 2.55))),
                    MeshMaterial3d(jemuran_pole_mat.clone()),
                    Transform::from_xyz(px, 1.275, 0.0),
                ));
            }
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.015, 4.15))),
                MeshMaterial3d(jemuran_rope_mat),
                Transform::from_xyz(0.0, 2.42, 0.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ));
            for (i, lx) in [-1.38_f32, -0.46, 0.46, 1.38].into_iter().enumerate() {
                r.spawn((
                    Mesh3d(cloth_mesh.clone()),
                    MeshMaterial3d(cloth_mats[i % 4].clone()),
                    Transform::from_xyz(lx, 1.98, 0.0),
                ));
            }
        });

    // === 4. ARTERI MEDIKA JAYA (Portico IGD 24 JAM + bollard merah-putih + rambu medis neon) ===
    let med_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.14, 0.16),
        emissive: LinearRgba::new(0.65, 0.08, 0.09, 1.0),
        perceptual_roughness: 0.4,
        ..default()
    });
    let med_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.94, 0.96),
        emissive: LinearRgba::new(0.14, 0.16, 0.20, 1.0),
        perceptual_roughness: 0.45,
        ..default()
    });
    // Portico IGD besar menjulang di atas bay ambulans Klinik Harapan!
    commands
        .spawn((
            DistrictThemeProp(DistrictId::ArteriMedikaJaya),
            Transform::from_xyz(38.0, 0.0, -7.8),
            Visibility::Hidden,
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.8, 0.45, 5.2))),
                MeshMaterial3d(med_white.clone()),
                Transform::from_xyz(0.0, 4.45, 0.0),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.9, 0.55, 0.35))),
                MeshMaterial3d(med_red.clone()),
                Transform::from_xyz(0.0, 4.55, 2.55),
            ));
            // Palang merah menyala di atas kanopi IGD
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.6, 0.42, 0.26))),
                MeshMaterial3d(med_red.clone()),
                Transform::from_xyz(0.0, 5.45, 2.48),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.42, 1.6, 0.26))),
                MeshMaterial3d(med_red.clone()),
                Transform::from_xyz(0.0, 5.45, 2.48),
            ));
            for px in [-4.0_f32, 4.0] {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.18, 4.4))),
                    MeshMaterial3d(med_white.clone()),
                    Transform::from_xyz(px, 2.2, 2.3),
                ));
            }
        });
    // Bollard darurat merah menyala di tepi bay ambulans (bebas pilar kanopi 34.0 / 42.0!)
    let bollard_mesh = meshes.add(Cylinder::new(0.11, 0.85));
    for bx in BOLLARDS {
        commands.spawn((
            DistrictThemeProp(DistrictId::ArteriMedikaJaya),
            Mesh3d(bollard_mesh.clone()),
            MeshMaterial3d(med_red.clone()),
            Transform::from_xyz(bx, SIDEWALK_Y + 0.42, -5.25),
            Visibility::Hidden,
        ));
    }
}

#[allow(clippy::type_complexity)]
pub fn sync_district_themes(
    session: Res<GameSession>,
    mut previous: Local<Option<DistrictId>>,
    mut world: ResMut<crate::world_view::WorldColliders>,
    mut q: Query<(&DistrictThemeProp, &mut Visibility)>,
    mut actors: Query<
        (
            &mut DistrictHidden,
            &mut Visibility,
            Option<&DistrictCrowd>,
            Option<&DistrictTraffic>,
        ),
        Without<DistrictThemeProp>,
    >,
) {
    let cur = session.active_district;
    if *previous == Some(cur) {
        return;
    }
    *previous = Some(cur);
    world.boxes = district_boxes(cur);
    // Change visibility and participation in contacts in the same frame,
    // before player recovery, parking reservations, and walking decisions.
    let profile = cur.profile();
    for (mut hidden, mut vis, crowd, traffic) in &mut actors {
        hidden.0 = crowd.is_some_and(|c| c.min_tier > profile.crowd_tier)
            || traffic.is_some_and(|t| t.slot >= profile.traffic_limit);
        *vis = if hidden.0 {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for (p, mut vis) in &mut q {
        *vis = if p.0 == cur {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
