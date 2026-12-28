//! Geometri prosedural murni Rust (noise displacement terrain, rumput instanced, genangan air, kerucut sinar lampu).
use crate::district::{GROUND_Y, PARKING_MAX, PARKING_MIN, ROAD_HALF_W, ROAD_Y, SIDEWALK_OUTER};
use crate::state::{GameSession, Weather};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component)]
pub struct FoliageSway {
    pub phase: f32,
    pub base_rot: Quat,
}

#[derive(Component)]
pub struct WaterPuddle;

#[derive(Component)]
pub struct LampShaft;

#[derive(Resource)]
pub struct WaterPuddleMat(pub Handle<StandardMaterial>);

#[derive(Asset, TypePath, bevy::render::render_resource::AsBindGroup, Debug, Clone)]
pub struct ShaftMat {
    #[uniform(0)]
    pub color: Vec4,
}

impl Material for ShaftMat {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/shaft.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
}

#[derive(Resource)]
pub struct LampShaftMat(pub Handle<ShaftMat>);

fn hash2(x: i32, z: i32, seed: u32) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393) ^ z.wrapping_mul(668_265_263)) as u32 ^ seed;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n & 0xFFFF) as f32 / 65535.0
}

fn value_noise(x: f32, z: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let fx = x - x.floor();
    let fz = z - z.floor();
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uz = fz * fz * (3.0 - 2.0 * fz);
    let a = hash2(ix, iz, seed);
    let b = hash2(ix + 1, iz, seed);
    let c = hash2(ix, iz + 1, seed);
    let d = hash2(ix + 1, iz + 1, seed);
    (a * (1.0 - ux) + b * ux) * (1.0 - uz) + (c * (1.0 - ux) + d * ux) * uz
}

/// 4-octave fractal Brownian motion (noise displacement organik).
pub fn fbm2(x: f32, z: f32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    for o in 0..4u32 {
        sum += value_noise(x * freq, z * freq, seed.wrapping_add(o * 131)) * amp;
        freq *= 2.05;
        amp *= 0.48;
    }
    sum
}

/// Ketinggian terrain prosedural: datar di seluruh lembah kota (±225 m),
/// baru naik lembut menjadi kaki pegunungan jauh di luar wilayah permukiman.
pub fn terrain_height(x: f32, z: f32) -> f32 {
    let edge = x.abs().max(z.abs());
    let flat_city = ((edge - 225.0) / 76.0).clamp(0.0, 1.0);
    let road_mask = ((x.abs().min(z.abs()) - 24.0) / 34.0).clamp(0.0, 1.0);
    let mask = flat_city * flat_city * (3.0 - 2.0 * flat_city) * road_mask;
    if mask <= 0.0001 {
        return GROUND_Y;
    }
    let ridge = fbm2(x * 0.010, z * 0.010, 7331);
    let detail = fbm2(x * 0.036, z * 0.036, 919);
    GROUND_Y + mask * (ridge * 16.0 + detail * 3.5)
}

