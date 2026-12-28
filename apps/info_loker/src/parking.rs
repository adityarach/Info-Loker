//! One continuous trip per bay. Distances on the road are in metres.
//! The customer stays linked to the same vehicle throughout a visit.
use crate::{
    anims::{AnimClip, CharAnimState},
    district::{PARKING_BAYS, ground_height},
    motion::{Body, Contacts, angle},
    state::{GamePhase, GameSession, ParkQuoteKind, Weather},
    world_view::{ParkState, ParkableMotor, WorldColliders},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// Skenario kedatangan pengunjung KOPDUS yang menyerupai kondisi nyata di Indonesia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ParkScenario {
    /// Mayoritas minimarket Indonesia: bayar tunai langsung saat keluar.
    #[default]
    PayOnExit,
    /// Bayar di depan saat masuk ("nih duluan ya Bang").
    PayOnArrive,
    /// Mampir kilat (beli rokok/minum/ATM), durasi singkat & kadang gratis.
    QuickErrand,
    /// Belanja bulanan / bawaan banyak (lebih sering mobil), durasi lama & tip lebih.
    BigShop,
    /// Receh habis / uang besar: bayar separuh atau izin nyusul besok tanpa denda.
    NoSmallChange,
    /// Pengendara mandiri: langsung masuk bay sendiri, tapi tetap bisa dibantu keluar.
    SelfParkStubborn,
}

impl ParkScenario {
    pub fn roll(game: &mut GameSession, is_car: bool) -> Self {
        let r = game.rng.next_u64() % 100;
        if is_car {
            match r {
                0..=39 => Self::PayOnExit,
                40..=54 => Self::PayOnArrive,
                55..=84 => Self::BigShop,
                85..=91 => Self::NoSmallChange,
                92..=96 => Self::QuickErrand,
                _ => Self::SelfParkStubborn,
            }
        } else {
            match r {
                0..=45 => Self::PayOnExit,
                46..=63 => Self::PayOnArrive,
                64..=77 => Self::QuickErrand,
                78..=85 => Self::BigShop,
                86..=93 => Self::NoSmallChange,
                _ => Self::SelfParkStubborn,
            }
        }
    }

    pub fn entry_tag(self) -> &'static str {
        match self {
            Self::PayOnArrive => "bayar depan",
            Self::QuickErrand => "mampir kilat",
            Self::BigShop => "belanja banyak",
            Self::PayOnExit | Self::NoSmallChange | Self::SelfParkStubborn => "bayar keluar",
        }
    }
}

pub fn roll_patience(game: &mut GameSession, scenario: ParkScenario, is_car: bool) -> f32 {
    let base = match scenario {
        ParkScenario::QuickErrand => 28.0 + (game.rng.next_u64() % 15) as f32,
        ParkScenario::BigShop => 54.0 + (game.rng.next_u64() % 23) as f32,
        _ => 38.0 + (game.rng.next_u64() % 27) as f32,
    };
    if is_car { base + 5.0 } else { base }
}

pub fn shopping_duration(game: &mut GameSession, scenario: ParkScenario, is_car: bool) -> f32 {
    let rain_mul = match game.weather {
        Weather::Rain | Weather::Storm => 1.25,
        _ => 1.0,
    };
    let d = match scenario {
        ParkScenario::QuickErrand => 7.0 + (game.rng.next_u64() % 10) as f32,
        ParkScenario::BigShop => {
            if is_car {
                48.0 + (game.rng.next_u64() % 40) as f32
            } else {
                36.0 + (game.rng.next_u64() % 30) as f32
            }
        }
        _ => {
            if is_car {
                24.0 + (game.rng.next_u64() % 28) as f32
            } else {
                16.0 + (game.rng.next_u64() % 24) as f32
            }
        }
    };
    d * rain_mul
}

