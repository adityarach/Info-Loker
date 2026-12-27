//! Animasi tidur sinematik di **Kos Putra** memakai model Blender `kos_room.glb`
//! (furniture beveled/melengkung, kalender Indonesia, guling, laptop, kipas berputar, gorden bergoyang):
//! masuk kosan -> duduk & rebah di kasur (bebas clipping tumit) -> gelap (rekap hari) -> bangun pagi!
use crate::{
    anims::{AnimClip, CharAnimState},
    district::{HOME_INTERACT_POS, KOS_POS, ground_height},
    motion::angle,
    state::{GamePhase, GameSession},
    world_view::{FollowCamera, Player},
};
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// Ruang kamar Kos Putra tertutup terpisah jauh di bawah dunia agar bebas cahaya luar/hujan/fog.
const ROOM: Vec3 = Vec3::new(0.0, -32.0, 0.0);
const TOTAL_DURATION: f32 = 7.4;
const T_ENTER_END: f32 = 1.40;
const T_FADE_DARK: f32 = 3.70;
const T_APPLY_DAY: f32 = 4.50;
const T_DARK_END: f32 = 5.35;

#[derive(Resource, Default)]
pub struct SleepSeq {
    pub active: bool,
    pub timer: f32,
    pub day_applied: bool,
    pub frozen: bool,
    pub start_hour: f32,
    pub is_nap: bool,
    start_pos: Vec2,
}

impl SleepSeq {
    pub fn begin(&mut self, session: &mut GameSession, from: Vec2) {
        let h = session.clock_h.rem_euclid(24.0);
        self.active = true;
        self.timer = 0.0;
        self.day_applied = false;
        self.frozen = false;
        self.start_hour = h;
        self.is_nap = (6.0..18.0).contains(&h);
        self.start_pos = from;
        session.driving_angkot = false;
        session.driving_ambulans = false;
        session.phase = GamePhase::Sleeping;
    }

    pub fn jump_for_debug(&mut self, t: f32, session: &mut GameSession) {
        self.active = true;
        self.timer = t;
        self.day_applied = t >= T_APPLY_DAY;
        self.frozen = true;
        self.start_hour = session.clock_h.rem_euclid(24.0);
        self.is_nap = false;
        self.start_pos = HOME_INTERACT_POS;
        session.phase = GamePhase::Sleeping;
        if self.day_applied {
            session.day_summary =
                "Hari 1 (Tidur di Kos Putra): tunai langsung Rp 14.000 - hidup Rp 15.000 = -Rp 1.000"
                    .into();
            session.run.day = session.run.day.max(2);
        }
    }
}

