//! Generator musik latar Indonesia & efek suara (SFX) prosedural murni Rust (WAV PCM 16-bit mono).
//! Bebas hak cipta, tanpa file eksternal: musik pentatonis akustik, peluit parkir, notif HP, klik UI, sirene.

use crate::state::{GamePhase, GameSession};
use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackMode, PlaybackSettings, Volume,
};
use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowMode};
use std::f32::consts::PI;
use std::sync::Arc;

#[derive(Component)]
pub struct BgmTrack;

#[derive(Component)]
pub struct RoadAmbTrack;

#[derive(Component)]
pub struct WindAmbTrack;

#[derive(Component)]
pub struct RainAmbTrack;

#[derive(Component)]
pub struct MotorExhaustTrack;

#[derive(Component)]
pub struct CarExhaustTrack;

#[derive(Component)]
pub struct CrowdAmbTrack;

#[derive(Component)]
pub struct FanHumTrack;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceKind {
    Asphalt,
    Paving,
    Grass,
    Wood,
    Wet,
}

/// Atenuasi jarak realistis (inverse-distance rolloff mulus hingga 0 di `max_dist`).
pub fn spatial_gain(dist: f32, ref_dist: f32, max_dist: f32) -> f32 {
    if dist >= max_dist || max_dist <= ref_dist {
        return 0.0;
    }
    let d = dist.max(0.0);
    let raw = 1.0 / (1.0 + (d / ref_dist.max(0.1)).powf(1.65));
    let tail = ((max_dist - d) / (max_dist - ref_dist).max(0.1)).clamp(0.0, 1.0);
    (raw * tail.powf(0.8)).clamp(0.0, 1.0)
}

/// Jenis permukaan pijakan untuk warna suara langkah kaki (aspal, paving trotoar, rumput, lantai kayu, basah).
#[cfg(test)]
pub fn surface_at(x: f32, z: f32, indoors: bool) -> SurfaceKind {
    surface_at_weather(x, z, indoors, false)
}

pub fn surface_at_weather(x: f32, z: f32, indoors: bool, wet: bool) -> SurfaceKind {
    if indoors {
        return SurfaceKind::Wood;
    }
    use crate::district::{
        APRONS, PARKING_MAX, PARKING_MIN, ROAD_HALF_W, SIDEWALK_OUTER, WARUNG_POS,
    };
    // Panggung / teras kayu Warung Bu Sari
    if (x - WARUNG_POS.x).abs() <= 2.3 && (z - (WARUNG_POS.y + 1.4)).abs() <= 1.5 {
        return SurfaceKind::Wood;
    }
    if z.abs() <= ROAD_HALF_W || x.abs() <= ROAD_HALF_W {
        return if wet {
            SurfaceKind::Wet
        } else {
            SurfaceKind::Asphalt
        };
    }
    if (PARKING_MIN.x..=PARKING_MAX.x).contains(&x) && (PARKING_MIN.y..=PARKING_MAX.y).contains(&z)
    {
        return if wet && ((x * 0.7 + z * 0.5).sin() > 0.35) {
            SurfaceKind::Wet
        } else {
            SurfaceKind::Paving
        };
    }
    if z.abs() <= SIDEWALK_OUTER || x.abs() <= SIDEWALK_OUTER {
        return SurfaceKind::Paving;
    }
    if APRONS
        .iter()
        .any(|&(a, b, w, d)| (x - a).abs() <= w * 0.5 && (z - b).abs() <= d * 0.5)
    {
        return SurfaceKind::Paving;
    }
    SurfaceKind::Grass
}

/// Status audio berbasis jarak & kondisi lingkungan, diperbarui setiap frame oleh `world_view`.
#[derive(Resource, Debug, Clone)]
pub struct SpatialAudioState {
    pub nearest_motor_dist: f32,
    pub nearest_motor_speed: f32,
    pub nearest_car_dist: f32,
    pub nearest_car_speed: f32,
    pub nearest_crowd_dist: f32,
    pub nearest_walker_dist: f32,
    pub player_driving_motor: bool,
    pub player_driving_car: bool,
    pub player_vehicle_speed: f32,
}

