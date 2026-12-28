//! Sistem animasi skeletal glTF asli (`AnimationGraph` + `AnimationTransitions`) untuk
//! pemain dan seluruh NPC manusia hasil retarget `UAL1.glb` di Blender 5.3 headless.
//!
//! Urutan klip di setiap `*_anim.glb`:
//! 0 Idle, 1 IdleTalk, 2 Walk, 3 Jog, 4 Sprint, 5 Interact, 6 Give, 7 Wave, 8 Drive, 9 Sit, 10 Ride, 11 Marshal.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum AnimClip {
    Idle,
    IdleTalk,
    Walk,
    Jog,
    Sprint,
    Interact,
    Give,
    Wave,
    Drive,
    Sit,
    Ride,
    Marshal,
}

impl AnimClip {
    pub const ALL: [AnimClip; 12] = [
        AnimClip::Idle,
        AnimClip::IdleTalk,
        AnimClip::Walk,
        AnimClip::Jog,
        AnimClip::Sprint,
        AnimClip::Interact,
        AnimClip::Give,
        AnimClip::Wave,
        AnimClip::Drive,
        AnimClip::Sit,
        AnimClip::Ride,
        AnimClip::Marshal,
    ];

    // Duration and phase of the leading left heel strike (0.00 L, 0.50 R) in our biomechanical clips.
    pub fn cycle(self) -> Option<(f32, f32)> {
        match self {
            Self::Walk => Some((32. / 24., 0.0)),
            Self::Jog => Some((22. / 24., 3. / 22.)),
            Self::Sprint => Some((16. / 24., 2. / 16.)),
            _ => None,
        }
    }

    fn match_stride(self, next: Self, seconds: f32) -> Option<f32> {
        let (period, offset) = self.cycle()?;
        let (next_period, next_offset) = next.cycle()?;
        let phase = (seconds / period - offset).rem_euclid(1.);
        let phase = if phase > 0.99999 { 0. } else { phase };
        Some((phase + next_offset).rem_euclid(1.) * next_period)
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone)]
pub struct CharAnimSet {
    pub graph: Handle<AnimationGraph>,
    pub nodes: [AnimationNodeIndex; 12],
}

#[derive(Resource, Default)]
pub struct CharAnimBank {
    pub sets: HashMap<&'static str, CharAnimSet>,
}

impl CharAnimBank {
    pub fn ensure_anim_set(
        &mut self,
        asset_server: &AssetServer,
        graphs: &mut Assets<AnimationGraph>,
        key: &'static str,
        path: &'static str,
    ) {
        if self.sets.contains_key(key) {
            return;
        }
        let clips: Vec<Handle<AnimationClip>> = AnimClip::ALL
            .iter()
            .map(|c| asset_server.load(GltfAssetLabel::Animation(c.index()).from_asset(path)))
            .collect();
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        let handle = graphs.add(graph);
        let mut arr = [nodes[0]; 12];
        for (i, n) in nodes.into_iter().enumerate().take(12) {
            arr[i] = n;
        }
        self.sets.insert(
            key,
            CharAnimSet {
                graph: handle,
                nodes: arr,
            },
        );
    }
}

/// Dipasang pada entity akar karakter (`Player` atau NPC).
#[derive(Component)]
pub struct CharAnimState {
    pub model_key: &'static str,
    pub desired: AnimClip,
    pub current: Option<AnimClip>,
    pub one_shot_timer: f32,
    pub loop_clip: bool,
    pub pace: f32,
    gait_speed: f32,
    pub greeting_at: Option<Vec2>,
    greeted: bool,
}

impl CharAnimState {
    pub fn new(model_key: &'static str, initial: AnimClip) -> Self {
        Self {
            model_key,
            desired: initial,
            current: None,
            one_shot_timer: 0.0,
            loop_clip: true,
            pace: 1.,
            gait_speed: 0.,
            greeting_at: None,
            greeted: false,
        }
    }

    pub fn stride_filtered(&mut self, speed: f32, dt: f32) {
        self.gait_speed += (speed - self.gait_speed) * (1. - (-18. * dt).exp());
        self.stride(self.gait_speed);
    }

