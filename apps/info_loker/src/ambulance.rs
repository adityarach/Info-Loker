//! Sistem visual pasien ambulans (naik/turun nyata!) & penumpang halte angkot yang melambai + masuk.
use crate::anims::{AnimClip, CharAnimState};
use crate::district::{AMB_BAY_POS, ANGKOT_STOPS, KLINIK_POS, ground_height};
use crate::motion::{angle, direction};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession};
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

#[derive(Component)]
pub struct PatientNpc;

#[derive(Component)]
pub struct PatientRing;

#[derive(Component)]
pub struct ClinicDropRing;

#[derive(Component)]
pub struct AngkotPaxNpc;

pub fn setup_ambulance_and_pax(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 1. Pasien ambulans nyata (ibu_hijab / warga) + ring merah-putih terang di titik jemput!
    commands
        .spawn((
            PatientNpc,
            CharAnimState::new("ibu_hijab", AnimClip::Wave),
            Transform::from_xyz(-28.5, ground_height(-28.5, 6.2), 6.2),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                WorldAssetRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("models/kota/ibu_hijab_anim.glb")),
                ),
                Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
        });

    let ring_mesh = meshes.add(Annulus::new(0.85, 1.18));
    let pickup_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.96, 0.22, 0.22, 0.90),
        emissive: LinearRgba::new(1.8, 0.24, 0.24, 1.0),
        cull_mode: None,
        ..default()
    });
    let drop_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.92, 0.56, 0.85),
        emissive: LinearRgba::new(0.18, 1.35, 0.72, 1.0),
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        PatientRing,
        Mesh3d(ring_mesh.clone()),
        MeshMaterial3d(pickup_mat),
        Transform::from_xyz(-28.5, ground_height(-28.5, 6.2) + 0.03, 6.2)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        Visibility::Visible,
    ));
    commands.spawn((
        ClinicDropRing,
        Mesh3d(ring_mesh),
        MeshMaterial3d(drop_mat),
        Transform::from_xyz(AMB_BAY_POS.x, ground_height(AMB_BAY_POS.x, AMB_BAY_POS.y) + 0.03, AMB_BAY_POS.y)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        Visibility::Visible,
    ));

    // 2. Penumpang nyata yang menunggu & melambai di halte angkot aktif!
    commands
        .spawn((
            AngkotPaxNpc,
            CharAnimState::new("bapak_peci", AnimClip::Wave),
            Transform::from_xyz(ANGKOT_STOPS[1].0.x, ground_height(ANGKOT_STOPS[1].0.x, ANGKOT_STOPS[1].0.y), ANGKOT_STOPS[1].0.y),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                WorldAssetRoot(
                    asset_server.load(
                        GltfAssetLabel::Scene(0).from_asset("models/kota/bapak_peci_anim.glb"),
                    ),
                ),
                Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_ambulance_and_pax(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut sfx: ResMut<SfxQueue>,
    mut patient_q: Query<
        (&mut Transform, &mut Visibility, &mut CharAnimState),
        (With<PatientNpc>, Without<AngkotPaxNpc>, Without<PatientRing>, Without<ClinicDropRing>),
    >,
    mut ring_q: Query<
        (&mut Transform, &mut Visibility),
        (With<PatientRing>, Without<PatientNpc>, Without<ClinicDropRing>, Without<AngkotPaxNpc>),
    >,
    mut drop_q: Query<
        (&mut Transform, &mut Visibility),
        (With<ClinicDropRing>, Without<PatientNpc>, Without<PatientRing>, Without<AngkotPaxNpc>),
    >,
    mut pax_q: Query<
        (&mut Transform, &mut Visibility, &mut CharAnimState),
        (With<AngkotPaxNpc>, Without<PatientNpc>, Without<PatientRing>, Without<ClinicDropRing>),
    >,
) {
    let dt = time.delta_secs().min(0.08);
    let t = time.elapsed_secs();
    let is_amb_active = session.run.job_id == "supir_ambulans" || session.driving_ambulans;
    let is_angkot_active = session.is_angkot_job() || session.driving_angkot;

    // Posisi pintu belakang ambulans (arah berlawanan dari hidung kendaraan)
    let rear_door = session.amb_pos - direction(session.amb_yaw) * 2.55;
    let clinic_door = KLINIK_POS + Vec2::new(0.0, 4.6);

    if session.phase == GamePhase::Playing && session.driving_ambulans {
        match session.amb_patient_phase {
            0 => {
                // Menunggu jemput di titik panggilan — saat ambulans berhenti dekat, pasien mulai berjalan naik!
                if session.amb_pos.distance(session.amb_call_pos) <= 6.8
                    && session.amb_speed.abs() < 4.5
                {
                    session.amb_patient_phase = 1;
                    session.amb_patient_timer = 0.0;
                    session.toast = "Pasien berjalan naik ke pintu belakang ambulans...".into();
                    sfx.0.push(SfxKind::Notif);
                }
            }
            1 => {
                // Animasi pasien berjalan nyata dari trotoar -> pintu belakang ambulans (1.8 detik)
                session.amb_patient_timer += dt;
                if session.amb_patient_timer >= 1.8 {
                    session.amb_patient_phase = 2;
                    session.amb_has_patient = true;
                    session.amb_patient_timer = 0.0;
                    session.persist_save();
                    session.toast = "Pasien sudah di dalam! Antar ke Klinik Harapan (jalur kiri)!".into();
                    sfx.0.push(SfxKind::Siren);
                }
            }
            2 => {
                // Dalam perjalanan — saat tiba & berhenti di bay Klinik Harapan, pasien mulai turun!
                if session.amb_pos.distance(AMB_BAY_POS) <= 7.0 && session.amb_speed.abs() < 4.5 {
                    session.amb_patient_phase = 3;
                    session.amb_patient_timer = 0.0;
                    session.toast = "Pasien turun & berjalan masuk ke Klinik Harapan...".into();
                    sfx.0.push(SfxKind::Notif);
                }
            }
            _ => {
                // Animasi pasien turun nyata dari pintu belakang ambulans -> pintu klinik (2.0 detik)
                session.amb_patient_timer += dt;
                if session.amb_patient_timer >= 2.0 {
                    session.complete_ambulans_delivery();
                    sfx.0.push(SfxKind::Cash);
                }
            }
        }
    }

    // Update visual PatientNpc
    if let Ok((mut tf, mut vis, mut anim)) = patient_q.single_mut() {
        if !is_amb_active {
            *vis = Visibility::Hidden;
        } else {
            match session.amb_patient_phase {
                0 => {
                    *vis = Visibility::Visible;
                    let p = session.amb_call_pos;
                    tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
                    let look = if p.y > 0.0 { Vec2::NEG_Y } else { Vec2::Y };
                    tf.rotation = Quat::from_rotation_y(angle(look));
                    anim.set_locomotion(AnimClip::Wave);
                }
                1 => {
                    *vis = Visibility::Visible;
                    let u = (session.amb_patient_timer / 1.8).clamp(0.0, 1.0);
                    let p = session.amb_call_pos.lerp(rear_door, u);
                    tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
                    tf.rotation = Quat::from_rotation_y(angle(rear_door - session.amb_call_pos));
                    anim.stride_filtered(1.4, dt);
                }
                2 => {
                    *vis = Visibility::Hidden;
                }
                _ => {
                    *vis = Visibility::Visible;
                    let u = (session.amb_patient_timer / 2.0).clamp(0.0, 1.0);
                    let p = rear_door.lerp(clinic_door, u);
                    tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
                    tf.rotation = Quat::from_rotation_y(angle(clinic_door - rear_door));
                    anim.stride_filtered(1.4, dt);
                }
            }
        }
    }

    // Pulse ring panggilan & ring Klinik Harapan
    if let Ok((mut tf, mut vis)) = ring_q.single_mut() {
        let show = is_amb_active && session.amb_patient_phase <= 1;
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let p = session.amb_call_pos;
        let pulse = 1.0 + (t * 4.5).sin() * 0.14;
        tf.translation = Vec3::new(p.x, ground_height(p.x, p.y) + 0.03, p.y);
        tf.scale = Vec3::splat(pulse);
    }
    if let Ok((mut tf, mut vis)) = drop_q.single_mut() {
        let show = is_amb_active && session.amb_patient_phase >= 2;
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let pulse = 1.0 + (t * 4.5).sin() * 0.14;
        tf.translation = Vec3::new(
            AMB_BAY_POS.x,
            ground_height(AMB_BAY_POS.x, AMB_BAY_POS.y) + 0.03,
            AMB_BAY_POS.y,
        );
        tf.scale = Vec3::splat(pulse);
    }

    // Penumpang halte angkot aktif melambai di sisi jalur yang benar!
    if let Ok((mut tf, mut vis, mut anim)) = pax_q.single_mut() {
        if !is_angkot_active {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Visible;
            let (stop_pos, _) = ANGKOT_STOPS[session.angkot_target_stop];
            tf.translation = Vec3::new(stop_pos.x, ground_height(stop_pos.x, stop_pos.y), stop_pos.y);
            let look = if stop_pos.y > 0.0 {
                Vec2::NEG_Y
            } else {
                Vec2::Y
            };
            tf.rotation = Quat::from_rotation_y(angle(look));
            anim.set_locomotion(AnimClip::Wave);
        }
    }
}
