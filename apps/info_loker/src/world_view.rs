//! Kota Gemah Ripah. Landmark Sculta dan Blender, lingkungan dari OSM.
use crate::anims::{AnimClip, CharAnimState, load_char_anim_bank};
use crate::district::{
    ANGKOT_BAY_POS, ANGKOT_STOPS, BOARD_POS, BOARD_YAW, GATEWAY_EDGE, HOME_INTERACT_POS,
    KELURAHAN_POS, KIOSK_POS, KLINIK_POS, KOPDUS_POS, KOS_POS, MASJID_POS, PARKING_BAYS,
    PARKING_DUTY_POS, PARKING_MAX, PARKING_MIN, PARKING_Y, ROAD_HALF_W, ROAD_Y, SIDEWALK_OUTER,
    SIDEWALK_Y, SMK_POS, SPBU_POS, SPEED_BUMP_HALF_W, SPEED_BUMP_HEIGHT, SPEED_BUMP_X,
    TAMBANG_POS, TERMINAL_POS, VIADUCT_PIER_XS, VIADUCT_Z, WARUNG_POS, build_district_colliders,
    ground_height, overlaps_landmark,
};
use crate::district::{APRONS, PLANTS, POLES, POTS};
use crate::effects::Machine;
use crate::motion::{Body, Contacts, angle, follow};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, Interact};
use crate::textures::build_textures;
use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
use bevy::anti_alias::smaa::{Smaa, SmaaPreset};
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::system::SystemParam;
use bevy::gltf::GltfAssetLabel;
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::light::{CascadeShadowConfigBuilder, EnvironmentMapLight, ShadowFilteringMethod};
use bevy::pbr::{
    ContactShadows, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
};
use bevy::post_process::bloom::{Bloom, BloomPrefilter};
use bevy::prelude::*;
use bevy::render::view::{ColorGrading, Msaa, NoIndirectDrawing};
use bevy::window::{CursorGrabMode, CursorOptions};
use il_world::ColliderBox;

const CHAR_MODELS: &[(&str, &str)] = &[
    ("man_casual", "models/kota/npc_man_casual.glb"),
    ("man_casual2", "models/kota/npc_man_casual2.glb"),
    ("man_worker", "models/kota/npc_man_worker.glb"),
    ("man_suit", "models/kota/npc_man_suit.glb"),
    ("woman_casual", "models/kota/npc_woman_casual.glb"),
    ("woman_worker", "models/kota/npc_woman_worker.glb"),
    ("bapak_peci", "models/kota/npc_bapak_peci.glb"),
    ("ibu_hijab", "models/kota/npc_ibu_hijab.glb"),
    ("man_ojol", "models/kota/npc_man_ojol.glb"),
    ("man_flanel", "models/kota/npc_man_flanel.glb"),
    ("man_santai", "models/kota/npc_man_santai.glb"),
    ("woman_batik", "models/kota/npc_woman_batik.glb"),
    ("woman_hijab_muda", "models/kota/npc_woman_hijab_muda.glb"),
    ("woman_pasar", "models/kota/npc_woman_pasar.glb"),
    ("polisi", "models/kota/npc_polisi.glb"),
    ("hero_ibot", "models/kota/hero_ibot_anim.glb"),
    ("hero_creator_male", crate::creator::MALE_GLB),
    ("hero_creator_female", crate::creator::FEMALE_GLB),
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
pub struct VehicleHeadlight;

#[derive(Component)]
pub struct PoliceCar;

#[derive(Component)]
pub struct PoliceOfficer;

#[derive(Component)]
pub struct PoliceStrobe {
    pub is_red: bool,
}

/// Pos siaga mobil patroli Polantas di bahu selatan-barat Simpang (bebas pohon, tiang & trotoar,
/// keluar lurus ke timur memasuki lajur jalan Utara-Selatan secara realistis).
pub const POLICE_POST: Vec2 = Vec2::new(-8.4, 14.5);
pub const POLICE_POST_YAW: f32 = -std::f32::consts::FRAC_PI_2;
pub const POLICE_OFFICER_POST: Vec2 = Vec2::new(-8.2, 12.6);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PolicePhase {
    #[default]
    Standby,
    Intercepting,
    PullingOver,
    Citing,
    Returning,
    PlayerFine,
}

/// Sistem penegakan hukum lampu merah Polantas: denda Rp 50.000 pemain + sesekali tilang NPC!
#[derive(Resource, Debug, Clone)]
pub struct PoliceIncident {
    pub phase: PolicePhase,
    pub timer: f32,
    pub cooldown: f32,
    pub offender: Option<Entity>,
    pub pull_pos: Vec2,
    pub pull_yaw: f32,
    pub offender_dir: f32,
    pub waypoint_idx: usize,
    pub rng: il_core::Rng,
}

impl Default for PoliceIncident {
    fn default() -> Self {
        Self {
            phase: PolicePhase::Standby,
            timer: 0.0,
            cooldown: 82.0,
            offender: None,
            pull_pos: Vec2::new(15.5, -3.55),
            pull_yaw: -std::f32::consts::FRAC_PI_2,
            offender_dir: 1.0,
            waypoint_idx: 0,
            rng: il_core::Rng::new(0x504F_4C49_5349),
        }
    }
}

impl PoliceIncident {
    pub fn start_player_fine(&mut self) {
        if self.phase == PolicePhase::Standby {
            self.phase = PolicePhase::PlayerFine;
            self.timer = 4.5;
        }
    }

    pub fn trigger_npc_chase(&mut self, offender: Entity, dir_sign: f32) {
        self.phase = PolicePhase::Intercepting;
        self.offender = Some(offender);
        self.offender_dir = dir_sign;
        self.waypoint_idx = 0;
        // Eastbound menepi di x=+26.5 (bebas pangkalan angkot x=16); Westbound menepi di x=-16.5!
        self.pull_pos = if dir_sign > 0.0 {
            Vec2::new(26.5, -3.55)
        } else {
            Vec2::new(-16.5, 3.55)
        };
        self.pull_yaw = -dir_sign * std::f32::consts::FRAC_PI_2;
        self.timer = 0.0;
    }

    pub fn next_cooldown(&mut self) -> f32 {
        80.0 + self.rng.f32() * 52.0
    }
}

#[derive(Component)]
pub struct DistrictHidden(pub bool);

#[derive(Component)]
pub struct DistrictTraffic {
    pub slot: usize,
}

#[derive(Component)]
pub struct DistrictCrowd {
    pub min_tier: u8,
}

#[derive(Asset, TypePath, bevy::render::render_resource::AsBindGroup, Debug, Clone)]
pub struct Sky {
    #[uniform(0)]
    horizon: LinearRgba,
    #[uniform(1)]
    climate: Vec4,
}

impl Material for Sky {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/langit.wesl".into()
    }
}

#[derive(Resource)]
pub struct SkyDomeMat(pub Handle<Sky>);

#[derive(Resource, Default)]
pub struct EatingSeq {
    pub timer: f32,
}

impl EatingSeq {
    pub fn begin(&mut self) {
        self.timer = 2.8;
    }
    pub fn active(&self) -> bool {
        self.timer > 0.0
    }
}

#[derive(Resource)]
pub struct AsphaltMat(pub Handle<StandardMaterial>);

#[derive(Resource)]
pub struct SkylineMats(pub Vec<Handle<StandardMaterial>>);

#[derive(Resource)]
pub struct LampBulbMats {
    pub led: Handle<StandardMaterial>,
    pub warm: Handle<StandardMaterial>,
}

#[derive(SystemParam)]
pub struct DaylightMats<'w> {
    asphalt: Option<Res<'w, AsphaltMat>>,
    sky: Option<Res<'w, SkyDomeMat>>,
    skyline: Option<Res<'w, SkylineMats>>,
    bulbs: Option<Res<'w, LampBulbMats>>,
    env_set: Option<Res<'w, crate::textures::EnvCubemapSet>>,
}

pub const TRAFFIC_STARTS: [(f32, f32, f32); 10] = [
    (-52.0_f32, -1.34_f32, 6.8_f32),
    (56.0, crate::parking::LANE, -6.4),
    (-18.0, -1.34, 7.6),
    (24.0, -1.34, 6.4),
    (-44.0, crate::parking::LANE, -7.2),
    (8.0, crate::parking::LANE, -6.0),
    (-8.0, -1.34, 5.4),
    (40.0, crate::parking::LANE, -5.8),
    (-34.0, -1.34, 6.1),
    (72.0, -1.34, 6.6),
];

#[derive(Component)]
pub struct AmbientTraffic {
    pub z_lane: f32,
    pub velocity: f32,
    pub speed: f32,
    pub min_x: f32,
    pub max_x: f32,
    pub horn_cd: f32,
    pub is_minibus: bool,
    pub red_runner: bool,
    pub pulled_over: bool,
}

/// Penanda lalu lintas jalur Utara-Selatan pada persimpangan APILL (x = ±2.35, bergerak sepanjang Z).
#[derive(Component)]
pub struct NorthSouthTraffic;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SignalAspect {
    Green,
    Yellow,
    Red,
}

/// Pengatur lampu lalu lintas (APILL) 4 arah standar Permenhub PM 49/2014 & PKJI 2023 (siklus 50 detik):
/// - 00..22s: Timur-Barat Hijau (22 dtk) · 22..25s: Kuning (3 dtk) · 25..27s: All-Red Pengosongan (2 dtk)
/// - 27..45s: Utara-Selatan Hijau (18 dtk) · 45..48s: Kuning (3 dtk) · 48..50s: All-Red Pengosongan (2 dtk)
#[derive(Resource, Default, Debug, Clone)]
pub struct TrafficSignal {
    pub timer: f32,
}

impl TrafficSignal {
    pub const CYCLE: f32 = 50.0;

    pub fn tick(&mut self, dt: f32) {
        self.timer = (self.timer + dt.max(0.0)).rem_euclid(Self::CYCLE);
    }

    pub fn ew_aspect(&self) -> SignalAspect {
        let t = self.timer.rem_euclid(Self::CYCLE);
        if t < 22.0 {
            SignalAspect::Green
        } else if t < 25.0 {
            SignalAspect::Yellow
        } else {
            SignalAspect::Red
        }
    }

    pub fn ns_aspect(&self) -> SignalAspect {
        let t = self.timer.rem_euclid(Self::CYCLE);
        if (27.0..45.0).contains(&t) {
            SignalAspect::Green
        } else if (45.0..48.0).contains(&t) {
            SignalAspect::Yellow
        } else {
            SignalAspect::Red
        }
    }

    pub fn aspect_for(&self, ns_axis: bool) -> SignalAspect {
        if ns_axis {
            self.ns_aspect()
        } else {
            self.ew_aspect()
        }
    }

    /// Sisa waktu bulat dalam detik (1..=32) pada fase aktif untuk display LED 2-digit Dishub.
    pub fn remaining_secs(&self, ns_axis: bool) -> u32 {
        let t = self.timer.rem_euclid(Self::CYCLE);
        let rem = if !ns_axis {
            if t < 22.0 {
                22.0 - t
            } else if t < 25.0 {
                25.0 - t
            } else {
                Self::CYCLE - t
            }
        } else if (27.0..45.0).contains(&t) {
            45.0 - t
        } else if (45.0..48.0).contains(&t) {
            48.0 - t
        } else if t < 27.0 {
            27.0 - t
        } else {
            Self::CYCLE - t + 27.0
        };
        (rem.ceil() as u32).clamp(1, 99)
    }

    /// Pejalan kaki boleh menyeberangi sumbu `ns_axis` HANYA saat lalu lintas sumbu tersebut Merah penuh
    /// dengan jeda aman >= 3 detik sebelum hijau kembali (standar pelican crossing Indonesia).
    pub fn ped_green(&self, ns_axis: bool) -> bool {
        let t = self.timer.rem_euclid(Self::CYCLE);
        if ns_axis {
            // Menyeberangi jalan Utara-Selatan: aman selama EW Hijau dengan buffer 3 detik (0..19s)
            (0.0..19.0).contains(&t)
        } else {
            // Menyeberangi jalan utama Timur-Barat: aman selama NS Hijau dengan buffer 3 detik (27..42s)
            (27.0..42.0).contains(&t)
        }
    }
}

#[derive(Component)]
pub struct TrafficLamp {
    pub ns_axis: bool,
    pub aspect: SignalAspect,
    pub ped: bool,
}

#[derive(Component)]
pub struct TrafficCountdownDigit {
    pub ns_axis: bool,
    pub is_tens: bool,
}

#[derive(Resource)]
pub struct TrafficLightMats {
    pub red_on: Handle<StandardMaterial>,
    pub red_off: Handle<StandardMaterial>,
    pub yellow_on: Handle<StandardMaterial>,
    pub yellow_off: Handle<StandardMaterial>,
    pub green_on: Handle<StandardMaterial>,
    pub green_off: Handle<StandardMaterial>,
    pub digits_green: [Handle<StandardMaterial>; 10],
    pub digits_yellow: [Handle<StandardMaterial>; 10],
    pub digits_red: [Handle<StandardMaterial>; 10],
}

pub fn update_traffic_signals(
    time: Res<Time>,
    session: Res<GameSession>,
    mut signal: ResMut<TrafficSignal>,
    mats: Option<Res<TrafficLightMats>>,
    mut lamps: Query<(&TrafficLamp, &mut MeshMaterial3d<StandardMaterial>)>,
    mut digits: Query<
        (&TrafficCountdownDigit, &mut MeshMaterial3d<StandardMaterial>),
        Without<TrafficLamp>,
    >,
) {
    if matches!(
        session.phase,
        GamePhase::Playing | GamePhase::Opening | GamePhase::Menu
    ) {
        signal.tick(time.delta_secs().min(0.08));
    }
    let Some(mats) = mats else {
        return;
    };
    for (lamp, mut mat_h) in &mut lamps {
        let active_aspect = signal.aspect_for(lamp.ns_axis);
        let desired = if lamp.ped {
            let ped_go = signal.ped_green(lamp.ns_axis);
            match lamp.aspect {
                SignalAspect::Green => {
                    if ped_go {
                        &mats.green_on
                    } else {
                        &mats.green_off
                    }
                }
                _ => {
                    if ped_go {
                        &mats.red_off
                    } else {
                        &mats.red_on
                    }
                }
            }
        } else {
            let lit = active_aspect == lamp.aspect;
            match lamp.aspect {
                SignalAspect::Red => {
                    if lit {
                        &mats.red_on
                    } else {
                        &mats.red_off
                    }
                }
                SignalAspect::Yellow => {
                    if lit {
                        &mats.yellow_on
                    } else {
                        &mats.yellow_off
                    }
                }
                SignalAspect::Green => {
                    if lit {
                        &mats.green_on
                    } else {
                        &mats.green_off
                    }
                }
            }
        };
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }
    for (digit, mut mat_h) in &mut digits {
        let secs = signal.remaining_secs(digit.ns_axis);
        let val = if digit.is_tens {
            ((secs / 10) % 10) as usize
        } else {
            (secs % 10) as usize
        };
        let palette = match signal.aspect_for(digit.ns_axis) {
            SignalAspect::Green => &mats.digits_green,
            SignalAspect::Yellow => &mats.digits_yellow,
            SignalAspect::Red => &mats.digits_red,
        };
        let desired = &palette[val];
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CitizenState {
    #[default]
    Browsing,
    Walking,
    Sitting,
    Indoors,
}

/// Jadwal harian otonom warga Kota Gemah Ripah (jalan antar lokasi, makan di warung, pulang malam).
pub fn is_citizen_night(clock_h: f32, is_vendor: bool) -> bool {
    let h = clock_h.rem_euclid(24.0);
    if is_vendor {
        !(6.0..22.5).contains(&h)
    } else {
        !(5.5..20.5).contains(&h)
    }
}

/// Titik aktivitas kota (warung, kos, papan loker, kopdus, 4 gerobak, ruko, gang).
const CITIZEN_WAYPOINTS: &[(Vec2, f32)] = &[
    (Vec2::new(-11.8, -8.25), std::f32::consts::PI), // Depan Warung Bu Sari
    (Vec2::new(-18.0, -8.55), std::f32::consts::PI), // Halaman Kos Putra
    (Vec2::new(-8.6, -7.25), -2.4),                  // Papan Info Loker
    (Vec2::new(18.5, 25.8), 0.0),                    // Pelataran KOPDUS kiri
    (Vec2::new(25.0, 25.8), 0.0),                    // Pelataran KOPDUS kanan
    (Vec2::new(30.6, 22.05), -std::f32::consts::FRAC_PI_2), // Gerobak Bakso KOPDUS
    (Vec2::new(13.0, 21.6), std::f32::consts::FRAC_PI_2),   // Gerobak Gorengan KOPDUS
    (Vec2::new(-21.6, 7.55), 0.0),                   // Gerobak Bakso SW
    (Vec2::new(27.3, -7.55), std::f32::consts::PI),  // Gerobak Gorengan NE
    (Vec2::new(15.6, -7.45), std::f32::consts::PI),  // Deretan Ruko NE
    (Vec2::new(-16.2, 7.45), 0.0),                   // Deretan Ruko SW
    (Vec2::new(-35.5, -7.25), std::f32::consts::PI), // Gang Barat
];

/// Dua kursi makan nyata di meja Warung Bu Sari (bisa ditempati bergantian oleh warga!).
const WARUNG_SEATS: [(Vec2, f32); 2] = [
    (Vec2::new(-11.9, -8.98), -std::f32::consts::FRAC_PI_2),
    (Vec2::new(-10.1, -8.98), std::f32::consts::FRAC_PI_2),
];

/// Arahkan warga tetap berjalan di trotoar & menyeberang HANYA melalui 4 zebra cross resmi
/// (`x = ±6.45`, `z = ±6.55`) sambil mematuhi lampu penyeberang APILL!
/// Mengembalikan `(target_berikutnya, harus_tunggu_lampu)`.
pub fn sidewalk_next_step(p: Vec2, goal: Vec2, signal: &TrafficSignal) -> (Vec2, bool) {
    let cross_x = (p.x < -5.2 && goal.x > 5.2) || (p.x > 5.2 && goal.x < -5.2);
    let cross_z = (p.y < -5.2 && goal.y > 5.2) || (p.y > 5.2 && goal.y < -5.2);
    if !cross_x && !cross_z {
        return (goal, false);
    }
    let sx = if p.x < 0.0 { -6.45_f32 } else { 6.45_f32 };
    let sz = if p.y < 0.0 { -6.55_f32 } else { 6.55_f32 };
    if cross_x {
        // Jalan dulu ke sudut trotoar dekat zebra cross jalan Utara-Selatan
        let near_corner = Vec2::new(sx, sz);
        let far_corner = Vec2::new(-sx, sz);
        if p.distance(near_corner) > 1.35 && p.x.abs() > 5.1 {
            return (near_corner, false);
        }
        // Di tepi zebra cross NS: tunggu jika lampu penyeberang NS belum Hijau!
        if p.x.abs() >= 5.1 && !signal.ped_green(true) {
            return (far_corner, true);
        }
        return (far_corner, false);
    }
    // Menyeberangi jalan utama Timur-Barat melalui zebra cross resmi di x = ±6.45
    let near_corner = Vec2::new(sx, sz);
    let far_corner = Vec2::new(sx, -sz);
    if p.distance(near_corner) > 1.35 && p.y.abs() > 5.1 {
        return (near_corner, false);
    }
    if p.y.abs() >= 5.1 && !signal.ped_green(false) {
        return (far_corner, true);
    }
    (far_corner, false)
}

/// Posisi dan hadap resmi 4 pedagang gerobak (selalu >= 26cm bebas collider gerobak,
/// menghadap pelanggan trotoar/parkiran, tidak pernah menghadap tembok atau menabrak gerobak).
pub fn cart_vendor_slot(idx: usize, cart_x: f32, cart_z: f32) -> (f32, f32, f32) {
    match idx {
        0 => (cart_x, cart_z + 1.12, 0.0),
        1 => (cart_x + 0.42, cart_z + 1.02, 0.22),
        _ if cart_z > 0.0 => (cart_x + 1.62, cart_z, 0.72),
        _ => (cart_x - 1.62, cart_z, -2.42),
    }
}

#[derive(Component)]
pub struct NpcActivity {
    pub base_yaw: f32,
    pub home_pos: Vec2,
    pub goal: Vec2,
    pub velocity: Vec2,
    pub detour: crate::steering::Detour,
    pub state: CitizenState,
    pub seat_slot: Option<usize>,
    pub is_vendor: bool,
    pub night_owl: bool,
    pub stay_at_faces: bool,
    pub indoors: bool,
    pub seated: bool,
    pub timer: f32,
    pub stuck_t: f32,
    pub seed: f32,
    pub talk_cd: f32,
    focus: Option<Vec2>,
    rng: il_core::Rng,
}

/// Separate streams keep street life from changing career rolls and earnings.
pub struct Routine {
    rng: il_core::Rng,
    pace: f32,
    offset: f32,
    look: Vec2,
    gesture: AnimClip,
}

impl Routine {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: il_core::Rng::new(seed),
            pace: 1.,
            offset: 0.,
            look: Vec2::ZERO,
            gesture: AnimClip::Idle,
        }
    }

    fn choose(&mut self, p: Vec2, dir: f32, friend: Option<Vec2>, rain: bool) -> (f32, f32) {
        self.pace = 0.80 + self.rng.f32() * 0.32 + if rain { 0.21 } else { 0. };
        self.offset = self.rng.f32() * 0.38 - 0.19;
        let next = 5. + self.rng.f32() * 13.;
        if rain || self.rng.chance(0.34) {
            return (next, 0.);
        }
        if let Some(target) = friend {
            self.look = target;
            self.gesture = if self.rng.chance(0.25) {
                AnimClip::Wave
            } else {
                AnimClip::IdleTalk
            };
            (next, 2.1 + 1.8 * self.rng.f32())
        } else {
            self.look = p + Vec2::new(dir * self.rng.f32(), p.y.signum() * 2.);
            self.gesture = AnimClip::Idle;
            (next, 1.1 + 1.65 * self.rng.f32())
        }
    }
}

#[cfg(test)]
mod activity_tests {
    use super::*;

    #[test]
    fn walkers_adapt_to_company_and_rain() {
        let p = Vec2::new(15., -6.5);
        let friend = Vec2::new(16., -8.);
        let mut day = Routine::new(1234);
        let mut stops = 0;
        for _ in 0..36 {
            if day.choose(p, 1., Some(friend), false).1 > 0. {
                assert!(matches!(day.gesture, AnimClip::IdleTalk | AnimClip::Wave));
                assert_eq!(day.look, friend);
                stops += 1;
            }
            assert_eq!(day.choose(p, 1., Some(friend), true).1, 0.);
            assert!(day.pace >= 1.);
            if day.choose(p, -1., None, false).1 > 0. {
                assert_eq!(day.gesture, AnimClip::Idle);
            }
        }
        assert!((1..36).contains(&stops));
    }

    #[test]
    fn traffic_signal_cycles_without_conflicting_greens() {
        let mut sig = TrafficSignal::default();
        assert_eq!(sig.ew_aspect(), SignalAspect::Green);
        assert_eq!(sig.ns_aspect(), SignalAspect::Red);
        let mut saw_ew_yellow = false;
        let mut saw_all_red = false;
        let mut saw_ns_green = false;
        let mut saw_ns_yellow = false;
        for _ in 0..520 {
            sig.tick(0.1);
            let ew = sig.ew_aspect();
            let ns = sig.ns_aspect();
            assert!(!(ew == SignalAspect::Green && ns == SignalAspect::Green));
            if ew == SignalAspect::Yellow {
                saw_ew_yellow = true;
            }
            if ew == SignalAspect::Red && ns == SignalAspect::Red {
                saw_all_red = true;
            }
            if ns == SignalAspect::Green {
                saw_ns_green = true;
            }
            if ns == SignalAspect::Yellow {
                saw_ns_yellow = true;
            }
        }
        assert!(saw_ew_yellow && saw_all_red && saw_ns_green && saw_ns_yellow);
    }

    #[test]
    fn traffic_signal_permenhub_50s_cycle_countdown_and_ped_buffer() {
        let mut sig = TrafficSignal { timer: 0.0 };
        assert_eq!(TrafficSignal::CYCLE, 50.0);
        assert_eq!(sig.ew_aspect(), SignalAspect::Green);
        assert_eq!(sig.remaining_secs(false), 22);
        assert_eq!(sig.remaining_secs(true), 27);
        assert!(sig.ped_green(true));
        assert!(!sig.ped_green(false));
        // 3s buffer before EW Yellow: ped_green(true) turns false at t=20s
        sig.timer = 20.0;
        assert!(!sig.ped_green(true));
        // All-Red clearance interval 25..27s
        sig.timer = 26.0;
        assert_eq!(sig.ew_aspect(), SignalAspect::Red);
        assert_eq!(sig.ns_aspect(), SignalAspect::Red);
        assert!(!sig.ped_green(true) && !sig.ped_green(false));
        // NS Green 27..45s -> EW zebra crossing safe during 27..42s
        sig.timer = 30.0;
        assert_eq!(sig.ns_aspect(), SignalAspect::Green);
        assert_eq!(sig.remaining_secs(true), 15);
        assert!(sig.ped_green(false));
        sig.timer = 43.0;
        assert!(!sig.ped_green(false));
    }

    #[test]
    fn sidewalk_graph_routes_via_zebra_crossings_and_waits_for_ped_green() {
        let sig_ew_green = TrafficSignal { timer: 5.0 };
        let sig_ns_green = TrafficSignal { timer: 30.0 };
        // Crossing EW road from NW (-14, -6.5) to SW (-14, 6.5): first walk to NW corner (-6.45, -6.55)
        let (step1, wait1) = sidewalk_next_step(
            Vec2::new(-14.0, -6.5),
            Vec2::new(-14.0, 6.5),
            &sig_ew_green,
        );
        assert!((step1 - Vec2::new(-6.45, -6.55)).length() < 0.05);
        assert!(!wait1);
        // At NW zebra corner while EW is Green: MUST wait!
        let (_, wait2) = sidewalk_next_step(
            Vec2::new(-6.45, -6.55),
            Vec2::new(-14.0, 6.5),
            &sig_ew_green,
        );
        assert!(wait2);
        // When EW is Red (NS Green, t=30s): allowed to cross to SW corner (-6.45, +6.55)!
        let (step3, wait3) = sidewalk_next_step(
            Vec2::new(-6.45, -6.55),
            Vec2::new(-14.0, 6.5),
            &sig_ns_green,
        );
        assert!(!wait3);
        assert!((step3 - Vec2::new(-6.45, 6.55)).length() < 0.05);
    }

    #[test]
    fn cart_vendor_positions_and_police_post_clear_all_colliders() {
        let boxes = build_district_colliders();
        for (i, &(cx, cz, _)) in crate::district::CARTS.iter().enumerate() {
            let (vx, vz, _) = cart_vendor_slot(i, cx, cz);
            for b in &boxes {
                assert!(
                    !b.contains_point_xz(vx, vz, 0.34),
                    "vendor {i} at ({vx:.2},{vz:.2}) collides with box {:?}",
                    b
                );
            }
        }
        // Police post and road exit waypoint must clear all building/tree/pole colliders
        for pt in [POLICE_POST, Vec2::new(-2.35, 14.5), POLICE_OFFICER_POST] {
            for b in &boxes {
                assert!(
                    !b.contains_point_xz(pt.x, pt.y, 0.40),
                    "police point {:?} hits collider {:?}",
                    pt,
                    b
                );
            }
        }
    }

    #[test]
    fn viaduct_piers_clear_all_roads_lanes_and_buildings() {
        let plots: Vec<[f32; 5]> = crate::district::plots().copied().collect();
        for &px in VIADUCT_PIER_XS {
            assert!(
                px.abs() >= SIDEWALK_OUTER + 1.4,
                "viaduct pier x={px} encroaches on NS road/sidewalk (±{SIDEWALK_OUTER})"
            );
            assert!(
                crate::district::lane_clearance(px, VIADUCT_Z, 1.5),
                "viaduct pier x={px} blocks an alley/lane"
            );
            for &[bx, bz, bw, bd, _] in &plots {
                assert!(
                    !((px - bx).abs() < bw + 1.5 && (VIADUCT_Z - bz).abs() < bd + 1.5),
                    "viaduct pier ({px},{VIADUCT_Z}) pierces house ({bx},{bz})"
                );
            }
        }
        // Tidak boleh ada rumah di bawah gelagar tol layang (Rumija z = 46 ± 7,2 m)
        for &[bx, bz, _bw, bd, _] in &plots {
            assert!(
                !(bx.abs() < 142.0 && (bz - VIADUCT_Z).abs() < bd + 7.2),
                "house ({bx},{bz}) sits inside flyover right-of-way"
            );
        }
    }

    #[test]
    fn skyline_and_theme_towers_never_overlap_plots_roads_or_viaduct() {
        let plots: Vec<[f32; 5]> = crate::district::plots().copied().collect();
        for &(tx, tz, tw, td, _th) in &crate::district_theme::TOWERS {
            assert!((tz - VIADUCT_Z).abs() >= td * 0.5 + 7.5);
            assert!(tx.abs() >= tw * 0.5 + SIDEWALK_OUTER + 0.5);
            assert!(tz.abs() >= td * 0.5 + SIDEWALK_OUTER + 0.5);
            assert!(crate::district::lane_clearance(tx, tz, tw.max(td) * 0.5 + 0.8));
            for &[bx, bz, bw, bd, _] in &plots {
                assert!(
                    !((tx - bx).abs() < tw * 0.5 + bw + 1.0 && (tz - bz).abs() < td * 0.5 + bd + 1.0),
                    "theme tower ({tx},{tz}) overlaps house ({bx},{bz})"
                );
            }
        }
        for &[sx, sz, sw, sd, _sh, _st] in crate::osm_skyline::SKYLINE {
            if !skyline_slot_valid(sx, sz, sw, sd, &plots) {
                continue;
            }
            assert!(sx.abs() >= sw * 0.5 + SIDEWALK_OUTER + 0.8);
            assert!(sz.abs() >= sd * 0.5 + SIDEWALK_OUTER + 0.8);
            assert!(!(sx.abs() < 145.0 && (sz - VIADUCT_Z).abs() < sd * 0.5 + 7.2));
        }
    }

    #[test]
    fn street_tents_clear_gapuras_trees_and_carts() {
        let gapuras = [Vec2::new(-25.8, -9.9), Vec2::new(-33.7, 9.9), Vec2::new(37.5, 9.9)];
        for &(tx, tz) in crate::district_theme::TENTS {
            let tp = Vec2::new(tx, tz);
            for g in gapuras {
                assert!(tp.distance(g) >= 3.2, "tent {tp:?} overlaps gapura {g:?}");
            }
            for &(px, pz, _, _) in PLANTS {
                assert!(
                    tp.distance(Vec2::new(px, pz)) >= 2.6,
                    "tent {tp:?} overlaps tree ({px},{pz})"
                );
            }
            for &(cx, cz, _) in crate::district::CARTS {
                assert!(
                    tp.distance(Vec2::new(cx, cz)) >= 2.6,
                    "tent {tp:?} overlaps cart ({cx},{cz})"
                );
            }
        }
    }

    #[test]
    fn speed_bump_lifts_only_single_road_hump() {
        assert!(
            (crate::district::speed_bump_lift(SPEED_BUMP_X, 0.0) - SPEED_BUMP_HEIGHT).abs() < 0.001
        );
        assert_eq!(
            crate::district::speed_bump_lift(SPEED_BUMP_X, ROAD_HALF_W),
            0.0
        );
        assert_eq!(
            crate::district::speed_bump_lift(SPEED_BUMP_X + 2.0, 0.0),
            0.0
        );
        let pitch_tf = Body::Van.pose(
            Vec2::new(SPEED_BUMP_X - 1.32, -1.34),
            -std::f32::consts::FRAC_PI_2,
        );
        let (_, pitch, _) = pitch_tf.rotation.to_euler(EulerRot::YXZ);
        assert!(
            pitch.abs() > 0.02,
            "front axle on hump must pitch vehicle: {pitch}"
        );
    }

    #[test]
    fn no_skyscrapers_in_hills_and_cbd_clustered() {
        let plots: Vec<[f32; 5]> = crate::district::plots().copied().collect();
        // Lembah kota datar sampai ±220 m (tidak ada bukit polos memotong jalan/gerbang!)
        for &(x, z) in &[
            (126.5_f32, 0.0_f32),
            (-126.5, 0.0),
            (140.0, 45.0),
            (-150.0, -80.0),
            (215.0, 215.0),
        ] {
            assert_eq!(
                crate::procedural::terrain_height(x, z),
                crate::district::GROUND_Y,
                "valley must be flat at ({x},{z})"
            );
        }
        // Seluruh menara CBD tema harus terkumpul di zona CBD Timur Laut
        for &(tx, tz, _, _, _) in &crate::district_theme::TOWERS {
            assert!(
                is_cbd_zone(tx, tz),
                "CBD tower ({tx},{tz}) must be inside NE CBD zone"
            );
        }
        // Nol gedung skyline di luar lembah datar ±176 m atau di atas 5 landmark
        for &[sx, sz, sw, sd, _, _] in crate::osm_skyline::SKYLINE {
            if !skyline_slot_valid(sx, sz, sw, sd, &plots) {
                continue;
            }
            assert!(sx.abs() <= 176.0 && sz.abs() <= 176.0);
            assert!(!overlaps_landmark(sx, sz, sw * 0.5, sd * 0.5));
        }
    }

    #[test]
    fn landmarks_gateways_and_six_angkot_stops_are_clear() {
        let plots: Vec<[f32; 5]> = crate::district::plots().copied().collect();
        for &[px, pz, pw, pd, _] in &plots {
            assert!(
                !overlaps_landmark(px, pz, pw, pd),
                "plot ({px},{pz}) overlaps functional landmark"
            );
        }
        let min_x = ANGKOT_STOPS
            .iter()
            .map(|(p, _)| p.x)
            .fold(f32::INFINITY, f32::min);
        let max_x = ANGKOT_STOPS
            .iter()
            .map(|(p, _)| p.x)
            .fold(f32::NEG_INFINITY, f32::max);
        assert_eq!(ANGKOT_STOPS.len(), 6);
        assert!(
            max_x - min_x >= 150.0,
            "angkot route too narrow: {min_x}..{max_x}"
        );
        // Pastikan tiap pemberhentian jauh dari tiang & shelter berada di belakang trotoar
        let boxes = build_district_colliders();
        let contacts = Contacts::default();
        let van = Entity::from_bits(301);
        for (i, (stop, _)) in ANGKOT_STOPS.iter().enumerate() {
            let berth = crate::transit::berth(*stop);
            let yaw = -stop.y.signum() * std::f32::consts::FRAC_PI_2;
            assert!(
                contacts.clear(van, Body::Van, berth, yaw, &boxes),
                "angkot stop {i} berth {berth:?} blocked"
            );
        }
    }