impl Default for SpatialAudioState {
    fn default() -> Self {
        Self {
            nearest_motor_dist: 999.0,
            nearest_motor_speed: 0.0,
            nearest_car_dist: 999.0,
            nearest_car_speed: 0.0,
            nearest_crowd_dist: 999.0,
            nearest_walker_dist: 999.0,
            player_driving_motor: false,
            player_driving_car: false,
            player_vehicle_speed: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum SfxKind {
    Click,
    Notif,
    Whistle,
    Cash,
    Scam,
    Promo,
    Siren,
    Electric,
    Ignition,
    Beep,
    Horn,
    HornMotor,
    Thunder,
    StepAsphalt,
    StepPaving,
    StepGrass,
    StepWood,
    StepWet,
    BumpThump,
    VoiceGreet,
    VoiceChatter,
}

#[derive(Clone, Copy, Debug)]
pub struct SpatialSfx {
    pub kind: SfxKind,
    pub gain: f32,
}

#[derive(Resource, Default)]
pub struct SpatialSfxQueue(pub Vec<SpatialSfx>);

#[derive(Resource)]
pub struct SfxBank {
    click: Handle<AudioSource>,
    notif: Handle<AudioSource>,
    whistle: Handle<AudioSource>,
    cash: Handle<AudioSource>,
    scam: Handle<AudioSource>,
    promo: Handle<AudioSource>,
    siren: Handle<AudioSource>,
    electric: Handle<AudioSource>,
    ignition: Handle<AudioSource>,
    beep: Handle<AudioSource>,
    horn: Handle<AudioSource>,
    horn_motor: Handle<AudioSource>,
    thunder: Handle<AudioSource>,
    step_asphalt: [Handle<AudioSource>; 3],
    step_paving: [Handle<AudioSource>; 3],
    step_grass: [Handle<AudioSource>; 3],
    step_wood: [Handle<AudioSource>; 3],
    step_wet: [Handle<AudioSource>; 3],
    bump_thump: Handle<AudioSource>,
    voice_greet: Handle<AudioSource>,
    voice_chatter: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub struct SfxQueue(pub Vec<SfxKind>);

pub fn setup_sfx(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let click = sources.add(AudioSource {
        bytes: Arc::from(synth_tone(&[(660.0, 0.045, 0.16)])),
    });
    let notif = sources.add(AudioSource {
        bytes: Arc::from(synth_tone(&[(880.0, 0.075, 0.18), (1175.0, 0.11, 0.16)])),
    });
    let whistle = sources.add(AudioSource {
        bytes: Arc::from(synth_whistle(0.28)),
    });
    let cash = sources.add(AudioSource {
        bytes: Arc::from(synth_tone(&[
            (784.0, 0.07, 0.16),
            (1046.5, 0.08, 0.16),
            (1318.5, 0.14, 0.18),
        ])),
    });
    let scam = sources.add(AudioSource {
        bytes: Arc::from(synth_tone(&[(260.0, 0.14, 0.22), (180.0, 0.22, 0.24)])),
    });
    let promo = sources.add(AudioSource {
        bytes: Arc::from(synth_tone(&[
            (523.25, 0.09, 0.18),
            (659.25, 0.09, 0.18),
            (783.99, 0.09, 0.18),
            (1046.5, 0.22, 0.20),
        ])),
    });
    let siren = sources.add(AudioSource {
        bytes: Arc::from(synth_siren(0.65)),
    });
    let horn = sources.add(AudioSource {
        bytes: Arc::from(synth_dual_horn(393.0, 494.0, 0.36)),
    });
    let horn_motor = sources.add(AudioSource {
        bytes: Arc::from(synth_dual_horn(540.0, 608.0, 0.16)),
    });
    let beep = sources.add(AudioSource {
        bytes: Arc::from(vehicle_sound(486., 0.21)),
    });
    let ignition = sources.add(AudioSource {
        bytes: Arc::from(vehicle_sound(68., 0.63)),
    });
    let electric = sources.add(AudioSource {
        bytes: Arc::from(vehicle_sound(354., 0.46)),
    });
    let thunder = sources.add(AudioSource {
        bytes: Arc::from(synth_thunder(2.6)),
    });
    let mut make_steps = |surf: SurfaceKind| {
        [0_u32, 1, 2].map(|v| {
            sources.add(AudioSource {
                bytes: Arc::from(synth_footstep(surf, v)),
            })
        })
    };
    let step_asphalt = make_steps(SurfaceKind::Asphalt);
    let step_paving = make_steps(SurfaceKind::Paving);
    let step_grass = make_steps(SurfaceKind::Grass);
    let step_wood = make_steps(SurfaceKind::Wood);
    let step_wet = make_steps(SurfaceKind::Wet);
    let bump_thump = sources.add(AudioSource {
        bytes: Arc::from(synth_bump_thump()),
    });
    let voice_greet = sources.add(AudioSource {
        bytes: Arc::from(synth_voice_cadence(0.32, 185.0, 240.0)),
    });
    let voice_chatter = sources.add(AudioSource {
        bytes: Arc::from(synth_voice_cadence(0.46, 148.0, 175.0)),
    });
    let road_amb = sources.add(AudioSource {
        bytes: Arc::from(synth_road_ambience(6.0)),
    });
    let wind_amb = sources.add(AudioSource {
        bytes: Arc::from(synth_wind_loop(6.0)),
    });
    let rain_amb = sources.add(AudioSource {
        bytes: Arc::from(synth_rain_loop(5.0)),
    });
    let motor_exhaust = sources.add(AudioSource {
        bytes: Arc::from(synth_motor_exhaust_loop(3.0)),
    });
    let car_exhaust = sources.add(AudioSource {
        bytes: Arc::from(synth_car_exhaust_loop(4.0)),
    });
    let crowd_amb = sources.add(AudioSource {
        bytes: Arc::from(synth_crowd_chatter_loop(6.0)),
    });
    let fan_hum = sources.add(AudioSource {
        bytes: Arc::from(synth_fan_hum_loop(4.0)),
    });
    for (tag, handle) in [
        (0_u8, road_amb),
        (1, wind_amb),
        (2, rain_amb),
        (3, motor_exhaust),
        (4, car_exhaust),
        (5, crowd_amb),
        (6, fan_hum),
    ] {
        let mut cmd = commands.spawn((
            AudioPlayer(handle),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.0),
                ..default()
            },
        ));
        match tag {
            0 => {
                cmd.insert(RoadAmbTrack);
            }
            1 => {
                cmd.insert(WindAmbTrack);
            }
            2 => {
                cmd.insert(RainAmbTrack);
            }
            3 => {
                cmd.insert(MotorExhaustTrack);
            }
            4 => {
                cmd.insert(CarExhaustTrack);
            }
            5 => {
                cmd.insert(CrowdAmbTrack);
            }
            _ => {
                cmd.insert(FanHumTrack);
            }
        }
    }
    commands.insert_resource(SfxBank {
        click,
        notif,
        whistle,
        cash,
        scam,
        promo,
        siren,
        electric,
        ignition,
        beep,
        horn,
        horn_motor,
        thunder,
        step_asphalt,
        step_paving,
        step_grass,
        step_wood,
        step_wet,
        bump_thump,
        voice_greet,
        voice_chatter,
    });
    let bgm = sources.add(AudioSource {
        bytes: Arc::from(synth_indonesian_bgm()),
    });
    commands.spawn((
        BgmTrack,
        AudioPlayer(bgm),
        PlaybackSettings {
            mode: PlaybackMode::Loop,
            volume: Volume::Linear(0.0),
            ..default()
        },
    ));
    let mut initial = Vec::new();
    if std::env::var_os("INFO_LOKER_SFX_TEST").is_some() {
        initial.push(SfxKind::Click);
        initial.push(SfxKind::Whistle);
    }
    commands.insert_resource(SfxQueue(initial));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_audio_and_window(
    session: Res<GameSession>,
    spatial: Option<Res<SpatialAudioState>>,
    boot: Option<Res<crate::creator::VisualBootState>>,
    mut bgm_q: Query<&mut AudioSink, With<BgmTrack>>,
    mut road_q: Query<
        &mut AudioSink,
        (
            With<RoadAmbTrack>,
            Without<BgmTrack>,
            Without<WindAmbTrack>,
            Without<RainAmbTrack>,
            Without<MotorExhaustTrack>,
            Without<CarExhaustTrack>,
            Without<CrowdAmbTrack>,
            Without<FanHumTrack>,
        ),
    >,
    mut wind_q: Query<
        &mut AudioSink,
        (
            With<WindAmbTrack>,
            Without<BgmTrack>,
            Without<RoadAmbTrack>,
            Without<RainAmbTrack>,
            Without<MotorExhaustTrack>,
            Without<CarExhaustTrack>,
            Without<CrowdAmbTrack>,
            Without<FanHumTrack>,
        ),
    >,
    mut rain_q: Query<
        &mut AudioSink,
        (
            With<RainAmbTrack>,
            Without<BgmTrack>,
            Without<RoadAmbTrack>,
            Without<WindAmbTrack>,
            Without<MotorExhaustTrack>,
            Without<CarExhaustTrack>,
            Without<CrowdAmbTrack>,
            Without<FanHumTrack>,
        ),
    >,
    mut motor_q: Query<
        &mut AudioSink,
        (
            With<MotorExhaustTrack>,
            Without<BgmTrack>,
            Without<RoadAmbTrack>,
            Without<WindAmbTrack>,
            Without<RainAmbTrack>,
            Without<CarExhaustTrack>,
            Without<CrowdAmbTrack>,
            Without<FanHumTrack>,
        ),
    >,
    mut car_q: Query<
        &mut AudioSink,
        (
            With<CarExhaustTrack>,
            Without<BgmTrack>,
            Without<RoadAmbTrack>,
            Without<WindAmbTrack>,
            Without<RainAmbTrack>,
            Without<MotorExhaustTrack>,
            Without<CrowdAmbTrack>,
            Without<FanHumTrack>,
        ),
    >,
    mut crowd_q: Query<
        &mut AudioSink,
        (
            With<CrowdAmbTrack>,
            Without<BgmTrack>,
            Without<RoadAmbTrack>,
            Without<WindAmbTrack>,
            Without<RainAmbTrack>,
            Without<MotorExhaustTrack>,
            Without<CarExhaustTrack>,
            Without<FanHumTrack>,
        ),
    >,
    mut fan_q: Query<
        &mut AudioSink,
        (
            With<FanHumTrack>,
            Without<BgmTrack>,
            Without<RoadAmbTrack>,
            Without<WindAmbTrack>,
            Without<RainAmbTrack>,
            Without<MotorExhaustTrack>,
            Without<CarExhaustTrack>,
            Without<CrowdAmbTrack>,
        ),
    >,
    mut win_q: Query<&mut Window>,
) {
    let indoors = session.phase == GamePhase::Sleeping;
    let duck = match session.phase {
        GamePhase::Pause | GamePhase::Settings | GamePhase::Help | GamePhase::Board => 0.42,
        GamePhase::CharCreator => 0.36,
        GamePhase::Opening | GamePhase::Menu => 0.85,
        _ => 0.72,
    };
    let boot_gain = boot.as_ref().map_or(1.0, |b| b.audio_fade);
    let target_vol = if session.settings.muted {
        0.0
    } else {
        (session.settings.bgm_volume * 0.48 * duck * boot_gain).clamp(0.0, 1.0)
    };
    for mut sink in &mut bgm_q {
        sink.set_volume(Volume::Linear(target_vol));
    }
    let sfx_base = if session.settings.muted {
        0.0
    } else {
        session.settings.sfx_volume.clamp(0.0, 1.0) * duck * boot_gain
    };
    let outdoor_muffle = if indoors {
        0.16
    } else if session.phase == GamePhase::CharCreator {
        0.05
    } else {
        1.0
    };
    let road_dist = session.player_pos.y.abs().min(session.player_pos.x.abs());
    let road_range = spatial_gain(road_dist, 12.0, 96.0);
    let h = session.clock_h.rem_euclid(24.0);
    let rush = if (6.5..=9.5).contains(&h) || (16.5..=19.5).contains(&h) {
        1.20
    } else if !(5.5..=21.5).contains(&h) {
        0.42
    } else {
        0.88
    };
    let traffic_ratio =
        (session.active_district.profile().traffic_limit as f32 / 10.0).clamp(0.15, 1.0);
    let road_vol = sfx_base * 0.28 * traffic_ratio * road_range * rush * outdoor_muffle;
    let wind_vol = sfx_base * 0.26 * session.wind_strength.clamp(0.10, 1.0) * outdoor_muffle;
    let rain_vol = sfx_base
        * outdoor_muffle
        * match session.weather {
            crate::state::Weather::Clear => 0.0,
            crate::state::Weather::Overcast => 0.0,
            crate::state::Weather::Rain => 0.34,
            crate::state::Weather::Storm => 0.56,
        };
    let sp = spatial.as_deref().cloned().unwrap_or_default();
    let motor_vol = if sp.player_driving_motor {
        sfx_base * 0.44 * outdoor_muffle
    } else {
        sfx_base * 0.42 * spatial_gain(sp.nearest_motor_dist, 4.5, 38.0) * outdoor_muffle
    };
    let motor_spd = if sp.player_driving_motor {
        (0.82 + sp.player_vehicle_speed.abs() * 0.095).clamp(0.75, 2.15)
    } else {
        (0.82 + sp.nearest_motor_speed.abs() * 0.075).clamp(0.75, 1.85)
    };
    let car_vol = if sp.player_driving_car {
        sfx_base * 0.38 * outdoor_muffle
    } else {
        sfx_base * 0.36 * spatial_gain(sp.nearest_car_dist, 6.0, 46.0) * outdoor_muffle
    };
    let car_spd = if sp.player_driving_car {
        (0.78 + sp.player_vehicle_speed.abs() * 0.065).clamp(0.72, 1.90)
    } else {
        (0.80 + sp.nearest_car_speed.abs() * 0.048).clamp(0.74, 1.65)
    };
    let crowd_vol = sfx_base
        * 0.30
        * spatial_gain(sp.nearest_crowd_dist, 4.0, 26.0)
        * rush.min(1.0)
        * outdoor_muffle;
    let fan_vol = if indoors && session.has_fan {
        sfx_base * 0.28
    } else if indoors {
        sfx_base * 0.08
    } else {
        0.0
    };
    for mut sink in &mut road_q {
        sink.set_volume(Volume::Linear(road_vol));
    }
    for mut sink in &mut wind_q {
        sink.set_volume(Volume::Linear(wind_vol));
    }
    for mut sink in &mut rain_q {
        sink.set_volume(Volume::Linear(rain_vol));
    }
    for mut sink in &mut motor_q {
        sink.set_volume(Volume::Linear(motor_vol));
        sink.set_speed(motor_spd);
    }
    for mut sink in &mut car_q {
        sink.set_volume(Volume::Linear(car_vol));
        sink.set_speed(car_spd);
    }
    for mut sink in &mut crowd_q {
        sink.set_volume(Volume::Linear(crowd_vol));
    }
    for mut sink in &mut fan_q {
        sink.set_volume(Volume::Linear(fan_vol));
    }
    if let Ok(mut win) = win_q.single_mut() {
        let want = if session.settings.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
        if win.mode != want {
            win.mode = want;
        }
    }
}

pub fn flush_sfx(
    mut commands: Commands,
    bank: Option<Res<SfxBank>>,
    session: Option<Res<GameSession>>,
    boot: Option<Res<crate::creator::VisualBootState>>,
    mut queue: ResMut<SfxQueue>,
    mut spatial_q: Option<ResMut<SpatialSfxQueue>>,
    mut step_rot: Local<usize>,
) {
    let Some(bank) = bank else {
        queue.0.clear();
        if let Some(sq) = spatial_q.as_deref_mut() {
            sq.0.clear();
        }
        return;
    };
    if boot.as_ref().is_some_and(|b| !b.ready) && std::env::var_os("INFO_LOKER_SFX_TEST").is_none()
    {
        queue.0.clear();
        if let Some(sq) = spatial_q.as_deref_mut() {
            sq.0.clear();
        }
        return;
    }
    let sfx_vol = session
        .as_ref()
        .map(|s| {
            if s.settings.muted {
                0.0
            } else {
                s.settings.sfx_volume.clamp(0.0, 1.0) * 0.78
            }
        })
        .unwrap_or(0.55);
    let mut pick = |kind: SfxKind| -> (Handle<AudioSource>, f32) {
        let is_step = matches!(
            kind,
            SfxKind::StepAsphalt
                | SfxKind::StepPaving
                | SfxKind::StepGrass
                | SfxKind::StepWood
                | SfxKind::StepWet
        );
        let idx = if is_step {
            let i = *step_rot % 3;
            *step_rot = step_rot.wrapping_add(1);
            i
        } else {
            0
        };
        let speed = if is_step {
            [0.95_f32, 1.02, 1.06][idx]
        } else {
            1.0
        };
        let handle = match kind {
            SfxKind::Click => bank.click.clone(),
            SfxKind::Notif => bank.notif.clone(),
            SfxKind::Whistle => bank.whistle.clone(),
            SfxKind::Cash => bank.cash.clone(),
            SfxKind::Scam => bank.scam.clone(),
            SfxKind::Promo => bank.promo.clone(),
            SfxKind::Siren => bank.siren.clone(),
            SfxKind::Electric => bank.electric.clone(),
            SfxKind::Ignition => bank.ignition.clone(),
            SfxKind::Beep => bank.beep.clone(),
            SfxKind::Horn => bank.horn.clone(),
            SfxKind::HornMotor => bank.horn_motor.clone(),
            SfxKind::Thunder => bank.thunder.clone(),
            SfxKind::StepAsphalt => bank.step_asphalt[idx].clone(),
            SfxKind::StepPaving => bank.step_paving[idx].clone(),
            SfxKind::StepGrass => bank.step_grass[idx].clone(),
            SfxKind::StepWood => bank.step_wood[idx].clone(),
            SfxKind::StepWet => bank.step_wet[idx].clone(),
            SfxKind::BumpThump => bank.bump_thump.clone(),
            SfxKind::VoiceGreet => bank.voice_greet.clone(),
            SfxKind::VoiceChatter => bank.voice_chatter.clone(),
        };
        (handle, speed)
    };
    for kind in queue.0.drain(..) {
        if sfx_vol <= 0.001 {
            continue;
        }
        let (handle, speed) = pick(kind);
        commands.spawn((
            AudioPlayer(handle),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(sfx_vol),
                speed,
                ..default()
            },
        ));
    }
    if let Some(sq) = spatial_q.as_deref_mut() {
        for ev in sq.0.drain(..) {
            let v = (sfx_vol * ev.gain).clamp(0.0, 1.0);
            if v <= 0.008 {
                continue;
            }
            let (handle, speed) = pick(ev.kind);
            commands.spawn((
                AudioPlayer(handle),
                PlaybackSettings {
                    mode: PlaybackMode::Despawn,
                    volume: Volume::Linear(v),
                    speed,
                    ..default()
                },
            ));
        }
    }
}

const SAMPLE_RATE: u32 = 22_050;

fn vehicle_sound(hz: f32, duration: f32) -> Vec<u8> {
    let samples = (0..(SAMPLE_RATE as f32 * duration) as usize)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let env = (t * 95.).min(1.) * ((duration - t) * 19.).min(1.);
            let p = t * hz * 2. * PI;
            let v = if hz < 100. {
                let q = p * (0.57 + 0.65 * t) + 0.6 * (t * 82.).sin();
                (q.sin() + 0.6 * (2. * q).sin() + 0.4 * (3. * q).sin()).tanh()
                    * (0.52 + 0.42 * (q * 0.33).cos())
            } else if hz == 354. {
                (p * (0.64 + t)).sin() * 0.28
            } else {
                (p.sin() + 0.68 * (1.235 * p).sin() + 0.29 * (p * 2.).sin()).tanh()
            };
            (v * env * 8500.) as i16
        })
        .collect::<Vec<_>>();
    encode_wav(&samples)
}

