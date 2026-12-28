//! Sistem partikel & cuaca dinamis: hujan miring, percikan air, daun/debu tertiup angin, kilat petir & klakson macet.
use crate::district::ROAD_Y;
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, Weather};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component)]
pub struct RainDrop {
    pub offset: Vec3,
    pub speed: f32,
}

#[derive(Component)]
pub struct RainSplash {
    pub offset: Vec2,
    pub age: f32,
    pub life: f32,
}

#[derive(Component)]
pub struct WindLeaf {
    pub offset: Vec3,
    pub phase: f32,
    pub speed: f32,
}

#[derive(Resource)]
pub struct WeatherTimers {
    pub lightning_cd: f32,
    pub thunder_delay: Option<f32>,
    pub horn_cd: f32,
}

impl Default for WeatherTimers {
    fn default() -> Self {
        Self {
            lightning_cd: 4.5,
            thunder_delay: None,
            horn_cd: 7.0,
        }
    }
}

pub fn setup_weather_fx(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 1. 360 partikel garis hujan tipis transparan (mirip rain streak kamera film, bukan balok tebal!)
    let drop_mesh = meshes.add(Cuboid::new(0.0045, 1.15, 0.0045));
    let drop_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.76, 0.84, 0.94, 0.22),
        emissive: LinearRgba::new(0.10, 0.14, 0.20, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let mut seed = 0x51A7_1234_u32;
    for i in 0..360 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as f32 / 65535.0
        };
        let ox = (next() * 2.0 - 1.0) * 24.0;
        let oy = next() * 19.0;
        let oz = (next() * 2.0 - 1.0) * 24.0;
        let spd = 20.0 + next() * 9.0;
        commands.spawn((
            RainDrop {
                offset: Vec3::new(ox, oy, oz),
                speed: spd,
            },
            Mesh3d(drop_mesh.clone()),
            MeshMaterial3d(drop_mat.clone()),
            Transform::from_xyz(ox, oy, oz).with_rotation(Quat::from_rotation_z(0.18)),
            Visibility::Hidden,
        ));
        let _ = i;
    }

    // 2. 72 riak percikan hujan tipis & lembut di aspal/genangan
    let splash_mesh = meshes.add(Annulus::new(0.044, 0.056));
    let splash_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.78, 0.86, 0.96, 0.11),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for _ in 0..72 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as f32 / 65535.0
        };
        let ox = (next() * 2.0 - 1.0) * 18.0;
        let oz = (next() * 2.0 - 1.0) * 16.0;
        let life = 0.24 + next() * 0.20;
        commands.spawn((
            RainSplash {
                offset: Vec2::new(ox, oz),
                age: next() * life,
                life,
            },
            Mesh3d(splash_mesh.clone()),
            MeshMaterial3d(splash_mat.clone()),
            Transform::from_xyz(ox, ROAD_Y + 0.012, oz)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            Visibility::Hidden,
        ));
    }

    // 3. 24 partikel daun tropis halus tertiup angin (tersembunyi saat langit cerah tanpa angin kencang)
    let leaf_mesh = meshes.add(Cuboid::new(0.075, 0.008, 0.042));
    let leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.44, 0.18),
        perceptual_roughness: 0.92,
        ..default()
    });
    for i in 0..24 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as f32 / 65535.0
        };
        let ox = (next() * 2.0 - 1.0) * 24.0;
        let oy = 0.4 + next() * 3.8;
        let oz = (next() * 2.0 - 1.0) * 20.0;
        commands.spawn((
            WindLeaf {
                offset: Vec3::new(ox, oy, oz),
                phase: i as f32 * 0.65,
                speed: 2.2 + next() * 3.0,
            },
            Mesh3d(leaf_mesh.clone()),
            MeshMaterial3d(leaf_mat.clone()),
            Transform::from_xyz(ox, oy, oz),
            Visibility::Hidden,
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_weather_fx(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut timers: ResMut<WeatherTimers>,
    mut sfx: ResMut<SfxQueue>,
    mut spatial_sfx: ResMut<crate::sfx::SpatialSfxQueue>,
    cam_q: Query<
        &Transform,
        (
            With<Camera3d>,
            Without<RainDrop>,
            Without<RainSplash>,
            Without<WindLeaf>,
        ),
    >,
    mut drops_q: Query<
        (&mut RainDrop, &mut Transform, &mut Visibility),
        (Without<RainSplash>, Without<WindLeaf>),
    >,
    mut splash_q: Query<
        (&mut RainSplash, &mut Transform, &mut Visibility),
        (Without<RainDrop>, Without<WindLeaf>),
    >,
    mut leaf_q: Query<
        (&mut WindLeaf, &mut Transform, &mut Visibility),
        (Without<RainDrop>, Without<RainSplash>),
    >,
) {
    let dt = time.delta_secs().min(0.08);
    let t = time.elapsed_secs();

    // [F9] ganti cuaca live untuk menguji hujan, angin, petir & audio kondisional!
    if keys.just_pressed(KeyCode::F9) && session.phase == GamePhase::Playing {
        session.weather = session.weather.next();
        session.toast = format!("Cuaca berganti: {}", session.weather.label());
        timers.lightning_cd = 2.0;
    }

    let target_wind = match session.weather {
        Weather::Clear => 0.14,
        Weather::Overcast => 0.45,
        Weather::Rain => 0.68,
        Weather::Storm => 1.0,
    };
    session.wind_strength += (target_wind - session.wind_strength) * (dt * 2.5).min(1.0);
    session.lightning_flash = (session.lightning_flash - dt * 3.8).max(0.0);

    // Kilat & guntur kondisional (HANYA saat Storm!)
    if session.weather == Weather::Storm {
        timers.lightning_cd -= dt;
        if timers.lightning_cd <= 0.0 {
            session.lightning_flash = 1.0;
            timers.thunder_delay = Some(0.28 + ((t * 1.73).sin().abs() * 0.55));
            timers.lightning_cd = 6.5 + ((t * 0.91).cos().abs() * 8.5);
        }
    } else {
        timers.thunder_delay = None;
    }
    if let Some(d) = timers.thunder_delay.as_mut() {
        *d -= dt;
        if *d <= 0.0 {
            timers.thunder_delay = None;
            if matches!(session.phase, GamePhase::Playing | GamePhase::Opening) {
                let dist = 12.0 + (t * 7.13).sin().abs() * 48.0;
                let gain = crate::sfx::spatial_gain(dist, 22.0, 95.0).max(0.28);
                spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: SfxKind::Thunder,
                    gain,
                });
            }
        }
    }

    // Klakson lalu lintas kondisional saat macet — volume berdasarkan jarak ke jalan utama
    let _ = &mut sfx;
    if session.phase == GamePhase::Playing && session.active_district.profile().traffic_limit >= 6 {
        timers.horn_cd -= dt;
        if timers.horn_cd <= 0.0 {
            let macet_factor = session.active_district.profile().traffic_limit as f32;
            timers.horn_cd = (16.0 - macet_factor * 0.85).max(5.5) + ((t * 1.37).sin().abs() * 6.0);
            let road_d = session.player_pos.y.abs().min(session.player_pos.x.abs());
            let gain = crate::sfx::spatial_gain(road_d + 6.0, 8.0, 58.0) * 0.58;
            if gain > 0.02 {
                spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: if (t as u32).is_multiple_of(2) {
                        SfxKind::Horn
                    } else {
                        SfxKind::HornMotor
                    },
                    gain,
                });
            }
        }
    }

    let cam_pos = cam_q.single().map(|tf| tf.translation).unwrap_or(Vec3::new(
        session.player_pos.x,
        3.0,
        session.player_pos.y,
    ));
    let raining = matches!(session.weather, Weather::Rain | Weather::Storm);
    let storm = session.weather == Weather::Storm;
    let slant = if storm { 0.30 } else { 0.16 };

    // 1. Tetesan hujan mengikuti kamera
    for (mut d, mut tf, mut vis) in &mut drops_q {
        if !raining {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let mult = if storm { 1.35 } else { 1.0 };
        d.offset.y -= d.speed * mult * dt;
        d.offset.x += d.speed * slant * dt;
        if d.offset.y < -1.0 {
            d.offset.y += 19.0;
        }
        if d.offset.x > 26.0 {
            d.offset.x -= 52.0;
        }
        tf.translation = Vec3::new(
            cam_pos.x + d.offset.x,
            d.offset.y.max(0.1),
            cam_pos.z + d.offset.z,
        );
        tf.rotation = Quat::from_rotation_z(slant);
    }

    // 2. Percikan air di aspal
    for (mut sp, mut tf, mut vis) in &mut splash_q {
        if !raining {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        sp.age += dt;
        if sp.age >= sp.life {
            sp.age -= sp.life;
        }
        let u = (sp.age / sp.life).clamp(0.0, 1.0);
        let sc = (0.35 + u * if storm { 1.9 } else { 1.4 }) * (1.0 - (u * u * 0.55));
        tf.translation = Vec3::new(
            cam_pos.x + sp.offset.x,
            ROAD_Y + 0.012,
            cam_pos.z + sp.offset.y,
        );
        tf.scale = Vec3::splat(sc.max(0.05));
    }

    // 3. Daun melayang terbawa angin (muncul hanya saat berangin/mendung/hujan/badai, tidak melayang aneh di langit cerah!)
    let show_leaves = !matches!(session.weather, Weather::Clear) || session.wind_strength > 0.35;
    for (mut l, mut tf, mut vis) in &mut leaf_q {
        if !show_leaves {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let w = session.wind_strength.max(0.12);
        l.offset.x += l.speed * w * dt;
        l.offset.y += (t * 2.1 + l.phase).sin() * 0.45 * dt;
        l.offset.z += (t * 1.4 + l.phase * 1.7).cos() * 0.55 * w * dt;
        if l.offset.x > 24.0 {
            l.offset.x -= 48.0;
        }
        if l.offset.y < 0.3 {
            l.offset.y = 4.2;
        } else if l.offset.y > 4.6 {
            l.offset.y = 0.4;
        }
        tf.translation = Vec3::new(cam_pos.x + l.offset.x, l.offset.y, cam_pos.z + l.offset.z);
        tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            (t * 2.8 + l.phase) % TAU,
            (t * 3.4 + l.phase).sin() * 0.9,
            (t * 1.9 + l.phase).cos() * 0.6,
        );
    }
}