    #[test]
    fn angkot_quotes_and_overtime_loop_work() {
        let mut rng = il_core::Rng::new(0xA46C_0711);
        let mut seen_thanks = std::collections::HashSet::new();
        for _ in 0..32 {
            let q = crate::ambulance::random_angkot_thanks(&mut rng);
            let low = q.to_ascii_lowercase();
            assert!(
                low.contains("makasih")
                    || low.contains("suwun")
                    || low.contains("nuhun")
                    || low.contains("nuwun"),
                "unexpected thanks quote: {q}"
            );
            seen_thanks.insert(q);
        }
        assert!(seen_thanks.len() >= 6, "thank-you quotes must vary randomly");

        let dir = std::env::temp_dir().join(format!("info-loker-test-{}", std::process::id()));
        let mut game = GameSession::with_storage(il_platform::LocalFsStorage::new(dir), true);
        game.start_new_run();
        game.run.job_id = "supir_angkot".into();
        game.angkot_stops_today = 3;
        assert!(!game.angkot_overtime());
        game.toggle_overtime();
        assert!(game.angkot_overtime());
        assert_eq!(
            game.transport_goal(),
            crate::transit::berth(ANGKOT_STOPS[game.angkot_target_stop].0)
        );
    }

    #[test]
    fn footstep_surfaces_distinguish_five_grounds() {
        use crate::sfx::{SurfaceKind, surface_at_weather};
        assert_eq!(
            surface_at_weather(10.0, 0.0, false, false),
            SurfaceKind::Asphalt
        );
        assert_eq!(surface_at_weather(10.0, 0.0, false, true), SurfaceKind::Wet);
        assert_eq!(
            surface_at_weather(10.0, -6.2, false, false),
            SurfaceKind::Paving
        );
        assert_eq!(
            surface_at_weather(WARUNG_POS.x, WARUNG_POS.y + 1.4, false, false),
            SurfaceKind::Wood
        );
        assert_eq!(
            surface_at_weather(-45.0, -25.0, false, false),
            SurfaceKind::Grass
        );
    }

    #[test]
    fn red_light_fine_deducts_50k_and_overflows_to_debt() {
        let dir = std::env::temp_dir().join("info-loker-red-fine-test");
        let mut game = GameSession::with_storage(il_platform::LocalFsStorage::new(dir), true);
        game.run.uang = 80_000;
        game.run.utang = 0;
        game.apply_red_light_fine();
        assert_eq!(game.run.uang, 30_000);
        assert_eq!(game.run.utang, 0);
        assert!(game.police_pullover_timer > 2.0);
        assert!(game.toast.contains("50.000"));
        game.apply_red_light_fine();
        assert_eq!(game.run.uang, 0);
        assert_eq!(game.run.utang, 20_000);
    }

    #[test]
    fn police_incident_bust_lifecycle_transitions_cleanly() {
        let mut inc = PoliceIncident::default();
        assert_eq!(inc.phase, PolicePhase::Standby);
        inc.start_player_fine();
        assert_eq!(inc.phase, PolicePhase::PlayerFine);
        assert!(inc.timer > 3.0);
        inc.phase = PolicePhase::Standby;
        let off = Entity::from_bits(99);
        inc.trigger_npc_chase(off, 1.0);
        assert_eq!(inc.phase, PolicePhase::Intercepting);
        assert_eq!(inc.offender, Some(off));
        assert!(inc.pull_pos.x > 10.0 && inc.pull_pos.y < -2.0);
        let cd = inc.next_cooldown();
        assert!((80.0..=132.5).contains(&cd));
    }

    #[test]
    fn citizen_night_schedule_sends_residents_and_vendors_indoors() {
        assert!(!is_citizen_night(9.0, false));
        assert!(!is_citizen_night(19.5, false));
        assert!(is_citizen_night(21.5, false));
        assert!(is_citizen_night(2.0, false));
        // Pedagang gerobak buka sampai 22:30 lalu tutup malam
        assert!(!is_citizen_night(21.5, true));
        assert!(is_citizen_night(23.0, true));
        assert!(is_citizen_night(4.0, true));
    }

    #[test]
    fn car_seat_variants_keep_tallest_driver_head_below_roof() {
        let tallest_drive_head = 1.418_f32;
        for v in 0..6 {
            let seat = crate::parking::car_seat_for_variant(v);
            let roof_h = if v >= 3 { 1.88_f32 } else { 1.58_f32 };
            assert!(
                seat.y >= 0.09,
                "variant {v} seat y={:.3} too low (shoes poke below sill)",
                seat.y
            );
            assert!(
                seat.y + tallest_drive_head < roof_h - 0.05,
                "variant {v} head {:.3} too close to roof {:.3}",
                seat.y + tallest_drive_head,
                roof_h
            );
        }
    }
}

#[derive(Component)]
pub struct SidewalkNpc {
    pub detour: crate::steering::Detour,
    pub z_walk: f32,
    pub velocity: Vec2,
    pub blocked_time: f32,
    pub stroll_timer: f32,
    pub routine: Routine,
    pub pause: f32,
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
    pub trip: crate::parking::Trip,
    pub is_car: bool,
    pub scenario: crate::parking::ParkScenario,
    pub prepaid: bool,
    pub state: ParkState,
    pub timer: f32,
    pub countdown: f32,
    pub max_countdown: f32,
    pub skipped_attendant: bool,
    pub speech: String,
    pub speech_timer: f32,
    pub angry: bool,
    pub target_pos: Vec2,
}

#[cfg(test)]
pub(crate) fn entry_z(car: bool) -> f32 {
    if car { 10.02 } else { 8.94 }
}

impl ParkableMotor {
    pub fn pending(&self) -> bool {
        self.state == ParkState::Arriving && self.timer > 0.
    }

    pub fn reset(&mut self) -> Transform {
        let (state, tf) = initial_motor_pose(self.bay_idx, self.target_pos.x);
        self.state = state;
        self.timer = 0.;
        self.prepaid = false;
        self.trip = crate::parking::Trip::start(self.bay_idx, self.trip.customer);
        self.countdown = 60.;
        self.max_countdown = 60.;
        self.skipped_attendant = false;
        self.angry = false;
        self.speech.clear();
        self.speech_timer = 0.;
        tf
    }
}

fn initial_motor_pose(idx: usize, x: f32) -> (ParkState, Transform) {
    let (_, _, car) = PARKING_BAYS[idx];
    let body = if car { Body::Van } else { Body::Bike };
    let (p, yaw) = crate::parking::arrival(x, crate::parking::start_distance(idx));
    (ParkState::Arriving, body.pose(p, yaw))
}

#[derive(Component)]
pub struct AngkotStopMarker(usize);

#[derive(Component, Default)]
pub struct FollowCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    yaw_target: f32,
    pitch_target: f32,
    smooth_init: bool,
    arm: f32,
    zoom: f32,
    focus_y: Option<f32>,
    focus_xz: Option<Vec2>,
}

#[derive(Component)]
pub struct ObjectiveBeacon;

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct SkyFill;

#[derive(Component)]
pub struct NightLampLight;

#[derive(Component)]
pub struct NearbyInteract(pub Option<(Interact, String, Option<Entity>)>);

#[derive(Resource, Default)]
pub struct WorldColliders {
    pub boxes: Vec<ColliderBox>,
}

const CAM_RADIUS: f32 = 0.40;

#[allow(clippy::too_many_arguments)]
pub fn setup_world(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shafts: ResMut<Assets<crate::procedural::ShaftMat>>,
    mut images: ResMut<Assets<Image>>,
    mut skies: ResMut<Assets<Sky>>,
    appearance: Res<crate::creator::HeroAppearance>,
) {
    // Muat bank animasi NPC + hanya gender hero yang aktif (hemat 25+ MB parse saat boot!)
    let mut initial_models: Vec<(&'static str, &'static str)> = CHAR_MODELS
        .iter()
        .copied()
        .filter(|&(k, _)| {
            k != "hero_ibot" && k != "hero_creator_male" && k != "hero_creator_female"
        })
        .collect();
    initial_models.push((appearance.model_key(), appearance.model_path()));
    let bank = load_char_anim_bank(&asset_server, &mut graphs, &initial_models);
    commands.insert_resource(bank);

    let tex = build_textures(&mut images);
    let env_set = crate::textures::build_env_cubemaps(&mut images);
    let colliders = build_district_colliders();
    commands.insert_resource(WorldColliders { boxes: colliders });
    commands.insert_resource(env_set.clone());

    // 1. Permukaan kota presisi (ground, aspal, trotoar kanstin hitam-putih, conblock parkir!)
    spawn_roads_and_ground(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut images,
        &mut shafts,
        &tex,
    );

    // 2. Bangunan & properti Sculta `.glb` + signage nyata + properti hidup + awan + siluet kota
    crate::local::spawn_stops(
        &mut commands,
        &asset_server,
        &mut meshes,
        &mut materials,
        &tex,
    );
    spawn_sculta_district(&mut commands, &asset_server, &mut meshes, &mut materials);
    spawn_signage_and_life_props(&mut commands, &asset_server, &mut meshes, &mut materials);
    spawn_horizon_backdrop(
        &mut commands,
        &mut meshes,
        &mut materials,
        &asset_server,
        &tex,
    );
    spawn_indonesian_landmarks(
        &mut commands,
        &asset_server,
        &mut meshes,
        &mut materials,
        &tex,
    );

    // Pepohonan dan semak Blender + bak pohon beton rapi, rambu CC0 Quaternius
    spawn_tropical_foliage(&mut commands, &asset_server, &mut meshes, &mut materials);

    // 4. Kendaraan: Angkot biru (`[F]`), Ambulans (`[F]`/`[G]` sirene), lima jenis motor
    let angkot_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/angkot.glb"));
    let amb_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/ambulans.glb"));
    let motor_variants = ["matic", "listrik", "klasik", "cruiser", "bebek"].map(|name| {
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/kota/{name}.glb")))
    });

    let angkot_decal_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/angkot_rear.png")),
        emissive: LinearRgba::new(0.04, 0.12, 0.14, 1.0),
        perceptual_roughness: 0.55,
        ..default()
    });
    let angkot_decal_mesh = meshes.add(Rectangle::new(1.18, 0.36));
    let tail_mesh = meshes.add(Cuboid::new(0.14, 0.22, 0.04));
    let head_mesh = meshes.add(Cuboid::new(0.32, 0.14, 0.04));
    let tail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.12, 0.08),
        emissive: LinearRgba::new(8.5, 0.45, 0.30, 1.0),
        unlit: true,
        ..default()
    });
    let head_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.94, 0.78),
        emissive: LinearRgba::new(5.5, 4.6, 2.8, 1.0),
        unlit: true,
        ..default()
    });

    let ay = ground_height(ANGKOT_BAY_POS.x, ANGKOT_BAY_POS.y);
    commands
        .spawn((
            PlayerAngkot,
            Body::Angkot,
            Machine::van(),
            WorldAssetRoot(angkot_scene.clone()),
            Transform::from_xyz(ANGKOT_BAY_POS.x, ay, ANGKOT_BAY_POS.y)
                .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(angkot_decal_mesh.clone()),
                MeshMaterial3d(angkot_decal_mat.clone()),
                Transform::from_xyz(0.0, 1.50, 2.151),
            ));
            for sx in [-0.752_f32, 0.752] {
                r.spawn((
                    Mesh3d(tail_mesh.clone()),
                    MeshMaterial3d(tail_mat.clone()),
                    Transform::from_xyz(sx, 0.805, 2.145),
                ));
            }
            for sx in [-0.658_f32, 0.658] {
                r.spawn((
                    Mesh3d(head_mesh.clone()),
                    MeshMaterial3d(head_mat.clone()),
                    Transform::from_xyz(sx, 0.884, -2.145),
                ));
            }
            r.spawn((
                VehicleHeadlight,
                PointLight {
                    color: Color::srgb(1.0, 0.94, 0.78),
                    intensity: 0.0,
                    range: 22.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 1.05, -3.2),
            ));
        });

    // Ambulans interaktif di depan Klinik Harapan (dilengkapi lampu sirene merah/biru!)
    let ky = ground_height(KLINIK_POS.x, -8.6);
    commands
        .spawn((
            PlayerAmbulans,
            Body::Ambulance,
            Machine::van(),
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
                Transform::from_xyz(-0.304, 2.406, -1.02),
            ));
            r.spawn((
                SirenLight { is_red: false },
                PointLight {
                    color: Color::srgb(0.14, 0.42, 1.0),
                    intensity: 0.0,
                    range: 16.0,
                    ..default()
                },
                Transform::from_xyz(0.304, 2.406, -1.02),
            ));
            let amb_rear_mat = materials.add(StandardMaterial {
                base_color_texture: Some(asset_server.load("textures/ambulans_rear.png")),
                emissive: LinearRgba::new(0.08, 0.04, 0.04, 1.0),
                perceptual_roughness: 0.45,
                ..default()
            });
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(1.36, 0.86))),
                MeshMaterial3d(amb_rear_mat),
                Transform::from_xyz(0.0, 1.56, 2.151),
            ));
            r.spawn((
                VehicleHeadlight,
                PointLight {
                    color: Color::srgb(1.0, 0.95, 0.84),
                    intensity: 0.0,
                    range: 24.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 1.10, -3.2),
            ));
        });

    // Parkir di halaman kos, jalur ke pintu tetap terbuka.
    for (idx, &(mx, mz, yaw)) in [
        (-14.89_f32, -8.86_f32, 0.08_f32),
        (-16.83, -8.77, 0.035),
        (-20.97, -8.92, -0.08),
    ]
    .iter()
    .enumerate()
    {
        let idx = [4, 1, 2][idx];
        commands.spawn((
            Body::Bike,
            Machine::bike(idx),
            WorldAssetRoot(motor_variants[idx].clone()),
            Body::Bike.pose(Vec2::new(mx, mz), yaw),
        ));
    }

    let car_variants = [
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_bakpao.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_hatch_sport.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_ev_kompak.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_suv_kotak.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_mpv_mewah.glb")),
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_ev_mpv.glb")),
    ];
    let dbg_mode = std::env::var("INFO_LOKER_DEBUG").unwrap_or_default();
    let police_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_polisi.glb"));
    // Lalu lintas dinamis per distrik: 2 (Gang) -> 5 (Pasar) -> 6 (Arteri) -> 10 (Simpang macet!)
    let mut police_debug_offender: Option<Entity> = None;
    for (slot, (mut x, mut lane, speed)) in TRAFFIC_STARTS.into_iter().enumerate() {
        let minibus = slot % 4 == 0;
        let car_v = slot % car_variants.len();
        let model = if minibus {
            angkot_scene.clone()
        } else {
            car_variants[car_v].clone()
        };
        let is_debug_offender = dbg_mode == "polisi" && slot == 1;
        if is_debug_offender {
            x = -16.8;
            lane = 3.55;
        }
        let ent = commands
            .spawn((
                Body::Van,
                if minibus {
                    Machine::van()
                } else {
                    Machine::car()
                },
                AmbientTraffic {
                    z_lane: lane,
                    velocity: if is_debug_offender { 0.0 } else { speed },
                    speed,
                    min_x: -(GATEWAY_EDGE - 0.8),
                    max_x: GATEWAY_EDGE - 0.8,
                    horn_cd: 0.0,
                    is_minibus: minibus,
                    red_runner: is_debug_offender,
                    pulled_over: is_debug_offender,
                },
                DistrictTraffic { slot },
                DistrictHidden(false),
                WorldAssetRoot(model),
                Visibility::Visible,
                Body::Van.pose(
                    Vec2::new(x, lane),
                    -speed.signum() * std::f32::consts::FRAC_PI_2,
                ),
            ))
            .with_children(|r| {
                // Pengemudi RHD beragam (tanpa helm proyek di dalam mobil kompak agar kepala tidak menyentuh plafon!)
                let (drv_key, drv_path) =
                    CHAR_MODELS[[0, 6, 8, 4, 9, 7, 10, 11, 1, 12, 3, 13][slot % 12]];
                let drv_seat = if minibus {
                    crate::parking::VAN_SEAT
                } else {
                    crate::parking::car_seat_for_variant(car_v)
                };
                r.spawn((
                    CharAnimState::new(drv_key, AnimClip::Drive),
                    Transform::from_translation(drv_seat),
                    Visibility::Inherited,
                ))
                .with_children(|d| {
                    d.spawn((
                        WorldAssetRoot(
                            asset_server.load(GltfAssetLabel::Scene(0).from_asset(drv_path)),
                        ),
                        Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                    ));
                });
                if !minibus {
                    return;
                }
                r.spawn((
                    Mesh3d(angkot_decal_mesh.clone()),
                    MeshMaterial3d(angkot_decal_mat.clone()),
                    Transform::from_xyz(0.0, 1.50, 2.151),
                ));
                for sx in [-0.752_f32, 0.752] {
                    r.spawn((
                        Mesh3d(tail_mesh.clone()),
                        MeshMaterial3d(tail_mat.clone()),
                        Transform::from_xyz(sx, 0.805, 2.145),
                    ));
                }
                for sx in [-0.658_f32, 0.658] {
                    r.spawn((
                        Mesh3d(head_mesh.clone()),
                        MeshMaterial3d(head_mat.clone()),
                        Transform::from_xyz(sx, 0.884, -2.145),
                    ));
                }
            })
            .id();
        if is_debug_offender {
            police_debug_offender = Some(ent);
        }
    }

    // Unit Patroli Polantas: mobil patroli `mobil_polisi.glb` + lampu strobo biru/merah + petugas `npc_polisi.glb`!
    let (pol_pos, pol_yaw, off_pos, off_yaw, off_clip) = if dbg_mode == "polisi" {
        (
            Vec2::new(-11.2, 3.55),
            std::f32::consts::FRAC_PI_2,
            Vec2::new(-17.0, 4.90),
            std::f32::consts::PI,
            AnimClip::IdleTalk,
        )
    } else {
        (
            POLICE_POST,
            POLICE_POST_YAW,
            POLICE_OFFICER_POST,
            -0.35,
            AnimClip::Idle,
        )
    };
    commands
        .spawn((
            PoliceCar,
            Body::Van,
            Machine::car(),
            WorldAssetRoot(police_scene),
            Body::Van.pose(pol_pos, pol_yaw),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                PoliceStrobe { is_red: false },
                PointLight {
                    color: Color::srgb(0.10, 0.44, 1.0),
                    intensity: 0.0,
                    range: 18.0,
                    ..default()
                },
                Transform::from_xyz(-0.34, 1.92, 0.18),
            ));
            r.spawn((
                PoliceStrobe { is_red: true },
                PointLight {
                    color: Color::srgb(1.0, 0.12, 0.14),
                    intensity: 0.0,
                    range: 18.0,
                    ..default()
                },
                Transform::from_xyz(0.34, 1.92, 0.18),
            ));
            r.spawn((
                VehicleHeadlight,
                PointLight {
                    color: Color::srgb(1.0, 0.96, 0.86),
                    intensity: 0.0,
                    range: 20.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.95, -2.9),
            ));
        });
    commands
        .spawn((
            PoliceOfficer,
            Body::Person,
            CharAnimState::new("polisi", off_clip),
            Transform::from_xyz(off_pos.x, ground_height(off_pos.x, off_pos.y), off_pos.y)
                .with_rotation(Quat::from_rotation_y(off_yaw)),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                WorldAssetRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("models/kota/npc_polisi.glb")),
                ),
                Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
        });
    if dbg_mode == "polisi" {
        commands.insert_resource(PoliceIncident {
            phase: PolicePhase::Citing,
            timer: 14.0,
            cooldown: 90.0,
            offender: police_debug_offender,
            pull_pos: Vec2::new(-16.8, 3.55),
            pull_yaw: std::f32::consts::FRAC_PI_2,
            offender_dir: -1.0,
            waypoint_idx: 2,
            rng: il_core::Rng::new(0x504F_4C49_5349),
        });
    }

    // 4 kendaraan jalur Utara-Selatan (LHT: Selatan +Z di x=+2.35, Utara -Z di x=-2.35) yang patuh APILL!
    let ns_starts: [(f32, f32, f32, usize, usize); 4] = [
        (2.35, -15.5, 6.0, 2, 0),
        (-2.35, 16.0, -6.2, 3, 4),
        (2.35, -52.0, 6.5, 5, 2),
        (-2.35, 54.0, -5.8, 7, 5),
    ];
    for (idx, (lane_x, z_pos, speed, slot, car_i)) in ns_starts.into_iter().enumerate() {
        let yaw = if speed > 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        };
        commands
            .spawn((
                Body::Van,
                Machine::car(),
                NorthSouthTraffic,
                AmbientTraffic {
                    z_lane: lane_x,
                    velocity: speed,
                    speed,
                    min_x: -(GATEWAY_EDGE - 2.5),
                    max_x: GATEWAY_EDGE - 2.5,
                    horn_cd: 0.0,
                    is_minibus: false,
                    red_runner: false,
                    pulled_over: false,
                },
                DistrictTraffic { slot },
                DistrictHidden(false),
                WorldAssetRoot(car_variants[car_i % car_variants.len()].clone()),
                Visibility::Visible,
                Body::Van.pose(Vec2::new(lane_x, z_pos), yaw),
            ))
            .with_children(|r| {
                let (drv_key, drv_path) = CHAR_MODELS[[8, 11, 9, 12][idx % 4]];
                r.spawn((
                    CharAnimState::new(drv_key, AnimClip::Drive),
                    Transform::from_translation(crate::parking::car_seat_for_variant(car_i)),
                    Visibility::Inherited,
                ))
                .with_children(|d| {
                    d.spawn((
                        WorldAssetRoot(
                            asset_server.load(GltfAssetLabel::Scene(0).from_asset(drv_path)),
                        ),
                        Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                    ));
                });
            });
    }

    // Motor parkir harian di depan deretan ruko kanan-kiri (bebas jalur pejalan kaki!)
    for (idx, (mx, mz, myaw)) in [
        (-18.2_f32, 8.95_f32, 0.14_f32),
        (-24.2, 8.95, -0.10),
        (17.8, -8.95, std::f32::consts::PI + 0.08),
        (24.5, -8.95, std::f32::consts::PI - 0.12),
    ]
    .into_iter()
    .enumerate()
    {
        commands.spawn((
            Body::Bike,
            Machine::bike((idx + 2) % motor_variants.len()),
            WorldAssetRoot(motor_variants[(idx + 2) % motor_variants.len()].clone()),
            Body::Bike.pose(Vec2::new(mx, mz), myaw),
        ));
    }

    // Motor parkir liar ekstra di bahu apron (aktif pada distrik tier 3: Pasar Mangga Muda / Simpang!)
    for (idx, (mx, mz, myaw)) in [
        (-25.4_f32, 8.85_f32, 0.12_f32),
        (-27.2, 8.85, -0.08),
        (31.2, -8.85, std::f32::consts::PI + 0.15),
        (-13.35, 8.85, 0.05),
    ]
    .into_iter()
    .enumerate()
    {
        commands.spawn((
            Body::Bike,
            DistrictCrowd { min_tier: 3 },
            DistrictHidden(false),
            WorldAssetRoot(motor_variants[idx % motor_variants.len()].clone()),
            Visibility::Visible,
            Body::Bike.pose(Vec2::new(mx, mz), myaw),
        ));
    }
    let dbg_park = std::env::var("INFO_LOKER_DEBUG").unwrap_or_default();
    let mut car_n = 0_usize;
    for (i, &(bay_pos, bay_yaw, is_car)) in PARKING_BAYS.iter().enumerate() {
        let (initial, mut transform) = initial_motor_pose(i, bay_pos.x);
        let state;
        let mut timer = 0.0_f32;
        let mut countdown = 60.0_f32;
        let mut speech = String::new();
        let mut speech_timer = 0.0_f32;
        let mut angry = false;
        if matches!(dbg_park.as_str(), "pelanggan" | "pintu") && (i == 4 || i == 3) {
            state = ParkState::MovingIn;
        } else if matches!(
            dbg_park.as_str(),
            "parkir"
                | "parkir_malam"
                | "malam_kopdus"
                | "parkir_angry"
                | "car_seated"
                | "bike_rider"
                | "marshal"
        ) {
            match i {
                0 => {
                    state = ParkState::WaitingToPark;
                    countdown = 46.0;
                }
                1 => {
                    state = ParkState::WaitingToExit;
                    countdown = 19.0;
                    transform = Transform::from_xyz(
                        bay_pos.x,
                        ground_height(bay_pos.x, bay_pos.y),
                        bay_pos.y,
                    )
                    .with_rotation(Quat::from_rotation_y(bay_yaw));
                }
                2 => {
                    state = ParkState::WaitingToPark;
                    countdown = if dbg_park == "parkir_angry" {
                        14.0
                    } else {
                        36.0
                    };
                    transform =
                        Transform::from_xyz(bay_pos.x, ground_height(bay_pos.x, 11.4), 11.4)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI));
                    if dbg_park == "parkir_angry" {
                        speech = "woi tukang parkir pea mana ini??".into();
                        speech_timer = 99.0;
                        angry = true;
                    }
                }
                3 => {
                    state = ParkState::Parked;
                    timer = 14.0;
                    transform = Transform::from_xyz(
                        bay_pos.x,
                        ground_height(bay_pos.x, bay_pos.y),
                        bay_pos.y,
                    )
                    .with_rotation(Quat::from_rotation_y(bay_yaw));
                }
                4 => {
                    state = ParkState::WaitingToPark;
                    countdown = 52.0;
                }
                5 => {
                    state = ParkState::Parked;
                    timer = 18.0;
                    transform = Transform::from_xyz(
                        bay_pos.x,
                        ground_height(bay_pos.x, bay_pos.y),
                        bay_pos.y,
                    )
                    .with_rotation(Quat::from_rotation_y(bay_yaw));
                }
                _ => {
                    state = ParkState::Arriving;
                    timer = 3.0 + i as f32 * 4.0;
                }
            }
        } else {
            state = initial;
        }
        let body = if is_car { Body::Van } else { Body::Bike };
        if matches!(state, ParkState::WaitingToPark | ParkState::MovingIn) {
            transform = body.pose(Vec2::new(bay_pos.x, 11.4), bay_yaw);
        }
        let (key, path) = CHAR_MODELS[[0, 8, 9, 10, 11, 12][i % 6]];
        let customer = commands
            .spawn((
                Body::Person,
                crate::parking::Customer::default(),
                CharAnimState::new(
                    key,
                    if is_car {
                        AnimClip::Drive
                    } else {
                        AnimClip::Ride
                    },
                ),
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|root| {
                root.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            })
            .id();
        let machine = if is_car {
            Machine::car()
        } else {
            Machine::bike(i % motor_variants.len())
        };
        let scene = if is_car {
            let s = car_variants[car_n % car_variants.len()].clone();
            car_n += 1;
            s
        } else {
            motor_variants[i % motor_variants.len()].clone()
        };
        let scenario = if session.debug_mode {
            crate::parking::ParkScenario::PayOnExit
        } else {
            crate::parking::ParkScenario::roll(&mut session, is_car)
        };
        if !session.debug_mode && i > 0 && state == ParkState::Arriving {
            timer =
                crate::parking::next_arrival_delay(&mut session, is_car) * (0.4 + i as f32 * 0.2);
        }
        let max_countdown = if session.debug_mode {
            60.0
        } else {
            countdown.max(1.0)
        };
        let ent = commands.spawn((
            body,
            machine,
            ParkableMotor {
                bay_idx: i,
                trip: crate::parking::Trip::new(i, customer, state),
                is_car,
                scenario,
                prepaid: false,
                state,
                timer,
                countdown,
                max_countdown,
                skipped_attendant: false,
                speech,
                speech_timer,
                angry,
                target_pos: bay_pos,
            },
            WorldAssetRoot(scene),
            Visibility::Inherited,
            transform,
        ));
        if !is_car {
            let parent = ent.id();
            commands.entity(parent).with_children(|r| {
                r.spawn((
                    crate::parking::Helmet,
                    WorldAssetRoot(
                        asset_server
                            .load(GltfAssetLabel::Scene(0).from_asset("models/kota/helm.glb")),
                    ),
                    Transform::default(),
                ));
            });
        }
    }

    // Penanda halte angkot (ring hijau pipih tepat di dalam trotoar, tidak tumpah ke kanstin!)
    let stop_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.16, 0.86, 0.48, 0.90),
        emissive: LinearRgba::new(0.10, 0.55, 0.28, 1.0),
        cull_mode: None,
        ..default()
    });
    let stop_mesh = meshes.add(Annulus::new(0.76, 0.96));
    for (i, &(pos, _)) in ANGKOT_STOPS.iter().enumerate() {
        commands.spawn((
            AngkotStopMarker(i),
            Mesh3d(stop_mesh.clone()),
            MeshMaterial3d(stop_mat.clone()),
            Transform::from_xyz(pos.x, SIDEWALK_Y + 0.015, pos.y)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        ));
    }

    // 5. 15 NPC manusia beranimasi asli (UAL1 baked clips!)
    spawn_animated_npcs(&mut commands, &asset_server);

    // 6. Penanda panah emas ringkas di atas target misi aktif
    commands.spawn((
        ObjectiveBeacon,
        Mesh3d(meshes.add(Cone::new(0.26, 0.68).mesh().resolution(4).build())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.16),
            emissive: LinearRgba::new(2.0, 1.4, 0.12, 1.0),
            ..default()
        })),
        Transform::from_xyz(BOARD_POS.x, 3.6, BOARD_POS.y)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
    ));

    // 7. Karakter pemain utama realistis CC0 MPFB2 (bisa dikustom ala GTA 5 di Studio Dukcapil!)
    let sp = session.player_pos;
    let py = ground_height(sp.x, sp.y);
    let initial_hero_clip = match dbg_park.as_str() {
        "marshal" => AnimClip::Marshal,
        "hero_back" => AnimClip::Walk,
        _ => AnimClip::Idle,
    };
    commands
        .spawn((
            Player,
            CharAnimState::new(appearance.model_key(), initial_hero_clip),
            NearbyInteract(None),
            Transform::from_xyz(sp.x, py, sp.y)
                .with_rotation(Quat::from_rotation_y(session.player_yaw)),
            Visibility::Visible,
        ))
        .with_children(|root| {
            root.spawn((
                crate::creator::PlayerModelSlot,
                WorldAssetRoot(
                    asset_server.load(GltfAssetLabel::Scene(0).from_asset(appearance.model_path())),
                ),
                Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
        });

    // Mode cepat & tajam saat mulai (2 cascade shadow, SMAA Medium, tanpa SSAO/ContactShadows
    // sehingga pipeline shader jauh lebih sedikit & boot cepat). Tekan [F8] untuk Ultra Detail!
    commands.spawn((
        SunLight,
        DirectionalLight {
            illuminance: 20_000.0,
            shadow_maps_enabled: true,
            contact_shadows_enabled: false,
            shadow_depth_bias: 0.006,
            shadow_normal_bias: 0.45,
            color: Color::srgb(1.0, 0.92, 0.78),
            ..default()
        },
        sun_cascades(false),
        Transform::from_xyz(34.0, 48.0, 38.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Sky fill dinonaktifkan saat outdoors karena AtmosphereEnvironmentMapLight
    // menyediakan pantulan & diffuse skylight fisik omnidirectional tanpa matahari ganda.
    commands.spawn((
        SkyFill,
        DirectionalLight {
            color: Color::srgb(0.84, 0.91, 1.),
            shadow_maps_enabled: false,
            illuminance: 0.,
            ..default()
        },
        Transform::from_xyz(-28., 42., 31.).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // [diag] test SSAO + ContactShadows + SMAA + CAS + 4K shadows without Atmosphere

    let sky_mat = skies.add(Sky {
        horizon: LinearRgba::WHITE,
        climate: Vec4::ZERO,
    });
    commands.insert_resource(SkyDomeMat(sky_mat.clone()));
    commands.spawn((
        bevy::light::NotShadowCaster,
        Mesh3d(meshes.add(crate::procedural::build_sky_dome())),
        MeshMaterial3d(sky_mat),
        Transform::IDENTITY,
    ));

    commands.spawn((
        (
            Camera3d::default(),
            Hdr,
            Msaa::Off,
            Smaa {
                preset: SmaaPreset::Medium,
            },
            ContrastAdaptiveSharpening {
                enabled: true,
                sharpening_strength: 0.28,
                denoise: true,
            },
            ShadowFilteringMethod::Hardware2x2,
            EnvironmentMapLight {
                diffuse_map: env_set.day.diffuse.clone(),
                specular_map: env_set.day.specular.clone(),
                intensity: 680.0,
                rotation: Quat::IDENTITY,
                affects_lightmapped_mesh_diffuse: true,
            },
        ),
        (
            NoIndirectDrawing,
            Tonemapping::AcesFitted,
            ColorGrading::default(),
            Bloom {
                intensity: 0.06,
                low_frequency_boost: 0.45,
                prefilter: BloomPrefilter {
                    threshold: 1.05,
                    threshold_softness: 0.25,
                },
                ..Bloom::NATURAL
            },
            DistanceFog {
                color: Color::srgb(0.68, 0.80, 0.92),
                falloff: FogFalloff::ExponentialSquared { density: 0.0040 },
                ..default()
            },
            FollowCamera {
                yaw: if session.player_pos.y > 9. {
                    -0.52
                } else {
                    -0.89
                },
                pitch: 0.128,
                yaw_target: if session.player_pos.y > 9. {
                    -0.52
                } else {
                    -0.89
                },
                pitch_target: 0.128,
                smooth_init: true,
                arm: 0.,
                zoom: 0.,
                focus_y: None,
                focus_xz: None,
                distance: if session.player_pos.y > 9. { 6.6 } else { 4.55 },
            },
            Transform::from_xyz(sp.x - 5.4, py + 2.3, sp.y + 1.4)
                .looking_at(Vec3::new(sp.x + 4.8, py + 1.55, sp.y - 1.5), Vec3::Y),
        ),
    ));
}

fn sun_cascades(full: bool) -> bevy::light::CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: if full { 4 } else { 2 },
        minimum_distance: 0.4,
        first_cascade_far_bound: if full { 10. } else { 14. },
        maximum_distance: if full { 95. } else { 45. },
        overlap_proportion: 0.25,
    }
    .build()
}

fn detail_passes() -> impl Bundle {
    (
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
            radius: 0.65,
            constant_object_thickness: 0.25,
        },
        ContactShadows {
            linear_steps: 12,
            thickness: 0.08,
            length: 0.28,
        },
    )
}

/// Keep nearby shadows, daylight and antialiasing on slower GPUs.
pub fn toggle_detail(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    camera: Query<(Entity, Has<ContactShadows>), With<FollowCamera>>,
    sun: Query<Entity, With<SunLight>>,
) {
    if !keys.just_pressed(KeyCode::F8) {
        return;
    }
    let Ok((id, high)) = camera.single() else {
        return;
    };
    for entity in &sun {
        commands.entity(entity).insert(sun_cascades(!high));
    }
    if high {
        commands
            .entity(id)
            .remove::<(ScreenSpaceAmbientOcclusion, ContactShadows)>();
        session.toast = "Grafis ringan aktif. [F8] untuk detail penuh.".into();
    } else {
        commands.entity(id).insert(detail_passes());
        session.toast = "Detail penuh aktif. [F8] untuk grafis ringan.".into();
    }
}

pub(crate) fn tile_cuboid_uv(sx: f32, sy: f32, sz: f32, tile_m: f32) -> Mesh {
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
        mesh.generate_tangents()
            .expect("non-degenerate tiled cuboid UVs");
    }
    mesh
}

fn spawn_roads_and_ground(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    shafts: &mut Assets<crate::procedural::ShaftMat>,
    tex: &crate::textures::ProceduralTextures,
) {
    // Terrain prosedural 560×560 m dengan fBM vertex noise displacement + PBR normal/roughness
    commands.spawn((
        Mesh3d(meshes.add(crate::procedural::build_displaced_terrain())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(tex.ground_albedo.clone()),
            normal_map_texture: Some(tex.ground_normal.clone()),
            metallic_roughness_texture: Some(tex.ground_roughness.clone()),
            metallic: 0.0,
            perceptual_roughness: 1.0,
            ..default()
        })),
    ));
    // Bukit siluet cakrawala berlapis noise
    commands.spawn((
        Mesh3d(meshes.add(crate::procedural::build_distant_ridge())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.98,
            ..default()
        })),
    ));
    // Rumput instanced (180 rumpun berbagi 1 mesh + 1 material), genangan air & sinar lampu
    crate::procedural::spawn_instanced_foliage(commands, meshes, materials);
    crate::procedural::spawn_water_puddles(commands, meshes, materials);
    crate::procedural::spawn_lamp_shafts(commands, meshes, shafts);

    let asphalt_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.asphalt_albedo.clone()),
        normal_map_texture: Some(tex.asphalt_normal.clone()),
        metallic_roughness_texture: Some(tex.asphalt_roughness.clone()),
        metallic: 0.0,
        perceptual_roughness: 1.0,
        reflectance: 0.65,
        ..default()
    });
    commands.insert_resource(AsphaltMat(asphalt_mat.clone()));
    let sidewalk_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.conblock_albedo.clone()),
        normal_map_texture: Some(tex.conblock_normal.clone()),
        metallic_roughness_texture: Some(tex.conblock_roughness.clone()),
        metallic: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    });
    let curb_black = materials.add(Color::srgb(0.14, 0.14, 0.15));
    let curb_white = materials.add(Color::srgb(0.88, 0.86, 0.82));
    let stripe_yellow = materials.add(Color::srgb(0.95, 0.78, 0.18));

    // Aspal Jalan Utama (East-West) & Jalan Pasar (North-South) menerus mulus melewati gerbang kota hingga kabut pegunungan (±240 m)!
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(480.0, ROAD_Y, ROAD_HALF_W * 2.0, 10.0))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, ROAD_Y * 0.5, 0.0),
    ));
    for z in [-122.5, 122.5] {
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(10., ROAD_Y, 235., 10.))),
            MeshMaterial3d(asphalt_mat.clone()),
            Transform::from_xyz(0., ROAD_Y * 0.5, z),
        ));
    }
    for &[ax, az, bx, bz, r] in crate::district::lanes() {
        let delta = Vec2::new(bx - ax, bz - az);
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(r * 2., 0.02, delta.length() + 0.08, 4.))),
            MeshMaterial3d(asphalt_mat.clone()),
            Transform::from_xyz((ax + bx) * 0.5, 0.01, (az + bz) * 0.5)
                .with_rotation(Quat::from_rotation_y(delta.x.atan2(delta.y))),
        ));
    }

    // Marka kuning putus-putus & zebra cross tepat di atas aspal (menerus sampai jalan lintas luar kota!)
    let dash = meshes.add(Cuboid::new(2.8, 0.015, 0.22));
    for i in -34..=34 {
        let x = i as f32 * 6.5;
        if x.abs() > 7.5 && (x - SPEED_BUMP_X).abs() > 2.2 {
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

    // Complete both north/south pedestrian crossings on the main street.
    let cross = meshes.add(Cuboid::new(2.54, 0.01, 0.60));
    for x in [-6.43, 6.43] {
        for j in -3..=3 {
            commands.spawn((
                Mesh3d(cross.clone()),
                MeshMaterial3d(curb_white.clone()),
                Transform::from_xyz(x, ROAD_Y + 0.006, j as f32 * 1.27),
            ));
        }
    }

    // Garis berhenti (stop line) putih tebal + garis pembatas lajur solid menjelang simpang APILL
    let stop_ew = meshes.add(Cuboid::new(0.42, 0.014, ROAD_HALF_W - 0.35));
    let stop_ns = meshes.add(Cuboid::new(ROAD_HALF_W - 0.35, 0.014, 0.42));
    for &(sx, sz, is_ns) in &[
        (-8.6_f32, -2.5_f32, false),
        (8.6, 2.5, false),
        (2.5, -8.6, true),
        (-2.5, 8.6, true),
    ] {
        commands.spawn((
            Mesh3d(if is_ns {
                stop_ns.clone()
            } else {
                stop_ew.clone()
            }),
            MeshMaterial3d(curb_white.clone()),
            Transform::from_xyz(sx, ROAD_Y + 0.008, sz),
        ));
    }

    // Polisi tidur aspal parabolis tunggal khas Indonesia di x = SPEED_BUMP_X (-26.0)
    // (profil halus cos^2 setinggi 8.5 cm sesuai fisika `district::speed_bump_lift`, celah got kanan-kiri 24 cm)
    spawn_speed_bump(commands, meshes, materials, asphalt_mat.clone());

    // 4 Tiang Lampu Merah (APILL) kantilever 4 arah dengan hitung mundur LED 2-digit Dishub
    spawn_traffic_light_poles(commands, meshes, materials, images);
    // Trotoar paving di keempat sisi jalan + kanstin hitam-putih
    let sw_w = SIDEWALK_OUTER - ROAD_HALF_W;
    for &(cx, cz, sx, sz) in [
        (-6.3, -6.3, sw_w, sw_w),
        (-6.3, 6.3, sw_w, sw_w),
        (6.3, -6.3, sw_w, sw_w),
        (6.3, 6.3, sw_w, sw_w),
        (-68.0_f32, -6.3_f32, 120.8_f32, sw_w),
        (68.0, -6.3, 120.8, sw_w),
        (-68.0, 6.3, 120.8, sw_w),
        (68.0, 6.3, 120.8, sw_w),
        (-6.3, -68.0, sw_w, 120.8),
        (6.3, -68.0, sw_w, 120.8),
        (-6.3, 68.0, sw_w, 120.8),
        (6.3, 68.0, sw_w, 120.8),
    ]
    .iter()
    .chain(APRONS)
    {
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(sx, SIDEWALK_Y, sz, 2.2))),
            MeshMaterial3d(sidewalk_mat.clone()),
            Transform::from_xyz(cx, SIDEWALK_Y * 0.5, cz),
        ));
    }
    // Kanstin hitam-putih dibuat menonjol 4 cm dari tepi trotoar (±5.00 -> ±4.96)
    // dan tertanam ke aspal (y: 0.00..0.142) agar tidak pernah coplanar / z-fighting.
    let curb_h = SIDEWALK_Y + 0.022;
    let curb_seg = meshes.add(Cuboid::new(1.88, curb_h, 0.28));
    for i in -64..=64 {
        let x = i as f32 * 1.9;
        if x.abs() < 7.8 {
            continue;
        }
        let mat = if i % 2 == 0 {
            curb_black.clone()
        } else {
            curb_white.clone()
        };
        if !(50.0..=68.0).contains(&x) {
            // Sisakan jalur masuk landai SPBU Gemah 34.101 di sisi Utara.
            commands.spawn((
                Mesh3d(curb_seg.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(x, curb_h * 0.5, -ROAD_HALF_W - 0.10),
            ));
        }
        if (9.3..=35.2).contains(&x) {
            // Lowered entrance. Keep the painted kerb clear of the turning path.
            continue;
        }
        commands.spawn((
            Mesh3d(curb_seg.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(x, curb_h * 0.5, ROAD_HALF_W + 0.10),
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
    let line_mesh = meshes.add(Cuboid::new(0.11, 0.004, 5.2));
    for lx in [11.65_f32, 14.35, 17.05, 19.75, 22.45, 23.60, 28.00, 32.40] {
        commands.spawn((
            Mesh3d(line_mesh.clone()),
            MeshMaterial3d(curb_white.clone()),
            Transform::from_xyz(lx, PARKING_Y + 0.002, 14.0),
        ));
    }
}

/// Zona Pusat Bisnis (CBD) Kota Gemah Ripah hanya berada di kuadran Timur Laut (`x: 10..165, z: -172..-50`)
/// agar pencakar langit terkumpul realistis seperti kawasan Sudirman/Dago dan TIDAK muncul acak di bukit/kampung!
pub(crate) fn is_cbd_zone(sx: f32, sz: f32) -> bool {
    (10.0..=165.0).contains(&sx) && (-172.0..=-50.0).contains(&sz)
}

/// Validasi tapak gedung latar `osm_skyline::SKYLINE`: harus berada di lembah kota datar (±176 m),
/// bebas jalan utama, gang, koridor tol layang, 5 landmark fungsional, serta rumah/ruko 3D (`plots`).
pub(crate) fn skyline_slot_valid(
    sx: f32,
    sz: f32,
    sw: f32,
    sd: f32,
    plots: &[[f32; 5]],
) -> bool {
    let hw = sw * 0.5;
    let hd = sd * 0.5;
    // Tolak gedung di luar lembah kota datar agar nol pencakar langit tumbuh di lereng bukit!
    if sx.abs() > 176.0 || sz.abs() > 176.0 {
        return false;
    }
    if sx.abs() < hw + SIDEWALK_OUTER + 0.9 || sz.abs() < hd + SIDEWALK_OUTER + 0.9 {
        return false;
    }
    if sx.abs() < 145.0 && (sz - VIADUCT_Z).abs() < hd + 7.4 {
        return false;
    }
    if overlaps_landmark(sx, sz, hw + 1.5, hd + 1.5) {
        return false;
    }
    if !crate::district::lane_clearance(sx, sz, hw.max(hd) * 0.65) {
        return false;
    }
    for &[px, pz, pw, pd, _] in plots {
        if (sx - px).abs() < hw + pw + 1.0 && (sz - pz).abs() < hd + pd + 1.0 {
            return false;
        }
    }
    true
}

fn spawn_horizon_backdrop(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    tex: &crate::textures::ProceduralTextures,
) {
    let fence_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.wall_albedo.clone()),
        normal_map_texture: Some(tex.wall_normal.clone()),
        metallic_roughness_texture: Some(tex.wall_roughness.clone()),
        metallic: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    });
    let coping_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.31, 0.28),
        perceptual_roughness: 0.95,
        ..default()
    });
    let steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.27, 0.30),
        metallic: 0.82,
        perceptual_roughness: 0.28,
        ..default()
    });
    let viaduct_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.wall_albedo.clone()),
        normal_map_texture: Some(tex.wall_normal.clone()),
        metallic_roughness_texture: Some(tex.wall_roughness.clone()),
        base_color: Color::srgb(0.84, 0.82, 0.78),
        metallic: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    });

    // Tembok pagar beton kusam (dengan coping cap!) di sekitar Lahan Parkir KOPDUS
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(0.34, 1.35, 18.0, 2.2))),
        MeshMaterial3d(fence_mat.clone()),
        Transform::from_xyz(PARKING_MAX.x + 0.16, 0.675, 18.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.46, 0.10, 18.2))),
        MeshMaterial3d(coping_mat.clone()),
        Transform::from_xyz(PARKING_MAX.x + 0.16, 1.38, 18.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(3.48, 1.25, 0.34, 2.2))),
        MeshMaterial3d(fence_mat),
        Transform::from_xyz(32.26, 0.625, PARKING_MAX.y + 0.16),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(3.60, 0.10, 0.46))),
        MeshMaterial3d(coping_mat),
        Transform::from_xyz(32.26, 1.28, PARKING_MAX.y + 0.16),
    ));

    // Jalan Layang Kemakmuran (elevated concrete toll viaduct + T-piers + guardrails di z=46)
    // Pilar ditempatkan di luar aspal/trotoar NS (±9,8 m bentang jembatan 19,6 m) & bebas seluruh rumah/gang!
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(280.0, 1.35, 11.6, 8.0))),
        MeshMaterial3d(viaduct_mat.clone()),
        Transform::from_xyz(0.0, 9.2, VIADUCT_Z),
    ));
    for gz in [VIADUCT_Z - 5.65, VIADUCT_Z + 5.65] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(280.0, 0.85, 0.42))),
            MeshMaterial3d(viaduct_mat.clone()),
            Transform::from_xyz(0.0, 10.25, gz),
        ));
    }
    let pier_shaft = meshes.add(Cuboid::new(2.1, 8.8, 2.1));
    let pier_plinth = meshes.add(Cuboid::new(2.75, 0.55, 2.75));
    let pier_cap = meshes.add(Cuboid::new(3.2, 1.15, 10.8));
    let pier_warn_yellow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.78, 0.10),
        perceptual_roughness: 0.52,
        ..default()
    });
    let pier_warn_black = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.12, 0.13),
        perceptual_roughness: 0.65,
        ..default()
    });
    let pier_band = meshes.add(Cuboid::new(2.18, 0.28, 2.18));
    for &px in VIADUCT_PIER_XS {
        commands.spawn((
            Mesh3d(pier_plinth.clone()),
            MeshMaterial3d(viaduct_mat.clone()),
            Transform::from_xyz(px, 0.275, VIADUCT_Z),
        ));
        commands.spawn((
            Mesh3d(pier_shaft.clone()),
            MeshMaterial3d(viaduct_mat.clone()),
            Transform::from_xyz(px, 4.4, VIADUCT_Z),
        ));
        commands.spawn((
            Mesh3d(pier_cap.clone()),
            MeshMaterial3d(viaduct_mat.clone()),
            Transform::from_xyz(px, 8.35, VIADUCT_Z),
        ));
        // Belang peringatan kuning-hitam Dishub pada 2 pilar pengapit jalan NS (±9,8 m)
        if px.abs() < 12.0 {
            for b in 0..3 {
                commands.spawn((
                    Mesh3d(pier_band.clone()),
                    MeshMaterial3d(if b % 2 == 0 {
                        pier_warn_yellow.clone()
                    } else {
                        pier_warn_black.clone()
                    }),
                    Transform::from_xyz(px, 0.74 + b as f32 * 0.28, VIADUCT_Z),
                ));
            }
        }
        commands.spawn((
            NightLampLight,
            PointLight {
                color: Color::srgb(1.0, 0.84, 0.56),
                intensity: 0.0,
                range: 20.0,
                ..default()
            },
            Transform::from_xyz(px, 12.2, VIADUCT_Z - 5.8),
        ));
    }

    // Rambu hijau penunjuk arah overhead (Gantry) di x=39.0 (bersih di luar pintu masuk KOPDUS!)
    let gantry_sign_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/sign_gantry.png")),
        emissive: LinearRgba::new(0.06, 0.16, 0.09, 1.0),
        perceptual_roughness: 0.55,
        ..default()
    });
    for gz in [-6.8_f32, 6.8] {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.18, 7.6))),
            MeshMaterial3d(steel_mat.clone()),
            Transform::from_xyz(39.0, 3.8, gz),
        ));
    }
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.32, 0.36, 14.0))),
        MeshMaterial3d(steel_mat.clone()),
        Transform::from_xyz(39.0, 7.25, 0.0),
    ));
    let gsign_mesh = meshes.add(Rectangle::new(9.2, 2.30));
    // Menghadap Barat (-X) & Timur (+X)
    commands.spawn((
        Mesh3d(gsign_mesh.clone()),
        MeshMaterial3d(gantry_sign_mat.clone()),
        Transform::from_xyz(38.72, 6.95, 0.0)
            .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
    ));
    commands.spawn((
        Mesh3d(gsign_mesh),
        MeshMaterial3d(gantry_sign_mat),
        Transform::from_xyz(39.28, 6.95, 0.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
    ));

    // 2 Baliho satir khas jalanan Indonesia (DanaKilat & Kopi Begadang)
    let bb1_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/billboard_pinjol.png")),
        emissive: LinearRgba::new(0.28, 0.12, 0.06, 1.0),
        perceptual_roughness: 0.65,
        ..default()
    });
    let bb2_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/billboard_kopi.png")),
        emissive: LinearRgba::new(0.18, 0.14, 0.08, 1.0),
        perceptual_roughness: 0.65,
        ..default()
    });
    for (bx, bz, yaw, mat) in [
        (
            35.5_f32,
            12.2_f32,
            -std::f32::consts::FRAC_PI_2 - 0.22,
            bb1_mat,
        ),
        (-31.0_f32, -9.5_f32, 0.35, bb2_mat),
    ] {
        commands
            .spawn((
                Transform::from_xyz(bx, 0.0, bz).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|r| {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.24, 6.6))),
                    MeshMaterial3d(steel_mat.clone()),
                    Transform::from_xyz(0.0, 3.3, 0.0),
                ));
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(6.8, 2.55, 0.24))),
                    MeshMaterial3d(steel_mat.clone()),
                    Transform::from_xyz(0.0, 6.6, 0.0),
                ));
                r.spawn((
                    Mesh3d(meshes.add(Rectangle::new(6.6, 2.45))),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(0.0, 6.6, 0.14),
                ));
                r.spawn((
                    Mesh3d(meshes.add(Rectangle::new(6.6, 2.45))),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(0.0, 6.6, -0.14)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
    }

    // 240 Bangunan OSM Skala Penuh 1:1 (skyline kantor, apartemen, & kampung dengan jendela menyala!)
    let facade_mats = [
        "textures/facade_office_a.png",
        "textures/facade_office_b.png",
        "textures/facade_kampung.png",
    ]
    .map(|p| {
        let t = asset_server.load(p);
        materials.add(StandardMaterial {
            base_color_texture: Some(t.clone()),
            emissive: LinearRgba::BLACK,
            emissive_texture: Some(t),
            perceptual_roughness: 0.56,
            reflectance: 0.65,
            ..default()
        })
    });
    commands.insert_resource(SkylineMats(facade_mats.to_vec()));
    let active_plots: Vec<[f32; 5]> = crate::district::plots().copied().collect();
    for &[sx, sz, sw, sd, sh, st] in crate::osm_skyline::SKYLINE {
        // Jangan pernah menumpuk balok skyline di atas rumah 3D, jalan raya, gang, landmark, atau bukit!
        if !skyline_slot_valid(sx, sz, sw, sd, &active_plots) {
            continue;
        }
        // Hanya klaster CBD Timur Laut yang boleh memiliki menara tinggi (> 13 m);
        // zona permukiman lain dibatasi setinggi rumah susun/ruko kota Indonesia (<= 12,8 m).
        let (final_h, style_idx) = if is_cbd_zone(sx, sz) {
            (sh, (st as usize).min(1))
        } else {
            (sh.min(12.8), 2)
        };
        let mat = facade_mats[style_idx].clone();
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(
                sw,
                final_h,
                sd,
                (sw.max(sd)).clamp(8.0, 14.0),
            ))),
            MeshMaterial3d(mat),
            Transform::from_xyz(sx, final_h * 0.5, sz),
        ));
    }

    let scenes = ["rumah", "rumah_hijau", "ruko0", "ruko1", "ruko2", "ruko3"].map(|name| {
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/kota/{name}.glb")))
    });
    for (i, &[x, z, w, d, h]) in crate::district::plots().enumerate() {
        let home = h < 6.8;
        let (idx, width, depth, height) = if home {
            (i % 2, 3.89, 3.78, 5.35)
        } else {
            (2 + i % 4, 3.32, 4.82, 8.39)
        };
        let p = Vec2::new(x, z);
        let mut facing = if x.abs() < z.abs() {
            Vec2::new(-x, 0.)
        } else {
            Vec2::new(0., -z)
        };
        for &[ax, az, bx, bz, _] in crate::district::lanes() {
            let a = Vec2::new(ax, az);
            let line = Vec2::new(bx, bz) - a;
            let q = a + line * ((p - a).dot(line) / line.length_squared()).clamp(0., 1.) - p;
            if z.abs() > 18. && q.length_squared() < facing.length_squared() {
                facing = q
            }
        }
        let (u, v, yaw) = if facing.x.abs() > facing.y.abs() {
            (d, w, facing.x.signum() * std::f32::consts::FRAC_PI_2)
        } else {
            (
                w,
                d,
                if facing.y < 0. {
                    std::f32::consts::PI
                } else {
                    0.
                },
            )
        };
        commands.spawn((
            WorldAssetRoot(scenes[idx].clone()),
            Transform::from_xyz(x, 0., z)
                .with_scale(Vec3::new(u / width, h / height, v / depth))
                .with_rotation(Quat::from_rotation_y(yaw)),
        ));
    }
}

