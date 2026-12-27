//! Vehicle signals follow actual travel, including coasting, stopping and reversing.
use crate::{
    motion::Body,
    sfx::{SfxKind, SfxQueue},
    state::{GamePhase, GameSession},
    world_view::{ParkState, ParkableMotor},
};
use bevy::prelude::*;

#[derive(Component)]
pub struct Machine {
    variant: Option<usize>,
    previous: Option<Vec3>,
    travel: f32,
    speed: f32,
    brake: f32,
    puff: f32,
    beam: bool,
    on: bool,
    modeled_lamps: bool,
    lamps: Option<(Handle<StandardMaterial>, Handle<StandardMaterial>)>,
}

impl Machine {
    pub fn van() -> Self {
        Self {
            variant: None,
            previous: None,
            travel: 0.,
            speed: 0.,
            brake: 0.,
            puff: 0.,
            beam: false,
            on: false,
            modeled_lamps: false,
            lamps: None,
        }
    }
    /// Mobil penumpang hasil pahatan yang sudah memiliki lampu depan/belakang terpadu di GLB.
    pub fn car() -> Self {
        Self {
            modeled_lamps: true,
            ..Self::van()
        }
    }
    pub fn bike(index: usize) -> Self {
        Self {
            variant: Some(index),
            ..Self::van()
        }
    }
    fn electric(&self) -> bool {
        self.variant == Some(1)
    }
    fn geometry(&self) -> (Vec3, Vec3, Vec3) {
        let Some(i) = self.variant else {
            return (
                Vec3::new(0.658, 0.884, -2.154),
                Vec3::new(0.752, 0.765, 2.156),
                Vec3::new(0.61, 0.235, 2.18),
            );
        };
        let wheelbase = [0.645, 0.645, 0.615, 0.8, 0.615][i];
        let cruiser = i == 3;
        let head = if cruiser {
            Vec3::new(0., 0.904, -0.582)
        } else {
            Vec3::new(0., 1., if i == 1 { -0.538 } else { -0.526 })
        };
        let pipe = if cruiser {
            Vec3::new(0.19, 0.245, 0.88)
        } else {
            Vec3::new(0.17, 0.33, 0.80)
        };
        (head, Vec3::new(0., 0.651, wheelbase + 0.174), pipe)
    }
}

#[derive(Component)]
pub struct Hub(Entity, bool);

