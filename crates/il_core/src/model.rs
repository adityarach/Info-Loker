//! Tipe data inti: stat, skill, pekerjaan, event, efek. Semua dapat dimuat dari JSON (konten data-driven).

use serde::{Deserialize, Serialize};

pub const SKILL_COUNT: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skill {
    Fisik,
    Nyetir,
    Dagang,
    Ngomong,
    Teknis,
    Ilmu,
    Jeli,
}

impl Skill {
    pub const ALL: [Skill; SKILL_COUNT] = [
        Skill::Fisik,
        Skill::Nyetir,
        Skill::Dagang,
        Skill::Ngomong,
        Skill::Teknis,
        Skill::Ilmu,
        Skill::Jeli,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatKey {
    Energi,
    Kesehatan,
    Waras,
    NamaBaik,
    Relasi,
    /// Tersembunyi di UI; rentang -100..=100.
    Nurani,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub energi: i32,
    pub kesehatan: i32,
    pub waras: i32,
    pub nama_baik: i32,
    pub relasi: i32,
    pub nurani: i32,
}

impl Stats {
    pub fn get(&self, k: StatKey) -> i32 {
        match k {
            StatKey::Energi => self.energi,
            StatKey::Kesehatan => self.kesehatan,
            StatKey::Waras => self.waras,
            StatKey::NamaBaik => self.nama_baik,
            StatKey::Relasi => self.relasi,
            StatKey::Nurani => self.nurani,
        }
    }

    pub fn add(&mut self, k: StatKey, delta: i32) {
        let (lo, hi) = if k == StatKey::Nurani {
            (-100, 100)
        } else {
            (0, 100)
        };
        let slot = match k {
            StatKey::Energi => &mut self.energi,
            StatKey::Kesehatan => &mut self.kesehatan,
            StatKey::Waras => &mut self.waras,
            StatKey::NamaBaik => &mut self.nama_baik,
            StatKey::Relasi => &mut self.relasi,
            StatKey::Nurani => &mut self.nurani,
        };
        *slot = (*slot + delta).clamp(lo, hi);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillReq {
    pub skill: Skill,
    pub min: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Requirements {
    #[serde(default)]
    pub skills: Vec<SkillReq>,
    #[serde(default)]
    pub nama_baik: i32,
    #[serde(default)]
    pub relasi: i32,
    #[serde(default)]
    pub ijazah: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Promotion {
    pub job: String,
    pub min_tenure_days: u32,
    #[serde(default)]
    pub requires: Requirements,
    /// Peluang dasar per tinjauan bulanan bila syarat terpenuhi.
    pub chance: f32,
}

fn d_energy() -> i32 {
    30
}
fn d_stress() -> i32 {
    1
}
fn d_layoff() -> f32 {
    0.01
}
fn d_accident() -> f32 {
    0.002
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JobNode {
    pub id: String,
    pub nama: String,
    pub track: String,
    pub tier: u8,
    /// Penghasilan rata-rata per hari (Rp). Placeholder desain; dikalibrasi di simulator.
    pub wage: i64,
    /// Fluktuasi penghasilan harian (0 = tetap). Dipakai pekerjaan pemilik/usaha.
    #[serde(default)]
    pub volatility: f32,
    #[serde(default = "d_energy")]
    pub energy: i32,
    #[serde(default = "d_stress")]
    pub stress: i32,
    pub main_skill: Skill,
    /// Muncul di papan info loker umum.
    #[serde(default)]
    pub public: bool,
    #[serde(default = "d_layoff")]
    pub layoff_monthly: f32,
    #[serde(default = "d_accident")]
    pub accident_daily: f32,
    #[serde(default)]
    pub requires: Requirements,
    #[serde(default)]
    pub leads_to: Vec<Promotion>,
    /// Titik masuk / pekerjaan cadangan (mis. serabutan).
    #[serde(default)]
    pub entry: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Background {
    pub id: String,
    pub nama: String,
    pub uang: i64,
    #[serde(default)]
    pub utang: i64,
    #[serde(default)]
    pub skills: Vec<SkillReq>,
    #[serde(default)]
    pub ijazah: bool,
    #[serde(default = "d_fifty")]
    pub nama_baik: i32,
    #[serde(default)]
    pub relasi: i32,
    #[serde(default)]
    pub nurani: i32,
}

fn d_fifty() -> i32 {
    50
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndingCategory {
    Puncak,
    Mapan,
    Biasa,
    Gagal,
    Moral,
    Absurd,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EndingDef {
    pub id: String,
    pub nama: String,
    pub category: EndingCategory,
    pub deskripsi: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Effect {
    Uang {
        delta: i64,
    },
    Utang {
        delta: i64,
    },
    Stat {
        stat: StatKey,
        delta: i32,
    },
    Skill {
        skill: Skill,
        delta: i32,
    },
    Flag {
        name: String,
        delta: i32,
    },
    Fired,
    SetJob {
        job: String,
    },
    Hospital {
        cost: i64,
        kesehatan: i32,
    },
    Schedule {
        event: String,
        in_days: u32,
        prob: f32,
    },
    Ending {
        id: String,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Condition {
    #[serde(default)]
    pub jobs: Vec<String>,
    #[serde(default)]
    pub tracks: Vec<String>,
    pub tier_min: Option<u8>,
    pub tier_max: Option<u8>,
    pub min_day: Option<u32>,
    pub uang_lt: Option<i64>,
    pub uang_gt: Option<i64>,
    pub utang_gt: Option<i64>,
    pub nama_baik_lt: Option<i32>,
    pub nama_baik_gt: Option<i32>,
    pub nurani_lt: Option<i32>,
    pub waras_lt: Option<i32>,
    pub flag_required: Option<String>,
    pub flag_absent: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chance {
    pub base: f32,
    pub skill: Option<Skill>,
    #[serde(default)]
    pub scale: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Schedule {
    pub event: String,
    pub in_days: u32,
    pub prob: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Choice {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub effects: Vec<Effect>,
    pub chance: Option<Chance>,
    #[serde(default)]
    pub on_fail: Vec<Effect>,
    #[serde(default)]
    pub schedule: Vec<Schedule>,
}

fn d_true() -> bool {
    true
}
fn d_weight() -> u32 {
    3
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub text: String,
    #[serde(default = "d_weight")]
    pub weight: u32,
    /// false = hanya muncul lewat jadwal (event tertunda).
    #[serde(default = "d_true")]
    pub random: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub when: Condition,
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub event_id: String,
    pub due_day: u32,
}
