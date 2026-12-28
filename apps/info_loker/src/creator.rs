//! Studio Warga. The preview is reversible until confirmation and the
//! wardrobe is saved with the career that paid for the clothes.
mod panel;
mod ready;
pub use ready::{Prepared, VisualBootState, studio_plugin};
mod shop;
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
use shop::{checkout, quote};
use std::f32::consts::PI;

/// Studio terpisah jauh di bawah dunia (aman dari hujan, kabut, lalu lintas & kamar Kos Putra).
pub const STUDIO: Vec3 = Vec3::new(0.0, -32.0, 42.0);
pub const MALE_GLB: &str = "models/kota/hero_studio_male.glb";
pub const FEMALE_GLB: &str = "models/kota/hero_studio_female.glb";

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
    ("Hitam", [0.095, 0.088, 0.085]),
    ("Cokelat Tua", [0.18, 0.105, 0.06]),
    ("Cokelat Hangat", [0.32, 0.165, 0.072]),
    ("Auburn", [0.38, 0.098, 0.048]),
    ("Pirang", [0.78, 0.56, 0.24]),
    ("Perak", [0.72, 0.74, 0.78]),
    ("Putih Salju", [1.05, 1.05, 1.12]),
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
    "Pendek Tekstur",
    "Gondrong Belah",
    "Modern Samping",
    "Layer Rapi",
    "Klimis Rapi",
    "Botak",
];

pub const FEMALE_HAIRS: [&str; 6] = [
    "Panjang Berlapis",
    "Bob Poni Halus",
    "Kuncir Kuda",
    "Bob Belah",
    "Bob Tegas",
    "Tanpa Rambut",
];

pub const MALE_TOPS: [&str; 5] = [
    "Kaus santai",
    "Polo",
    "Sweter rajut",
    "Kawung",
    "Jaket lintasan",
];
pub const FEMALE_TOPS: [&str; 5] = [
    "Kaus rapi",
    "Kaus santai",
    "Sweter rajut",
    "Kawung",
    "Jaket lintasan",
];
pub const BOTTOMS: [&str; 5] = ["Kargo", "Chino", "Denim pendek", "Bermuda", "Jeans ramping"];
pub const SHOES: [&str; 3] = ["Sneakers", "Bot kulit", "Sneakers sol gum"];
pub const BROWS: [&str; 2] = ["Alis Tebal", "Alis Melengkung"];
pub const BEARDS: [&str; 2] = ["Bersih", "Kumis"];
pub const GLASSES: [&str; 4] = ["Tanpa", "Kotak bening", "Bulat klasik", "Kacamata hitam"];
const HATS: [&str; 4] = ["Tanpa", "Topi bisbol", "Topi rimba", "Peci"];
const EARS: [&str; 2] = ["Tanpa", "Anting emas"];
const HEAD_COLORS: [(&str, [f32; 3]); 6] = [
    ("Arang", [0.025, 0.027, 0.033]),
    ("Navy", [0.021, 0.052, 0.104]),
    ("Merah bata", [0.37, 0.042, 0.029]),
    ("Pasir", [0.55, 0.38, 0.18]),
    ("Zaitun", [0.108, 0.144, 0.058]),
    ("Gading", [0.76, 0.72, 0.60]),
];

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
    pub hat: usize,
    pub hat_color: usize,
    pub ear: usize,
    // height, build, upper torso, waist, mouth, nose tip, chin, temples
    pub shape: [i8; 8],
}

impl Default for HeroAppearance {
    fn default() -> Self {
        Self {
            female: false,
            skin_idx: 0,
            eye_idx: 0,
            hair_idx: 2,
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
            hat: 0,
            hat_color: 0,
            ear: 0,
            shape: [0; 8],
        }
    }
}

impl HeroAppearance {
    fn scale(&self) -> Vec3 {
        let height = 1. + 0.008 * self.shape[0] as f32;
        let width = 1. + 0.012 * self.shape[1] as f32;
        Vec3::new(width, height, width)
    }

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
            "v2|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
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
            m.join(","),
            self.hat,
            self.hat_color,
            self.ear,
            self.shape
                .iter()
                .map(i8::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
    }