/// Mesh tanah 680×680 m dengan subdivisi 84×84 + vertex noise displacement + normal halus.
pub fn build_displaced_terrain() -> Mesh {
    let n = 84usize;
    let size = 680.0_f32;
    let half = size * 0.5;
    let step = size / n as f32;
    let mut pos = Vec::with_capacity((n + 1) * (n + 1));
    let mut uvs = Vec::with_capacity((n + 1) * (n + 1));
    let mut norms = Vec::with_capacity((n + 1) * (n + 1));
    let eps = 2.0;

    for j in 0..=n {
        let z = -half + j as f32 * step;
        for i in 0..=n {
            let x = -half + i as f32 * step;
            let y = terrain_height(x, z);
            pos.push([x, y, z]);
            uvs.push([x / 10.0, z / 10.0]);
            let hx = terrain_height(x + eps, z) - terrain_height(x - eps, z);
            let hz = terrain_height(x, z + eps) - terrain_height(x, z - eps);
            let nrm = Vec3::new(-hx, 2.0 * eps, -hz).normalize();
            norms.push(nrm.to_array());
        }
    }
    let stride = (n + 1) as u32;
    let mut indices = Vec::with_capacity(n * n * 6);
    for j in 0..n as u32 {
        for i in 0..n as u32 {
            let a = j * stride + i;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norms);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    let _ = mesh.generate_tangents();
    mesh
}

/// Rangkaian pegunungan vulkanik siluet Priangan berkabut di cakrawala jauh (255..365 m).
pub fn build_distant_ridge() -> Mesh {
    let segs = 112usize;
    let r_in = 255.0_f32;
    let r_out = 365.0_f32;
    let mut pos = Vec::with_capacity((segs + 1) * 2);
    let mut norms = Vec::with_capacity((segs + 1) * 2);
    let mut cols = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (sa, ca) = a.sin_cos();
        let n = fbm2(ca * 2.6 + 4.0, sa * 2.6 + 9.0, 2027);
        let peak = fbm2(ca * 5.2 - 3.0, sa * 5.2 + 1.5, 4099).powf(1.6);
        let h = 16.0 + n * 48.0 + peak * 28.0;
        pos.push([ca * r_in, -2.5, sa * r_in]);
        pos.push([ca * r_out, h, sa * r_out]);
        norms.push([0.0, 1.0, 0.0]);
        norms.push([-ca * 0.35, 0.92, -sa * 0.35]);
        // Warna atmosfer biru-hijau berkabut khas pegunungan Bandung/Bogor di kejauhan
        cols.push([0.22, 0.31, 0.29, 1.0]);
        cols.push([0.40, 0.50, 0.54, 1.0]);
    }
    for i in 0..segs as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 2, b + 1, b + 1, b + 2, b + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norms);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sky dome gradien vertikal (zenith -> horizon) agar langit tidak pernah datar.
