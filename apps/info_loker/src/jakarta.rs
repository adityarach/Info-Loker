//! An independent practice trip. Local save coordinates and shift time never move.
use crate::{
    anims::{AnimClip, CharAnimState},
    corridor::EASTBOUND,
    effects::Machine,
    motion::Body,
    state::{GamePhase, GameSession},
    world_view::{FollowCamera, Player, PlayerAngkot},
};
use bevy::{gltf::GltfAssetLabel, prelude::*};

const ORIGIN: f32 = 800.;
const STOPS: [f32; 3] = [-46., 103., 260.];
const START: f32 = -133.;
fn road(x: f32) -> f32 {
    let i = EASTBOUND
        .partition_point(|p| p.0 < x)
        .clamp(1, EASTBOUND.len() - 1);
    let (a, b) = EASTBOUND[i - 1];
    let (c, d) = EASTBOUND[i];
    b + (x - a) * (d - b) / (c - a)
}
fn pose(x: f32, side: f32, slip: f32) -> Transform {
    let slope = (road(x + 4.) - road(x - 4.)) / 8.;
    Transform::from_xyz(ORIGIN + x, 0.026, road(x) + side).with_rotation(Quat::from_rotation_y(
        -std::f32::consts::FRAC_PI_2 - (slope + slip).atan(),
    ))
}

#[derive(Component)]
pub struct District;
#[derive(Component)]
pub struct Flow {
    x: f32,
    side: f32,
    speed: f32,
}
#[derive(Component)]
pub struct StopMarker(usize);
#[derive(Component)]
pub struct TripText;

#[derive(Resource)]
pub struct Lesson {
    active: bool,
    x: f32,
    lane: f32,
    slip: f32,
    speed: f32,
    served: usize,
    dwell: f32,
}
impl Default for Lesson {
    fn default() -> Self {
        Self {
            active: false,
            x: START,
            lane: -2.12,
            slip: 0.,
            speed: 0.,
            served: 0,
            dwell: 0.,
        }
    }
}
impl Lesson {
    fn step(&mut self, dt: f32, accel: f32, steer: f32, brake: bool) {
        let Some(&goal) = STOPS.get(self.served) else {
            return;
        };
        let desired = if brake {
            0.
        } else {
            accel * if accel > 0. { 15. } else { 4. }
        };
        let force = if brake {
            10.
        } else if accel == 0. {
            2.3
        } else {
            4.1
        };
        self.speed += (desired - self.speed).clamp(-force * dt, force * dt);
        let next = self.x + self.speed * dt;
        self.x = next.clamp(START - 6., goal + 13.);
        if self.x != next {
            self.speed = 0.;
        }
        let side = (self.lane + steer * dt * (self.speed.abs() * 0.4).min(2.8)).clamp(-3.85, -1.97);
        let yaw = (side - self.lane) / dt.max(0.001) / self.speed.abs().max(6.);
        self.slip += (yaw - self.slip) * (1. - (-9. * dt).exp());
        self.lane = side;
        if (self.x - goal).abs() <= 4. && self.lane <= -2.78 && self.speed.abs() < 0.35 {
            self.dwell += dt;
            if self.dwell >= 1. {
                self.served += 1;
                self.dwell = 0.;
                self.speed = 0.;
            }
        } else {
            self.dwell = 0.;
        }
    }
    fn message(&self) -> String {
        let Some(&goal) = STOPS.get(self.served) else {
            return "Latihan selesai  ·  3/3 halte\nSemua penumpang terlayani. [R] ulang atau [Esc] kembali ke peta.".into();
        };
        let d = goal - self.x;
        let hint = if d < -4. {
            "Terlewat. Tahan [S] untuk mundur ke kotak kuning."
        } else if self.dwell > 0. {
            "Tahan rem sebentar agar penumpang naik."
        } else if self.lane > -2.78 {
            "Sambil melaju, tekan [A] untuk merapat ke kiri."
        } else if d < self.speed.powi(2) / 20. + 3.6 {
            "Tahan [Spasi] untuk berhenti di kotak kuning."
        } else {
            "Ikuti lajur kiri ke halte bertanda kuning."
        };
        format!(
            "Halte {}/3   ·   {:.0} m   ·   {:.0} km/jam\n{hint}",
            self.served + 1,
            d.abs(),
            self.speed.abs() * 3.6
        )
    }
}

pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let scene = |name: &str| {
        WorldAssetRoot(
            assets.load(GltfAssetLabel::Scene(0).from_asset(format!("models/kota/{name}.glb"))),
        )
    };
    let palm = assets.load(GltfAssetLabel::Scene(0).from_asset("models/nature/palm_1.glb"));
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.72, 0.035),
        unlit: true,
        ..default()
    });
    let cone = meshes.add(Cone::new(0.65, 1.3));
    commands
        .spawn((District, Transform::default(), Visibility::Hidden))
        .with_children(|root| {
            root.spawn((scene("simatupang"), Transform::from_xyz(ORIGIN, 0., 0.)));
            let plate = meshes.add(Rectangle::new(5.34, 1.9));
            for (i, x) in [-80., 60., 215.].into_iter().enumerate() {
                let material = materials.add(StandardMaterial {
                    base_color_texture: Some(assets.load(format!("textures/halte_{i}.png"))),
                    unlit: true,
                    ..default()
                });
                root.spawn((
                    Mesh3d(plate.clone()),
                    MeshMaterial3d(material),
                    Transform::from_xyz(ORIGIN + x - 0.112, 5.965, road(x) - 2.60)
                        .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
                ));
            }
            for (i, x) in STOPS.iter().enumerate() {
                root.spawn((
                    StopMarker(i),
                    Mesh3d(cone.clone()),
                    MeshMaterial3d(gold.clone()),
                    Transform::from_xyz(ORIGIN + x, 3.6, road(*x) - 3.42)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
                ));
            }
            for i in 0..34 {
                let x = -171. + i as f32 * 15.6;
                if (-34.0..46.).contains(&x) || STOPS.iter().any(|q| (q - x).abs() < 8.) {
                    continue;
                }
                root.spawn((
                    WorldAssetRoot(palm.clone()),
                    Transform::from_xyz(ORIGIN + x, 0.14, road(x) - 7.62)
                        .with_scale(Vec3::splat(0.91 + (i % 4) as f32 * 0.07))
                        .with_rotation(Quat::from_rotation_y(x)),
                ));
            }
            let tree = assets.load(GltfAssetLabel::Scene(0).from_asset("models/kota/beringin.glb"));
            for i in 0..42 {
                let x = -181. + i as f32 * 13.2;
                if (-38.0..46.).contains(&x) {
                    continue;
                }
                root.spawn((
                    WorldAssetRoot(tree.clone()),
                    Transform::from_xyz(ORIGIN + x, -0.11, road(x) + 11.4)
                        .with_scale(Vec3::splat(0.97 + 0.18 * (i % 3) as f32))
                        .with_rotation(Quat::from_rotation_y(x)),
                ));
            }
            let drv_models: &[(&str, &str)] = &[
                ("man_casual", "models/kota/npc_man_casual.glb"),
                ("bapak_peci", "models/kota/npc_bapak_peci.glb"),
                ("woman_casual", "models/kota/npc_woman_casual.glb"),
                ("man_ojol", "models/kota/npc_man_ojol.glb"),
                ("ibu_hijab", "models/kota/npc_ibu_hijab.glb"),
                ("man_flanel", "models/kota/npc_man_flanel.glb"),
                ("woman_batik", "models/kota/npc_woman_batik.glb"),
                ("man_suit", "models/kota/npc_man_suit.glb"),
                ("woman_hijab_muda", "models/kota/npc_woman_hijab_muda.glb"),
                ("man_santai", "models/kota/npc_man_santai.glb"),
            ];
            for i in 0..18 {
                let x = START - 152. + (i / 2) as f32 * 37. + (i % 2) as f32 * 17.;
                let side = if i % 2 == 0 { 1. } else { 3.7 };
                let (drv_key, drv_path) = drv_models[i % drv_models.len()];
                const FLEET: [&str; 6] = [
                    "mobil_bakpao",
                    "mobil_hatch_sport",
                    "mobil_ev_kompak",
                    "mobil_suv_kotak",
                    "mobil_mpv_mewah",
                    "mobil_ev_mpv",
                ];
                root.spawn((
                    scene(FLEET[i % FLEET.len()]),
                    Body::Van,
                    Machine::car(),
                    Flow {
                        x,
                        side,
                        speed: if side > 2. { 14. } else { 10. },
                    },
                    pose(x, side, 0.),
                ))
                .with_children(|car| {
                    // Pengemudi RHD terlihat jelas di balik kaca transparan lalu lintas koridor!
                    car.spawn((
                        CharAnimState::new(drv_key, AnimClip::Drive),
                        Transform::from_translation(crate::parking::car_seat_for_variant(
                            i % FLEET.len(),
                        )),
                        Visibility::Inherited,
                    ))
                    .with_children(|d| {
                        d.spawn((
                            WorldAssetRoot(
                                assets.load(GltfAssetLabel::Scene(0).from_asset(drv_path)),
                            ),
                            Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                        ));
                    });
                });
            }
        });
}