/// Membangun identitas visual & fungsional khas kota koridor Indonesia (**Kota Gemah Ripah**):
/// - 4 Gerbang Selamat Datang Batas Kota (Timur/Barat/Utara/Selatan pada ±126,5 m) menggantikan barrier oranye.
/// - 5 Landmark fungsional berarsitektur lokal: SPBU 34.101, Masjid Agung Al-Ikhlas (kubah hijau-emas + menara),
///   SMK Negeri 1 Gemah Ripah, Terminal Bayangan Barat, dan Kantor Kelurahan Joglo.
/// - 5 Shelter Halte Angkot Dishub 3D di sepanjang koridor trayek 406 m.
fn spawn_indonesian_landmarks(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &crate::textures::ProceduralTextures,
) {
    let cream = materials.add(StandardMaterial {
        base_color: Color::srgb(0.93, 0.90, 0.82),
        perceptual_roughness: 0.84,
        ..default()
    });
    let white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.94),
        perceptual_roughness: 0.72,
        ..default()
    });
    let terracotta = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.27, 0.16),
        perceptual_roughness: 0.82,
        ..default()
    });
    let emerald = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.44, 0.28),
        perceptual_roughness: 0.48,
        metallic: 0.12,
        ..default()
    });
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.70, 0.20),
        metallic: 0.72,
        perceptual_roughness: 0.28,
        ..default()
    });
    let spbu_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.12, 0.15),
        perceptual_roughness: 0.42,
        ..default()
    });
    let spbu_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.36, 0.76),
        perceptual_roughness: 0.44,
        ..default()
    });
    let navy = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.24, 0.46),
        perceptual_roughness: 0.62,
        ..default()
    });
    let dishub_yellow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.74, 0.14),
        perceptual_roughness: 0.52,
        ..default()
    });
    let maroon = materials.add(StandardMaterial {
        base_color: Color::srgb(0.48, 0.14, 0.16),
        perceptual_roughness: 0.74,
        ..default()
    });
    let dark_wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.20, 0.12),
        perceptual_roughness: 0.80,
        ..default()
    });
    let steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.28, 0.32),
        metallic: 0.75,
        perceptual_roughness: 0.34,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.26, 0.38),
        metallic: 0.20,
        perceptual_roughness: 0.14,
        ..default()
    });
    let warn_black = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.12, 0.13),
        perceptual_roughness: 0.75,
        ..default()
    });
    let plaza_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.conblock_albedo.clone()),
        normal_map_texture: Some(tex.conblock_normal.clone()),
        metallic_roughness_texture: Some(tex.conblock_roughness.clone()),
        base_color: Color::srgb(0.92, 0.90, 0.86),
        metallic: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    });
    let make_sign = |materials: &mut Assets<StandardMaterial>, path: &'static str, glow: f32| {
        materials.add(StandardMaterial {
            base_color_texture: Some(asset_server.load(path)),
            emissive: LinearRgba::new(glow, glow, glow * 0.92, 1.0),
            perceptual_roughness: 0.52,
            ..default()
        })
    };
    let gerbang_sign = make_sign(materials, "textures/sign_gerbang_kota.png", 0.14);
    let spbu_canopy_sign = make_sign(materials, "textures/sign_spbu_canopy.png", 0.20);
    let spbu_totem_sign = make_sign(materials, "textures/sign_spbu_totem.png", 0.26);
    let masjid_sign = make_sign(materials, "textures/sign_masjid.png", 0.16);
    let smk_sign = make_sign(materials, "textures/sign_smk.png", 0.14);
    let terminal_sign = make_sign(materials, "textures/sign_terminal.png", 0.18);
    let kelurahan_sign = make_sign(materials, "textures/sign_kelurahan.png", 0.14);
    let halte_sign = make_sign(materials, "textures/sign_halte_dishub.png", 0.16);

    // === 0. EMPAT GERBANG SELAMAT DATANG KOTA GEMAH RIPAH (±126,5 m EW & NS) ===
    let pillar_base = meshes.add(Cuboid::new(1.85, 1.0, 1.85));
    let pillar_body = meshes.add(Cuboid::new(1.45, 5.8, 1.45));
    let pillar_crown1 = meshes.add(Cuboid::new(2.05, 0.42, 2.05));
    let pillar_crown2 = meshes.add(Cone::new(1.38, 1.15).mesh().resolution(4).build());
    let gate_beam = meshes.add(Cuboid::new(16.2, 1.98, 0.72));
    let gate_trim = meshes.add(Cuboid::new(16.6, 0.24, 0.90));
    let gate_panel = meshes.add(Rectangle::new(10.8, 1.78));
    let gate_band = meshes.add(Cuboid::new(1.52, 0.28, 1.52));
    for (gx, gz, yaw) in [
        (GATEWAY_EDGE, 0.0_f32, std::f32::consts::FRAC_PI_2),
        (-GATEWAY_EDGE, 0.0, std::f32::consts::FRAC_PI_2),
        (0.0, GATEWAY_EDGE, 0.0),
        (0.0, -GATEWAY_EDGE, 0.0),
    ] {
        commands
            .spawn((
                Transform::from_xyz(gx, 0.0, gz).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|g| {
                for sx in [-7.1_f32, 7.1] {
                    g.spawn((
                        Mesh3d(pillar_base.clone()),
                        MeshMaterial3d(terracotta.clone()),
                        Transform::from_xyz(sx, 0.50, 0.0),
                    ));
                    g.spawn((
                        Mesh3d(pillar_body.clone()),
                        MeshMaterial3d(cream.clone()),
                        Transform::from_xyz(sx, 3.65, 0.0),
                    ));
                    for b in 0..3 {
                        g.spawn((
                            Mesh3d(gate_band.clone()),
                            MeshMaterial3d(if b % 2 == 0 {
                                dishub_yellow.clone()
                            } else {
                                warn_black.clone()
                            }),
                            Transform::from_xyz(sx, 1.32 + b as f32 * 0.28, 0.0),
                        ));
                    }
                    g.spawn((
                        Mesh3d(pillar_crown1.clone()),
                        MeshMaterial3d(terracotta.clone()),
                        Transform::from_xyz(sx, 6.68, 0.0),
                    ));
                    g.spawn((
                        Mesh3d(pillar_crown2.clone()),
                        MeshMaterial3d(terracotta.clone()),
                        Transform::from_xyz(sx, 7.45, 0.0)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
                    ));
                }
                g.spawn((
                    Mesh3d(gate_beam.clone()),
                    MeshMaterial3d(emerald.clone()),
                    Transform::from_xyz(0.0, 6.26, 0.0),
                ));
                g.spawn((
                    Mesh3d(gate_trim.clone()),
                    MeshMaterial3d(gold.clone()),
                    Transform::from_xyz(0.0, 7.36, 0.0),
                ));
                g.spawn((
                    Mesh3d(gate_panel.clone()),
                    MeshMaterial3d(gerbang_sign.clone()),
                    Transform::from_xyz(0.0, 6.26, 0.42),
                ));
                g.spawn((
                    Mesh3d(gate_panel.clone()),
                    MeshMaterial3d(gerbang_sign.clone()),
                    Transform::from_xyz(0.0, 6.26, -0.42)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
                g.spawn((
                    NightLampLight,
                    PointLight {
                        color: Color::srgb(1.0, 0.90, 0.68),
                        intensity: 0.0,
                        range: 20.0,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 5.2, 0.0),
                ));
            });
    }

    // === 1. SPBU GEMAH RIPAH 34.101 (Pom Bensin Merah-Putih Khas Indonesia) ===
    commands
        .spawn((
            Transform::from_xyz(SPBU_POS.x, 0.0, SPBU_POS.y),
            Visibility::Visible,
        ))
        .with_children(|r| {
            // Pelataran beton bersih menyambung ke trotoar Utara (-7.6)
            r.spawn((
                Mesh3d(meshes.add(tile_cuboid_uv(17.5, 0.11, 12.2, 3.0))),
                MeshMaterial3d(plaza_mat.clone()),
                Transform::from_xyz(0.0, 0.055, 0.6),
            ));
            // Kanopi merah-putih ikonik SPBU Indonesia (fasia ditarik +0,09 m di depan lis agar nol z-fighting!)
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(13.8, 1.15, 6.4))),
                MeshMaterial3d(spbu_red.clone()),
                Transform::from_xyz(0.0, 4.92, 1.35),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(13.9, 0.22, 6.5))),
                MeshMaterial3d(white.clone()),
                Transform::from_xyz(0.0, 4.22, 1.35),
            ));
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(11.4, 1.06))),
                MeshMaterial3d(spbu_canopy_sign.clone()),
                Transform::from_xyz(0.0, 4.92, 4.64),
            ));
            // 4 Tiang kanopi putih ramping + 2 pulau dispenser + 4 pompa BBM (Merah/Biru/Hijau)
            let col_mesh = meshes.add(Cuboid::new(0.46, 4.25, 0.46));
            for (cx, cz) in [(-4.8, -0.4), (4.8, -0.4), (-4.8, 3.1), (4.8, 3.1)] {
                r.spawn((
                    Mesh3d(col_mesh.clone()),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(cx, 2.15, cz),
                ));
            }
            let island_mesh = meshes.add(Cuboid::new(3.2, 0.24, 1.15));
            let pump_mesh = meshes.add(Cuboid::new(0.68, 1.56, 0.56));
            let screen_mesh = meshes.add(Cuboid::new(0.46, 0.34, 0.60));
            for (idx, ix) in [-3.2_f32, 3.2].iter().enumerate() {
                r.spawn((
                    Mesh3d(island_mesh.clone()),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(*ix, 0.18, 1.4),
                ));
                for (j, ox) in [-0.82_f32, 0.82].iter().enumerate() {
                    let pmat = if (idx + j) % 2 == 0 {
                        spbu_red.clone()
                    } else {
                        spbu_blue.clone()
                    };
                    r.spawn((
                        Mesh3d(pump_mesh.clone()),
                        MeshMaterial3d(pmat),
                        Transform::from_xyz(*ix + *ox, 1.06, 1.4),
                    ));
                    r.spawn((
                        Mesh3d(screen_mesh.clone()),
                        MeshMaterial3d(warn_black.clone()),
                        Transform::from_xyz(*ix + *ox, 1.42, 1.4),
                    ));
                }
            }
            // Kantor SPBU / Mushola / Toilet di belakang kanopi
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.6, 3.6, 3.6))),
                MeshMaterial3d(white.clone()),
                Transform::from_xyz(0.0, 1.85, -3.6),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.9, 0.48, 3.9))),
                MeshMaterial3d(spbu_red.clone()),
                Transform::from_xyz(0.0, 3.72, -3.6),
            ));
            for wx in [-3.6_f32, 0.0, 3.6] {
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(2.2, 1.5, 0.12))),
                    MeshMaterial3d(glass.clone()),
                    Transform::from_xyz(wx, 1.75, -1.78),
                ));
            }
            // Totem Harga BBM Merah-Putih tinggi di tepi jalan (menghadap Timur & Barat!)
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.12, 6.4, 0.46))),
                MeshMaterial3d(spbu_red.clone()),
                Transform::from_xyz(-7.8, 3.25, 4.4),
            ));
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(1.04, 3.35))),
                MeshMaterial3d(spbu_totem_sign.clone()),
                Transform::from_xyz(-7.8, 4.35, 4.65),
            ));
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(1.04, 3.35))),
                MeshMaterial3d(spbu_totem_sign),
                Transform::from_xyz(-7.8, 4.35, 4.15)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
            for lx in [-3.2_f32, 3.2] {
                r.spawn((
                    NightLampLight,
                    PointLight {
                        color: Color::srgb(1.0, 0.97, 0.92),
                        intensity: 0.0,
                        range: 18.0,
                        ..default()
                    },
                    Transform::from_xyz(lx, 4.05, 1.4),
                ));
            }
        });

    // === 2. MASJID AGUNG AL-IKHLAS (Kubah Hijau-Emas & Menara Adzan 15,6 m!) ===
    commands
        .spawn((
            Transform::from_xyz(MASJID_POS.x, 0.0, MASJID_POS.y),
            Visibility::Visible,
        ))
        .with_children(|r| {
            // Pelataran & tangga keramik bersih
            r.spawn((
                Mesh3d(meshes.add(tile_cuboid_uv(18.6, 0.14, 14.0, 2.6))),
                MeshMaterial3d(plaza_mat.clone()),
                Transform::from_xyz(0.5, 0.07, 0.8),
            ));
            // Bangunan utama Masjid Agung (dinding krem + lis hijau zamrud + serambi pilar)
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.6, 5.2, 9.6))),
                MeshMaterial3d(cream.clone()),
                Transform::from_xyz(0.0, 2.74, -0.6),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(12.2, 0.56, 10.2))),
                MeshMaterial3d(emerald.clone()),
                Transform::from_xyz(0.0, 5.45, -0.6),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(12.4, 0.16, 10.4))),
                MeshMaterial3d(gold.clone()),
                Transform::from_xyz(0.0, 5.80, -0.6),
            ));
            // Serambi depan berpilar putih + jendela lengkung tinggi
            for px in [-4.6_f32, -2.3, 0.0, 2.3, 4.6] {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.22, 4.8))),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(px, 2.55, 4.55),
                ));
            }
            for wx in [-3.4_f32, 0.0, 3.4] {
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.5, 2.8, 0.16))),
                    MeshMaterial3d(glass.clone()),
                    Transform::from_xyz(wx, 2.65, 4.24),
                ));
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.75, 0.24, 0.22))),
                    MeshMaterial3d(emerald.clone()),
                    Transform::from_xyz(wx, 4.12, 4.26),
                ));
            }
            // Drum oktagonal + Kubah Utama Hijau Zamrud + Mahkota Emas!
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(4.1, 1.55).mesh().resolution(12).build())),
                MeshMaterial3d(cream.clone()),
                Transform::from_xyz(0.0, 6.55, -0.6),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(4.22, 0.26).mesh().resolution(12).build())),
                MeshMaterial3d(gold.clone()),
                Transform::from_xyz(0.0, 7.25, -0.6),
            ));
            r.spawn((
                Mesh3d(meshes.add(Sphere::new(3.95).mesh().uv(20, 14))),
                MeshMaterial3d(emerald.clone()),
                Transform::from_xyz(0.0, 7.35, -0.6).with_scale(Vec3::new(1.0, 0.88, 1.0)),
            ));
            // Puncak menara kubah (mustaka / bulan sabit emas)
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.09, 1.65))),
                MeshMaterial3d(gold.clone()),
                Transform::from_xyz(0.0, 11.15, -0.6),
            ));
            r.spawn((
                Mesh3d(meshes.add(Sphere::new(0.28).mesh().uv(10, 8))),
                MeshMaterial3d(gold.clone()),
                Transform::from_xyz(0.0, 11.45, -0.6),
            ));
            // 4 Kubah kecil sudut masjid
            let mini_dome = meshes.add(Sphere::new(1.18).mesh().uv(12, 8));
            for (dx, dz) in [(-4.8, -4.6), (4.8, -4.6), (-4.8, 3.4), (4.8, 3.4)] {
                r.spawn((
                    Mesh3d(mini_dome.clone()),
                    MeshMaterial3d(emerald.clone()),
                    Transform::from_xyz(dx, 6.05, dz),
                ));
            }
            // Menara Adzan Oktagonal setinggi 15,6 m di sudut Timur-Depan!
            let mx = 6.4_f32;
            let mz = 4.2_f32;
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.2, 2.6, 2.2))),
                MeshMaterial3d(cream.clone()),
                Transform::from_xyz(mx, 1.35, mz),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.95, 9.6).mesh().resolution(8).build())),
                MeshMaterial3d(cream.clone()),
                Transform::from_xyz(mx, 7.2, mz),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(1.42, 0.45).mesh().resolution(8).build())),
                MeshMaterial3d(emerald.clone()),
                Transform::from_xyz(mx, 11.6, mz),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.86, 1.5).mesh().resolution(8).build())),
                MeshMaterial3d(white.clone()),
                Transform::from_xyz(mx, 12.55, mz),
            ));
            r.spawn((
                Mesh3d(meshes.add(Sphere::new(0.98).mesh().uv(12, 8))),
                MeshMaterial3d(emerald.clone()),
                Transform::from_xyz(mx, 13.45, mz).with_scale(Vec3::new(1.0, 1.15, 1.0)),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.06, 1.35))),
                MeshMaterial3d(gold.clone()),
                Transform::from_xyz(mx, 14.95, mz),
            ));
            // Papan Nama Masjid Agung di depan serambi
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.8, 1.52, 0.22))),
                MeshMaterial3d(emerald.clone()),
                Transform::from_xyz(0.0, 5.15, 4.72),
            ));
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(6.5, 1.36))),
                MeshMaterial3d(masjid_sign),
                Transform::from_xyz(0.0, 5.15, 4.86),
            ));
            r.spawn((
                NightLampLight,
                PointLight {
                    color: Color::srgb(1.0, 0.93, 0.74),
                    intensity: 0.0,
                    range: 20.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 5.5, 6.2),
            ));
        });

    // === 3. SMK NEGERI 1 GEMAH RIPAH (Sekolah 2 Lantai + Lapangan Upacara + Bendera) ===
    let flag_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/merah_putih.glb"));
    commands
        .spawn((
            Transform::from_xyz(SMK_POS.x, 0.0, SMK_POS.y),
            Visibility::Visible,
        ))
        .with_children(|r| {
            // Lapangan upacara berconblock
            r.spawn((
                Mesh3d(meshes.add(tile_cuboid_uv(21.5, 0.11, 13.2, 2.8))),
                MeshMaterial3d(plaza_mat.clone()),
                Transform::from_xyz(0.0, 0.055, -0.8),
            ));
            // Gedung sekolah 2 lantai khas Indonesia (krem + lis biru tua + atap genteng limasan!)
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(17.2, 6.6, 6.6))),
                MeshMaterial3d(cream.clone()),
                Transform::from_xyz(0.0, 3.35, 2.0),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(17.3, 1.15, 6.7))),
                MeshMaterial3d(navy.clone()),
                Transform::from_xyz(0.0, 0.65, 2.0),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(17.5, 0.34, 7.6))),
                MeshMaterial3d(white.clone()),
                Transform::from_xyz(0.0, 3.55, 1.55),
            ));
            // Atap genteng terakota bertingkat
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(18.2, 0.65, 8.2))),
                MeshMaterial3d(terracotta.clone()),
                Transform::from_xyz(0.0, 6.95, 1.8),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(15.2, 1.05, 5.6))),
                MeshMaterial3d(terracotta.clone()),
                Transform::from_xyz(0.0, 7.75, 1.8),
            ));
            // Pilar selasar & deretan jendela kelas lantai 1 & 2 (menghadap Utara -Z ke jalan!)
            for i in -3..=3 {
                let px = i as f32 * 2.55;
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.28, 6.5, 0.28))),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(px, 3.35, -2.0),
                ));
            }
            for floor_y in [2.05_f32, 5.15] {
                for i in -3..=3 {
                    r.spawn((
                        Mesh3d(meshes.add(Cuboid::new(1.55, 1.35, 0.14))),
                        MeshMaterial3d(glass.clone()),
                        Transform::from_xyz(i as f32 * 2.35, floor_y, -1.32),
                    ));
                }
            }
            // Papan Nama Sekolah di gerbang depan menghadap jalan (-Z)
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(7.4, 1.55, 0.24))),
                MeshMaterial3d(navy.clone()),
                Transform::from_xyz(0.0, 4.65, -5.8),
            ));
            for gx in [-3.55_f32, 3.55] {
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.42, 4.9, 0.42))),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(gx, 2.45, -5.8),
                ));
            }
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(7.1, 1.40))),
                MeshMaterial3d(smk_sign),
                Transform::from_xyz(0.0, 4.65, -5.94)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
            // Tiang Bendera Merah Putih di tengah lapangan upacara
            r.spawn((
                WorldAssetRoot(flag_scene.clone()),
                Transform::from_xyz(0.0, 0.12, -4.8).with_scale(Vec3::splat(1.35)),
            ));
            r.spawn((
                NightLampLight,
                PointLight {
                    color: Color::srgb(1.0, 0.94, 0.80),
                    intensity: 0.0,
                    range: 18.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 5.0, -3.5),
            ));
        });

    // === 4. TERMINAL BAYANGAN BARAT (Dishub Peron Angkot & Travel) ===
    commands
        .spawn((
            Transform::from_xyz(TERMINAL_POS.x, 0.0, TERMINAL_POS.y),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(tile_cuboid_uv(13.2, 0.22, 7.2, 2.4))),
                MeshMaterial3d(plaza_mat.clone()),
                Transform::from_xyz(0.0, 0.11, 0.2),
            ));
            // Kanopi rangka baja biru-kuning khas Terminal Dishub
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.4, 0.48, 5.4))),
                MeshMaterial3d(navy.clone()),
                Transform::from_xyz(0.0, 4.15, 0.5),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.6, 0.20, 5.6))),
                MeshMaterial3d(dishub_yellow.clone()),
                Transform::from_xyz(0.0, 3.84, 0.5),
            ));
            for (px, pz) in [(-4.8, -1.6), (4.8, -1.6), (-4.8, 2.5), (4.8, 2.5)] {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.18, 3.85))),
                    MeshMaterial3d(steel.clone()),
                    Transform::from_xyz(px, 2.05, pz),
                ));
            }
            // Papan Trayek Dishub menghadap jalan (-Z)
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(9.6, 1.38))),
                MeshMaterial3d(terminal_sign),
                Transform::from_xyz(0.0, 4.25, -2.26)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
            // Bangku tunggu penumpang & dinding loket belakang
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(10.4, 2.5, 0.24))),
                MeshMaterial3d(cream.clone()),
                Transform::from_xyz(0.0, 1.45, 2.85),
            ));
            for bx in [-2.8_f32, 2.8] {
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(3.2, 0.45, 0.65))),
                    MeshMaterial3d(dishub_yellow.clone()),
                    Transform::from_xyz(bx, 0.45, 1.4),
                ));
            }
            r.spawn((
                NightLampLight,
                PointLight {
                    color: Color::srgb(1.0, 0.96, 0.84),
                    intensity: 0.0,
                    range: 16.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 3.55, 0.2),
            ));
        });

    // === 5. KANTOR KELURAHAN GEMAH RIPAH (Arsitektur Pendopo Joglo Nusantara) ===
    commands
        .spawn((
            Transform::from_xyz(KELURAHAN_POS.x, 0.0, KELURAHAN_POS.y),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(tile_cuboid_uv(14.8, 0.14, 10.4, 2.6))),
                MeshMaterial3d(plaza_mat.clone()),
                Transform::from_xyz(0.0, 0.07, 0.2),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.6, 4.2, 6.8))),
                MeshMaterial3d(cream.clone()),
                Transform::from_xyz(0.0, 2.24, 0.9),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(11.8, 0.72, 7.0))),
                MeshMaterial3d(maroon.clone()),
                Transform::from_xyz(0.0, 0.48, 0.9),
            ));
            // Atap Joglo bertingkat khas kantor pemerintahan Jawa/Sunda
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(13.2, 0.52, 8.6))),
                MeshMaterial3d(terracotta.clone()),
                Transform::from_xyz(0.0, 4.55, 0.7),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cone::new(5.4, 2.55).mesh().resolution(4).build())),
                MeshMaterial3d(terracotta.clone()),
                Transform::from_xyz(0.0, 6.02, 0.7)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
            ));
            // Pilar pendopo kayu gelap + papan nama kelurahan + tiang bendera
            for px in [-4.2_f32, -1.4, 1.4, 4.2] {
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.28, 4.2, 0.28))),
                    MeshMaterial3d(dark_wood.clone()),
                    Transform::from_xyz(px, 2.2, -3.1),
                ));
            }
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(7.4, 1.45))),
                MeshMaterial3d(kelurahan_sign),
                Transform::from_xyz(0.0, 4.35, -3.65)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
            r.spawn((
                WorldAssetRoot(flag_scene),
                Transform::from_xyz(-4.8, 0.14, -4.4).with_scale(Vec3::splat(1.25)),
            ));
            r.spawn((
                NightLampLight,
                PointLight {
                    color: Color::srgb(1.0, 0.90, 0.72),
                    intensity: 0.0,
                    range: 16.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 3.85, -2.2),
            ));
        });

    // === 6. LIMA SHELTER HALTE ANGKOT DISHUB 3D (di belakang halte 1..5, z = ±8,65 m) ===
    let h_roof = meshes.add(Cuboid::new(3.8, 0.18, 1.45));
    let h_trim = meshes.add(Cuboid::new(3.86, 0.12, 1.50));
    let h_back = meshes.add(Cuboid::new(3.5, 1.75, 0.10));
    let h_post = meshes.add(Cylinder::new(0.065, 2.55));
    let h_bench = meshes.add(Cuboid::new(2.7, 0.42, 0.44));
    let h_sign_mesh = meshes.add(Rectangle::new(2.55, 0.72));
    for &(stop, _) in ANGKOT_STOPS.iter().skip(1) {
        let sign = stop.y.signum();
        let hz = sign * 8.65;
        let yaw = if sign < 0.0 {
            0.0
        } else {
            std::f32::consts::PI
        };
        commands
            .spawn((
                Transform::from_xyz(stop.x, SIDEWALK_Y, hz)
                    .with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|h| {
                h.spawn((
                    Mesh3d(h_roof.clone()),
                    MeshMaterial3d(spbu_blue.clone()),
                    Transform::from_xyz(0.0, 2.58, 0.08),
                ));
                h.spawn((
                    Mesh3d(h_trim.clone()),
                    MeshMaterial3d(dishub_yellow.clone()),
                    Transform::from_xyz(0.0, 2.46, 0.08),
                ));
                h.spawn((
                    Mesh3d(h_back.clone()),
                    MeshMaterial3d(glass.clone()),
                    Transform::from_xyz(0.0, 1.32, -0.44),
                ));
                for px in [-1.62_f32, 1.62] {
                    h.spawn((
                        Mesh3d(h_post.clone()),
                        MeshMaterial3d(steel.clone()),
                        Transform::from_xyz(px, 1.28, -0.44),
                    ));
                }
                h.spawn((
                    Mesh3d(h_bench.clone()),
                    MeshMaterial3d(dishub_yellow.clone()),
                    Transform::from_xyz(0.0, 0.26, -0.14),
                ));
                h.spawn((
                    Mesh3d(h_sign_mesh.clone()),
                    MeshMaterial3d(halte_sign.clone()),
                    Transform::from_xyz(0.0, 2.86, 0.82),
                ));
                h.spawn((
                    NightLampLight,
                    PointLight {
                        color: Color::srgb(0.92, 0.96, 1.0),
                        intensity: 0.0,
                        range: 10.0,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.30, 0.25),
                ));
            });
    }

    // === 7. PEPOHONAN JALUR LINTAS LUAR GERBANG (±136..206 m EW & NS) ===
    // Membuat jalan lintas setelah gerbang kota tampak asri menyusuri pepohonan Priangan menuju pegunungan!
    let outer_tree =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/beringin.glb"));
    let outer_palm =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/kelapa.glb"));
    for sign in [-1.0_f32, 1.0] {
        for (k, d) in [136.0_f32, 152.0, 168.0, 186.0, 206.0].into_iter().enumerate() {
            let model = if k % 2 == 0 {
                outer_tree.clone()
            } else {
                outer_palm.clone()
            };
            let sc = 1.15 + (k % 3) as f32 * 0.14;
            for side in [-10.8_f32, 10.8] {
                commands.spawn((
                    WorldAssetRoot(model.clone()),
                    Transform::from_xyz(sign * d, 0.0, side).with_scale(Vec3::splat(sc)),
                ));
                commands.spawn((
                    WorldAssetRoot(model.clone()),
                    Transform::from_xyz(side, 0.0, sign * d).with_scale(Vec3::splat(sc)),
                ));
            }
        }
    }
}