    pub fn stride(&mut self, speed: f32) {
        // Gestures animate the entire rig. Let locomotion take over on movement
        // so a whistle or interaction cannot slide planted shoes down the street.
        if self.one_shot_timer > 0. && speed > 0.48 {
            self.one_shot_timer = 0.;
        }
        if self.one_shot_timer > 0. {
            return;
        }
        // Grounded shoe travel matched to our calm biomechanical Walk stride (1.18 m/s at 1.0x, matching plant_feet.py).
        let walk_rate = 1.18;
        let threshold = match self.desired {
            AnimClip::Idle => 0.20,
            _ => 0.08,
        };
        let jog = if self.desired == AnimClip::Jog {
            1.92
        } else {
            2.20
        };
        let sprint = if self.desired == AnimClip::Sprint {
            4.10
        } else {
            4.55
        };
        let (clip, normal) = if speed < threshold {
            (AnimClip::Idle, 1.)
        } else if speed < jog {
            (AnimClip::Walk, walk_rate)
        } else if speed < sprint {
            (AnimClip::Jog, 2.85)
        } else {
            (AnimClip::Sprint, 4.8)
        };
        self.set_locomotion(clip);
        self.pace = if clip == AnimClip::Idle {
            1.
        } else {
            (speed / normal).clamp(0.36, 1.56)
        };
    }

    pub fn play_one_shot(&mut self, clip: AnimClip, duration: f32) {
        self.desired = clip;
        self.pace = 1.;
        self.one_shot_timer = duration;
        self.loop_clip = false;
    }

    pub fn set_locomotion(&mut self, clip: AnimClip) {
        if self.one_shot_timer <= 0.0 {
            if clip.cycle().is_none() {
                self.pace = 1.;
                if !matches!(clip, AnimClip::Idle) {
                    self.gait_speed = 0.;
                }
            }
            self.desired = clip;
            self.loop_clip = true;
        }
    }
}

/// Dipasang pada entity `AnimationPlayer` child di dalam hierarchy glTF.
#[derive(Component)]
pub struct LinkedAnimPlayer {
    pub rig_root: Entity,
    pub model_key: &'static str,
}

pub fn load_char_anim_bank(
    asset_server: &AssetServer,
    graphs: &mut Assets<AnimationGraph>,
    model_paths: &[(&'static str, &'static str)],
) -> CharAnimBank {
    let mut sets = HashMap::new();
    for &(key, path) in model_paths {
        let clips: Vec<Handle<AnimationClip>> = AnimClip::ALL
            .iter()
            .map(|c| asset_server.load(GltfAssetLabel::Animation(c.index()).from_asset(path)))
            .collect();
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        let handle = graphs.add(graph);
        let mut arr = [nodes[0]; 12];
        for (i, n) in nodes.into_iter().enumerate().take(12) {
            arr[i] = n;
        }
        sets.insert(
            key,
            CharAnimSet {
                graph: handle,
                nodes: arr,
            },
        );
    }
    CharAnimBank { sets }
}

/// Hubungkan `AnimationPlayer` yang baru muncul dari scene glTF ke `AnimationGraph` milik karakter induknya.
pub fn link_char_anim_players(
    mut commands: Commands,
    bank: Option<Res<CharAnimBank>>,
    mut added_q: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    parents: Query<&ChildOf>,
    mut states: Query<&mut CharAnimState>,
) {
    let Some(bank) = bank else {
        return;
    };
    for (entity, mut player) in &mut added_q {
        let mut cur = entity;
        let mut found = None;
        while let Ok(child_of) = parents.get(cur) {
            let p = child_of.parent();
            if let Ok(st) = states.get(p) {
                found = Some((p, st.model_key, st.desired));
                break;
            }
            cur = p;
        }
        let Some((rig_root, model_key, initial)) = found else {
            continue;
        };
        let Some(set) = bank.sets.get(model_key) else {
            continue;
        };
        let mut transitions = AnimationTransitions::new();
        let active = transitions.play(&mut player, set.nodes[initial.index()], Duration::ZERO);
        active.repeat();
        // Spread nearby pedestrians across the gait so a crowd never marches in unison.
        let seed = ((rig_root.to_bits() as u32).wrapping_mul(2654435761) >> 16) as f32 / 65536.;
        if matches!(
            initial,
            AnimClip::Idle | AnimClip::IdleTalk | AnimClip::Walk | AnimClip::Wave
        ) {
            active.set_seek_time(seed * initial.cycle().map_or(2., |c| c.0));
        }
        commands.entity(entity).insert((
            AnimationGraphHandle(set.graph.clone()),
            transitions,
            LinkedAnimPlayer {
                rig_root,
                model_key,
            },
        ));
        if let Ok(mut st) = states.get_mut(rig_root) {
            st.current = Some(initial);
        }
    }
}

