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
}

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
        bytes: Arc::from(vehicle_sound(393., 0.33)),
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
    });
    let bgm = sources.add(AudioSource {
        bytes: Arc::from(synth_indonesian_bgm()),
    });
    commands.spawn((
        BgmTrack,
        AudioPlayer(bgm),
        PlaybackSettings {
            mode: PlaybackMode::Loop,
            volume: Volume::Linear(0.32),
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

pub fn sync_audio_and_window(
    session: Res<GameSession>,
    mut bgm_q: Query<&mut AudioSink, With<BgmTrack>>,
    mut win_q: Query<&mut Window>,
) {
    let duck = match session.phase {
        GamePhase::Pause | GamePhase::Settings | GamePhase::Help | GamePhase::Board => 0.42,
        GamePhase::Opening | GamePhase::Menu => 0.95,
        _ => 0.72,
    };
    let target_vol = if session.settings.muted {
        0.0
    } else {
        (session.settings.bgm_volume * 0.55 * duck).clamp(0.0, 1.0)
    };
    for mut sink in &mut bgm_q {
        sink.set_volume(Volume::Linear(target_vol));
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
    mut queue: ResMut<SfxQueue>,
) {
    let Some(bank) = bank else {
        queue.0.clear();
        return;
    };
    let sfx_vol = session
        .as_ref()
        .map(|s| {
            if s.settings.muted {
                0.0
            } else {
                s.settings.sfx_volume.clamp(0.0, 1.0) * 0.75
            }
        })
        .unwrap_or(0.55);
    for kind in queue.0.drain(..) {
        if sfx_vol <= 0.001 {
            continue;
        }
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
        };
        commands.spawn((
            AudioPlayer(handle),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(sfx_vol),
                ..default()
            },
        ));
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