/// Jeda antar kedatangan kendaraan mengikuti jam ramai/sepi KOPDUS & cuaca.
pub fn next_arrival_delay(game: &mut GameSession, is_car: bool) -> f32 {
    let h = game.clock_h.rem_euclid(24.0);
    let (lo, span) = if (16.5..20.5).contains(&h) {
        (1.5, 8.0) // Jam pulang kerja: ramai!
    } else if (11.5..14.0).contains(&h) {
        (4.0, 11.0) // Jam makan siang: lumayan ramai
    } else if (6.0..10.5).contains(&h) {
        (7.0, 16.0) // Pagi: santai
    } else if (21.0..24.0).contains(&h) || h < 6.0 {
        (13.0, 20.0) // Malam: sepi tapi tetap ada mampir
    } else {
        (5.5, 13.0) // Siang-sore normal
    };
    let weather_mul = match (game.weather, is_car) {
        (Weather::Rain | Weather::Storm, false) => 1.45,
        (Weather::Rain | Weather::Storm, true) => 0.90,
        _ => 1.0,
    };
    (lo + (game.rng.next_u64() % (span as u64).max(1)) as f32) * weather_mul
}

pub const LANE: f32 = 2.25;
/// Kursi pengemudi RHD untuk mobil kompak/hatchback (tinggi kepala <= 1.51m di bawah plafon 1.58m, sepatu di atas lantai 0.19m).
pub const CAR_SEAT: Vec3 = Vec3::new(0.40, 0.10, -0.24);
/// Kursi pengemudi RHD untuk SUV / MPV tinggi (Jeep Wrangler, Alphard, Denza D9).
pub const SUV_SEAT: Vec3 = Vec3::new(0.42, 0.20, -0.22);
pub const VAN_SEAT: Vec3 = Vec3::new(0.43, 0.31, -1.06);

pub fn car_seat_for_variant(variant_idx: usize) -> Vec3 {
    if variant_idx % 6 >= 3 {
        SUV_SEAT
    } else {
        CAR_SEAT
    }
}
pub const BIKE_SEAT: Vec3 = Vec3::new(0.0, 0.388, 0.195);
const R: f32 = 4.65;
const STOP: f32 = 11.4;
const TURN: f32 = R * FRAC_PI_2;
const WAIT: f32 = TURN + STOP - LANE - R;
const REVERSE: f32 = 3.25;
const BACK_Z: f32 = 9.;
const MERGE_Z: f32 = BACK_Z - REVERSE;
const EXIT_TURN: f32 = REVERSE * FRAC_PI_2;
const FAR: f32 = 205.;
pub const YIELD_X: f32 = 40.;
pub fn merging(m: &ParkableMotor, tf: &Transform) -> bool {
    m.state == ParkState::Leaving && m.trip.distance > 0. && tf.translation.z > LANE + 0.05
}

pub fn start_distance(i: usize) -> f32 {
    PARKING_BAYS[i].0.x + R - [40., 107., 138., 178., 78., 201.][i]
}