fn spawn_sculta_district(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let kos = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/rumah.glb"));
    let ruko = [0, 1, 2, 3].map(|i| {
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/kota/ruko{i}.glb")))
    });
    let warung = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/warung.glb"));
    let board =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/papan_loker.glb"));
    let pole =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kit/tiang_listrik.glb"));

    // Kos Mawar (NW, menghadap Selatan +Z)
    commands.spawn((
        WorldAssetRoot(kos.clone()),
        Transform::from_xyz(KOS_POS.x, 0.0, KOS_POS.y),
    ));
    commands.spawn((
        WorldAssetRoot(
            asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/rumah_hijau.glb")),
        ),
        Transform::from_xyz(-41.0, 0.0, -14.0),
    ));

    // Warung Bu Sari (tepat di sebelah Kos Putra agar terbingkai hero shot!) & Pos Parkir (SE)
    commands.spawn((
        WorldAssetRoot(warung.clone()),
        Transform::from_xyz(WARUNG_POS.x, 0.0, WARUNG_POS.y),
    ));
    commands.spawn((
        WorldAssetRoot(warung),
        Transform::from_xyz(KIOSK_POS.x, 0.0, KIOSK_POS.y)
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
    for (i, &rx) in [14.0_f32, 21.0, 28.0, KLINIK_POS.x].iter().enumerate() {
        commands.spawn((
            WorldAssetRoot(ruko[i].clone()),
            Transform::from_xyz(rx, 0.0, -14.0),
        ));
    }

    // Deretan Ruko 2 lantai SW (menghadap Utara -Z) + Kantor Tambang
    for (i, &rx) in [-15.0_f32, -22.0, -29.0, TAMBANG_POS.x].iter().enumerate() {
        commands.spawn((
            WorldAssetRoot(ruko[i].clone()),
            Transform::from_xyz(rx, 0.0, 14.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
    }

    // KOPDUS — Koperasi Dusun Merah Burgundi (belakang Lahan Parkir SE, menghadap Utara -Z!)
    let kopdus = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/kopdus.glb"));
    let kopdus_sign_mat = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/kopdus_sign.png")),
        emissive: LinearRgba::new(0.14, 0.06, 0.04, 1.0),
        perceptual_roughness: 0.58,
        ..default()
    });
    commands
        .spawn((
            WorldAssetRoot(kopdus),
            Transform::from_xyz(KOPDUS_POS.x, 0.0, KOPDUS_POS.y)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(11.4, 2.38))),
                MeshMaterial3d(kopdus_sign_mat),
                Transform::from_xyz(0.0, 4.66, 4.456),
            ));
        });
    // Ruko Timur jauh
    commands.spawn((
        WorldAssetRoot(ruko[0].clone()),
        Transform::from_xyz(46.0, 0.0, 14.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    ));

    commands.spawn((
        PointLight {
            color: Color::srgb(1., 0.89, 0.72),
            intensity: 2800.,
            range: 4.45,
            ..default()
        },
        Transform::from_xyz(22., 2.78, 27.9),
    ));
    // Tiang listrik beton + kabel melintang kanan-kiri + trafo khas jalanan Indonesia!
    let cable_mat = materials.add(Color::srgb(0.07, 0.07, 0.08));
    let trafo_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.58, 0.60),
        metallic: 0.45,
        perceptual_roughness: 0.58,
        ..default()
    });
    let flood_pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.55, 0.58),
        metallic: 0.72,
        perceptual_roughness: 0.36,
        ..default()
    });
    let led_glow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.92, 0.90),
        emissive: LinearRgba::BLACK,
        perceptual_roughness: 0.25,
        ..default()
    });
    let warm_bulb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.90, 0.80),
        emissive: LinearRgba::BLACK,
        perceptual_roughness: 0.25,
        ..default()
    });
    commands.insert_resource(LampBulbMats {
        led: led_glow_mat.clone(),
        warm: warm_bulb_mat.clone(),
    });
    // 2 Tiang Lampu Sorot LED Parkiran KOPDUS di tepi luar kiri & kanan lahan parkir (bebas seluruh 6 slot!)
    for &(fx, fz, yaw) in &[(10.35_f32, 16.8_f32, 0.55_f32), (33.55, 16.8, -0.55)] {
        commands
            .spawn((
                Transform::from_xyz(fx, PARKING_Y, fz).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|r| {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.085, 5.8))),
                    MeshMaterial3d(flood_pole_mat.clone()),
                    Transform::from_xyz(0.0, 2.9, 0.0),
                ));
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.76, 0.14, 0.34))),
                    MeshMaterial3d(flood_pole_mat.clone()),
                    Transform::from_xyz(0.0, 5.82, 0.14)
                        .with_rotation(Quat::from_rotation_x(0.40)),
                ));
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.68, 0.04, 0.28))),
                    MeshMaterial3d(led_glow_mat.clone()),
                    Transform::from_xyz(0.0, 5.74, 0.17)
                        .with_rotation(Quat::from_rotation_x(0.40)),
                ));
                r.spawn((
                    NightLampLight,
                    PointLight {
                        color: Color::srgb(0.98, 0.97, 0.93),
                        intensity: 0.0,
                        range: 28.0,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 5.45, 0.35),
                ));
            });
    }
    let pole_xs = POLES;
    for &px in &pole_xs {
        commands.spawn((
            WorldAssetRoot(pole.clone()),
            Transform::from_xyz(px, SIDEWALK_Y, -5.5),
        ));
        commands.spawn((
            NightLampLight,
            PointLight {
                color: Color::srgb(1.0, 0.89, 0.62),
                intensity: 12_000.0,
                range: 24.0,
                ..default()
            },
            Transform::from_xyz(px, 5.1, -4.5),
        ));
    }
    // Tiang listrik sisi Selatan (+Z = 5.5, bebas pintu masuk KOPDUS 9..35 m) + trafo & gulungan kabel fiber
    let south_poles = [-42.0_f32, -24.0, -8.2, 42.0];
    for &px in &south_poles {
        commands.spawn((
            WorldAssetRoot(pole.clone()),
            Transform::from_xyz(px, SIDEWALK_Y, 5.5)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
        commands.spawn((
            NightLampLight,
            PointLight {
                color: Color::srgb(1.0, 0.88, 0.60),
                intensity: 10_000.0,
                range: 24.0,
                ..default()
            },
            Transform::from_xyz(px, 5.1, 4.5),
        ));
    }
    let trafo_cyl = meshes.add(Cylinder::new(0.28, 0.78));
    let coil_ring = meshes.add(Torus::new(0.035, 0.22));
    for &(tx, tz) in &[(-24.0_f32, -5.5_f32), (29.5, -5.5), (-24.0, 5.5)] {
        commands.spawn((
            Mesh3d(trafo_cyl.clone()),
            MeshMaterial3d(trafo_mat.clone()),
            Transform::from_xyz(tx, 5.25, tz + if tz < 0. { -0.34 } else { 0.34 }),
        ));
        // Gulungan kabel fiber Telkom hitam menggantung di tiang
        commands.spawn((
            Mesh3d(coil_ring.clone()),
            MeshMaterial3d(cable_mat.clone()),
            Transform::from_xyz(tx + 0.14, 4.45, tz)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }
    // Lampu gantung hangat Warung Bu Sari, teras Kos, Papan Info Loker, kanopi KOPDUS & gerobak!
    let bulb_mesh = meshes.add(Sphere::new(0.095));
    for &(x, y, z, range, col) in &[
        (WARUNG_POS.x, 2.52_f32, -9.45_f32, 15.5_f32, Color::srgb(1.0, 0.84, 0.56)),
        (-11.0, 2.48, -8.85, 14.5, Color::srgb(1.0, 0.86, 0.60)),
        (BOARD_POS.x, 2.85, BOARD_POS.y + 0.55, 13.5, Color::srgb(1.0, 0.90, 0.68)),
        (-18.0, 2.75, -10.76, 15.0, Color::srgb(1.0, 0.86, 0.62)),
        (14.0, 2.75, -9.46, 14.5, Color::srgb(1.0, 0.84, 0.58)),
        (28.0, 2.75, -9.46, 14.5, Color::srgb(1.0, 0.84, 0.58)),
        (38.0, 2.75, -9.46, 15.5, Color::srgb(0.95, 0.97, 1.0)),
        (-15.0, 2.75, 9.46, 14.5, Color::srgb(1.0, 0.84, 0.58)),
        (-29.0, 2.75, 9.46, 14.5, Color::srgb(1.0, 0.84, 0.58)),
        (KIOSK_POS.x, 2.65, 27.1, 14.5, Color::srgb(1.0, 0.84, 0.58)),
        (32.16, 2.55, 21.3, 14.0, Color::srgb(1.0, 0.84, 0.56)),
        (11.48, 2.55, 20.85, 14.0, Color::srgb(1.0, 0.84, 0.56)),
        (-21.60, 2.55, 8.40, 14.0, Color::srgb(1.0, 0.84, 0.56)),
        (27.32, 2.55, -8.40, 14.0, Color::srgb(1.0, 0.84, 0.56)),
        (16.0, 3.35, 26.5, 17.5, Color::srgb(0.98, 0.96, 0.90)),
        (22.0, 3.35, 26.5, 17.5, Color::srgb(0.98, 0.96, 0.90)),
        (28.0, 3.35, 26.5, 17.5, Color::srgb(0.98, 0.96, 0.90)),
    ] {
        commands.spawn((
            NightLampLight,
            PointLight {
                color: col,
                intensity: 0.0,
                range,
                ..default()
            },
            Transform::from_xyz(x, y, z),
        ));
        commands.spawn((
            Mesh3d(bulb_mesh.clone()),
            MeshMaterial3d(if range >= 17.0 {
                led_glow_mat.clone()
            } else {
                warm_bulb_mat.clone()
            }),
            Transform::from_xyz(x, y + 0.14, z),
        ));
    }
    // Helper kabel melengkung (catenary) antar 2 titik 3D
    let mut spawn_catenary = |a: Vec3, b: Vec3, sag: f32, radius: f32, segs: usize| {
        for s in 0..segs {
            let u0 = s as f32 / segs as f32;
            let u1 = (s + 1) as f32 / segs as f32;
            let p0 = a.lerp(b, u0) - Vec3::Y * (sag * 4.0 * u0 * (1.0 - u0));
            let p1 = a.lerp(b, u1) - Vec3::Y * (sag * 4.0 * u1 * (1.0 - u1));
            let delta = p1 - p0;
            let len = delta.length();
            if len < 0.01 {
                continue;
            }
            commands.spawn((
                Mesh3d(meshes.add(Cylinder::new(radius, len + 0.02))),
                MeshMaterial3d(cable_mat.clone()),
                Transform::from_translation((p0 + p1) * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, delta / len)),
            ));
        }
    };
    // Kabel PLN (atas) + kabel fiber optik semrawut (bawah) di sisi Utara
    for pair in pole_xs.windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        for &(cz, y, sag, r) in &[
            (-6.26_f32, 7.04_f32, 0.58_f32, 0.022_f32),
            (-5.50, 7.04, 0.62, 0.022),
            (-4.74, 7.04, 0.56, 0.022),
            (-5.58, 5.42, 0.74, 0.028),
            (-5.42, 5.18, 0.82, 0.020),
        ] {
            spawn_catenary(Vec3::new(x0, y, cz), Vec3::new(x1, y, cz), sag, r, 8);
        }
    }
    // Kabel PLN & fiber optik sisi Selatan (antar tiang Barat)
    for pair in [-42.0_f32, -24.0, -8.2].windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        for &(cz, y, sag, r) in &[
            (4.74_f32, 7.04_f32, 0.56_f32, 0.022_f32),
            (5.50, 7.04, 0.60, 0.022),
            (6.26, 7.04, 0.58, 0.022),
            (5.48, 5.36, 0.76, 0.026),
        ] {
            spawn_catenary(Vec3::new(x0, y, cz), Vec3::new(x1, y, cz), sag, r, 8);
        }
    }
    // Kabel melintang menyeberang jalan raya (Utara <-> Selatan) khas Indonesia!
    for &cx in &[-42.0_f32, -24.0, -8.2] {
        spawn_catenary(
            Vec3::new(cx, 6.96, -5.5),
            Vec3::new(cx, 6.96, 5.5),
            0.42,
            0.022,
            6,
        );
        spawn_catenary(
            Vec3::new(cx + 0.18, 5.45, -5.5),
            Vec3::new(cx + 0.18, 5.45, 5.5),
            0.48,
            0.018,
            6,
        );
    }
}

