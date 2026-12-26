//! Animasi tidur sinematik di **Kos Putra**:
//! masuk kosan -> duduk & rebah di kasur -> gelap (rekap hari) -> bangun pagi!
use crate::{
    anims::{AnimClip, CharAnimState},
    district::{HOME_INTERACT_POS, KOS_POS, ground_height},
    motion::angle,
    state::{GamePhase, GameSession},
    world_view::{FollowCamera, Player},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// Ruang kamar Kos Putra tertutup terpisah jauh di bawah dunia agar bebas cahaya luar/hujan/fog.
const ROOM: Vec3 = Vec3::new(0.0, -32.0, 0.0);
const TOTAL_DURATION: f32 = 6.9;
const T_ENTER_END: f32 = 1.35;
const T_FADE_DARK: f32 = 3.50;
const T_APPLY_DAY: f32 = 4.25;
const T_DARK_END: f32 = 5.10;

#[derive(Resource, Default)]
pub struct SleepSeq {
    pub active: bool,
    pub timer: f32,
    pub day_applied: bool,
    pub frozen: bool,
    start_pos: Vec2,
}

impl SleepSeq {
    pub fn begin(&mut self, session: &mut GameSession, from: Vec2) {
        self.active = true;
        self.timer = 0.0;
        self.day_applied = false;
        self.frozen = false;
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
pub struct RoomFan;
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
        Ok("sleep_bed") => seq.jump_for_debug(3.05, &mut session),
        Ok("sleep_dark") => seq.jump_for_debug(4.35, &mut session),
        Ok("sleep_wake") => seq.jump_for_debug(5.95, &mut session),
        _ => {}
    }
    let floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.80, 0.72),
        perceptual_roughness: 0.42,
        ..default()
    });
    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.89, 0.82), // hijau mint lembut khas kosan Indonesia
        perceptual_roughness: 0.85,
        ..default()
    });
    let ceiling_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.90, 0.85),
        perceptual_roughness: 0.90,
        ..default()
    });
    let wood_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.22, 0.12),
        perceptual_roughness: 0.58,
        ..default()
    });
    let sheet_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.93, 0.93, 0.90),
        perceptual_roughness: 0.88,
        ..default()
    });
    let blanket_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.42, 0.52),
        perceptual_roughness: 0.90,
        ..default()
    });
    let guling_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.78, 0.64),
        perceptual_roughness: 0.85,
        ..default()
    });
    let lamp_shade = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.90, 0.65),
        emissive: LinearRgba::new(2.2, 1.5, 0.6, 1.0),
        ..default()
    });
    let win_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.13, 0.24),
        emissive: LinearRgba::new(0.10, 0.18, 0.36, 1.0),
        unlit: true,
        ..default()
    });
    let fan_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.82, 0.85),
        metallic: 0.35,
        perceptual_roughness: 0.45,
        ..default()
    });

    // Kotak kamar tertutup (4.8m x 4.2m x 2.9m)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.8, 0.12, 4.2))),
        MeshMaterial3d(floor_mat),
        Transform::from_translation(ROOM + Vec3::new(0.0, -0.06, 0.0)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.8, 0.12, 4.2))),
        MeshMaterial3d(ceiling_mat),
        Transform::from_translation(ROOM + Vec3::new(0.0, 2.90, 0.0)),
    ));
    for (size, pos) in [
        (Vec3::new(4.8, 2.9, 0.14), Vec3::new(0.0, 1.45, -2.10)),
        (Vec3::new(4.8, 2.9, 0.14), Vec3::new(0.0, 1.45, 2.10)),
        (Vec3::new(0.14, 2.9, 4.2), Vec3::new(-2.40, 1.45, 0.0)),
        (Vec3::new(0.14, 2.9, 4.2), Vec3::new(2.40, 1.45, 0.0)),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_translation(ROOM + pos),
        ));
    }

    // Pintu kayu kamar & bingkai
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.92, 2.08, 0.08))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(-1.15, 1.04, 1.98)),
    ));

    // Jendela kamar terlihat di dinding belakang kiri (warna berubah dari biru malam -> sinar pagi hangat saat bangun!)
    commands.spawn((
        RoomWindow,
        Mesh3d(meshes.add(Cuboid::new(1.06, 0.82, 0.06))),
        MeshMaterial3d(win_mat),
        Transform::from_translation(ROOM + Vec3::new(-0.62, 1.72, -1.99)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.05, 0.88, 0.08))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(-0.62, 1.72, -1.98)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.12, 0.05, 0.08))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(-0.62, 1.72, -1.98)),
    ));

    // Dipan kayu + kasur + sprei + selimut + bantal + GULING khas Indonesia!
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.24, 0.24, 2.04))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(1.42, 0.22, -0.58)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.24, 0.88, 0.10))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(1.42, 0.56, -1.60)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.16, 0.18, 1.96))),
        MeshMaterial3d(sheet_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(1.42, 0.43, -0.58)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.18, 0.06, 1.18))),
        MeshMaterial3d(blanket_mat),
        Transform::from_translation(ROOM + Vec3::new(1.42, 0.54, -0.18)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.62, 0.14, 0.36))),
        MeshMaterial3d(sheet_mat),
        Transform::from_translation(ROOM + Vec3::new(1.42, 0.58, -1.32)),
    ));
    // Guling panjang di sisi dalam kasur (sejajar dinding, tidak bertabrakan dengan kaki!)
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.10, 0.88))),
        MeshMaterial3d(guling_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(1.82, 0.60, -0.62))
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
    ));
    // Poster kalender & sajadah/karpet kecil khas kosan Indonesia
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.58, 0.72, 0.03))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.80, 0.68),
            perceptual_roughness: 0.75,
            ..default()
        })),
        Transform::from_translation(ROOM + Vec3::new(1.38, 1.68, -2.02)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.50, 0.22, 0.035))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.22, 0.20),
            perceptual_roughness: 0.75,
            ..default()
        })),
        Transform::from_translation(ROOM + Vec3::new(1.38, 1.90, -2.01)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.10, 0.02, 1.50))),
        MeshMaterial3d(guling_mat),
        Transform::from_translation(ROOM + Vec3::new(-0.02, 0.01, -0.45)),
    ));
    // Pindahkan jendela ke dinding belakang kanan atas agar tampak cahaya malam/pagi di kamera!
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.20, 0.96, 0.05))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(-0.62, 1.72, -2.02)),
    ));

    // Nakas + lampu tidur hangat
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.50, 0.54, 0.48))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(0.45, 0.27, -1.62)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.035, 0.22))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(0.45, 0.65, -1.62)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cone::new(0.16, 0.22))),
        MeshMaterial3d(lamp_shade),
        Transform::from_translation(ROOM + Vec3::new(0.45, 0.80, -1.62)),
    ));
    commands.spawn((
        RoomLamp,
        PointLight {
            color: Color::srgb(1.0, 0.82, 0.56),
            intensity: 18_000.0,
            range: 9.5,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(ROOM + Vec3::new(0.20, 1.85, -0.90)),
    ));

    // Meja kecil + kipas angin (muncul bila pemain punya kipas di kos!)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.05, 0.06, 0.52))),
        MeshMaterial3d(wood_mat.clone()),
        Transform::from_translation(ROOM + Vec3::new(-1.55, 0.72, -1.42)),
    ));
    for lx in [-2.00_f32, -1.10] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.06, 0.72, 0.46))),
            MeshMaterial3d(wood_mat.clone()),
            Transform::from_translation(ROOM + Vec3::new(lx, 0.36, -1.42)),
        ));
    }
    commands
        .spawn((
            RoomFan,
            Transform::from_translation(ROOM + Vec3::new(-0.25, 0.0, -1.55)),
            Visibility::Visible,
        ))
        .with_children(|f| {
            f.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.20, 0.06))),
                MeshMaterial3d(fan_mat.clone()),
                Transform::from_xyz(0.0, 0.03, 0.0),
            ));
            f.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.035, 1.05))),
                MeshMaterial3d(fan_mat.clone()),
                Transform::from_xyz(0.0, 0.55, 0.0),
            ));
            f.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.22, 0.08))),
                MeshMaterial3d(fan_mat),
                Transform::from_xyz(0.0, 1.12, 0.04)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ));
        });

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
pub fn update_sleep_cutscene(
    time: Res<Time>,
    mut seq: ResMut<SleepSeq>,
    mut session: ResMut<GameSession>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut player_q: Query<(&mut Transform, &mut Visibility, &mut CharAnimState), With<Player>>,
    mut cam_q: Query<&mut Transform, (With<FollowCamera>, Without<Player>)>,
    mut lamp_q: Query<&mut PointLight, With<RoomLamp>>,
    win_q: Query<&MeshMaterial3d<StandardMaterial>, With<RoomWindow>>,
    mut fan_q: Query<&mut Visibility, (With<RoomFan>, Without<Player>)>,
    mut overlay_q: Query<
        (&mut BackgroundColor, &mut Visibility),
        (With<SleepOverlay>, Without<Player>, Without<RoomFan>),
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

    if !seq.frozen {
        seq.timer += time.delta_secs().min(0.08);
    }
    let t = seq.timer;

    // Eksekusi pergantian hari tepat di puncak layar gelap!
    if t >= T_APPLY_DAY && !seq.day_applied {
        seq.day_applied = true;
        session.sleep_at_home("Tidur di Kos Putra");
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

    if let Ok(mut fvis) = fan_q.single_mut() {
        *fvis = if session.has_fan {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let morning = t >= T_APPLY_DAY;
    if let Ok(mut pl) = lamp_q.single_mut() {
        pl.color = if morning {
            Color::srgb(1.0, 0.94, 0.80)
        } else {
            Color::srgb(1.0, 0.78, 0.48)
        };
        pl.intensity = if morning { 34_000.0 } else { 18_000.0 };
    }
    if let Ok(mh) = win_q.single()
        && let Some(mut mat) = materials.get_mut(&mh.0)
    {
        if morning {
            mat.base_color = Color::srgb(0.98, 0.88, 0.62);
            mat.emissive = LinearRgba::new(2.2, 1.8, 1.0, 1.0);
        } else {
            mat.base_color = Color::srgb(0.06, 0.12, 0.25);
            mat.emissive = LinearRgba::new(0.08, 0.16, 0.34, 1.0);
        }
    }

    // Hitung alpha layar gelap + teks overlay
    let (fade, title, sub, text_alpha) = if t < T_ENTER_END {
        (ease((t - 0.75) / 0.55), "", "", 0.0)
    } else if t < T_FADE_DARK {
        (1.0 - ease((t - T_ENTER_END) / 0.55), "", "", 0.0)
    } else if t < T_DARK_END {
        let a_in = ease((t - T_FADE_DARK) / 0.50);
        let msg = if seq.day_applied {
            session.day_summary.as_str()
        } else {
            "Beristirahat untuk menyambut pagi baru..."
        };
        (
            a_in,
            if seq.day_applied {
                "Tidur nyenyak di Kos Putra"
            } else {
                "Mematikan lampu kamar..."
            },
            msg,
            ease((t - (T_FADE_DARK + 0.35)) / 0.40),
        )
    } else {
        let out = 1.0 - ease((t - T_DARK_END) / 0.65);
        (out, "Selamat pagi!", "Hari baru dimulai di Kos Putra.", out * 0.9)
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

    // Posisi pemain & kamera per fase: masuk kos -> tidur di kasur -> bangun pagi!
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
        anim.stride_filtered(1.4, time.delta_secs().max(0.016));
        ctf.translation = Vec3::new(KOS_POS.x + 2.8, 2.55, HOME_INTERACT_POS.y + 4.4);
        ctf.look_at(Vec3::new(KOS_POS.x, 1.35, KOS_POS.y + 1.8), Vec3::Y);
    } else if t < T_DARK_END {
        // Duduk di tepi kasur menghadap keluar (-X = +PI/2!) lalu rebah telentang di bantal (-Z)
        let lie = ease((t - 2.05) / 0.85);
        let sit_pos = ROOM + Vec3::new(0.76, 0.14, -0.58);
        let bed_pos = ROOM + Vec3::new(1.30, 0.60, 0.14);
        let supine = Quat::from_rotation_y(PI) * Quat::from_rotation_x(FRAC_PI_2);
        ptf.translation = sit_pos.lerp(bed_pos, lie);
        ptf.rotation = Quat::from_rotation_y(FRAC_PI_2).slerp(supine, lie);
        anim.set_locomotion(if lie > 0.45 {
            AnimClip::Idle
        } else {
            AnimClip::Sit
        });
        ctf.translation = ROOM + Vec3::new(-1.35, 1.92, 1.32);
        ctf.look_at(ROOM + Vec3::new(0.88, 0.92, -0.85), Vec3::Y);
    } else {
        // Bangun pagi: duduk menghadap keluar (-X = +PI/2!) lalu berdiri segar di karpet samping kasur!
        let rise = ease((t - T_DARK_END) / 0.90);
        let stand = ease((t - (T_DARK_END + 0.90)) / 0.70);
        let bed_pos = ROOM + Vec3::new(1.30, 0.60, 0.14);
        let sit_pos = ROOM + Vec3::new(0.76, 0.14, -0.58);
        let stand_pos = ROOM + Vec3::new(0.16, 0.02, -0.45);
        let supine = Quat::from_rotation_y(PI) * Quat::from_rotation_x(FRAC_PI_2);
        if stand <= 0.01 {
            ptf.translation = bed_pos.lerp(sit_pos, rise);
            ptf.rotation = supine.slerp(Quat::from_rotation_y(FRAC_PI_2), rise);
            anim.set_locomotion(AnimClip::Sit);
        } else {
            ptf.translation = sit_pos.lerp(stand_pos, stand);
            ptf.rotation = Quat::from_rotation_y(FRAC_PI_2).slerp(Quat::from_rotation_y(0.35), stand);
            anim.set_locomotion(AnimClip::Idle);
        }
        ctf.translation = ROOM + Vec3::new(-1.35, 1.90, 1.32);
        ctf.look_at(ROOM + Vec3::new(0.82, 0.98, -0.82), Vec3::Y);
    }
}