pub fn arrival(x: f32, s: f32) -> (Vec2, f32) {
    if s < 0. {
        return (Vec2::new(x + R - s, LANE), FRAC_PI_2);
    }
    let a = (s / R).min(FRAC_PI_2);
    (
        Vec2::new(
            x + R * (1. - a.sin()),
            LANE + R * (1. - a.cos()) + (s - TURN).max(0.),
        ),
        FRAC_PI_2 + a,
    )
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn departure(bay: Vec2, s: f32) -> (Vec2, f32) {
    let d = s - (bay.y - BACK_Z);
    if d < 0. {
        return (bay - Vec2::Y * s, PI);
    }
    if d < EXIT_TURN {
        let a = d / REVERSE;
        return (
            Vec2::new(bay.x + REVERSE * (1. - a.cos()), BACK_Z - REVERSE * a.sin()),
            PI - a,
        );
    }
    // After reversing, change gear and merge in the direction of traffic.
    let forward = d - EXIT_TURN;
    let t = (forward / 11.).min(1.);
    let slope = (MERGE_Z - LANE) * 6. * t * (1. - t) / 11.;
    (
        Vec2::new(
            bay.x + REVERSE - forward,
            MERGE_Z + (LANE - MERGE_Z) * ease(t),
        ),
        FRAC_PI_2 - slope.atan(),
    )
}

#[derive(Component, Default)]
pub struct Customer {
    detour: crate::steering::Detour,
    pub on_foot: bool,
    pub doorstep: Option<Vec2>,
    pub velocity: Vec2,
}

#[derive(Component)]
pub struct Helmet;

#[derive(PartialEq, Debug, Clone, Copy)]
enum Visit {
    Riding,
    Dismount,
    WalkingIn,
    Shopping,
    WalkingOut,
    Boarding,
}

pub struct Trip {
    pub customer: Entity,
    distance: f32,
    speed: f32,
    change_gear: f32,
    visit: Visit,
    progress: f32,
    waypoint: usize,
}

impl Trip {
    pub fn start(i: usize, customer: Entity) -> Self {
        Self {
            customer,
            distance: start_distance(i),
            speed: 7.4,
            change_gear: 0.,
            visit: Visit::Riding,
            progress: 0.,
            waypoint: 0,
        }
    }
    pub fn new(i: usize, customer: Entity, state: ParkState) -> Self {
        let mut trip = Self::start(i, customer);
        if state != ParkState::Arriving {
            trip.distance = if matches!(state, ParkState::WaitingToPark | ParkState::MovingIn) {
                WAIT
            } else {
                0.
            };
            trip.speed = 0.;
        }
        if state == ParkState::Parked {
            trip.visit = Visit::Shopping;
            trip.progress = 1.;
        }
        trip
    }
    fn door(&self) -> f32 {
        ease(self.progress * 4.) * ease((1. - self.progress) * 4.)
    }
}

fn wait(m: &mut ParkableMotor, game: &mut GameSession, dt: f32) {
    // Jika pemain sedang bukan tukang parkir, kendaraan KOPDUS parkir sendiri tanpa marah/denda!
    if !game.is_parking_job()
        || (game.parked_today >= 3
            && !game.overtime()
            && (game.extra_route
                || game.extra_paid
                || game.player_pos.distance(crate::district::PARKING_DUTY_POS) > 13.))
    {
        m.timer += dt;
        if m.timer < 1.8 {
            return;
        }
        m.timer = 0.;
        m.angry = false;
        m.speech.clear();
        m.speech_timer = 0.;
        if m.state == ParkState::WaitingToPark {
            m.state = ParkState::MovingIn;
        } else {
            m.state = ParkState::Leaving;
        }
        return;
    }
    // Give a new attendant time to learn the route. Start the queue clock on arrival.
    if !game.parking_started && game.parked_today == 0 {
        return;
    }
    // Pengendara cuek/mandiri: langsung masuk sendiri dengan sopan (bukan marah!), tetap bisa dibantu keluar.
    if m.state == ParkState::WaitingToPark && m.scenario == ParkScenario::SelfParkStubborn {
        m.timer += dt;
        if m.timer < 2.4 {
            return;
        }
        m.timer = 0.;
        m.state = ParkState::MovingIn;
        m.speech = "Nggak apa Bang, saya masuk sendiri ya.".into();
        m.speech_timer = 4.2;
        m.angry = false;
        return;
    }
    let entering = m.state == ParkState::WaitingToPark;
    if m.skipped_attendant {
        m.timer += dt;
        if m.timer < 2.2 {
            return;
        }
    } else {
        m.countdown = (m.countdown - dt).max(0.);
        if m.countdown > 0. {
            return;
        }
    }
    let q = game.random_park_quote(
        if entering {
            ParkQuoteKind::AngryArrive
        } else {
            ParkQuoteKind::AngryExit
        },
        m.is_car,
    );
    m.speech = q.into();
    m.speech_timer = 7.5;
    m.angry = true;
    m.timer = 0.;
    if entering {
        m.skipped_attendant = true;
        m.state = ParkState::MovingIn;
        if game.is_parking_job() {
            game.toast = format!("“{q}” (tidak dibayar nanti)");
        }
    } else {
        m.state = ParkState::Leaving;
        if !m.skipped_attendant && game.is_parking_job() {
            game.record_parking_complaint_quote(q, m.is_car);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn drive(
    id: Entity,
    tf: &mut Transform,
    m: &mut ParkableMotor,
    vis: &mut Visibility,
    dt: f32,
    game: &mut GameSession,
    contacts: &mut Contacts,
    world: &WorldColliders,
    yield_lane: bool,
    ew_sig: crate::world_view::SignalAspect,
) {
    let body = if m.is_car { Body::Van } else { Body::Bike };
    let bay = m.target_pos;
    let leaving = m.state == ParkState::Leaving;
    let route = |d| {
        if leaving {
            departure(bay, d)
        } else {
            arrival(bay.x, d)
        }
    };
    let trip = &mut m.trip;
    if m.timer > 0. {
        m.timer = (m.timer - dt).max(0.);
        if m.timer > 0. {
            return;
        }
        let (p, yaw) = route(trip.distance);
        if !contacts.clear(id, body, p, yaw, &world.boxes) {
            m.timer = 0.2;
            return;
        }
        *tf = body.pose(p, yaw);
        *vis = Visibility::Inherited;
        contacts.place(id, body, p, yaw);
    }
    if trip.change_gear > 0. {
        trip.change_gear -= dt;
        return;
    }
    let shift = bay.y - BACK_Z + EXIT_TURN;
    let s = trip.distance;
    let (goal, limit) = match m.state {
        ParkState::Arriving => (WAIT, (2.75 + (-s).max(0.) * 0.42).min(7.4)),
        ParkState::MovingIn => (WAIT + bay.y - STOP, 1.65),
        _ if s < shift => (shift, 1.65),
        _ => (
            shift + bay.x + REVERSE + FAR,
            (2.9 + (s - shift) * 0.32).min(7.8),
        ),
    };
    let line = bay.x + R - YIELD_X;
    let yielding = yield_lane && m.state == ParkState::Arriving && s <= line;
    let goal = if yielding { line } else { goal };
    let clear = |d: f32| {
        let (p, yaw) = route(d);
        contacts.clear(id, body, p, yaw, &world.boxes)
    };
    let mut safe = limit.min((3.8 * (goal - s)).max(0.).sqrt());
    // Kendaraan keluar KOPDUS menuju Barat (-X) patuh lampu merah APILL di garis berhenti x = +9.8 m!
    if leaving && s > shift && ew_sig != crate::world_view::SignalAspect::Green {
        let cur_x = route(s).0.x;
        let dist_to_stop = cur_x - 9.8;
        let dilemma_clear = ew_sig == crate::world_view::SignalAspect::Yellow
            && dist_to_stop < 4.0
            && trip.speed > 3.6;
        if (0.0..=16.0).contains(&dist_to_stop) && !dilemma_clear {
            safe = safe.min(((dist_to_stop - 0.35).max(0.0) * 1.4).min(limit));
        }
    }
    for look in [0.22, 0.65, 1.35, 2.35, 3.6, 5., 7.] {
        if !clear((s + look).min(goal)) {
            safe = safe.min(((look - 0.22) * 1.26).max(0.));
            break;
        }
    }
    trip.speed += (safe - trip.speed).clamp(-5.5 * dt, 2.35 * dt);
    let travel = (trip.speed * dt).min(goal - s);
    let steps = (travel / 0.12).ceil().max(1.) as usize;
    for i in 1..=steps {
        let d = if i == steps && travel >= goal - s {
            goal
        } else {
            s + travel * i as f32 / steps as f32
        };
        if !clear(d) {
            trip.speed = 0.;
            break;
        }
        trip.distance = d;
    }
    let (p, yaw) = route(trip.distance);
    *tf = body.pose(p, yaw);
    contacts.place(id, body, p, yaw);
    if yielding || trip.distance < goal {
        return;
    }
    trip.speed = 0.;
    match m.state {
        ParkState::Arriving => {
            let p = roll_patience(game, m.scenario, m.is_car);
            m.max_countdown = p;
            m.countdown = p;
            m.timer = 0.;
            m.state = ParkState::WaitingToPark;
        }
        ParkState::MovingIn => {
            trip.visit = Visit::Dismount;
            trip.distance = 0.;
            m.state = ParkState::Parked;
        }
        _ if goal == shift => trip.change_gear = 0.52,
        _ => {
            contacts.remove(id);
            *vis = Visibility::Hidden;
            *tf = m.reset();
            m.scenario = ParkScenario::roll(game, m.is_car);
            m.trip.distance = bay.x + R - FAR;
            m.timer = next_arrival_delay(game, m.is_car);
        }
    }
}

fn footpath(bay: Vec2, car: bool, entering: bool) -> [Vec2; 6] {
    let side = bay
        + if car {
            Vec2::new(-1.62, 0.28)
        } else {
            Vec2::new(-0.99, -0.18)
        };
    let lane = if entering { 21.51 } else { 22.49 };
    let mut path = [
        side,
        Vec2::new(side.x, 17.65),
        Vec2::new(lane, 24.38),
        Vec2::new(lane, 26.44),
        Vec2::new(lane, 28.57),
        Vec2::new(if entering { 19.65 } else { 24.35 }, 28.57),
    ];
    if !entering {
        path.reverse();
    }
    path
}

#[allow(clippy::too_many_arguments)]
fn visit(
    m: &mut ParkableMotor,
    vehicle: &Transform,
    driver: &mut Transform,
    vis: &mut Visibility,
    c: &mut Customer,
    anim: &mut CharAnimState,
    game: &mut GameSession,
    dt: f32,
    contacts: &mut Contacts,
    world: &WorldColliders,
) {
    let pending = m.pending();
    let car = m.is_car;
    let trip = &mut m.trip;
    let id = trip.customer;
    let boxes = &world.boxes;
    let side = footpath(m.target_pos, car, true)[0];
    c.doorstep = None;
    if trip.visit == Visit::Shopping {
        *vis = Visibility::Hidden;
        c.on_foot = false;
        m.timer = (m.timer - dt).max(0.);
        let start = footpath(m.target_pos, car, false)[0];
        if m.timer > 0. || !contacts.clear(id, Body::Person, start, 0., boxes) {
            return;
        }
        driver.translation = Vec3::new(start.x, 0.13, start.y);
        driver.rotation = Quat::from_rotation_y(FRAC_PI_2);
        trip.visit = Visit::WalkingOut;
        trip.waypoint = 1;
    }
    *vis = if pending {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    if matches!(trip.visit, Visit::WalkingIn | Visit::WalkingOut) {
        let entering = trip.visit == Visit::WalkingIn;
        let path = footpath(m.target_pos, car, entering);
        let p = driver.translation.xz();
        let goal = path[trip.waypoint];
        let dist = p.distance(goal);
        let last = trip.waypoint + 1 == path.len();
        let speed = 1.21 + (m.bay_idx % 4) as f32 * 0.085;
        let heading = c.detour.heading(id, p, goal, dt, false, contacts, boxes);
        let pace = if last {
            speed.min(0.16 + dist * 3.)
        } else {
            speed
        };
        c.velocity = c.velocity.lerp(heading * pace, 1. - (-8. * dt).exp());
        let q = contacts.walk(id, p, (c.velocity * dt).clamp_length_max(dist), boxes);
        if q.distance_squared(p) > 1e-8 {
            driver.rotation = driver
                .rotation
                .slerp(Quat::from_rotation_y(angle(q - p)), 1. - (-9. * dt).exp());
        }
        driver.translation = Vec3::new(q.x, ground_height(q.x, q.y), q.y);
        anim.stride_filtered(q.distance(p) / dt.max(0.0001), dt);
        c.on_foot = true;
        contacts.place(id, Body::Person, q, 0.);
        if q.distance(goal) < if last { 0.055 } else { 0.25 } {
            if last {
                c.velocity = Vec2::ZERO;
                if entering {
                    trip.visit = Visit::Shopping;
                    c.on_foot = false;
                    contacts.remove(id);
                    m.timer = shopping_duration(game, m.scenario, car);
                    *vis = Visibility::Hidden;
                } else {
                    trip.visit = Visit::Boarding;
                }
            } else {
                trip.waypoint += 1;
            }
        }
        return;
    }
    let dismount = trip.visit == Visit::Dismount;
    if dismount || trip.visit == Visit::Boarding {
        if contacts.clear(id, Body::Person, side, 0., boxes) {
            let step = dt / if car { 2.15 } else { 1.65 };
            trip.progress = (trip.progress + if dismount { step } else { -step }).clamp(0., 1.);
            c.on_foot = true;
            c.doorstep = Some(side);
            contacts.place(id, Body::Person, side, 0.);
        }
        if trip.progress >= 1. && dismount {
            trip.visit = Visit::WalkingIn;
            trip.waypoint = 1;
        } else if trip.progress <= 0. && !dismount {
            trip.visit = Visit::Riding;
            m.state = ParkState::WaitingToExit;
            let p = roll_patience(game, m.scenario, car);
            m.max_countdown = p;
            m.countdown = p;
            m.timer = 0.;
        }
    }
    if trip.visit == Visit::Riding {
        c.on_foot = false;
        contacts.remove(id);
    }
    let t = trip.progress;
    let ground_y = ground_height(side.x, side.y);
    let side_world = Vec3::new(side.x, ground_y, side.y);
    if car {
        let seated = vehicle.transform_point(CAR_SEAT);
        // Step straight out through the doorway aft of the open door edge, never across the panel.
        let sill = vehicle.transform_point(Vec3::new(1.14, 0.0, 0.10));
        let sill_world = Vec3::new(sill.x, ground_y + 0.12, sill.z);
        let out_to_sill = ease((t - 0.18) / 0.34);
        let step_down = ease((t - 0.50) / 0.44);
        driver.translation = if t < 0.50 {
            let mut p = seated.lerp(sill_world, out_to_sill);
            p.y = seated.y + (ground_y - seated.y) * ease((t - 0.28) / 0.26);
            p
        } else {
            let mut p = sill_world.lerp(side_world, step_down);
            p.y = ground_y;
            p
        };
        let turn = if dismount {
            FRAC_PI_2 * ease((t - 0.16) / 0.32) + 0.45 * (PI * step_down).sin()
        } else {
            PI * ease((t - 0.12) / 0.85)
        };
        driver.rotation = vehicle.rotation * Quat::from_rotation_y(-turn);
        anim.set_locomotion(if t > 0.30 {
            AnimClip::Idle
        } else {
            AnimClip::Drive
        });
    } else {
        let walk = ease((t - 0.22) / 0.55);
        let rise = ease((t - 0.35) / 0.30);
        let seated = vehicle.transform_point(BIKE_SEAT);
        driver.translation = seated.lerp(side_world, walk);
        driver.translation.y = seated.y + (ground_y - seated.y) * rise;
        let turn = if dismount {
            1.28 * (PI * walk).sin()
        } else {
            PI * ease((t - 0.15) / 0.85)
        };
        driver.rotation = vehicle.rotation * Quat::from_rotation_y(-turn);
        anim.set_locomotion(if t > 0.42 {
            AnimClip::Idle
        } else {
            AnimClip::Ride
        });
    }
    anim.pace = 1.;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    time: Res<Time>,
    mut game: ResMut<GameSession>,
    mut contacts: ResMut<Contacts>,
    world: Res<WorldColliders>,
    signal: Option<Res<crate::world_view::TrafficSignal>>,
    traffic: Query<
        (
            &Transform,
            &crate::world_view::AmbientTraffic,
            Option<&crate::world_view::DistrictHidden>,
        ),
        (Without<ParkableMotor>, Without<Customer>),
    >,
    mut motors: Query<(Entity, &mut Transform, &mut ParkableMotor, &mut Visibility)>,
    mut customers: Query<
        (
            &mut Customer,
            &mut Transform,
            &mut Visibility,
            &mut CharAnimState,
        ),
        Without<ParkableMotor>,
    >,
) {
    if game.phase != GamePhase::Playing {
        return;
    }
    let dt = time.delta_secs().min(0.08);
    // A reversing vehicle sweeps across adjacent exits. Reserve the apron
    // through the gear change and release it once the vehicle reaches its lane.
    let mut merging = motors
        .iter()
        .find_map(|(id, tf, m, _)| merging(m, tf).then_some(id));
    let turning = traffic.iter().any(|(tf, tr, hidden)| {
        !hidden.is_some_and(|h| h.0) && tr.speed < 0. && (-1.0..YIELD_X).contains(&tf.translation.x)
    }) || motors.iter().any(|(_, _, m, _)| {
        m.state == ParkState::Arriving && m.trip.distance > m.target_pos.x + R - YIELD_X
    });
    for (id, mut tf, mut m, mut visibility) in &mut motors {
        m.speech_timer = (m.speech_timer - dt).max(0.);
        if m.state == ParkState::Leaving && m.trip.distance == 0. && merging.is_none() && !turning {
            merging = Some(id);
        }
        match m.state {
            ParkState::Leaving if m.trip.distance == 0. && merging != Some(id) => {}
            ParkState::WaitingToPark | ParkState::WaitingToExit => wait(&mut m, &mut game, dt),
            ParkState::Parked => {}
            _ => drive(
                id,
                &mut tf,
                &mut m,
                &mut visibility,
                dt,
                &mut game,
                &mut contacts,
                &world,
                merging.is_some(),
                signal
                    .as_deref()
                    .map_or(crate::world_view::SignalAspect::Green, |s| s.ew_aspect()),
            ),
        }
        if let Ok((mut c, mut driver, mut vis, mut anim)) = customers.get_mut(m.trip.customer) {
            visit(
                &mut m,
                &tf,
                &mut driver,
                &mut vis,
                &mut c,
                &mut anim,
                &mut game,
                dt,
                &mut contacts,
                &world,
            );
        }
    }
}

#[derive(Component)]
pub enum Door {
    Vehicle(Entity),
    Shop(f32),
}

type HelmetFilter = (With<Helmet>, Without<Customer>, Without<Door>);

#[allow(clippy::too_many_arguments)]
pub fn animate_doors(
    game: Res<GameSession>,
    mut commands: Commands,
    time: Res<Time>,
    parents: Query<&ChildOf>,
    motors: Query<&ParkableMotor>,
    names: Query<(Entity, &Name), Added<Name>>,
    walkers: Query<(&Customer, &Transform)>,
    mut doors: Query<(&Door, &mut Transform), Without<Customer>>,
) {
    for (id, name) in &names {
        let door = match name.as_str() {
            "ShopL" => Door::Shop(-1.),
            "ShopR" => Door::Shop(1.),
            "DriverDoor" => {
                let Some(root) = parents.iter_ancestors(id).find(|p| motors.contains(*p)) else {
                    continue;
                };
                Door::Vehicle(root)
            }
            _ => continue,
        };
        commands.entity(id).insert(door);
    }
    if game.phase != GamePhase::Playing {
        return;
    }
    let open = game.player_pos.distance_squared(Vec2::new(22., 27.4)) < 2.1 * 2.1
        || walkers.iter().any(|(c, tf)| {
            c.on_foot && tf.translation.xz().distance_squared(Vec2::new(22., 27.4)) < 2.1 * 2.1
        });
    for (door, mut tf) in &mut doors {
        match door {
            Door::Shop(sign) => {
                let x = if open { sign * 1.24 } else { 0. };
                tf.translation.x += (x - tf.translation.x) * (1. - (-6. * time.delta_secs()).exp());
            }
            Door::Vehicle(id) => {
                if let Ok(m) = motors.get(*id) {
                    tf.rotation = Quat::from_rotation_y(1.22 * m.trip.door());
                }
            }
        }
    }
}
#[derive(Component)]
pub struct HelmetAnchor(Entity);

/// Resolve the socket once when the skinned scene becomes available.
pub fn link_helmets(
    mut commands: Commands,
    parents: Query<&ChildOf>,
    customers: Query<(), With<Customer>>,
    added: Query<(Entity, &Name), Added<Name>>,
) {
    for (id, name) in &added {
        if name.as_str() == "HelmetSocket"
            && let Some(owner) = parents.iter_ancestors(id).find(|e| customers.contains(*e))
        {
            commands.entity(owner).insert(HelmetAnchor(id));
        }
    }
}

fn helmet_pose(anchor: Transform, progress: f32) -> Transform {
    // Socket faces +Z, the visor faces -Z. The GLB origin is on the rim.
    let t = ease((progress - 0.055) / 0.42);
    let rotation = anchor.rotation * Quat::from_rotation_y(PI);
    let head = anchor.translation - rotation * Vec3::Y * 0.142;
    let saddle = Vec3::new(0., 0.785, 0.28);
    let lift = (PI * t).sin();
    Transform {
        translation: head.lerp(saddle, t) + Vec3::new(0.26, 0.36, -0.09) * lift,
        rotation: rotation.slerp(Quat::from_rotation_z(0.12), t),
        scale: Vec3::splat(0.79),
    }
}

pub fn helmets(
    mut commands: Commands,
    transforms: bevy::transform::helper::TransformHelper,
    motors: Query<&ParkableMotor>,
    sockets: Query<&HelmetAnchor>,
    helmets: Query<(Entity, &ChildOf), HelmetFilter>,
) {
    for (id, parent) in &helmets {
        let bike = parent.parent();
        let Ok(m) = motors.get(bike) else { continue };
        let anchor = if m.trip.progress >= 0.475 {
            Transform::IDENTITY
        } else {
            let Some(head) = sockets
                .get(m.trip.customer)
                .ok()
                .and_then(|s| transforms.compute_global_transform(s.0).ok())
            else {
                commands.entity(id).insert(Visibility::Hidden);
                continue;
            };
            let Ok(vehicle) = transforms.compute_global_transform(bike) else {
                continue;
            };
            head.reparented_to(&vehicle)
        };
        commands
            .entity(id)
            .insert((helmet_pose(anchor, m.trip.progress), Visibility::Inherited));
    }
}

#[cfg(test)]
mod district_tests {
    use super::*;
    use crate::{
        district::*,
        motion::{Body, Contacts},
        state::ALL_DISTRICTS,
    };
    #[test]
    fn helmet_tracks_head_and_releases_onto_saddle() {
        for y in [1.36, 1.5, 1.57] {
            let head = Transform::from_xyz(0., y, -0.08).with_rotation(Quat::from_rotation_x(0.2));
            let helmet = helmet_pose(head, 0.);
            let center = helmet.translation + helmet.rotation * Vec3::Y * 0.142;
            assert!(center.distance(head.translation) < 0.001);
            let parked = helmet_pose(head, 1.);
            assert!(parked.translation.distance(Vec3::new(0., 0.785, 0.28)) < 0.001);
        }
    }
    #[test]
    fn entrances_and_exits_clear_district_props() {
        let id = Entity::from_bits(12);
        let map = Contacts::default();
        for district in ALL_DISTRICTS {
            let boxes = crate::district_theme::district_boxes(district);
            for (bay, _, car) in PARKING_BAYS {
                let kind = if car { Body::Van } else { Body::Bike };
                let end = WAIT + bay.y - STOP;
                for i in 0..=500 {
                    let t = i as f32 / 500.;
                    for (p, yaw) in [
                        arrival(bay.x, -45. + t * (end + 45.)),
                        departure(bay, t * 80.),
                    ] {
                        assert!(
                            map.clear(id, kind, p, yaw, &boxes),
                            "{district:?}, bay {bay:?}, blocked at {p:?}"
                        );
                    }
                }
            }
            for p in [
                district.profile().spawn,
                HOME_INTERACT_POS,
                PLAYER_SPAWN_POS,
                REFUEL_POS,
            ]
            .into_iter()
            .chain(ANGKOT_STOPS.into_iter().chain(AMB_CALLS).map(|(p, _)| p))
            {
                assert!(
                    map.clear(id, Body::Person, p, 0., &boxes),
                    "{district:?} blocked at {p:?}"
                );
            }
        }
    }
}