fn spawn_signage_and_life_props(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let facing_road =
        |z: f32| Quat::from_rotation_y(if z > 0. { std::f32::consts::PI } else { 0. });
    let board = |name: &str| StandardMaterial {
        base_color_texture: Some(asset_server.load(format!("textures/lokal_{name}.png"))),
        perceptual_roughness: 0.75,
        ..default()
    };
    for (x, z, name) in [
        (21., -9.88, "sembako"),
        (28., -9.88, "apotek"),
        (-15., 9.88, "bengkel"),
        (-22., 9.88, "padang"),
        (-29., 9.88, "laundry"),
        (-24.8, -9.86, "warkop"),
        (17.5, -9.86, "pulsa"),
        (-18.5, 9.86, "pangkas"),
        (45.8, 9.86, "tambal"),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Rectangle::new(4.45, 1.10))),
            MeshMaterial3d(materials.add(board(name))),
            Transform::from_xyz(x, 3.65, z).with_rotation(facing_road(z)),
        ));
    }
    // Spanduk kain kaki lima pecel lele & papan tambal ban di pinggir jalan Selatan
    let frame_mat = materials.add(Color::srgb(0.46, 0.34, 0.22));
    commands
        .spawn((
            Transform::from_xyz(-25.8, SIDEWALK_Y, 9.35).with_rotation(facing_road(9.35)),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(3.6, 1.05))),
                MeshMaterial3d(materials.add(board("pecel"))),
                Transform::from_xyz(0.0, 2.05, 0.0),
            ));
            for sx in [-1.82_f32, 1.82] {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.04, 2.65))),
                    MeshMaterial3d(frame_mat.clone()),
                    Transform::from_xyz(sx, 1.325, -0.02),
                ));
            }
        });
    commands
        .spawn((
            Transform::from_xyz(-12.4, SIDEWALK_Y, 8.35).with_rotation(facing_road(8.35)),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(Rectangle::new(1.35, 0.72))),
                MeshMaterial3d(materials.add(board("tambal"))),
                Transform::from_xyz(0.0, 0.86, 0.03),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.42, 0.78, 0.05))),
                MeshMaterial3d(frame_mat.clone()),
                Transform::from_xyz(0.0, 0.86, 0.0),
            ));
            for sx in [-0.55_f32, 0.55] {
                r.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.03, 0.95))),
                    MeshMaterial3d(frame_mat.clone()),
                    Transform::from_xyz(sx, 0.475, 0.0),
                ));
            }
        });
    for &(x, z, name) in crate::district::CARTS {
        commands
            .spawn((
                WorldAssetRoot(asset_server.load(
                    GltfAssetLabel::Scene(0).from_asset(format!("models/kota/gerobak_{name}.glb")),
                )),
                Transform::from_xyz(x, ground_height(x, z), z).with_rotation(facing_road(z)),
            ))
            .with_children(|cart| {
                cart.spawn((
                    Mesh3d(meshes.add(Rectangle::new(1.21, 0.324))),
                    MeshMaterial3d(materials.add(board(name))),
                    Transform::from_xyz(0., 0.748, 0.401),
                ));
            });
    }
    for &(x, z) in crate::district::FLAGS {
        commands.spawn((
            WorldAssetRoot(
                asset_server
                    .load(GltfAssetLabel::Scene(0).from_asset("models/kota/merah_putih.glb")),
            ),
            Transform::from_xyz(x, ground_height(x, z), z).with_rotation(facing_road(z)),
        ));
    }
    // Papan tarif menempel pada pagar, di luar jalur mundur dan area belanja.
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(3.03, 0.77))),
        MeshMaterial3d(materials.add(board("parkir"))),
        Transform::from_xyz(33.989, 0.68, 13.4)
            .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
    ));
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
        Transform::from_xyz(WARUNG_POS.x, 3.05, WARUNG_POS.y + 1.75),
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
        Transform::from_xyz(WARUNG_POS.x - 0.92, 1.43, WARUNG_POS.y + 1.64),
    ));
    // Meja + bangku plastik khas warung Indonesia
    let wood_mat = materials.add(Color::srgb(0.46, 0.28, 0.14));
    let stool_blue = materials.add(Color::srgb(0.16, 0.48, 0.72));
    let stool_red = materials.add(Color::srgb(0.78, 0.22, 0.20));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.30, 0.07, 0.76))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_xyz(-11., SIDEWALK_Y + 0.76, -8.98),
    ));
    for &(sx, sz) in &[(0.95, 1.90), (1.95, 1.90), (0.95, 2.40), (1.95, 2.40)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.06, 0.74, 0.06))),
            MeshMaterial3d(wood_mat.clone()),
            Transform::from_xyz(-12.45 + sx, SIDEWALK_Y + 0.37, -11.13 + sz),
        ));
    }
    for (i, &(sx, sz)) in [(0.55_f32, 2.15_f32), (2.35, 2.15)].iter().enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.207, 0.399))),
            MeshMaterial3d(if i == 0 {
                stool_blue.clone()
            } else {
                stool_red.clone()
            }),
            Transform::from_xyz(
                -12.45 + sx + if i == 0 { 0.08 } else { -0.08 },
                SIDEWALK_Y + 0.1995,
                -11.13 + sz,
            ),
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
    for &px in &[-8.2_f32, 11.5, 29.5] {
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
        Transform::from_xyz(KOS_POS.x - 1.35, 2.74, KOS_POS.y + 3.827),
    ));
    // Tali jemuran + 3 baju digantung di depan teras Kos
    let rope_mat = materials.add(Color::srgb(0.22, 0.20, 0.18));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.015, 2.5))),
        MeshMaterial3d(rope_mat),
        Transform::from_xyz(KOS_POS.x + 1.4, 2.38, KOS_POS.y + 3.48)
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
            Transform::from_xyz(KOS_POS.x + 0.72 + i as f32 * 0.68, 2.05, KOS_POS.y + 3.48),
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
    let pot = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/pot.glb"));
    for &(px, pz) in POTS {
        commands.spawn((
            WorldAssetRoot(pot.clone()),
            Transform::from_xyz(px, ground_height(px, pz), pz)
                .with_rotation(Quat::from_rotation_y(px)),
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
    // 6. Detil khas Indonesia: Toren air oranye di atap rumah/ruko, gapura gang & selokan beton!
    let tank_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.36, 0.06),
        perceptual_roughness: 0.42,
        ..default()
    });
    let tank_cap_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.17, 0.19),
        perceptual_roughness: 0.65,
        ..default()
    });
    let tank_mesh = meshes.add(Cylinder::new(0.46, 0.92));
    let tank_cap = meshes.add(Cylinder::new(0.28, 0.14));
    for &(tx, ty, tz) in &[
        (14.5_f32, 7.6_f32, -13.2_f32),
        (22.4, 7.8, -14.0),
        (-28.0, 7.5, -13.8),
        (-16.5, 5.2, -15.8),
        (41.0, 7.2, -14.5),
    ] {
        commands.spawn((
            Mesh3d(tank_mesh.clone()),
            MeshMaterial3d(tank_mat.clone()),
            Transform::from_xyz(tx, ty + 0.46, tz),
        ));
        commands.spawn((
            Mesh3d(tank_cap.clone()),
            MeshMaterial3d(tank_cap_mat.clone()),
            Transform::from_xyz(tx, ty + 0.99, tz),
        ));
    }
    // Gapura kampung merah-putih di mulut gang samping
    let gap_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.14, 0.14),
        perceptual_roughness: 0.72,
        ..default()
    });
    let gap_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.93, 0.89),
        perceptual_roughness: 0.75,
        ..default()
    });
    for &(gx, gz) in &[(-25.8_f32, -9.9_f32), (-33.7, 9.9), (37.5, 9.9)] {
        for &sx in &[-1.75_f32, 1.75_f32] {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.32, 3.25, 0.32))),
                MeshMaterial3d(gap_white.clone()),
                Transform::from_xyz(gx + sx, 1.625, gz),
            ));
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.38, 0.36, 0.38))),
                MeshMaterial3d(gap_red.clone()),
                Transform::from_xyz(gx + sx, 3.12, gz),
            ));
        }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(4.10, 0.42, 0.36))),
            MeshMaterial3d(gap_red.clone()),
            Transform::from_xyz(gx, 3.45, gz),
        ));
    }
    // Kisi-kisi selokan (got) sepanjang bahu jalan utama
    let drain_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.17, 0.18),
        metallic: 0.65,
        perceptual_roughness: 0.55,
        ..default()
    });
    let drain_mesh = meshes.add(Cuboid::new(1.15, 0.02, 0.38));
    for x in (-42..=42).step_by(12) {
        if (x as f32).abs() < 6.0 {
            continue;
        }
        for &dz in &[-ROAD_HALF_W + 0.25, ROAD_HALF_W - 0.25] {
            commands.spawn((
                Mesh3d(drain_mesh.clone()),
                MeshMaterial3d(drain_mat.clone()),
                Transform::from_xyz(x as f32, ROAD_Y + 0.008, dz),
            ));
        }
    }
    // Unit AC outdoor menempel di fasad ruko NE
    let ac_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.85, 0.81),
        perceptual_roughness: 0.55,
        ..default()
    });
    let ac_fan_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.15, 0.17),
        perceptual_roughness: 0.70,
        ..default()
    });
    for &rx in &[13.8_f32, 20.8, 27.8] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.76, 0.52, 0.26))),
            MeshMaterial3d(ac_mat.clone()),
            Transform::from_xyz(rx + 1.85, 3.65, -9.85),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.19, 0.03))),
            MeshMaterial3d(ac_fan_mat.clone()),
            Transform::from_xyz(rx + 1.72, 3.65, -9.71)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }

    // 7. Detil trotoar Indonesia kanan-kiri: bollard kuning-hitam simpang, tempat sampah pilah,
    // galon air 19L biru & tabung gas melon 3kg hijau di samping Warung Bu Sari & KOPDUS!
    let bol_dark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.13, 0.14),
        metallic: 0.45,
        perceptual_roughness: 0.48,
        ..default()
    });
    let bol_yellow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.78, 0.10),
        perceptual_roughness: 0.42,
        ..default()
    });
    let bol_body = meshes.add(Cylinder::new(0.068, 0.76));
    let bol_band = meshes.add(Cylinder::new(0.072, 0.15));
    for &(bx, bz) in &[
        (-7.25_f32, -5.28_f32),
        (-8.65, -5.28),
        (7.25, -5.28),
        (8.65, -5.28),
        (-7.25, 5.28),
        (-8.65, 5.28),
        (7.25, 5.28),
        (8.65, 5.28),
    ] {
        commands.spawn((
            Mesh3d(bol_body.clone()),
            MeshMaterial3d(bol_dark.clone()),
            Transform::from_xyz(bx, SIDEWALK_Y + 0.38, bz),
        ));
        commands.spawn((
            Mesh3d(bol_band.clone()),
            MeshMaterial3d(bol_yellow.clone()),
            Transform::from_xyz(bx, SIDEWALK_Y + 0.56, bz),
        ));
    }

    // Tempat sampah pilah Organik (hijau) & Anorganik (kuning) di trotoar kanan-kiri
    let bin_green = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.58, 0.24),
        perceptual_roughness: 0.46,
        ..default()
    });
    let bin_yellow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.72, 0.12),
        perceptual_roughness: 0.46,
        ..default()
    });
    let bin_mesh = meshes.add(Cylinder::new(0.18, 0.56));
    let bin_lid = meshes.add(Cylinder::new(0.20, 0.08));
    for &(tx, tz) in &[
        (-10.2_f32, -5.55_f32),
        (12.8, -5.55),
        (-19.2, 5.55),
        (-30.4, 5.55),
    ] {
        for (off, mat) in [(-0.22_f32, bin_green.clone()), (0.22, bin_yellow.clone())] {
            commands.spawn((
                Mesh3d(bin_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(tx + off, SIDEWALK_Y + 0.36, tz),
            ));
            commands.spawn((
                Mesh3d(bin_lid.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(tx + off, SIDEWALK_Y + 0.67, tz),
            ));
        }
    }

    // Galon air 19L biru bening & tabung LPG melon 3kg hijau di sisi Warung Bu Sari & KOPDUS
    let galon_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.56, 0.88, 0.82),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.14,
        reflectance: 0.55,
        ..default()
    });
    let gas_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.76, 0.34),
        metallic: 0.35,
        perceptual_roughness: 0.38,
        ..default()
    });
    let galon_body = meshes.add(Cylinder::new(0.135, 0.42));
    let galon_neck = meshes.add(Cylinder::new(0.045, 0.09));
    let gas_body = meshes.add(Cylinder::new(0.13, 0.30));
    let gas_collar = meshes.add(Cylinder::new(0.08, 0.07));
    for &(gx, gz) in &[
        (WARUNG_POS.x + 2.55, WARUNG_POS.y + 1.85),
        (WARUNG_POS.x + 2.86, WARUNG_POS.y + 1.85),
        (16.2, 26.8),
        (16.52, 26.8),
    ] {
        let gy = ground_height(gx, gz);
        commands.spawn((
            Mesh3d(galon_body.clone()),
            MeshMaterial3d(galon_mat.clone()),
            Transform::from_xyz(gx, gy + 0.21, gz),
        ));
        commands.spawn((
            Mesh3d(galon_neck.clone()),
            MeshMaterial3d(galon_mat.clone()),
            Transform::from_xyz(gx, gy + 0.46, gz),
        ));
    }
    for &(gx, gz) in &[
        (WARUNG_POS.x + 2.55, WARUNG_POS.y + 2.18),
        (WARUNG_POS.x + 2.86, WARUNG_POS.y + 2.18),
        (16.86, 26.8),
    ] {
        let gy = ground_height(gx, gz);
        commands.spawn((
            Mesh3d(gas_body.clone()),
            MeshMaterial3d(gas_mat.clone()),
            Transform::from_xyz(gx, gy + 0.15, gz),
        ));
        commands.spawn((
            Mesh3d(gas_collar.clone()),
            MeshMaterial3d(gas_mat.clone()),
            Transform::from_xyz(gx, gy + 0.33, gz),
        ));
    }
}

/// Membuat mesh polisi tidur parabolis tunggal khas jalanan Indonesia (lebar 0.86m, tinggi puncak 8.5cm)
/// lengkap dengan strip cat kuning-hitam termoplastik yang menempel sempurna pada kelengkungan permukaan!
fn spawn_speed_bump(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asphalt_mat: Handle<StandardMaterial>,
) {
    let half_z = ROAD_HALF_W - 0.24;
    let hw = SPEED_BUMP_HALF_W;
    let segs_x = 14_usize;
    let build_strip = |z0: f32, z1: f32, lift_eps: f32| -> Mesh {
        let mut positions = Vec::new();
        let mut normals = Vec::new();
        let mut uvs = Vec::new();
        let mut indices = Vec::new();
        for i in 0..=segs_x {
            let u = i as f32 / segs_x as f32;
            let dx = -hw + u * (2.0 * hw);
            let ang = dx / hw * std::f32::consts::FRAC_PI_2;
            let y = SPEED_BUMP_HEIGHT * ang.cos().powi(2) + lift_eps;
            // Turunan dy/dx = -H * pi / hw * cos(ang) * sin(ang)
            let dydx = -SPEED_BUMP_HEIGHT * (std::f32::consts::PI / (2.0 * hw)) * (2.0 * ang).sin();
            let n = Vec3::new(-dydx, 1.0, 0.0).normalize();
            positions.push([dx, y, z0]);
            positions.push([dx, y, z1]);
            normals.push(n.to_array());
            normals.push(n.to_array());
            uvs.push([u * 0.45, z0 * 0.15]);
            uvs.push([u * 0.45, z1 * 0.15]);
            if i < segs_x {
                let base = (i * 2) as u32;
                indices.extend_from_slice(&[
                    base,
                    base + 1,
                    base + 2,
                    base + 2,
                    base + 1,
                    base + 3,
                ]);
            }
        }
        let mut mesh = Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_indices(bevy::mesh::Indices::U32(indices));
        mesh
    };

    // Badan aspal utama melengkung penuh selebar jalur kendaraan
    commands.spawn((
        Mesh3d(meshes.add(build_strip(-half_z, half_z, 0.0))),
        MeshMaterial3d(asphalt_mat),
        Transform::from_xyz(SPEED_BUMP_X, ROAD_Y, 0.0),
    ));
    // Strip kuning-hitam bergantian (termoplastik agak pudar khas jalan lokal Indonesia)
    let yellow_paint = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.72, 0.16),
        perceptual_roughness: 0.78,
        ..default()
    });
    let black_paint = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.11, 0.12),
        perceptual_roughness: 0.84,
        ..default()
    });
    let bands = 12_usize;
    let span = half_z * 2.0;
    for b in 0..bands {
        let z0 = -half_z + span * (b as f32 / bands as f32) + 0.03;
        let z1 = -half_z + span * ((b + 1) as f32 / bands as f32) - 0.03;
        commands.spawn((
            Mesh3d(meshes.add(build_strip(z0, z1, 0.004))),
            MeshMaterial3d(if b % 2 == 0 {
                yellow_paint.clone()
            } else {
                black_paint.clone()
            }),
            Transform::from_xyz(SPEED_BUMP_X, ROAD_Y, 0.0),
        ));
    }

    // Rambu peringatan Dishub kuning berbentuk belah ketupat sebelum polisi tidur
    let pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.70, 0.72),
        metallic: 0.72,
        perceptual_roughness: 0.36,
        ..default()
    });
    let sign_yellow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.78, 0.08),
        perceptual_roughness: 0.42,
        ..default()
    });
    let sign_black = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.09, 0.10),
        perceptual_roughness: 0.55,
        ..default()
    });
    commands
        .spawn((
            Transform::from_xyz(SPEED_BUMP_X - 3.2, SIDEWALK_Y, -5.35),
            Visibility::Visible,
        ))
        .with_children(|r| {
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.04, 2.25))),
                MeshMaterial3d(pole_mat),
                Transform::from_xyz(0.0, 1.125, 0.0),
            ));
            // Bingkai belah ketupat hitam + latar kuning + simbol gundukan polisi tidur khas Dishub
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.036, 0.60, 0.60))),
                MeshMaterial3d(sign_black.clone()),
                Transform::from_xyz(0.0, 2.22, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_4)),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.044, 0.52, 0.52))),
                MeshMaterial3d(sign_yellow),
                Transform::from_xyz(0.0, 2.22, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_4)),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.052, 0.055, 0.34))),
                MeshMaterial3d(sign_black.clone()),
                Transform::from_xyz(0.0, 2.13, 0.0),
            ));
            r.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.095, 0.054))),
                MeshMaterial3d(sign_black),
                Transform::from_xyz(0.0, 2.18, 0.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ));
        });
}

/// 4 tiang lampu merah APILL kantilever khas Dishub Indonesia di persimpangan utama `(±5.55, ±5.55)`
/// lengkap dengan layar hitung mundur angka LED 2-digit (01..27 dtk) berwarna sesuai fase aktif!
fn spawn_traffic_light_poles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let digit_imgs = crate::textures::build_led_digit_textures(images);
    let make_digit_mats = |materials: &mut Assets<StandardMaterial>,
                           base: Color,
                           emissive: LinearRgba|
     -> [Handle<StandardMaterial>; 10] {
        std::array::from_fn(|d| {
            materials.add(StandardMaterial {
                base_color: base,
                base_color_texture: Some(digit_imgs[d].clone()),
                emissive,
                emissive_texture: Some(digit_imgs[d].clone()),
                unlit: true,
                ..default()
            })
        })
    };
    let digits_green = make_digit_mats(
        materials,
        Color::srgb(0.16, 1.0, 0.45),
        LinearRgba::new(0.8, 12.0, 3.8, 1.0),
    );
    let digits_yellow = make_digit_mats(
        materials,
        Color::srgb(1.0, 0.84, 0.14),
        LinearRgba::new(12.0, 8.5, 0.5, 1.0),
    );
    let digits_red = make_digit_mats(
        materials,
        Color::srgb(1.0, 0.20, 0.14),
        LinearRgba::new(13.5, 1.1, 0.6, 1.0),
    );
    let mats = TrafficLightMats {
        red_on: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.14, 0.10),
            emissive: LinearRgba::new(18.0, 1.2, 0.8, 1.0),
            unlit: true,
            ..default()
        }),
        red_off: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.05, 0.05),
            perceptual_roughness: 0.35,
            ..default()
        }),
        yellow_on: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.82, 0.10),
            emissive: LinearRgba::new(16.0, 11.5, 0.6, 1.0),
            unlit: true,
            ..default()
        }),
        yellow_off: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.13, 0.04),
            perceptual_roughness: 0.35,
            ..default()
        }),
        green_on: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.96, 0.42),
            emissive: LinearRgba::new(1.0, 16.0, 5.2, 1.0),
            unlit: true,
            ..default()
        }),
        green_off: materials.add(StandardMaterial {
            base_color: Color::srgb(0.04, 0.15, 0.08),
            perceptual_roughness: 0.35,
            ..default()
        }),
        digits_green,
        digits_yellow,
        digits_red,
    };
    let pole_steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.65, 0.68),
        metallic: 0.78,
        perceptual_roughness: 0.32,
        ..default()
    });
    let housing_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.11, 0.12),
        metallic: 0.25,
        perceptual_roughness: 0.55,
        ..default()
    });
    let stripe_yellow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.78, 0.10),
        perceptual_roughness: 0.45,
        ..default()
    });

    let mast_mesh = meshes.add(Cylinder::new(0.10, 5.55));
    let base_band = meshes.add(Cylinder::new(0.115, 0.24));
    let arm_mesh = meshes.add(Cylinder::new(0.075, 2.85));
    let head_box = meshes.add(Cuboid::new(0.42, 1.16, 0.34));
    let sub_box = meshes.add(Cuboid::new(0.34, 0.92, 0.28));
    let lens_big = meshes.add(Cylinder::new(0.135, 0.05));
    let lens_sub = meshes.add(Cylinder::new(0.105, 0.05));
    let hood_big = meshes.add(Cuboid::new(0.32, 0.04, 0.22));
    let cd_box = meshes.add(Cuboid::new(0.56, 0.44, 0.22));
    let cd_digit = meshes.add(Rectangle::new(0.22, 0.33));

    // (x, z, yaw, ns_axis): LHT dekat kiri pengendara yang mendekat!
    // NW (-5.55, -5.55) -> EW Eastbound (+X), arm ke +Z, menghadap -X (yaw = -PI/2)
    // SE ( 5.55,  5.55) -> EW Westbound (-X), arm ke -Z, menghadap +X (yaw = +PI/2)
    // NE ( 5.55, -5.55) -> NS Southbound (+Z), arm ke -X, menghadap -Z (yaw = PI)
    // SW (-5.55,  5.55) -> NS Northbound (-Z), arm ke +X, menghadap +Z (yaw = 0)
    let corners = [
        (-5.55_f32, -5.55_f32, -std::f32::consts::FRAC_PI_2, false),
        (5.55, 5.55, std::f32::consts::FRAC_PI_2, false),
        (5.55, -5.55, std::f32::consts::PI, true),
        (-5.55, 5.55, 0.0, true),
    ];
    for (cx, cz, yaw, ns_axis) in corners {
        commands
            .spawn((
                Transform::from_xyz(cx, SIDEWALK_Y, cz).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Visible,
            ))
            .with_children(|r| {
                // Tiang utama galvanis + belang kuning-hitam pangkal khas Dishub
                r.spawn((
                    Mesh3d(mast_mesh.clone()),
                    MeshMaterial3d(pole_steel.clone()),
                    Transform::from_xyz(0.0, 2.775, 0.0),
                ));
                for b in 0..4 {
                    r.spawn((
                        Mesh3d(base_band.clone()),
                        MeshMaterial3d(if b % 2 == 0 {
                            stripe_yellow.clone()
                        } else {
                            housing_mat.clone()
                        }),
                        Transform::from_xyz(0.0, 0.16 + b as f32 * 0.24, 0.0),
                    ));
                }
                // Lengan kantilever menjorok ke atas lajur kendaraan (+X lokal)
                r.spawn((
                    Mesh3d(arm_mesh.clone()),
                    MeshMaterial3d(pole_steel.clone()),
                    Transform::from_xyz(1.42, 5.38, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ));

                // Rumah lampu utama di ujung kantilever (menghadap +Z lokal)
                r.spawn((
                    Mesh3d(head_box.clone()),
                    MeshMaterial3d(housing_mat.clone()),
                    Transform::from_xyz(2.48, 4.92, 0.0),
                ));
                for &(dy, aspect) in &[
                    (0.36_f32, SignalAspect::Red),
                    (0.0, SignalAspect::Yellow),
                    (-0.36, SignalAspect::Green),
                ] {
                    let init_mat = match aspect {
                        SignalAspect::Red => mats.red_off.clone(),
                        SignalAspect::Yellow => mats.yellow_off.clone(),
                        SignalAspect::Green => mats.green_off.clone(),
                    };
                    r.spawn((
                        TrafficLamp {
                            ns_axis,
                            aspect,
                            ped: false,
                        },
                        Mesh3d(lens_big.clone()),
                        MeshMaterial3d(init_mat),
                        Transform::from_xyz(2.48, 4.92 + dy, 0.175)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    ));
                    // Tudung anti-silau (visor) di atas setiap lensa
                    r.spawn((
                        Mesh3d(hood_big.clone()),
                        MeshMaterial3d(housing_mat.clone()),
                        Transform::from_xyz(2.48, 4.92 + dy + 0.145, 0.25),
                    ));
                }
                // Layar hitung mundur LED 2-digit angka detik (01..27) di samping rumah lampu utama
                r.spawn((
                    Mesh3d(cd_box.clone()),
                    MeshMaterial3d(housing_mat.clone()),
                    Transform::from_xyz(1.92, 5.05, 0.02),
                ));
                r.spawn((
                    TrafficCountdownDigit {
                        ns_axis,
                        is_tens: true,
                    },
                    Mesh3d(cd_digit.clone()),
                    MeshMaterial3d(mats.digits_green[2].clone()),
                    Transform::from_xyz(1.80, 5.05, 0.136),
                ));
                r.spawn((
                    TrafficCountdownDigit {
                        ns_axis,
                        is_tens: false,
                    },
                    Mesh3d(cd_digit.clone()),
                    MeshMaterial3d(mats.digits_green[2].clone()),
                    Transform::from_xyz(2.04, 5.05, 0.136),
                ));

                // Rumah lampu sekunder di ketinggian mata pengendara (3.1 m di badan tiang)
                r.spawn((
                    Mesh3d(sub_box.clone()),
                    MeshMaterial3d(housing_mat.clone()),
                    Transform::from_xyz(0.28, 3.12, 0.0),
                ));
                for &(dy, aspect) in &[
                    (0.28_f32, SignalAspect::Red),
                    (0.0, SignalAspect::Yellow),
                    (-0.28, SignalAspect::Green),
                ] {
                    let init_mat = match aspect {
                        SignalAspect::Red => mats.red_off.clone(),
                        SignalAspect::Yellow => mats.yellow_off.clone(),
                        SignalAspect::Green => mats.green_off.clone(),
                    };
                    r.spawn((
                        TrafficLamp {
                            ns_axis,
                            aspect,
                            ped: false,
                        },
                        Mesh3d(lens_sub.clone()),
                        MeshMaterial3d(init_mat),
                        Transform::from_xyz(0.28, 3.12 + dy, 0.145)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    ));
                }
                // Rumah lampu penyeberang pejalan kaki 2 aspek menghadap zebra cross (+X lokal)
                r.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.18, 0.54, 0.24))),
                    MeshMaterial3d(housing_mat.clone()),
                    Transform::from_xyz(0.09, 2.38, 0.12),
                ));
                for &(dy, aspect) in &[(0.13_f32, SignalAspect::Red), (-0.13, SignalAspect::Green)]
                {
                    r.spawn((
                        TrafficLamp {
                            ns_axis,
                            aspect,
                            ped: true,
                        },
                        Mesh3d(lens_sub.clone()),
                        MeshMaterial3d(if aspect == SignalAspect::Red {
                            mats.red_on.clone()
                        } else {
                            mats.green_off.clone()
                        }),
                        Transform::from_xyz(0.175, 2.38 + dy, 0.12)
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                    ));
                }
            });
    }
    commands.insert_resource(mats);
}

fn spawn_tropical_foliage(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let palm1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/kelapa.glb"));
    let tree1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/beringin.glb"));
    let bush1 = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/semak.glb"));
    let sign_np =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/props/sign_noparking.glb"));
    let curb_mat = materials.add(Color::srgb(0.68, 0.65, 0.58));
    let soil_mat = materials.add(Color::srgb(0.32, 0.24, 0.16));

    for (i, &(x, z, kind, scale)) in PLANTS.iter().enumerate() {
        let sc = match kind {
            0 | 1 => palm1.clone(),
            _ => tree1.clone(),
        };
        let gy = ground_height(x, z);
        // Bak pohon beton + tanah gelap agar pohon tampak nyata tertanam (tidak melayang!)
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.55, 0.22, 1.55))),
            MeshMaterial3d(curb_mat.clone()),
            Transform::from_xyz(x, gy + 0.11, z),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.26, 0.24, 1.26))),
            MeshMaterial3d(soil_mat.clone()),
            Transform::from_xyz(x, gy + 0.12, z),
        ));
        commands.spawn((
            WorldAssetRoot(sc),
            Transform::from_xyz(x, gy + 0.10, z)
                .with_rotation(Quat::from_rotation_y(i as f32 * 0.9))
                .with_scale(Vec3::splat(scale)),
        ));
        commands.spawn((
            WorldAssetRoot(bush1.clone()),
            Transform::from_xyz(x + 1.15, ground_height(x + 1.15, z + 0.5), z + 0.5)
                .with_scale(Vec3::splat(0.75)),
        ));
    }

    // Extend the planted verges along both approaches beyond the playable blocks.
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            for i in 0..7 {
                let a = s * (64. + i as f32 * 7.8);
                for (x, z) in [(a, t * 9.2), (t * 9., a)] {
                    if crate::district::plots().any(|&[px, pz, w, d, _]| {
                        (x - px).abs() < w + 2. && (z - pz).abs() < d + 2.
                    }) || (z - VIADUCT_Z).abs() < 7.5
                        || !crate::district::lane_clearance(x, z, 1.5)
                        || ground_height(x, z) > 0.
                    {
                        continue;
                    }
                    commands.spawn((
                        WorldAssetRoot(if i % 3 == 0 {
                            tree1.clone()
                        } else {
                            palm1.clone()
                        }),
                        Transform::from_xyz(x, 0., z)
                            .with_scale(Vec3::splat(1. + 0.11 * (i % 4) as f32))
                            .with_rotation(Quat::from_rotation_y(a)),
                    ));
                }
            }
        }
    }
    commands.spawn((
        WorldAssetRoot(sign_np),
        Transform::from_xyz(9.2, SIDEWALK_Y, 6.2).with_scale(Vec3::splat(1.2)),
    ));
}