/// Fase siklus jalan aktual pemain (0.00 = tumit kiri menyentuh tanah, 0.50 = tumit kanan)
/// agar suara langkah kaki 100% sinkron dengan animasi visual!
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct HeroStepSync {
    pub clip: Option<AnimClip>,
    pub phase: f32,
    pub speed: f32,
    pub active: bool,
}

/// Crossfade mulus antar klip animasi asli (`Idle`, `Walk`, `Jog`, `Sprint`, `Wave`, `Give`, `Interact`, `Drive`, `Sit`).
pub fn update_char_animations(
    time: Res<Time>,
    session: Res<crate::state::GameSession>,
    bank: Option<Res<CharAnimBank>>,
    mut hero_sync: Option<ResMut<HeroStepSync>>,
    player_q: Query<(), With<crate::world_view::Player>>,
    mut states: Query<&mut CharAnimState>,
    mut players: Query<(
        &LinkedAnimPlayer,
        &mut AnimationPlayer,
        &mut AnimationTransitions,
    )>,
) {
    let Some(bank) = bank else {
        return;
    };
    let dt = time.delta_secs();
    for mut st in &mut states {
        if let Some(pos) = st.greeting_at {
            let dist = session.player_pos.distance(pos);
            if dist > 6. {
                st.greeted = false;
            }
            if dist < 3.6 && !st.greeted && session.phase == crate::state::GamePhase::Playing {
                st.play_one_shot(AnimClip::Wave, 1.65);
                st.greeted = true;
            } else if st.one_shot_timer <= 0. && st.desired == AnimClip::Wave {
                st.set_locomotion(AnimClip::Idle);
            }
        }
        if st.one_shot_timer > 0.0 {
            st.one_shot_timer = (st.one_shot_timer - dt).max(0.0);
        }
    }
    if let Some(sync) = hero_sync.as_deref_mut() {
        sync.active = false;
    }
    for (link, mut player, mut transitions) in &mut players {
        let Ok(mut st) = states.get_mut(link.rig_root) else {
            continue;
        };
        let Some(set) = bank.sets.get(link.model_key) else {
            continue;
        };
        let node = set.nodes[st.desired.index()];
        if st.current == Some(st.desired) {
            if st.loop_clip
                && let Some(active) = player.animation_mut(node)
            {
                active.set_speed(st.pace);
            }
            if player_q.contains(link.rig_root)
                && let Some(sync) = hero_sync.as_deref_mut()
            {
                if let (Some((period, offset)), Some(active)) =
                    (st.desired.cycle(), player.animation(node))
                {
                    sync.clip = Some(st.desired);
                    sync.phase = (active.seek_time() / period - offset).rem_euclid(1.0);
                    sync.speed = st.pace;
                    sync.active = true;
                } else {
                    sync.clip = None;
                    sync.active = false;
                }
            }
            continue;
        }
        let seek = st.current.and_then(|before| {
            let current = player.animation(set.nodes[before.index()])?;
            before.match_stride(st.desired, current.seek_time())
        });
        let seated = |clip| matches!(clip, AnimClip::Ride | AnimClip::Drive | AnimClip::Sit);
        let blend =
            Duration::from_millis(if seated(st.desired) || st.current.is_some_and(seated) {
                440
            } else if seek.is_some() {
                155
            } else if st.loop_clip {
                210
            } else {
                140
            });
        // Keep both feet in phase for the entire crossfade, not just its first pose.
        if let Some(old) = st.current
            && let (Some((a, _)), Some((b, _))) = (old.cycle(), st.desired.cycle())
            && let Some(outgoing) = player.animation_mut(set.nodes[old.index()])
        {
            outgoing.set_speed(st.pace * a / b);
        }
        let active = transitions.play(&mut player, node, blend);
        if let Some(t) = seek {
            active.set_seek_time(t);
        }
        if st.loop_clip {
            active.repeat().set_speed(st.pace);
        }
        st.current = Some(st.desired);
    }
}

