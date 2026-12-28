//! Sistem visual pasien ambulans (naik/turun nyata!), penumpang angkot lengkap
//! (melambai di halte -> naik lewat pintu samping -> duduk terlihat di kabin -> turun bayar & bilang makasih -> jalan menjauh),
//! serta lapisan ucapan gelembung 3D natural warga kota.
use crate::anims::{AnimClip, CharAnimState};
use crate::district::{AMB_BAY_POS, ANGKOT_STOPS, KLINIK_POS, ground_height};
use crate::motion::{Body, angle, direction};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession};
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Component)]
pub struct PatientNpc;

#[derive(Component)]
pub struct PatientRing;

#[derive(Component)]
pub struct ClinicDropRing;

#[derive(Component)]
pub struct AngkotPaxNpc;

#[derive(Component)]
pub struct AngkotAlightNpc;

#[derive(Component)]
pub struct AngkotSeatedPax(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SpeechTone {
    #[default]
    Warm,
    Blue,
    Green,
}

#[derive(Clone, Debug, Default)]
pub struct SpeechBubbleSlot {
    pub active: bool,
    pub world_pos: Vec3,
    pub text: String,
    pub timer: f32,
    pub tone: SpeechTone,
}

/// 4 slot gelembung dialog 3D proyeksi dunia -> layar:
/// - Slot 0: Penumpang halte / naik angkot (biru)
/// - Slot 1: Penumpang turun angkot & ucapan terima kasih (hijau)
/// - Slot 2 & 3: Obrolan / aktivitas natural acak warga jalanan & warung (hangat)
#[derive(Resource, Default)]
pub struct LiveSpeechBubbles {
    pub slots: [SpeechBubbleSlot; 4],
}

impl LiveSpeechBubbles {
    pub fn set(&mut self, slot: usize, world_pos: Vec3, text: impl Into<String>, timer: f32, tone: SpeechTone) {
        if let Some(s) = self.slots.get_mut(slot) {
            s.active = true;
            s.world_pos = world_pos;
            s.text = text.into();
            s.timer = timer;
            s.tone = tone;
        }
    }

    pub fn clear(&mut self, slot: usize) {
        if let Some(s) = self.slots.get_mut(slot) {
            s.active = false;
            s.timer = 0.0;
        }
    }
}

/// Status animasi penumpang turun & berjalan menjauh setelah bayar ongkos angkot.
#[derive(Resource, Default)]
pub struct AngkotPaxState {
    pub alight_active: bool,
    pub alight_timer: f32,
    pub alight_door: Vec2,
    pub alight_curb: Vec2,
    pub alight_away: Vec2,
    pub alight_quote: String,
    pub hail_stop: Option<usize>,
    pub hail_quote: String,
    pub was_boarding: bool,
}

/// Bank ucapan acak alami penumpang saat melambai/naik angkot.
pub fn random_angkot_hail(rng: &mut il_core::Rng, next_stop_name: &str) -> String {
    let short = next_stop_name
        .strip_prefix("Halte ")
        .unwrap_or(next_stop_name);
    let idx = (rng.next_u64() as usize) % 10;
    match idx {
        0 => format!("Kiri Bang! Ikut sampai {short} ya!"),
        1 => format!("Bang, lewat {short} nggak? Masih ada tempat?"),
        2 => format!("Angkot! Naik dong Mas, turun depan {short}!"),
        3 => format!("Masih muat ya Bang? Saya ke {short}."),
        4 => "Ayo Bang, ke depan ya! Panas bener hari ini.".into(),
        5 => format!("Numpang sampai {short} ya Kang, buru-buru nih!"),
        6 => "Bang, kiri dulu! Saya naik ya, pelan-pelan.".into(),
        7 => format!("Ke arah {short} kan Bang? Ikut satu ya!"),
        8 => "Permisi Bang, masih kosong di belakang kan?".into(),
        _ => format!("Naik Bang! Nanti turunin deket {short} ya!"),
    }
}

/// Bank ucapan acak alami penumpang saat turun & membayar ongkos angkot ("makasih" natural!).
pub fn random_angkot_thanks(rng: &mut il_core::Rng) -> &'static str {
    const QUOTES: &[&str] = &[
        "Makasih ya Bang, uangnya pas!",
        "Suwun Mas, hati-hati di jalan!",
        "Nuhun Kang, ambil kembaliannya buat ngopi!",
        "Alhamdulillah nyampe, makasih banyak Bang!",
        "Kiri Bang! Makasih ya, lancar terus tarikannya!",
        "Makasih ya Pak Sopir, nyetirnya alus banget!",
        "Ini ongkosnya ya Bang, makasih banyak!",
        "Makasih Mas, sehat selalu & ramai penumpangnya!",
        "Pas ya Bang ongkosnya? Makasih, duluan ya!",
        "Matur nuwun Bang, semoga rezekinya lancar!",
        "Kiri depan sini Bang... makasih banyak ya!",
        "Makasih Bang, untung nggak kena macet lama!",
        "Nih Bang ongkosnya, makasih ya udah dianter!",
        "Siap, makasih Bang! Hati-hati ada Polantas di simpang!",
        "Makasih ya Kang, sampai ketemu besok pagi!",
        "Alhamdulillah tepat waktu, makasih banyak Bang!",
    ];
    let idx = (rng.next_u64() as usize) % QUOTES.len();
    QUOTES[idx]
}