fn spawn_animated_npcs(commands: &mut Commands, asset_server: &AssetServer) {
    let mut seeds = il_core::Rng::new(if std::env::var_os("INFO_LOKER_CAPTURE").is_some() {
        93
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64
    });
    // 10 pejalan kaki di trotoar Utara & Selatan dengan 10 karakter BERBEDA (nol kembaran!)
    let walk_defs: &[(&str, &str, f32, f32, f32, f32)] = &[
        (
            "man_casual",
            "models/kota/npc_man_casual.glb",
            -6.3,
            1.44,
            1.0,
            1.01,
        ),
        (
            "woman_casual",
            "models/kota/npc_woman_casual.glb",
            -6.9,
            1.30,
            -1.0,
            0.98,
        ),
        (
            "man_ojol",
            "models/kota/npc_man_ojol.glb",
            6.3,
            1.56,
            1.0,
            1.00,
        ),
        (
            "woman_batik",
            "models/kota/npc_woman_batik.glb",
            6.8,
            1.32,
            -1.0,
            0.97,
        ),
        (
            "man_flanel",
            "models/kota/npc_man_flanel.glb",
            -6.1,
            1.48,
            -1.0,
            1.03,
        ),
        (
            "woman_hijab_muda",
            "models/kota/npc_woman_hijab_muda.glb",
            6.1,
            1.38,
            1.0,
            0.99,
        ),
        (
            "man_casual2",
            "models/kota/npc_man_casual2.glb",
            -6.6,
            1.36,
            1.0,
            1.02,
        ),
        (
            "woman_worker",
            "models/kota/npc_woman_worker.glb",
            6.6,
            1.42,
            -1.0,
            1.00,
        ),
        (
            "man_suit",
            "models/kota/npc_man_suit.glb",
            -6.4,
            1.50,
            1.0,
            1.04,
        ),
        (
            "woman_pasar",
            "models/kota/npc_woman_pasar.glb",
            6.4,
            1.24,
            -1.0,
            0.96,
        ),
    ];
    for (i, &(key, path, z, spd, dir, scale)) in walk_defs.iter().enumerate() {
        let start_x = -42.5 + i as f32 * 9.2;
        let min_tier = if i < 5 {
            1
        } else if i < 8 {
            2
        } else {
            3
        };
        commands
            .spawn((
                Body::Person,
                CharAnimState::new(key, AnimClip::Walk),
                DistrictCrowd { min_tier },
                DistrictHidden(false),
                SidewalkNpc {
                    detour: default(),
                    z_walk: z,
                    velocity: Vec2::X * dir * spd,
                    blocked_time: 0.,
                    stroll_timer: 2. + seeds.f32() * 10.,
                    routine: Routine::new(seeds.next_u64()),
                    pause: 0.,
                    speed: spd,
                    dir,
                    min_x: -118.0,
                    max_x: 118.0,
                },
                Transform::from_xyz(start_x, ground_height(start_x, z), z)
                    .with_scale(Vec3::splat(scale))
                    .with_rotation(Quat::from_rotation_y(if dir > 0.0 {
                        -std::f32::consts::FRAC_PI_2
                    } else {
                        std::f32::consts::FRAC_PI_2
                    })),
                Visibility::Visible,
            ))
            .with_children(|r| {
                r.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
    }

    // Warga di depan toko, warung, pangkalan & gerobak — tanpa kembaran berdekatan & tanpa ngobrol sendiri!
    let face_shot = std::env::var("INFO_LOKER_DEBUG").as_deref() == Ok("faces");
    let idle_defs: &[(&str, &str, f32, f32, f32, AnimClip)] = &[
        (
            "ibu_hijab",
            "models/kota/npc_ibu_hijab.glb",
            -13.86,
            -8.84,
            if face_shot { 2.85 } else { -1.95 },
            AnimClip::Idle,
        ),
        (
            "bapak_peci",
            "models/kota/npc_bapak_peci.glb",
            -15.82,
            if face_shot { -8.25 } else { -8.52 },
            if face_shot { 2.75 } else { -1.69 },
            AnimClip::Idle,
        ),
        (
            "man_worker",
            "models/kota/npc_man_worker.glb",
            -12.80,
            -8.45,
            if face_shot { 3.30 } else { 1.16 },
            AnimClip::Idle,
        ),
        (
            "man_flanel",
            "models/kota/npc_man_flanel.glb",
            16.0,
            -6.9,
            0.0,
            AnimClip::Idle,
        ),
        (
            "woman_hijab_muda",
            "models/kota/npc_woman_hijab_muda.glb",
            -38.0,
            -6.9,
            0.0,
            AnimClip::Idle,
        ),
        // Pengunjung duduk santai makan di meja Warung Bu Sari (karakter unik berbeda dari 3 warga di sebelahnya!)
        (
            "man_santai",
            "models/kota/npc_man_santai.glb",
            -11.9,
            -8.98,
            -1.57,
            AnimClip::Sit,
        ),
        (
            "woman_batik",
            "models/kota/npc_woman_batik.glb",
            -10.1,
            -8.98,
            1.57,
            AnimClip::Sit,
        ),
        // Pasangan warga benar-benar berhadapan & mengobrol di pelataran KOPDUS (jarak 1.45m!)
        (
            "woman_pasar",
            "models/kota/npc_woman_pasar.glb",
            18.4,
            26.2,
            -std::f32::consts::FRAC_PI_2,
            AnimClip::IdleTalk,
        ),
        (
            "man_ojol",
            "models/kota/npc_man_ojol.glb",
            19.85,
            26.2,
            std::f32::consts::FRAC_PI_2,
            AnimClip::IdleTalk,
        ),
    ];
    let vendors = crate::district::CARTS
        .iter()
        .enumerate()
        .map(|(i, &(x, z, _))| {
            let (key, path) = CHAR_MODELS[[6, 7, 10, 13][i % 4]];
            let (vx, vz, yaw) = cart_vendor_slot(i, x, z);
            (key, path, vx, vz, yaw, AnimClip::Idle, true)
        });
    let residents = idle_defs
        .iter()
        .copied()
        .map(|(k, p, x, z, y, c)| (k, p, x, z, y, c, false));
    for (idx, (key, path, x, z, yaw, clip, is_vendor)) in residents.chain(vendors).enumerate() {
        let seat_slot = if clip == AnimClip::Sit {
            Some(if x < -11.0 { 0 } else { 1 })
        } else {
            None
        };
        let home_pos = if is_vendor {
            Vec2::new(x, z)
        } else {
            // Pintu rumah/kos/ruko tempat warga pulang beristirahat saat larut malam
            match idx % 4 {
                0 => Vec2::new(-18.0, -9.8),
                1 => Vec2::new(14.0, -9.4),
                2 => Vec2::new(-15.0, 9.4),
                _ => Vec2::new(22.0, 26.8),
            }
        };
        let stay_at_faces = face_shot && idx < 3;
        let night_owl = !is_vendor && (idx == 5 || idx == 7);
        let init_state = if clip == AnimClip::Sit {
            CitizenState::Sitting
        } else {
            CitizenState::Browsing
        };
        commands
            .spawn((
                Body::Person,
                NpcActivity {
                    base_yaw: yaw,
                    home_pos,
                    goal: Vec2::new(x, z),
                    velocity: Vec2::ZERO,
                    detour: default(),
                    state: init_state,
                    seat_slot,
                    is_vendor,
                    night_owl,
                    stay_at_faces,
                    indoors: false,
                    seated: clip == AnimClip::Sit,
                    timer: if is_vendor {
                        4.0 + (idx as f32 * 1.9) % 5.0
                    } else if clip == AnimClip::Sit {
                        18.0 + (idx as f32 * 5.7) % 22.0
                    } else {
                        3.0 + (idx as f32 * 2.4) % 9.0
                    },
                    stuck_t: 0.0,
                    seed: idx as f32 * 1.71 + x * 0.13 + z * 0.19,
                    talk_cd: 3.5 + ((idx as f32 * 1.9) % 5.0),
                    focus: None,
                    rng: il_core::Rng::new(seeds.next_u64()),
                },
                {
                    let mut idle = CharAnimState::new(
                        key,
                        if clip == AnimClip::Wave {
                            AnimClip::Idle
                        } else {
                            clip
                        },
                    );
                    if clip == AnimClip::Wave {
                        idle.greeting_at = Some(Vec2::new(x, z));
                    }
                    idle.pace = 0.88 + 0.11 * (x + z).sin();
                    idle
                },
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
type BeaconLifeFilter = (
    With<ObjectiveBeacon>,
    Without<AmbientTraffic>,
    Without<SidewalkNpc>,
    Without<ParkableMotor>,
    Without<NpcActivity>,
);

#[derive(SystemParam)]
pub struct DriveSensors<'w, 's> {
    boot: Option<Res<'w, crate::creator::VisualBootState>>,
    sfx: ResMut<'w, SfxQueue>,
    signal: Option<Res<'w, TrafficSignal>>,
    police: Option<ResMut<'w, PoliceIncident>>,
    footwork: Local<'s, crate::locomotion::Footwork>,
    red_light_cd: Local<'s, f32>,
}

#[derive(SystemParam)]
pub struct WorldLifeAudio<'w, 's> {
    spatial_audio: ResMut<'w, crate::sfx::SpatialAudioState>,
    spatial_sfx: ResMut<'w, crate::sfx::SpatialSfxQueue>,
    signal: Option<Res<'w, TrafficSignal>>,
    hero_sync: Option<Res<'w, crate::anims::HeroStepSync>>,
    step_timer: Local<'s, f32>,
    npc_step_timer: Local<'s, f32>,
    prev_player_pos: Local<'s, Option<Vec2>>,
    prev_step_phase: Local<'s, Option<f32>>,
}

#[allow(clippy::too_many_arguments)]
pub fn move_player_angkot_and_camera(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut eating: ResMut<EatingSeq>,
    mut sensors: DriveSensors,
    colliders: Res<WorldColliders>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut contacts: ResMut<Contacts>,
    mut player_q: Query<
        (
            Entity,
            &mut Transform,
            &mut Visibility,
            &mut CharAnimState,
            &mut NearbyInteract,
        ),
        With<Player>,
    >,
    mut angkot_q: Query<(Entity, &mut Transform), AngkotFilter>,
    mut amb_q: Query<(Entity, &mut Transform), AmbFilter>,
    mut cam_q: Query<(&mut Transform, &mut FollowCamera), CamFilter>,
    motors_q: Query<(Entity, &Transform, &ParkableMotor), MotorReadFilter>,
) {
    let dt = time.delta_secs().min(0.08);
    *sensors.red_light_cd = (*sensors.red_light_cd - dt).max(0.0);
    session.police_pullover_timer = (session.police_pullover_timer - dt).max(0.0);
    if matches!(
        session.phase,
        GamePhase::Jakarta | GamePhase::Sleeping | GamePhase::CharCreator
    ) {
        sensors.footwork.reset();
        mouse_motion.clear();
        mouse_wheel.clear();
        return;
    }
    session.tick_clock(time.delta_secs());
    if eating.active() {
        eating.timer = (eating.timer - dt).max(0.0);
    }

    let Ok((player_id, mut player_tf, mut player_vis, mut anim, mut nearby)) =
        player_q.single_mut()
    else {
        return;
    };
    let Ok((angkot_id, mut angkot_tf)) = angkot_q.single_mut() else {
        return;
    };
    let Ok((amb_id, mut amb_tf)) = amb_q.single_mut() else {
        return;
    };
    let Ok((mut cam_tf, mut cam)) = cam_q.single_mut() else {
        return;
    };

    // Posisi sesi juga berlaku saat kendaraan ditinggal, setelah tidur, atau saat memuat save.
    let driving = session.driving_angkot || session.driving_ambulans;
    if driving || session.phase != GamePhase::Playing {
        sensors.footwork.reset();
    }
    *player_vis = Visibility::Visible;
    if !driving && player_tf.translation.xz() != session.player_pos {
        let p = session.player_pos;
        player_tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
        player_tf.rotation = Quat::from_rotation_y(session.player_yaw);
    }
    for (tf, pos, yaw) in [
        (&mut *amb_tf, session.amb_pos, session.amb_yaw),
        (&mut *angkot_tf, session.angkot_pos, session.angkot_yaw),
    ] {
        *tf = Body::Van.pose(pos, yaw);
    }
    if driving {
        let v_tf = if session.driving_ambulans {
            *amb_tf
        } else {
            *angkot_tf
        };
        player_tf.translation = v_tf.transform_point(crate::parking::VAN_SEAT);
        player_tf.rotation = v_tf.rotation;
        anim.set_locomotion(AnimClip::Drive);
    }

    if session.phase == GamePhase::Opening {
        if std::env::var_os("INFO_LOKER_CAPTURE").is_none()
            && sensors.boot.as_ref().is_none_or(|b| b.ready)
        {
            session.opening_time += time.delta_secs();
            if session.opening_time >= crate::state::OPENING_DURATION {
                session.phase = GamePhase::Menu;
                session.opening_time = 0.0;
            }
        }
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    } else if session.phase == GamePhase::Roulette {
        if !session.roulette_settled {
            let prev = session.roulette_shown;
            session.roulette_time += time.delta_secs();
            let total = 2.2_f32;
            if session.roulette_time >= total {
                session.roulette_settled = true;
                session.roulette_shown = session.roulette_target;
                sensors.sfx.0.push(SfxKind::Promo);
            } else {
                // Deselerasi mulus: cepat di awal, melambat menjelang berhenti
                let p = (session.roulette_time / total).clamp(0.0, 1.0);
                let step = ((1.0 - (1.0 - p).powi(3)) * 18.0) as usize;
                let shown = (session.roulette_target + step) % crate::state::FATE_CARDS.len();
                session.roulette_shown = shown;
                if shown != prev {
                    sensors.sfx.0.push(SfxKind::Click);
                }
            }
        }
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    } else if session.phase == GamePhase::Menu {
        cam.yaw = -0.89;
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
    } else if session.phase == GamePhase::Playing {
        let mut delta = Vec2::ZERO;
        for ev in mouse_motion.read() {
            delta += ev.delta;
        }
        if !cam.smooth_init || (cam.yaw - cam.yaw_target).abs() > 0.65 {
            cam.yaw_target = cam.yaw;
            cam.pitch_target = cam.pitch;
            cam.smooth_init = true;
        }
        let sens = session.settings.mouse_sens;
        cam.yaw_target -= delta.x * 0.0030 * sens;
        cam.pitch_target = (cam.pitch_target + delta.y * 0.0026 * sens).clamp(-0.48, 1.05);
        let look_blend = 1.0 - (-34.0 * dt).exp();
        cam.yaw += (cam.yaw_target - cam.yaw) * look_blend;
        cam.pitch += (cam.pitch_target - cam.pitch) * look_blend;
        for ev in mouse_wheel.read() {
            let step = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.85,
                MouseScrollUnit::Pixel => ev.y * 0.02,
            };
            cam.distance = (cam.distance - step).clamp(3.6, 20.0);
        }

        // Masuk / turun angkot atau ambulans dengan [F]
        if keys.just_pressed(KeyCode::KeyF) {
            if session.transferring() {
                session.toast = "Tunggu sampai proses naik atau turun selesai.".into();
            } else if driving && session.angkot_speed.abs().max(session.amb_speed.abs()) > 0.25 {
                session.toast = "Tahan [Spasi] sampai berhenti sebelum turun.".into();
            } else if driving {
                let (pos, yaw) = if session.driving_ambulans {
                    (session.amb_pos, session.amb_yaw)
                } else {
                    (session.angkot_pos, session.angkot_yaw)
                };
                let Some(p) = contacts.exit(player_id, pos, yaw, &colliders.boxes) else {
                    session.toast = "Pintu terhalang. Geser kendaraan dulu.".into();
                    return;
                };
                session.driving_ambulans = false;
                session.driving_angkot = false;
                session.amb_siren = false;
                session.amb_speed = 0.;
                session.angkot_speed = 0.;
                session.player_pos = p;
                player_tf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
                player_tf.rotation = Quat::from_rotation_y(session.player_yaw);
                anim.set_locomotion(AnimClip::Idle);
                *player_vis = Visibility::Visible;
                session.toast = "Turun dari kendaraan.".into();
                sensors.sfx.0.push(SfxKind::Click);
            } else if session.can_enter_ambulance() {
                session.driving_ambulans = true;
                contacts.remove(player_id);
                *player_vis = Visibility::Visible;
                anim.set_locomotion(AnimClip::Drive);
                session.toast = "[G] Sirene · [J] Klakson · [F] Turun saat berhenti".into();
                sensors.sfx.0.push(SfxKind::Click);
            } else if session.can_enter_angkot() {
                session.driving_angkot = true;
                contacts.remove(player_id);
                *player_vis = Visibility::Visible;
                anim.set_locomotion(AnimClip::Drive);
                session.toast = "Layani 3 halte · [J] Klakson · [F] Turun saat berhenti".into();
                sensors.sfx.0.push(SfxKind::Whistle);
            } else {
                session.toast = "Dekati kendaraan yang ditugaskan untuk pekerjaanmu.".into();
            }
        }

        if session.driving_ambulans {
            if keys.just_pressed(KeyCode::KeyG) {
                session.amb_siren = !session.amb_siren;
                if session.amb_siren {
                    sensors.sfx.0.push(SfxKind::Siren);
                    session.toast = "Sirene ambulans AKTIF!".into();
                } else {
                    session.toast = "Sirene ambulans dimatikan.".into();
                }
            }
            let prev_pos = session.amb_pos;
            let (steer, speed) = crate::transit::controls(&session, &keys, dt);
            let (next, yaw, mut speed) = contacts.drive(
                amb_id,
                session.amb_pos,
                session.amb_yaw,
                speed,
                steer,
                dt,
                &colliders.boxes,
            );
            // Efek fisik & bunyi suspensi saat melewati polisi tidur tunggal di x = SPEED_BUMP_X
            if ((prev_pos.x - SPEED_BUMP_X) * (next.x - SPEED_BUMP_X) <= 0.0)
                && (prev_pos.x - next.x).abs() > 0.001
                && next.y.abs() < ROAD_HALF_W
                && speed.abs() > 1.2
            {
                sensors.sfx.0.push(SfxKind::BumpThump);
                if speed.abs() > 6.5 {
                    speed *= 0.84;
                }
            }
            if *sensors.red_light_cd <= 0.0
                && !session.amb_siren
                && let Some(sig) = sensors.signal.as_deref()
            {
                let ran_ew = next.y.abs() < ROAD_HALF_W
                    && prev_pos.x.abs() > 7.8
                    && next.x.abs() <= 7.8
                    && sig.ew_aspect() == SignalAspect::Red;
                let ran_ns = next.x.abs() < ROAD_HALF_W
                    && prev_pos.y.abs() > 7.8
                    && next.y.abs() <= 7.8
                    && sig.ns_aspect() == SignalAspect::Red;
                if ran_ew || ran_ns {
                    session.apply_red_light_fine();
                    speed = 0.0;
                    sensors.sfx.0.push(SfxKind::Whistle);
                    sensors.sfx.0.push(SfxKind::Siren);
                    if let Some(pol) = sensors.police.as_deref_mut() {
                        pol.start_player_fine();
                    }
                    *sensors.red_light_cd = 10.0;
                }
            }
            session.amb_pos = next;
            session.amb_yaw = yaw;
            session.amb_speed = speed;
            session.player_pos = next;
            *amb_tf = Body::Van.pose(next, yaw);
            player_tf.translation = amb_tf.transform_point(crate::parking::VAN_SEAT);
            player_tf.rotation = amb_tf.rotation;
            anim.set_locomotion(AnimClip::Drive);
            contacts.place(amb_id, Body::Van, next, yaw);
            cam.yaw = follow(cam.yaw, yaw, 3.5, dt);
            cam.yaw_target = cam.yaw;
            let fwd = crate::motion::direction(yaw);
            session.wrong_way = next.x.abs() > 7.5
                && next.y.abs() < 4.9
                && speed.abs() > 1.5
                && ((next.y < -0.6 && fwd.x * speed.signum() < -0.45)
                    || (next.y > 0.6 && fwd.x * speed.signum() > 0.45));
            // Alur naik/turun pasien nyata ditangani `ambulance::update_ambulance_and_pax`!
        } else if session.driving_angkot {
            let prev_pos = session.angkot_pos;
            let (steer, speed) = crate::transit::controls(&session, &keys, dt);
            if speed.abs() > session.angkot_speed.abs() {
                session.angkot_fuel = (session.angkot_fuel - dt * 0.65).max(0.);
            }
            let (next, yaw, mut speed) = contacts.drive(
                angkot_id,
                session.angkot_pos,
                session.angkot_yaw,
                speed,
                steer,
                dt,
                &colliders.boxes,
            );
            if ((prev_pos.x - SPEED_BUMP_X) * (next.x - SPEED_BUMP_X) <= 0.0)
                && (prev_pos.x - next.x).abs() > 0.001
                && next.y.abs() < ROAD_HALF_W
                && speed.abs() > 1.2
            {
                sensors.sfx.0.push(SfxKind::BumpThump);
                if speed.abs() > 6.5 {
                    speed *= 0.84;
                }
            }
            if *sensors.red_light_cd <= 0.0
                && let Some(sig) = sensors.signal.as_deref()
            {
                let ran_ew = next.y.abs() < ROAD_HALF_W
                    && prev_pos.x.abs() > 7.8
                    && next.x.abs() <= 7.8
                    && sig.ew_aspect() == SignalAspect::Red;
                let ran_ns = next.x.abs() < ROAD_HALF_W
                    && prev_pos.y.abs() > 7.8
                    && next.y.abs() <= 7.8
                    && sig.ns_aspect() == SignalAspect::Red;
                if ran_ew || ran_ns {
                    session.apply_red_light_fine();
                    speed = 0.0;
                    sensors.sfx.0.push(SfxKind::Whistle);
                    sensors.sfx.0.push(SfxKind::Siren);
                    if let Some(pol) = sensors.police.as_deref_mut() {
                        pol.start_player_fine();
                    }
                    *sensors.red_light_cd = 10.0;
                }
            }
            session.angkot_pos = next;
            session.angkot_yaw = yaw;
            session.angkot_speed = speed;
            session.player_pos = next;
            *angkot_tf = Body::Van.pose(next, yaw);
            player_tf.translation = angkot_tf.transform_point(crate::parking::VAN_SEAT);
            player_tf.rotation = angkot_tf.rotation;
            anim.set_locomotion(AnimClip::Drive);
            contacts.place(angkot_id, Body::Van, next, yaw);
            cam.yaw = follow(cam.yaw, yaw, 3.5, dt);
            cam.yaw_target = cam.yaw;
            let fwd = crate::motion::direction(yaw);
            session.wrong_way = next.x.abs() > 7.5
                && next.y.abs() < 4.9
                && speed.abs() > 1.5
                && ((next.y < -0.6 && fwd.x * speed.signum() < -0.45)
                    || (next.y > 0.6 && fwd.x * speed.signum() > 0.45));
        } else if eating.active() {
            // Sedang menikmati makan di Warung Bu Sari: menghadap meja/gerobak!
            let face = angle(WARUNG_POS - session.player_pos);
            session.player_yaw = follow(session.player_yaw, face, 8.0, dt);
            player_tf.rotation = Quat::from_rotation_y(session.player_yaw);
            sensors.footwork.reset();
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
            let sprint = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let speed = if sprint { 5.65 } else { 1.62 }
                * if session.has_shoes { 1.15 } else { 1. }
                * session.vehicle_info().speed_mult;
            let intent = dir.xz().normalize_or_zero();
            let requested = sensors
                .footwork
                .advance(&mut session.player_yaw, intent, speed, dt);
            let old = session.player_pos;
            session.wrong_way = false;
            let p = contacts.walk(player_id, old, requested, &colliders.boxes);
            let moved = p - old;
            anim.stride_filtered(moved.length() / dt.max(0.0001), dt);
            player_tf.rotation = sensors
                .footwork
                .resolve(requested, moved, session.player_yaw);
            let y = if crate::local::stop(session.active_district).paved(p)
                && ground_height(p.x, p.y) < 0.025
            {
                0.027
            } else {
                step_height(player_tf.translation.y, p, dt)
            };
            player_tf.translation = Vec3::new(p.x, y, p.y);
            session.player_pos = p;
            contacts.place(player_id, Body::Person, p, 0.);
        }
    } else {
        for _ in mouse_motion.read() {}
        for _ in mouse_wheel.read() {}
        anim.set_locomotion(AnimClip::Idle);
    }

    // Deteksi interaksi terdekat (motor parkir, angkot, papan loker, kos!)
    nearby.0 = find_nearest_interact(&session, &motors_q);

    // Kamera: dolly/zoom halus ke papan loker, menu sinematik, atau close-up wajah!
    let dbg_cam = std::env::var("INFO_LOKER_DEBUG").unwrap_or_default();
    if dbg_cam == "marshal" {
        anim.set_locomotion(AnimClip::Marshal);
        anim.pace = 1.0;
        player_tf.rotation = Quat::from_rotation_y(session.player_yaw);
    } else if dbg_cam == "hero_back" {
        anim.set_locomotion(AnimClip::Walk);
        anim.pace = 1.0;
        player_tf.rotation = Quat::from_rotation_y(session.player_yaw);
    }
    if session.phase == GamePhase::Board {
        let board_normal = Vec3::new(BOARD_YAW.sin(), 0.0, BOARD_YAW.cos());
        let board_center = Vec3::new(BOARD_POS.x, SIDEWALK_Y + 1.80, BOARD_POS.y);
        let board_cam = board_center + board_normal * 4.2 + Vec3::new(0.0, 0.1, 0.0);
        cam_tf.translation = cam_tf.translation.lerp(board_cam, 1. - (-6. * dt).exp());
        cam_tf.look_at(board_center, Vec3::Y);
    } else if session.phase == GamePhase::Opening {
        let (pos, look) = opening_camera(session.opening_time);
        cam_tf.translation = pos;
        cam_tf.look_at(look, Vec3::Y);
    } else if session.phase == GamePhase::Menu {
        // Bingkai sisi kanan & tengah terbuka agar panel kiri menu tidak menutupi Warung & Papan Loker!
        let sway = (time.elapsed_secs() * 0.14).sin() * 0.7;
        cam_tf.translation = Vec3::new(-21.2 + sway, 2.75, -1.2);
        cam_tf.look_at(Vec3::new(-12.6, 1.95, -9.8), Vec3::Y);
    } else if dbg_cam.starts_with("bonus_") {
        let place = crate::local::stop(session.active_district);
        let p = place.center;
        cam_tf.translation = if place.front < 0. {
            Vec3::new(p.x + 3.4, 2.05, p.y - 6.30)
        } else {
            Vec3::new(p.x - 3.65, 2.37, p.y + place.front * 8.)
        };
        cam_tf.look_at(Vec3::new(p.x, 1.69, p.y + place.front), Vec3::Y);
    } else if dbg_cam.starts_with("langit") {
        cam_tf.translation = Vec3::new(-4.0, 1.75, -1.5);
        cam_tf.look_at(Vec3::new(24., 9.8, 4.), Vec3::Y);
    } else if dbg_cam == "simpang" {
        cam_tf.translation = Vec3::new(-15.8, 3.8, 4.8);
        cam_tf.look_at(Vec3::new(1.5, 2.9, -1.2), Vec3::Y);
    } else if dbg_cam == "angkot_board" {
        // Sudut 3/4 samping-depan di Halte SPBU & Masjid Agung:
        // memperlihatkan shelter Dishub, 2 penumpang duduk di kaca kabin, 1 turun bilang "Makasih", 1 naik!
        cam_tf.translation = Vec3::new(75.0, 2.48, -9.15);
        cam_tf.look_at(Vec3::new(82.4, 1.42, -4.75), Vec3::Y);
    } else if dbg_cam == "city_landmarks" {
        // Panorama Koridor Timur Kota Gemah Ripah: SPBU 34.101, Masjid Agung kubah hijau-emas + menara, SMK 1 & CBD Timur Laut!
        cam_tf.translation = Vec3::new(43.5, 5.2, 6.8);
        cam_tf.look_at(Vec3::new(76.5, 4.8, -11.5), Vec3::Y);
    } else if dbg_cam == "city_gateway" {
        // Sudut langsung ke Gerbang Selamat Datang Kota Gemah Ripah (+126,5 m) — nol barrier oranye & nol bukit polos!
        cam_tf.translation = Vec3::new(100.5, 3.2, -5.8);
        cam_tf.look_at(Vec3::new(126.5, 3.8, 0.0), Vec3::Y);
    } else if dbg_cam == "marshal" {
        // Sudut 3/4 depan di parkiran KOPDUS: memperlihatkan peluit di mulut (tangan kiri) + aba-aba tangan kanan & mobil!
        cam_tf.translation = Vec3::new(25.35, 1.62, 8.75);
        cam_tf.look_at(Vec3::new(24.15, 1.32, 10.75), Vec3::Y);
    } else if dbg_cam == "hero_back" {
        // Sudut belakang-serong memverifikasi punggung kaus putih mulus & langkah jalan ramping natural!
        cam_tf.translation = Vec3::new(-16.85, 1.48, -5.85);
        cam_tf.look_at(Vec3::new(-14.65, 1.10, -6.30), Vec3::Y);
    } else if dbg_cam == "bakso" {
        // Sudut langsung ke Gerobak Bakso SW (verifikasi bapak_peci berdiri normal, bukan jalan di tempat!)
        cam_tf.translation = Vec3::new(-18.2, 1.85, 5.2);
        cam_tf.look_at(Vec3::new(-20.9, 1.15, 8.85), Vec3::Y);
    } else if dbg_cam == "flyover" {
        // Sudut identik dengan screenshot user di kolong Jalan Layang Kemakmuran (NS road z=34..56):
        // membuktikan aspal & trotoar NS bersih total, pilar di luar trotoar (±9,8 m & ±28 m), nol tembus rumah!
        cam_tf.translation = Vec3::new(-5.8, 2.35, 32.5);
        cam_tf.look_at(Vec3::new(4.5, 4.2, 46.5), Vec3::Y);
    } else if dbg_cam == "polisi" {
        cam_tf.translation = Vec3::new(-13.8, 2.45, -1.8);
        cam_tf.look_at(Vec3::new(-14.5, 1.25, 4.0), Vec3::Y);
    } else if dbg_cam == "malam_kopdus" {
        cam_tf.translation = Vec3::new(22.0, 5.6, -1.0);
        cam_tf.look_at(Vec3::new(22.0, 1.9, 18.0), Vec3::Y);
    } else if dbg_cam == "malam_warung" {
        cam_tf.translation = Vec3::new(-17.8, 2.55, -2.2);
        cam_tf.look_at(Vec3::new(-11.8, 1.85, -9.8), Vec3::Y);
    } else if dbg_cam == "bump" {
        cam_tf.translation = Vec3::new(-17.8, 2.35, -3.2);
        cam_tf.look_at(Vec3::new(-28.0, 1.05, 0.8), Vec3::Y);
    } else if dbg_cam == "faces" {
        cam_tf.translation = Vec3::new(-12.8, 1.72, -5.8);
        cam_tf.look_at(Vec3::new(-14.6, 1.44, -8.8), Vec3::Y);
    } else if dbg_cam == "hero_ibot" {
        let head = player_tf.translation + Vec3::new(0.0, 1.66, 0.0);
        let fwd = player_tf.rotation * Vec3::NEG_Z;
        cam_tf.translation = head + fwd * 0.92 + Vec3::new(0.0, 0.05, 0.0);
        cam_tf.look_at(head, Vec3::Y);
    } else if dbg_cam == "hero_ibot_3q" {
        let head = player_tf.translation + Vec3::new(0.0, 1.65, 0.0);
        let fwd = player_tf.rotation * Vec3::NEG_Z;
        let right = player_tf.rotation * Vec3::X;
        cam_tf.translation = head + fwd * 0.88 + right * 0.46 + Vec3::new(0.0, 0.06, 0.0);
        cam_tf.look_at(head, Vec3::Y);
    } else if dbg_cam == "pelanggan" {
        cam_tf.translation = Vec3::new(20.25, 2.45, 10.5);
        cam_tf.look_at(Vec3::new(23.5, 1.18, 14.8), Vec3::Y);
    } else if dbg_cam == "car_seated" {
        // Front-right 3/4 view looking straight through tinted glass at the RHD driver & interior!
        cam_tf.translation = Vec3::new(23.1, 1.66, 13.95);
        cam_tf.look_at(Vec3::new(25.55, 1.12, 11.55), Vec3::Y);
    } else if dbg_cam == "bike_rider" {
        // Side-front close-up verifying rider boots on footrests & hands on grips!
        cam_tf.translation = Vec3::new(10.5, 1.16, 12.65);
        cam_tf.look_at(Vec3::new(13.0, 0.84, 11.45), Vec3::Y);
    } else if dbg_cam == "angkot_driver" {
        cam_tf.translation = Vec3::new(20.1, 1.98, -0.85);
        cam_tf.look_at(Vec3::new(16.85, 1.38, -3.22), Vec3::Y);
    } else if dbg_cam == "amb_driver" {
        cam_tf.translation = Vec3::new(3.85, 2.02, -0.15);
        cam_tf.look_at(Vec3::new(7.15, 1.38, 2.25), Vec3::Y);
    } else if dbg_cam == "pintu" {
        cam_tf.translation = Vec3::new(23.7, 2.7, 19.75);
        cam_tf.look_at(Vec3::new(21.9, 1.53, 27.3), Vec3::Y);
    } else if dbg_cam == "kedatangan" {
        cam_tf.translation = Vec3::new(30.5, 6.4, 15.0);
        cam_tf.look_at(Vec3::new(20.5, 1.0, 5.5), Vec3::Y);
    } else if dbg_cam == "parkir_malam" {
        cam_tf.translation = Vec3::new(31.5, 4.1, 21.0);
        cam_tf.look_at(Vec3::new(23., 1.05, 11.8), Vec3::Y);
    } else if dbg_cam == "amb_pickup" {
        cam_tf.translation = Vec3::new(-20.5, 4.2, 1.5);
        cam_tf.look_at(Vec3::new(-28.5, 1.1, 4.2), Vec3::Y);
    } else if dbg_cam == "amb_dropoff" {
        cam_tf.translation = Vec3::new(31.0, 4.2, -0.5);
        cam_tf.look_at(Vec3::new(38.0, 1.6, -7.2), Vec3::Y);
    } else if dbg_cam == "dusk_street" {
        cam_tf.translation = Vec3::new(-16.0, 2.9, 1.8);
        cam_tf.look_at(Vec3::new(34.0, 5.2, 0.2), Vec3::Y);
    } else if dbg_cam == "dusk_parkir" {
        cam_tf.translation = Vec3::new(21.5, 5.4, -1.6);
        cam_tf.look_at(Vec3::new(22.0, 2.4, 21.0), Vec3::Y);
    } else if dbg_cam == "parkir" || dbg_cam == "parkir_angry" {
        cam_tf.translation = Vec3::new(21.5, 5.8, -0.8);
        cam_tf.look_at(Vec3::new(21.5, 1.8, 17.2), Vec3::Y);
    } else {
        let mut focus_pos = if session.driving_ambulans {
            amb_tf.translation + Vec3::new(0.0, 1.9, 0.0)
        } else if session.driving_angkot {
            angkot_tf.translation + Vec3::new(0.0, 1.8, 0.0)
        } else {
            player_tf.translation + Vec3::new(0.0, 1.29 * player_tf.scale.y, 0.0)
        };
        let dist = if session.driving_angkot || session.driving_ambulans {
            cam.distance.max(9.2)
        } else {
            cam.distance
        };
        cam.zoom = if cam.zoom <= 0. {
            dist
        } else {
            cam.zoom + (dist - cam.zoom) * (1. - (-12. * dt).exp())
        };
        let dist = cam.zoom;
        let offset = Vec3::new(
            cam.yaw.sin() * cam.pitch.cos() * dist,
            cam.pitch.sin() * dist + 0.45,
            cam.yaw.cos() * cam.pitch.cos() * dist,
        );
        let prev_xz = cam.focus_xz.unwrap_or(focus_pos.xz());
        let smooth_xz = if prev_xz.distance_squared(focus_pos.xz()) > 16.0 {
            focus_pos.xz()
        } else {
            prev_xz.lerp(focus_pos.xz(), 1. - (-34. * dt).exp())
        };
        focus_pos.x = smooth_xz.x;
        focus_pos.z = smooth_xz.y;
        cam.focus_xz = Some(smooth_xz);
        let previous = cam.focus_y.unwrap_or(focus_pos.y);
        focus_pos.y = previous + (focus_pos.y - previous) * (1. - (-14. * dt).exp());
        cam.focus_y = Some(focus_pos.y);
        // Test the actual, damped camera path. An unsmoothed ray misses corners.
        let limit = crate::motion::camera_limit(focus_pos, offset, CAM_RADIUS, &colliders.boxes);
        let requested = limit * offset.length();
        if cam.arm <= 0. || requested < cam.arm {
            cam.arm = requested;
        } else {
            cam.arm += (requested - cam.arm) * (1. - (-6. * dt).exp());
        }
        let target_cam = focus_pos + offset.normalize_or_zero() * cam.arm;
        cam_tf.translation = Vec3::new(target_cam.x, target_cam.y.max(0.75), target_cam.z);
        // Keep the camera above the paving without losing upward pitch.
        let rise = (cam_tf.translation.y - target_cam.y).max(0.);
        cam_tf.look_at(focus_pos + Vec3::Y * rise, Vec3::Y);
    }
}

fn find_nearest_interact(
    session: &GameSession,
    motors: &Query<(Entity, &Transform, &ParkableMotor), MotorReadFilter>,
) -> Option<(Interact, String, Option<Entity>)> {
    if session.driving_angkot || session.driving_ambulans {
        return None;
    }
    if session.near_extra() {
        let task = crate::local::stop(session.active_district).task;
        return Some((Interact::LocalTask, format!("{task} · +Rp12.000"), None));
    }
    let p = session.player_pos;
    let mut best: Option<(Interact, String, Option<Entity>, f32)> = None;
    let working = session.is_parking_job();
    // Pilih kendaraan menunggu terdekat (baik masuk maupun keluar!) agar pemain bebas melayani terus.
    if working
        && let Some((id, _, m)) = motors
            .iter()
            .filter(|(_, tf, m)| {
                matches!(m.state, ParkState::WaitingToPark | ParkState::WaitingToExit)
                    && tf.translation.xz().distance(p) <= 5.
            })
            .min_by(|(_, a, ma), (_, b, mb)| {
                let da = a.translation.xz().distance_squared(p);
                let db = b.translation.xz().distance_squared(p);
                // Prioritaskan kendaraan keluar yang sudah hampir habis kesabaran, selain itu yang terdekat.
                let ua = if ma.state == ParkState::WaitingToExit && ma.countdown < 15.0 {
                    da * 0.25
                } else {
                    da
                };
                let ub = if mb.state == ParkState::WaitingToExit && mb.countdown < 15.0 {
                    db * 0.25
                } else {
                    db
                };
                ua.total_cmp(&ub)
            })
    {
        let kind = if m.is_car { "mobil" } else { "motor" };
        if m.state == ParkState::WaitingToPark {
            return Some((
                Interact::ParkVehicle,
                format!("Pandu {kind} masuk ({})", m.scenario.entry_tag()),
                Some(id),
            ));
        }
        let lbl = if m.skipped_attendant {
            format!("{kind} langsung pergi (tadi dicuekin!)")
        } else if m.prepaid {
            format!("Bantu {kind} keluar (sudah bayar depan)")
        } else {
            format!("Bantu {kind} keluar (bayar tunai!)")
        };
        return Some((Interact::HelpExitVehicle, lbl, Some(id)));
    }
    let mut consider =
        |kind: Interact, label: String, ent: Option<Entity>, pos: Vec2, radius: f32| {
            let d = pos.distance(p);
            if d <= radius && best.as_ref().is_none_or(|(_, _, _, bd)| d < *bd) {
                best = Some((kind, label, ent, d));
            }
        };

    for (ent, tf, m) in motors {
        if !session.is_parking_job() {
            break;
        }
        let v_name = if m.is_car { "Mobil" } else { "Motor" };
        match m.state {
            ParkState::WaitingToPark => {
                consider(
                    Interact::ParkVehicle,
                    format!(
                        "Parkir {v_name} (+Rp {})",
                        crate::state::fmt_rp(
                            session.parking_pay_vehicle(Interact::ParkVehicle, m.is_car)
                        )
                    ),
                    Some(ent),
                    tf.translation.xz(),
                    5.0,
                );
            }
            ParkState::WaitingToExit => {
                let lbl = if m.skipped_attendant {
                    format!("{v_name} langsung pergi (tadi dicuekin!)")
                } else {
                    format!(
                        "Bantu Keluar {v_name} (+Rp {})",
                        crate::state::fmt_rp(
                            session.parking_pay_vehicle(Interact::HelpExitVehicle, m.is_car)
                        )
                    )
                };
                consider(
                    Interact::HelpExitVehicle,
                    lbl,
                    Some(ent),
                    tf.translation.xz(),
                    5.0,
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
        if (6.0..18.0).contains(&session.clock_h.rem_euclid(24.0)) {
            "Kos Putra (Istirahat Siang +2,5j)".into()
        } else {
            "Kos Putra (Tidur Malam)".into()
        },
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
    if session.is_angkot_job() {
        consider(
            Interact::RefuelStation,
            "Isi BBM Pangkalan (Rp 15rb)".into(),
            None,
            crate::district::REFUEL_POS,
            3.6,
        );
        consider(
            Interact::RefuelStation,
            "Isi BBM SPBU Gemah 34.101 (Rp 15rb)".into(),
            None,
            SPBU_POS + Vec2::new(0.0, 5.4),
            5.4,
        );
    }
    if session.run.job_id == "supir_ambulans" {
        consider(
            Interact::KlinikCheckIn,
            "Info Shift Ambulans".into(),
            None,
            KLINIK_POS + Vec2::new(0.0, 5.2),
            3.5,
        );
    }
    if session.is_mining_job() {
        consider(
            Interact::TambangShift,
            "Inspeksi Kantor Tambang".into(),
            None,
            TAMBANG_POS + Vec2::new(0.0, -5.2),
            4.2,
        );
    }
    if session.can_enter_ambulance() {
        consider(
            Interact::EnterAmbulans,
            "Naik Ambulans [F]".into(),
            None,
            session.amb_pos,
            4.8,
        );
    }
    if session.can_enter_angkot() {
        consider(
            Interact::EnterAngkot,
            "Naik Angkot Biru [F]".into(),
            None,
            session.angkot_pos,
            4.8,
        );
    }
    best.map(|(k, l, e, _)| (k, l, e))
}

/// Patroli Polantas otonom: strobo biru/merah berkedip, tilang pemain, dan sesekali
/// mengejar & menilang kendaraan NPC yang menerobos lampu merah Simpang!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_police_patrol(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    signal: Res<TrafficSignal>,
    mut incident: ResMut<PoliceIncident>,
    mut spatial_sfx: ResMut<crate::sfx::SpatialSfxQueue>,
    mut strobes: Query<(&mut PointLight, &PoliceStrobe)>,
    mut police_car_q: Query<
        &mut Transform,
        (
            With<PoliceCar>,
            Without<PoliceOfficer>,
            Without<AmbientTraffic>,
        ),
    >,
    mut officer_q: Query<
        (&mut Transform, &mut CharAnimState, &mut Visibility),
        (
            With<PoliceOfficer>,
            Without<PoliceCar>,
            Without<AmbientTraffic>,
        ),
    >,
    mut traffic_q: Query<
        (
            Entity,
            &mut Transform,
            &mut AmbientTraffic,
            Option<&DistrictHidden>,
            Option<&NorthSouthTraffic>,
        ),
        (Without<PoliceCar>, Without<PoliceOfficer>),
    >,
) {
    let dt = time.delta_secs().min(0.08);
    let t = time.elapsed_secs();
    let strobe_active = incident.phase != PolicePhase::Standby;
    let flash = (t * 10.5).sin() > 0.0;
    for (mut pl, st) in &mut strobes {
        pl.intensity = if strobe_active && (flash == st.is_red) {
            280_000.0
        } else {
            0.0
        };
    }

    if !matches!(session.phase, GamePhase::Playing) {
        return;
    }

    let Ok(mut car_tf) = police_car_q.single_mut() else {
        return;
    };
    let Ok((mut off_tf, mut off_anim, mut off_vis)) = officer_q.single_mut() else {
        return;
    };

    let move_car = |tf: &mut Transform, target: Vec2, target_yaw: f32, spd: f32| -> bool {
        let cur = tf.translation.xz();
        let delta = target - cur;
        let dist = delta.length();
        if dist < 0.35 {
            *tf = Body::Van.pose(target, target_yaw);
            return true;
        }
        let step = (spd * dt).min(dist);
        let next = cur + delta / dist * step;
        let move_yaw = angle(delta);
        let cur_yaw = tf.rotation.to_euler(EulerRot::YXZ).0;
        let yaw = follow(cur_yaw, move_yaw, 5.5, dt);
        *tf = Body::Van.pose(next, yaw);
        false
    };

    match incident.phase {
        PolicePhase::Standby => {
            *off_vis = Visibility::Visible;
            off_anim.set_locomotion(AnimClip::Idle);
            // Petugas Polantas berdiri memantau lalu lintas Simpang
            let cur_off = off_tf.translation.xz();
            if cur_off.distance(POLICE_OFFICER_POST) > 0.25 {
                let dir = (POLICE_OFFICER_POST - cur_off).normalize_or_zero();
                let next = cur_off + dir * (1.45 * dt).min(cur_off.distance(POLICE_OFFICER_POST));
                off_tf.translation = Vec3::new(next.x, ground_height(next.x, next.y), next.y);
                off_tf.rotation = Quat::from_rotation_y(angle(dir));
                off_anim.stride_filtered(1.45, dt);
            } else {
                off_tf.rotation = off_tf
                    .rotation
                    .slerp(Quat::from_rotation_y(-0.35 + (t * 0.45).sin() * 0.25), 1.0 - (-2.5 * dt).exp());
            }
            incident.cooldown = (incident.cooldown - dt).max(0.0);
            // Sesekali (setiap ~80-130 detik), satu mobil EW menerobos lampu merah & dikejar Polantas!
            if incident.cooldown <= 0.0 && signal.ew_aspect() == SignalAspect::Red {
                let mut chosen: Option<(Entity, f32, Vec2)> = None;
                for (ent, tf, mut tr, hidden, is_ns) in &mut traffic_q {
                    if is_ns.is_some()
                        || hidden.is_some_and(|h| h.0)
                        || tr.is_minibus
                        || tr.red_runner
                        || tr.pulled_over
                    {
                        continue;
                    }
                    let dir = tr.speed.signum();
                    let stop_x = -dir * 9.8;
                    let dist = (stop_x - tf.translation.x) * dir;
                    if (0.5..=14.0).contains(&dist) {
                        tr.red_runner = true;
                        chosen = Some((ent, dir, tf.translation.xz()));
                        break;
                    }
                }
                if let Some((off_ent, dir, pos)) = chosen {
                    incident.trigger_npc_chase(off_ent, dir);
                    let d = session.player_pos.distance(pos);
                    let g = crate::sfx::spatial_gain(d, 8.0, 55.0);
                    if g > 0.03 {
                        spatial_sfx.0.push(crate::sfx::SpatialSfx {
                            kind: SfxKind::Horn,
                            gain: g * 0.9,
                        });
                        spatial_sfx.0.push(crate::sfx::SpatialSfx {
                            kind: SfxKind::Siren,
                            gain: g * 0.75,
                        });
                    }
                }
            }
        }
        PolicePhase::PlayerFine => {
            *off_vis = Visibility::Visible;
            off_anim.set_locomotion(AnimClip::Wave);
            incident.timer -= dt;
            if incident.timer <= 0.0 {
                incident.phase = PolicePhase::Standby;
            }
        }
        PolicePhase::Intercepting => {
            // Petugas masuk mobil patroli & langsung mengejar pelanggar ke bahu jalan!
            *off_vis = Visibility::Hidden;
            let Some(off_ent) = incident.offender else {
                incident.phase = PolicePhase::Returning;
                return;
            };
            let Ok((_, mut off_car_tf, mut tr, _, _)) = traffic_q.get_mut(off_ent) else {
                incident.phase = PolicePhase::Returning;
                return;
            };
            let dir = incident.offender_dir;
            let pull_p = incident.pull_pos;
            // Gerakkan mobil pelanggar melewati simpang lalu menepi ke bahu jalan
            let cur_off = off_car_tf.translation.xz();
            let to_pull = pull_p - cur_off;
            let d_off = to_pull.length();
            if d_off > 0.45 {
                let spd = if cur_off.x * dir < 4.0 { 8.4 } else { 5.8 };
                let step = (spd * dt).min(d_off);
                let next = cur_off + to_pull / d_off * step;
                *off_car_tf = Body::Van.pose(next, angle(to_pull));
                tr.velocity = spd * dir;
            } else {
                *off_car_tf = Body::Van.pose(pull_p, incident.pull_yaw);
                tr.velocity = 0.0;
                tr.pulled_over = true;
            }
            // Mobil patroli melaju HANYA lewat lajur aspal (keluar ke jalan NS lalu belok ke lajur EW — tidak memotong trotoar/pohon!)
            let behind_target = Vec2::new(pull_p.x - dir * 5.6, pull_p.y);
            let chase_route = [
                Vec2::new(-2.35, POLICE_POST.y),
                Vec2::new(-2.35, pull_p.y),
                behind_target,
            ];
            let wp_i = incident.waypoint_idx.min(chase_route.len() - 1);
            let wp = chase_route[wp_i];
            let wp_yaw = if wp_i + 1 == chase_route.len() {
                incident.pull_yaw
            } else {
                angle(wp - car_tf.translation.xz())
            };
            let reached = move_car(&mut car_tf, wp, wp_yaw, 10.5);
            if reached && wp_i + 1 < chase_route.len() {
                incident.waypoint_idx = wp_i + 1;
            }
            let arrived = reached && wp_i + 1 == chase_route.len();
            if arrived && tr.pulled_over {
                incident.phase = PolicePhase::PullingOver;
                incident.timer = 0.8;
                // Munculkan petugas di samping pintu kanan mobil patroli
                let exit_p = behind_target + Vec2::new(0.0, -dir * 1.45);
                off_tf.translation = Vec3::new(exit_p.x, ground_height(exit_p.x, exit_p.y), exit_p.y);
                *off_vis = Visibility::Visible;
                if session.player_pos.distance(pull_p) < 42.0 {
                    session.toast =
                        "Polantas menghentikan pengendara yang menerobos lampu merah Simpang!".into();
                }
            }
        }
        PolicePhase::PullingOver => {
            *off_vis = Visibility::Visible;
            let dir = incident.offender_dir;
            let window_p = incident.pull_pos + Vec2::new(dir * 0.25, -dir * 1.38);
            let cur = off_tf.translation.xz();
            let delta = window_p - cur;
            let dist = delta.length();
            if dist > 0.22 {
                let step = (1.55 * dt).min(dist);
                let next = cur + delta / dist * step;
                off_tf.translation = Vec3::new(next.x, ground_height(next.x, next.y), next.y);
                off_tf.rotation = Quat::from_rotation_y(angle(delta));
                off_anim.stride_filtered(1.55, dt);
            } else {
                off_tf.rotation = Quat::from_rotation_y(angle(incident.pull_pos - cur));
                off_anim.set_locomotion(AnimClip::IdleTalk);
                incident.phase = PolicePhase::Citing;
                incident.timer = 11.0;
            }
        }
        PolicePhase::Citing => {
            *off_vis = Visibility::Visible;
            let cur = off_tf.translation.xz();
            off_tf.rotation = off_tf.rotation.slerp(
                Quat::from_rotation_y(angle(incident.pull_pos - cur)),
                1.0 - (-5.0 * dt).exp(),
            );
            off_anim.set_locomotion(if (incident.timer as i32) % 4 == 0 {
                AnimClip::Wave
            } else {
                AnimClip::IdleTalk
            });
            // Mode screenshot debug `polisi` menjaga adegan tilang tetap hidup.
            if std::env::var("INFO_LOKER_DEBUG").as_deref() != Ok("polisi") {
                incident.timer -= dt;
            }
            if incident.timer <= 0.0 {
                // Bebaskan pelanggar kembali ke arus lalu lintas normal
                if let Some(off_ent) = incident.offender
                    && let Ok((_, _, mut tr, _, _)) = traffic_q.get_mut(off_ent)
                {
                    tr.red_runner = false;
                    tr.pulled_over = false;
                    tr.velocity = tr.speed * 0.5;
                }
                incident.offender = None;
                incident.phase = PolicePhase::Returning;
                incident.waypoint_idx = 0;
                incident.timer = 0.0;
            }
        }
        PolicePhase::Returning => {
            // Petugas kembali ke mobil patroli, lalu mobil pulang ke pos Simpang melalui lajur jalan raya!
            let car_p = car_tf.translation.xz();
            let cur_off = off_tf.translation.xz();
            if *off_vis != Visibility::Hidden && cur_off.distance(car_p) > 1.75 {
                let dir = (car_p - cur_off).normalize_or_zero();
                let next = cur_off + dir * (1.65 * dt);
                off_tf.translation = Vec3::new(next.x, ground_height(next.x, next.y), next.y);
                off_tf.rotation = Quat::from_rotation_y(angle(dir));
                off_anim.stride_filtered(1.65, dt);
            } else {
                *off_vis = Visibility::Hidden;
                let ret_route = [
                    Vec2::new(2.35, incident.pull_pos.y),
                    Vec2::new(2.35, POLICE_POST.y),
                    POLICE_POST,
                ];
                let wp_i = incident.waypoint_idx.min(ret_route.len() - 1);
                let wp = ret_route[wp_i];
                let wp_yaw = if wp_i + 1 == ret_route.len() {
                    POLICE_POST_YAW
                } else {
                    angle(wp - car_tf.translation.xz())
                };
                let reached = move_car(&mut car_tf, wp, wp_yaw, 8.2);
                if reached && wp_i + 1 < ret_route.len() {
                    incident.waypoint_idx = wp_i + 1;
                } else if reached {
                    off_tf.translation = Vec3::new(
                        POLICE_OFFICER_POST.x,
                        ground_height(POLICE_OFFICER_POST.x, POLICE_OFFICER_POST.y),
                        POLICE_OFFICER_POST.y,
                    );
                    *off_vis = Visibility::Visible;
                    off_anim.set_locomotion(AnimClip::Idle);
                    incident.phase = PolicePhase::Standby;
                    incident.waypoint_idx = 0;
                    incident.cooldown = incident.next_cooldown();
                }
            }
        }
    }
}

/// Sistem gameplay nyata Tukang Parkir + lalu lintas 2 sumbu patuh APILL + polisi tidur +
/// jadwal harian warga otonom (jalan antar tempat, duduk warung bergantian, pulang malam) +
/// langkah kaki sinkron fase 5 permukaan!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_world_life(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut contacts: ResMut<Contacts>,
    colliders: Res<WorldColliders>,
    parked: Query<
        (&ParkableMotor, &Transform),
        (
            Without<AmbientTraffic>,
            Without<SidewalkNpc>,
            Without<ObjectiveBeacon>,
            Without<NpcActivity>,
        ),
    >,
    mut traffic_q: Query<
        (
            Entity,
            &mut Transform,
            &mut AmbientTraffic,
            Option<&DistrictHidden>,
            Option<&NorthSouthTraffic>,
        ),
        (Without<SidewalkNpc>, Without<NpcActivity>),
    >,
    mut npcs_q: Query<
        (
            Entity,
            &mut CharAnimState,
            &mut Transform,
            &mut SidewalkNpc,
            Option<&mut Visibility>,
            Option<&DistrictHidden>,
        ),
        (Without<AmbientTraffic>, Without<NpcActivity>),
    >,
    mut beacon_q: Query<&mut Transform, BeaconLifeFilter>,
    mut siren_q: Query<(&mut PointLight, &SirenLight)>,
    mut act_q: Query<
        (
            Entity,
            &mut CharAnimState,
            &mut Transform,
            &mut NpcActivity,
            &mut Visibility,
        ),
        (
            Without<AmbientTraffic>,
            Without<SidewalkNpc>,
            Without<ObjectiveBeacon>,
            Without<ParkableMotor>,
        ),
    >,
    mut audio: WorldLifeAudio,
) {
    let dt = time.delta_secs().min(0.08);
    let t = time.elapsed_secs();
    // Lampu sirene ambulans merah/biru berkedip!
    let flash = (t * 8.0).sin() > 0.0;
    for (mut pl, sl) in &mut siren_q {
        pl.intensity = if session.amb_siren && (flash == sl.is_red) {
            240_000.0
        } else {
            0.0
        };
    }

    if session.phase == GamePhase::Playing {
        let p = session.player_pos;
        if session.is_parking_job()
            && !session.driving_angkot
            && !session.driving_ambulans
            && p.distance(PARKING_DUTY_POS) < 13.
            && p.y >= 5.
        {
            session.parking_started = true;
        }
        session.parking_target = if session.is_parking_job() {
            parked
                .iter()
                .filter(|(m, _)| {
                    matches!(m.state, ParkState::WaitingToPark | ParkState::WaitingToExit)
                        && !m.skipped_attendant
                })
                .min_by(|(ma, _), (mb, _)| ma.countdown.total_cmp(&mb.countdown))
                .map(|(m, tf)| (tf.translation.xz(), m.is_car))
        } else {
            None
        };
    }
    if let Ok(mut btf) = beacon_q.single_mut() {
        if session.phase == GamePhase::Playing
            && !(session.extra_route && session.near_extra())
            && let Some(pos) = session.current_objective().target_pos
        {
            let by = if session.parking_target.is_some_and(|(p, _)| pos == p) {
                3.25
            } else {
                2.95
            };
            btf.translation = Vec3::new(pos.x, by + (t * 2.8).sin() * 0.22, pos.y);
            btf.rotation =
                Quat::from_rotation_x(std::f32::consts::PI) * Quat::from_rotation_y(t * 2.0);
        } else {
            btf.translation = Vec3::new(0.0, -50.0, 0.0);
        }
    }

    if !matches!(
        session.phase,
        GamePhase::Playing | GamePhase::Opening | GamePhase::Menu
    ) {
        for (_, mut anim, _, _, _, _) in &mut npcs_q {
            anim.stride(0.)
        }
        return;
    }
    let boxes = &colliders.boxes;
    let transport = session.is_angkot_job() || session.run.job_id == "supir_ambulans";
    let driver = session.player_pos;
    let turning = (session.driving_angkot || session.driving_ambulans)
        && driver.x.abs() > crate::transit::TURN_X - 12.;
    let merge = parked.iter().any(|(m, tf)| crate::parking::merging(m, tf));
    let ew_sig = audio
        .signal
        .as_deref()
        .map_or(SignalAspect::Green, TrafficSignal::ew_aspect);
    let ns_sig = audio
        .signal
        .as_deref()
        .map_or(SignalAspect::Red, TrafficSignal::ns_aspect);
    let mut nearest_car_d = 999.0_f32;
    let mut nearest_car_spd = 0.0_f32;
    let mut nearest_motor_d = 999.0_f32;
    let mut nearest_motor_spd = 0.0_f32;
    let mut nearest_crowd_d = 999.0_f32;
    let mut nearest_walker_d = 999.0_f32;
    let mut nearest_walker_pos = Vec2::ZERO;
    let pp = session.player_pos;
    // Keramaian organik di Warung Bu Sari, Kopdus, dan gerobak pasar
    for spot in [
        WARUNG_POS,
        KOPDUS_POS,
        Vec2::new(32.16, 22.05),
        Vec2::new(11.48, 21.6),
    ] {
        nearest_crowd_d = nearest_crowd_d.min(pp.distance(spot));
    }
    for (m, tf) in &parked {
        let d = pp.distance(tf.translation.xz());
        let moving = matches!(
            m.state,
            ParkState::Arriving
                | ParkState::MovingIn
                | ParkState::Leaving
                | ParkState::WaitingToExit
        );
        let spd = if moving { 4.2 } else { 0.0 };
        if m.is_car {
            if d < nearest_car_d {
                nearest_car_d = d;
                nearest_car_spd = spd;
            }
        } else if d < nearest_motor_d {
            nearest_motor_d = d;
            nearest_motor_spd = spd;
        }
    }

    for (id, mut tf, mut tr, hidden, is_ns) in &mut traffic_q {
        if hidden.is_some_and(|h| h.0) {
            continue;
        }
        // Kendaraan pelanggar yang sedang dikejar atau ditilang dikendalikan penuh oleh `update_police_patrol`!
        if tr.red_runner || tr.pulled_over {
            contacts.place(
                id,
                Body::Van,
                tf.translation.xz(),
                tf.rotation.to_euler(EulerRot::YXZ).0,
            );
            continue;
        }
        tr.horn_cd = (tr.horn_cd - dt).max(0.0);
        let ns_axis = is_ns.is_some();
        let dir_sign = tr.speed.signum();
        let yaw = if ns_axis {
            if dir_sign > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            }
        } else {
            -dir_sign * std::f32::consts::FRAC_PI_2
        };
        let axis_vec = if ns_axis {
            Vec2::new(0.0, dir_sign)
        } else {
            Vec2::new(dir_sign, 0.0)
        };
        let p = tf.translation.xz();
        let d_player = p.distance(pp);
        if d_player < nearest_car_d {
            nearest_car_d = d_player;
            nearest_car_spd = tr.velocity.abs();
        }
        let mut target = tr.speed;
        for gap in [0.28, 0.82, 1.58, 2.51, 3.65] {
            if !contacts.clear(id, Body::Van, p + axis_vec * gap, yaw, boxes) {
                target = dir_sign * (gap - 0.28) * 1.8;
                break;
            }
        }
        // Patuh lampu merah APILL dengan logika zona dilema kuning realistis (PKJI):
        // kendaraan yang sudah terlalu dekat (< 4.2m & melaju > 3.6 m/s) saat Kuning melintas mulus,
        // kendaraan lebih jauh mengerem halus tepat sebelum garis berhenti putih ±9.8 m!
        let aspect = if ns_axis { ns_sig } else { ew_sig };
        let coord = if ns_axis { p.y } else { p.x };
        if aspect != SignalAspect::Green {
            let stop_coord = -dir_sign * 9.8;
            let dist_to_stop = (stop_coord - coord) * dir_sign;
            let dilemma_clear =
                aspect == SignalAspect::Yellow && dist_to_stop < 4.2 && tr.velocity.abs() > 3.6;
            if (0.0..=18.0).contains(&dist_to_stop) && !dilemma_clear {
                let lim = ((dist_to_stop - 0.35).max(0.0) * 1.35).min(tr.speed.abs());
                target = dir_sign * target.abs().min(lim);
            }
        }
        // Perlambatan alami menjelang polisi tidur tunggal di x = SPEED_BUMP_X (-26.0)
        if !ns_axis {
            let bump_ahead = (SPEED_BUMP_X - p.x) * dir_sign;
            if (-1.4..=5.8).contains(&bump_ahead) {
                target = dir_sign * target.abs().min(3.15);
            }
        }
        // Klakson kontekstual jika PEMAIN sendiri menghalangi jalur kendaraan!
        let (ahead, same_lane) = if ns_axis {
            ((pp.y - p.y) * dir_sign, (pp.x - p.x).abs() < 2.25)
        } else {
            ((pp.x - p.x) * dir_sign, (pp.y - p.y).abs() < 2.25)
        };
        if session.phase == GamePhase::Playing
            && (0.5..=9.2).contains(&ahead)
            && same_lane
            && target.abs() < tr.speed.abs() * 0.65
            && tr.horn_cd <= 0.0
        {
            tr.horn_cd = 3.4 + ((t * 1.9 + coord).sin().abs() * 2.2);
            let gain = crate::sfx::spatial_gain(d_player, 5.0, 46.0);
            if gain > 0.02 {
                audio.spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: crate::sfx::SfxKind::Horn,
                    gain,
                });
            }
        }
        // Leave the crossover free for a van performing a U-turn.
        if !ns_axis && turning && driver.x.signum() == p.x.signum() {
            let gap = (p.x.abs() - crate::transit::TURN_X) * -dir_sign * driver.x.signum();
            if gap > 6. {
                target = dir_sign * target.abs().min(((gap - 9.) * 1.8).max(0.));
            }
        }
        let yield_lane = !ns_axis && merge && tr.speed < 0. && p.x >= crate::parking::YIELD_X;
        if yield_lane {
            target = target.max(-(p.x - crate::parking::YIELD_X) * 1.9);
        }
        tr.velocity += (target - tr.velocity).clamp(-7.5 * dt, 7.5 * dt);
        let mut next_coord = coord + tr.velocity * dt;
        if yield_lane {
            next_coord = next_coord.max(crate::parking::YIELD_X);
        }
        if next_coord > tr.max_x {
            next_coord = tr.min_x
        } else if next_coord < tr.min_x {
            next_coord = tr.max_x
        }
        let next = if ns_axis {
            Vec2::new(tr.z_lane, next_coord)
        } else {
            let z = if transport {
                -dir_sign * 1.30
            } else {
                tr.z_lane
            };
            Vec2::new(next_coord, z)
        };
        if contacts.clear(id, Body::Van, next, yaw, boxes) {
            *tf = Body::Van.pose(next, yaw);
            contacts.place(id, Body::Van, next, yaw);
        } else {
            tr.velocity = 0.;
        }
    }
    let rain = matches!(
        session.weather,
        crate::state::Weather::Rain | crate::state::Weather::Storm
    );
    let wet_ground = rain || session.active_district.profile().road_wetness > 0.6;
    // Cocokkan percakapan HANYA antar dua warga berdiri yang berdekatan (0.85..2.05 m),
    // tidak pernah ke warga duduk, tidak pernah ke punggung pemain, dan tidak pernah bicara sendiri!
    let standing_peers: Vec<(Entity, Vec2)> = act_q
        .iter()
        .filter(|(_, _, _, a, v)| !a.seated && !a.indoors && **v != Visibility::Hidden)
        .map(|(e, _, tf, _, _)| (e, tf.translation.xz()))
        .chain(
            npcs_q
                .iter()
                .filter(|(_, _, _, n, v, h)| {
                    h.is_none_or(|x| !x.0)
                        && v.as_deref().is_none_or(|vis| *vis != Visibility::Hidden)
                        && n.pause > 0.4
                })
                .map(|(e, _, tf, _, _, _)| (e, tf.translation.xz())),
        )
        .collect();
    let listener = |self_id: Entity, p: Vec2| {
        standing_peers
            .iter()
            .filter(|&&(eid, q)| {
                if eid == self_id {
                    return false;
                }
                let d2 = p.distance_squared(q);
                (0.72..=2.70).contains(&d2) && (q.y - p.y).abs() < 1.5
            })
            .map(|&(_, q)| q)
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
    };
    let late_night_sidewalk = is_citizen_night(session.clock_h, false);
    for (idx_sw, (id, mut anim, mut tf, mut n, mut vis, hidden)) in npcs_q.iter_mut().enumerate() {
        if hidden.is_some_and(|h| h.0) {
            anim.stride(0.);
            continue;
        }
        // Saat malam (>20:30), sebagian besar pejalan kaki trotoar sudah pulang (sisakan ~30% pejalan malam).
        if late_night_sidewalk && idx_sw % 3 != 0 {
            if let Some(v) = vis.as_deref_mut()
                && *v != Visibility::Hidden
            {
                *v = Visibility::Hidden;
                contacts.remove(id);
            }
            anim.stride(0.);
            continue;
        } else if let Some(v) = vis.as_deref_mut()
            && *v == Visibility::Hidden
        {
            *v = Visibility::Visible;
        }
        let p = tf.translation.xz();
        if p.x > n.max_x {
            n.dir = -1.
        } else if p.x < n.min_x {
            n.dir = 1.
        }
        // Tunggu tertib di tepi zebra cross jalan NS saat lampu penyeberang belum Hijau!
        let ped_ns_go = audio
            .signal
            .as_deref()
            .is_none_or(|s| s.ped_green(true));
        let ped_ew_go = audio
            .signal
            .as_deref()
            .is_some_and(|s| s.ped_green(false));
        let waiting_for_ns = !ped_ns_go
            && ((n.dir > 0.0 && (-7.6..=-5.3).contains(&p.x))
                || (n.dir < 0.0 && (5.3..=7.6).contains(&p.x)));
        // Look into shops occasionally, never pause on the zebra crossing
        // or in the apron shared with reversing vehicles. Menyeberang HANYA di zebra cross resmi x = ±6.43 saat lampu penyeberang EW Hijau!
        n.stroll_timer -= dt;
        if n.stroll_timer <= 0. && p.x.abs() > 11. && !(p.y > 0. && (8.0..36.0).contains(&p.x)) {
            let dir = n.dir;
            let (next, pause) = n.routine.choose(p, dir, listener(id, p), rain);
            n.pause = pause;
            n.stroll_timer = next + pause;
        } else if ped_ew_go
            && (5.8..=7.1).contains(&p.x.abs())
            && n.stroll_timer < 2.5
            && (t * 0.73 + p.y).sin() > 0.88
        {
            n.z_walk = -n.z_walk;
            n.stroll_timer = 10.0;
        }
        n.pause = (n.pause - dt).max(0.);
        let pace = n.speed * n.routine.pace;
        let step = pace * dt;
        let lane = n.z_walk.signum() * 6.55 - n.dir * 0.49 + n.routine.offset;
        let goal = Vec2::new(p.x + n.dir * 3.7, lane);
        let heading = if n.pause > 0. || waiting_for_ns {
            Vec2::ZERO
        } else {
            n.detour.heading(id, p, goal, dt, true, &contacts, boxes)
        };
        // Anticipate a narrow opening. Slow down through a turn instead of
        // sliding full speed into an obstacle and changing heading abruptly.
        let alignment = heading.dot(n.velocity.normalize_or_zero()).clamp(0., 1.);
        let clearance = contacts.walking_room(id, p, heading, boxes);
        let speed = pace * (0.62 + 0.38 * alignment) * clearance;
        let response = if speed < n.velocity.length() { 9. } else { 5.8 };
        n.velocity = n
            .velocity
            .lerp(heading * speed, 1. - (-response * dt).exp());
        let q = contacts.walk(id, p, n.velocity * dt, boxes);
        let dist = q.distance(p);
        if waiting_for_ns {
            let look = Vec2::new(n.dir * 3.0, 0.0);
            tf.rotation = tf
                .rotation
                .slerp(Quat::from_rotation_y(angle(look)), 1. - (-4.2 * dt).exp());
            n.blocked_time = 0.;
        } else if n.pause > 0. {
            let look = n.routine.look - p;
            tf.rotation = tf
                .rotation
                .slerp(Quat::from_rotation_y(angle(look)), 1. - (-3.6 * dt).exp());
            n.blocked_time = 0.;
        } else {
            // Sideways shuffling at a bottleneck is not forward progress. Let
            // the two directions yield at different times to break a deadlock.
            let progress = (q.x - p.x) * n.dir;
            n.blocked_time =
                (n.blocked_time + if progress < step * 0.18 { dt } else { -dt * 2. }).max(0.);
            if n.blocked_time > if n.dir > 0. { 1.65 } else { 2.25 } {
                n.dir = -n.dir;
                n.detour = default();
                n.blocked_time = 0.;
                n.stroll_timer = n.stroll_timer.max(3.);
            }
            if dist > step * 0.12 {
                // Turn towards the smoothed stride, not every tiny contact correction.
                let look = (q - p) * 0.45 + n.velocity * dt * 0.55;
                tf.rotation = tf
                    .rotation
                    .slerp(Quat::from_rotation_y(angle(look)), 1. - (-7.5 * dt).exp());
            }
        }
        if dist / dt.max(0.0001) > 0.45 {
            let dw = pp.distance(q);
            if dw < nearest_walker_d {
                nearest_walker_d = dw;
                nearest_walker_pos = q;
            }
        }
        let moved_spd = dist / dt.max(0.0001);
        if waiting_for_ns && moved_spd < 0.14 {
            anim.set_locomotion(AnimClip::Idle);
            anim.pace = 0.95;
        } else if n.pause > 0. && moved_spd < 0.14 {
            let gesture = if n.routine.gesture == AnimClip::IdleTalk && listener(id, p).is_none() {
                AnimClip::Idle
            } else {
                n.routine.gesture
            };
            anim.set_locomotion(gesture);
            anim.pace = n.routine.pace;
        } else if moved_spd < 0.12 {
            anim.stride_filtered(0.0, dt);
        } else {
            anim.stride_filtered(moved_spd, dt);
        }
        let y = step_height(tf.translation.y, q, dt);
        tf.translation = Vec3::new(q.x, y, q.y);
        contacts.place(id, Body::Person, q, 0.);
    }

    // Jadwal harian otonom warga & pedagang:
    // - Siang: warga berjalan antar warung/kopdus/gerobak/kos, duduk makan bergantian di Warung Bu Sari,
    //   pedagang beraktivitas natural di sekitar gerobak (bergeser, melirik pembeli).
    // - Malam (>20:30 warga, >22:30 pedagang): warga berjalan pulang ke pintu kos/ruko & masuk ke dalam!
    let mut occupied_seats = [false; 2];
    for (_, _, _, a, v) in &act_q {
        if let Some(s) = a.seat_slot
            && s < 2
            && !a.indoors
            && *v != Visibility::Hidden
        {
            occupied_seats[s] = true;
        }
    }
    let clock_h = session.clock_h;
    for (id, mut anim, mut tf, mut act, mut vis) in &mut act_q {
        if act.stay_at_faces {
            anim.set_locomotion(AnimClip::Idle);
            continue;
        }
        let night_now = is_citizen_night(clock_h, act.is_vendor) && !act.night_owl;
        let p = tf.translation.xz();
        let d = pp.distance(p);
        act.timer -= dt;
        act.talk_cd = (act.talk_cd - dt).max(0.0);

        // Transisi pulang malam / keluar pagi
        if night_now {
            if act.indoors {
                *vis = Visibility::Hidden;
                contacts.remove(id);
                anim.stride(0.);
                continue;
            }
            if act.is_vendor {
                // Pedagang tutup gerobak larut malam (>22:30)
                act.indoors = true;
                act.state = CitizenState::Indoors;
                *vis = Visibility::Hidden;
                contacts.remove(id);
                anim.stride(0.);
                continue;
            }
            if act.seated {
                // Berdiri dari kursi warung lalu berjalan pulang!
                if let Some(s) = act.seat_slot.take()
                    && s < 2
                {
                    occupied_seats[s] = false;
                }
                act.seated = false;
            }
            act.state = CitizenState::Walking;
            act.goal = act.home_pos;
        } else if act.indoors {
            // Pagi tiba: keluar dari rumah/kos/gerobak & mulai rutinitas!
            act.indoors = false;
            act.state = CitizenState::Browsing;
            act.timer = 1.5 + act.rng.f32() * 4.0;
            tf.translation = Vec3::new(
                act.home_pos.x,
                ground_height(act.home_pos.x, act.home_pos.y),
                act.home_pos.y,
            );
            *vis = Visibility::Visible;
        }

        if act.is_vendor {
            // Pedagang gerobak berdiri tenang di sisi layanan gerobak (bebas collider, tidak pernah jalan di tempat!)
            // Menoleh natural ke pembeli/pejalan yang mendekat & hanya menyapa (IdleTalk) bila ada pembeli nyata!
            let anchor = act.home_pos;
            if p.distance(anchor) > 0.08 {
                tf.translation = Vec3::new(anchor.x, ground_height(anchor.x, anchor.y), anchor.y);
            }
            contacts.place(id, Body::Person, anchor, 0.);
            let near_buyer = listener(id, anchor).or_else(|| (d < 2.9).then_some(pp));
            let want_yaw = if let Some(b) = near_buyer {
                angle(b - anchor)
            } else {
                act.base_yaw + (t * 0.32 + act.seed).sin() * 0.22
            };
            tf.rotation = tf
                .rotation
                .slerp(Quat::from_rotation_y(want_yaw), 1.0 - (-3.2 * dt).exp());
            if near_buyer.is_some() && act.timer < 2.2 {
                anim.set_locomotion(AnimClip::IdleTalk);
            } else {
                anim.set_locomotion(AnimClip::Idle);
            }
            anim.pace = 0.92;
            if act.timer <= 0.0 {
                act.timer = 4.5 + act.rng.f32() * 5.5;
            }
            continue;
        }

        match act.state {
            CitizenState::Sitting => {
                let sway = (t * 0.55 + act.seed).sin() * 0.12;
                let want_yaw = act.base_yaw + sway;
                tf.rotation = tf
                    .rotation
                    .slerp(Quat::from_rotation_y(want_yaw), 1.0 - (-2.5 * dt).exp());
                anim.set_locomotion(AnimClip::Sit);
                if act.timer <= 0.0 {
                    // Selesai makan di warung -> berdiri & lanjut keliling kota!
                    if let Some(s) = act.seat_slot.take()
                        && s < 2
                    {
                        occupied_seats[s] = false;
                    }
                    act.seated = false;
                    let wp_idx = (act.rng.next_u64() as usize) % CITIZEN_WAYPOINTS.len();
                    let (wp, wyaw) = CITIZEN_WAYPOINTS[wp_idx];
                    act.goal = wp;
                    act.base_yaw = wyaw;
                    act.state = CitizenState::Walking;
                    act.timer = 18.0;
                }
            }
            CitizenState::Walking => {
                let dist_goal = p.distance(act.goal);
                if dist_goal < 0.75 || act.timer < -22.0 {
                    act.velocity = Vec2::ZERO;
                    if night_now {
                        act.indoors = true;
                        act.state = CitizenState::Indoors;
                        *vis = Visibility::Hidden;
                        contacts.remove(id);
                        anim.stride(0.);
                    } else if let Some(slot) = act.seat_slot
                        && slot < 2
                    {
                        let (seat_p, seat_yaw) = WARUNG_SEATS[slot];
                        tf.translation = Vec3::new(
                            seat_p.x,
                            ground_height(seat_p.x, seat_p.y),
                            seat_p.y,
                        );
                        act.base_yaw = seat_yaw;
                        act.seated = true;
                        act.state = CitizenState::Sitting;
                        act.timer = 22.0 + act.rng.f32() * 24.0;
                        anim.set_locomotion(AnimClip::Sit);
                        contacts.remove(id);
                    } else {
                        act.state = CitizenState::Browsing;
                        act.timer = 6.0 + act.rng.f32() * 11.0;
                        anim.set_locomotion(AnimClip::Idle);
                    }
                    continue;
                }
                let (step_target, wait_signal) = if let Some(sig) = audio.signal.as_deref() {
                    sidewalk_next_step(p, act.goal, sig)
                } else {
                    (act.goal, false)
                };
                if wait_signal {
                    act.velocity = Vec2::ZERO;
                    act.stuck_t = 0.0;
                    tf.rotation = tf.rotation.slerp(
                        Quat::from_rotation_y(angle(step_target - p)),
                        1.0 - (-4.0 * dt).exp(),
                    );
                    anim.set_locomotion(AnimClip::Idle);
                    contacts.place(id, Body::Person, p, 0.);
                    continue;
                }
                let heading = act.detour.heading(id, p, step_target, dt, true, &contacts, boxes);
                let target_spd = if rain { 1.62 } else { 1.32 };
                act.velocity = act
                    .velocity
                    .lerp(heading * target_spd, 1.0 - (-6.2 * dt).exp());
                let q = contacts.walk(id, p, act.velocity * dt, boxes);
                let moved = q.distance(p);
                let spd = moved / dt.max(0.0001);
                if spd < 0.14 {
                    act.stuck_t += dt;
                    anim.stride_filtered(0.0, dt);
                    if act.stuck_t > 1.8 && !night_now {
                        act.stuck_t = 0.0;
                        act.velocity = Vec2::ZERO;
                        if let Some(s) = act.seat_slot.take()
                            && s < 2
                        {
                            occupied_seats[s] = false;
                        }
                        act.state = CitizenState::Browsing;
                        act.timer = 4.0 + act.rng.f32() * 6.0;
                        anim.set_locomotion(AnimClip::Idle);
                        contacts.place(id, Body::Person, q, 0.);
                        continue;
                    }
                } else {
                    act.stuck_t = 0.0;
                    if moved > 0.002 {
                        tf.rotation = tf.rotation.slerp(
                            Quat::from_rotation_y(angle(q - p)),
                            1.0 - (-7.5 * dt).exp(),
                        );
                    }
                    anim.stride_filtered(spd, dt);
                }
                tf.translation = Vec3::new(q.x, step_height(tf.translation.y, q, dt), q.y);
                contacts.place(id, Body::Person, q, 0.);
            }
            CitizenState::Browsing => {
                if anim.one_shot_timer <= 0.0 && act.timer <= 0.0 {
                    // Pilih tujuan baru: kadang duduk makan di Warung Bu Sari jika ada kursi kosong,
                    // selain itu berjalan ke KOPDUS / Gerobak / Ruko / Papan Loker!
                    let free_seat = occupied_seats.iter().position(|&used| !used);
                    if let Some(s) = free_seat
                        && act.rng.chance(0.24)
                    {
                        occupied_seats[s] = true;
                        act.seat_slot = Some(s);
                        act.goal = WARUNG_SEATS[s].0;
                        act.base_yaw = WARUNG_SEATS[s].1;
                        act.state = CitizenState::Walking;
                        act.timer = 24.0;
                        act.focus = None;
                        continue;
                    }
                    if act.rng.chance(0.76) {
                        let wp_idx = (act.rng.next_u64() as usize) % CITIZEN_WAYPOINTS.len();
                        let (wp, wyaw) = CITIZEN_WAYPOINTS[wp_idx];
                        act.goal = wp;
                        act.base_yaw = wyaw;
                        act.state = CitizenState::Walking;
                        act.timer = 24.0;
                        act.focus = None;
                        continue;
                    }
                    let peer = listener(id, p);
                    act.focus = peer.filter(|_| act.rng.chance(0.55));
                    if act.focus.is_some() {
                        anim.set_locomotion(AnimClip::IdleTalk);
                        act.timer = 3.2 + 2.8 * act.rng.f32();
                    } else {
                        anim.set_locomotion(AnimClip::Idle);
                        act.timer = 4.0 + act.rng.f32() * 5.0;
                    }
                    anim.pace = 0.88 + 0.18 * act.rng.f32();
                }
                if anim.desired == AnimClip::IdleTalk && listener(id, p).is_none() {
                    anim.set_locomotion(AnimClip::Idle);
                    act.focus = None;
                }
                if anim.desired == AnimClip::IdleTalk {
                    nearest_crowd_d = nearest_crowd_d.min(d);
                    if session.phase == GamePhase::Playing && d < 6.5 && act.talk_cd <= 0.0 {
                        act.talk_cd = 6.5 + (act.seed.sin().abs() * 5.0);
                        audio.spatial_sfx.0.push(crate::sfx::SpatialSfx {
                            kind: if d < 3.6 {
                                crate::sfx::SfxKind::VoiceGreet
                            } else {
                                crate::sfx::SfxKind::VoiceChatter
                            },
                            gain: crate::sfx::spatial_gain(d, 2.8, 12.0) * 0.55,
                        });
                    }
                }
                let want_yaw = if let Some(q) = act.focus {
                    angle(q - p)
                } else {
                    act.base_yaw + (t * 0.36 + act.seed).sin() * 0.22
                };
                tf.rotation = tf
                    .rotation
                    .slerp(Quat::from_rotation_y(want_yaw), 1.0 - (-2.8 * dt).exp());
            }
            CitizenState::Indoors => {
                *vis = Visibility::Hidden;
            }
        }
    }

    // Pembaruan audio spasial (knalpot motor/mobil, keramaian warga, langkah kaki sinkron fase!)
    audio.spatial_audio.nearest_motor_dist = nearest_motor_d;
    audio.spatial_audio.nearest_motor_speed = nearest_motor_spd;
    audio.spatial_audio.nearest_car_dist = nearest_car_d;
    audio.spatial_audio.nearest_car_speed = nearest_car_spd;
    audio.spatial_audio.nearest_crowd_dist = nearest_crowd_d;
    audio.spatial_audio.nearest_walker_dist = nearest_walker_d;
    audio.spatial_audio.player_driving_motor = false;
    audio.spatial_audio.player_driving_car = session.driving_angkot || session.driving_ambulans;
    audio.spatial_audio.player_vehicle_speed = if session.driving_ambulans {
        session.amb_speed
    } else {
        session.angkot_speed
    };

    let surface_to_sfx = |surf: crate::sfx::SurfaceKind| match surf {
        crate::sfx::SurfaceKind::Asphalt => crate::sfx::SfxKind::StepAsphalt,
        crate::sfx::SurfaceKind::Paving => crate::sfx::SfxKind::StepPaving,
        crate::sfx::SurfaceKind::Grass => crate::sfx::SfxKind::StepGrass,
        crate::sfx::SurfaceKind::Wood => crate::sfx::SfxKind::StepWood,
        crate::sfx::SurfaceKind::Wet => crate::sfx::SfxKind::StepWet,
    };

    if session.phase == GamePhase::Playing && !audio.spatial_audio.player_driving_car {
        let prev = audio.prev_player_pos.unwrap_or(pp);
        let spd = pp.distance(prev) / dt.max(0.0001);
        *audio.prev_player_pos = Some(pp);
        if let Some(sync) = audio.hero_sync.as_deref()
            && sync.active
            && spd > 0.30
            && spd < 14.0
        {
            // Sinkron 100% dengan pijakan tumit kiri (0.00) & tumit kanan (0.50) klip biomekanis!
            let cur = sync.phase;
            let struck = if let Some(prev_p) = *audio.prev_step_phase {
                (prev_p > 0.72 && cur < 0.28) || (prev_p < 0.50 && cur >= 0.50)
            } else {
                false
            };
            *audio.prev_step_phase = Some(cur);
            if struck {
                let surf = crate::sfx::surface_at_weather(pp.x, pp.y, false, wet_ground);
                let gain = match sync.clip {
                    Some(AnimClip::Sprint) => 0.66,
                    Some(AnimClip::Jog) => 0.50,
                    _ => 0.36,
                };
                audio.spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: surface_to_sfx(surf),
                    gain,
                });
            }
        } else if spd > 0.45 && spd < 14.0 && audio.hero_sync.is_none() {
            *audio.step_timer -= dt * (spd / 1.55).clamp(0.65, 2.45);
            if *audio.step_timer <= 0.0 {
                *audio.step_timer = 0.52;
                let surf = crate::sfx::surface_at_weather(pp.x, pp.y, false, wet_ground);
                audio.spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: surface_to_sfx(surf),
                    gain: (0.28 + spd * 0.08).clamp(0.28, 0.68),
                });
            }
        } else {
            *audio.prev_step_phase = None;
            *audio.step_timer = (*audio.step_timer).min(0.18);
        }
        // Langkah kaki lembut pejalan kaki NPC terdekat sesuai jenis permukaan & jarak
        if nearest_walker_d < 14.0 {
            *audio.npc_step_timer -= dt;
            if *audio.npc_step_timer <= 0.0 {
                *audio.npc_step_timer = 0.62;
                let surf = crate::sfx::surface_at_weather(
                    nearest_walker_pos.x,
                    nearest_walker_pos.y,
                    false,
                    wet_ground,
                );
                audio.spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: surface_to_sfx(surf),
                    gain: crate::sfx::spatial_gain(nearest_walker_d, 2.4, 14.0) * 0.26,
                });
            }
        }
    } else {
        *audio.prev_player_pos = Some(pp);
        *audio.prev_step_phase = None;
    }
}

