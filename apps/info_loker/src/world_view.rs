//! Kota Gemah Ripah. Landmark Sculta dan Blender, lingkungan dari OSM.
use crate::anims::{AnimClip, CharAnimState, load_char_anim_bank};
use crate::district::{
    ANGKOT_BAY_POS, ANGKOT_STOPS, BOARD_POS, BOARD_YAW, HOME_INTERACT_POS, KIOSK_POS, KLINIK_POS,
    KOPDUS_POS, KOS_POS, PARKING_BAYS, PARKING_DUTY_POS, PARKING_MAX, PARKING_MIN, PARKING_Y,
    ROAD_HALF_W, ROAD_Y, SIDEWALK_OUTER, SIDEWALK_Y, SPEED_BUMP_HALF_W, SPEED_BUMP_HEIGHT,
    SPEED_BUMP_X, TAMBANG_POS, WARUNG_POS, build_district_colliders, ground_height,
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

/// Pengatur lampu lalu lintas (APILL) 4 arah di persimpangan utama Kota Gemah Ripah.
/// Mulai pada t = 0 (Timur-Barat Hijau, Utara-Selatan Merah) agar koridor utama langsung mengalir.
#[derive(Resource, Default, Debug, Clone)]
pub struct TrafficSignal {
    pub timer: f32,
}

impl TrafficSignal {
    pub const CYCLE: f32 = 38.0;

    pub fn tick(&mut self, dt: f32) {
        self.timer = (self.timer + dt.max(0.0)).rem_euclid(Self::CYCLE);
    }

    pub fn ew_aspect(&self) -> SignalAspect {
        let t = self.timer.rem_euclid(Self::CYCLE);
        if t < 16.0 {
            SignalAspect::Green
        } else if t < 19.0 {
            SignalAspect::Yellow
        } else {
            SignalAspect::Red
        }
    }

    pub fn ns_aspect(&self) -> SignalAspect {
        let t = self.timer.rem_euclid(Self::CYCLE);
        if (20.5..33.5).contains(&t) {
            SignalAspect::Green
        } else if (33.5..36.5).contains(&t) {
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

    /// Fraksi sisa waktu pada fase aktif (0.05..1.0) untuk batang hitung mundur LED di tiang APILL.
    pub fn phase_fraction(&self, ns_axis: bool) -> f32 {
        let t = self.timer.rem_euclid(Self::CYCLE);
        let frac = if !ns_axis {
            if t < 16.0 {
                (16.0 - t) / 16.0
            } else if t < 19.0 {
                (19.0 - t) / 3.0
            } else {
                (Self::CYCLE - t) / 19.0
            }
        } else if (20.5..33.5).contains(&t) {
            (33.5 - t) / 13.0
        } else if (33.5..36.5).contains(&t) {
            (36.5 - t) / 3.0
        } else {
            let rem = if t < 20.5 {
                20.5 - t
            } else {
                Self::CYCLE - t + 20.5
            };
            rem / 22.0
        };
        frac.clamp(0.06, 1.0)
    }
}

#[derive(Component)]
pub struct TrafficLamp {
    pub ns_axis: bool,
    pub aspect: SignalAspect,
    pub ped: bool,
}

#[derive(Component)]
pub struct TrafficCountdownBar {
    pub ns_axis: bool,
}

#[derive(Resource)]
pub struct TrafficLightMats {
    pub red_on: Handle<StandardMaterial>,
    pub red_off: Handle<StandardMaterial>,
    pub yellow_on: Handle<StandardMaterial>,
    pub yellow_off: Handle<StandardMaterial>,
    pub green_on: Handle<StandardMaterial>,
    pub green_off: Handle<StandardMaterial>,
}

pub fn update_traffic_signals(
    time: Res<Time>,
    session: Res<GameSession>,
    mut signal: ResMut<TrafficSignal>,
    mats: Option<Res<TrafficLightMats>>,
    mut lamps: Query<(&TrafficLamp, &mut MeshMaterial3d<StandardMaterial>)>,
    mut bars: Query<
        (
            &TrafficCountdownBar,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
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
            // Lampu penyeberang: hijau saat kendaraan jalur tersebut MERAH penuh.
            let ped_go = active_aspect == SignalAspect::Red
                && signal.aspect_for(!lamp.ns_axis) == SignalAspect::Green;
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
    for (bar, mut tf, mut mat_h) in &mut bars {
        tf.scale.y = signal.phase_fraction(bar.ns_axis);
        let desired = match signal.aspect_for(bar.ns_axis) {
            SignalAspect::Green => &mats.green_on,
            SignalAspect::Yellow => &mats.yellow_on,
            SignalAspect::Red => &mats.red_on,
        };
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }
}

#[derive(Component)]
pub struct NpcActivity {
    pub base_yaw: f32,
    pub seated: bool,
    pub timer: f32,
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
        for _ in 0..420 {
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
    // Lalu lintas dinamis per distrik: 2 (Gang) -> 5 (Pasar) -> 6 (Arteri) -> 10 (Simpang macet!)
    for (slot, (x, lane, speed)) in TRAFFIC_STARTS.into_iter().enumerate() {
        let minibus = slot % 4 == 0;
        let model = if minibus {
            angkot_scene.clone()
        } else {
            car_variants[slot % car_variants.len()].clone()
        };
        commands
            .spawn((
                Body::Van,
                if minibus {
                    Machine::van()
                } else {
                    Machine::car()
                },
                AmbientTraffic {
                    z_lane: lane,
                    velocity: speed,
                    speed,
                    min_x: -204.0,
                    max_x: 204.0,
                    horn_cd: 0.0,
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
                // Pengemudi RHD beragam dari 14 karakter unik, terlihat jelas melalui kaca transparan!
                let (drv_key, drv_path) =
                    CHAR_MODELS[[0, 6, 8, 4, 9, 7, 10, 11, 2, 12, 3, 13][slot % 12]];
                let drv_seat = if minibus {
                    crate::parking::VAN_SEAT
                } else {
                    crate::parking::CAR_SEAT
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
                    min_x: -98.0,
                    max_x: 98.0,
                    horn_cd: 0.0,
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
                    Transform::from_translation(crate::parking::CAR_SEAT),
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
            "parkir" | "parkir_malam" | "parkir_angry" | "car_seated" | "bike_rider"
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
    commands
        .spawn((
            Player,
            CharAnimState::new(appearance.model_key(), AnimClip::Idle),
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

    // Detail penuh saat mulai. F8 mengurangi jangkauan bayangan.
    commands.spawn((
        SunLight,
        DirectionalLight {
            illuminance: 20_000.0,
            shadow_maps_enabled: true,
            contact_shadows_enabled: true,
            shadow_depth_bias: 0.006,
            shadow_normal_bias: 0.45,
            color: Color::srgb(1.0, 0.92, 0.78),
            ..default()
        },
        sun_cascades(true),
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
                preset: SmaaPreset::High,
            },
            ContrastAdaptiveSharpening {
                enabled: true,
                sharpening_strength: 0.28,
                denoise: true,
            },
            detail_passes(),
            ShadowFilteringMethod::Gaussian,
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

    // Aspal Jalan Utama (East-West) & Jalan Pasar (North-South) menerus jauh ke kabut!
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(280.0, ROAD_Y, ROAD_HALF_W * 2.0, 10.0))),
        MeshMaterial3d(asphalt_mat.clone()),
        Transform::from_xyz(0.0, ROAD_Y * 0.5, 0.0),
    ));
    // Pembatas jalan oranye-putih di 4 batas kota (±112.5m) sebagai penanda nyata
    let bar_orange = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.34, 0.06),
        perceptual_roughness: 0.55,
        ..default()
    });
    let bar_white = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.94, 0.92),
        perceptual_roughness: 0.62,
        ..default()
    });
    let bar_mesh = meshes.add(Cuboid::new(1.5, 0.86, 0.42));
    for edge in [-112.5_f32, 112.5_f32] {
        for off in [-4.5_f32, -3.0, -1.5, 0.0, 1.5, 3.0, 4.5] {
            let mat = if ((off * 2.0).round() as i32).rem_euclid(2) == 0 {
                bar_orange.clone()
            } else {
                bar_white.clone()
            };
            commands.spawn((
                Mesh3d(bar_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(edge, ROAD_Y + 0.43, off)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
            commands.spawn((
                Mesh3d(bar_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(off, ROAD_Y + 0.43, edge),
            ));
        }
    }
    for z in [-67.5, 67.5] {
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(10., ROAD_Y, 125., 10.))),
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

    // Marka kuning putus-putus & zebra cross tepat di atas aspal (kosongkan di atas polisi tidur!)
    let dash = meshes.add(Cuboid::new(2.8, 0.015, 0.22));
    for i in -17..=17 {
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

    // 4 Tiang Lampu Merah (APILL) kantilever 4 arah di persimpangan utama
    spawn_traffic_light_poles(commands, meshes, materials);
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
        (-6.3, -64.0, sw_w, 112.8),
        (6.3, -64.0, sw_w, 112.8),
        (-6.3, 64.0, sw_w, 112.8),
        (6.3, 64.0, sw_w, 112.8),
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
            Transform::from_xyz(x, curb_h * 0.5, -ROAD_HALF_W - 0.10),
        ));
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
    commands.spawn((
        Mesh3d(meshes.add(tile_cuboid_uv(280.0, 1.35, 11.6, 8.0))),
        MeshMaterial3d(viaduct_mat.clone()),
        Transform::from_xyz(0.0, 9.2, 46.0),
    ));
    for gz in [40.35_f32, 51.65] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(280.0, 0.85, 0.42))),
            MeshMaterial3d(viaduct_mat.clone()),
            Transform::from_xyz(0.0, 10.25, gz),
        ));
    }
    let pier_shaft = meshes.add(Cuboid::new(2.2, 8.8, 2.2));
    let pier_cap = meshes.add(Cuboid::new(3.2, 1.15, 10.8));
    for i in -5..=5 {
        let px = i as f32 * 24.0;
        commands.spawn((
            Mesh3d(pier_shaft.clone()),
            MeshMaterial3d(viaduct_mat.clone()),
            Transform::from_xyz(px, 4.4, 46.0),
        ));
        commands.spawn((
            Mesh3d(pier_cap.clone()),
            MeshMaterial3d(viaduct_mat.clone()),
            Transform::from_xyz(px, 8.35, 46.0),
        ));
        commands.spawn((
            NightLampLight,
            PointLight {
                color: Color::srgb(1.0, 0.84, 0.56),
                intensity: 0.0,
                range: 20.0,
                ..default()
            },
            Transform::from_xyz(px, 12.2, 40.2),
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
        (-34.0_f32, -9.2_f32, 0.35, bb2_mat),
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
    for &[sx, sz, sw, sd, sh, st] in crate::osm_skyline::SKYLINE {
        let mat = facade_mats[(st as usize).min(2)].clone();
        commands.spawn((
            Mesh3d(meshes.add(tile_cuboid_uv(sw, sh, sd, (sw.max(sd)).clamp(8.0, 14.0)))),
            MeshMaterial3d(mat),
            Transform::from_xyz(sx, sh * 0.5, sz),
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
    let pole_xs = POLES;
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
                color: Color::srgb(1.0, 0.86, 0.56),
                intensity: 10_000.0,
                range: 17.0,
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
    for &(x, z) in &[
        (WARUNG_POS.x, -9.45),
        (-18., -10.76),
        (14., -9.46),
        (28., -9.46),
        (38., -9.46),
        (-15., 9.46),
        (-29., 9.46),
        (KIOSK_POS.x, 27.1),
        (32.16, 21.3),
        (11.48, 20.85),
        (16., 26.8),
        (22., 26.8),
        (28., 26.8),
    ] {
        commands.spawn((
            NightLampLight,
            PointLight {
                color: Color::srgb(1., 0.72, 0.39),
                intensity: 0.,
                range: 6.6,
                ..default()
            },
            Transform::from_xyz(x, 2.45, z),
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
            Transform::from_xyz(-32.2, SIDEWALK_Y, 8.25).with_rotation(facing_road(8.25)),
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

/// 4 tiang lampu merah APILL kantilever khas Dishub Indonesia di persimpangan utama `(±5.55, ±5.55)`.
fn spawn_traffic_light_poles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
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
    let cd_box = meshes.add(Cuboid::new(0.28, 0.56, 0.22));
    let cd_bar = meshes.add(Cuboid::new(0.16, 0.44, 0.04));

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
                // Indikator hitung mundur LED di samping rumah lampu utama
                r.spawn((
                    Mesh3d(cd_box.clone()),
                    MeshMaterial3d(housing_mat.clone()),
                    Transform::from_xyz(2.06, 5.05, 0.02),
                ));
                r.spawn((
                    TrafficCountdownBar { ns_axis },
                    Mesh3d(cd_bar.clone()),
                    MeshMaterial3d(mats.green_on.clone()),
                    Transform::from_xyz(2.06, 5.05, 0.135),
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
                    }) || ground_height(x, z) > 0.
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
                    min_x: -104.0,
                    max_x: 104.0,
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
            let (x, z, yaw) = if i < 2 {
                (x, z + 1.01, std::f32::consts::PI)
            } else if z > 0. {
                (x + 1.38, z, std::f32::consts::FRAC_PI_2)
            } else {
                (x - 1.38, z, -std::f32::consts::FRAC_PI_2)
            };
            // Pedagang berjaga tenang (`Idle`) di samping gerobaknya, tidak mengobrol ke udara kosong!
            (key, path, x, z, yaw, AnimClip::Idle)
        });
    for (idx, (key, path, x, z, yaw, clip)) in idle_defs.iter().copied().chain(vendors).enumerate()
    {
        commands
            .spawn((
                Body::Person,
                NpcActivity {
                    base_yaw: yaw,
                    focus: None,
                    rng: il_core::Rng::new(seeds.next_u64()),
                    seated: clip == AnimClip::Sit,
                    timer: 2.2 + ((idx as f32 * 2.37) % 6.5),
                    seed: idx as f32 * 1.71 + x * 0.13 + z * 0.19,
                    talk_cd: 3.5 + ((idx as f32 * 1.9) % 5.0),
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
        let sens = session.settings.mouse_sens;
        cam.yaw -= delta.x * 0.0032 * sens;
        cam.pitch = (cam.pitch + delta.y * 0.0028 * sens).clamp(-0.48, 1.05);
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
                    session.toast =
                        "Hati-hati! Lampu merah Simpang (nyalakan [G] sirene saat darurat).".into();
                    *sensors.red_light_cd = 6.0;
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
                    session.toast =
                        "Hati-hati! Lampu merah Simpang menyala (berhenti sebelum garis putih)."
                            .into();
                    *sensors.red_light_cd = 6.0;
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
        cam_tf.look_at(Vec3::new(1.5, 2.3, -1.2), Vec3::Y);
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
            prev_xz.lerp(focus_pos.xz(), 1. - (-22. * dt).exp())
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
            "Isi BBM Angkot (Rp 15rb)".into(),
            None,
            crate::district::REFUEL_POS,
            3.6,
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

/// Sistem gameplay nyata Tukang Parkir + lalu lintas 2 sumbu patuh APILL + polisi tidur +
/// NPC trotoar/warga natural (tanpa ngobrol sendiri) + langkah kaki sinkron fase 5 permukaan!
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
            Option<&DistrictHidden>,
        ),
        (Without<AmbientTraffic>, Without<NpcActivity>),
    >,
    mut beacon_q: Query<&mut Transform, BeaconLifeFilter>,
    mut siren_q: Query<(&mut PointLight, &SirenLight)>,
    mut act_q: Query<
        (Entity, &mut CharAnimState, &mut Transform, &mut NpcActivity),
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
        for (_, mut anim, _, _, _) in &mut npcs_q {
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
        // Patuh lampu merah APILL (berhenti mulus tepat sebelum garis berhenti putih ±9.6 m!)
        let aspect = if ns_axis { ns_sig } else { ew_sig };
        let coord = if ns_axis { p.y } else { p.x };
        if aspect != SignalAspect::Green {
            let stop_coord = -dir_sign * 9.8;
            let dist_to_stop = (stop_coord - coord) * dir_sign;
            if (0.0..=18.0).contains(&dist_to_stop) {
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
        .filter(|(_, _, _, a)| !a.seated)
        .map(|(e, _, tf, _)| (e, tf.translation.xz()))
        .chain(
            npcs_q
                .iter()
                .filter(|(_, _, _, n, h)| h.is_none_or(|x| !x.0) && n.pause > 0.4)
                .map(|(e, _, tf, _, _)| (e, tf.translation.xz())),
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
    for (id, mut anim, mut tf, mut n, hidden) in &mut npcs_q {
        if hidden.is_some_and(|h| h.0) {
            anim.stride(0.);
            continue;
        }
        let p = tf.translation.xz();
        if p.x > n.max_x {
            n.dir = -1.
        } else if p.x < n.min_x {
            n.dir = 1.
        }
        // Tunggu tertib di tepi zebra cross saat kendaraan melintang sedang Hijau!
        let waiting_for_ns = ns_sig != SignalAspect::Red
            && ((n.dir > 0.0 && (-7.6..=-5.5).contains(&p.x))
                || (n.dir < 0.0 && (5.5..=7.6).contains(&p.x)));
        // Look into shops occasionally, never pause on the zebra crossing
        // or in the apron shared with reversing vehicles. Sesekali menyeberang zebra cross saat EW Merah!
        n.stroll_timer -= dt;
        if n.stroll_timer <= 0. && p.x.abs() > 11. && !(p.y > 0. && (8.0..36.0).contains(&p.x)) {
            let dir = n.dir;
            let (next, pause) = n.routine.choose(p, dir, listener(id, p), rain);
            n.pause = pause;
            n.stroll_timer = next + pause;
        } else if ew_sig == SignalAspect::Red
            && p.x.abs() < 1.8
            && n.stroll_timer < 2.5
            && (t * 0.73 + p.y).sin() > 0.90
        {
            // Menyeberang di zebra cross hanya saat lampu jalan utama MERAH!
            n.z_walk = -n.z_walk;
            n.stroll_timer = 9.0;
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
        if waiting_for_ns && n.velocity.length() < 0.15 {
            anim.set_locomotion(AnimClip::Idle);
            anim.pace = 0.95;
        } else if n.pause > 0. && n.velocity.length() < 0.15 {
            let gesture = if n.routine.gesture == AnimClip::IdleTalk && listener(id, p).is_none() {
                AnimClip::Idle
            } else {
                n.routine.gesture
            };
            anim.set_locomotion(gesture);
            anim.pace = n.routine.pace;
        } else {
            anim.stride_filtered(dist / dt.max(0.0001), dt);
        }
        let y = step_height(tf.translation.y, q, dt);
        tf.translation = Vec3::new(q.x, y, q.y);
        contacts.place(id, Body::Person, q, 0.);
    }

    // Aktivitas alami warga diam / pedagang / pengunjung duduk:
    // Warga yang berdiri sendirian TENANG (`Idle`), TIDAK pernah ngobrol atau melambai-lambai ke udara kosong!
    for (id, mut anim, mut tf, mut act) in &mut act_q {
        let p = tf.translation.xz();
        let d = pp.distance(p);
        act.timer -= dt;
        act.talk_cd = (act.talk_cd - dt).max(0.0);
        if act.seated {
            // Pengunjung duduk tetap pada klip `Sit` (tidak pernah berdiri menembus bangku!)
            let sway = (t * 0.55 + act.seed).sin() * 0.12;
            let want_yaw = act.base_yaw + sway;
            tf.rotation = tf
                .rotation
                .slerp(Quat::from_rotation_y(want_yaw), 1.0 - (-2.5 * dt).exp());
            anim.set_locomotion(AnimClip::Sit);
            continue;
        }
        if anim.one_shot_timer <= 0.0 && act.timer <= 0.0 {
            let peer = listener(id, p);
            act.focus = peer.filter(|_| act.rng.chance(0.48));
            if act.focus.is_some() {
                anim.set_locomotion(AnimClip::IdleTalk);
                act.timer = 2.8 + 2.6 * act.rng.f32();
            } else {
                anim.set_locomotion(AnimClip::Idle);
                act.timer = 3.4 + act.rng.f32() * 6.5;
            }
            anim.pace = 0.86 + 0.22 * act.rng.f32();
        }
        // Pastikan tidak ada satu pun NPC yang berbicara sendirian!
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
        // Menoleh halus ke lawan bicara aktual atau mengedarkan pandangan tenang ke jalanan
        let want_yaw = if let Some(q) = act.focus {
            angle(q - p)
        } else {
            act.base_yaw + (t * 0.36 + act.seed).sin() * 0.22
        };
        tf.rotation = tf
            .rotation
            .slerp(Quat::from_rotation_y(want_yaw), 1.0 - (-2.8 * dt).exp());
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
pub fn update_daylight(
    session: Res<GameSession>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    time: Res<Time>,
    mut skies: ResMut<Assets<Sky>>,
    asphalt_mat: Option<Res<AsphaltMat>>,
    sky_mat: Option<Res<SkyDomeMat>>,
    skyline_mats: Option<Res<SkylineMats>>,
    env_set: Option<Res<crate::textures::EnvCubemapSet>>,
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
    mut lamps_q: Query<&mut PointLight, With<NightLampLight>>,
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
            Color::srgb(0.06, 0.10, 0.20),
            Color::srgb(0.46, 0.58, 0.88),
            1_400.0,
            70.0,
            2.9,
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
    if let Some(sm) = skyline_mats {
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
    if let Some(sm) = sky_mat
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
    if let Some(am) = asphalt_mat
        && let Some(mut mat) = materials.get_mut(&am.0)
    {
        mat.reflectance = 0.42 + 0.58 * wet;
        mat.perceptual_roughness = 0.96 - 0.34 * wet;
        mat.clearcoat = wet * 0.65;
        mat.clearcoat_perceptual_roughness = (0.28 - wet * 0.22).clamp(0.04, 0.28);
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
    for (marker, mut vis) in &mut stop_markers_q {
        *vis = if show_stops
            && marker.0 == session.angkot_target_stop
            && session.angkot_stops_today < 3
        {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok((mut fog, mut grading, mut env_map)) = cam_q.single_mut() {
        if let Some(es) = env_set {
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
                230.0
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
    for mut light in &mut lamps_q {
        let night_mult = if weather == crate::state::Weather::Storm {
            lamp_mult.max(1.8)
        } else {
            lamp_mult
        };
        light.intensity =
            if light.range < 7. { 18_000. } else { 104_000. } * night_mult * lamp_boost;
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
                edit.perceptual_roughness = 0.05;
                edit.reflectance = 0.58;
                edit.ior = 1.50;
                edit.clearcoat = 0.35;
                edit.clearcoat_perceptual_roughness = 0.05;
            }
        } else if is_vehicle && mat.metallic > 0.60 {
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.metallic = 0.92;
                edit.perceptual_roughness = 0.16;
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
            // Cat otomotif clearcoat terkendali agar warna merah/kuning/hijau tidak pucat di bawah langit terang.
            if let Some(mut edit) = materials.get_mut(&mh.0) {
                edit.clearcoat = 0.45;
                edit.clearcoat_perceptual_roughness = 0.14;
                edit.perceptual_roughness = edit.perceptual_roughness.clamp(0.22, 0.34);
                edit.metallic = edit.metallic.min(0.14);
                edit.reflectance = 0.48;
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
