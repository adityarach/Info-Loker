//! Generator efek suara (SFX) prosedural murni Rust dalam format WAV PCM 16-bit mono.
//! Bebas hak cipta, tanpa file eksternal: peluit parkir, notif HP, klik UI, gaji cair, scam buzzer.

use bevy::audio::{AudioPlayer, AudioSource, PlaybackMode, PlaybackSettings, Volume};
use bevy::prelude::*;
use std::f32::consts::PI;
use std::sync::Arc;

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
    let mut initial = Vec::new();
    if std::env::var_os("INFO_LOKER_SFX_TEST").is_some() {
        initial.push(SfxKind::Click);
        initial.push(SfxKind::Whistle);
    }
    commands.insert_resource(SfxQueue(initial));
}

pub fn flush_sfx(mut commands: Commands, bank: Option<Res<SfxBank>>, mut queue: ResMut<SfxQueue>) {
    let Some(bank) = bank else {
        queue.0.clear();
        return;
    };
    for kind in queue.0.drain(..) {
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
                volume: Volume::Linear(0.55),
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