    pub fn deserialize(raw: &str) -> Option<Self> {
        let parts: Vec<&str> = raw.trim().split('|').collect();
        let legacy = parts.len() == 16 && parts[0] == "v1";
        if !legacy && (parts.len() != 20 || parts[0] != "v2") {
            return None;
        }
        let u = |i: usize, cap: usize| parts[i].parse::<usize>().ok().map(|v| v % cap);
        let mut morphs = [0.0_f32; 10];
        let mp: Vec<&str> = parts[15].split(',').collect();
        if mp.len() == 10 {
            for (i, s) in mp.iter().enumerate() {
                if let Ok(v) = s.parse::<f32>()
                    && v.is_finite()
                {
                    morphs[i] = v.clamp(0.0, 1.0);
                }
            }
        }
        let mut shape = [0; 8];
        if !legacy {
            for (dst, src) in shape.iter_mut().zip(parts[19].split(',')) {
                *dst = src.parse::<i8>().ok()?.clamp(-10, 10);
            }
        }
        Some(Self {
            hat: if legacy { 0 } else { u(16, HATS.len())? },
            hat_color: if legacy { 0 } else { u(17, HEAD_COLORS.len())? },
            ear: if legacy { 0 } else { u(18, EARS.len())? },
            shape,
            female: parts[1] == "1",
            skin_idx: u(2, SKIN_TONES.len())?,
            eye_idx: u(3, EYE_COLORS.len())?,
            hair_idx: u(4, 6)?,
            hair_color_idx: u(5, HAIR_COLORS.len())?,
            brow_idx: u(6, BROWS.len())?,
            beard_idx: u(7, BEARDS.len())?,
            glasses_idx: u(8, GLASSES.len())?,
            top_idx: u(9, MALE_TOPS.len())?,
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

    #[cfg(test)]
    pub fn save(&self, storage: &mut impl Storage, slot: u8, debug_mode: bool) {
        if debug_mode {
            return;
        }
        let _ = storage.write_string(&Self::storage_key(slot), &self.serialize());
    }

    pub fn randomize(&mut self, seed: u64) {
        let mut s = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut next = || -> usize {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            (s >> 32) as usize
        };
        self.skin_idx = next() % SKIN_TONES.len();
        self.eye_idx = next() % EYE_COLORS.len();
        self.hair_idx = next() % 5; // keep visible hair on randomize
        self.hair_color_idx = next() % 4; // natural Indonesian palette weighted
        self.brow_idx = next() % BROWS.len();
        self.beard_idx = if self.female {
            0
        } else {
            next() % BEARDS.len()
        };
        self.glasses_idx = if next() % 3 == 0 { 1 + next() % 2 } else { 0 };
        self.top_idx = next() % MALE_TOPS.len();
        self.hat = next() % HATS.len();
        self.hat_color = next() % HEAD_COLORS.len();
        self.ear = next() % EARS.len();
        for s in &mut self.shape {
            *s = (next() % 13) as i8 - 6;
        }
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
    Tubuh,
    Detail,
    Kaki,
    Aksesori,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CreatorCamView {
    #[default]
    Wajah,
    Setengah,
    Penuh,
    Sepatu,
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
    original: Option<HeroAppearance>,
    preset_idx: Option<usize>,
    confirming: bool,
    message: String,
}

impl CreatorState {
    pub fn open(&mut self, ret: CreatorReturn, session: &mut GameSession) {
        if ret == CreatorReturn::Menu && session.has_saved_run {
            session.continue_saved_run();
            if session.save_failed || !session.has_saved_run {
                return;
            }
        }
        self.original = None;
        self.tab = CreatorTab::Identitas;
        self.message.clear();
        self.confirming = false;
        self.return_to = ret;
        self.orbit_yaw = 0.0;
        self.cam_view = CreatorCamView::Wajah;
        self.preset_idx = None;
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
    Shape(usize, i8),
    Color(Field, usize),
    Owned,
    Preset(usize),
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
    Hat,
    HatColor,
    Ear,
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
    cstate.preset_idx = (0..4).find(|&i| {
        let mut probe = appearance.clone();
        probe.apply_preset(i);
        probe.morphs == appearance.morphs
            && probe.shape[4..] == appearance.shape[4..]
            && probe.brow_idx == appearance.brow_idx
    });

    // Override mode debug agar screenshot otomatis bisa memverifikasi Creator & morph.
    let dbg = std::env::var("INFO_LOKER_DEBUG").unwrap_or_default();
    match dbg.as_str() {
        "creator_male" => {
            *appearance = HeroAppearance::default();
            cstate.preset_idx = Some(0);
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
                ..default()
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
        "creator_preset_tegas" => {
            let mut ap = HeroAppearance::default();
            ap.apply_preset(1);
            *appearance = ap;
            cstate.preset_idx = Some(1);
            cstate.cam_view = CreatorCamView::Wajah;
            cstate.tab = CreatorTab::Identitas;
            cstate.orbit_yaw = 0.08;
        }
        "creator_preset_lembut" => {
            let mut ap = HeroAppearance::default();
            ap.apply_preset(2);
            *appearance = ap;
            cstate.preset_idx = Some(2);
            cstate.cam_view = CreatorCamView::Wajah;
            cstate.tab = CreatorTab::Identitas;
            cstate.orbit_yaw = 0.08;
        }
        "creator_preset_oval" => {
            let mut ap = HeroAppearance::default();
            ap.apply_preset(3);
            *appearance = ap;
            cstate.preset_idx = Some(3);
            cstate.cam_view = CreatorCamView::Wajah;
            cstate.tab = CreatorTab::Identitas;
            cstate.orbit_yaw = 0.08;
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
        mode if mode.starts_with("studio") => {
            cstate.return_to = CreatorReturn::Playing;
            (cstate.tab, cstate.cam_view) = match mode {
                "studio_body" => (CreatorTab::Tubuh, CreatorCamView::Penuh),
                "studio_style" => (CreatorTab::Aksesori, CreatorCamView::Setengah),
                "studio_face" => (CreatorTab::Detail, CreatorCamView::Wajah),
                "studio_shoes" => (CreatorTab::Kaki, CreatorCamView::Sepatu),
                _ => (CreatorTab::Busana, CreatorCamView::Penuh),
            };
            let female = matches!(mode, "studio_body" | "studio_face" | "studio_poor");
            *appearance = HeroAppearance {
                female,
                top_idx: if female { 4 } else { 3 },
                top_color_idx: if female { 5 } else { 3 },
                bottom_idx: if female { 4 } else { 3 },
                bottom_color_idx: 0,
                shoes_idx: 2,
                hat: match mode {
                    "studio_style" => 2,
                    "studio" => 1,
                    _ => 0,
                },
                hat_color: 3,
                ear: usize::from(female),
                glasses_idx: if mode == "studio_style" { 3 } else { 0 },
                shape: [2, 2, 5, -4, 2, -2, 1, 3],
                ..default()
            };
            appearance.apply_preset(if female { 2 } else { 1 });
            cstate.orbit_yaw = if mode == "studio_shoes" { -0.85 } else { -0.24 };
        }
        _ => {}
    }

    // Matte backdrop and paired lights, clear around the face.
    let slat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.07, 0.19, 0.21),
        perceptual_roughness: 0.72,
        ..default()
    });
    let light = materials.add(StandardMaterial {
        base_color: Color::srgb(0.63, 0.94, 0.87),
        unlit: true,
        ..default()
    });
    for sign in [-1., 1.] {
        for j in 0..10 {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.084, 3.12, 0.075))),
                MeshMaterial3d(slat.clone()),
                Transform::from_translation(
                    STUDIO + Vec3::new(sign * (1.03 + j as f32 * 0.112), 1.53, -1.03),
                ),
            ));
        }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.013, 3.1, 0.04))),
            MeshMaterial3d(light.clone()),
            Transform::from_translation(STUDIO + Vec3::new(sign * 0.92, 1.54, -1.04)),
        ));
    }

    // Ruangan studio tertutup penuh (belakang, samping, atap, depan belakang kamera)
    // agar bebas 100% dari kebocoran langit/kota di balik panel maupun tepi dinding
    let side_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.135, 0.23, 0.25),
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

    // Pencahayaan studio potret GTA5/FiveM (key miring, fill lembut, rim belakang rambut tanpa hotspot!)
    for (offset, color, intensity, range) in [
        (
            Vec3::new(1.45, 2.15, 1.45),
            Color::srgb(1.0, 0.94, 0.87),
            91_000.0,
            9.0,
        ),
        (
            Vec3::new(-1.75, 1.65, 1.40),
            Color::srgb(0.82, 0.90, 1.0),
            42_000.0,
            9.0,
        ),
        (
            Vec3::new(-0.75, 2.20, -0.68),
            Color::srgb(0.95, 0.97, 1.0),
            46_000.0,
            8.0,
        ),
        (
            Vec3::new(0.50, 1.58, 1.95),
            Color::srgb(1.0, 0.98, 0.95),
            12_000.0,
            6.5,
        ),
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

    // Spawn karakter preview di studio (lazy: muat GLB 21MB hanya saat Ruang Gaya dibuka!)
    let model_key = appearance.model_key();
    let model_path = appearance.model_path();
    let eager_studio = session.phase == GamePhase::CharCreator;
    let studio_ent = commands
        .spawn((
            CreatorHero,
            CharAnimState::new(model_key, AnimClip::Idle),
            Transform::from_translation(STUDIO + Vec3::new(0.0, 0.03, 0.0)),
            Visibility::Visible,
        ))
        .id();
    if eager_studio {
        commands.entity(studio_ent).with_children(|root| {
            root.spawn((
                CreatorModelSlot,
                WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(model_path))),
                Transform::IDENTITY,
            ));
        });
    }
    cstate.last_gender = Some(appearance.female);
    cstate.rev = 1;

    // Container UI layar Character Creator (GlobalZIndex di atas ModalHost, di bawah Curtain!)
    commands.spawn((
        CreatorUiRoot,
        GlobalZIndex(20),
        bevy::picking::Pickable::IGNORE,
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
    windows: Query<&Window>,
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
    if !cstate.ui_phase_active && session.reload_look && !session.debug_mode {
        *appearance = HeroAppearance::from_session(&session);
        session.reload_look = false;
    }
    if cstate.original.is_none() {
        cstate.original = Some(appearance.clone());
        if cstate.return_to == CreatorReturn::StartRoulette {
            appearance.clear_paid();
        }
    }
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
    if mouse_btn.just_pressed(MouseButton::Left) {
        cstate.dragging = windows.iter().any(|w| {
            w.cursor_position().is_some_and(|pos| {
                (0.31..0.75).contains(&(pos.x / w.width())) && pos.y < w.height() - 98.
            })
        });
    }
    if mouse_btn.pressed(MouseButton::Right)
        || (mouse_btn.pressed(MouseButton::Left) && cstate.dragging)
    {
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
    } else if keys.just_pressed(KeyCode::Digit4) {
        cstate.cam_view = CreatorCamView::Sepatu;
        cstate.rev = cstate.rev.wrapping_add(1);
    } else if keys.just_pressed(KeyCode::Enter) {
        apply_creator_cmd(
            CreatorCmd::SaveAndExit,
            &mut appearance,
            &mut cstate,
            &mut session,
            &mut sfx,
        );
    } else if keys.just_pressed(KeyCode::Escape) {
        apply_creator_cmd(
            CreatorCmd::Cancel,
            &mut appearance,
            &mut cstate,
            &mut session,
            &mut sfx,
        );
    }
}

fn apply_creator_cmd(
    cmd: CreatorCmd,
    appearance: &mut HeroAppearance,
    cstate: &mut CreatorState,
    session: &mut GameSession,
    sfx: &mut SfxQueue,
) {
    if session.phase != GamePhase::CharCreator {
        return;
    }
    if cstate.original.is_none() {
        cstate.original = Some(appearance.clone());
    }
    cstate.message.clear();
    if !matches!(cmd, CreatorCmd::SaveAndExit | CreatorCmd::Cancel) {
        cstate.confirming = false;
    }
    match cmd {
        CreatorCmd::Tab(t) => {
            cstate.tab = t;
            cstate.cam_view = match t {
                CreatorTab::Busana | CreatorTab::Tubuh => CreatorCamView::Penuh,
                CreatorTab::Kaki => CreatorCamView::Sepatu,
                CreatorTab::Aksesori => CreatorCamView::Setengah,
                _ => CreatorCamView::Wajah,
            };
        }
        CreatorCmd::Shape(i, d) => {
            if let Some(v) = appearance.shape.get_mut(i) {
                *v = (*v + d).clamp(-10, 10);
            }
        }
        CreatorCmd::Preset(i) => {
            appearance.apply_preset(i);
            cstate.preset_idx = Some(i);
        }
        CreatorCmd::Owned => appearance.keep_owned(cstate, session),
        CreatorCmd::Color(f, i) => match f {
            Field::Skin => appearance.skin_idx = i,
            Field::Eye => appearance.eye_idx = i,
            Field::TopColor => appearance.top_color_idx = i,
            Field::BottomColor => appearance.bottom_color_idx = i,
            Field::ShoesColor => appearance.shoes_color_idx = i,
            Field::HairColor => appearance.hair_color_idx = i,
            Field::HatColor => appearance.hat_color = i,
            _ => {}
        },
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
            Field::Glasses => {
                appearance.glasses_idx = wrap(appearance.glasses_idx, d, GLASSES.len())
            }
            Field::Top => appearance.top_idx = wrap(appearance.top_idx, d, MALE_TOPS.len()),
            Field::Hat => appearance.hat = wrap(appearance.hat, d, HATS.len()),
            Field::HatColor => {
                appearance.hat_color = wrap(appearance.hat_color, d, HEAD_COLORS.len())
            }
            Field::Ear => appearance.ear = wrap(appearance.ear, d, EARS.len()),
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
                cstate.preset_idx = None;
            }
        }
        CreatorCmd::Randomize => {
            let seed = cstate.rev.wrapping_mul(0x9E37_79B9);
            appearance.randomize(seed);
            appearance.keep_owned(cstate, session);
        }
        CreatorCmd::Reset => {
            let fem = appearance.female;
            *appearance = HeroAppearance {
                female: fem,
                ..default()
            };
            cstate.preset_idx = Some(0);
            cstate.orbit_yaw = 0.0;
        }
        CreatorCmd::SaveAndExit => {
            if !checkout(appearance, cstate, session) {
                cstate.rev = cstate.rev.wrapping_add(1);
                sfx.0.push(SfxKind::Click);
                return;
            }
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
            if cstate.confirming {
                cstate.confirming = false;
                cstate.rev = cstate.rev.wrapping_add(1);
                return;
            }
            if let Some(original) = cstate.original.take() {
                *appearance = original;
            }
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

#[derive(bevy::ecs::system::SystemParam)]
pub struct HeroAnimAssets<'w> {
    asset_server: Res<'w, AssetServer>,
    graphs: Option<ResMut<'w, Assets<AnimationGraph>>>,
    anim_bank: Option<ResMut<'w, crate::anims::CharAnimBank>>,
}

/// Sinkronkan pergantian gender (male <-> female GLB) dan terapkan morph/warna/visibilitas LIVE
/// baik ke hero preview di Studio Dukcapil maupun ke `Player` di kota!
#[allow(clippy::too_many_arguments)]
pub fn sync_hero_appearance(
    mut commands: Commands,
    mut anim_assets: HeroAnimAssets,
    mut session: ResMut<GameSession>,
    mut appearance: ResMut<HeroAppearance>,
    mut cstate: ResMut<CreatorState>,
    mut creator_q: Query<(Entity, &mut Transform, &mut CharAnimState), With<CreatorHero>>,
    mut player_q: Query<(Entity, &mut CharAnimState, &mut Transform), PlayerRigFilter>,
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

    if session.reload_look && !session.debug_mode {
        *appearance = HeroAppearance::from_session(&session);
        session.reload_look = false;
        cstate.rev = cstate.rev.wrapping_add(1);
    }
    if let Some(idx) = session.pending_outfit.take()
        && let Some(set) = crate::state::OUTFIT_ITEMS.get(idx)
    {
        appearance.apply_set(set);
        cstate.rev = cstate.rev.wrapping_add(1);
    }

    // Orbit karakter preview di studio
    if let Ok((_, _, mut tf)) = player_q.single_mut() {
        tf.scale = if session.driving_angkot || session.driving_ambulans {
            Vec3::ONE
        } else {
            appearance.scale()
        };
    }
    if let Ok((_, mut ctf, _)) = creator_q.single_mut() {
        ctf.scale = appearance.scale();
        ctf.rotation = Quat::from_rotation_y(cstate.orbit_yaw);
    }

    // Lazy-spawn model preview studio saat pertama kali membuka Ruang Gaya
    if session.phase == GamePhase::CharCreator
        && creator_slot_q.is_empty()
        && cstate.last_gender == Some(appearance.female)
    {
        let key = appearance.model_key();
        let path = appearance.model_path();
        if let (Some(bank), Some(g)) = (
            anim_assets.anim_bank.as_deref_mut(),
            anim_assets.graphs.as_deref_mut(),
        ) {
            bank.ensure_anim_set(&anim_assets.asset_server, g, key, path);
        }
        if let Ok((ce, _, mut anim)) = creator_q.single_mut() {
            anim.model_key = key;
            anim.current = None;
            commands.entity(ce).with_children(|root| {
                root.spawn((
                    CreatorModelSlot,
                    WorldAssetRoot(
                        anim_assets
                            .asset_server
                            .load(GltfAssetLabel::Scene(0).from_asset(path)),
                    ),
                    Transform::IDENTITY,
                ));
            });
        }
    }

    // Tukar model GLB bila gender berubah
    if cstate.last_gender != Some(appearance.female) {
        cstate.last_gender = Some(appearance.female);
        let key = appearance.model_key();
        let path = appearance.model_path();
        if let (Some(bank), Some(g)) = (
            anim_assets.anim_bank.as_deref_mut(),
            anim_assets.graphs.as_deref_mut(),
        ) {
            bank.ensure_anim_set(&anim_assets.asset_server, g, key, path);
        }
        if let Ok((ce, _, mut anim)) = creator_q.single_mut() {
            for e in &creator_slot_q {
                commands.entity(e).despawn();
            }
            anim.model_key = key;
            anim.current = None;
            if session.phase == GamePhase::CharCreator {
                commands.entity(ce).with_children(|root| {
                    root.spawn((
                        CreatorModelSlot,
                        WorldAssetRoot(
                            anim_assets
                                .asset_server
                                .load(GltfAssetLabel::Scene(0).from_asset(path)),
                        ),
                        Transform::IDENTITY,
                    ));
                });
            }
        }
        if let Ok((pe, mut anim, _)) = player_q.single_mut() {
            for e in &player_slot_q {
                commands.entity(e).despawn();
            }
            anim.model_key = key;
            anim.current = None;
            commands.entity(pe).with_children(|root| {
                root.spawn((
                    PlayerModelSlot,
                    WorldAssetRoot(
                        anim_assets
                            .asset_server
                            .load(GltfAssetLabel::Scene(0).from_asset(path)),
                    ),
                    Transform::from_rotation(Quat::from_rotation_y(PI)),
                ));
            });
        }
    }

    // The GLB material assets may finish loading after the scene entities.
    // Always retry unresolved bindings and only write actual changes.
    // Terapkan visibilitas part, MorphWeights wajah, dan warna PBR setiap frame saat scene baru masuk / berubah
    let studio = session.phase == GamePhase::CharCreator;
    let marshaling = player_q
        .single()
        .is_ok_and(|(_, anim, _)| anim.desired == AnimClip::Marshal);
    for (root, preview) in creator_slot_q
        .iter()
        .map(|e| (e, true))
        .chain(player_slot_q.iter().map(|e| (e, false)))
    {
        // NoFrustumCulling keeps skinned sleeves visible, so explicitly hide the
        // unused rig. Re-apply its preview choices when it becomes visible.
        if let Ok(mut vis) = vis_q.get_mut(root) {
            let visible = if studio == preview {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *vis != visible {
                *vis = visible;
            }
            if visible == Visibility::Hidden {
                continue;
            }
        }
        for entity in children_q.iter_descendants(root) {
            // 1. Toggle modular meshes by exact Blender node name
            if let Ok(name) = names_q.get(entity) {
                let n = name.as_str();
                let show = if n == "Prop_Whistle" {
                    Some(!preview && marshaling)
                } else if n == "BareLegs" {
                    Some(matches!(appearance.bottom_idx, 2 | 3))
                } else if n == "BareArms" {
                    Some(!matches!(appearance.top_idx, 2 | 4))
                } else if let Some(idx) =
                    n.strip_prefix("Hat_").and_then(|s| s.parse::<usize>().ok())
                {
                    Some(appearance.hat == idx)
                } else if n == "Shades" {
                    Some(appearance.glasses_idx == 3)
                } else if n == "Ear_1" {
                    Some(appearance.ear == 1)
                } else if let Some(idx) = n
                    .strip_prefix("Hair_")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    // Tuck long hair under headgear to keep the crown clear.
                    let hair = if appearance.hat != 0 && appearance.hair_idx != 5 {
                        6
                    } else {
                        appearance.hair_idx
                    };
                    Some(idx == hair)
                } else if let Some(idx) = n
                    .strip_prefix("Brow_")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    Some(idx == appearance.brow_idx)
                } else if let Some(idx) = n
                    .strip_prefix("Beard_")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    Some(!appearance.female && appearance.beard_idx == idx + 1)
                } else if let Some(idx) = n
                    .strip_prefix("Glasses_")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    Some(appearance.glasses_idx == idx + 1)
                } else if let Some(idx) =
                    n.strip_prefix("Top_").and_then(|s| s.parse::<usize>().ok())
                {
                    Some(idx == appearance.top_idx)
                } else if let Some(idx) = n
                    .strip_prefix("Bottom_")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    Some(idx == appearance.bottom_idx)
                } else if let Some(idx) = n
                    .strip_prefix("Shoes_")
                    .and_then(|s| s.parse::<usize>().ok())
                {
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

            if let Ok(mut mw) = morph_q.get_mut(entity) {
                let n = mw.weights().len();
                let mut targets = [0.; 16];
                targets[..10].copy_from_slice(&appearance.morphs);
                for (i, value) in appearance.shape[2..].iter().enumerate() {
                    targets[10 + i] = *value as f32 / 10.;
                }
                let desired = match n {
                    17 => &targets[..16],
                    10 | 11 => &targets[..10],
                    2 => &targets[10..12],
                    _ => &targets[..0],
                };
                if mw
                    .weights()
                    .iter()
                    .zip(desired.iter())
                    .any(|(a, b)| (*a - *b).abs() > 0.001)
                {
                    mw.weights_mut()[..desired.len()].copy_from_slice(desired);
                }
            }

            // 3. Apply live PBR tinting by material category (determined via parent node name)
            if let Ok(mh) = mat_q.get(entity) {
                // The studio and the street use the same skin, 32m apart.
                // Keep all parts of the two hero rigs together, including
                // sleeves outside the bind-pose bounds.
                if mh.is_added() {
                    commands
                        .entity(entity)
                        .insert(bevy::camera::visibility::NoFrustumCulling);
                }
                let Some(mat) = materials.get(&mh.0) else {
                    continue;
                };
                let mut tag = None;
                if let Ok(nm) = names_q.get(entity) {
                    tag = Some(nm.as_str());
                }
                let t = tag.unwrap_or("").to_ascii_lowercase();
                if t.contains("eyelash") {
                    // Bulu mata selalu matte gelap tanpa kilau putih dari lampu studio
                    let want = Color::linear_rgb(0.025, 0.02, 0.02);
                    if (mat.base_color != want
                        || mat.reflectance != 0.
                        || mat.metallic != 0.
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
                let is_hair = t.contains("eyebrow")
                    || t.contains("o4saken")
                    || t.contains("short0")
                    || t.contains("mhair")
                    || t.contains("hair")
                    || t.contains("bob")
                    || t.contains("long01")
                    || t.contains("ponytail")
                    || t.contains("junglebook")
                    || t.contains("culturalibre")
                    || t.contains("curled_under")
                    || t.contains("blunt_bob")
                    || t.contains("moustache");
                let tint = if t.starts_with("hat_") {
                    Some(HEAD_COLORS[appearance.hat_color].1)
                } else if t.contains("base") && !t.contains("teeth") || t == "herobody" {
                    Some(SKIN_TONES[appearance.skin_idx].1)
                } else if t.contains("low-poly") || t.contains("high-poly") || t.contains("eyes") {
                    Some(EYE_COLORS[appearance.eye_idx].1)
                } else if is_hair {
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
                    let scaled = if t.contains("eyebrow") {
                        [rgb[0] * 0.58, rgb[1] * 0.56, rgb[2] * 0.55]
                    } else {
                        rgb
                    };
                    let want = Color::linear_rgb(scaled[0], scaled[1], scaled[2]);
                    let want_rough = if is_hair && !t.contains("eyebrow") {
                        Some(0.64)
                    } else if t.contains("eyebrow") {
                        Some(0.76)
                    } else {
                        None
                    };
                    if (mat.base_color != want
                        || mh.is_added()
                        || want_rough.is_some_and(|r| mat.perceptual_roughness != r))
                        && let Some(mut edit) = materials.get_mut(&mh.0)
                    {
                        edit.base_color = want;
                        if t.contains("low-poly") || t.contains("high-poly") || t.contains("eyes") {
                            edit.clearcoat = 0.0;
                            edit.reflectance = 0.32;
                            edit.perceptual_roughness = 0.14;
                        }
                        if let Some(r) = want_rough {
                            edit.perceptual_roughness = r;
                            edit.reflectance = if t.contains("eyebrow") { 0.08 } else { 0.14 };
                            edit.double_sided = true;
                            edit.cull_mode = None;
                            edit.alpha_mode =
                                AlphaMode::Mask(if t.contains("eyebrow") { 0.14 } else { 0.22 });
                        }
                    }
                }
            }
        }
    }
}

pub fn update_creator_camera(
    time: Res<Time>,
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
    let h = appearance.scale().y;
    let face = if appearance.female { 1.46 } else { 1.52 } * h;
    let (y, z, rise) = match cstate.cam_view {
        CreatorCamView::Wajah => (face + 0.035, 0.82, 0.045),
        CreatorCamView::Setengah => (face - 0.19, 1.62, 0.09),
        CreatorCamView::Penuh => (0.79 * h, 3.03 * h, 0.22),
        CreatorCamView::Sepatu => (0.175, 0.88, 0.16),
    };
    let look_at = STUDIO + Vec3::new(-0.063 * z, y, 0.);
    let cam_pos = look_at + Vec3::new(0., rise, z);
    // Jump only on entry from the street, never interpolate through the floor.
    let target = Transform::from_translation(cam_pos).looking_at(look_at, Vec3::Y);
    if (ctf.translation.y - STUDIO.y).abs() > 4. {
        *ctf = target;
    } else {
        let amount = 1. - (-13. * time.delta_secs()).exp();
        ctf.translation = ctf.translation.lerp(target.translation, amount);
        ctf.rotation = ctf.rotation.slerp(target.rotation, amount);
    }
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

    panel::draw(
        &mut commands,
        root_e,
        &asset_server,
        &appearance,
        &cstate,
        &session,
    );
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
            ..default()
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
        let dir =
            std::env::temp_dir().join(format!("info_loker_creator_test_{}", std::process::id()));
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
        assert_eq!(
            HeroAppearance::load(&reloaded, 2),
            HeroAppearance::default()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn creator_full_interactive_ui_flow() {
        let dir =
            std::env::temp_dir().join(format!("info_loker_creator_flow_{}", std::process::id()));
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
            apply_creator_cmd(
                CreatorCmd::Tab(tab),
                &mut ap,
                &mut cs,
                &mut session,
                &mut sfx,
            );
            assert_eq!(cs.tab, tab);
        }
        apply_creator_cmd(
            CreatorCmd::Cycle(Field::Beard, 1),
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
        assert_eq!(ap.beard_idx, 1);
        // Ganti ke wanita harus otomatis mereset kumis ke 0
        apply_creator_cmd(
            CreatorCmd::Gender(true),
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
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
            apply_creator_cmd(
                CreatorCmd::Cycle(f, 1),
                &mut ap,
                &mut cs,
                &mut session,
                &mut sfx,
            );
            apply_creator_cmd(
                CreatorCmd::Cycle(f, -1),
                &mut ap,
                &mut cs,
                &mut session,
                &mut sfx,
            );
        }
        apply_creator_cmd(
            CreatorCmd::Morph(0, 2.0),
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
        assert_eq!(ap.morphs[0], 1.0);
        apply_creator_cmd(
            CreatorCmd::Morph(0, -3.0),
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
        assert_eq!(ap.morphs[0], 0.0);

        apply_creator_cmd(
            CreatorCmd::Randomize,
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
        assert!(ap.morphs.iter().all(|v| (0.0..=1.0).contains(v)));
        apply_creator_cmd(CreatorCmd::Reset, &mut ap, &mut cs, &mut session, &mut sfx);
        assert!(ap.female);
        assert_eq!(ap.morphs, [0.0; 10]);

        apply_creator_cmd(
            CreatorCmd::Morph(3, 0.6),
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
        apply_creator_cmd(
            CreatorCmd::SaveAndExit,
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
        assert_eq!(session.phase, GamePhase::Roulette);
        let saved = HeroAppearance::load(&session.storage, 1);
        assert_eq!(saved, ap);

        // Buka ulang dari pause/gameplay lalu batal: tidak boleh menimpa save di disk
        cs.open(CreatorReturn::Playing, &mut session);
        apply_creator_cmd(
            CreatorCmd::Cycle(Field::Skin, 2),
            &mut ap,
            &mut cs,
            &mut session,
            &mut sfx,
        );
        apply_creator_cmd(CreatorCmd::Cancel, &mut ap, &mut cs, &mut session, &mut sfx);
        assert_eq!(session.phase, GamePhase::Playing);
        assert_eq!(ap, saved);
        assert_eq!(HeroAppearance::load(&session.storage, 1), saved);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn creator_bevy_input_orbit_and_material_sync_integration() {
        use bevy::input::mouse::MouseMotion;
        use bevy::mesh::morph::MorphWeights;

        let dir =
            std::env::temp_dir().join(format!("info_loker_creator_ecs_{}", std::process::id()));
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
            .spawn((CreatorModelSlot, Transform::IDENTITY, Visibility::Visible))
            .with_children(|p| {
                p.spawn((Name::new("mind_eyelashes_02"), MeshMaterial3d(lash_h)));
                p.spawn((Name::new("cargo_pants"), MeshMaterial3d(pant_h)));
                p.spawn((Name::new("HeroBody"), morph));
            })
            .id();
        let hero_e = app
            .world_mut()
            .spawn((
                CreatorHero,
                CharAnimState::new("hero_creator_male", AnimClip::Idle),
                Transform::IDENTITY,
            ))
            .id();
        app.world_mut().entity_mut(hero_e).add_child(slot_e);

        // Simulasikan drag mouse + tekan tombol [E], [2], lalu [Enter]
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.world_mut().write_message(MouseMotion {
            delta: Vec2::new(40.0, 0.0),
        });
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit2);
        app.update();

        let cs = app.world().resource::<CreatorState>();
        assert!(
            cs.orbit_yaw > 0.25,
            "orbit_yaw should increase on drag+E, got {}",
            cs.orbit_yaw
        );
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
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        app.update();
        let sess = app.world().resource::<GameSession>();
        assert_eq!(sess.phase, GamePhase::Menu);
        let reloaded = HeroAppearance::load(&sess.storage, 0);
        assert_eq!(reloaded.bottom_color_idx, 2);
        assert!((reloaded.morphs[0] - 0.42).abs() < 0.01);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