#[derive(Component)]
pub struct RoomLamp;
#[derive(Component)]
pub struct RoomWindow;
#[derive(Component)]
pub struct RoomFanPart;
#[derive(Component)]
pub struct RoomFanHead;
#[derive(Component)]
pub struct RoomFanBlades;
#[derive(Component)]
pub struct RoomCurtain(f32);
#[derive(Component)]
pub struct SleepOverlay;
#[derive(Component)]
pub struct SleepTitle;
#[derive(Component)]
pub struct SleepSub;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn setup_kos_bedroom(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut seq: ResMut<SleepSeq>,
    mut session: ResMut<GameSession>,
) {
    match std::env::var("INFO_LOKER_DEBUG").as_deref() {
        Ok("sleep_bed") => {
            session.clock_h = 21.5;
            seq.jump_for_debug(3.25, &mut session);
        }
        Ok("sleep_day") => {
            session.clock_h = 11.5;
            seq.jump_for_debug(3.25, &mut session);
            seq.is_nap = true;
        }
        Ok("sleep_dark") => {
            session.clock_h = 21.5;
            seq.jump_for_debug(4.65, &mut session);
        }
        Ok("sleep_wake") => {
            session.clock_h = 21.5;
            seq.jump_for_debug(6.15, &mut session);
        }
        _ => {}
    }

    // Muat kamar Kos Putra hasil pahatan Blender `kos_room.glb`
    commands.spawn((
        WorldAssetRoot(
            asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/kos_room.glb")),
        ),
        Transform::from_translation(ROOM),
        Visibility::Visible,
    ));

    // Panel kaca jendela terpisah agar cahaya malam -> pagi bisa berubah halus secara dinamis!
    let win_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.12, 0.25),
        emissive: LinearRgba::new(0.08, 0.16, 0.34, 1.0),
        unlit: true,
        ..default()
    });
    commands.spawn((
        RoomWindow,
        Mesh3d(meshes.add(Cuboid::new(1.12, 0.84, 0.04))),
        MeshMaterial3d(win_mat),
        Transform::from_translation(ROOM + Vec3::new(-0.62, 1.72, -1.99)),
    ));
    // Palang kayu tipis tengah jendela
    let mullion_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.19, 0.11),
        perceptual_roughness: 0.50,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.045, 0.84, 0.055))),
        MeshMaterial3d(mullion_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(-0.62, 1.72, -1.97)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.12, 0.045, 0.055))),
        MeshMaterial3d(mullion_mat),
        Transform::from_translation(ROOM + Vec3::new(-0.62, 1.72, -1.97)),
    ));

    // Cahaya hangat lampu tidur di atas nakas
    commands.spawn((
        RoomLamp,
        PointLight {
            color: Color::srgb(1.0, 0.80, 0.52),
            intensity: 26_000.0,
            range: 9.5,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(ROOM + Vec3::new(0.44, 1.18, -1.35)),
    ));

    // Overlay fade hitam + teks tidur nyenyak / bangun pagi
    let bold: Handle<Font> = asset_server.load("fonts/Poppins-Bold.ttf");
    let body: Handle<Font> = asset_server.load("fonts/Poppins-Regular.ttf");
    commands
        .spawn((
            SleepOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(12.0),
                ..default()
            },
            GlobalZIndex(90),
            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.0)),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                SleepTitle,
                Text::new(""),
                TextFont {
                    font: FontSource::Handle(bold),
                    font_size: FontSize::Px(28.0),
                    ..default()
                },
                TextColor(Color::srgba(1.0, 0.94, 0.78, 0.0)),
                TextLayout::justify(Justify::Center),
            ));
            root.spawn((
                SleepSub,
                Text::new(""),
                TextFont {
                    font: FontSource::Handle(body),
                    font_size: FontSize::Px(14.5),
                    ..default()
                },
                TextColor(Color::srgba(0.86, 0.90, 0.92, 0.0)),
                TextLayout::justify(Justify::Center),
                Node {
                    max_width: Val::Px(640.0),
                    ..default()
                },
            ));
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn animate_room_props(
    mut commands: Commands,
    time: Res<Time>,
    seq: Res<SleepSeq>,
    session: Res<GameSession>,
    added_names: Query<(Entity, &Name), Added<Name>>,
    mut fan_vis_q: Query<&mut Visibility, With<RoomFanPart>>,
    mut fan_head_q: Query<
        &mut Transform,
        (
            With<RoomFanHead>,
            Without<RoomFanBlades>,
            Without<RoomCurtain>,
        ),
    >,
    mut fan_blades_q: Query<
        &mut Transform,
        (
            With<RoomFanBlades>,
            Without<RoomFanHead>,
            Without<RoomCurtain>,
        ),
    >,
    mut curtain_q: Query<
        (&RoomCurtain, &mut Transform),
        (Without<RoomFanHead>, Without<RoomFanBlades>),
    >,
) {
    for (ent, name) in &added_names {
        match name.as_str() {
            "FanStand" => {
                commands.entity(ent).insert(RoomFanPart);
            }
            "FanHead" => {
                commands.entity(ent).insert((RoomFanPart, RoomFanHead));
            }
            "FanBlades" => {
                commands.entity(ent).insert(RoomFanBlades);
            }
            "CurtainL" => {
                commands.entity(ent).insert(RoomCurtain(0.0));
            }
            "CurtainR" => {
                commands.entity(ent).insert(RoomCurtain(1.7));
            }
            _ => {}
        }
    }
    if !seq.active {
        return;
    }
    let elapsed = time.elapsed_secs();
    let fan_vis = if session.has_fan {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut v in &mut fan_vis_q {
        *v = fan_vis;
    }
    if session.has_fan {
        for mut tf in &mut fan_head_q {
            tf.rotation = Quat::from_rotation_y((elapsed * 0.95).sin() * 0.36);
        }
        for mut tf in &mut fan_blades_q {
            tf.rotation = Quat::from_rotation_z(elapsed * 18.0);
        }
    }
    for (curtain, mut tf) in &mut curtain_q {
        tf.rotation = Quat::from_rotation_x((elapsed * 1.15 + curtain.0).sin() * 0.032);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_sleep_cutscene(
    time: Res<Time>,
    mut seq: ResMut<SleepSeq>,
    mut session: ResMut<GameSession>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut player_q: Query<(&mut Transform, &mut Visibility, &mut CharAnimState), With<Player>>,
    mut cam_q: Query<&mut Transform, (With<FollowCamera>, Without<Player>)>,
    mut lamp_q: Query<&mut PointLight, With<RoomLamp>>,
    win_q: Query<&MeshMaterial3d<StandardMaterial>, With<RoomWindow>>,
    mut overlay_q: Query<
        (&mut BackgroundColor, &mut Visibility),
        (With<SleepOverlay>, Without<Player>),
    >,
    mut title_q: Query<(&mut Text, &mut TextColor), (With<SleepTitle>, Without<SleepSub>)>,
    mut sub_q: Query<(&mut Text, &mut TextColor), (With<SleepSub>, Without<SleepTitle>)>,
) {
    if !seq.active {
        if let Ok((mut bg, mut vis)) = overlay_q.single_mut() {
            bg.0 = Color::srgba(0.02, 0.03, 0.05, 0.0);
            *vis = Visibility::Hidden;
        }
        return;
    }

    let elapsed = time.elapsed_secs();
    let dt = time.delta_secs().min(0.08);
    if !seq.frozen {
        seq.timer += dt;
    }
    let t = seq.timer;

    // Eksekusi pergantian hari (malam) atau istirahat siang (+2,5 jam)!
    if t >= T_APPLY_DAY && !seq.day_applied {
        seq.day_applied = true;
        if seq.is_nap {
            session.daytime_nap();
        } else {
            session.sleep_at_home("Tidur di Kos Putra");
        }
    }

    // Selesai bangun pagi -> kembali ke halaman depan Kos Putra!
    if !seq.frozen && t >= TOTAL_DURATION {
        seq.active = false;
        session.phase = GamePhase::Playing;
        if let Ok((mut ptf, mut pvis, mut anim)) = player_q.single_mut() {
            let p = HOME_INTERACT_POS;
            ptf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
            ptf.rotation = Quat::from_rotation_y(0.0);
            *pvis = Visibility::Visible;
            anim.set_locomotion(AnimClip::Idle);
        }
        session.player_pos = HOME_INTERACT_POS;
        session.player_yaw = 0.0;
        if let Ok((mut bg, mut vis)) = overlay_q.single_mut() {
            bg.0 = Color::srgba(0.02, 0.03, 0.05, 0.0);
            *vis = Visibility::Hidden;
        }
        return;
    }

    let after_apply = t >= T_APPLY_DAY;
    let room_h = if after_apply {
        if seq.is_nap {
            session.clock_h.rem_euclid(24.0)
        } else {
            7.0
        }
    } else {
        seq.start_hour
    };
    let is_day = (6.0..16.25).contains(&room_h);
    let is_dusk = (16.25..18.5).contains(&room_h);
    if let Ok(mut pl) = lamp_q.single_mut() {
        let flicker = (elapsed * 5.2).sin() * 750.0;
        if is_day {
            pl.color = Color::srgb(0.98, 0.97, 0.94);
            pl.intensity = 18_000.0;
        } else if is_dusk {
            pl.color = Color::srgb(1.0, 0.72, 0.44);
            pl.intensity = 28_000.0 + flicker * 0.5;
        } else {
            pl.color = Color::srgb(1.0, 0.78, 0.48);
            pl.intensity = 25_000.0 + flicker;
        }
    }
    if let Ok(mh) = win_q.single()
        && let Some(mut mat) = materials.get_mut(&mh.0)
    {
        if is_day {
            mat.base_color = Color::srgb(0.68, 0.85, 1.0);
            mat.emissive = LinearRgba::new(1.5, 2.0, 2.6, 1.0);
        } else if is_dusk {
            mat.base_color = Color::srgb(0.98, 0.62, 0.34);
            mat.emissive = LinearRgba::new(2.2, 1.15, 0.45, 1.0);
        } else {
            mat.base_color = Color::srgb(0.06, 0.12, 0.25);
            mat.emissive = LinearRgba::new(0.08, 0.16, 0.34, 1.0);
        }
    }

    // Hitung alpha layar gelap + teks overlay
    let (fade, title, sub, text_alpha) = if t < T_ENTER_END {
        (ease((t - 0.80) / 0.55), "", "", 0.0)
    } else if t < T_FADE_DARK {
        (1.0 - ease((t - T_ENTER_END) / 0.55), "", "", 0.0)
    } else if t < T_DARK_END {
        let a_in = ease((t - T_FADE_DARK) / 0.50);
        let msg = if seq.day_applied {
            if seq.is_nap {
                session.toast.as_str()
            } else {
                session.day_summary.as_str()
            }
        } else if seq.is_nap {
            "Memulihkan tenaga sejenak..."
        } else {
            "Beristirahat untuk menyambut pagi baru..."
        };
        (
            a_in,
            if seq.is_nap {
                "Istirahat siang di Kos Putra"
            } else if seq.day_applied {
                "Tidur nyenyak di Kos Putra"
            } else {
                "Mematikan lampu kamar..."
            },
            msg,
            ease((t - (T_FADE_DARK + 0.35)) / 0.40),
        )
    } else {
        let out = 1.0 - ease((t - T_DARK_END) / 0.65);
        if seq.is_nap {
            (
                out,
                "Segar kembali!",
                "Energi terisi — siap lanjut aktivitas.",
                out * 0.9,
            )
        } else {
            (
                out,
                "Selamat pagi!",
                "Hari baru dimulai di Kos Putra.",
                out * 0.9,
            )
        }
    };

    if let Ok((mut bg, mut vis)) = overlay_q.single_mut() {
        *vis = if fade > 0.01 || text_alpha > 0.01 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        bg.0 = Color::srgba(0.02, 0.03, 0.05, fade);
    }
    if let Ok((mut tt, mut tc)) = title_q.single_mut() {
        tt.set_if_neq(Text::new(title));
        *tc = TextColor(Color::srgba(1.0, 0.94, 0.78, text_alpha));
    }
    if let Ok((mut st, mut sc)) = sub_q.single_mut() {
        st.set_if_neq(Text::new(sub));
        *sc = TextColor(Color::srgba(0.86, 0.90, 0.92, text_alpha));
    }

    // Koreografi halus pemain & kamera drift lembut (bebas kaku & bebas clipping tumit!)
    let (Ok((mut ptf, mut pvis, mut anim)), Ok(mut ctf)) =
        (player_q.single_mut(), cam_q.single_mut())
    else {
        return;
    };
    *pvis = Visibility::Visible;

    if t < T_ENTER_END {
        let u = ease(t / T_ENTER_END);
        let door = Vec2::new(KOS_POS.x, KOS_POS.y + 2.3);
        let p = seq.start_pos.lerp(door, u);
        ptf.translation = Vec3::new(p.x, ground_height(p.x, p.y), p.y);
        let dir = (door - seq.start_pos).normalize_or_zero();
        if dir.length_squared() > 0.01 {
            ptf.rotation = Quat::from_rotation_y(angle(dir));
        }
        anim.stride_filtered(1.4, dt.max(0.016));
        ctf.translation = Vec3::new(KOS_POS.x + 2.8 - u * 0.4, 2.50, HOME_INTERACT_POS.y + 4.3);
        ctf.look_at(Vec3::new(KOS_POS.x, 1.35, KOS_POS.y + 1.8), Vec3::Y);
    } else if t < T_DARK_END {
        let lie = ease((t - 2.15) / 0.85);
        let breath = if lie >= 0.95 {
            (elapsed * 2.1).sin() * 0.010
        } else {
            0.0
        };
        let sit_pos = ROOM + Vec3::new(0.76, 0.14, -0.58);
        // Y=0.68 agar kedua tumit/sepatu tetap bersih di atas selimut biru (tidak menembus!)
        let bed_pos = ROOM + Vec3::new(1.36, 0.68 + breath, 0.16);
        let supine = Quat::from_rotation_y(PI) * Quat::from_rotation_x(FRAC_PI_2);
        // Gerak busur angkat kaki mulus ke atas kasur sebelum rebah telentang
        let mut p = sit_pos.lerp(bed_pos, lie);
        p.y += (PI * lie).sin() * 0.10;
        ptf.translation = p;
        ptf.rotation = Quat::from_rotation_y(FRAC_PI_2).slerp(supine, lie);
        anim.set_locomotion(if lie > 0.45 {
            AnimClip::Idle
        } else {
            AnimClip::Sit
        });
        let drift = (t - T_ENTER_END) * 0.08;
        ctf.translation = ROOM + Vec3::new(-1.38 + drift, 1.92, 1.36 - drift * 0.5);
        ctf.look_at(ROOM + Vec3::new(0.78, 0.92, -0.92), Vec3::Y);
    } else {
        let rise = ease((t - T_DARK_END) / 0.90);
        let stand = ease((t - (T_DARK_END + 0.90)) / 0.75);
        let bed_pos = ROOM + Vec3::new(1.36, 0.68, 0.16);
        let sit_pos = ROOM + Vec3::new(0.76, 0.14, -0.58);
        let stand_pos = ROOM + Vec3::new(0.14, 0.02, -0.44);
        let supine = Quat::from_rotation_y(PI) * Quat::from_rotation_x(FRAC_PI_2);
        if stand <= 0.01 {
            let mut p = bed_pos.lerp(sit_pos, rise);
            p.y += (PI * rise).sin() * 0.08;
            ptf.translation = p;
            ptf.rotation = supine.slerp(Quat::from_rotation_y(FRAC_PI_2), rise);
            anim.set_locomotion(AnimClip::Sit);
        } else {
            ptf.translation = sit_pos.lerp(stand_pos, stand);
            ptf.rotation =
                Quat::from_rotation_y(FRAC_PI_2).slerp(Quat::from_rotation_y(0.35), stand);
            anim.set_locomotion(AnimClip::Idle);
        }
        let drift = (t - T_DARK_END) * 0.08;
        ctf.translation = ROOM + Vec3::new(-1.36 + drift, 1.90, 1.36 - drift * 0.4);
        ctf.look_at(ROOM + Vec3::new(0.74, 0.96, -0.88), Vec3::Y);
    }
}
