//! GTA 5 / FiveM-style 3D Character Creator ("DUKCAPIL · Studio Foto Warga Baru").
//! Uses realistic CC0 MPFB2 / MakeHuman GLBs (`hero_creator_male.glb` & `hero_creator_female.glb`)
//! with live glTF `MorphWeights` (10 facial sliders), modular hair/brows/glasses/clothes toggling,
//! PBR tinting, 3-point Dukcapil mugshot studio lighting, mouse drag-to-orbit, and disk persistence.

use crate::anims::{AnimClip, CharAnimState};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession};
use crate::world_view::{FollowCamera, Player};
use bevy::gltf::GltfAssetLabel;
use bevy::input::mouse::MouseMotion;
use bevy::mesh::morph::MorphWeights;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use bevy::world_serialization::WorldAssetRoot;
use il_platform::Storage;
use std::f32::consts::PI;

/// Studio terpisah jauh di bawah dunia (aman dari hujan, kabut, lalu lintas & kamar Kos Putra).
pub const STUDIO: Vec3 = Vec3::new(0.0, -32.0, 42.0);
pub const MALE_GLB: &str = "models/kota/hero_creator_male.glb";
pub const FEMALE_GLB: &str = "models/kota/hero_creator_female.glb";

pub const SKIN_TONES: [(&str, [f32; 3]); 6] = [
    ("Sawo Matang", [0.88, 0.74, 0.60]),
    ("Kuning Langsat", [0.98, 0.88, 0.76]),
    ("Cerah", [1.04, 0.96, 0.90]),
    ("Olive Hangat", [0.84, 0.72, 0.56]),
    ("Cokelat", [0.68, 0.52, 0.39]),
    ("Eksotis Gelap", [0.48, 0.34, 0.25]),
];

pub const EYE_COLORS: [(&str, [f32; 3]); 5] = [
    ("Cokelat Tua", [1.00, 0.96, 0.94]),
    ("Cokelat Madu", [1.14, 0.96, 0.72]),
    ("Hitam Pekat", [0.62, 0.58, 0.56]),
    ("Abu-abu", [0.86, 0.92, 1.00]),
    ("Hijau Hazel", [0.78, 1.05, 0.82]),
];

pub const HAIR_COLORS: [(&str, [f32; 3]); 7] = [
    ("Hitam", [0.72, 0.68, 0.66]),
    ("Cokelat Tua", [1.05, 0.82, 0.64]),
    ("Cokelat Hangat", [1.35, 0.92, 0.56]),
    ("Auburn", [1.45, 0.68, 0.44]),
    ("Pirang", [1.85, 1.56, 0.98]),
    ("Perak", [2.10, 2.10, 2.16]),
    ("Putih Salju", [2.55, 2.55, 2.60]),
];

pub const TOP_COLORS: [(&str, [f32; 3]); 8] = [
    ("Krem", [0.92, 0.87, 0.77]),
    ("Putih", [0.98, 0.98, 0.96]),
    ("Hitam", [0.16, 0.17, 0.19]),
    ("Navy", [0.18, 0.26, 0.44]),
    ("Hijau Army", [0.28, 0.38, 0.26]),
    ("Maroon", [0.54, 0.16, 0.18]),
    ("Abu-abu", [0.56, 0.58, 0.62]),
    ("Kuning Mustard", [0.88, 0.68, 0.22]),
];

pub const BOTTOM_COLORS: [(&str, [f32; 3]); 6] = [
    ("Charcoal", [0.34, 0.36, 0.40]),
    ("Hitam", [0.14, 0.14, 0.16]),
    ("Denim Biru", [0.24, 0.48, 0.98]),
    ("Khaki", [1.08, 0.88, 0.56]),
    ("Olive", [0.46, 0.62, 0.34]),
    ("Abu Muda", [0.88, 0.90, 0.92]),
];

pub const SHOE_COLORS: [(&str, [f32; 3]); 4] = [
    ("Default", [1.0, 1.0, 1.0]),
    ("Hitam", [0.28, 0.28, 0.30]),
    ("Cokelat", [0.62, 0.40, 0.26]),
    ("Putih", [1.35, 1.35, 1.35]),
];

pub const MORPH_LABELS: [&str; 10] = [
    "Lebar Rahang",
    "Panjang Dagu",
    "Dagu Maju",
    "Tulang Pipi",
    "Volume Pipi",
    "Lebar Hidung",
    "Lengkung Hidung",
    "Panjang Hidung",
    "Tebal Bibir",
    "Tinggi Alis",
];

pub const MALE_HAIRS: [&str; 6] = [
    "Klimis Pendek",
    "Gondrong Wolf",
    "Pendek Rapi",
    "Modern Layer",
    "Bob Sedang",
    "Botak",
];

pub const FEMALE_HAIRS: [&str; 6] = [
    "Panjang Lurus",
    "Bob Klasik",
    "Kuncir Kuda",
    "Bob Poni",
    "Pendek Chic",
    "Tanpa Rambut",
];

pub const MALE_TOPS: [&str; 3] = ["Kaos Santai", "Kemeja Polo", "Sweater Rajut"];
pub const FEMALE_TOPS: [&str; 3] = ["Kaos Rapi", "Kaos Santai", "Sweater Rajut"];
pub const BOTTOMS: [&str; 3] = ["Celana Kargo", "Chino Rapi", "Celana Pendek"];
pub const SHOES: [&str; 2] = ["Sneakers", "Boots Kulit"];
pub const BROWS: [&str; 2] = ["Alis Tebal", "Alis Melengkung"];
pub const BEARDS: [&str; 2] = ["Bersih", "Kumis"];
pub const GLASSES: [&str; 3] = ["Tanpa", "Kotak Bening", "Bulat Klasik"];

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct HeroAppearance {
    pub female: bool,
    pub skin_idx: usize,
    pub eye_idx: usize,
    pub hair_idx: usize,
    pub hair_color_idx: usize,
    pub brow_idx: usize,
    pub beard_idx: usize,
    pub glasses_idx: usize,
    pub top_idx: usize,
    pub top_color_idx: usize,
    pub bottom_idx: usize,
    pub bottom_color_idx: usize,
    pub shoes_idx: usize,
    pub shoes_color_idx: usize,
    pub morphs: [f32; 10],
}

impl Default for HeroAppearance {
    fn default() -> Self {
        Self {
            female: false,
            skin_idx: 0,
            eye_idx: 0,
            hair_idx: 0,
            hair_color_idx: 0,
            brow_idx: 0,
            beard_idx: 0,
            glasses_idx: 0,
            top_idx: 0,
            top_color_idx: 0,
            bottom_idx: 0,
            bottom_color_idx: 0,
            shoes_idx: 0,
            shoes_color_idx: 0,
            morphs: [0.0; 10],
        }
    }
}