#[derive(Component)]
pub struct Beam(Entity);
#[derive(Component)]
pub struct Vapour(f32);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    mut commands: Commands,
    time: Res<Time>,
    session: Res<GameSession>,
    keys: Res<ButtonInput<KeyCode>>,
    mut sounds: ResMut<SfxQueue>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut vehicles: Query<(
        Entity,
        &Transform,
        &Body,
        &mut Machine,
        Option<&ParkableMotor>,
    )>,
    names: Query<(Entity, &Name), Added<Name>>,
    parents: Query<&ChildOf>,
    mut wheels: Query<(&Hub, &mut Transform), Without<Machine>>,
    mut beams: Query<(&Beam, &mut SpotLight)>,
    mut particles: Query<(Entity, &mut Transform, &mut Vapour), (Without<Machine>, Without<Hub>)>,
    mut smoke: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    mut manual: Local<bool>,
) {
    for (id, name) in &names {
        if (name.starts_with("Wheel_") || name.as_str() == "Stand")
            && let Some(root) = parents.iter_ancestors(id).find(|p| vehicles.contains(*p))
        {
            commands
                .entity(id)
                .insert(Hub(root, name.as_str() == "Stand"));
        }
    }
    let lesson = session.phase == GamePhase::Jakarta;
    let playing = session.phase == GamePhase::Playing || lesson;
    let dt = time.delta_secs().clamp(0.0001, 0.08);
    let dark = !(6.0..17.8).contains(&session.clock_h.rem_euclid(24.));
    let driving = lesson || session.driving_angkot || session.driving_ambulans;
    if !driving {
        *manual = false
    }
    if playing && driving && keys.just_pressed(KeyCode::KeyN) {
        *manual = !*manual
    }
    let mut horn = playing && keys.just_pressed(KeyCode::KeyJ);
    for (id, tf, body, mut m, bike) in &mut vehicles {
        if tf.translation.x > 350. && !lesson {
            continue;
        }
        let van = m.variant.is_none();
        let (head, tail, pipe) = m.geometry();
        if m.lamps.is_none() {
            let front = mats.add(Color::srgb(1., 0.94, 0.77));
            let back = mats.add(Color::srgb(0.77, 0.035, 0.017));
            let lens = if m.modeled_lamps {
                None
            } else {
                Some(meshes.add(Sphere::new(1.).mesh().ico(2).unwrap()))
            };
            commands.entity(id).with_children(|root| {
                if let Some(lens) = lens {
                    for side in if van { &[-1., 1.][..] } else { &[1.][..] } {
                        let mirror = Vec3::new(*side, 1., 1.);
                        for (pos, mat, size) in [
                            (
                                head,
                                &front,
                                if van {
                                    Vec3::new(0.15, 0.067, 0.012)
                                } else {
                                    Vec3::new(0.077, 0.05, 0.012)
                                },
                            ),
                            (
                                tail,
                                &back,
                                if van {
                                    Vec3::new(0.058, 0.068, 0.012)
                                } else {
                                    Vec3::new(0.074, 0.028, 0.01)
                                },
                            ),
                        ] {
                            root.spawn((
                                Mesh3d(lens.clone()),
                                MeshMaterial3d(mat.clone()),
                                Transform::from_translation(pos * mirror).with_scale(size),
                            ));
                        }
                    }
                }
                root.spawn((
                    Beam(id),
                    SpotLight {
                        color: Color::srgb(1., 0.9, 0.72),
                        intensity: 0.,
                        range: 23.,
                        inner_angle: 0.22,
                        outer_angle: 0.51,
                        ..default()
                    },
                    Transform::from_xyz(0., head.y, head.z - 0.12)
                        .with_rotation(Quat::from_rotation_x(-0.115)),
                ));
            });
            m.lamps = Some((front, back));
        }
        let driven = (*body == Body::Angkot && (lesson || session.driving_angkot))
            || (*body == Body::Ambulance && session.driving_ambulans);
        let active = driven
            || bike.map_or(*body == Body::Van, |b| {
                !b.pending() && b.state != ParkState::Parked
            });
        let near = session.player_pos.distance(tf.translation.xz());
        if horn
            && (driven
                || (!driving && !van && near < 2.4 && !bike.is_some_and(ParkableMotor::pending)))
        {
            sounds
                .0
                .push(if van { SfxKind::Horn } else { SfxKind::Beep });
            horn = false;
        }
        let offset = tf.translation - m.previous.replace(tf.translation).unwrap_or(tf.translation);
        let distance = if offset.length_squared() < 4. {
            offset.dot(*tf.forward())
        } else {
            0.
        };
        if playing {
            m.travel += distance;
            if !active {
                m.brake = 0.;
            }
            let speed = distance.abs() / dt;
            if active && (m.speed - speed > dt * 1.1 || (driven && keys.pressed(KeyCode::Space))) {
                m.brake = 0.42;
            } else {
                m.brake = (m.brake - dt).max(0.)
            }
            m.speed = speed;
            if active && !m.on && near < 12. && (driven || bike.is_some()) {
                sounds.0.push(if m.electric() {
                    SfxKind::Electric
                } else {
                    SfxKind::Ignition
                });
            }
            m.on = active;
            m.puff -= dt;
            if active && !m.electric() && m.puff <= 0. && near < 23. && (speed > 0.15 || driven) {
                m.puff = if speed > 0.5 { 0.16 } else { 0.44 };
                let (shape, mat) = smoke.get_or_insert_with(|| {
                    (
                        meshes.add(Sphere::new(1.).mesh().ico(1).unwrap()),
                        mats.add(StandardMaterial {
                            base_color: Color::srgba(0.61, 0.64, 0.67, 0.098),
                            alpha_mode: AlphaMode::Blend,
                            ..default()
                        }),
                    )
                });
                commands.spawn((
                    Mesh3d(shape.clone()),
                    MeshMaterial3d(mat.clone()),
                    Vapour(0.),
                    Transform::from_translation(tf.transform_point(pipe))
                        .with_scale(Vec3::splat(0.035)),
                ));
            }
        }
        m.beam = active && (dark || (driven && *manual));
        if let Some((f, b)) = &m.lamps {
            if let Some(mut mat) = mats.get_mut(f) {
                mat.emissive = LinearRgba::new(1., 0.89, 0.6, 1.)
                    * if m.beam {
                        7.
                    } else if active && !van {
                        1.4
                    } else {
                        0.
                    };
            }
            if let Some(mut mat) = mats.get_mut(b) {
                mat.emissive = LinearRgba::new(1., 0.013, 0.004, 1.)
                    * if m.brake > 0. {
                        6.
                    } else if m.beam {
                        1.4
                    } else {
                        0.
                    };
            }
        }
    }
    for (hub, mut tf) in &mut wheels {
        if let Ok((_, _, _, m, _)) = vehicles.get(hub.0) {
            tf.rotation = if hub.1 {
                Quat::from_rotation_x(if m.on { -1.15 } else { 0. })
            } else {
                Quat::from_rotation_x(-m.travel / tf.translation.y.max(0.1))
            };
        }
    }
    for (beam, mut lamp) in &mut beams {
        lamp.intensity = if vehicles.get(beam.0).is_ok_and(|(_, _, _, m, _)| m.beam) {
            208_000.
        } else {
            0.
        };
    }
    if playing {
        for (id, mut tf, mut age) in &mut particles {
            age.0 += dt;
            if age.0 > 0.52 {
                commands.entity(id).despawn();
                continue;
            }
            tf.translation.y += dt * 0.37;
            tf.translation.x += dt * 0.16;
            tf.scale = Vec3::splat(0.035 + age.0 * 0.22);
        }
    }
}