/// Posisi bangku penumpang samping autentik di dalam kabin `angkot.glb`
/// (2 di bangku kanan menghadap ke kiri/pintu, 1 di bangku kiri belakang pintu).
const ANGKOT_SEAT_SLOTS: [(Vec3, f32); 3] = [
    (Vec3::new(0.45, 0.28, 0.34), FRAC_PI_2),
    (Vec3::new(0.45, 0.28, 1.14), FRAC_PI_2),
    (Vec3::new(-0.45, 0.28, 1.08), -FRAC_PI_2),
];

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
            Body::Person,
            CharAnimState::new("ibu_hijab", AnimClip::Wave),
            Transform::from_xyz(-28.5, ground_height(-28.5, 6.2), 6.2),
            Visibility::Hidden,
        ))
        .with_children(|r| {
            r.spawn((
                WorldAssetRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("models/kota/npc_ibu_hijab.glb")),
                ),
                Transform::from_rotation(Quat::from_rotation_y(PI)),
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
            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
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
        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        Visibility::Visible,
    ));

    // 2. Penumpang yang menunggu, melambai & berjalan naik lewat pintu samping angkot!
    commands
        .spawn((
            AngkotPaxNpc,
            Body::Person,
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
                        GltfAssetLabel::Scene(0).from_asset("models/kota/npc_bapak_peci.glb"),
                    ),
                ),
                Transform::from_rotation(Quat::from_rotation_y(PI)),
            ));
        });

    // 3. Penumpang yang turun dari pintu samping angkot, bayar + bilang makasih, lalu jalan menjauh di trotoar!
    commands
        .spawn((
            AngkotAlightNpc,
            Body::Person,
            CharAnimState::new("woman_pasar", AnimClip::Walk),
            Transform::from_xyz(0.0, 0.12, 0.0),
            Visibility::Hidden,
        ))
        .with_children(|r| {
            r.spawn((
                WorldAssetRoot(
                    asset_server.load(
                        GltfAssetLabel::Scene(0).from_asset("models/kota/npc_woman_pasar.glb"),
                    ),
                ),
                Transform::from_rotation(Quat::from_rotation_y(PI)),
            ));
        });

    // 4. Tiga penumpang yang terlihat nyata duduk di bangku samping dalam kabin kaca transparan angkot!
    let seated_models = [
        ("woman_worker", "models/kota/npc_woman_worker.glb"),
        ("man_casual2", "models/kota/npc_man_casual2.glb"),
        ("ibu_hijab", "models/kota/npc_ibu_hijab.glb"),
    ];
    for (idx, (key, path)) in seated_models.into_iter().enumerate() {
        commands
            .spawn((
                AngkotSeatedPax(idx),
                CharAnimState::new(key, AnimClip::Sit),
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|r| {
                r.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_rotation(Quat::from_rotation_y(PI)),
                ));
            });
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_ambulance_and_pax(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut sfx: ResMut<SfxQueue>,
    mut pax_state: Option<ResMut<AngkotPaxState>>,
    mut bubbles: Option<ResMut<LiveSpeechBubbles>>,
    mut patient_q: Query<
        (&mut Transform, &mut Visibility, &mut CharAnimState),
        (
            With<PatientNpc>,
            Without<AngkotPaxNpc>,
            Without<AngkotAlightNpc>,
            Without<AngkotSeatedPax>,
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
            Without<AngkotAlightNpc>,
            Without<AngkotSeatedPax>,
        ),
    >,
    mut drop_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<ClinicDropRing>,
            Without<PatientNpc>,
            Without<PatientRing>,
            Without<AngkotPaxNpc>,
            Without<AngkotAlightNpc>,
            Without<AngkotSeatedPax>,
        ),
    >,
    mut pax_q: Query<
        (&mut Transform, &mut Visibility, &mut CharAnimState),
        (
            With<AngkotPaxNpc>,
            Without<PatientNpc>,
            Without<AngkotAlightNpc>,
            Without<AngkotSeatedPax>,
            Without<PatientRing>,
            Without<ClinicDropRing>,
        ),
    >,
    mut alight_q: Query<
        (&mut Transform, &mut Visibility, &mut CharAnimState),
        (
            With<AngkotAlightNpc>,
            Without<PatientNpc>,
            Without<AngkotPaxNpc>,
            Without<AngkotSeatedPax>,
            Without<PatientRing>,
            Without<ClinicDropRing>,
        ),
    >,
    mut seated_q: Query<
        (&AngkotSeatedPax, &mut Transform, &mut Visibility, &mut CharAnimState),
        (
            Without<PatientNpc>,
            Without<AngkotPaxNpc>,
            Without<AngkotAlightNpc>,
            Without<PatientRing>,
            Without<ClinicDropRing>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.08);
    let t = time.elapsed_secs();
    let dbg_angkot = std::env::var("INFO_LOKER_DEBUG").as_deref() == Ok("angkot_board");

    // The vehicle is braked for the entire transfer. Route around the bumper
    // before approaching the rear hatch instead of crossing the van diagonally.
    let rear_door = session.amb_pos - direction(session.amb_yaw) * 2.62;
    let clinic_door = KLINIK_POS + Vec2::new(0.0, 4.6);
    let pickup = Walk::new(session.amb_call_pos, rear_door, false);
    let dropoff = Walk::new(clinic_door, rear_door, true);
    let stop_idx = session.angkot_target_stop.min(ANGKOT_STOPS.len() - 1);
    let stop = ANGKOT_STOPS[stop_idx].0;
    let nose = direction(session.angkot_yaw);
    // Pintu samping kiri angkot (LHT Indonesia: menghadap trotoar!)
    let left_side = Vec2::new(nose.y, -nose.x);
    let door = session.angkot_pos + left_side * 1.08 + nose * 0.36;
    let boarding = Walk::side(stop, door);
    let prev_boarding = session.boarding_time > 0.0;

    if session.phase == GamePhase::Playing && !dbg_angkot {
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
    let is_angkot_active =
        session.is_angkot_job() && (session.angkot_stops_today < 3 || session.angkot_overtime());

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

    // === 1. TIGA PENUMPANG DUDUK NYATA DI DALAM KABIN ANGKOT ===
    let angkot_tf = Body::Angkot.pose(session.angkot_pos, session.angkot_yaw);
    let hide_angkot =
        session.run.job_id == "supir_ambulans" && session.phase != GamePhase::Jakarta;
    let visible_seated = if hide_angkot {
        0
    } else if dbg_angkot {
        2
    } else {
        (session.angkot_passengers as usize).min(ANGKOT_SEAT_SLOTS.len())
    };
    for (seat, mut tf, mut vis, mut anim) in &mut seated_q {
        if seat.0 < visible_seated {
            *vis = Visibility::Visible;
            let (local_pos, local_yaw) = ANGKOT_SEAT_SLOTS[seat.0];
            tf.translation = angkot_tf.transform_point(local_pos);
            tf.rotation = angkot_tf.rotation * Quat::from_rotation_y(local_yaw);
            anim.set_locomotion(AnimClip::Sit);
            anim.pace = 1.0;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // === 2. PENUMPANG MELAMBAI & BERJALAN NAIK DI HALTE AKTIF ===
    let next_idx = (stop_idx + 1) % ANGKOT_STOPS.len();
    if let Some(ps) = pax_state.as_deref_mut() {
        // Picu animasi penumpang turun + bilang makasih setiap kali mulai proses boarding di halte (atau debug showcase)
        if dbg_angkot && !ps.alight_active {
            ps.alight_active = true;
            ps.alight_timer = 1.72;
            ps.alight_door = door - nose * 0.45;
            ps.alight_curb = stop + Vec2::new(-1.85, 0.0);
            ps.alight_away = stop + Vec2::new(-9.0, 0.0);
            ps.alight_quote = "Makasih ya Bang, uangnya pas!".into();
            ps.hail_stop = Some(stop_idx);
            ps.hail_quote = "Ikut ke SMK Negeri 1 ya Bang!".into();
        } else if !prev_boarding && session.boarding_time > 0.0 && session.angkot_passengers > 0 {
            ps.alight_active = true;
            ps.alight_timer = 0.0;
            ps.alight_door = door - nose * 0.35;
            let away_dir = if stop.y < 0.0 { -1.0 } else { 1.0 };
            ps.alight_curb = Vec2::new(stop.x + away_dir * 1.75, stop.y);
            ps.alight_away = Vec2::new(stop.x + away_dir * 9.5, stop.y);
            ps.alight_quote = random_angkot_thanks(&mut session.rng).to_string();
        }
        if ps.hail_stop != Some(stop_idx) {
            ps.hail_stop = Some(stop_idx);
            ps.hail_quote = random_angkot_hail(&mut session.rng, ANGKOT_STOPS[next_idx].1);
        }
        ps.was_boarding = session.boarding_time > 0.0;
    }

    if let Ok((mut tf, mut vis, mut anim)) = pax_q.single_mut() {
        if !is_angkot_active && !dbg_angkot {
            *vis = Visibility::Hidden;
            if let Some(b) = bubbles.as_deref_mut() {
                b.clear(0);
            }
        } else if session.boarding_time > 0.0 || dbg_angkot {
            *vis = Visibility::Visible;
            let btime = if dbg_angkot {
                boarding.duration() * 0.48
            } else {
                session.boarding_time
            };
            boarding.animate(&mut tf, &mut anim, btime, dt);
            if let (Some(ps), Some(b)) = (pax_state.as_deref(), bubbles.as_deref_mut()) {
                b.set(
                    0,
                    tf.translation + Vec3::Y * 2.02,
                    ps.hail_quote.clone(),
                    0.35,
                    SpeechTone::Blue,
                );
            }
        } else {
            *vis = Visibility::Visible;
            let (stop_pos, _) = ANGKOT_STOPS[stop_idx];
            // Berdiri rapi di depan bangku halte Dishub menghadap aspal
            let wait_pos = Vec2::new(stop_pos.x + 0.45, stop_pos.y + stop_pos.y.signum() * 0.55);
            tf.translation = Vec3::new(wait_pos.x, ground_height(wait_pos.x, wait_pos.y), wait_pos.y);
            let look = if stop_pos.y > 0.0 {
                Vec2::NEG_Y
            } else {
                Vec2::Y
            };
            tf.rotation = Quat::from_rotation_y(angle(look));
            anim.set_locomotion(AnimClip::Wave);
            let dist = session.angkot_pos.distance(stop_pos);
            if let (Some(ps), Some(b)) = (pax_state.as_deref(), bubbles.as_deref_mut()) {
                if session.driving_angkot && dist < 24.0 {
                    b.set(
                        0,
                        tf.translation + Vec3::Y * 2.02,
                        ps.hail_quote.clone(),
                        0.35,
                        SpeechTone::Blue,
                    );
                } else {
                    b.clear(0);
                }
            }
        }
    }

    // === 3. PENUMPANG TURUN LEWAT PINTU SAMPING -> BAYAR (GIVE) & BILANG MAKASIH -> JALAN MENJAUH ===
    if let (Ok((mut tf, mut vis, mut anim)), Some(ps)) = (alight_q.single_mut(), pax_state.as_deref_mut()) {
        if !ps.alight_active {
            *vis = Visibility::Hidden;
        } else {
            if !dbg_angkot && session.phase == GamePhase::Playing {
                ps.alight_timer += dt;
            }
            let step_out = Walk::side(ps.alight_door, ps.alight_curb);
            let t_step = step_out.duration().max(1.35);
            let t_pay = t_step + 0.85;
            let t_leave = t_pay + 4.4;
            if ps.alight_timer >= t_leave {
                ps.alight_active = false;
                *vis = Visibility::Hidden;
                if let Some(b) = bubbles.as_deref_mut() {
                    b.clear(1);
                }
            } else {
                *vis = Visibility::Visible;
                if ps.alight_timer < t_step {
                    // Fase 1: melangkah keluar dari pintu samping angkot ke trotoar halte
                    step_out.animate(&mut tf, &mut anim, ps.alight_timer, dt);
                } else if ps.alight_timer < t_pay {
                    // Fase 2: menyerahkan ongkos (AnimClip::Give) sambil menoleh ke sopir & bilang makasih!
                    let p = ps.alight_curb;
                    tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
                    let to_van = session.angkot_pos - p;
                    if to_van.length_squared() > 0.01 {
                        tf.rotation = Quat::from_rotation_y(angle(to_van));
                    }
                    anim.set_locomotion(AnimClip::Give);
                    anim.pace = 1.0;
                } else {
                    // Fase 3: berbalik wajar dan berjalan menjauh menyusuri trotoar
                    let u = ((ps.alight_timer - t_pay) / (t_leave - t_pay)).clamp(0.0, 1.0);
                    let p = ps.alight_curb.lerp(ps.alight_away, u);
                    let dir = ps.alight_away - ps.alight_curb;
                    tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
                    tf.rotation = Quat::from_rotation_y(angle(dir));
                    anim.stride_filtered(1.35, dt);
                }
                if let Some(b) = bubbles.as_deref_mut() {
                    if ps.alight_timer >= t_step * 0.45 && ps.alight_timer < t_pay + 2.8 {
                        b.set(
                            1,
                            tf.translation + Vec3::Y * 2.02,
                            ps.alight_quote.clone(),
                            0.40,
                            SpeechTone::Green,
                        );
                    } else {
                        b.clear(1);
                    }
                }
            }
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
    let angkot_can_pick = game.angkot_stops_today < 3 || game.angkot_overtime();
    if game.driving_angkot && game.is_angkot_job() && angkot_can_pick {
        if game.boarding_time == 0. {
            if game.angkot_speed.abs() > 0.25
                || !aligned(game.angkot_pos, game.angkot_yaw, game.transport_goal())
            {
                return;
            }
            game.angkot_speed = 0.;
            let next_i = (game.angkot_target_stop + 1) % ANGKOT_STOPS.len();
            let hail = random_angkot_hail(&mut game.rng, ANGKOT_STOPS[next_i].1);
            game.toast = if game.angkot_passengers > 0 {
                let thanks = random_angkot_thanks(&mut game.rng);
                format!("Turun: “{thanks}” · Naik: “{hail}”")
            } else {
                format!("Penumpang naik: “{hail}”")
            };
            sfx.0.push(SfxKind::Notif);
        }
        game.boarding_time += dt;
        if game.boarding_time >= boarding {
            game.boarding_time = 0.;
            let fare = 5_000 + i64::from(game.angkot_passengers.min(4)) * 1_500;
            game.angkot_passengers += 1;
            game.angkot_target_stop = (game.angkot_target_stop + 1) % ANGKOT_STOPS.len();
            let thanks = random_angkot_thanks(&mut game.rng);
            let next = if game.angkot_stops_today == 2 && !game.angkot_overtime() {
                "Target 3 halte selesai! Pulang ke kos atau [Y] narik lembur."
            } else {
                ANGKOT_STOPS[game.angkot_target_stop].1
            };
            game.record_angkot_fare(
                fare,
                format!(
                    "“{thanks}” +Rp{} · {next}",
                    crate::state::fmt_rp(fare)
                ),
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