pub fn build_sky_dome() -> Mesh {
    let rings = 16usize;
    let segs = 32usize;
    let radius = 390.0_f32;
    let mut pos = Vec::new();
    let mut norms = Vec::new();
    let mut cols = Vec::new();
    let mut indices = Vec::new();

    for r in 0..=rings {
        let v = r as f32 / rings as f32;
        let phi = (v * 1.32 - 0.32) * std::f32::consts::FRAC_PI_2;
        let y = phi.sin() * radius;
        let rr = phi.cos() * radius;
        for s in 0..=segs {
            let theta = (s as f32 / segs as f32) * TAU;
            let x = theta.cos() * rr;
            let z = theta.sin() * rr;
            pos.push([x, y, z]);
            norms.push([0.0, -1.0, 0.0]);
            // Color stores gradient weight in red/green/blue (multiplied by base_color in StandardMaterial).
            // Darker/cooler towards zenith, brighter warm haze at horizon.
            let t = v.powf(0.75);
            let cr = 1.0 - 0.42 * t;
            let cg = 1.0 - 0.28 * t;
            let cb = 1.0 - 0.06 * t;
            cols.push([cr, cg, cb, 1.0]);
        }
    }
    let stride = (segs + 1) as u32;
    for r in 0..rings as u32 {
        for s in 0..segs as u32 {
            let a = r * stride + s;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            // Inside-facing winding so dome is visible from within.
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norms);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Rumpun rumput prosedural (3 bilah silang melengkung untuk instancing/batching).
pub fn build_grass_tuft_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut norms = Vec::new();
    let mut cols = Vec::new();
    let mut indices = Vec::new();

    for k in 0..3 {
        let ang = k as f32 * (TAU / 3.0);
        let (sa, ca) = ang.sin_cos();
        let hw = 0.14_f32;
        let h = 0.28_f32 + (k as f32 * 0.04);
        let lean = 0.09_f32;
        let base = pos.len() as u32;
        pos.push([-ca * hw, 0.0, -sa * hw]);
        pos.push([ca * hw, 0.0, sa * hw]);
        pos.push([
            -ca * hw * 0.45 + sa * lean * 0.4,
            h * 0.55,
            -sa * hw * 0.45 - ca * lean * 0.4,
        ]);
        pos.push([
            ca * hw * 0.45 + sa * lean * 0.4,
            h * 0.55,
            sa * hw * 0.45 - ca * lean * 0.4,
        ]);
        pos.push([sa * lean, h, -ca * lean]);
        for _ in 0..2 {
            norms.push([0.0, 0.92, 0.38]);
            cols.push([0.11, 0.24, 0.09, 1.0]);
        }
        for _ in 2..4 {
            norms.push([0.0, 0.95, 0.30]);
            cols.push([0.17, 0.34, 0.12, 1.0]);
        }
        norms.push([0.0, 1.0, 0.0]);
        cols.push([0.23, 0.42, 0.15, 1.0]);
        indices.extend_from_slice(&[
            base,
            base + 1,
            base + 2,
            base + 1,
            base + 3,
            base + 2,
            base + 2,
            base + 3,
            base + 4,
            // Back side for double-sided blades.
            base,
            base + 2,
            base + 1,
            base + 1,
            base + 2,
            base + 3,
            base + 2,
            base + 4,
            base + 3,
        ]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norms);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Genangan air organik bertepi noise yang menerima bayangan nyata dari `DirectionalLight`.
pub fn build_water_puddle_mesh(radius: f32, seed: u32) -> Mesh {
    let segs = 22usize;
    let mut pos = Vec::with_capacity(segs + 1);
    let mut norms = Vec::with_capacity(segs + 1);
    let mut uvs = Vec::with_capacity(segs + 1);
    let mut indices = Vec::with_capacity(segs * 3);
    pos.push([0.0, 0.0, 0.0]);
    norms.push([0.0, 1.0, 0.0]);
    uvs.push([0.5, 0.5]);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * TAU;
        let wobble = 0.62 + 0.52 * fbm2(a.cos() * 1.8 + 2.0, a.sin() * 1.8 + 5.0, seed);
        let r = radius * wobble;
        pos.push([a.cos() * r * 1.45, 0.0, a.sin() * r * 0.72]);
        norms.push([0.0, 1.0, 0.0]);
        uvs.push([0.5 + a.cos() * 0.5, 0.5 + a.sin() * 0.5]);
    }
    for i in 0..segs as u32 {
        let next = if i + 1 < segs as u32 { i + 2 } else { 1 };
        indices.extend_from_slice(&[0, next, i + 1]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norms);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Spawn 180 rumpun rumput berbagi 1 mesh + 1 material (auto GPU-instancing Bevy 0.20.1).
pub fn spawn_instanced_foliage(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let tuft_mesh = meshes.add(build_grass_tuft_mesh());
    let tuft_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.98, 0.90),
        perceptual_roughness: 0.85,
        cull_mode: None,
        ..default()
    });
    let mut count = 0usize;
    let mut seed = 0x9E37_79B9_u32;
    let mut attempts = 0;
    while count < 180 && attempts < 1400 {
        attempts += 1;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let rx = (seed >> 16) as f32 / 65535.0;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let rz = (seed >> 16) as f32 / 65535.0;
        let x = (rx * 2.0 - 1.0) * 96.0;
        let z = (rz * 2.0 - 1.0) * 96.0;
        // Hindari jalan, trotoar, KOPDUS lot, dan tapak bangunan
        if x.abs() < SIDEWALK_OUTER + 1.0 || z.abs() < SIDEWALK_OUTER + 2.8 {
            continue;
        }
        if x > PARKING_MIN.x - 1.5
            && x < PARKING_MAX.x + 1.5
            && z > PARKING_MIN.y - 1.0
            && z < PARKING_MAX.y + 8.5
        {
            continue;
        }
        if crate::district::plots().any(|&[px, pz, w, d, _]| {
            (x - px).abs() < w * 0.65 + 0.9 && (z - pz).abs() < d * 0.65 + 0.9
        }) {
            continue;
        }
        if crate::district::VIADUCT_PIER_XS
            .iter()
            .any(|&px| (x - px).abs() < 2.2 && (z - crate::district::VIADUCT_Z).abs() < 2.2)
        {
            continue;
        }
        if !crate::district::lane_clearance(x, z, 0.8) {
            continue;
        }
        let p = Vec2::new(x, z);
        if crate::district::ground_height(x, z) > 0.
            || crate::state::ALL_DISTRICTS.iter().any(|&id| {
                let place = crate::local::stop(id);
                place.paved(p) || (p - place.center).abs().cmplt(Vec2::new(3.3, 2.45)).all()
            })
        {
            continue;
        }
        let y = terrain_height(x, z);
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sc = 0.72 + ((seed >> 16) as f32 / 65535.0) * 0.85;
        let yaw = ((seed >> 8) as f32 / 255.0) * TAU;
        let base_rot = Quat::from_rotation_y(yaw);
        commands.spawn((
            FoliageSway {
                phase: count as f32 * 0.37,
                base_rot,
            },
            Mesh3d(tuft_mesh.clone()),
            MeshMaterial3d(tuft_mat.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(base_rot)
                .with_scale(Vec3::new(sc, sc * 0.95, sc)),
        ));
        count += 1;
    }
}

/// Spawn 12 genangan air hujan yang menerima bayangan nyata & berkilau di bawah lampu/matahari.
pub fn spawn_water_puddles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.08, 0.13, 0.19, 0.42),
        metallic: 0.28,
        perceptual_roughness: 0.02,
        reflectance: 1.0,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.insert_resource(WaterPuddleMat(mat.clone()));

    for (i, &(x, z, r)) in [
        (-16.0_f32, -3.5_f32, 2.3_f32),
        (-28.0, 3.6, 2.6),
        (-6.0, 3.2, 1.9),
        (12.5, -3.4, 2.4),
        (26.0, -3.1, 2.1),
        (38.0, 3.5, 2.2),
        (-38.0, -3.3, 2.5),
        (4.0, -3.8, 1.8),
        (2.8, 19.5, 2.1),
        (-2.9, -18.5, 2.2),
        (18.0, 3.6, 2.0),
        (-46.0, 3.4, 2.3),
    ]
    .iter()
    .enumerate()
    {
        let mesh = meshes.add(build_water_puddle_mesh(r, 400 + i as u32 * 37));
        commands.spawn((
            WaterPuddle,
            Mesh3d(mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(x, ROAD_Y + 0.004, z),
            Visibility::Visible,
        ));
    }
}

/// Kerucut sinar lembut (Fresnel + vertical-fade volumetric shaft shader) di bawah lampu jalan.
pub fn spawn_lamp_shafts(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ShaftMat>,
) {
    let mat = materials.add(ShaftMat {
        color: Vec4::new(1.0, 0.78, 0.42, 0.0),
    });
    commands.insert_resource(LampShaftMat(mat.clone()));
    let cone = meshes.add(Cone::new(3.0, 5.8).mesh().resolution(24).build());
    for &px in &crate::district::POLES {
        commands.spawn((
            LampShaft,
            bevy::light::NotShadowCaster,
            Mesh3d(cone.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(px, 3.35, -ROAD_HALF_W + 0.9),
            Visibility::Hidden,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_foliage_and_puddles(
    time: Res<Time>,
    session: Res<GameSession>,
    water_mat: Option<Res<WaterPuddleMat>>,
    shaft_mat: Option<Res<LampShaftMat>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shafts: ResMut<Assets<ShaftMat>>,
    mut sway_q: Query<(&FoliageSway, &mut Transform)>,
    mut shaft_q: Query<&mut Visibility, With<LampShaft>>,
) {
    let t = time.elapsed_secs();
    let wind = session.wind_strength.max(0.10);
    for (s, mut tf) in &mut sway_q {
        let sway = (t * (1.2 + wind * 2.2) + s.phase).sin() * (0.04 + wind * 0.14);
        tf.rotation = s.base_rot * Quat::from_rotation_z(sway);
    }

    let wet = (session.active_district.profile().road_wetness * 0.72
        + match session.weather {
            Weather::Clear => 0.10,
            Weather::Overcast => 0.28,
            Weather::Rain => 0.72,
            Weather::Storm => 0.92,
        })
    .clamp(0.0, 0.95);
    if let Some(wm) = water_mat
        && let Some(mut mat) = materials.get_mut(&wm.0)
    {
        mat.base_color = Color::srgba(0.06, 0.10, 0.16, 0.14 + wet * 0.44);
        mat.perceptual_roughness = (0.08 - wet * 0.06).clamp(0.015, 0.09);
        mat.metallic = 0.22 + wet * 0.18;
    }

    let h = session.clock_h.rem_euclid(24.0);
    let lamp_on = h >= 17.2 || h < 6.1 || matches!(session.weather, Weather::Storm);
    let alpha = if !lamp_on {
        0.0
    } else if matches!(session.weather, Weather::Rain | Weather::Storm) {
        0.34
    } else {
        0.22
    };
    if let Some(sm) = shaft_mat
        && let Some(mut mat) = shafts.get_mut(&sm.0)
    {
        mat.color = Vec4::new(1.0, 0.78, 0.42, alpha);
    }
    for mut vis in &mut shaft_q {
        *vis = if lamp_on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