impl HeroAppearance {
    pub fn model_key(&self) -> &'static str {
        if self.female {
            "hero_creator_female"
        } else {
            "hero_creator_male"
        }
    }

    pub fn model_path(&self) -> &'static str {
        if self.female { FEMALE_GLB } else { MALE_GLB }
    }

    pub fn storage_key(slot: u8) -> String {
        format!("hero_appearance_slot_{slot}")
    }

    pub fn serialize(&self) -> String {
        let m: Vec<String> = self.morphs.iter().map(|v| format!("{v:.2}")).collect();
        format!(
            "v1|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            if self.female { 1 } else { 0 },
            self.skin_idx,
            self.eye_idx,
            self.hair_idx,
            self.hair_color_idx,
            self.brow_idx,
            self.beard_idx,
            self.glasses_idx,
            self.top_idx,
            self.top_color_idx,
            self.bottom_idx,
            self.bottom_color_idx,
            self.shoes_idx,
            self.shoes_color_idx,
            m.join(",")
        )
    }

    pub fn deserialize(raw: &str) -> Option<Self> {
        let parts: Vec<&str> = raw.trim().split('|').collect();
        if parts.len() != 16 || parts[0] != "v1" {
            return None;
        }
        let u = |i: usize, cap: usize| parts[i].parse::<usize>().ok().map(|v| v % cap);
        let mut morphs = [0.0_f32; 10];
        let mp: Vec<&str> = parts[15].split(',').collect();
        if mp.len() == 10 {
            for (i, s) in mp.iter().enumerate() {
                if let Ok(v) = s.parse::<f32>() {
                    morphs[i] = v.clamp(0.0, 1.0);
                }
            }
        }
        Some(Self {
            female: parts[1] == "1",
            skin_idx: u(2, SKIN_TONES.len())?,
            eye_idx: u(3, EYE_COLORS.len())?,
            hair_idx: u(4, 6)?,
            hair_color_idx: u(5, HAIR_COLORS.len())?,
            brow_idx: u(6, BROWS.len())?,
            beard_idx: u(7, BEARDS.len())?,
            glasses_idx: u(8, GLASSES.len())?,
            top_idx: u(9, 3)?,
            top_color_idx: u(10, TOP_COLORS.len())?,
            bottom_idx: u(11, BOTTOMS.len())?,
            bottom_color_idx: u(12, BOTTOM_COLORS.len())?,
            shoes_idx: u(13, SHOES.len())?,
            shoes_color_idx: u(14, SHOE_COLORS.len())?,
            morphs,
        })
    }

    pub fn load(storage: &impl Storage, slot: u8) -> Self {
        storage
            .read_string(&Self::storage_key(slot))
            .ok()
            .flatten()
            .and_then(|s| Self::deserialize(&s))
            .unwrap_or_default()
    }

    pub fn save(&self, storage: &mut impl Storage, slot: u8, debug_mode: bool) {
        if debug_mode {
            return;
        }
        let _ = storage.write_string(&Self::storage_key(slot), &self.serialize());
    }

    pub fn randomize(&mut self, seed: u64) {
        let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut next = || -> usize {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            (s >> 32) as usize
        };
        self.skin_idx = next() % SKIN_TONES.len();
        self.eye_idx = next() % EYE_COLORS.len();
        self.hair_idx = next() % 5; // keep visible hair on randomize
        self.hair_color_idx = next() % 4; // natural Indonesian palette weighted
        self.brow_idx = next() % BROWS.len();
        self.beard_idx = if self.female { 0 } else { next() % BEARDS.len() };
        self.glasses_idx = if next() % 3 == 0 { 1 + next() % 2 } else { 0 };
        self.top_idx = next() % 3;
        self.top_color_idx = next() % TOP_COLORS.len();
        self.bottom_idx = next() % BOTTOMS.len();
        self.bottom_color_idx = next() % BOTTOM_COLORS.len();
        self.shoes_idx = next() % SHOES.len();
        self.shoes_color_idx = next() % SHOE_COLORS.len();
        for v in &mut self.morphs {
            *v = ((next() % 7 + next() % 7) as f32) * 0.045;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CreatorTab {
    #[default]
    Identitas,
    Wajah,
    Rambut,
    Busana,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CreatorCamView {
    #[default]
    Wajah,
    Setengah,
    Penuh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CreatorReturn {
    #[default]
    Menu,
    StartRoulette,
    Playing,
}

#[derive(Resource, Default)]
pub struct CreatorState {
    pub tab: CreatorTab,
    pub cam_view: CreatorCamView,
    pub orbit_yaw: f32,
    pub return_to: CreatorReturn,
    pub last_gender: Option<bool>,
    pub rev: u64,
    pub ui_rev: u64,
    pub ui_phase_active: bool,
    pub dragging: bool,
    pub initialized_for_slot: Option<u8>,
}

impl CreatorState {
    pub fn open(&mut self, ret: CreatorReturn, session: &mut GameSession) {
        self.return_to = ret;
        self.orbit_yaw = 0.0;
        self.cam_view = CreatorCamView::Wajah;
        self.rev = self.rev.wrapping_add(1);
        session.phase = GamePhase::CharCreator;
    }
}

#[derive(Component)]
pub struct CreatorHero;
#[derive(Component)]
pub struct CreatorModelSlot;
#[derive(Component)]
pub struct PlayerModelSlot;
#[derive(Component)]
pub struct CreatorUiRoot;

#[derive(Clone, Copy)]
enum CreatorCmd {
    Tab(CreatorTab),
    Cam(CreatorCamView),
    Gender(bool),
    Cycle(Field, i8),
    Morph(usize, f32),
    Randomize,
    Reset,
    SaveAndExit,
    Cancel,
}

#[derive(Clone, Copy)]
enum Field {
    Skin,
    Eye,
    Hair,
    HairColor,
    Brow,
    Beard,
    Glasses,
    Top,
    TopColor,
    Bottom,
    BottomColor,
    Shoes,
    ShoesColor,
}

fn wrap(cur: usize, delta: i8, len: usize) -> usize {
    ((cur as i32 + delta as i32).rem_euclid(len as i32)) as usize
}

pub fn setup_creator_studio(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    session: Res<GameSession>,
    mut appearance: ResMut<HeroAppearance>,
    mut cstate: ResMut<CreatorState>,
) {
    // Muat tampilan hero yang tersimpan pada slot aktif (kecuali debug mode).
    if !session.debug_mode {
        *appearance = HeroAppearance::load(&session.storage, session.save_slot);
    }
    cstate.initialized_for_slot = Some(session.save_slot);

    // Override mode debug agar screenshot otomatis bisa memverifikasi Creator & morph.
    let dbg = std::env::var("INFO_LOKER_DEBUG").unwrap_or_default();
    match dbg.as_str() {
        "creator_male" => {
            *appearance = HeroAppearance::default();
            cstate.cam_view = CreatorCamView::Wajah;
            cstate.tab = CreatorTab::Identitas;
            cstate.orbit_yaw = 0.08;
        }
        "creator_alt" => {
            *appearance = HeroAppearance {
                female: false,
                skin_idx: 3,
                eye_idx: 1,
                hair_idx: 1,
                hair_color_idx: 0,
                brow_idx: 0,
                beard_idx: 0,
                glasses_idx: 1,
                top_idx: 1,
                top_color_idx: 3,
                bottom_idx: 1,
                bottom_color_idx: 3,
                shoes_idx: 1,
                shoes_color_idx: 2,
                morphs: [0.45, 0.30, 0.35, 0.40, 0.15, 0.25, 0.20, 0.30, 0.25, 0.35],
            };
            cstate.cam_view = CreatorCamView::Setengah;
            cstate.tab = CreatorTab::Busana;
            cstate.orbit_yaw = -0.34;
        }
        "creator_sweater" | "creator_shorts" => {
            *appearance = HeroAppearance {
                female: dbg == "creator_shorts",
                top_idx: 2,
                top_color_idx: 4,
                bottom_idx: 2,
                bottom_color_idx: 2,
                ..default()
            };
            cstate.cam_view = CreatorCamView::Penuh;
            cstate.tab = CreatorTab::Busana;
            cstate.orbit_yaw = -0.36;
        }
        "creator_full" => {
            *appearance = HeroAppearance::default();
            cstate.cam_view = CreatorCamView::Penuh;
            cstate.tab = CreatorTab::Wajah;
            cstate.orbit_yaw = 0.22;
        }
        "creator_female" => {
            *appearance = HeroAppearance {
                female: true,
                skin_idx: 1,
                eye_idx: 0,
                hair_idx: 0,
                hair_color_idx: 1,
                brow_idx: 1,
                top_idx: 0,
                top_color_idx: 5,
                bottom_idx: 0,
                bottom_color_idx: 2,
                shoes_idx: 0,
                shoes_color_idx: 3,
                ..default()
            };
            cstate.cam_view = CreatorCamView::Setengah;
            cstate.tab = CreatorTab::Rambut;
            cstate.orbit_yaw = -0.18;
        }
        _ => {}
    }

    // Dinding tinggi badan "DUKCAPIL · KOTA GEMAH RIPAH" (menghadap +Z)
    let wall_tex: Handle<Image> = asset_server.load("textures/dukcapil_wall.png");
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(2.8, 2.4))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(wall_tex),
            perceptual_roughness: 0.90,
            ..default()
        })),
        Transform::from_translation(STUDIO + Vec3::new(0.0, 1.20, -1.05)),
    ));

    // Ruangan studio tertutup penuh (belakang, samping, atap, depan belakang kamera)
    // agar bebas 100% dari kebocoran langit/kota di balik panel maupun tepi dinding
    let side_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.13, 0.16),
        perceptual_roughness: 0.94,
        ..default()
    });
    for (pos, size) in [
        (Vec3::new(0.0, 1.50, -1.14), Vec3::new(5.8, 3.3, 0.12)),
        (Vec3::new(0.0, 1.50, 4.45), Vec3::new(5.8, 3.3, 0.12)),
        (Vec3::new(-2.85, 1.50, 1.68), Vec3::new(0.12, 3.3, 5.7)),
        (Vec3::new(2.85, 1.50, 1.68), Vec3::new(0.12, 3.3, 5.7)),
        (Vec3::new(0.0, 3.10, 1.68), Vec3::new(5.8, 0.12, 5.7)),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(side_mat.clone()),
            Transform::from_translation(STUDIO + pos),
        ));
    }

    // Lantai beton halus + pijakan plinth bundar tipis
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(5.8, 0.1, 5.7))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.23, 0.25),
            perceptual_roughness: 0.72,
            ..default()
        })),
        Transform::from_translation(STUDIO + Vec3::new(0.0, -0.05, 1.68)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.72, 0.03))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.34, 0.36),
            perceptual_roughness: 0.55,
            metallic: 0.12,
            ..default()
        })),
        Transform::from_translation(STUDIO + Vec3::new(0.0, 0.015, 0.0)),
    ));

    // Pencahayaan studio 3-titik seimbang (key hangat, fill sejuk, rim belakang)
    for (offset, color, intensity, range) in [
        (Vec3::new(1.35, 2.15, 1.85), Color::srgb(1.0, 0.94, 0.86), 88_000.0, 9.0),
        (Vec3::new(-1.55, 1.75, 1.55), Color::srgb(0.84, 0.92, 1.0), 42_000.0, 9.0),
        (Vec3::new(-0.45, 2.35, -0.65), Color::srgb(0.92, 0.96, 1.0), 55_000.0, 8.0),
        (Vec3::new(0.20, 1.45, 2.40), Color::srgb(1.0, 0.98, 0.95), 36_000.0, 8.0),
    ] {
        commands.spawn((
            PointLight {
                color,
                intensity,
                range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(STUDIO + offset),
        ));
    }

    // Spawn karakter preview di studio (menghadap +Z ke kamera!)
    let model_key = appearance.model_key();
    let model_path = appearance.model_path();
    commands
        .spawn((
            CreatorHero,
            CharAnimState::new(model_key, AnimClip::Idle),
            Transform::from_translation(STUDIO + Vec3::new(0.0, 0.03, 0.0)),
            Visibility::Visible,
        ))
        .with_children(|root| {
            root.spawn((
                CreatorModelSlot,
                WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model_path))),
                Transform::IDENTITY,
            ));
        });
    cstate.last_gender = Some(appearance.female);
    cstate.rev = 1;

    // Container UI layar Character Creator (dibangun ulang hanya saat state berubah)
    commands.spawn((
        CreatorUiRoot,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        Visibility::Hidden,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn handle_creator_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_btn: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut session: ResMut<GameSession>,
    mut appearance: ResMut<HeroAppearance>,
    mut cstate: ResMut<CreatorState>,
    mut sfx: ResMut<SfxQueue>,
) {
    if session.phase != GamePhase::CharCreator {
        cstate.dragging = false;
        return;
    }
    let dt = time.delta_secs();
    if keys.pressed(KeyCode::KeyQ) || keys.pressed(KeyCode::ArrowLeft) {
        cstate.orbit_yaw -= 1.8 * dt;
    }
    if keys.pressed(KeyCode::KeyE) || keys.pressed(KeyCode::ArrowRight) {
        cstate.orbit_yaw += 1.8 * dt;
    }
    let mut drag_dx = 0.0;
    for ev in mouse_motion.read() {
        drag_dx += ev.delta.x;
    }
    if mouse_btn.pressed(MouseButton::Right) || mouse_btn.pressed(MouseButton::Left) {
        // Jangan putar saat sedang klik tombol di panel kiri; orbit saat geser area kanan studio
        cstate.orbit_yaw += drag_dx * 0.0085;
    }
    if keys.just_pressed(KeyCode::Digit1) {
        cstate.cam_view = CreatorCamView::Wajah;
        cstate.rev = cstate.rev.wrapping_add(1);
    } else if keys.just_pressed(KeyCode::Digit2) {
        cstate.cam_view = CreatorCamView::Setengah;
        cstate.rev = cstate.rev.wrapping_add(1);
    } else if keys.just_pressed(KeyCode::Digit3) {
        cstate.cam_view = CreatorCamView::Penuh;
        cstate.rev = cstate.rev.wrapping_add(1);
    } else if keys.just_pressed(KeyCode::Enter) {
        apply_creator_cmd(CreatorCmd::SaveAndExit, &mut appearance, &mut cstate, &mut session, &mut sfx);
    } else if keys.just_pressed(KeyCode::Escape) {
        apply_creator_cmd(CreatorCmd::Cancel, &mut appearance, &mut cstate, &mut session, &mut sfx);
    }
}

fn apply_creator_cmd(
    cmd: CreatorCmd,
    appearance: &mut HeroAppearance,
    cstate: &mut CreatorState,
    session: &mut GameSession,
    sfx: &mut SfxQueue,
) {
    match cmd {
        CreatorCmd::Tab(t) => cstate.tab = t,
        CreatorCmd::Cam(v) => cstate.cam_view = v,
        CreatorCmd::Gender(fem) => {
            appearance.female = fem;
            if fem {
                appearance.beard_idx = 0;
            }
        }
        CreatorCmd::Cycle(field, d) => match field {
            Field::Skin => appearance.skin_idx = wrap(appearance.skin_idx, d, SKIN_TONES.len()),
            Field::Eye => appearance.eye_idx = wrap(appearance.eye_idx, d, EYE_COLORS.len()),
            Field::Hair => appearance.hair_idx = wrap(appearance.hair_idx, d, 6),
            Field::HairColor => {
                appearance.hair_color_idx = wrap(appearance.hair_color_idx, d, HAIR_COLORS.len())
            }
            Field::Brow => appearance.brow_idx = wrap(appearance.brow_idx, d, BROWS.len()),
            Field::Beard => {
                if !appearance.female {
                    appearance.beard_idx = wrap(appearance.beard_idx, d, BEARDS.len());
                }
            }
            Field::Glasses => appearance.glasses_idx = wrap(appearance.glasses_idx, d, GLASSES.len()),
            Field::Top => appearance.top_idx = wrap(appearance.top_idx, d, 3),
            Field::TopColor => {
                appearance.top_color_idx = wrap(appearance.top_color_idx, d, TOP_COLORS.len())
            }
            Field::Bottom => appearance.bottom_idx = wrap(appearance.bottom_idx, d, BOTTOMS.len()),
            Field::BottomColor => {
                appearance.bottom_color_idx =
                    wrap(appearance.bottom_color_idx, d, BOTTOM_COLORS.len())
            }
            Field::Shoes => appearance.shoes_idx = wrap(appearance.shoes_idx, d, SHOES.len()),
            Field::ShoesColor => {
                appearance.shoes_color_idx = wrap(appearance.shoes_color_idx, d, SHOE_COLORS.len())
            }
        },
        CreatorCmd::Morph(i, delta) => {
            if let Some(v) = appearance.morphs.get_mut(i) {
                *v = (*v + delta).clamp(0.0, 1.0);
            }
        }
        CreatorCmd::Randomize => {
            let seed = session.rng.next_u64() ^ cstate.rev.wrapping_mul(0x9E37_79B9);
            appearance.randomize(seed);
        }
        CreatorCmd::Reset => {
            let fem = appearance.female;
            *appearance = HeroAppearance {
                female: fem,
                ..default()
            };
            cstate.orbit_yaw = 0.0;
        }
        CreatorCmd::SaveAndExit => {
            let (slot, dbg) = (session.save_slot, session.debug_mode);
        appearance.save(&mut session.storage, slot, dbg);
            session.toast = "Penampilan warga disimpan!".into();
            sfx.0.push(SfxKind::Cash);
            match cstate.return_to {
                CreatorReturn::StartRoulette => session.begin_roulette(),
                CreatorReturn::Menu => session.phase = GamePhase::Menu,
                CreatorReturn::Playing => session.phase = GamePhase::Playing,
            }
            cstate.rev = cstate.rev.wrapping_add(1);
            return;
        }
        CreatorCmd::Cancel => {
            session.phase = match cstate.return_to {
                CreatorReturn::Playing => GamePhase::Playing,
                _ => GamePhase::Menu,
            };
            sfx.0.push(SfxKind::Click);
            cstate.rev = cstate.rev.wrapping_add(1);
            return;
        }
    }
    cstate.rev = cstate.rev.wrapping_add(1);
    sfx.0.push(SfxKind::Click);
}

type PlayerRigFilter = (With<Player>, Without<CreatorHero>);

/// Sinkronkan pergantian gender (male <-> female GLB) dan terapkan morph/warna/visibilitas LIVE
/// baik ke hero preview di Studio Dukcapil maupun ke `Player` di kota!
#[allow(clippy::too_many_arguments)]
pub fn sync_hero_appearance(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut session: ResMut<GameSession>,
    mut appearance: ResMut<HeroAppearance>,
    mut cstate: ResMut<CreatorState>,
    mut creator_q: Query<(Entity, &mut Transform, &mut CharAnimState), With<CreatorHero>>,
    mut player_q: Query<(Entity, &mut CharAnimState), PlayerRigFilter>,
    creator_slot_q: Query<Entity, With<CreatorModelSlot>>,
    player_slot_q: Query<Entity, With<PlayerModelSlot>>,
    children_q: Query<&Children>,
    names_q: Query<&Name>,
    mut vis_q: Query<&mut Visibility>,
    mut morph_q: Query<&mut MorphWeights>,
    mat_q: Query<Ref<MeshMaterial3d<StandardMaterial>>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Jika slot save berubah di Menu Utama, muat appearance milik slot itu
    if !session.debug_mode && cstate.initialized_for_slot != Some(session.save_slot) {
        *appearance = HeroAppearance::load(&session.storage, session.save_slot);
        cstate.initialized_for_slot = Some(session.save_slot);
        cstate.rev = cstate.rev.wrapping_add(1);
    }

    // Terapkan baju yang baru dibeli / dipakai dari Toko SakuOS secara langsung ke 3D hero!
    if let Some(outfit_idx) = session.pending_outfit.take()
        && let Some(item) = crate::state::OUTFIT_ITEMS.get(outfit_idx)
    {
        appearance.top_idx = item.top_idx;
        appearance.top_color_idx = item.top_color_idx;
        appearance.bottom_idx = item.bottom_idx;
        appearance.bottom_color_idx = item.bottom_color_idx;
        let (slot, dbg) = (session.save_slot, session.debug_mode);
        appearance.save(&mut session.storage, slot, dbg);
        cstate.rev = cstate.rev.wrapping_add(1);
    }

    // Orbit karakter preview di studio
    if let Ok((_, mut ctf, _)) = creator_q.single_mut() {
        ctf.rotation = Quat::from_rotation_y(cstate.orbit_yaw);
    }

    // Tukar model GLB bila gender berubah
    if cstate.last_gender != Some(appearance.female) {
        cstate.last_gender = Some(appearance.female);
        let key = appearance.model_key();
        let path = appearance.model_path();
        if let Ok((ce, _, mut anim)) = creator_q.single_mut() {
            for e in &creator_slot_q {
                commands.entity(e).despawn();
            }
            anim.model_key = key;
            anim.current = None;
            commands.entity(ce).with_children(|root| {
                root.spawn((
                    CreatorModelSlot,
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::IDENTITY,
                ));
            });
        }
        if let Ok((pe, mut anim)) = player_q.single_mut() {
            for e in &player_slot_q {
                commands.entity(e).despawn();
            }
            anim.model_key = key;
            anim.current = None;
            commands.entity(pe).with_children(|root| {
                root.spawn((
                    PlayerModelSlot,
                    WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
                    Transform::from_rotation(Quat::from_rotation_y(PI)),
                ));
            });
        }
    }

    // Terapkan visibilitas part, MorphWeights wajah, dan warna PBR setiap frame saat scene baru masuk / berubah
    let roots: Vec<Entity> = creator_slot_q
        .iter()
        .chain(player_slot_q.iter())
        .collect();
    for root in roots {
        for entity in children_q.iter_descendants(root) {
            // 1. Toggle modular meshes by exact Blender node name
            if let Ok(name) = names_q.get(entity) {
                let n = name.as_str();
                let show = if n == "BareLegs" {
                    Some(appearance.bottom_idx == 2)
                } else if n == "BareArms" {
                    Some(appearance.top_idx != 2)
                } else if let Some(idx) = n.strip_prefix("Hair_").and_then(|s| s.parse::<usize>().ok()) {
                    Some(idx == appearance.hair_idx)
                } else if let Some(idx) = n.strip_prefix("Brow_").and_then(|s| s.parse::<usize>().ok()) {
                    Some(idx == appearance.brow_idx)
                } else if let Some(idx) = n.strip_prefix("Beard_").and_then(|s| s.parse::<usize>().ok()) {
                    Some(!appearance.female && appearance.beard_idx == idx + 1)
                } else if let Some(idx) = n.strip_prefix("Glasses_").and_then(|s| s.parse::<usize>().ok()) {
                    Some(appearance.glasses_idx == idx + 1)
                } else if let Some(idx) = n.strip_prefix("Top_").and_then(|s| s.parse::<usize>().ok()) {
                    Some(idx == appearance.top_idx)
                } else if let Some(idx) = n.strip_prefix("Bottom_").and_then(|s| s.parse::<usize>().ok()) {
                    Some(idx == appearance.bottom_idx)
                } else if let Some(idx) = n.strip_prefix("Shoes_").and_then(|s| s.parse::<usize>().ok()) {
                    Some(idx == appearance.shoes_idx)
                } else {
                    None
                };
                if let Some(v) = show
                    && let Ok(mut vis) = vis_q.get_mut(entity)
                {
                    let want = if v {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                    if *vis != want {
                        *vis = want;
                    }
                }
            }

            // 2. Drive 10 live facial morph targets on HeroBody!
            if let Ok(mut mw) = morph_q.get_mut(entity)
                && mw.weights().len() >= 10
                && mw.weights().iter().zip(appearance.morphs).any(|(a,b)| (*a-b).abs() > 0.002)
            {
                let ws = mw.weights_mut();
                for (i, w) in ws.iter_mut().enumerate().take(10) {
                    let target = appearance.morphs[i];
                    if (*w - target).abs() > 0.002 {
                        *w = target;
                    }
                }
            }

            // 3. Apply live PBR tinting by material category (determined via parent node name)
            if let Ok(mh) = mat_q.get(entity) {
                // The studio and the street use the same skin, 32m apart.
                // Keep all parts of the two hero rigs together, including
                // sleeves outside the bind-pose bounds.
                if mh.is_added() {
                    commands.entity(entity).insert(bevy::camera::visibility::NoFrustumCulling);
                }
                let Some(mat) = materials.get(&mh.0) else { continue };
                let mut tag = None;
                if let Ok(nm) = names_q.get(entity) {
                    tag = Some(nm.as_str());
                }
                let t = tag.unwrap_or("").to_ascii_lowercase();
                if t.contains("eyelash") {
                    // Bulu mata selalu matte gelap tanpa kilau putih dari lampu studio
                    let want = Color::linear_rgb(0.025, 0.02, 0.02);
                    if (mat.base_color != want || mat.reflectance != 0. || mat.metallic != 0.
                        || mat.perceptual_roughness != 0.98)
                        && let Some(mut edit) = materials.get_mut(&mh.0)
                    {
                        edit.base_color = want;
                        edit.perceptual_roughness = 0.98;
                        edit.reflectance = 0.;
                        edit.metallic = 0.;
                    }
                    continue;
                }
                let tint = if t.contains("base") && !t.contains("teeth") || t == "herobody" {
                    Some(SKIN_TONES[appearance.skin_idx].1)
                } else if t.contains("low-poly") || t.contains("high-poly") || t.contains("eyes") {
                    Some(EYE_COLORS[appearance.eye_idx].1)
                } else if t.contains("eyebrow")
                    || t.contains("o4saken")
                    || t.contains("short0")
                    || t.contains("mhair")
                    || t.contains("hair")
                    || t.contains("bob")
                    || t.contains("long01")
                    || t.contains("ponytail")
                    || t.contains("moustache")
                {
                    Some(HAIR_COLORS[appearance.hair_color_idx].1)
                } else if t.contains("shirt") || t.contains("polo") || t.contains("sweater") {
                    Some(TOP_COLORS[appearance.top_color_idx].1)
                } else if t.contains("pants") || t.contains("shorts") {
                    Some(BOTTOM_COLORS[appearance.bottom_color_idx].1)
                } else if t.contains("shoes") || t.contains("boots") {
                    Some(SHOE_COLORS[appearance.shoes_color_idx].1)
                } else {
                    None
                };
                if let Some(rgb) = tint {
                    let want = Color::linear_rgb(rgb[0], rgb[1], rgb[2]);
                    if (mat.base_color != want || mh.is_added())
                        && let Some(mut edit) = materials.get_mut(&mh.0)
                    {
                        edit.base_color = want;
                    }
                }
            }
        }
    }
}

pub fn update_creator_camera(
    session: Res<GameSession>,
    appearance: Res<HeroAppearance>,
    cstate: Res<CreatorState>,
    mut cam_q: Query<&mut Transform, With<FollowCamera>>,
) {
    if session.phase != GamePhase::CharCreator {
        return;
    }
    let Ok(mut ctf) = cam_q.single_mut() else {
        return;
    };
    let head_y = if appearance.female { 1.46 } else { 1.52 };
    // Geser titik pandang sedikit ke KIRI agar karakter tampil rapi di tengah-KANAN layar (bebas panel UI kiri!)
    // Wajah [1] agak mundur agar tajuk penuh "DUKCAPIL · KOTA GEMAH RIPAH" tetap terbaca utuh di atas.
    let (cam_pos, look_at) = match cstate.cam_view {
        CreatorCamView::Wajah => (
            STUDIO + Vec3::new(-0.22, head_y + 0.08, 1.18),
            STUDIO + Vec3::new(-0.18, head_y + 0.03, 0.0),
        ),
        CreatorCamView::Setengah => (
            STUDIO + Vec3::new(-0.32, head_y - 0.14, 1.84),
            STUDIO + Vec3::new(-0.24, head_y - 0.20, 0.0),
        ),
        CreatorCamView::Penuh => (
            STUDIO + Vec3::new(-0.44, 1.04, 3.12),
            STUDIO + Vec3::new(-0.32, 0.92, 0.0),
        ),
    };
    ctf.translation = cam_pos;
    ctf.look_at(look_at, Vec3::Y);
}

pub fn rebuild_creator_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    session: Res<GameSession>,
    appearance: Res<HeroAppearance>,
    mut cstate: ResMut<CreatorState>,
    mut root_q: Query<(Entity, &mut Visibility, Option<&Children>), With<CreatorUiRoot>>,
) {
    let Ok((root_e, mut root_vis, children)) = root_q.single_mut() else {
        return;
    };
    let active = session.phase == GamePhase::CharCreator;
    *root_vis = if active {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if !active {
        cstate.ui_phase_active = false;
        return;
    }
    if cstate.ui_phase_active && cstate.ui_rev == cstate.rev {
        return;
    }
    cstate.ui_phase_active = true;
    cstate.ui_rev = cstate.rev;

    if let Some(ch) = children {
        for e in ch.iter() {
            commands.entity(e).despawn();
        }
    }

    let bold: Handle<Font> = asset_server.load("fonts/Poppins-Bold.ttf");
    let body: Handle<Font> = asset_server.load("fonts/Poppins-Regular.ttf");
    let bg_panel = Color::srgba(0.07, 0.09, 0.12, 0.90);
    let bg_soft = Color::srgba(0.14, 0.17, 0.22, 0.95);
    let gold = Color::srgb(0.98, 0.80, 0.22);
    let green = Color::srgb(0.22, 0.72, 0.44);
    let text = Color::srgb(0.96, 0.95, 0.90);
    let muted = Color::srgb(0.72, 0.76, 0.82);

    let txt = |font: &Handle<Font>, sz: f32| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(sz),
        ..default()
    };

    commands.entity(root_e).with_children(|root| {
        // Panel Kiri GTA 5 / FiveM Character Creator
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(22.0),
                top: Val::Px(20.0),
                bottom: Val::Px(20.0),
                width: Val::Px(356.0),
                padding: UiRect::all(Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                ..default()
            },
            BackgroundColor(bg_panel),
            BorderColor::all(Color::srgba(0.98, 0.80, 0.22, 0.45)),
        ))
        .with_children(|panel| {
            // Header
            panel
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("DUKCAPIL · KOTA GEMAH RIPAH"),
                        txt(&bold, 10.5),
                        TextColor(gold),
                    ));
                    hdr.spawn((
                        Text::new("Kustom Karakter"),
                        txt(&bold, 20.0),
                        TextColor(text),
                    ));
                    // 4 Tab Kategori
                    hdr.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(4.0),
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    })
                    .with_children(|tabs| {
                        for (tab, label) in [
                            (CreatorTab::Identitas, "Dasar"),
                            (CreatorTab::Wajah, "Wajah"),
                            (CreatorTab::Rambut, "Rambut"),
                            (CreatorTab::Busana, "Busana"),
                        ] {
                            let active_t = cstate.tab == tab;
                            tabs.spawn((
                                Button,
                                Node {
                                    flex_grow: 1.0,
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(7.0)),
                                    justify_content: JustifyContent::Center,
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    border: UiRect::all(Val::Px(if active_t { 1.5 } else { 1.0 })),
                                    ..default()
                                },
                                BackgroundColor(if active_t {
                                    Color::srgba(0.98, 0.80, 0.22, 0.22)
                                } else {
                                    bg_soft
                                }),
                                BorderColor::all(if active_t {
                                    gold
                                } else {
                                    Color::srgba(1.0, 1.0, 1.0, 0.12)
                                }),
                                observe(
                                    move |_ev: On<Activate>,
                                          mut ap: ResMut<HeroAppearance>,
                                          mut cs: ResMut<CreatorState>,
                                          mut s: ResMut<GameSession>,
                                          mut q: ResMut<SfxQueue>| {
                                        apply_creator_cmd(
                                            CreatorCmd::Tab(tab),
                                            &mut ap,
                                            &mut cs,
                                            &mut s,
                                            &mut q,
                                        );
                                    },
                                ),
                                children![(
                                    Text::new(label),
                                    txt(&bold, 11.5),
                                    TextColor(if active_t { gold } else { text }),
                                )],
                            ));
                        }
                    });
                });

            // Isi tab
            panel
                .spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    overflow: Overflow::clip_y(),
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|body_col| {
                    let spawn_selector =
                        |p: &mut ChildSpawnerCommands, label: &str, value: &str, field: Field| {
                            p.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                ..default()
                            })
                            .with_children(|wrap_n| {
                                wrap_n.spawn((Text::new(label), txt(&body, 10.5), TextColor(muted)));
                                wrap_n
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::SpaceBetween,
                                            padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                                            border_radius: BorderRadius::all(Val::Px(8.0)),
                                            ..default()
                                        },
                                        BackgroundColor(bg_soft),
                                    ))
                                    .with_children(|row| {
                                        for (sym, d) in [("<", -1_i8), (">", 1_i8)] {
                                            if sym == ">" {
                                                row.spawn((
                                                    Text::new(value),
                                                    txt(&bold, 12.0),
                                                    TextColor(text),
                                                ));
                                            }
                                            row.spawn((
                                                Button,
                                                Node {
                                                    width: Val::Px(28.0),
                                                    height: Val::Px(24.0),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.10)),
                                                observe(
                                                    move |_ev: On<Activate>,
                                                          mut ap: ResMut<HeroAppearance>,
                                                          mut cs: ResMut<CreatorState>,
                                                          mut s: ResMut<GameSession>,
                                                          mut q: ResMut<SfxQueue>| {
                                                        apply_creator_cmd(
                                                            CreatorCmd::Cycle(field, d),
                                                            &mut ap,
                                                            &mut cs,
                                                            &mut s,
                                                            &mut q,
                                                        );
                                                    },
                                                ),
                                                children![(
                                                    Text::new(sym),
                                                    txt(&bold, 13.0),
                                                    TextColor(gold),
                                                )],
                                            ));
                                        }
                                    });
                            });
                        };

                    match cstate.tab {
                        CreatorTab::Identitas => {
                            // Pilihan Gender (Pria / Wanita)
                            body_col.spawn((
                                Text::new("Jenis Kelamin"),
                                txt(&body, 10.5),
                                TextColor(muted),
                            ));
                            body_col
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    for (fem, label) in [(false, "Pria"), (true, "Wanita")] {
                                        let sel = appearance.female == fem;
                                        row.spawn((
                                            Button,
                                            Node {
                                                flex_grow: 1.0,
                                                padding: UiRect::axes(Val::Px(8.0), Val::Px(9.0)),
                                                justify_content: JustifyContent::Center,
                                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                                border: UiRect::all(Val::Px(if sel { 2.0 } else { 1.0 })),
                                                ..default()
                                            },
                                            BackgroundColor(if sel {
                                                Color::srgba(0.98, 0.80, 0.22, 0.20)
                                            } else {
                                                bg_soft
                                            }),
                                            BorderColor::all(if sel {
                                                gold
                                            } else {
                                                Color::srgba(1.0, 1.0, 1.0, 0.14)
                                            }),
                                            observe(
                                                move |_ev: On<Activate>,
                                                      mut ap: ResMut<HeroAppearance>,
                                                      mut cs: ResMut<CreatorState>,
                                                      mut s: ResMut<GameSession>,
                                                      mut q: ResMut<SfxQueue>| {
                                                    apply_creator_cmd(
                                                        CreatorCmd::Gender(fem),
                                                        &mut ap,
                                                        &mut cs,
                                                        &mut s,
                                                        &mut q,
                                                    );
                                                },
                                            ),
                                            children![(
                                                Text::new(label),
                                                txt(&bold, 12.5),
                                                TextColor(if sel { gold } else { text }),
                                            )],
                                        ));
                                    }
                                });
                            spawn_selector(
                                body_col,
                                "Warna Kulit",
                                SKIN_TONES[appearance.skin_idx].0,
                                Field::Skin,
                            );
                            spawn_selector(
                                body_col,
                                "Warna Mata",
                                EYE_COLORS[appearance.eye_idx].0,
                                Field::Eye,
                            );
                            spawn_selector(
                                body_col,
                                "Bentuk Alis",
                                BROWS[appearance.brow_idx],
                                Field::Brow,
                            );
                            spawn_selector(
                                body_col,
                                "Kacamata",
                                GLASSES[appearance.glasses_idx],
                                Field::Glasses,
                            );
                        }
                        CreatorTab::Wajah => {
                            for (i, label) in MORPH_LABELS.iter().enumerate() {
                                let val = appearance.morphs[i];
                                let pct = (val * 100.0).clamp(0.0, 100.0);
                                body_col
                                    .spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(2.0),
                                        ..default()
                                    })
                                    .with_children(|row_wrap| {
                                        row_wrap.spawn((
                                            Text::new(format!("{label}  ({:.0}%)", pct)),
                                            txt(&body, 10.0),
                                            TextColor(muted),
                                        ));
                                        row_wrap
                                            .spawn(Node {
                                                width: Val::Percent(100.0),
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(6.0),
                                                ..default()
                                            })
                                            .with_children(|r| {
                                                r.spawn((
                                                    Button,
                                                    Node {
                                                        width: Val::Px(26.0),
                                                        height: Val::Px(22.0),
                                                        justify_content: JustifyContent::Center,
                                                        align_items: AlignItems::Center,
                                                        border_radius: BorderRadius::all(Val::Px(5.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(bg_soft),
                                                    observe(
                                                        move |_ev: On<Activate>,
                                                              mut ap: ResMut<HeroAppearance>,
                                                              mut cs: ResMut<CreatorState>,
                                                              mut s: ResMut<GameSession>,
                                                              mut q: ResMut<SfxQueue>| {
                                                            apply_creator_cmd(
                                                                CreatorCmd::Morph(i, -0.15),
                                                                &mut ap,
                                                                &mut cs,
                                                                &mut s,
                                                                &mut q,
                                                            );
                                                        },
                                                    ),
                                                    children![(
                                                        Text::new("-"),
                                                        txt(&bold, 13.0),
                                                        TextColor(gold),
                                                    )],
                                                ));
                                                r.spawn((
                                                    Node {
                                                        flex_grow: 1.0,
                                                        height: Val::Px(8.0),
                                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                                        overflow: Overflow::clip(),
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                                                ))
                                                .with_children(|bar| {
                                                    bar.spawn((
                                                        Node {
                                                            width: Val::Percent(pct),
                                                            height: Val::Percent(100.0),
                                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                                            ..default()
                                                        },
                                                        BackgroundColor(gold),
                                                    ));
                                                });
                                                r.spawn((
                                                    Button,
                                                    Node {
                                                        width: Val::Px(26.0),
                                                        height: Val::Px(22.0),
                                                        justify_content: JustifyContent::Center,
                                                        align_items: AlignItems::Center,
                                                        border_radius: BorderRadius::all(Val::Px(5.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(bg_soft),
                                                    observe(
                                                        move |_ev: On<Activate>,
                                                              mut ap: ResMut<HeroAppearance>,
                                                              mut cs: ResMut<CreatorState>,
                                                              mut s: ResMut<GameSession>,
                                                              mut q: ResMut<SfxQueue>| {
                                                            apply_creator_cmd(
                                                                CreatorCmd::Morph(i, 0.15),
                                                                &mut ap,
                                                                &mut cs,
                                                                &mut s,
                                                                &mut q,
                                                            );
                                                        },
                                                    ),
                                                    children![(
                                                        Text::new("+"),
                                                        txt(&bold, 13.0),
                                                        TextColor(gold),
                                                    )],
                                                ));
                                            });
                                    });
                            }
                        }
                        CreatorTab::Rambut => {
                            let hlist = if appearance.female {
                                FEMALE_HAIRS
                            } else {
                                MALE_HAIRS
                            };
                            spawn_selector(
                                body_col,
                                "Gaya Rambut",
                                hlist[appearance.hair_idx % hlist.len()],
                                Field::Hair,
                            );
                            spawn_selector(
                                body_col,
                                "Warna Rambut",
                                HAIR_COLORS[appearance.hair_color_idx].0,
                                Field::HairColor,
                            );
                            spawn_selector(
                                body_col,
                                "Model Alis",
                                BROWS[appearance.brow_idx],
                                Field::Brow,
                            );
                            if !appearance.female {
                                spawn_selector(
                                    body_col,
                                    "Kumis",
                                    BEARDS[appearance.beard_idx % BEARDS.len()],
                                    Field::Beard,
                                );
                            }
                        }
                        CreatorTab::Busana => {
                            let tlist = if appearance.female {
                                FEMALE_TOPS
                            } else {
                                MALE_TOPS
                            };
                            spawn_selector(
                                body_col,
                                "Atasan",
                                tlist[appearance.top_idx % tlist.len()],
                                Field::Top,
                            );
                            spawn_selector(
                                body_col,
                                "Warna Atasan",
                                TOP_COLORS[appearance.top_color_idx].0,
                                Field::TopColor,
                            );
                            spawn_selector(
                                body_col,
                                "Bawahan",
                                BOTTOMS[appearance.bottom_idx],
                                Field::Bottom,
                            );
                            spawn_selector(
                                body_col,
                                "Warna Bawahan",
                                BOTTOM_COLORS[appearance.bottom_color_idx].0,
                                Field::BottomColor,
                            );
                            spawn_selector(
                                body_col,
                                "Sepatu",
                                SHOES[appearance.shoes_idx],
                                Field::Shoes,
                            );
                            spawn_selector(
                                body_col,
                                "Warna Sepatu",
                                SHOE_COLORS[appearance.shoes_color_idx].0,
                                Field::ShoesColor,
                            );
                            spawn_selector(
                                body_col,
                                "Kacamata",
                                GLASSES[appearance.glasses_idx],
                                Field::Glasses,
                            );
                        }
                    }
                });

            // Footer: Acak / Reset / Simpan & Lanjut
            panel
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|foot| {
                    foot.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for (label, cmd) in [
                            ("Acak", CreatorCmd::Randomize),
                            ("Reset", CreatorCmd::Reset),
                            ("Batal [Esc]", CreatorCmd::Cancel),
                        ] {
                            row.spawn((
                                Button,
                                Node {
                                    flex_grow: 1.0,
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(8.0)),
                                    justify_content: JustifyContent::Center,
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(bg_soft),
                                observe(
                                    move |_ev: On<Activate>,
                                          mut ap: ResMut<HeroAppearance>,
                                          mut cs: ResMut<CreatorState>,
                                          mut s: ResMut<GameSession>,
                                          mut q: ResMut<SfxQueue>| {
                                        apply_creator_cmd(cmd, &mut ap, &mut cs, &mut s, &mut q);
                                    },
                                ),
                                children![(Text::new(label), txt(&bold, 11.5), TextColor(text))],
                            ));
                        }
                    });
                    let cta = match cstate.return_to {
                        CreatorReturn::StartRoulette => "SIMPAN & PUTAR NASIB  [Enter]",
                        _ => "SIMPAN PENAMPILAN  [Enter]",
                    };
                    foot.spawn((
                        Button,
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(11.0)),
                            justify_content: JustifyContent::Center,
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            ..default()
                        },
                        BackgroundColor(green),
                        observe(
                            |_ev: On<Activate>,
                             mut ap: ResMut<HeroAppearance>,
                             mut cs: ResMut<CreatorState>,
                             mut s: ResMut<GameSession>,
                             mut q: ResMut<SfxQueue>| {
                                apply_creator_cmd(
                                    CreatorCmd::SaveAndExit,
                                    &mut ap,
                                    &mut cs,
                                    &mut s,
                                    &mut q,
                                );
                            },
                        ),
                        children![(Text::new(cta), txt(&bold, 13.0), TextColor(Color::WHITE))],
                    ));
                });
        });

        // Kanan-atas: preset kamera (Wajah / Setengah / Penuh)
        root.spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(22.0),
            top: Val::Px(20.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            for (view, label) in [
                (CreatorCamView::Wajah, "Wajah [1]"),
                (CreatorCamView::Setengah, "Setengah [2]"),
                (CreatorCamView::Penuh, "Penuh [3]"),
            ] {
                let active_v = cstate.cam_view == view;
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                        border_radius: BorderRadius::all(Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(if active_v {
                        Color::srgba(0.98, 0.80, 0.22, 0.28)
                    } else {
                        bg_panel
                    }),
                    BorderColor::all(if active_v {
                        gold
                    } else {
                        Color::srgba(1.0, 1.0, 1.0, 0.16)
                    }),
                    observe(
                        move |_ev: On<Activate>,
                              mut ap: ResMut<HeroAppearance>,
                              mut cs: ResMut<CreatorState>,
                              mut s: ResMut<GameSession>,
                              mut q: ResMut<SfxQueue>| {
                            apply_creator_cmd(
                                CreatorCmd::Cam(view),
                                &mut ap,
                                &mut cs,
                                &mut s,
                                &mut q,
                            );
                        },
                    ),
                    children![(
                        Text::new(label),
                        txt(&bold, 11.5),
                        TextColor(if active_v { gold } else { text }),
                    )],
                ));
            }
        });

        // Kanan-bawah: petunjuk putar kamera
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(22.0),
                bottom: Val::Px(20.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(bg_panel),
            children![(
                Text::new("Seret mouse / [Q][E] putar karakter  ·  [1-3] zoom kamera"),
                txt(&body, 11.0),
                TextColor(muted),
            )],
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_round_trips_and_clamps_morphs() {
        let mut a = HeroAppearance {
            female: true,
            skin_idx: 4,
            eye_idx: 2,
            hair_idx: 3,
            hair_color_idx: 5,
            brow_idx: 1,
            beard_idx: 0,
            glasses_idx: 2,
            top_idx: 2,
            top_color_idx: 6,
            bottom_idx: 1,
            bottom_color_idx: 4,
            shoes_idx: 1,
            shoes_color_idx: 3,
            morphs: [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0],
        };
        let raw = a.serialize();
        let b = HeroAppearance::deserialize(&raw).expect("valid serialized appearance");
        assert_eq!(a, b);
        assert!(HeroAppearance::deserialize("bad").is_none());
        a.randomize(12345);
        assert!(a.hair_idx < 5);
        assert!(a.morphs.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn creator_disk_save_reload_across_slots() {
        let dir = std::env::temp_dir().join(format!("info_loker_creator_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut store = il_platform::LocalFsStorage::new(&dir);

        let slot0 = HeroAppearance {
            female: true,
            skin_idx: 2,
            hair_idx: 4,
            hair_color_idx: 3,
            top_idx: 2,
            top_color_idx: 5,
            bottom_idx: 0,
            bottom_color_idx: 2,
            glasses_idx: 1,
            morphs: [0.25, 0.5, 0.75, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7],
            ..default()
        };
        let slot1 = HeroAppearance {
            female: false,
            skin_idx: 5,
            beard_idx: 1,
            top_idx: 1,
            top_color_idx: 3,
            bottom_idx: 1,
            bottom_color_idx: 3,
            ..default()
        };
        slot0.save(&mut store, 0, false);
        slot1.save(&mut store, 1, false);

        // Simpanan di mode debug tidak boleh menimpa file slot nyata
        let debug_ap = HeroAppearance {
            skin_idx: 1,
            ..default()
        };
        debug_ap.save(&mut store, 0, true);

        let reloaded = il_platform::LocalFsStorage::new(&dir);
        assert_eq!(HeroAppearance::load(&reloaded, 0), slot0);
        assert_eq!(HeroAppearance::load(&reloaded, 1), slot1);
        assert_eq!(HeroAppearance::load(&reloaded, 2), HeroAppearance::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn creator_full_interactive_ui_flow() {
        let dir = std::env::temp_dir().join(format!("info_loker_creator_flow_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = il_platform::LocalFsStorage::new(&dir);
        let mut session = GameSession::with_storage(store, false);
        session.save_slot = 1;
        let mut ap = HeroAppearance::default();
        let mut cs = CreatorState::default();
        let mut sfx = SfxQueue::default();

        cs.open(CreatorReturn::StartRoulette, &mut session);
        assert_eq!(session.phase, GamePhase::CharCreator);

        for tab in [
            CreatorTab::Identitas,
            CreatorTab::Wajah,
            CreatorTab::Rambut,
            CreatorTab::Busana,
        ] {
            apply_creator_cmd(CreatorCmd::Tab(tab), &mut ap, &mut cs, &mut session, &mut sfx);
            assert_eq!(cs.tab, tab);
        }
        apply_creator_cmd(CreatorCmd::Cycle(Field::Beard, 1), &mut ap, &mut cs, &mut session, &mut sfx);
        assert_eq!(ap.beard_idx, 1);
        // Ganti ke wanita harus otomatis mereset kumis ke 0
        apply_creator_cmd(CreatorCmd::Gender(true), &mut ap, &mut cs, &mut session, &mut sfx);
        assert!(ap.female);
        assert_eq!(ap.beard_idx, 0);

        for f in [
            Field::Skin,
            Field::Eye,
            Field::Hair,
            Field::HairColor,
            Field::Brow,
            Field::Glasses,
            Field::Top,
            Field::TopColor,
            Field::Bottom,
            Field::BottomColor,
            Field::Shoes,
            Field::ShoesColor,
        ] {
            apply_creator_cmd(CreatorCmd::Cycle(f, 1), &mut ap, &mut cs, &mut session, &mut sfx);
            apply_creator_cmd(CreatorCmd::Cycle(f, -1), &mut ap, &mut cs, &mut session, &mut sfx);
        }
        apply_creator_cmd(CreatorCmd::Morph(0, 2.0), &mut ap, &mut cs, &mut session, &mut sfx);
        assert_eq!(ap.morphs[0], 1.0);
        apply_creator_cmd(CreatorCmd::Morph(0, -3.0), &mut ap, &mut cs, &mut session, &mut sfx);
        assert_eq!(ap.morphs[0], 0.0);

        apply_creator_cmd(CreatorCmd::Randomize, &mut ap, &mut cs, &mut session, &mut sfx);
        assert!(ap.morphs.iter().all(|v| (0.0..=1.0).contains(v)));
        apply_creator_cmd(CreatorCmd::Reset, &mut ap, &mut cs, &mut session, &mut sfx);
        assert!(ap.female);
        assert_eq!(ap.morphs, [0.0; 10]);

        apply_creator_cmd(CreatorCmd::Morph(3, 0.6), &mut ap, &mut cs, &mut session, &mut sfx);
        apply_creator_cmd(CreatorCmd::SaveAndExit, &mut ap, &mut cs, &mut session, &mut sfx);
        assert_eq!(session.phase, GamePhase::Roulette);
        let saved = HeroAppearance::load(&session.storage, 1);
        assert_eq!(saved, ap);

        // Buka ulang dari pause/gameplay lalu batal: tidak boleh menimpa save di disk
        cs.open(CreatorReturn::Playing, &mut session);
        apply_creator_cmd(CreatorCmd::Cycle(Field::Skin, 2), &mut ap, &mut cs, &mut session, &mut sfx);
        apply_creator_cmd(CreatorCmd::Cancel, &mut ap, &mut cs, &mut session, &mut sfx);
        assert_eq!(session.phase, GamePhase::Playing);
        assert_eq!(HeroAppearance::load(&session.storage, 1), saved);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn creator_bevy_input_orbit_and_material_sync_integration() {
        use bevy::input::mouse::MouseMotion;
        use bevy::mesh::morph::MorphWeights;

        let dir = std::env::temp_dir().join(format!("info_loker_creator_ecs_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = il_platform::LocalFsStorage::new(&dir);
        let mut session = GameSession::with_storage(store, false);
        session.phase = GamePhase::CharCreator;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<StandardMaterial>();
        app.init_asset::<Mesh>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.add_message::<MouseMotion>();
        app.init_resource::<SfxQueue>();
        app.insert_resource(session);
        app.insert_resource(HeroAppearance {
            morphs: [0.42, 0.15, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.85],
            bottom_color_idx: 2, // Denim Biru
            ..default()
        });
        app.insert_resource(CreatorState {
            last_gender: Some(false),
            initialized_for_slot: Some(0),
            return_to: CreatorReturn::Menu,
            ..default()
        });
        app.add_systems(Update, (handle_creator_input, sync_hero_appearance).chain());

        // Bangun hirarki minimal CreatorHero -> CreatorModelSlot -> (eyelashes, cargo_pants, body morph)
        let mut mats = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let lash_mat = mats.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.4,
            reflectance: 0.5,
            ..default()
        });
        let pant_mat = mats.add(StandardMaterial::default());
        let lash_h = lash_mat.clone();
        let pant_h = pant_mat.clone();
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        let mesh_h = meshes.add(Cuboid::default());
        let morph = MorphWeights::new(vec![0.0; 10], Some(mesh_h)).unwrap();
        let slot_e = app
            .world_mut()
            .spawn((
                CreatorModelSlot,
                Transform::IDENTITY,
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((Name::new("mind_eyelashes_02"), MeshMaterial3d(lash_h)));
                p.spawn((Name::new("cargo_pants"), MeshMaterial3d(pant_h)));
                p.spawn((Name::new("HeroBody"), morph));
            })
            .id();
        let hero_e = app
            .world_mut()
            .spawn((CreatorHero, CharAnimState::new("hero_creator_male", AnimClip::Idle), Transform::IDENTITY))
            .id();
        app.world_mut().entity_mut(hero_e).add_child(slot_e);

        // Simulasikan drag mouse + tekan tombol [E], [2], lalu [Enter]
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        app.world_mut().write_message(MouseMotion { delta: Vec2::new(40.0, 0.0) });
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyE);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit2);
        app.update();

        let cs = app.world().resource::<CreatorState>();
        assert!(cs.orbit_yaw > 0.25, "orbit_yaw should increase on drag+E, got {}", cs.orbit_yaw);
        assert_eq!(cs.cam_view, CreatorCamView::Setengah);

        // Cek sinkronisasi MorphWeights + bulu mata matte gelap + celana Denim Biru
        let mats_after = app.world().resource::<Assets<StandardMaterial>>();
        let lm = mats_after.get(&lash_mat).unwrap();
        assert_eq!(lm.reflectance, 0.0);
        assert!(lm.perceptual_roughness >= 0.95);
        assert_eq!(
            mats_after.get(&pant_mat).unwrap().base_color,
            Color::linear_rgb(
                BOTTOM_COLORS[2].1[0],
                BOTTOM_COLORS[2].1[1],
                BOTTOM_COLORS[2].1[2]
            )
        );
        let mut mq = app.world_mut().query::<&MorphWeights>();
        let mw = mq.single(app.world()).unwrap();
        assert!((mw.weights()[0] - 0.42).abs() < 0.01);
        assert!((mw.weights()[9] - 0.85).abs() < 0.01);

        // Tekan [Enter] -> simpan ke disk & kembali ke Menu
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        let sess = app.world().resource::<GameSession>();
        assert_eq!(sess.phase, GamePhase::Menu);
        let reloaded = HeroAppearance::load(&sess.storage, 0);
        assert_eq!(reloaded.bottom_color_idx, 2);
        assert!((reloaded.morphs[0] - 0.42).abs() < 0.01);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
