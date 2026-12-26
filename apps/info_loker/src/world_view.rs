//! Kota Gemah Ripah. Landmark Sculta dan Blender, lingkungan dari OSM.
use crate::anims::{AnimClip, CharAnimState, load_char_anim_bank};
use crate::district::{
    ANGKOT_BAY_POS, ANGKOT_STOPS, BOARD_POS, BOARD_YAW, HOME_INTERACT_POS, KIOSK_POS, KLINIK_POS,
    KOPDUS_POS, KOS_POS, PARKING_BAYS, PARKING_DUTY_POS, PARKING_MAX, PARKING_MIN, PARKING_Y,
    ROAD_HALF_W, ROAD_Y, SIDEWALK_OUTER, SIDEWALK_Y, TAMBANG_POS, WARUNG_POS,
    build_district_colliders, ground_height,
};
use crate::district::{APRONS, PLANTS, POLES, POTS};
use crate::effects::Machine;
use crate::motion::{Body, Contacts, angle, follow};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, Interact};
use crate::textures::build_textures;
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::GltfAssetLabel;
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::light::CascadeShadowConfigBuilder;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::{ColorGrading, NoIndirectDrawing};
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

#[derive(Resource)]
pub struct AsphaltMat(pub Handle<StandardMaterial>);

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
            self.gesture = if self.rng.chance(0.25) { AnimClip::Wave } else { AnimClip::IdleTalk };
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
    focus_y: Option<f32>,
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
    mut images: ResMut<Assets<Image>>,
    mut skies: ResMut<Assets<Sky>>,
    appearance: Res<crate::creator::HeroAppearance>,
) {
    let bank = load_char_anim_bank(&asset_server, &mut graphs, CHAR_MODELS);
    commands.insert_resource(bank);

    let tex = build_textures(&mut images);
    let colliders = build_district_colliders();
    commands.insert_resource(WorldColliders { boxes: colliders });

    // 1. Permukaan kota presisi (ground, aspal, trotoar kanstin hitam-putih, conblock parkir!)
    spawn_roads_and_ground(&mut commands, &mut meshes, &mut materials, &tex);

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
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_city_silver.glb")),
        asset_server
            .load(GltfAssetLabel::Scene(0).from_asset("models/kota/mobil_city_burgundy.glb")),
    ];
    // Lalu lintas dinamis per distrik: 2 (Gang) -> 5 (Pasar) -> 6 (Arteri) -> 10 (Simpang macet!)
    for (slot, (x, lane, speed)) in TRAFFIC_STARTS.into_iter().enumerate() {
        let minibus = slot % 3 == 0;
        let model = if minibus {
            angkot_scene.clone()
        } else {
            car_variants[slot % 2].clone()
        };
        commands
            .spawn((
                Body::Van,
                Machine::van(),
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
                // Pengemudi RHD terlihat jelas dari luar melalui kaca transparan!
                let (drv_key, drv_path) = CHAR_MODELS[[0, 6, 2, 4, 1, 7, 3, 5][slot % 8]];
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
        let (key, path) = CHAR_MODELS[[0, 1, 3, 0, 4, 1][i]];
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
            Machine::van()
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
            timer = crate::parking::next_arrival_delay(&mut session, is_car) * (0.4 + i as f32 * 0.2);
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
                    asset_server.load(
                        GltfAssetLabel::Scene(0).from_asset(appearance.model_path()),
                    ),
                ),
                Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
        });

    // Matahari pagi tropis hangat keemasan + 4-cascade shadow mapping 2048px (stabil & tajam di Intel Arc)!
    commands.spawn((
        SunLight,
        DirectionalLight {
            illuminance: 20_000.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.008,
            shadow_normal_bias: 0.80,
            color: Color::srgb(1.0, 0.92, 0.78),
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.5,
            first_cascade_far_bound: 14.0,
            maximum_distance: 110.0,
            overlap_proportion: 0.25,
        }
        .build(),
        Transform::from_xyz(34.0, 48.0, 38.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Diffuse sky fill on the shaded side of shop awnings. No second shadow pass.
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

    // Volume kabut dikelola via `VolumetricFog` + `VolumetricLight` pada kamera/matahari
    // agar tidak menimbulkan wall-out pada sudut kamera rendah di Intel Arc Vulkan.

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
        Camera3d::default(),
        Hdr,
        NoIndirectDrawing,
        Tonemapping::AcesFitted,
        ColorGrading::default(),
        Bloom {
            intensity: 0.11,
            low_frequency_boost: 0.58,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: Color::srgb(0.68, 0.80, 0.92),
            falloff: FogFalloff::Linear {
                start: 42.0,
                end: 175.0,
            },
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
            focus_y: None,
            distance: if session.player_pos.y > 9. { 7.1 } else { 5.5 },
        },
        Transform::from_xyz(sp.x - 5.4, py + 2.3, sp.y + 1.4)
            .looking_at(Vec3::new(sp.x + 4.8, py + 1.55, sp.y - 1.5), Vec3::Y),
    ));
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
    crate::procedural::spawn_lamp_shafts(commands, meshes, materials);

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
        perceptual_roughness: 0.88,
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

    // Marka kuning putus-putus & zebra cross tepat di atas aspal
    let dash = meshes.add(Cuboid::new(2.8, 0.015, 0.22));
    for i in -17..=17 {
        let x = i as f32 * 6.5;
        if x.abs() > 7.5 {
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
        perceptual_roughness: 0.92,
        ..default()
    });
    let coping_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.31, 0.28),
        perceptual_roughness: 0.95,
        ..default()
    });
    let steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.27, 0.30),
        metallic: 0.55,
        perceptual_roughness: 0.45,
        ..default()
    });
    let viaduct_mat = materials.add(StandardMaterial {
        base_color_texture: Some(tex.wall_albedo.clone()),
        normal_map_texture: Some(tex.wall_normal.clone()),
        base_color: Color::srgb(0.84, 0.82, 0.78),
        perceptual_roughness: 0.90,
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
            emissive: LinearRgba::new(0.32, 0.25, 0.14, 1.0),
            emissive_texture: Some(t),
            perceptual_roughness: 0.72,
            ..default()
        })
    });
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
    // Tiang listrik beton + kabel melintang khas jalanan Indonesia!
    let cable_mat = materials.add(Color::srgb(0.08, 0.08, 0.09));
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
    // Kabel listrik MELENGKUNG (catenary 8 segmen!) antar tiang listrik
    for pair in pole_xs.windows(2) {
        let x0 = pair[0];
        let x1 = pair[1];
        let segs = 8_usize;
        let sag = 0.62_f32;
        for &cz in &[-6.26_f32, -5.5, -4.74] {
            for s in 0..segs {
                let u0 = s as f32 / segs as f32;
                let u1 = (s + 1) as f32 / segs as f32;
                let p0 = Vec3::new(x0 + (x1 - x0) * u0, 7.04 - sag * 4.0 * u0 * (1.0 - u0), cz);
                let p1 = Vec3::new(x0 + (x1 - x0) * u1, 7.04 - sag * 4.0 * u1 * (1.0 - u1), cz);
                let delta = p1 - p0;
                let len = delta.length();
                let mid = (p0 + p1) * 0.5;
                let rot = Quat::from_rotation_arc(Vec3::Y, delta.normalize());
                commands.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.022, len + 0.02))),
                    MeshMaterial3d(cable_mat.clone()),
                    Transform::from_translation(mid).with_rotation(rot),
                ));
            }
        }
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
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Rectangle::new(4.45, 1.10))),
            MeshMaterial3d(materials.add(board(name))),
            Transform::from_xyz(x, 3.65, z).with_rotation(facing_road(z)),
        ));
    }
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
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default().as_nanos() as u64
    });
    // 8 NPC berjalan di trotoar Utara & Selatan dengan klip Walk asli!
    let walk_defs: &[(&str, &str, f32, f32, f32)] = &[
        ("man_casual2", "models/kota/npc_man_casual2.glb", -6.3, 1.45, 1.0),
        ("woman_casual", "models/kota/npc_woman_casual.glb", -6.9, 1.30, -1.0),
        ("man_worker", "models/kota/npc_man_worker.glb", 6.3, 1.55, 1.0),
        ("woman_worker", "models/kota/npc_woman_worker.glb", 6.8, 1.35, -1.0),
        ("man_suit", "models/kota/npc_man_suit.glb", -6.1, 1.50, -1.0),
        ("man_casual2", "models/kota/npc_man_casual2.glb", 6.1, 1.40, 1.0),
        ("woman_casual", "models/kota/npc_woman_casual.glb", -6.5, 1.25, 1.0),
        ("man_worker", "models/kota/npc_man_worker.glb", 6.6, 1.60, -1.0),
    ];
    for (i, &(key, path, z, spd, dir)) in walk_defs.iter().enumerate() {
        let start_x = -39.4 + i as f32 * 10.5;
        let min_tier = if i < 4 {
            1
        } else if i < 6 {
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
                Transform::from_xyz(start_x, ground_height(start_x, z), z).with_rotation(
                    Quat::from_rotation_y(if dir > 0.0 {
                        -std::f32::consts::FRAC_PI_2
                    } else {
                        std::f32::consts::FRAC_PI_2
                    }),
                ),
                Visibility::Visible,
            ))
            .with_children(|r| {
                r.spawn((
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
    }

    // Warga di depan toko, pangkalan angkot dan gerobak.
    let face_shot = std::env::var("INFO_LOKER_DEBUG").as_deref() == Ok("faces");
    let idle_defs: &[(&str, &str, f32, f32, f32, AnimClip)] = &[
        (
            "ibu_hijab",
            "models/kota/npc_ibu_hijab.glb",
            -13.86,
            -8.84,
            if face_shot { 2.85 } else { -1.95 },
            AnimClip::IdleTalk,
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
            "man_suit",
            "models/kota/npc_man_suit.glb",
            16.0,
            -6.9,
            0.0,
            AnimClip::Wave,
        ),
        (
            "woman_worker",
            "models/kota/npc_woman_worker.glb",
            -38.0,
            -6.9,
            0.0,
            AnimClip::Wave,
        ),
        (
            "man_casual2",
            "models/kota/npc_man_casual2.glb",
            -11.9,
            -8.98,
            -1.57,
            AnimClip::Sit,
        ),
        (
            "man_worker",
            "models/kota/npc_man_worker.glb",
            -10.1,
            -8.98,
            1.57,
            AnimClip::Sit,
        ),
        (
            "ibu_hijab",
            "models/kota/npc_ibu_hijab.glb",
            19.4,
            26.2,
            std::f32::consts::PI,
            AnimClip::IdleTalk,
        ),
    ];
    let vendors = crate::district::CARTS
        .iter()
        .enumerate()
        .map(|(i, &(x, z, _))| {
            let (key, path) = CHAR_MODELS[[6, 7, 1, 4][i]];
            let (x, z, yaw) = if i < 2 {
                (x, z + 1.01, 0.)
            } else if z > 0. {
                (x + 1.38, z, std::f32::consts::FRAC_PI_2)
            } else {
                (x - 1.38, z, -std::f32::consts::FRAC_PI_2)
            };
            (key, path, x, z, yaw, AnimClip::IdleTalk)
        });
    for (idx, (key, path, x, z, yaw, clip)) in idle_defs.iter().copied().chain(vendors).enumerate() {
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

#[allow(clippy::too_many_arguments)]
pub fn move_player_angkot_and_camera(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    colliders: Res<WorldColliders>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut sfx: ResMut<SfxQueue>,
    mut contacts: ResMut<Contacts>,
    mut velocity: Local<Vec2>,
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
    if matches!(
        session.phase,
        GamePhase::Jakarta | GamePhase::Sleeping | GamePhase::CharCreator
    ) {
        return;
    }
    session.tick_clock(time.delta_secs());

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
        *velocity = Vec2::ZERO;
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
        if std::env::var_os("INFO_LOKER_CAPTURE").is_none() {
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
                sfx.0.push(SfxKind::Promo);
            } else {
                // Deselerasi mulus: cepat di awal, melambat menjelang berhenti
                let p = (session.roulette_time / total).clamp(0.0, 1.0);
                let step = ((1.0 - (1.0 - p).powi(3)) * 18.0) as usize;
                let shown = (session.roulette_target + step) % crate::state::FATE_CARDS.len();
                session.roulette_shown = shown;
                if shown != prev {
                    sfx.0.push(SfxKind::Click);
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
                sfx.0.push(SfxKind::Click);
            } else if session.can_enter_ambulance() {
                session.driving_ambulans = true;
                contacts.remove(player_id);
                *player_vis = Visibility::Visible;
                anim.set_locomotion(AnimClip::Drive);
                session.toast = "[G] Sirene · [J] Klakson · [F] Turun saat berhenti".into();
                sfx.0.push(SfxKind::Click);
            } else if session.can_enter_angkot() {
                session.driving_angkot = true;
                contacts.remove(player_id);
                *player_vis = Visibility::Visible;
                anim.set_locomotion(AnimClip::Drive);
                session.toast = "Layani 3 halte · [J] Klakson · [F] Turun saat berhenti".into();
                sfx.0.push(SfxKind::Whistle);
            } else {
                session.toast = "Dekati kendaraan yang ditugaskan untuk pekerjaanmu.".into();
            }
        }

        if session.driving_ambulans {
            if keys.just_pressed(KeyCode::KeyG) {
                session.amb_siren = !session.amb_siren;
                if session.amb_siren {
                    sfx.0.push(SfxKind::Siren);
                    session.toast = "Sirene ambulans AKTIF!".into();
                } else {
                    session.toast = "Sirene ambulans dimatikan.".into();
                }
            }
            let (steer, speed) = crate::transit::controls(&session, &keys, dt);
            let (next, yaw, speed) = contacts.drive(
                amb_id,
                session.amb_pos,
                session.amb_yaw,
                speed,
                steer,
                dt,
                &colliders.boxes,
            );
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
            let (steer, speed) = crate::transit::controls(&session, &keys, dt);
            if speed.abs() > session.angkot_speed.abs() {
                session.angkot_fuel = (session.angkot_fuel - dt * 0.65).max(0.);
            }
            let (next, yaw, speed) = contacts.drive(
                angkot_id,
                session.angkot_pos,
                session.angkot_yaw,
                speed,
                steer,
                dt,
                &colliders.boxes,
            );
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
            let heading = crate::motion::direction(session.player_yaw);
            let facing = heading.dot(intent).max(0.);
            // Plant the leading foot before accelerating out of a tight turn.
            let target = intent * speed * (0.22 + 0.78 * facing);
            if intent != Vec2::ZERO {
                session.player_yaw = follow(session.player_yaw, angle(intent), 10.5, dt);
            }
            *velocity = velocity.lerp(
                target,
                1. - (-dt * if target == Vec2::ZERO { 14. } else { 8.8 }).exp(),
            );
            if velocity.length() < 0.035 {
                *velocity = Vec2::ZERO;
            }
            let old = session.player_pos;
            session.wrong_way = false;
            let p = contacts.walk(player_id, old, *velocity * dt, &colliders.boxes);
            let actual = (p - old) / dt.max(0.0001);
            anim.stride_filtered(actual.length(), dt);
            if actual.length_squared() > 0.02 && intent.dot(actual.normalize_or_zero()) > 0.25 {
                session.player_yaw = follow(session.player_yaw, angle(actual), 3., dt);
            }
            player_tf.rotation = Quat::from_rotation_y(session.player_yaw);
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
            player_tf.translation + Vec3::new(0.0, 1.38, 0.0)
        };
        let dist = if session.driving_angkot || session.driving_ambulans {
            cam.distance.max(9.2)
        } else {
            cam.distance
        };
        let offset = Vec3::new(
            cam.yaw.sin() * cam.pitch.cos() * dist,
            cam.pitch.sin() * dist + 0.45,
            cam.yaw.cos() * cam.pitch.cos() * dist,
        );
        // Continuous slab intersection prevents 15 cm camera steps at walls.
        let limit = crate::motion::camera_limit(focus_pos, offset, CAM_RADIUS, &colliders.boxes);
        let requested = limit * offset.length();
        if cam.arm <= 0. || requested < cam.arm {
            cam.arm = requested;
        } else {
            cam.arm += (requested - cam.arm) * (1. - (-6. * dt).exp());
        }
        let previous = cam.focus_y.unwrap_or(focus_pos.y);
        focus_pos.y = previous + (focus_pos.y - previous) * (1. - (-14. * dt).exp());
        cam.focus_y = Some(focus_pos.y);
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
        "Kos Putra (Tidur & Gajian)".into(),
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

/// Sistem gameplay nyata Tukang Parkir + lalu lintas jalan + NPC trotoar + beacon misi!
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
        (&mut CharAnimState, &mut Transform, &mut NpcActivity),
        (
            Without<AmbientTraffic>,
            Without<SidewalkNpc>,
            Without<ObjectiveBeacon>,
            Without<ParkableMotor>,
        ),
    >,
    mut spatial_audio: ResMut<crate::sfx::SpatialAudioState>,
    mut spatial_sfx: ResMut<crate::sfx::SpatialSfxQueue>,
    mut step_timer: Local<f32>,
    mut npc_step_timer: Local<f32>,
    mut prev_player_pos: Local<Option<Vec2>>,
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
    let mut nearest_car_d = 999.0_f32;
    let mut nearest_car_spd = 0.0_f32;
    let mut nearest_motor_d = 999.0_f32;
    let mut nearest_motor_spd = 0.0_f32;
    let mut nearest_crowd_d = 999.0_f32;
    let mut nearest_walker_d = 999.0_f32;
    let pp = session.player_pos;
    // Keramaian organik di Warung Bu Sari, Kopdus, dan gerobak pasar
    for spot in [WARUNG_POS, KOPDUS_POS, Vec2::new(32.16, 22.05), Vec2::new(11.48, 21.6)] {
        nearest_crowd_d = nearest_crowd_d.min(pp.distance(spot));
    }
    for (m, tf) in &parked {
        let d = pp.distance(tf.translation.xz());
        let moving = matches!(m.state, ParkState::Arriving | ParkState::MovingIn | ParkState::Leaving | ParkState::WaitingToExit);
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

    for (id, mut tf, mut tr, hidden) in &mut traffic_q {
        if hidden.is_some_and(|h| h.0) {
            continue;
        }
        tr.horn_cd = (tr.horn_cd - dt).max(0.0);
        let yaw = -tr.speed.signum() * std::f32::consts::FRAC_PI_2;
        let p = tf.translation.xz();
        let d_player = p.distance(pp);
        if d_player < nearest_car_d {
            nearest_car_d = d_player;
            nearest_car_spd = tr.velocity.abs();
        }
        let mut target = tr.speed;
        for gap in [0.28, 0.82, 1.58, 2.51, 3.65] {
            if !contacts.clear(
                id,
                Body::Van,
                p + Vec2::X * (gap * tr.speed.signum()),
                yaw,
                boxes,
            ) {
                target = tr.speed.signum() * (gap - 0.28) * 1.8;
                break;
            }
        }
        // Klakson kontekstual jika PEMAIN sendiri menghalangi jalur kendaraan!
        let ahead = (pp.x - p.x) * tr.speed.signum();
        let same_lane = (pp.y - p.y).abs() < 2.25;
        if session.phase == GamePhase::Playing
            && (0.5..=9.2).contains(&ahead)
            && same_lane
            && target.abs() < tr.speed.abs() * 0.65
            && tr.horn_cd <= 0.0
        {
            tr.horn_cd = 3.4 + ((t * 1.9 + p.x).sin().abs() * 2.2);
            let gain = crate::sfx::spatial_gain(d_player, 5.0, 46.0);
            if gain > 0.02 {
                spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: crate::sfx::SfxKind::Horn,
                    gain,
                });
            }
        }
        // Leave the crossover free for a van performing a U-turn.
        if turning && driver.x.signum() == p.x.signum() {
            let gap = (p.x.abs() - crate::transit::TURN_X) * -tr.speed.signum() * driver.x.signum();
            if gap > 6. {
                target = tr.speed.signum() * target.abs().min(((gap - 9.) * 1.8).max(0.));
            }
        }
        let yield_lane = merge && tr.speed < 0. && p.x >= crate::parking::YIELD_X;
        if yield_lane {
            target = target.max(-(p.x - crate::parking::YIELD_X) * 1.9);
        }
        tr.velocity += (target - tr.velocity).clamp(-7.5 * dt, 7.5 * dt);
        let mut x = tf.translation.x + tr.velocity * dt;
        if yield_lane {
            x = x.max(crate::parking::YIELD_X);
        }
        if x > tr.max_x {
            x = tr.min_x
        } else if x < tr.min_x {
            x = tr.max_x
        }
        let z = if transport {
            -tr.speed.signum() * 1.30
        } else {
            tr.z_lane
        };
        let next = Vec2::new(x, z);
        if contacts.clear(id, Body::Van, next, yaw, boxes) {
            *tf = Body::Van.pose(next, yaw);
            contacts.place(id, Body::Van, next, yaw);
        } else {
            tr.velocity = 0.;
        }
    }
    let rain = matches!(session.weather, crate::state::Weather::Rain | crate::state::Weather::Storm);
    let neighbors: Vec<_> = act_q.iter().map(|(_,tf,_)| tf.translation.xz())
        .chain((!session.driving_angkot && !session.driving_ambulans).then_some(pp))
        .collect();
    let listener = |p: Vec2| neighbors.iter().copied().filter(|q| {
        let d = p.distance_squared(*q);
        d > 0.55 && d < 7.0 && (q.y - p.y).abs() < 2.5
    }).min_by(|a,b| a.distance_squared(p).total_cmp(&b.distance_squared(p)));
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
        // Look into shops occasionally, never pause on the zebra crossing
        // or in the apron shared with reversing vehicles.
        n.stroll_timer -= dt;
        if n.stroll_timer <= 0. && p.x.abs() > 11. && !(p.y > 0. && (8.0..36.0).contains(&p.x)) {
            let dir = n.dir;
            let (next, pause) = n.routine.choose(p, dir, listener(p), rain);
            n.pause = pause;
            n.stroll_timer = next + pause;
        }
        n.pause = (n.pause - dt).max(0.);
        let pace = n.speed * n.routine.pace;
        let step = pace * dt;
        let lane = n.z_walk.signum() * 6.55 - n.dir * 0.49 + n.routine.offset;
        let goal = Vec2::new(p.x + n.dir * 3.7, lane);
        let heading = if n.pause > 0. {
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
        if n.pause > 0. {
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
            nearest_walker_d = nearest_walker_d.min(pp.distance(q));
        }
        if n.pause > 0. && n.velocity.length() < 0.15 {
            anim.set_locomotion(n.routine.gesture);
            anim.pace = n.routine.pace;
        } else {
            anim.stride_filtered(dist / dt.max(0.0001), dt);
        }
        let y = step_height(tf.translation.y, q, dt);
        tf.translation = Vec3::new(q.x, y, q.y);
        contacts.place(id, Body::Person, q, 0.);
    }

    // Aktivitas alami NPC diam / pedagang / duduk (bergantian Idle/IdleTalk/Interact/Wave + lirikan halus!)
    for (mut anim, mut tf, mut act) in &mut act_q {
        let p = tf.translation.xz();
        let d = pp.distance(p);
        act.timer -= dt;
        act.talk_cd = (act.talk_cd - dt).max(0.0);
        if act.seated {
            // NPC duduk tetap duduk santai sambil menoleh halus mengikuti suasana warung
            let sway = (t * 0.55 + act.seed).sin() * 0.18;
            let want_yaw = act.base_yaw + sway;
            tf.rotation = tf
                .rotation
                .slerp(Quat::from_rotation_y(want_yaw), 1.0 - (-2.5 * dt).exp());
            continue;
        }
        if anim.one_shot_timer <= 0.0 && act.timer <= 0.0 {
            act.focus = listener(p).filter(|_| act.rng.chance(0.59));
            if act.focus.is_some() {
                anim.set_locomotion(AnimClip::IdleTalk);
                act.timer = 2.3 + 2.1 * act.rng.f32();
            } else if act.rng.chance(0.18) {
                anim.play_one_shot(AnimClip::Interact, 1.93);
                act.timer = 1.96;
            } else {
                anim.set_locomotion(AnimClip::Idle);
                act.timer = 2.5 + act.rng.f32() * 5.6;
            }
            anim.pace = 0.85 + 0.24 * act.rng.f32();
        }
        if anim.desired == AnimClip::IdleTalk {
            nearest_crowd_d = nearest_crowd_d.min(d);
            if session.phase == GamePhase::Playing && d < 6.5 && act.talk_cd <= 0.0 {
                act.talk_cd = 6.5 + (act.seed.sin().abs() * 5.0);
                spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: if d < 3.6 {
                        crate::sfx::SfxKind::VoiceGreet
                    } else {
                        crate::sfx::SfxKind::VoiceChatter
                    },
                    gain: crate::sfx::spatial_gain(d, 2.8, 12.0) * 0.55,
                });
            }
        }
        // Menoleh halus ke arah pemain saat dekat atau mengedarkan pandangan ke jalanan
        let want_yaw = if let Some(q) = act.focus {
            angle(q - p)
        } else {
            act.base_yaw + (t * 0.42 + act.seed).sin() * 0.30
        };
        tf.rotation = tf
            .rotation
            .slerp(Quat::from_rotation_y(want_yaw), 1.0 - (-2.8 * dt).exp());
    }

    // Pembaruan audio spasial (knalpot motor/mobil, keramaian warga, langkah kaki berdasar permukaan & jarak)
    spatial_audio.nearest_motor_dist = nearest_motor_d;
    spatial_audio.nearest_motor_speed = nearest_motor_spd;
    spatial_audio.nearest_car_dist = nearest_car_d;
    spatial_audio.nearest_car_speed = nearest_car_spd;
    spatial_audio.nearest_crowd_dist = nearest_crowd_d;
    spatial_audio.nearest_walker_dist = nearest_walker_d;
    spatial_audio.player_driving_motor = false;
    spatial_audio.player_driving_car = session.driving_angkot || session.driving_ambulans;
    spatial_audio.player_vehicle_speed = if session.driving_ambulans {
        session.amb_speed
    } else {
        session.angkot_speed
    };

    if session.phase == GamePhase::Playing && !spatial_audio.player_driving_car {
        let prev = prev_player_pos.unwrap_or(pp);
        let spd = pp.distance(prev) / dt.max(0.0001);
        *prev_player_pos = Some(pp);
        if spd > 0.45 && spd < 14.0 {
            *step_timer -= dt * (spd / 1.55).clamp(0.65, 2.45);
            if *step_timer <= 0.0 {
                *step_timer = 0.50;
                let surf = crate::sfx::surface_at(pp.x, pp.y, false);
                let kind = match surf {
                    crate::sfx::SurfaceKind::Asphalt => crate::sfx::SfxKind::StepAsphalt,
                    crate::sfx::SurfaceKind::Paving => crate::sfx::SfxKind::StepPaving,
                    crate::sfx::SurfaceKind::Grass => crate::sfx::SfxKind::StepGrass,
                    crate::sfx::SurfaceKind::Wood => crate::sfx::SfxKind::StepWood,
                };
                spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind,
                    gain: (0.28 + spd * 0.08).clamp(0.26, 0.72),
                });
            }
        } else {
            *step_timer = (*step_timer).min(0.18);
        }
        // Langkah kaki lembut pejalan kaki NPC terdekat sesuai jarak
        if nearest_walker_d < 14.0 {
            *npc_step_timer -= dt;
            if *npc_step_timer <= 0.0 {
                *npc_step_timer = 0.54;
                spatial_sfx.0.push(crate::sfx::SpatialSfx {
                    kind: crate::sfx::SfxKind::StepPaving,
                    gain: crate::sfx::spatial_gain(nearest_walker_d, 2.4, 14.0) * 0.30,
                });
            }
        }
    } else {
        *prev_player_pos = Some(pp);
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
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut fill: Query<&mut DirectionalLight, (With<SkyFill>, Without<SunLight>)>,
    mut cam_q: Query<(&mut DistanceFog, &mut ColorGrading), With<Camera3d>>,
    mut lamps_q: Query<&mut PointLight, With<NightLampLight>>,
    mut stop_markers_q: Query<(&AngkotStopMarker, &mut Visibility)>,
) {
    let h = session.clock_h.rem_euclid(24.0);
    let dprof = session.active_district.profile();
    let weather = session.weather;
    let flash = session.lightning_flash;
    // Interpolasi halus: pagi tropis cerah -> siang -> SENJA MACET hangat-magenta -> malam lampu jalan.
    let (sky, sun_col, sun_lux, amb_lux, lamp_mult) = if h < 12.0 {
        let t = ((h - 6.0) / 6.0).clamp(0.0, 1.0);
        (
            lerp_color([0.66, 0.78, 0.90], [0.46, 0.70, 0.92], t),
            lerp_color([1.0, 0.86, 0.68], [1.0, 0.96, 0.86], t),
            18_000.0 + 4_500.0 * t,
            580.0 + 140.0 * t,
            0.0,
        )
    } else if h < 17.5 {
        let t = ((h - 12.0) / 5.5).clamp(0.0, 1.0);
        (
            lerp_color([0.46, 0.70, 0.92], [0.84, 0.52, 0.38], t),
            lerp_color([1.0, 0.96, 0.86], [1.0, 0.62, 0.30], t),
            22_500.0 - 11_000.0 * t,
            720.0 - 300.0 * t,
            0.35 * t.powi(5),
        )
    } else if h < 20.0 {
        let t = ((h - 17.5) / 2.5).clamp(0.0, 1.0);
        (
            lerp_color([0.84, 0.52, 0.38], [0.09, 0.13, 0.24], t),
            lerp_color([1.0, 0.62, 0.30], [0.50, 0.60, 0.86], t),
            11_500.0 - 10_200.0 * t,
            420.0 - 180.0 * t,
            0.65 + 2.15 * t,
        )
    } else {
        (
            Color::srgb(0.09, 0.13, 0.24),
            Color::srgb(0.50, 0.60, 0.86),
            1_300.0,
            240.0,
            2.8,
        )
    };
    let base_s = sky.to_srgba();
    let mut sky = lerp_color(
        [base_s.red, base_s.green, base_s.blue],
        dprof.sky_tint,
        dprof.sky_mix,
    );
    let (weather_dim, weather_fog_scale, weather_wet_add, weather_temp, weather_sat) = match weather
    {
        crate::state::Weather::Clear => (1.0_f32, 1.0_f32, 0.0_f32, 0.006_f32, 1.05_f32),
        crate::state::Weather::Overcast => (0.82, 0.84, 0.15, -0.008, 0.96),
        crate::state::Weather::Rain => (0.68, 0.70, 0.55, -0.018, 0.92),
        crate::state::Weather::Storm => (0.48, 0.58, 0.75, -0.026, 0.86),
    };
    let s2 = sky.to_srgba();
    sky = Color::srgb(
        (s2.red * weather_dim + flash * 0.55).clamp(0.0, 1.0),
        (s2.green * weather_dim + flash * 0.58).clamp(0.0, 1.0),
        (s2.blue * (weather_dim * 1.06) + flash * 0.72).clamp(0.0, 1.0),
    );
    let lamp_boost = (if session.active_district == crate::state::DistrictId::ArteriMedikaJaya {
        1.45
    } else {
        1.0
    }) * if matches!(
        weather,
        crate::state::Weather::Rain | crate::state::Weather::Storm
    ) {
        1.4
    } else {
        1.0
    };
    let wet = (dprof.road_wetness + weather_wet_add).clamp(0.0, 1.0);
    clear.0 = sky;
    ambient.brightness = amb_lux * weather_dim + flash * 900.0;
    if let Ok(mut light) = fill.single_mut() {
        light.illuminance = (sun_lux * 0.115) * weather_dim;
    }
    if let Some(sm) = sky_mat
        && let Some(mut mat) = skies.get_mut(&sm.0)
    {
        mat.horizon = sky.to_linear();
        let daylight = ((19.8-h)/2.3).clamp(0.,1.) * ((h-5.2)/1.4).clamp(0.,1.);
        mat.climate = Vec4::new(time.elapsed_secs(), (1.-weather_dim)*1.8, daylight,
            (h-5.8)*std::f32::consts::PI/12.5);
    }
    if let Some(am) = asphalt_mat
        && let Some(mut mat) = materials.get_mut(&am.0)
    {
        mat.reflectance = 0.36 + 0.54 * wet;
        mat.perceptual_roughness = 1.0 - 0.22 * wet;
    }
    if let Ok((mut sun, mut tf)) = sun_q.single_mut() {
        // The sky dome no longer masks the sun. Keep detail in white roofs and skin.
        sun.illuminance = sun_lux * weather_dim * 0.74 + flash * 28_000.0;
        sun.color = if flash > 0.1 {
            Color::srgb(0.86, 0.92, 1.0)
        } else {
            sun_col
        };
        let angle = ((h - 4.0) / 16.0).clamp(0.22, 0.80) * std::f32::consts::PI;
        tf.translation = Vec3::new(angle.cos() * 44.0, (angle.sin() * 58.0).max(28.0), 38.0);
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
    if let Ok((mut fog, mut grading)) = cam_q.single_mut() {
        fog.color = sky;
        fog.falloff = FogFalloff::Linear {
            start: (dprof.fog_start * weather_fog_scale).max(16.0),
            end: (dprof.fog_end * weather_fog_scale).max(78.0),
        };
        let dusk_warm = if (16.2..19.0).contains(&h) {
            0.024
        } else if h >= 19.0 || h < 6.0 {
            -0.016
        } else {
            0.004
        };
        grading.global.temperature = dusk_warm + weather_temp;
        grading.global.post_saturation = weather_sat;
        grading.global.exposure = if weather == crate::state::Weather::Storm {
            -0.06 + flash * 0.45
        } else {
            0.06
        };
        grading.shadows.saturation = 1.04;
        grading.highlights.gain = if (16.2..19.0).contains(&h) {
            1.04
        } else {
            1.02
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