/// Seed both parts from their actor, so the eyelids and lashes stay together.
#[derive(Component)]
pub struct Blink {
    rng: il_core::Rng,
    remaining: f32,
}

pub fn link_eyes(
    mut commands: Commands,
    parents: Query<&ChildOf>,
    new: Query<(Entity, &Name), Added<bevy::mesh::morph::MorphWeights>>,
    actors: Query<(), With<CharAnimState>>,
) {
    for (id, name) in &new {
        if matches!(name.as_str(), "HeroBody" | "NPCBody" | "Lashes_Main")
            && let Some(actor) = parents.iter_ancestors(id).find(|e| actors.contains(*e))
        {
            let mut rng = il_core::Rng::new(actor.to_bits());
            let remaining = 1. + rng.f32() * 4.;
            commands.entity(id).insert(Blink { rng, remaining });
        }
    }
}

pub fn blink(
    time: Res<Time>,
    mut faces: Query<(&mut Blink, &mut bevy::mesh::morph::MorphWeights)>,
) {
    for (mut clock, mut morph) in &mut faces {
        clock.remaining -= time.delta_secs();
        let weight = if clock.remaining <= 0. {
            clock.remaining = 2.1 + clock.rng.f32() * 4.3;
            0.
        } else {
            (clock.remaining / 0.125)
                .min((0.20 - clock.remaining) / 0.075)
                .clamp(0., 1.)
        };
        if let Some(&old) = morph.weights().last()
            && (old - weight).abs() > 0.001
        {
            *morph.weights_mut().last_mut().unwrap() = weight;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AnimClip::*;
    #[test]
    fn blink_keeps_creator_controls_and_lashes_in_sync() {
        use bevy::{mesh::morph::MorphWeights, prelude::*};
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_systems(Update, (super::link_eyes, super::blink).chain());
        let actor = app
            .world_mut()
            .spawn(super::CharAnimState::new("hero_creator_male", Idle))
            .id();
        let body = app
            .world_mut()
            .spawn((
                Name::new("HeroBody"),
                MorphWeights::new(vec![0.4; 11], None).unwrap(),
                ChildOf(actor),
            ))
            .id();
        let lashes = app
            .world_mut()
            .spawn((
                Name::new("Lashes_Main"),
                MorphWeights::new(vec![0.], None).unwrap(),
                ChildOf(actor),
            ))
            .id();
        app.update();
        for e in [body, lashes] {
            app.world_mut()
                .get_mut::<super::Blink>(e)
                .unwrap()
                .remaining = 0.125;
        }
        app.update();
        let face = app.world().get::<MorphWeights>(body).unwrap().weights();
        assert_eq!(face[..10], [0.4; 10]);
        assert!(face[10] > 0.99);
        assert_eq!(
            face[10],
            app.world().get::<MorphWeights>(lashes).unwrap().weights()[0]
        );
    }

    #[test]
    fn gait_cadence_tracks_travel_and_recovers_after_stopping() {
        let mut st = super::CharAnimState::new("test", Idle);
        for (v, clip, rate) in [(1.62, Walk, 1.18), (3., Jog, 2.85), (5.65, Sprint, 4.8)] {
            st.stride(v);
            assert_eq!(st.desired, clip);
            assert!((st.pace * rate - v).abs() < 0.001);
        }
        st.set_locomotion(Idle);
        assert_eq!(st.pace, 1.);
    }

    #[test]
    fn stride_matches_left_leg_across_speed_changes() {
        for prev in [Walk, Jog, Sprint] {
            for next in [Walk, Jog, Sprint] {
                let (p, phase) = prev.cycle().unwrap();
                let (q, other) = next.cycle().unwrap();
                let t = prev.match_stride(next, p * (phase + 2.)).unwrap();
                assert!((t - q * other).abs() < 0.0001);
                assert!(Idle.match_stride(next, t).is_none());
            }
        }
    }
}
