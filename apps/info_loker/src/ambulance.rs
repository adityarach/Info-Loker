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
            crate::motion::Body::Person,
            CharAnimState::new("ibu_hijab", AnimClip::Wave),
            Transform::from_xyz(-28.5, ground_height(-28.5, 6.2), 6.2),
            Visibility::Hidden,
        ))
        .with_children(|r| {
            r.spawn((
                WorldAssetRoot(
                    asset_server.load(
                        GltfAssetLabel::Scene(0).from_asset("models/kota/ibu_hijab_anim.glb"),
                    ),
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
        Transform::from_xyz(
            AMB_BAY_POS.x,
            ground_height(AMB_BAY_POS.x, AMB_BAY_POS.y) + 0.03,
            AMB_BAY_POS.y,
        )
        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        Visibility::Visible,
    ));

    // 2. Penumpang nyata yang menunggu & melambai di halte angkot aktif!
    commands
        .spawn((
            AngkotPaxNpc,
            crate::motion::Body::Person,
            CharAnimState::new("bapak_peci", AnimClip::Wave),
            Transform::from_xyz(
                ANGKOT_STOPS[1].0.x,
                ground_height(ANGKOT_STOPS[1].0.x, ANGKOT_STOPS[1].0.y),
                ANGKOT_STOPS[1].0.y,
            ),
            Visibility::Hidden,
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
        (
            With<PatientNpc>,
            Without<AngkotPaxNpc>,
            Without<PatientRing>,
            Without<ClinicDropRing>,
        ),
    >,
    mut ring_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PatientRing>,
            Without<PatientNpc>,
            Without<ClinicDropRing>,
            Without<AngkotPaxNpc>,
        ),
    >,
    mut drop_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<ClinicDropRing>,
            Without<PatientNpc>,
            Without<PatientRing>,
            Without<AngkotPaxNpc>,
        ),
    >,
    mut pax_q: Query<
        (&mut Transform, &mut Visibility, &mut CharAnimState),
        (
            With<AngkotPaxNpc>,
            Without<PatientNpc>,
            Without<PatientRing>,
            Without<ClinicDropRing>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.08);
    let t = time.elapsed_secs();
    // The vehicle is braked for the entire transfer. Route around the bumper
    // before approaching the rear hatch instead of crossing the van diagonally.
    let rear_door = session.amb_pos - direction(session.amb_yaw) * 2.62;
    let clinic_door = KLINIK_POS + Vec2::new(0.0, 4.6);
    let pickup = Walk::new(session.amb_call_pos, rear_door, false);
    let dropoff = Walk::new(clinic_door, rear_door, true);
    let stop = ANGKOT_STOPS[session.angkot_target_stop].0;
    let nose = direction(session.angkot_yaw);
    let door = session.angkot_pos + Vec2::new(nose.y, -nose.x) * 1.06 + nose * 0.38;
    let boarding = Walk::side(stop, door);

    if session.phase == GamePhase::Playing {
        advance(
            &mut session,
            dt,
            &mut sfx,
            pickup.duration(),
            dropoff.duration(),
            boarding.duration(),
        );
    }
    let is_amb_active = session.run.job_id == "supir_ambulans" && session.amb_calls_done == 0;
    let is_angkot_active = session.is_angkot_job() && session.angkot_stops_today < 3;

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
                    pickup.animate(&mut tf, &mut anim, session.amb_patient_timer, dt);
                }
                2 => {
                    *vis = Visibility::Hidden;
                }
                _ => {
                    *vis = Visibility::Visible;
                    dropoff.animate(&mut tf, &mut anim, session.amb_patient_timer, dt);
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
        } else if session.boarding_time > 0. {
            *vis = Visibility::Visible;
            boarding.animate(&mut tf, &mut anim, session.boarding_time, dt);
        } else {
            *vis = Visibility::Visible;
            let (stop_pos, _) = ANGKOT_STOPS[session.angkot_target_stop];
            tf.translation = Vec3::new(
                stop_pos.x,
                ground_height(stop_pos.x, stop_pos.y),
                stop_pos.y,
            );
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

struct Walk {
    start: Vec2,
    bend: Vec2,
    end: Vec2,
}

impl Walk {
    fn new(sidewalk: Vec2, door: Vec2, leaving: bool) -> Self {
        let bend = Vec2::new(door.x, sidewalk.y.signum() * 5.85);
        let (start, end) = if leaving {
            (door, sidewalk)
        } else {
            (sidewalk, door)
        };
        Self { start, bend, end }
    }

    fn side(start: Vec2, end: Vec2) -> Self {
        Self {
            start,
            bend: Vec2::new(end.x, start.y),
            end,
        }
    }

    fn duration(&self) -> f32 {
        (self.start.distance(self.bend) + self.end.distance(self.bend)) / 1.55 + 0.3
    }

    fn animate(&self, tf: &mut Transform, anim: &mut CharAnimState, time: f32, dt: f32) {
        let u = (time / self.duration()).clamp(0., 1.);
        let a = self.start.distance(self.bend);
        let b = self.bend.distance(self.end);
        let d = (a + b) * u;
        let approach = self.start.lerp(self.bend, (d / a.max(0.001)).min(1.));
        let p = approach.lerp(self.end, ((d - a) / b.max(0.001)).clamp(0., 1.));
        let dir = if d < a {
            self.bend - self.start
        } else {
            self.end - self.bend
        };
        let yaw = tf.rotation.to_euler(EulerRot::YXZ).0;
        tf.rotation = Quat::from_rotation_y(crate::motion::follow(yaw, angle(dir), 14., dt));
        let h = ground_height(p.x, p.y);
        let y = if (tf.translation.y - h).abs() < 0.3 {
            tf.translation.y.lerp(h, 1. - (-16. * dt).exp())
        } else {
            h
        };
        tf.translation = Vec3::new(p.x, y, p.y);
        anim.stride_filtered((a + b) / self.duration(), dt);
    }
}

pub(crate) fn advance(
    game: &mut GameSession,
    dt: f32,
    sfx: &mut SfxQueue,
    pickup: f32,
    dropoff: f32,
    boarding: f32,
) {
    use crate::transit::aligned;
    if game.driving_angkot && game.is_angkot_job() && game.angkot_stops_today < 3 {
        if game.boarding_time == 0. {
            if game.angkot_speed.abs() > 0.25
                || !aligned(game.angkot_pos, game.angkot_yaw, game.transport_goal())
            {
                return;
            }
            game.angkot_speed = 0.;
            game.toast = match game.angkot_stops_today {
                0 => "“Ke seberang klinik, Bang. Masih ada tempat?”",
                1 => "“Saya ikut sampai halte depan kos, ya.”",
                _ => "“Makasih, Bang. Ini ongkosnya.”",
            }
            .into();
            sfx.0.push(SfxKind::Notif);
        }
        game.boarding_time += dt;
        if game.boarding_time >= boarding {
            game.boarding_time = 0.;
            let fare = 5_000 + i64::from(game.angkot_passengers.min(4)) * 1_500;
            game.angkot_passengers += 1;
            game.angkot_target_stop = (game.angkot_target_stop + 1) % ANGKOT_STOPS.len();
            let next = if game.angkot_stops_today == 2 {
                "Shift selesai. Pulang ke kos."
            } else {
                ANGKOT_STOPS[game.angkot_target_stop].1
            };
            game.record_angkot_fare(
                fare,
                format!("Ongkos +Rp{} · {next}", crate::state::fmt_rp(fare)),
            );
            sfx.0.push(SfxKind::Cash);
        }
        return;
    }
    if !game.driving_ambulans || game.run.job_id != "supir_ambulans" || game.amb_calls_done > 0 {
        return;
    }
    match game.amb_patient_phase {
        0 | 2 => {
            if game.amb_speed.abs() > 0.25
                || !aligned(game.amb_pos, game.amb_yaw, game.transport_goal())
            {
                return;
            }
            game.amb_speed = 0.;
            game.amb_patient_phase += 1;
            game.amb_patient_timer = 0.;
            game.toast = if game.amb_has_patient {
                "Pasien turun menuju klinik."
            } else {
                "Pasien menuju pintu belakang."
            }
            .into();
            sfx.0.push(SfxKind::Notif);
        }
        1 => {
            game.amb_patient_timer += dt;
            if game.amb_patient_timer >= pickup {
                game.amb_patient_phase = 2;
                game.amb_has_patient = true;
                game.amb_patient_timer = 0.;
                game.toast = "Pasien sudah naik. Antar ke Klinik Harapan.".into();
                game.persist_save();
                sfx.0.push(SfxKind::Notif);
            }
        }
        _ => {
            game.amb_patient_timer += dt;
            if game.amb_patient_timer >= dropoff {
                game.complete_ambulans_delivery();
                sfx.0.push(SfxKind::Cash);
            }
        }
    }
}