type CamFilter = (
    With<FollowCamera>,
    Without<Flow>,
    Without<PlayerAngkot>,
    Without<Player>,
);
type PlayerDriveFilter = (
    With<Player>,
    Without<Flow>,
    Without<PlayerAngkot>,
    Without<District>,
    Without<StopMarker>,
);
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    session: Res<GameSession>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut lesson: ResMut<Lesson>,
    mut district: Single<&mut Visibility, With<District>>,
    mut stops: Query<(&StopMarker, &mut Visibility), Without<District>>,
    mut bus: Single<&mut Transform, (With<PlayerAngkot>, Without<Flow>, Without<Player>)>,
    mut player_q: Query<(&mut Transform, &mut Visibility, &mut CharAnimState), PlayerDriveFilter>,
    mut cars: Query<
        (&mut Flow, &mut Transform),
        (
            Without<PlayerAngkot>,
            Without<Player>,
            Without<FollowCamera>,
        ),
    >,
    mut camera: Single<&mut Transform, CamFilter>,
    mut labels: Query<&mut Text, With<TripText>>,
) {
    if session.phase != GamePhase::Jakarta {
        if lesson.active {
            **district = Visibility::Hidden;
            lesson.active = false;
        }
        return;
    }
    if !lesson.active || keys.just_pressed(KeyCode::KeyR) {
        *lesson = Lesson {
            active: true,
            ..default()
        };
        **district = Visibility::Visible;
    }
    let dt = time.delta_secs().min(0.08);
    let down = |k| if keys.pressed(k) { 1. } else { 0. };
    lesson.step(
        dt,
        down(KeyCode::KeyW) - down(KeyCode::KeyS),
        down(KeyCode::KeyD) - down(KeyCode::KeyA),
        keys.pressed(KeyCode::Space),
    );
    let x = lesson.x;
    **bus = pose(x, lesson.lane, lesson.slip);
    if let Ok((mut ptf, mut pvis, mut anim)) = player_q.single_mut() {
        *pvis = Visibility::Visible;
        ptf.translation = bus.transform_point(crate::parking::VAN_SEAT);
        ptf.rotation = bus.rotation;
        anim.set_locomotion(AnimClip::Drive);
    }
    for (mut car, mut tf) in &mut cars {
        car.x = x + ((car.x + dt * car.speed - x + 166.5).rem_euclid(333.) - 166.5);
        *tf = pose(car.x, car.side, 0.);
    }
    for (stop, mut vis) in &mut stops {
        *vis = if stop.0 == lesson.served {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if std::env::var("INFO_LOKER_DEBUG").as_deref() == Ok("jakarta_driver") {
        let bx = ORIGIN + x;
        let bz = road(x) + lesson.lane;
        // Ambil sudut depan-kiri dari trotoar agar bebas halangan mobil di lajur kanan!
        camera.translation = Vec3::new(bx + 3.6, 1.98, bz - 2.35);
        camera.look_at(Vec3::new(bx + 0.6, 1.36, bz + 0.25), Vec3::Y);
    } else {
        camera.translation = Vec3::new(ORIGIN + x - 8., 3.95, road(x - 8.) + lesson.lane);
        camera.look_at(
            Vec3::new(ORIGIN + x + 6., 1.14, road(x + 6.) + lesson.lane),
            Vec3::Y,
        );
    }
    for mut text in &mut labels {
        text.set_if_neq(Text(lesson.message()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_corridor_requires_three_controlled_stops() {
        let mut lesson = Lesson::default();
        for (i, x) in STOPS.into_iter().enumerate() {
            for _ in 0..1800 {
                let remaining = x - lesson.x;
                let brake = remaining < lesson.speed.powi(2) / 20. + 1.;
                lesson.step(1. / 60., 1., -1., brake);
                if lesson.served > i {
                    break;
                }
            }
            assert_eq!(lesson.served, i + 1);
            assert!((lesson.x - x).abs() < 4.);
            assert_eq!(lesson.speed, 0.);
        }
    }
}