fn step_height(y: f32, p: Vec2, dt: f32) -> f32 {
    let ground = ground_height(p.x, p.y);
    let delta = ground - y;
    if delta.abs() < 0.001 {
        ground
    } else {
        y + delta * (1. - (-28. * dt).exp())
    }
}

fn ease_smooth(u: f32) -> f32 {
    let t = u.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 4 shot kamera sinematik berurutan untuk video opening real-time (14 detik total).
pub fn opening_camera(t: f32) -> (Vec3, Vec3) {
    let s = t.clamp(0.0, crate::state::OPENING_DURATION);
    if s < 3.5 {
        let e = ease_smooth(s / 3.5);
        (
            Vec3::new(-38.0, 12.6, -12.5).lerp(Vec3::new(-12.5, 6.2, -2.5), e),
            Vec3::new(10.0, 2.8, -1.5).lerp(Vec3::new(4.0, 2.2, -4.0), e),
        )
    } else if s < 7.0 {
        let e = ease_smooth((s - 3.5) / 3.5);
        (
            Vec3::new(-21.2, 2.55, -2.8).lerp(Vec3::new(-11.2, 2.05, -5.8), e),
            Vec3::new(-13.2, 1.85, -9.8).lerp(Vec3::new(-9.0, 1.85, -8.7), e),
        )
    } else if s < 10.5 {
        let e = ease_smooth((s - 7.0) / 3.5);
        (
            Vec3::new(33.2, 6.4, 1.2).lerp(Vec3::new(15.2, 4.2, 6.8), e),
            Vec3::new(21.5, 2.0, 20.5).lerp(Vec3::new(21.5, 1.9, 17.5), e),
        )
    } else {
        let e = ease_smooth((s - 10.5) / 3.5);
        (
            Vec3::new(6.0, 3.0, -1.8).lerp(Vec3::new(-21.2, 2.75, -1.2), e),
            Vec3::new(-11.5, 1.9, -7.2).lerp(Vec3::new(-12.6, 1.95, -9.8), e),
        )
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

#[allow(clippy::too_many_arguments)]
/// Obrolan & aktivitas natural acak warga jalanan (bukan statis!) di dekat pemain:
/// menyapa, pesan bakso/gorengan, ngobrol soal warung/simpang/masjid/SPBU dengan jeda acak 6,5–13,5 dtk.
pub fn update_street_speech(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut bubbles: Option<ResMut<crate::ambulance::LiveSpeechBubbles>>,
    mut cooldown: Local<f32>,
    mut boundary_cd: Local<f32>,
    sidewalk_q: Query<(&Transform, &Visibility, Option<&DistrictHidden>), With<SidewalkNpc>>,
    actors_q: Query<(&Transform, &Visibility, &NpcActivity), Without<SidewalkNpc>>,
) {
    let dt = time.delta_secs().min(0.08);
    *boundary_cd = (*boundary_cd - dt).max(0.0);
    if session.phase == GamePhase::Playing
        && *boundary_cd <= 0.0
        && session.player_pos.abs().max_element() >= GATEWAY_EDGE + 2.5
    {
        session.toast =
            "Gerbang Batas Wilayah Kota Gemah Ripah — putar balik menuju pusat kota.".into();
        *boundary_cd = 6.0;
    }
    let Some(b) = bubbles.as_deref_mut() else {
        return;
    };
    if session.phase != GamePhase::Playing {
        b.clear(2);
        b.clear(3);
        return;
    }
    // Hitung mundur slot obrolan jalanan 2 & 3
    for idx in [2usize, 3] {
        if b.slots[idx].active {
            b.slots[idx].timer -= dt;
            if b.slots[idx].timer <= 0.0 {
                b.clear(idx);
            }
        }
    }
    *cooldown -= dt;
    if *cooldown > 0.0 {
        return;
    }
    let pp = session.player_pos;
    let mut nearby: Vec<Vec3> = Vec::new();
    for (tf, vis, hidden) in &sidewalk_q {
        if *vis == Visibility::Hidden || hidden.is_some_and(|h| h.0) {
            continue;
        }
        let d = tf.translation.xz().distance(pp);
        if (1.8..=16.5).contains(&d) {
            nearby.push(tf.translation + Vec3::Y * 2.02);
        }
    }
    for (tf, vis, act) in &actors_q {
        if *vis == Visibility::Hidden || act.indoors {
            continue;
        }
        let d = tf.translation.xz().distance(pp);
        if (1.8..=16.5).contains(&d) {
            nearby.push(tf.translation + Vec3::Y * 2.02);
        }
    }
    if nearby.is_empty() {
        *cooldown = 3.0;
        return;
    }
    let pick = (session.rng.next_u64() as usize) % nearby.len();
    let pos = nearby[pick];
    let p2 = pos.xz();
    let clock_h = session.clock_h;
    let quote = street_quote_for_location(&mut session.rng, p2, clock_h);
    let slot = if !b.slots[2].active { 2 } else { 3 };
    b.set(slot, pos, quote, 4.0, crate::ambulance::SpeechTone::Warm);
    *cooldown = 6.5 + (session.rng.next_u64() % 70) as f32 * 0.1;
}

fn street_quote_for_location(rng: &mut il_core::Rng, p: Vec2, clock_h: f32) -> &'static str {
    let pick = |bank: &[&'static str], rng: &mut il_core::Rng| -> &'static str {
        bank[(rng.next_u64() as usize) % bank.len()]
    };
    if p.distance(WARUNG_POS) < 8.5 {
        return pick(
            &[
                "Bu Sari, es teh manisnya satu ya!",
                "Nasi uduknya masih hangat nggak, Bu?",
                "Makasih ya Bu, sambelnya mantap bener!",
                "Ngopi dulu ah sebelum lanjut kerja.",
            ],
            rng,
        );
    }
    if p.distance(MASJID_POS) < 14.0 {
        return pick(
            &[
                "Assalamualaikum, duluan ke masjid ya Pak!",
                "Adem banget habis dari Masjid Agung Al-Ikhlas.",
                "Nanti sore ada kajian warga di serambi masjid.",
            ],
            rng,
        );
    }
    if p.distance(SPBU_POS) < 14.0 {
        return pick(
            &[
                "Antrean Pertalit di SPBU Gemah lumayan lancar hari ini.",
                "Isi full dulu biar tenang narik sampai sore!",
                "Makasih ya Mas, pas 20 ribu!",
            ],
            rng,
        );
    }
    if p.distance(SMK_POS) < 15.0 {
        return pick(
            &[
                "Anak-anak SMK 1 bentar lagi pulang sekolah nih.",
                "Rame banget kalau jam istirahat depan SMK!",
                "Semangat belajarnya ya dek!",
            ],
            rng,
        );
    }
    if p.distance(TERMINAL_POS) < 13.0 || p.distance(KELURAHAN_POS) < 13.0 {
        return pick(
            &[
                "Angkot trayek 04 udah lewat belum ya?",
                "Alhamdulillah urusan surat di Kelurahan cepet kelar!",
                "Makasih ya Pak, pelayanannya ramah banget!",
            ],
            rng,
        );
    }
    if p.length() < 15.0 {
        return pick(
            &[
                "Hati-hati Bang, lampu merah simpang dijaga Polantas!",
                "Tunggu hijau dulu ah, sayang kalau kena tilang 50 ribu.",
                "Lumayan ramai ya Simpang Kemakmuran hari ini.",
            ],
            rng,
        );
    }
    if crate::district::CARTS
        .iter()
        .any(|&(cx, cz, _)| p.distance(Vec2::new(cx, cz)) < 6.5)
    {
        return pick(
            &[
                "Bakso urat satu ya Pak, jangan lupa pangsitnya!",
                "Gorengannya masih krispi, Bu? Bungkus 5 ribu ya!",
                "Makasih banyak Pak, kuah baksonya seger!",
            ],
            rng,
        );
    }
    if clock_h >= 17.5 || clock_h < 6.0 {
        pick(
            &[
                "Malam Bang, hati-hati di jalan pulang ya!",
                "Udara malam Kota Gemah Ripah sejuk juga ya.",
                "Permisi Mas, duluan pulang ya!",
            ],
            rng,
        )
    } else {
        pick(
            &[
                "Pagi Bang, semangat nyari rezeki hari ini!",
                "Permisi Mas, numpang lewat ya!",
                "Makasih banyak ya Bang, sehat selalu!",
                "Cuaca cerah enak nih jalan kaki di trotoar.",
                "Loker baru di papan depan warung udah dicek belum?",
                "KOPDUS hari ini kayaknya lagi promo minyak goreng!",
            ],
            rng,
        )
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_daylight(
    session: Res<GameSession>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    time: Res<Time>,
    mut skies: ResMut<Assets<Sky>>,
    wmats: DaylightMats,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut fill: Query<&mut DirectionalLight, (With<SkyFill>, Without<SunLight>)>,
    mut cam_q: Query<
        (
            &mut DistanceFog,
            &mut ColorGrading,
            &mut EnvironmentMapLight,
        ),
        With<Camera3d>,
    >,
    mut lamps_q: Query<&mut PointLight, (With<NightLampLight>, Without<VehicleHeadlight>)>,
    mut headlights_q: Query<&mut PointLight, (With<VehicleHeadlight>, Without<NightLampLight>)>,
    mut stop_markers_q: Query<(&AngkotStopMarker, &mut Visibility)>,
) {
    let h = session.clock_h.rem_euclid(24.0);
    let dprof = session.active_district.profile();
    let weather = session.weather;
    let flash = session.lightning_flash;
    // Interpolasi halus: pagi tropis cerah -> siang -> senja emas-magenta -> malam biru gelap.
    let (sky, sun_col, sun_lux, amb_lux, lamp_mult) = if h < 12.0 {
        let t = ((h - 6.0) / 6.0).clamp(0.0, 1.0);
        (
            lerp_color([0.64, 0.78, 0.92], [0.44, 0.69, 0.93], t),
            lerp_color([1.0, 0.86, 0.68], [1.0, 0.96, 0.88], t),
            19_000.0 + 4_500.0 * t,
            130.0 + 45.0 * t,
            0.0,
        )
    } else if h < 17.5 {
        let t = ((h - 12.0) / 5.5).clamp(0.0, 1.0);
        (
            lerp_color([0.44, 0.69, 0.93], [0.80, 0.56, 0.44], t),
            lerp_color([1.0, 0.96, 0.88], [1.0, 0.64, 0.34], t),
            23_500.0 - 11_500.0 * t,
            175.0 - 70.0 * t,
            0.35 * t.powi(5),
        )
    } else if h < 20.0 {
        let t = ((h - 17.5) / 2.5).clamp(0.0, 1.0);
        (
            lerp_color([0.80, 0.56, 0.44], [0.06, 0.10, 0.20], t),
            lerp_color([1.0, 0.64, 0.34], [0.46, 0.58, 0.88], t),
            12_000.0 - 10_600.0 * t,
            105.0 - 35.0 * t,
            0.65 + 2.25 * t,
        )
    } else {
        (
            Color::srgb(0.06, 0.11, 0.22),
            Color::srgb(0.52, 0.64, 0.92),
            1_850.0,
            148.0,
            2.95,
        )
    };
    let base_s = sky.to_srgba();
    let mut sky = lerp_color(
        [base_s.red, base_s.green, base_s.blue],
        dprof.sky_tint,
        dprof.sky_mix
            * if matches!(
                weather,
                crate::state::Weather::Rain | crate::state::Weather::Storm
            ) {
                0.35
            } else {
                1.0
            },
    );
    let (weather_dim, weather_fog_scale, weather_wet_add, weather_temp, weather_sat) = match weather
    {
        crate::state::Weather::Clear => (1.0_f32, 1.0_f32, 0.0_f32, 0.004_f32, 1.06_f32),
        crate::state::Weather::Overcast => (0.80, 0.80, 0.18, -0.012, 0.94),
        crate::state::Weather::Rain => (0.64, 0.64, 0.58, -0.024, 0.88),
        crate::state::Weather::Storm => (0.50, 0.50, 0.82, -0.036, 0.82),
    };
    let s2 = sky.to_srgba();
    sky = if matches!(
        weather,
        crate::state::Weather::Rain | crate::state::Weather::Storm
    ) {
        // Cool brooding tropical slate-blue rain/storm sky instead of muddy brown.
        let slate = if weather == crate::state::Weather::Storm {
            [0.14, 0.19, 0.26]
        } else {
            [0.24, 0.31, 0.40]
        };
        let mixed = lerp_color(
            [
                s2.red * weather_dim,
                s2.green * weather_dim,
                s2.blue * weather_dim,
            ],
            slate,
            0.72,
        )
        .to_srgba();
        Color::srgb(
            (mixed.red + flash * 0.58).clamp(0.0, 1.0),
            (mixed.green + flash * 0.62).clamp(0.0, 1.0),
            (mixed.blue + flash * 0.76).clamp(0.0, 1.0),
        )
    } else {
        Color::srgb(
            (s2.red * weather_dim + flash * 0.55).clamp(0.0, 1.0),
            (s2.green * weather_dim + flash * 0.58).clamp(0.0, 1.0),
            (s2.blue * (weather_dim * 1.05) + flash * 0.72).clamp(0.0, 1.0),
        )
    };
    let lamp_boost = (if session.active_district == crate::state::DistrictId::ArteriMedikaJaya {
        1.45
    } else {
        1.0
    }) * if matches!(
        weather,
        crate::state::Weather::Rain | crate::state::Weather::Storm
    ) {
        1.55
    } else {
        1.0
    };
    let wet = (dprof.road_wetness + weather_wet_add).clamp(0.0, 1.0);
    let sleeping = matches!(session.phase, GamePhase::Sleeping);
    let nap_day = sleeping && (6.0..18.0).contains(&h);
    let indoors = matches!(session.phase, GamePhase::CharCreator) || sleeping;
    clear.0 = sky;
    ambient.brightness = if nap_day {
        260.0
    } else if sleeping {
        42.0
    } else {
        (amb_lux * 0.95) * weather_dim + flash * 320.0
    };
    if let Ok(mut light) = fill.single_mut() {
        // Soft cool hemisphere bounce so shadows keep blue-sky detail without flattening contrast.
        light.illuminance = if indoors {
            0.0
        } else {
            (sun_lux * 0.08) * weather_dim
                + if matches!(
                    weather,
                    crate::state::Weather::Storm | crate::state::Weather::Rain
                ) {
                    620.0
                } else {
                    0.0
                }
        };
        light.color = if (16.2..19.2).contains(&h) {
            Color::srgb(0.86, 0.78, 0.94)
        } else {
            Color::srgb(0.76, 0.86, 1.0)
        };
    }
    if let Some(sm) = wmats.skyline.as_deref() {
        let lit = if matches!(weather, crate::state::Weather::Storm) {
            lamp_mult.max(0.45)
        } else {
            lamp_mult
        };
        let glow = (lit * 0.55).clamp(0.0, 1.35);
        for hnd in &sm.0 {
            if let Some(mut mat) = materials.get_mut(hnd) {
                mat.emissive = LinearRgba::new(0.42 * glow, 0.31 * glow, 0.16 * glow, 1.0);
            }
        }
    }
    // Bohlam lampu jalan & warung padam alami di siang hari (06:00-17:30) lalu menyala terang saat senja/malam!
    if let Some(bm) = wmats.bulbs.as_deref() {
        let bulb_on = if matches!(weather, crate::state::Weather::Storm) {
            lamp_mult.max(0.55)
        } else {
            lamp_mult
        };
        let f = (bulb_on / 2.2).clamp(0.0, 1.0);
        if let Some(mut mat) = materials.get_mut(&bm.led) {
            mat.emissive = if f < 0.03 {
                LinearRgba::BLACK
            } else {
                LinearRgba::new(14.0 * f, 13.5 * f, 11.5 * f, 1.0)
            };
        }
        if let Some(mut mat) = materials.get_mut(&bm.warm) {
            mat.emissive = if f < 0.03 {
                LinearRgba::BLACK
            } else {
                LinearRgba::new(12.0 * f, 8.2 * f, 3.2 * f, 1.0)
            };
        }
    }
    if let Some(sm) = wmats.sky.as_deref()
        && let Some(mut mat) = skies.get_mut(&sm.0)
    {
        mat.horizon = sky.to_linear();
        let daylight = ((19.8 - h) / 2.3).clamp(0., 1.) * ((h - 5.2) / 1.4).clamp(0., 1.);
        mat.climate = Vec4::new(
            time.elapsed_secs(),
            (1. - weather_dim) * 2.1,
            daylight,
            (h - 5.8) * std::f32::consts::PI / 12.5,
        );
    }
    if let Some(am) = wmats.asphalt.as_deref()
        && let Some(mut mat) = materials.get_mut(&am.0)
    {
        // Tanpa clearcoat agar menghemat ~25+ kompilasi pipeline shader Vulkan saat startup!
        mat.reflectance = 0.45 + 0.50 * wet;
        mat.perceptual_roughness = (0.94 - 0.56 * wet).clamp(0.32, 0.94);
    }
    if let Ok((mut sun, mut tf)) = sun_q.single_mut() {
        sun.illuminance = sun_lux * weather_dim * 0.80 + flash * 24_000.0;
        sun.color = if flash > 0.1 {
            Color::srgb(0.84, 0.92, 1.0)
        } else {
            sun_col
        };
        let angle = ((h - 4.0) / 16.0).clamp(0.14, 0.86) * std::f32::consts::PI;
        tf.translation = Vec3::new(angle.cos() * 44.0, (angle.sin() * 58.0).max(20.0), 38.0);
        tf.look_at(Vec3::ZERO, Vec3::Y);
    }
    let show_stops = session.is_angkot_job() || session.driving_angkot;
    let stops_active = session.angkot_stops_today < 3 || session.angkot_overtime();
    for (marker, mut vis) in &mut stop_markers_q {
        *vis = if show_stops && marker.0 == session.angkot_target_stop && stops_active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok((mut fog, mut grading, mut env_map)) = cam_q.single_mut() {
        if let Some(es) = wmats.env_set.as_deref() {
            let pair = if matches!(
                weather,
                crate::state::Weather::Rain | crate::state::Weather::Storm
            ) || h >= 19.3
                || h < 5.7
            {
                &es.cool
            } else if (16.0..19.3).contains(&h) {
                &es.dusk
            } else {
                &es.day
            };
            if env_map.diffuse_map != pair.diffuse {
                env_map.diffuse_map = pair.diffuse.clone();
                env_map.specular_map = pair.specular.clone();
            }
            env_map.intensity = if nap_day {
                165.0
            } else if sleeping {
                32.0
            } else if indoors {
                120.0
            } else if h >= 19.5 || h < 5.6 {
                375.0
            } else if weather == crate::state::Weather::Storm {
                440.0 + flash * 580.0
            } else if weather == crate::state::Weather::Rain {
                560.0
            } else if (16.0..19.3).contains(&h) {
                620.0
            } else {
                680.0
            };
        }
        let district_scale = (140.0 / dprof.fog_end.max(60.0)).clamp(0.75, 1.85)
            + (1.0 - (dprof.fog_start / 60.0).clamp(0.0, 1.0)) * 0.25;
        let base_density = if weather == crate::state::Weather::Storm {
            0.0078 * district_scale
        } else if weather == crate::state::Weather::Rain {
            0.0056 * district_scale
        } else {
            (0.0028 * district_scale) / weather_fog_scale.max(0.45)
        };
        fog.color = sky;
        fog.falloff = FogFalloff::ExponentialSquared {
            density: if indoors { 0.0 } else { base_density },
        };
        let dusk_warm = if (16.2..19.0).contains(&h) {
            0.022
        } else if h >= 19.0 || h < 6.0 {
            -0.018
        } else {
            0.004
        };
        grading.global.temperature = dusk_warm + weather_temp;
        grading.global.post_saturation = weather_sat;
        grading.global.exposure = if sleeping {
            -0.08
        } else if weather == crate::state::Weather::Storm {
            -0.04 + flash * 0.35
        } else {
            -0.06
        };
        grading.shadows.saturation = 1.06;
        grading.highlights.gain = if (16.2..19.0).contains(&h) {
            1.04
        } else {
            1.00
        };
    }
    let headlights_on = h >= 17.5 || h < 6.0 || matches!(weather, crate::state::Weather::Rain | crate::state::Weather::Storm);
    for mut hl in &mut headlights_q {
        hl.intensity = if headlights_on { 480_000.0 } else { 0.0 };
    }
    for mut light in &mut lamps_q {
        let night_mult = if weather == crate::state::Weather::Storm {
            lamp_mult.max(1.8)
        } else {
            lamp_mult
        };
        let base_lm = if light.range >= 25.0 {
            // Lampu sorot LED tiang tinggi Parkiran KOPDUS (~1.32M lm saat malam)
            450_000.0
        } else if light.range >= 18.0 {
            // PJU jalan raya & jembatan layang (~870k lm saat malam)
            295_000.0
        } else if light.range >= 11.0 {
            // Warung Bu Sari, kanopi KOPDUS, Kos Putra, Papan Loker, Ruko & Gerobak (~515k lm)
            175_000.0
        } else {
            90_000.0
        };
        light.intensity = base_lm * night_mult * lamp_boost;
    }
}

/// Upgrade sekali per-material GLB kota & kendaraan agar bereaksi realistis terhadap IBL HDR:
/// cat mobil/motor memakai clearcoat 2 lapis, kaca reflektif Fresnel, ban karet matte, chrome tajam,
/// dan dedaunan tidak mengilap seperti plastik.
type AddedStdMatQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MeshMaterial3d<StandardMaterial>,
        Option<&'static Name>,
    ),
    Added<MeshMaterial3d<StandardMaterial>>,
>;
type VehicleRootQuery<'w, 's> =
    Query<'w, 's, (), Or<(With<Machine>, With<AmbientTraffic>, With<ParkableMotor>)>>;

pub fn upgrade_realistic_materials(
    mut seen: Local<std::collections::HashSet<AssetId<StandardMaterial>>>,
    added_q: AddedStdMatQuery,
    parents: Query<&ChildOf>,
    vehicles: VehicleRootQuery,
    creator_heroes: Query<(), With<crate::creator::CreatorHero>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (ent, mh, maybe_name) in &added_q {
        if !seen.insert(mh.0.id()) {
            continue;
        }
        // Jangan sentuh material hero studio (dikelola creator.rs).
        if parents
            .iter_ancestors(ent)
            .any(|p| creator_heroes.contains(p))
        {
            continue;
        }
        let is_vehicle = parents.iter_ancestors(ent).any(|p| vehicles.contains(p));
        let Some(mat) = materials.get(&mh.0) else {
            continue;
        };
        let lower = maybe_name
            .map(|n| n.as_str().to_ascii_lowercase())
            .unwrap_or_default();
        if mat.base_color_texture.is_some() && !is_vehicle {
            // Karakter/NPC PBR sudah punya tekstur penuh; beri clearcoat tipis pada mata bila cocok.
            if (lower.contains("eyes") || lower.contains("cornea"))
                && let Some(mut edit) = materials.get_mut(&mh.0)
            {
                edit.clearcoat = 0.0;
                edit.perceptual_roughness = 0.14;
                edit.reflectance = 0.32;
            }
            continue;
        }
        let s = mat.base_color.to_srgba();
        let is_glass =
            matches!(mat.alpha_mode, AlphaMode::Blend) && s.alpha < 0.72 && s.alpha > 0.05;
        let is_dark_rubber = s.red < 0.14 && s.green < 0.15 && s.blue < 0.17 && mat.metallic < 0.2;
        let is_interior_trim =
            s.red < 0.28 && s.green < 0.30 && s.blue < 0.34 && mat.metallic < 0.2;
        let is_green_foliage =
            s.green > s.red * 1.18 && s.green > s.blue * 1.25 && mat.metallic < 0.1;

        if is_glass && is_vehicle {
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.perceptual_roughness = 0.04;
                edit.reflectance = 0.65;
                edit.ior = 1.50;
                edit.clearcoat = 0.0;
            }
        } else if is_vehicle && mat.metallic > 0.60 {
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.metallic = 0.92;
                edit.perceptual_roughness = 0.16;
                edit.clearcoat = 0.0;
            }
        } else if is_vehicle && is_dark_rubber {
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.perceptual_roughness = 0.88;
                edit.reflectance = 0.16;
                edit.metallic = 0.0;
                edit.clearcoat = 0.0;
            }
        } else if is_vehicle && is_interior_trim {
            // Kulit jok, dasbor, lis hitam: tetap matte/satin agar tidak berkilau seperti cat bodi.
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.perceptual_roughness = edit.perceptual_roughness.max(0.68);
                edit.reflectance = 0.24;
                edit.metallic = 0.0;
                edit.clearcoat = 0.0;
            }
        } else if is_vehicle
            && mat.emissive == LinearRgba::BLACK
            && mat.alpha_mode == AlphaMode::Opaque
        {
            // Cat otomotif metalik-glossy tanpa clearcoat mega-shader (menghemat ~25 pipeline boot!).
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.clearcoat = 0.0;
                edit.perceptual_roughness = edit.perceptual_roughness.clamp(0.16, 0.24);
                edit.metallic = edit.metallic.clamp(0.12, 0.20);
                edit.reflectance = 0.65;
            }
        } else if is_green_foliage {
            // Prevent bush/tree spheres from shining like glossy plastic under HDR IBL.
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.perceptual_roughness = edit.perceptual_roughness.max(0.76);
                edit.reflectance = 0.18;
            }
        }
    }
}