fn synth_tone(notes: &[(f32, f32, f32)]) -> Vec<u8> {
    let mut samples = Vec::new();
    for &(freq, dur, amp) in notes {
        let count = (SAMPLE_RATE as f32 * dur) as usize;
        for i in 0..count {
            let t = i as f32 / SAMPLE_RATE as f32;
            let env = (1.0 - (i as f32 / count as f32)).powf(0.6) * ((i as f32 / 80.0).min(1.0));
            let s = (2.0 * PI * freq * t).sin() * amp * env;
            samples.push((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
        }
    }
    encode_wav(&samples)
}

/// Peluit khas tukang parkir: nada tinggi bergetar (pea whistle FM).
fn synth_whistle(dur: f32) -> Vec<u8> {
    let count = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(count);
    let mut phase = 0.0_f32;
    for i in 0..count {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mod_hz = 28.0;
        let freq = 2650.0 + (2.0 * PI * mod_hz * t).sin() * 210.0;
        phase += 2.0 * PI * freq / SAMPLE_RATE as f32;
        let env = (i as f32 / 200.0).min(1.0) * (1.0 - i as f32 / count as f32).powf(0.45);
        let s = phase.sin() * 0.14 * env;
        samples.push((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
    }
    encode_wav(&samples)
}

fn synth_siren(dur: f32) -> Vec<u8> {
    let count = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(count);
    let mut phase = 0.0_f32;
    for i in 0..count {
        let t = i as f32 / SAMPLE_RATE as f32;
        let freq = if ((t * 3.0) as u32).is_multiple_of(2) {
            720.0
        } else {
            980.0
        };
        phase += 2.0 * PI * freq / SAMPLE_RATE as f32;
        let env = (i as f32 / 120.0).min(1.0) * (1.0 - i as f32 / count as f32).powf(0.3);
        samples.push((phase.sin() * 0.12 * env * i16::MAX as f32) as i16);
    }
    encode_wav(&samples)
}

/// Musik latar pentatonis tropis khas Nusantara (loop mulus 16 detik):
/// paduan melodi gambang/saron hangat, petikan kentrung akustik, denyut kendang/gong lembut, dan angin pagi.
fn synth_indonesian_bgm() -> Vec<u8> {
    const DUR: f32 = 16.0;
    let n = (SAMPLE_RATE as f32 * DUR) as usize;
    let mut mix = vec![0.0_f32; n];

    // Tangga nada Slendro/pentatonis hangat (C4, D4, E4, G4, A4, C5, D5, E5)
    let melody: &[(f32, f32, f32)] = &[
        (0.0, 523.25, 0.22),
        (0.5, 587.33, 0.18),
        (1.0, 659.25, 0.24),
        (2.0, 587.33, 0.19),
        (2.5, 440.00, 0.20),
        (3.0, 392.00, 0.23),
        (4.0, 440.00, 0.22),
        (4.5, 523.25, 0.19),
        (5.0, 659.25, 0.24),
        (6.0, 587.33, 0.20),
        (6.5, 523.25, 0.22),
        (7.5, 440.00, 0.17),
        (8.0, 392.00, 0.22),
        (8.5, 440.00, 0.18),
        (9.0, 523.25, 0.23),
        (10.0, 587.33, 0.21),
        (10.5, 659.25, 0.20),
        (11.0, 523.25, 0.22),
        (12.0, 440.00, 0.21),
        (12.5, 392.00, 0.19),
        (13.0, 329.63, 0.23),
        (14.0, 392.00, 0.20),
        (14.5, 440.00, 0.18),
        (15.0, 523.25, 0.21),
    ];
    for &(start_s, freq, amp) in melody {
        let s0 = (start_s * SAMPLE_RATE as f32) as usize;
        let len = (SAMPLE_RATE as f32 * 1.15) as usize;
        for k in 0..len {
            let t = k as f32 / SAMPLE_RATE as f32;
            let env = (t * 90.0).min(1.0) * (-t * 3.1).exp();
            // Sedikit overtone kayu-logam lembut ala gambang/saron
            let tone = (2.0 * PI * freq * t).sin() * 0.72
                + (2.0 * PI * (freq * 2.01) * t).sin() * 0.19
                + (2.0 * PI * (freq * 3.0) * t).sin() * 0.09 * (-t * 5.0).exp();
            let idx = (s0 + k) % n;
            mix[idx] += tone * amp * env;
        }
    }

    // Petikan akor akustik ringan (C - Am - F/G pentatonis) tiap setengah detik
    let chords: &[[f32; 3]] = &[
        [130.81, 196.00, 261.63],
        [110.00, 164.81, 220.00],
        [146.83, 220.00, 293.66],
        [196.00, 246.94, 293.66],
    ];
    for bar in 0..8 {
        let chord = chords[bar % chords.len()];
        for beat in [0.0_f32, 0.75, 1.25] {
            let s0 = ((bar as f32 * 2.0 + beat) * SAMPLE_RATE as f32) as usize;
            let len = (SAMPLE_RATE as f32 * 0.65) as usize;
            let accent = if beat == 0.0 { 0.09 } else { 0.055 };
            for (ci, &freq) in chord.iter().enumerate() {
                let offset = ci * 280;
                for k in 0..len {
                    let t = k as f32 / SAMPLE_RATE as f32;
                    let env = (t * 140.0).min(1.0) * (-t * 4.8).exp();
                    let w =
                        (2.0 * PI * freq * t).sin() * 0.8 + (2.0 * PI * freq * 2.0 * t).sin() * 0.2;
                    let idx = (s0 + offset + k) % n;
                    mix[idx] += w * accent * env;
                }
            }
        }
        // Gong/kendang bass hangat di awal tiap 2 bar
        let g0 = (bar as f32 * 2.0 * SAMPLE_RATE as f32) as usize;
        let glen = (SAMPLE_RATE as f32 * (if bar % 2 == 0 { 1.8 } else { 0.35 })) as usize;
        let base_f = if bar % 2 == 0 { 65.41 } else { 98.0 };
        let gamp = if bar % 2 == 0 { 0.20 } else { 0.10 };
        for k in 0..glen {
            let t = k as f32 / SAMPLE_RATE as f32;
            let env = (t * 50.0).min(1.0) * (-t * if bar % 2 == 0 { 1.55 } else { 9.0 }).exp();
            let f = base_f * (1.0 + 0.14 * (-t * 12.0).exp());
            let idx = (g0 + k) % n;
            mix[idx] += (2.0 * PI * f * t).sin() * gamp * env;
        }
    }

    // Semilir pagi tipis agar suasana hangat dan loop tidak terasa kaku
    let mut seed: u32 = 0x51A7_9921;
    let mut lp = 0.0_f32;
    for sample in &mut mix {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        lp += (noise - lp) * 0.02;
        *sample += lp * 0.045;
    }

    let samples: Vec<i16> = mix
        .into_iter()
        .map(|v| (v.tanh() * 0.72 * i16::MAX as f32) as i16)
        .collect();
    encode_wav(&samples)
}

/// Ambience lalu lintas & mesin kendaraan kota (loop mulus berdasar kepadatan distrik).
fn synth_road_ambience(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0x7712_ABCD;
    let mut lp1 = 0.0_f32;
    let mut lp2 = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        lp1 += (noise - lp1) * 0.018;
        lp2 += (lp1 - lp2) * 0.012;
        let swell = 0.65 + 0.35 * (2.0 * PI * t / duration_s * 2.0).sin();
        let engine_hum = (2.0 * PI * 58.0 * t).sin() * 0.08 + (2.0 * PI * 116.0 * t).sin() * 0.03;
        let v = (lp2 * 2.2 * swell + engine_hum).tanh() * 0.52;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

/// Suara angin tropis / badai (band-pass modulated noise).
fn synth_wind_loop(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0x3A2B_9901;
    let mut lp = 0.0_f32;
    let mut hp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let gust = 0.50 + 0.50 * (2.0 * PI * t / duration_s).sin();
        let cutoff = 0.02 + 0.045 * gust;
        lp += (noise - lp) * cutoff;
        hp += (lp - hp) * 0.004;
        let v = ((lp - hp) * (0.9 + 1.1 * gust)).tanh() * 0.55;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

/// Derai hujan di atap seng & aspal basah (filtered white noise + micro patter).
fn synth_rain_loop(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0x99FE_4411;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        lp += (noise - lp) * 0.24;
        let patter = if (seed & 0x1FF) == 0 {
            noise * 0.8
        } else {
            0.0
        };
        let mod_amp = 0.90 + 0.10 * (2.0 * PI * t / duration_s * 3.0).cos();
        let v = ((lp * 0.85 + patter) * mod_amp).tanh() * 0.50;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

/// Gluduk petir (retakan cepat di awal + gema sub-bass memanjang).
fn synth_thunder(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0xDEAD_BEEF;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let crack = (-t * 14.0).exp() * 0.9;
        let rumble_env = ((t * 18.0).min(1.0)) * (-t * 1.15).exp();
        let swell = 0.72 + 0.28 * (t * 9.5).sin().abs();
        lp += (noise - lp) * (0.015 + 0.18 * crack);
        let sub = (2.0 * PI * (46.0 - t * 6.0).max(28.0) * t).sin() * 0.24 * rumble_env;
        let v = (lp * (crack * 1.8 + rumble_env * 2.4 * swell) + sub).tanh() * 0.88;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

fn encode_wav(samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // mono
    buf.extend_from_slice(&1u16.to_le_bytes()); // channels
    buf.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    buf.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    buf.extend_from_slice(&2u16.to_le_bytes()); // block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    buf
}

fn synth_dual_horn(f1: f32, f2: f32, duration: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (t * 140.0).min(1.0) * ((duration - t) * 28.0).min(1.0);
        let p1 = 2.0 * PI * f1 * t;
        let p2 = 2.0 * PI * f2 * t;
        let sig = (p1.sin() + 0.55 * (2.0 * p1).sin() + p2.sin() + 0.45 * (2.0 * p2).sin()).tanh();
        out.push((sig * env * 0.42 * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

/// Sintesis langkah kaki akustik 2-tahap (hentakan tumit + gesekan telapak/kerikil),
/// tanpa nada sinus kartun, dengan karakter unik per permukaan (Aspal, Paving, Rumput, Kayu, Basah).
fn synth_footstep(surface: SurfaceKind, variant: u32) -> Vec<u8> {
    let dur = match surface {
        SurfaceKind::Grass => 0.165,
        SurfaceKind::Wet => 0.175,
        SurfaceKind::Wood => 0.125,
        _ => 0.115,
    };
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let base_seed: u32 = match surface {
        SurfaceKind::Asphalt => 0x1102_3344,
        SurfaceKind::Paving => 0x5566_7788,
        SurfaceKind::Grass => 0x99AA_BBCC,
        SurfaceKind::Wood => 0xDDEE_1122,
        SurfaceKind::Wet => 0x3377_99EE,
    };
    let mut seed = base_seed ^ variant.wrapping_mul(0x9E37_79B9);
    let mut lp_low = 0.0_f32;
    let mut lp_mid = 0.0_f32;
    let mut lp_hi = 0.0_f32;
    let mut prev_n = 0.0_f32;
    let pitch_shift = [0.95_f32, 1.00, 1.06][variant as usize % 3];
    let mut out = Vec::with_capacity(n);

    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = ((seed >> 16) as f32 / 32768.0) - 1.0;
        // High-passed crisp grit & band-passed noise layers
        let hp = white - prev_n * 0.86;
        prev_n = white;
        lp_low += (white - lp_low) * 0.065;
        lp_mid += (white - lp_mid) * 0.24;
        lp_hi += (hp - lp_hi) * 0.52;

        // 2-stage human shoe contact envelope: heel strike (t=0) + forefoot weight roll (t=36..48ms)
        let heel_env = (t * 420.0).min(1.0) * (-t * 78.0).exp();
        let roll_t = (t - 0.036).max(0.0);
        let roll_env = (roll_t * 140.0).min(1.0) * (-roll_t * 42.0).exp();

        let s = match surface {
            SurfaceKind::Asphalt => {
                // Dull rubber heel thud + fine gritty asphalt sole scuff (NO tonal beep!)
                let grit = (lp_mid - lp_low) * 1.15 + lp_hi * 0.42;
                let heel = lp_low * 1.45 * heel_env;
                let scuff = grit * (heel_env * 0.55 + roll_env * 0.72);
                (heel + scuff) * 0.42
            }
            SurfaceKind::Paving => {
                // Crisper stone/conblock double-tap (hard heel click + lighter toe tap)
                let tap1 = (lp_hi * 0.95 + (lp_mid - lp_low) * 0.85) * heel_env;
                let tap2 = (lp_hi * 0.70 + (lp_mid - lp_low) * 0.65)
                    * ((t - 0.044).max(0.0) * 320.0).min(1.0)
                    * (-(t - 0.044).max(0.0) * 68.0).exp();
                let stone_body =
                    (2.0 * PI * 215.0 * pitch_shift * t).sin() * (-t * 110.0).exp() * 0.14;
                (tap1 * 0.85 + tap2 * 0.55 + stone_body) * 0.46
            }
            SurfaceKind::Grass => {
                // Soft dry grass & leaf rustle — ZERO hard thump!
                let swish_env = (t * 55.0).min(1.0) * (-t * 20.0).exp();
                let crunch = if (i % 41) < 3 { white * 0.45 } else { 0.0 };
                let rustle = (lp_hi * 1.10 + crunch) * swish_env;
                let earth = lp_low * 0.35 * heel_env;
                (rustle * 0.72 + earth) * 0.34
            }
            SurfaceKind::Wood => {
                // Hollow warm wooden plank knock (two short damped board modes + light sole scuff)
                let m1 = (2.0 * PI * 158.0 * pitch_shift * t).sin() * (-t * 48.0).exp();
                let m2 = (2.0 * PI * 318.0 * pitch_shift * t).sin() * (-t * 72.0).exp();
                let knock = (m1 * 0.55 + m2 * 0.28) * (t * 360.0).min(1.0);
                let scuff = (lp_mid - lp_low) * 0.55 * roll_env;
                (knock + scuff) * 0.44
            }
            SurfaceKind::Wet => {
                // Dampened asphalt heel + frothy high-frequency water splash burst!
                let splash_t = (t - 0.008).max(0.0);
                let splash_env = (splash_t * 180.0).min(1.0) * (-splash_t * 22.0).exp();
                let droplets = (lp_hi * 1.35 + white * 0.32) * splash_env;
                let damp_heel = lp_low * 0.95 * heel_env;
                (damp_heel + droplets * 0.82) * 0.44
            }
        };
        let clipped = s.tanh();
        out.push((clipped * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

/// Hentakan suspensi & ban saat kendaraan melintasi polisi tidur.
fn synth_bump_thump() -> Vec<u8> {
    let dur = 0.24_f32;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut seed: u32 = 0x7142_9911;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        lp += (noise - lp) * 0.08;
        let front = (2.0 * PI * 64.0 * t).sin() * (-t * 26.0).exp();
        let rear_t = (t - 0.11).max(0.0);
        let rear = if t > 0.11 {
            (2.0 * PI * 58.0 * rear_t).sin() * (-rear_t * 28.0).exp() * 0.85
        } else {
            0.0
        };
        let v = ((front + rear) * 0.65 + lp * 0.42 * (-t * 14.0).exp()).tanh() * 0.52;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

fn synth_motor_exhaust_loop(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0x2299_11AA;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let f0 = 62.0;
        let pulse = (0.5 + 0.5 * (2.0 * PI * 18.0 * t).sin()).powf(1.4);
        let tone = (2.0 * PI * f0 * t).sin() * 0.55
            + (2.0 * PI * (f0 * 2.0) * t).sin() * 0.35
            + (2.0 * PI * (f0 * 3.0) * t).sin() * 0.22;
        lp += (noise - lp) * 0.14;
        let v = ((tone * (0.55 + 0.45 * pulse)) + lp * 0.38).tanh() * 0.48;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

fn synth_car_exhaust_loop(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0x4488_CC22;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let f0 = 48.0;
        let hum = (2.0 * PI * f0 * t).sin() * 0.62
            + (2.0 * PI * (f0 * 2.0) * t).sin() * 0.28
            + (2.0 * PI * (f0 * 4.0) * t).sin() * 0.08;
        lp += (noise - lp) * 0.08;
        let v = (hum + lp * 0.42).tanh() * 0.44;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

fn synth_crowd_chatter_loop(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0xAB12_CD34;
    let mut lp1 = 0.0_f32;
    let mut lp2 = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        lp1 += (noise - lp1) * 0.09;
        lp2 += (lp1 - lp2) * 0.03;
        let syll1 = (2.0 * PI * 3.1 * t).sin().max(0.0);
        let syll2 = (2.0 * PI * 4.7 * t + 1.3).sin().max(0.0);
        let f1 = (2.0 * PI * (155.0 + 35.0 * (t * 2.3).sin()) * t).sin() * syll1 * 0.24;
        let f2 = (2.0 * PI * (235.0 + 48.0 * (t * 3.7).cos()) * t).sin() * syll2 * 0.16;
        let band = (lp1 - lp2) * 1.15 * (0.45 + 0.55 * (syll1 + syll2).min(1.0));
        let v = (f1 + f2 + band).tanh() * 0.42;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

fn synth_voice_cadence(duration_s: f32, f_start: f32, f_end: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut phase = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let u = t / duration_s;
        let f = f_start + (f_end - f_start) * u + 12.0 * (u * 2.0 * PI).sin();
        phase += 2.0 * PI * f / SAMPLE_RATE as f32;
        let syll = ((u * 2.0 * PI).sin().abs()).powf(0.45);
        let env = (t * 45.0).min(1.0) * ((duration_s - t) * 28.0).min(1.0) * syll;
        let sig = (phase.sin() * 0.55 + (2.0 * phase).sin() * 0.25 + (3.0 * phase).sin() * 0.12)
            .tanh()
            * env
            * 0.20;
        out.push((sig * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

fn synth_fan_hum_loop(duration_s: f32) -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut seed: u32 = 0x7711_55AA;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        lp += (noise - lp) * 0.06;
        let blade = 0.85 + 0.15 * (2.0 * PI * 9.0 * t).sin();
        let hum = (2.0 * PI * 100.0 * t).sin() * 0.06;
        let v = (lp * 1.15 * blade + hum).tanh() * 0.34;
        out.push((v * i16::MAX as f32) as i16);
    }
    encode_wav(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_gain_attenuates_smoothly_and_zeros_beyond_max() {
        let near = spatial_gain(1.0, 4.0, 40.0);
        let mid = spatial_gain(10.0, 4.0, 40.0);
        let far = spatial_gain(35.0, 4.0, 40.0);
        let gone = spatial_gain(40.0, 4.0, 40.0);
        assert!(near > mid && mid > far && far > 0.0);
        assert_eq!(gone, 0.0);
        assert_eq!(spatial_gain(80.0, 4.0, 40.0), 0.0);
    }

    #[test]
    fn footstep_surface_distinguishes_road_sidewalk_grass_and_wood() {
        assert_eq!(surface_at(0.0, 0.0, false), SurfaceKind::Asphalt);
        assert_eq!(surface_at(-14.0, -6.3, false), SurfaceKind::Paving);
        assert_eq!(surface_at(20.0, 15.0, false), SurfaceKind::Paving);
        assert_eq!(surface_at(-40.0, -35.0, false), SurfaceKind::Grass);
        assert_eq!(surface_at(0.0, 0.0, true), SurfaceKind::Wood);
    }
}
