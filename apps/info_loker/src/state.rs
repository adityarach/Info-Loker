//! State permainan utama INFO LOKER (v0.7 Clean-Slate Rebuild).
//!
//! Gameplay kerja **GTA / RPG nyata** di distrik terkurasi Kota Gemah Ripah:
//! - **Tukang Parkir**: kendaraan datang masuk ke Lahan Parkir Pasar -> tekan `[E]` (animasi `Wave` + peluit)
//!   -> dapat uang parkir langsung + tip saat bantu keluar!
//! - **Supir Angkot**: naik angkot biru (`[F]`) -> nyetir langsung dengan `WASD` -> berhenti di halte
//!   untuk jemput penumpang NPC -> antar ke tujuan untuk ongkos!
//! - **Papan Info Loker 3D**: kamera zoom mendekat ke papan kayu nyata, baca peluang/syarat/risiko.

use crate::district::{
    AMB_BAY_POS, AMB_BAY_YAW, AMB_CALLS, ANGKOT_BAY_POS, HOME_INTERACT_POS, KLINIK_POS,
    PARKING_DUTY_POS, PLAYER_SPAWN_POS, TAMBANG_POS,
};
use bevy::prelude::*;
use il_content::load_vertical_slice;
use il_core::ending::evaluate_ending;
use il_core::loker::{ApplyOutcome, Listing, ScamPattern, apply_listing, generate_listings};
use il_core::sim::Sim;
use il_core::{Content, Event, Rng, RunState, Skill, StatKey};
use il_platform::{
    BukuNasib, ChatMsg, LocalFsStorage, SessionProgress, WorldSnapshot, load_run, load_session,
    save_session,
};

pub const WORK_START_H: f32 = 7.0;
pub const REAL_SECONDS_PER_GAME_HOUR: f32 = 90.0;
pub const OPENING_DURATION: f32 = 14.0;

#[derive(Clone, Debug, PartialEq)]
pub struct GameSettings {
    pub bgm_volume: f32,
    pub sfx_volume: f32,
    pub muted: bool,
    pub mouse_sens: f32,
    pub fullscreen: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            bgm_volume: 0.45,
            sfx_volume: 0.65,
            muted: false,
            mouse_sens: 1.0,
            fullscreen: false,
        }
    }
}

impl GameSettings {
    pub fn clamp_all(&mut self) {
        self.bgm_volume = self.bgm_volume.clamp(0.0, 1.0);
        self.sfx_volume = self.sfx_volume.clamp(0.0, 1.0);
        self.mouse_sens = self.mouse_sens.clamp(0.5, 2.0);
    }

    pub fn to_kv(&self) -> String {
        format!(
            "bgm_volume={:.2}\nsfx_volume={:.2}\nmuted={}\nmouse_sens={:.2}\nfullscreen={}\n",
            self.bgm_volume, self.sfx_volume, self.muted, self.mouse_sens, self.fullscreen
        )
    }

    pub fn from_kv(raw: &str) -> Self {
        let mut s = Self::default();
        for line in raw.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "bgm_volume" => {
                    if let Ok(x) = v.parse::<f32>() {
                        s.bgm_volume = x;
                    }
                }
                "sfx_volume" => {
                    if let Ok(x) = v.parse::<f32>() {
                        s.sfx_volume = x;
                    }
                }
                "muted" => {
                    if let Ok(x) = v.parse::<bool>() {
                        s.muted = x;
                    }
                }
                "mouse_sens" => {
                    if let Ok(x) = v.parse::<f32>() {
                        s.mouse_sens = x;
                    }
                }
                "fullscreen" => {
                    if let Ok(x) = v.parse::<bool>() {
                        s.fullscreen = x;
                    }
                }
                _ => {}
            }
        }
        s.clamp_all();
        s
    }

    pub fn load(storage: &impl il_platform::Storage) -> Self {
        storage
            .read_string("settings")
            .ok()
            .flatten()
            .map(|raw| Self::from_kv(&raw))
            .unwrap_or_default()
    }

    pub fn save(&self, storage: &mut impl il_platform::Storage, debug_mode: bool) {
        if debug_mode {
            return;
        }
        let _ = storage.write_string("settings", &self.to_kv());
    }
}

pub struct ObjectiveInfo {
    pub title: String,
    pub hint: String,
    pub target_pos: Option<Vec2>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GamePhase {
    #[default]
    Opening,
    Menu,
    CharCreator,
    Roulette,
    Playing,
    Pause,
    Help,
    Settings,
    Phone,
    Board,
    Map,
    Jakarta,
    Sleeping,
    Event,
    BukuNasib,
    Credits,
    Ending,
}

/// Cuaca kondisional real-time (mengontrol hujan, angin, petir, audio & color grading).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weather {
    #[default]
    Clear,
    Overcast,
    Rain,
    Storm,
}

impl Weather {
    pub fn next(self) -> Self {
        match self {
            Self::Clear => Self::Overcast,
            Self::Overcast => Self::Rain,
            Self::Rain => Self::Storm,
            Self::Storm => Self::Clear,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Clear => "Cerah",
            Self::Overcast => "Mendung",
            Self::Rain => "Hujan",
            Self::Storm => "Badai Petir",
        }
    }
}

/// 4 distrik hidup di **Kota Gemah Ripah** (100% nama fiktif/plesetan).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DistrictId {
    #[default]
    PasarManggaMuda,
    SimpangKemakmuran,
    GangSempitHarapan,
    ArteriMedikaJaya,
}

pub const ALL_DISTRICTS: [DistrictId; 4] = [
    DistrictId::PasarManggaMuda,
    DistrictId::SimpangKemakmuran,
    DistrictId::GangSempitHarapan,
    DistrictId::ArteriMedikaJaya,
];

#[derive(Clone, Copy, Debug)]
pub struct DistrictProfile {
    pub name: &'static str,
    pub short: &'static str,
    pub vibe: &'static str,
    pub default_clock_h: f32,
    pub spawn: Vec2,
    /// Jumlah maksimum kendaraan ambient yang aktif di koridor utama.
    pub traffic_limit: usize,
    /// Tier kepadatan pejalan kaki / pedagang / parkir liar (1=santai, 2=ramai, 3=padat).
    pub crowd_tier: u8,
    /// 0.0 = kering pagi, 1.0 = aspal basah mengilap senja/malam.
    pub road_wetness: f32,
    pub fog_start: f32,
    pub fog_end: f32,
    pub sky_tint: [f32; 3],
    pub sky_mix: f32,
}

impl DistrictId {
    pub fn to_key(self) -> &'static str {
        match self {
            Self::PasarManggaMuda => "pasar_mangga_muda",
            Self::SimpangKemakmuran => "simpang_kemakmuran",
            Self::GangSempitHarapan => "gang_sempit_harapan",
            Self::ArteriMedikaJaya => "arteri_medika_jaya",
        }
    }

    pub fn from_key(raw: &str) -> Self {
        match raw.trim() {
            "simpang_kemakmuran" => Self::SimpangKemakmuran,
            "gang_sempit_harapan" => Self::GangSempitHarapan,
            "arteri_medika_jaya" => Self::ArteriMedikaJaya,
            _ => Self::PasarManggaMuda,
        }
    }

    pub fn profile(self) -> DistrictProfile {
        match self {
            Self::PasarManggaMuda => DistrictProfile {
                name: "Pasar Mangga Muda",
                short: "PASAR",
                vibe: "Parkir liar padat, pedagang kaki lima & pembeli",
                default_clock_h: 8.0,
                spawn: Vec2::new(19.5, 9.2),
                traffic_limit: 5,
                crowd_tier: 3,
                road_wetness: 0.25,
                fog_start: 48.0,
                fog_end: 185.0,
                sky_tint: [0.92, 0.86, 0.72],
                sky_mix: 0.14,
            },
            Self::SimpangKemakmuran => DistrictProfile {
                name: "Simpang Kemakmuran",
                short: "SIMPANG",
                vibe: "Macet merayap, aspal basah senja, layang & baliho",
                default_clock_h: 17.75,
                spawn: Vec2::new(-28.5, -6.3),
                traffic_limit: 10,
                crowd_tier: 3,
                road_wetness: 1.0,
                fog_start: 30.0,
                fog_end: 155.0,
                sky_tint: [0.88, 0.44, 0.30],
                sky_mix: 0.34,
            },
            Self::GangSempitHarapan => DistrictProfile {
                name: "Gang Sempit Harapan",
                short: "GANG",
                vibe: "Kampung kos santai, warga ramah, minim kendaraan",
                default_clock_h: 9.0,
                spawn: PLAYER_SPAWN_POS,
                traffic_limit: 2,
                crowd_tier: 1,
                road_wetness: 0.05,
                fog_start: 52.0,
                fog_end: 195.0,
                sky_tint: [0.68, 0.86, 0.96],
                sky_mix: 0.22,
            },
            Self::ArteriMedikaJaya => DistrictProfile {
                name: "Arteri Medika Jaya",
                short: "ARTERI",
                vibe: "Shift malam lembab, lampu jalan & sirene klinik",
                default_clock_h: 19.6,
                spawn: Vec2::new(34.0, -6.2),
                traffic_limit: 6,
                crowd_tier: 2,
                road_wetness: 0.85,
                fog_start: 28.0,
                fog_end: 145.0,
                sky_tint: [0.14, 0.24, 0.44],
                sky_mix: 0.35,
            },
        }
    }
}

/// Kartu nasib awal untuk **Roda Takdir** (gacha gratis in-game, nol uang asli / nol judi).
#[derive(Clone, Copy, Debug)]
pub struct FateCard {
    pub title: &'static str,
    pub district: &'static str,
    pub district_id: DistrictId,
    pub crowd_vibe: &'static str,
    pub twist: &'static str,
    pub rarity: &'static str,
    pub job_id: &'static str,
    pub clock_h: f32,
    pub uang: i64,
    pub utang: i64,
    pub ijazah: bool,
    pub spawn: Vec2,
}

pub const FATE_CARDS: [FateCard; 6] = [
    FateCard {
        title: "Tukang Parkir Liar",
        district: "Pasar Mangga Muda (KOPDUS)",
        district_id: DistrictId::PasarManggaMuda,
        crowd_vibe: "Padat motor parkir, abang gorengan & pembeli",
        twist: "Modal nekat + peluit retak warisan abang lama",
        rarity: "UMUM",
        job_id: "tukang_parkir",
        clock_h: 7.25,
        uang: 220_000,
        utang: 0,
        ijazah: false,
        spawn: Vec2::new(19.5, 9.2),
    },
    FateCard {
        title: "Juru Parkir Shift Senja",
        district: "Parkiran KOPDUS Merah Burgundi",
        district_id: DistrictId::PasarManggaMuda,
        crowd_vibe: "Ramai jam pulang kantor, aspal basah senja",
        twist: "Dapat rompi kusam (+tip lebih tipis, tapi aman)",
        rarity: "UMUM",
        job_id: "tukang_parkir",
        clock_h: 17.55,
        uang: 310_000,
        utang: 0,
        ijazah: false,
        spawn: Vec2::new(19.5, 9.2),
    },
    FateCard {
        title: "Kenek Angkot Koridor",
        district: "Simpang Kemakmuran (Layang)",
        district_id: DistrictId::SimpangKemakmuran,
        crowd_vibe: "Macet merayap, lampu rem di aspal basah, baliho",
        twist: "Hafal rute halte, tapi tagihan kos nunggak dikit",
        rarity: "BIASA",
        job_id: "supir_angkot",
        clock_h: 17.75,
        uang: 380_000,
        utang: 150_000,
        ijazah: false,
        spawn: Vec2::new(14.5, -5.8),
    },
    FateCard {
        title: "Perantau Gang Sempit",
        district: "Gang Sempit Harapan (OSM Asli)",
        district_id: DistrictId::GangSempitHarapan,
        crowd_vibe: "Gang berliku, ruko padat, jemuran & warga santai",
        twist: "Nemu Rp 50rb di jalan, tapi belum punya ijazah",
        rarity: "UMUM",
        job_id: "tukang_parkir",
        clock_h: 8.0,
        uang: 450_000,
        utang: 0,
        ijazah: false,
        spawn: PLAYER_SPAWN_POS,
    },
    FateCard {
        title: "Relawan Ambulans Malam",
        district: "Arteri Medika Jaya",
        district_id: DistrictId::ArteriMedikaJaya,
        crowd_vibe: "Hujan rintik malam, sirene merah-biru menyala",
        twist: "Gaji besar, tapi utang keluarga bikin deg-degan",
        rarity: "LANGKA",
        job_id: "supir_ambulans",
        clock_h: 19.6,
        uang: 620_000,
        utang: 450_000,
        ijazah: true,
        spawn: Vec2::new(34.0, -6.2),
    },
    FateCard {
        title: "Anak Magang Beruntung",
        district: "Kawasan Menara Sudirja",
        district_id: DistrictId::SimpangKemakmuran,
        crowd_vibe: "Gedung tinggi berkaca, pekerja berdasi & macet",
        twist: "Ijazah lengkap + modal lega, awas jebakan pinjol!",
        rarity: "HOKI",
        job_id: "tukang_parkir",
        clock_h: 9.0,
        uang: 880_000,
        utang: 200_000,
        ijazah: true,
        spawn: Vec2::new(-14.8, -6.3),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParkQuoteKind {
    AngryArrive,
    AngryExit,
    HappyArrive,
    HappyExit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PhoneTab {
    #[default]
    Home,
    Status,
    Karir,
    Toko,
    Target,
    Inbox,
    Pinjol,
}

#[derive(Clone, Copy, Debug)]
pub struct HousingInfo {
    pub tier: u8,
    pub name: &'static str,
    pub short: &'static str,
    pub cost: i64,
    pub sleep_energy: i32,
    pub sleep_waras: i32,
    pub sleep_nama: i32,
    pub perk: &'static str,
}

pub const HOUSING_TIERS: [HousingInfo; 4] = [
    HousingInfo {
        tier: 0,
        name: "Kos Putra Kipas",
        short: "Kos Kipas",
        cost: 0,
        sleep_energy: 0,
        sleep_waras: 0,
        sleep_nama: 0,
        perk: "Dasar, gerah tapi dekat warung Bu Sari",
    },
    HousingInfo {
        tier: 1,
        name: "Kos AC Bersih",
        short: "Kos AC",
        cost: 650_000,
        sleep_energy: 12,
        sleep_waras: 10,
        sleep_nama: 1,
        perk: "+12 Energi, +10 Waras, +1 Nama/hari",
    },
    HousingInfo {
        tier: 2,
        name: "Kontrakan Petak",
        short: "Kontrakan",
        cost: 2_500_000,
        sleep_energy: 18,
        sleep_waras: 16,
        sleep_nama: 2,
        perk: "+18 Energi, +16 Waras, +2 Nama/hari",
    },
    HousingInfo {
        tier: 3,
        name: "Rumah Klaster Asri",
        short: "Rumah Asri",
        cost: 12_000_000,
        sleep_energy: 25,
        sleep_waras: 24,
        sleep_nama: 5,
        perk: "+25 Energi, +24 Waras, +5 Nama/hari",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct VehicleInfo {
    pub tier: u8,
    pub name: &'static str,
    pub short: &'static str,
    pub cost: i64,
    pub speed_mult: f32,
    pub perk: &'static str,
}

pub const VEHICLE_TIERS: [VehicleInfo; 4] = [
    VehicleInfo {
        tier: 0,
        name: "Jalan Kaki",
        short: "Jalan Kaki",
        cost: 0,
        speed_mult: 1.00,
        perk: "Modal dengkul & sepatu kerja",
    },
    VehicleInfo {
        tier: 1,
        name: "Motor Bebek Bekas",
        short: "Motor Bebek",
        cost: 1_800_000,
        speed_mult: 1.28,
        perk: "+28% mobilitas keliling distrik",
    },
    VehicleInfo {
        tier: 2,
        name: "Motor Matic Baru",
        short: "Motor Matic",
        cost: 4_500_000,
        speed_mult: 1.44,
        perk: "+44% mobilitas & syarat karir naik",
    },
    VehicleInfo {
        tier: 3,
        name: "Mobil Niaga",
        short: "Mobil Niaga",
        cost: 14_000_000,
        speed_mult: 1.60,
        perk: "+60% mobilitas & aset armada",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct OutfitInfo {
    pub idx: usize,
    pub name: &'static str,
    pub cost: i64,
    pub top_idx: usize,
    pub top_color_idx: usize,
    pub bottom_idx: usize,
    pub bottom_color_idx: usize,
    pub nama_bonus: i32,
    pub perk: &'static str,
}

pub const OUTFIT_ITEMS: [OutfitInfo; 4] = [
    OutfitInfo {
        idx: 0,
        name: "Kaos Santai Putih",
        cost: 0,
        top_idx: 0,
        top_color_idx: 1,
        bottom_idx: 0,
        bottom_color_idx: 0,
        nama_bonus: 0,
        perk: "Setelan awal perantau",
    },
    OutfitInfo {
        idx: 1,
        name: "Kemeja Polo Navy",
        cost: 125_000,
        top_idx: 1,
        top_color_idx: 3,
        bottom_idx: 1,
        bottom_color_idx: 3,
        nama_bonus: 3,
        perk: "Rapi buat lamar kerja (+3 Nama)",
    },
    OutfitInfo {
        idx: 2,
        name: "Sweater Army & Denim",
        cost: 220_000,
        top_idx: 2,
        top_color_idx: 4,
        bottom_idx: 0,
        bottom_color_idx: 2,
        nama_bonus: 5,
        perk: "Hangat saat hujan (+5 Nama)",
    },
    OutfitInfo {
        idx: 3,
        name: "Polo Mustard Juragan",
        cost: 390_000,
        top_idx: 1,
        top_color_idx: 7,
        bottom_idx: 1,
        bottom_color_idx: 1,
        nama_bonus: 8,
        perk: "Aura juragan kota (+8 Nama)",
    },
];

#[derive(Clone, Copy, Debug)]
pub struct AchievementDef {
    pub id: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub reward: i64,
}

pub const ACHIEVEMENT_DEFS: [AchievementDef; 9] = [
    AchievementDef {
        id: "first_park",
        title: "Penguasa Parkir",
        desc: "Layani 1 kendaraan di KOPDUS",
        reward: 25_000,
    },
    AchievementDef {
        id: "park_10",
        title: "Juru Parkir Andal",
        desc: "Layani total 10 kendaraan",
        reward: 100_000,
    },
    AchievementDef {
        id: "first_upgrade",
        title: "Modal Kerja Pertama",
        desc: "Beli 1 perlengkapan kerja di Toko",
        reward: 35_000,
    },
    AchievementDef {
        id: "new_outfit",
        title: "Gaya Anak Kota",
        desc: "Beli & pakai baju baru di Toko",
        reward: 40_000,
    },
    AchievementDef {
        id: "cash_1m",
        title: "Tabungan Pertama",
        desc: "Kumpulkan saldo Rp 1.000.000",
        reward: 100_000,
    },
    AchievementDef {
        id: "upgrade_home",
        title: "Pindah Kos Layak",
        desc: "Upgrade hunian ke Kos AC / lebih tinggi",
        reward: 200_000,
    },
    AchievementDef {
        id: "first_vehicle",
        title: "Bukan Pejalan Kaki",
        desc: "Miliki motor/mobil pribadi",
        reward: 150_000,
    },
    AchievementDef {
        id: "debt_free_2m",
        title: "Bebas Jerat Utang",
        desc: "Saldo Rp 2.000.000 & Utang Rp 0",
        reward: 250_000,
    },
    AchievementDef {
        id: "tier2_career",
        title: "Naik Kelas!",
        desc: "Capai pekerjaan Tier 2 atau lebih tinggi",
        reward: 500_000,
    },
];

#[derive(Clone, Debug)]
pub struct CareerStep {
    #[cfg_attr(not(test), allow(dead_code))]
    pub job_id: &'static str,
    pub name: &'static str,
    pub tier: u8,
    pub wage: i64,
    pub min_modal: i64,
    pub min_nama: i32,
    pub min_vehicle: u8,
    pub unlocked: bool,
    pub is_current: bool,
}

#[derive(Clone, Debug)]
pub struct ActiveGoal {
    pub title: String,
    pub detail: String,
    pub progress: f32,
    pub reward_text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interact {
    Board,
    Home,
    EnterAngkot,
    EnterAmbulans,
    ParkVehicle,
    HelpExitVehicle,
    WarungMeal,
    RefuelStation,
    KlinikCheckIn,
    TambangShift,
    LocalTask,
}

#[derive(Resource)]
pub struct GameSession {
    pub phase: GamePhase,
    pub content: Content,
    pub storage: LocalFsStorage,
    pub buku_nasib: BukuNasib,
    pub selected_bg_idx: usize,
    pub run: RunState,
    pub rng: Rng,
    pub listings: Vec<Listing>,
    pub board_selected: usize,
    pub board_seen: bool,
    pub board_refreshes_left: u8,
    pub board_notice: String,
    pub active_event: Option<Event>,
    pub toast: String,
    pub has_saved_run: bool,
    pub save_slot: u8,
    pub confirm_overwrite: bool,
    pub save_failed: bool,
    pub player_pos: Vec2,
    pub player_yaw: f32,
    pub clock_h: f32,
    pub worked_today: bool,
    pub help_seen: bool,
    pub day_summary: String,
    // State kerja GTA/RPG aktif
    pub driving_angkot: bool,
    pub angkot_pos: Vec2,
    pub angkot_yaw: f32,
    pub angkot_speed: f32,
    pub angkot_passengers: u32,
    pub angkot_stops_today: u32,
    pub angkot_target_stop: usize,
    pub angkot_fuel: f32,
    pub boarding_time: f32,
    pub reset_parking: bool,
    pub parked_today: u32,
    /// Waiting bay and vehicle type, refreshed from the live queue each frame.
    pub parking_target: Option<(Vec2, bool)>,
    pub parking_started: bool,
    pub park_complaints: i64,
    pub park_tips: i64,
    pub shift_cash_earned: i64,
    // Ambulans & Tambang
    pub driving_ambulans: bool,
    pub amb_pos: Vec2,
    pub amb_yaw: f32,
    pub amb_speed: f32,
    pub amb_siren: bool,
    pub amb_has_patient: bool,
    pub amb_call_pos: Vec2,
    pub amb_call_idx: usize,
    /// Fase animasi pasien nyata: 0=menunggu, 1=naik ke ambulans, 2=di dalam, 3=turun ke klinik.
    pub amb_patient_phase: u8,
    pub amb_patient_timer: f32,
    pub amb_calls_done: u32,
    pub wrong_way: bool,
    pub tambang_shifts_today: u32,
    pub extra_route: bool,
    pub extra_paid: bool,
    // Investigasi papan loker & HP
    pub chatted_ids: Vec<u64>,
    pub checked_addr_ids: Vec<u64>,
    pub board_chat_reply: String,
    pub phone_tab: PhoneTab,
    pub inbox: Vec<ChatMsg>,
    pub has_shoes: bool,
    pub has_fan: bool,
    pub has_vest: bool,
    pub has_laptop: bool,
    pub housing_tier: u8,
    pub vehicle_tier: u8,
    pub outfit_mask: u8,
    pub wardrobe: il_platform::Wardrobe,
    pub reload_look: bool,
    pub active_outfit: usize,
    pub pending_outfit: Option<usize>,
    pub achievements: Vec<String>,
    pub claimed_achievements: Vec<String>,
    pub total_parked_all: u32,
    pub total_angkot_stops_all: u32,
    pub shop_page: u8,
    pub achievement_toast: Option<(String, i64, f32)>,
    pub settings: GameSettings,
    pub active_district: DistrictId,
    pub weather: Weather,
    pub wind_strength: f32,
    pub lightning_flash: f32,
    pub opening_time: f32,
    pub roulette_time: f32,
    pub roulette_target: usize,
    pub roulette_shown: usize,
    pub roulette_settled: bool,
    pub help_return: GamePhase,
    pub settings_return: GamePhase,
    pub police_pullover_timer: f32,
    pub debug_mode: bool,
}

impl GameSession {
    pub fn init() -> Self {
        Self::with_storage(
            LocalFsStorage::default_game_dir(),
            std::env::var("INFO_LOKER_DEBUG").is_ok(),
        )
    }

    pub(crate) fn with_storage(storage: LocalFsStorage, debug_mode: bool) -> Self {
        let content = load_vertical_slice().expect("konten vertical slice valid");
        let buku_nasib = BukuNasib::load(&storage);
        let settings = GameSettings::load(&storage);
        let has_saved_run = !matches!(load_run(&storage, 0), Ok(None));
        let seed = current_seed();
        let sim = Sim::new(&content, seed);
        let run = sim.start_run(&content.backgrounds()[0].id);

        Self {
            phase: GamePhase::Opening,
            content,
            storage,
            buku_nasib,
            selected_bg_idx: 0,
            run,
            rng: Rng::new(seed ^ 0x55AA_1234),
            listings: Vec::new(),
            board_selected: 0,
            board_seen: false,
            board_refreshes_left: 2,
            board_notice: String::new(),
            active_event: None,
            toast: "Selamat datang di Kota Gemah Ripah! Pilih latar belakangmu.".into(),
            has_saved_run,
            save_slot: 0,
            confirm_overwrite: false,
            save_failed: false,
            player_pos: PLAYER_SPAWN_POS,
            player_yaw: -std::f32::consts::FRAC_PI_2,
            clock_h: WORK_START_H,
            worked_today: false,
            help_seen: false,
            day_summary: String::new(),
            driving_angkot: false,
            angkot_pos: ANGKOT_BAY_POS,
            angkot_yaw: -std::f32::consts::FRAC_PI_2,
            angkot_speed: 0.0,
            angkot_passengers: 0,
            angkot_stops_today: 0,
            angkot_target_stop: 1,
            angkot_fuel: 100.0,
            boarding_time: 0.,
            reset_parking: true,
            parked_today: 0,
            parking_target: None,
            parking_started: false,
            park_complaints: 0,
            park_tips: 0,
            shift_cash_earned: 0,
            driving_ambulans: false,
            amb_pos: AMB_BAY_POS,
            amb_yaw: AMB_BAY_YAW,
            amb_speed: 0.0,
            amb_siren: false,
            amb_has_patient: false,
            amb_call_pos: AMB_CALLS[0].0,
            amb_call_idx: 0,
            amb_patient_phase: 0,
            amb_patient_timer: 0.0,
            amb_calls_done: 0,
            wrong_way: false,
            tambang_shifts_today: 0,
            extra_route: false,
            extra_paid: false,
            chatted_ids: Vec::new(),
            checked_addr_ids: Vec::new(),
            board_chat_reply: String::new(),
            phone_tab: PhoneTab::Home,
            inbox: initial_inbox(),
            has_shoes: false,
            has_fan: false,
            has_vest: false,
            has_laptop: false,
            housing_tier: 0,
            vehicle_tier: 0,
            outfit_mask: 1,
            wardrobe: il_platform::Wardrobe::default(),
            reload_look: false,
            active_outfit: 0,
            pending_outfit: None,
            achievements: Vec::new(),
            claimed_achievements: Vec::new(),
            total_parked_all: 0,
            total_angkot_stops_all: 0,
            shop_page: 0,
            achievement_toast: None,
            settings,
            active_district: DistrictId::PasarManggaMuda,
            weather: Weather::Clear,
            wind_strength: 0.14,
            lightning_flash: 0.0,
            opening_time: 0.0,
            roulette_time: 0.0,
            roulette_target: 0,
            roulette_shown: 0,
            roulette_settled: false,
            help_return: GamePhase::Playing,
            settings_return: GamePhase::Menu,
            police_pullover_timer: 0.0,
            debug_mode,
        }
    }

    pub fn begin_roulette(&mut self) {
        self.roulette_target = (self.rng.next_u64() as usize) % FATE_CARDS.len();
        self.roulette_time = 0.0;
        self.roulette_shown = 0;
        self.roulette_settled = false;
        self.phase = GamePhase::Roulette;
    }

    pub fn apply_fate_and_start(&mut self) {
        let fate = FATE_CARDS[self.roulette_target % FATE_CARDS.len()];
        // Reset penuh agar pekerjaan, timer parkir, pasien, dan angkot sebelumnya tidak pernah tersisa!
        self.prepare_new_run();
        self.run.job_id = fate.job_id.to_string();
        self.run.uang = fate.uang;
        self.run.utang = fate.utang;
        self.run.ijazah = fate.ijazah;
        self.refresh_listings();
        self.active_district = fate.district_id;
        self.weather = match fate.district_id {
            DistrictId::ArteriMedikaJaya => Weather::Rain,
            DistrictId::SimpangKemakmuran => Weather::Overcast,
            DistrictId::PasarManggaMuda | DistrictId::GangSempitHarapan => Weather::Clear,
        };
        self.clock_h = fate.clock_h;
        self.player_pos = match fate.job_id {
            "supir_angkot" | "kenek_angkot" => ANGKOT_BAY_POS + Vec2::new(0.0, -2.5),
            "supir_ambulans" => AMB_BAY_POS + Vec2::new(0.0, -2.6),
            _ => fate.spawn,
        };
        self.driving_angkot = false;
        self.driving_ambulans = false;
        self.amb_pos = AMB_BAY_POS;
        self.amb_yaw = AMB_BAY_YAW;
        self.amb_speed = 0.0;
        self.amb_has_patient = false;
        self.amb_patient_phase = 0;
        self.amb_call_idx = 0;
        self.amb_call_pos = AMB_CALLS[0].0;
        self.amb_calls_done = 0;
        self.angkot_pos = ANGKOT_BAY_POS;
        self.angkot_yaw = -std::f32::consts::FRAC_PI_2;
        self.angkot_speed = 0.0;
        self.angkot_passengers = 0;
        self.angkot_stops_today = 0;
        self.angkot_target_stop = 1;
        self.parked_today = 0;
        self.parking_target = None;
        self.parking_started = false;
        self.run.flags.remove("kopdus_lembur");
        self.run.flags.remove("angkot_lembur");
        self.park_complaints = 0;
        self.park_tips = 0;
        self.worked_today = false;
        self.wrong_way = false;
        self.reset_parking = true;
        self.board_seen = true;
        self.phase = GamePhase::Playing;
        self.toast = format!(
            "Takdirmu: {} di {}! ({})",
            fate.title,
            fate.district_id.profile().name,
            fate.twist
        );
        self.persist_save();
    }

    /// Tentukan distrik acak/konsisten untuk jenis pekerjaan agar pindah kerja terasa pindah suasana.
    pub fn job_district(job_id: &str, salt: u64) -> DistrictId {
        match job_id {
            "supir_angkot" | "kenek_angkot" | "supir_travel" | "pemilik_rental" => {
                DistrictId::SimpangKemakmuran
            }
            "supir_ambulans" | "staf_klinik" => DistrictId::ArteriMedikaJaya,
            "tukang_parkir" | "juru_parkir_resmi" => DistrictId::PasarManggaMuda,
            _ => ALL_DISTRICTS[(salt as usize) % ALL_DISTRICTS.len()],
        }
    }

    pub fn travel_to_district(&mut self, district: DistrictId, move_player: bool) {
        if self.driving_angkot || self.driving_ambulans || self.amb_has_patient {
            self.toast = "Selesaikan pengantaran dan turun sebelum pindah distrik.".into();
            return;
        }
        let prof = district.profile();
        self.active_district = district;
        self.extra_route = false;
        if self.debug_mode {
            self.clock_h = prof.default_clock_h;
        }
        self.weather = match district {
            DistrictId::ArteriMedikaJaya => Weather::Rain,
            DistrictId::SimpangKemakmuran => Weather::Overcast,
            DistrictId::PasarManggaMuda | DistrictId::GangSempitHarapan => Weather::Clear,
        };
        if move_player {
            self.player_pos = prof.spawn;
        }
        self.driving_angkot = false;
        self.driving_ambulans = false;
        self.toast = format!(
            "Tiba di {} ({}) — {}.",
            prof.name,
            self.weather.label(),
            prof.vibe
        );
        self.persist_save();
    }

    fn district_key(slot: u8) -> String {
        format!("district_slot_{slot}")
    }

    pub fn save_settings(&mut self) {
        self.settings.clamp_all();
        self.settings.save(&mut self.storage, self.debug_mode);
    }

    fn reset_session(&mut self) {
        let fresh = Self::with_storage(self.storage.clone(), self.debug_mode);
        *self = Self {
            selected_bg_idx: self.selected_bg_idx,
            save_slot: self.save_slot,
            has_saved_run: self.has_saved_run,
            help_seen: self.help_seen,
            settings: self.settings.clone(),
            ..fresh
        };
    }

    pub fn apply_debug_env(&mut self) {
        let Ok(mode) = std::env::var("INFO_LOKER_DEBUG") else {
            return;
        };
        self.start_new_run();
        self.help_seen = true;
        match mode.as_str() {
            "cerita" => {
                self.active_event = self.content.event("sari_pesan").cloned();
                self.phase = GamePhase::Event;
            }
            "board" => self.open_board(),
            "board_chat" => {
                self.open_board();
                self.chat_selected_listing();
            }
            "phone" => {
                self.phone_tab = PhoneTab::Home;
                self.phase = GamePhase::Phone;
            }
            "phone_wallet" => {
                self.phone_tab = PhoneTab::Status;
                self.phase = GamePhase::Phone;
            }
            "phone_karir" => {
                self.phone_tab = PhoneTab::Karir;
                self.phase = GamePhase::Phone;
            }
            "phone_inbox" => {
                self.phone_tab = PhoneTab::Inbox;
                self.phase = GamePhase::Phone;
            }
            "phone_toko" => {
                self.shop_page = 2;
                self.phone_tab = PhoneTab::Toko;
                self.phase = GamePhase::Phone;
            }
            "phone_target" => {
                self.run.uang = 650_000;
                self.total_parked_all = 4;
                self.achievements = vec!["first_park".into()];
                self.phone_tab = PhoneTab::Target;
                self.phase = GamePhase::Phone;
            }
            "map" => self.phase = GamePhase::Map,
            "jakarta" | "jakarta_driver" => self.phase = GamePhase::Jakarta,
            "sleep_bed" | "sleep_day" | "sleep_dark" | "sleep_wake" => {
                self.parked_today = 3;
                self.shift_cash_earned = 14_000;
                self.has_fan = true;
                self.clock_h = if mode == "sleep_day" { 11.5 } else { 21.5 };
                self.phase = GamePhase::Sleeping;
            }
            "help" | "howto" => {
                self.help_return = GamePhase::Menu;
                self.phase = GamePhase::Help;
            }
            "settings" => {
                self.settings_return = GamePhase::Menu;
                self.phase = GamePhase::Settings;
            }
            "opening" => {
                self.opening_time = 1.6;
                self.phase = GamePhase::Opening;
            }
            "opening_kopdus" => {
                self.opening_time = 8.4;
                self.phase = GamePhase::Opening;
            }
            "roulette" => {
                self.roulette_target = 2;
                self.roulette_shown = 2;
                self.roulette_settled = true;
                self.roulette_time = 2.6;
                self.phase = GamePhase::Roulette;
            }
            "dusk_street" => {
                self.active_district = DistrictId::SimpangKemakmuran;
                self.clock_h = 17.75;
                self.board_seen = true;
                self.player_pos = Vec2::new(-28.5, -6.3);
                self.toast =
                    "Senja macet di Simpang Kemakmuran: aspal basah, jalan layang & baliho satir!"
                        .into();
                self.phase = GamePhase::Playing;
            }
            "dusk_parkir" => {
                self.active_district = DistrictId::PasarManggaMuda;
                self.clock_h = 17.65;
                self.board_seen = true;
                self.reset_parking = false;
                self.player_pos = Vec2::new(19.5, 9.2);
                self.toast =
                    "Shift senja Pasar Mangga Muda (KOPDUS) · Aspal basah memantulkan lampu."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "district_pasar" => {
                self.board_seen = true;
                self.reset_parking = false;
                self.travel_to_district(DistrictId::PasarManggaMuda, true);
                self.phase = GamePhase::Playing;
            }
            "district_simpang" => {
                self.board_seen = true;
                self.travel_to_district(DistrictId::SimpangKemakmuran, true);
                self.phase = GamePhase::Playing;
            }
            "district_gang" => {
                self.board_seen = true;
                self.travel_to_district(DistrictId::GangSempitHarapan, true);
                self.phase = GamePhase::Playing;
            }
            "district_arteri" => {
                self.board_seen = true;
                self.travel_to_district(DistrictId::ArteriMedikaJaya, true);
                self.phase = GamePhase::Playing;
            }
            "storm" => {
                self.board_seen = true;
                self.travel_to_district(DistrictId::SimpangKemakmuran, true);
                self.weather = Weather::Storm;
                self.wind_strength = 1.0;
                self.lightning_flash = 0.65;
                self.clock_h = 18.4;
                self.toast =
                    "Badai petir di Simpang Kemakmuran: hujan partikel, angin, kilat & guntur [F9]!"
                        .into();
                self.phase = GamePhase::Playing;
            }
            "morning_fx" => {
                self.board_seen = true;
                self.travel_to_district(DistrictId::GangSempitHarapan, true);
                self.weather = Weather::Clear;
                self.clock_h = 8.4;
                self.player_pos = Vec2::new(-52.0, -9.8);
                self.toast =
                    "Bukit noise displacement, rumput instanced & volumetric light pagi hari."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "amb_pickup" => {
                self.run.job_id = "supir_ambulans".into();
                self.board_seen = true;
                self.travel_to_district(DistrictId::ArteriMedikaJaya, true);
                self.driving_ambulans = true;
                self.amb_siren = true;
                self.amb_pos = Vec2::new(-28.5, 3.6);
                self.amb_yaw = std::f32::consts::FRAC_PI_2;
                self.amb_call_idx = 0;
                self.amb_call_pos = AMB_CALLS[0].0;
                self.amb_patient_phase = 1;
                self.amb_patient_timer = 0.85;
                self.player_pos = self.amb_pos;
                self.toast =
                    "Pasien berjalan naik ke pintu belakang ambulans (LHT jalur Barat)!".into();
                self.phase = GamePhase::Playing;
            }
            "amb_dropoff" => {
                self.run.job_id = "supir_ambulans".into();
                self.board_seen = true;
                self.travel_to_district(DistrictId::ArteriMedikaJaya, true);
                self.driving_ambulans = true;
                self.amb_siren = true;
                self.amb_pos = AMB_BAY_POS;
                self.amb_yaw = AMB_BAY_YAW;
                self.amb_has_patient = true;
                self.amb_patient_phase = 3;
                self.amb_patient_timer = 0.95;
                self.player_pos = self.amb_pos;
                self.toast =
                    "Pasien turun & berjalan masuk ke IGD Klinik Harapan (LHT jalur Timur)!".into();
                self.phase = GamePhase::Playing;
            }
            "menu" => self.phase = GamePhase::Menu,
            "pause" => self.phase = GamePhase::Pause,
            "phone_broke" => {
                self.run.uang = 45_000;
                self.run.utang = 2_500_000;
                self.phone_tab = PhoneTab::Status;
                self.phase = GamePhase::Phone;
            }
            "phone_sultan" => {
                self.run.uang = 4_850_000;
                self.run.utang = 0;
                self.phone_tab = PhoneTab::Status;
                self.phase = GamePhase::Phone;
            }
            "langit" | "langit_malam" | "langit_senja" => {
                self.clock_h = match mode.as_str() {
                    "langit_malam" => 21.,
                    "langit_senja" => 17.6,
                    _ => 8.,
                };
                self.weather = Weather::Clear;
                self.phase = GamePhase::Playing;
            }
            "simpang" => {
                self.active_district = DistrictId::SimpangKemakmuran;
                self.clock_h = 9.2;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(-10.5, -6.4);
                self.toast =
                    "Persimpangan APILL 50 detik (Permenhub): hitung mundur LED angka detik & zebra cross."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "angkot_board" => {
                self.run.job_id = "supir_angkot".into();
                self.active_district = DistrictId::SimpangKemakmuran;
                self.clock_h = 9.4;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.driving_angkot = true;
                self.angkot_target_stop = 1;
                self.angkot_stops_today = 1;
                self.angkot_passengers = 2;
                self.angkot_pos = Vec2::new(82.0, -3.55);
                self.angkot_yaw = AMB_BAY_YAW;
                self.angkot_speed = 0.0;
                self.boarding_time = 0.85;
                self.player_pos = self.angkot_pos;
                self.toast = "Penumpang turun bayar & bilang makasih, penumpang baru naik di Halte Masjid Agung!".into();
                self.phase = GamePhase::Playing;
            }
            "city_landmarks" => {
                self.active_district = DistrictId::SimpangKemakmuran;
                self.clock_h = 9.8;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(46.0, 6.2);
                self.toast = "Koridor Timur Kota Gemah Ripah: SPBU 34.101, Masjid Agung Al-Ikhlas, SMK Negeri 1 & CBD Timur Laut.".into();
                self.phase = GamePhase::Playing;
            }
            "city_gateway" => {
                self.active_district = DistrictId::SimpangKemakmuran;
                self.clock_h = 9.6;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(104.0, -6.3);
                self.toast = "Gerbang Batas Kota Gemah Ripah (±126,5 m) — bebas barrier oranye & bukit polos!".into();
                self.phase = GamePhase::Playing;
            }
            "marshal" => {
                self.active_district = DistrictId::PasarManggaMuda;
                self.clock_h = 9.4;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.reset_parking = false;
                self.player_pos = Vec2::new(23.8, 10.6);
                self.player_yaw = -1.25;
                self.toast =
                    "Juru Parkir KOPDUS: tangan kiri tiup peluit, tangan kanan aba-aba terus / op!"
                        .into();
                self.phase = GamePhase::Playing;
            }
            "hero_back" => {
                self.active_district = DistrictId::GangSempitHarapan;
                self.clock_h = 9.2;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(-14.8, -6.3);
                self.player_yaw = -std::f32::consts::FRAC_PI_2;
                self.toast =
                    "Verifikasi punggung kaus hero & langkah jalan biomekanis (bebas sobek, langkah ramping)."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "bakso" => {
                self.active_district = DistrictId::GangSempitHarapan;
                self.clock_h = 9.5;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(-18.2, 6.4);
                self.player_yaw = 1.1;
                self.toast =
                    "Verifikasi pedagang Gerobak Bakso SW (bebas jalan di tempat / tabrak gerobak)."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "flyover" => {
                self.active_district = DistrictId::GangSempitHarapan;
                self.clock_h = 13.75;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(-6.2, 36.2);
                self.player_yaw = -2.35;
                self.toast =
                    "Kolong Jalan Layang Kemakmuran: bentang bersih melintasi jalan NS tanpa pilar di aspal & bebas tembus rumah."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "polisi" => {
                self.active_district = DistrictId::SimpangKemakmuran;
                self.clock_h = 9.5;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(8.5, -6.4);
                self.toast =
                    "TILANG POLANTAS! Pelanggar lampu merah dihentikan petugas di Simpang (Denda Rp 50.000)."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "malam_kopdus" => {
                self.active_district = DistrictId::PasarManggaMuda;
                self.clock_h = 21.5;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.reset_parking = false;
                self.player_pos = Vec2::new(19.5, 9.2);
                self.toast =
                    "Shift malam KOPDUS (21:30): lampu sorot LED parkiran & kanopi terang benderang!"
                        .into();
                self.phase = GamePhase::Playing;
            }
            "malam_warung" => {
                self.active_district = DistrictId::GangSempitHarapan;
                self.clock_h = 21.5;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(-14.5, -6.2);
                self.toast =
                    "Malam di Warung Bu Sari & Kos Putra (21:30): lampu jalan & warung terang, warga sebagian pulang."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "bump" => {
                self.active_district = DistrictId::PasarManggaMuda;
                self.clock_h = 9.0;
                self.weather = Weather::Clear;
                self.board_seen = true;
                self.player_pos = Vec2::new(-22.8, -6.3);
                self.toast =
                    "Polisi tidur parabolis tunggal dengan fisik suspensi, spanduk & kabel PLN kanan-kiri."
                        .into();
                self.phase = GamePhase::Playing;
            }
            "faces" | "hero_ibot" | "hero_ibot_3q" => {
                self.board_seen = true;
                self.player_pos = Vec2::new(-14.9, -7.8);
                self.player_yaw = std::f32::consts::PI;
                self.toast = if mode == "faces" {
                    "Warga Kota Gemah Ripah (peci, hijab, helm, wajah berbeda).".into()
                } else {
                    "Hero realistis MPFB2 (bisa dikustom ala GTA 5 di [U]).".into()
                };
                self.phase = GamePhase::Playing;
            }
            "creator_male"
            | "creator_preset_tegas"
            | "creator_preset_lembut"
            | "creator_preset_oval"
            | "creator_alt"
            | "creator_full"
            | "creator_female"
            | "creator_sweater"
            | "creator_shorts"
            | "studio"
            | "studio_poor"
            | "studio_body"
            | "studio_style"
            | "studio_face"
            | "studio_shoes" => {
                if mode.starts_with("studio") {
                    self.run.uang = if mode == "studio_poor" {
                        10_000
                    } else {
                        650_000
                    };
                }
                self.board_seen = true;
                self.phase = GamePhase::CharCreator;
            }
            "bonus_pasar" | "bonus_gang" | "bonus_simpang" | "bonus_arteri" => {
                self.active_district = match mode.as_str() {
                    "bonus_gang" => DistrictId::GangSempitHarapan,
                    "bonus_simpang" => DistrictId::SimpangKemakmuran,
                    "bonus_arteri" => DistrictId::ArteriMedikaJaya,
                    _ => DistrictId::PasarManggaMuda,
                };
                self.parked_today = 3;
                self.shift_cash_earned = 9000;
                self.extra_route = true;
                let place = crate::local::stop(self.active_district);
                self.player_pos = place.counter() + Vec2::new(0.78, place.front * 0.82);
                self.player_yaw = crate::motion::angle(place.vendor() - self.player_pos);
                self.clock_h = if mode == "bonus_arteri" { 19.9 } else { 11.3 };
                self.toast =
                    "Pilihan setelah shift · Bantu warga sekitar atau langsung pulang.".into();
                self.phase = GamePhase::Playing;
            }
            "pulang" => {
                self.parked_today = 3;
                self.shift_cash_earned = 9000;
                self.toast =
                    "Uang parkir sudah masuk. Tidur di kos untuk melihat rekap hari ini.".into();
                self.player_pos = Vec2::new(12., 8.);
                self.phase = GamePhase::Playing;
            }
            "parkir" | "parkir_malam" | "parkir_angry" | "kedatangan" | "pelanggan" | "pintu"
            | "car_seated" | "bike_rider" => {
                if mode == "parkir_malam" {
                    self.clock_h = 19.5;
                }
                self.board_seen = true;
                self.reset_parking = false;
                self.toast = if mode == "parkir_angry" {
                    "woi tukang parkir pea mana ini??".into()
                } else {
                    "Jaga parkiran KOPDUS! Motor & mobil datang acak (batas tunggu 60 dtk).".into()
                };
                self.player_pos = Vec2::new(19.5, 9.2);
                self.player_yaw = std::f32::consts::PI;
                self.parked_today = 1;
                self.park_tips = 1_000;
                self.phase = GamePhase::Playing;
            }
            "angkot" | "map_angkot" | "angkot_turn" | "angkot_driver" => {
                self.run.job_id = "supir_angkot".into();
                self.active_district = DistrictId::SimpangKemakmuran;
                self.driving_angkot = true;
                self.angkot_passengers = 3;
                self.angkot_fuel = 78.0;
                if mode != "angkot" && mode != "angkot_driver" {
                    self.angkot_stops_today = 1;
                    self.angkot_target_stop = 2;
                    self.angkot_pos.x = if mode == "angkot_turn" { 43. } else { 32.5 };
                }
                self.toast = "Antar penumpang ke tiga halte, lalu pulang ke kos.".into();
                self.player_pos = self.angkot_pos;
                self.phase = if mode == "map_angkot" {
                    GamePhase::Map
                } else {
                    GamePhase::Playing
                };
            }
            "ambulans" | "amb_driver" => {
                self.run.job_id = "supir_ambulans".into();
                self.driving_ambulans = true;
                self.amb_siren = true;
                self.amb_pos = Vec2::new(8.0, 2.6);
                self.amb_yaw = std::f32::consts::FRAC_PI_2;
                self.toast =
                    "Sirene aktif! Jemput pasien darurat lalu antar ke Klinik Harapan.".into();
                self.player_pos = self.amb_pos;
                self.phase = GamePhase::Playing;
            }
            _ => self.phase = GamePhase::Playing,
        }
    }

    pub fn workplace_for(&self, job_id: &str) -> (Vec2, String) {
        match job_id {
            "tukang_parkir" | "juru_parkir_resmi" => (PARKING_DUTY_POS, "Parkiran KOPDUS".into()),
            "kenek_angkot" | "supir_angkot" | "supir_travel" | "pemilik_rental" => {
                (ANGKOT_BAY_POS, "Pangkalan Angkot Timur".into())
            }
            "supir_ambulans" => (KLINIK_POS + Vec2::new(0.0, 6.0), "Klinik Harapan".into()),
            _ => (TAMBANG_POS + Vec2::new(0.0, -6.0), "Kantor Tambang".into()),
        }
    }

    pub fn overtime(&self) -> bool {
        self.is_parking_job()
            && self.parked_today >= 3
            && self.clock_h < 22.
            && self.run.flag("kopdus_lembur") > 0
            && !self.extra_route
            && !self.extra_paid
    }

    pub fn angkot_overtime(&self) -> bool {
        self.is_angkot_job()
            && self.angkot_stops_today >= 3
            && self.clock_h < 22.
            && self.run.flag("angkot_lembur") > 0
            && !self.extra_route
            && !self.extra_paid
    }

    pub fn toggle_overtime(&mut self) {
        if self.is_parking_job() && self.parked_today >= 3 && self.clock_h < 22. && !self.extra_paid
        {
            let active = !self.overtime();
            self.extra_route = false;
            self.run
                .flags
                .insert("kopdus_lembur".into(), i32::from(active));
            self.toast = if active {
                "Lanjut jaga Kopdus. Tekan [Y] untuk selesai."
            } else {
                "Jaga selesai. Ikuti rute pulang atau bantu warga."
            }
            .into();
            self.persist_save();
        } else if self.is_angkot_job()
            && self.angkot_stops_today >= 3
            && self.clock_h < 22.
            && !self.extra_paid
        {
            let active = !self.angkot_overtime();
            self.extra_route = false;
            self.run
                .flags
                .insert("angkot_lembur".into(), i32::from(active));
            self.toast = if active {
                "Lanjut narik lembur keliling 6 halte Kota Gemah Ripah! Tekan [Y] bila selesai."
            } else {
                "Lembur angkot selesai. Pulang ke Kos Putra atau [T] bantu warga."
            }
            .into();
            self.persist_save();
        }
    }

    pub fn story_hint(&self) -> Option<String> {
        if self.run.flag("sari_tamat") > 0 {
            None
        } else if self.run.flag("sari_cek") > 0 {
            let n = self.run.flag("sari_alamat");
            Some(if n >= 2 {
                "Dini · Dua alamat siap untuk rekap hari.".into()
            } else {
                format!("Dini · Cek alamat {n}/2 di papan loker [I]")
            })
        } else if self.run.flag("sari_titip") > 0 {
            Some(
                if self.run.flag("sari_warga") > 0 {
                    "Dini · Kontak didapat. Tidur di kos."
                } else {
                    "Dini · Bantu warga setelah shift [T]"
                }
                .into(),
            )
        } else {
            None
        }
    }

    pub fn current_objective(&self) -> ObjectiveInfo {
        let dist = |p: Vec2| format!(" ({:.0} m)", p.distance(self.player_pos));
        let done = self.shift_work_fraction() >= 1.;
        if self.driving_angkot || self.driving_ambulans {
            let goal = self.transport_goal();
            let meters = crate::transit::remaining(self.player_pos, goal);
            let title = if done {
                "Shift selesai · Kos Putra".into()
            } else if self.driving_ambulans {
                match self.amb_patient_phase {
                    1 => "Pasien sedang naik".into(),
                    3 => "Pasien menuju pintu klinik".into(),
                    2 => "Antar ke Klinik Harapan".into(),
                    _ => format!(
                        "Jemput · {}",
                        AMB_CALLS[self.amb_call_idx].1.split(" (").next().unwrap()
                    ),
                }
            } else if self.boarding_time > 0. {
                "Penumpang turun & naik di halte".into()
            } else if self.angkot_overtime() {
                format!(
                    "Lembur · {} ({} pnp)",
                    crate::district::ANGKOT_STOPS[self.angkot_target_stop].1,
                    self.angkot_passengers
                )
            } else {
                format!(
                    "Halte {}/3 · {} ({} pnp)",
                    (self.angkot_stops_today + 1).min(3),
                    crate::district::ANGKOT_STOPS[self.angkot_target_stop].1,
                    self.angkot_passengers
                )
            };
            return ObjectiveInfo {
                title: if self.transferring() {
                    title
                } else {
                    format!("{title} ({meters:.0} m)")
                },
                hint: self.driving_hint(),
                target_pos: Some(goal),
            };
        }
        if let Some(objective) = self.extra_objective() {
            return objective;
        }
        if done
            && !self.overtime()
            && self.run.flag("sari_cek") > 0
            && self.run.flag("sari_alamat") < 2
            && !self.listings.is_empty()
            && self.clock_h < 23.65
        {
            let board = crate::district::BOARD_POS + Vec2::Y * 1.2;
            return ObjectiveInfo {
                title: format!("Bantu Dini · Papan loker{}", dist(board)),
                hint: "[E] Buka papan · Pilih dua brosur berbeda dan tekan [I] untuk tiap alamat."
                    .into(),
                target_pos: Some(board),
            };
        }
        if self.is_parking_job() && done && !self.overtime() {
            let need_sleep = self.clock_h >= 18.5 || self.run.stats.get(StatKey::Energi) <= 15;
            if need_sleep {
                return ObjectiveInfo {
                    title: format!("Kopdus · Waktunya istirahat{}", dist(HOME_INTERACT_POS)),
                    hint: format!(
                        "Tunai Rp{} · [E] Tidur malam di Kos Putra{}",
                        fmt_rp(self.shift_cash_earned),
                        if self.can_do_extra() {
                            "\n[T] Bantu warga dulu"
                        } else {
                            ""
                        }
                    ),
                    target_pos: Some(HOME_INTERACT_POS),
                };
            }
            return ObjectiveInfo {
                title: "Target Kopdus tercapai · Eksplor kota".into(),
                hint: format!(
                    "Tunai Rp{} · Cek Papan Loker [E], makan di Warung{}{}",
                    fmt_rp(self.shift_cash_earned),
                    if self.can_do_extra() {
                        ", [T] bantu warga"
                    } else {
                        ""
                    },
                    if self.clock_h < 22. && !self.extra_paid {
                        ", atau [Y] lanjut jaga."
                    } else {
                        "."
                    }
                ),
                target_pos: Some(crate::district::BOARD_POS + Vec2::Y * 1.2),
            };
        }
        if self.is_parking_job() && !self.extra_paid && self.clock_h < 22.0 {
            let (target, car) = self.parking_target.unwrap_or((PARKING_DUTY_POS, false));
            let near = self.player_pos.distance(target) <= 5.;
            let kind = if car { "mobil" } else { "motor" };
            let extra = if self.overtime() {
                " · [Y] Selesai"
            } else {
                ""
            };
            let hint = if !self.parking_started && self.player_pos.distance(PARKING_DUTY_POS) > 13.
            {
                "Ikuti rute kuning ke Kopdus. [WASD] jalan, [Shift] lari, [M] peta.".into()
            } else if self.parking_target.is_none() {
                format!(
                    "Tunai Rp{} · {} dilayani.\nTunggu tanda kendaraan berikutnya.{extra}",
                    fmt_rp(self.shift_cash_earned),
                    self.parked_today
                )
            } else if near {
                format!("Tekan [E] memandu {kind}. Uang parkir langsung masuk dompet!{extra}")
            } else {
                format!(
                    "Tunai Rp {} · Dekati {kind} bertanda kuning, tekan [E] sebelum kabur.{extra}",
                    fmt_rp(self.shift_cash_earned)
                )
            };
            ObjectiveInfo {
                title: format!(
                    "Kopdus · {}{}",
                    if done {
                        format!("Lembur · {}", self.parked_today)
                    } else {
                        format!("{}/3 kendaraan", self.parked_today)
                    },
                    dist(target)
                ),
                hint,
                target_pos: Some(target),
            }
        } else if self.is_angkot_job() && !done && self.angkot_fuel <= 0.1 {
            let station = crate::district::REFUEL_POS;
            ObjectiveInfo {
                title: format!("Isi BBM · Pangkalan{}", dist(station)),
                hint: "Tekan [E] di pangkalan untuk isi BBM Rp15.000.".into(),
                target_pos: Some(station),
            }
        } else if self.is_angkot_job() && self.angkot_stops_today < 3 {
            ObjectiveInfo {
                title: format!(
                    "Tarik angkot {}/3 halte{}",
                    self.angkot_stops_today,
                    dist(self.angkot_pos)
                ),
                hint: "Naik angkot [F]. Berhenti di kotak kuning di setiap halte.".into(),
                target_pos: Some(self.angkot_pos),
            }
        } else if self.run.job_id == "supir_ambulans" && self.amb_calls_done == 0 {
            ObjectiveInfo {
                title: format!("Naik ambulans{}", dist(self.amb_pos)),
                hint: if self.amb_has_patient {
                    "Naik lagi [F] untuk mengantar pasien ke Klinik Harapan."
                } else {
                    "Naik [F], jemput pasien, lalu antar ke Klinik Harapan."
                }
                .into(),
                target_pos: Some(self.amb_pos),
            }
        } else if self.is_mining_job() && self.tambang_shifts_today == 0 && self.clock_h <= 20.5 {
            let (target, _) = self.workplace_for(&self.run.job_id);
            ObjectiveInfo {
                title: format!("Inspeksi Kantor Tambang{}", dist(target)),
                hint: "Tekan [E] untuk mulai inspeksi selama 2,5 jam.".into(),
                target_pos: Some(target),
            }
        } else {
            ObjectiveInfo {
                title: format!(
                    "{}  ·  Kos Putra{}",
                    if done { "Shift selesai" } else { "Pulang" },
                    dist(HOME_INTERACT_POS)
                ),
                hint: if done {
                    format!(
                        "Tunai Rp{} · Setoran Rp{}\n[E] Istirahat & rekap hari di kos{}",
                        fmt_rp(self.shift_cash_earned),
                        fmt_rp(self.setoran()),
                        if self.can_do_extra() {
                            " · [T] Kerja +Rp12.000"
                        } else {
                            ""
                        }
                    )
                } else {
                    "Pulang ke kos. Tekan [E] untuk beristirahat.".into()
                },
                target_pos: Some(HOME_INTERACT_POS),
            }
        }
    }

    pub fn is_parking_job(&self) -> bool {
        matches!(
            self.run.job_id.as_str(),
            "tukang_parkir" | "juru_parkir_resmi"
        )
    }

    pub fn is_angkot_job(&self) -> bool {
        matches!(
            self.run.job_id.as_str(),
            "kenek_angkot" | "supir_angkot" | "supir_travel" | "pemilik_rental"
        )
    }

    pub fn is_mining_job(&self) -> bool {
        self.content
            .job(&self.run.job_id)
            .is_some_and(|j| j.track == "tambang")
    }

    pub fn shift_work_fraction(&self) -> f32 {
        if self.is_parking_job() {
            (self.parked_today as f32 / 3.0).clamp(0.0, 1.33)
        } else if self.is_angkot_job() {
            (self.angkot_stops_today as f32 / 3.0).clamp(0.0, 1.33)
        } else if self.run.job_id == "supir_ambulans" {
            (self.amb_calls_done as f32).min(1.33)
        } else if self.is_mining_job() && self.tambang_shifts_today > 0 {
            1.0
        } else {
            0.0
        }
    }

    pub fn open_board(&mut self) {
        self.board_seen = true;
        self.board_notice.clear();
        self.board_chat_reply.clear();
        self.board_selected = self
            .board_selected
            .min(self.listings.len().saturating_sub(1));
        if self.listings.is_empty() {
            self.board_notice =
                "Brosur habis. Tekan [R] jika masih ada jatah, atau kembali besok.".into();
        }
        self.phase = GamePhase::Board;
        self.persist_save();
    }

    pub fn listing_recruiter(&self, l: &Listing) -> (&'static str, &'static str) {
        const COMPANIES: &[&str] = &[
            "CV Sinar Harapan",
            "PT Maju Lancar Abadi",
            "UD Karya Bersama",
            "Koperasi Sentosa",
            "PT Rimba Jaya Mandiri",
        ];
        const NAMES: &[&str] = &[
            "Bu Ratna",
            "Pak Hendra",
            "Mbak Siska",
            "Pak Rudi",
            "Mas Arif",
        ];
        let idx = (l.id as usize) % COMPANIES.len();
        (COMPANIES[idx], NAMES[(idx + 2) % NAMES.len()])
    }

    pub fn chat_selected_listing(&mut self) {
        let Some(l) = self.listings.get(self.board_selected).cloned() else {
            return;
        };
        let first_chat = !self.chatted_ids.contains(&l.id);
        if first_chat {
            self.chatted_ids.push(l.id);
            if let Some(pattern) = l.scam {
                self.listings[self.board_selected].visible_hint =
                    Some(pattern.red_flag_hint().into());
            }
        }
        let (comp, rec) = self.listing_recruiter(&l);
        let reply = match l.scam {
            Some(ScamPattern::BayarAdminDulu) => {
                format!(
                    "{rec} ({comp}): Selamat kak, langsung diterima! Transfer biaya seragam Rp350.000 dulu ya hari ini."
                )
            }
            Some(ScamPattern::MintaKtpOtp) => {
                format!(
                    "{rec} ({comp}): Kirim foto KTP asli + kode OTP SMS sekarang untuk verifikasi HRD."
                )
            }
            Some(ScamPattern::TekananTransfer) => {
                format!(
                    "{rec} ({comp}): Kuota tinggal 1! Kalau belum transfer deposit sekarang langsung kami alihkan."
                )
            }
            Some(ScamPattern::GajiTidakMasukAkal) => {
                format!(
                    "{rec} ({comp}): Tanpa pengalaman langsung Rp15jt/bln, asal isi formulir & beli paket starter."
                )
            }
            Some(ScamPattern::LokasiKabur) => {
                format!(
                    "{rec} ({comp}): Alamat menyusul setelah tanda tangan. Penempatan luar pulau langsung berangkat."
                )
            }
            Some(ScamPattern::SkemaRekrutPiramida) => {
                format!(
                    "{rec} ({comp}): Bonus besar tiap bawa 5 teman bergabung, cukup setor modal awal."
                )
            }
            None => {
                format!(
                    "{rec} ({comp}): Silakan datang bawa CV fotokopi ke lokasi sesuai jam kerja. Tidak dipungut biaya apa pun."
                )
            }
        };
        self.board_chat_reply = reply.clone();
        self.board_notice = "Balasan perekrut diterima! Cek tanda bahaya sebelum melamar.".into();
        if !first_chat {
            return;
        }
        self.inbox.insert(
            0,
            ChatMsg {
                sender: rec.into(),
                role: comp.into(),
                text: reply,
                time: self.clock_text().replace(':', "."),
            },
        );
        self.inbox.truncate(4);
        self.persist_save();
    }

    pub fn check_address_selected_listing(&mut self) {
        let Some(l) = self.listings.get(self.board_selected).cloned() else {
            return;
        };
        if !self.checked_addr_ids.contains(&l.id) {
            if self.clock_h + 1.0 / 3.0 >= 24.0 {
                self.board_chat_reply.clear();
                self.board_notice = "Sudah terlalu malam untuk cek lokasi.".into();
                return;
            }
            self.checked_addr_ids.push(l.id);
            if self.run.flag("sari_cek") > 0 && self.run.flag("sari_alamat") < 2 {
                self.run.add_flag("sari_alamat", 1);
            }
            if l.scam.is_some() {
                self.listings[self.board_selected]
                    .visible_hint
                    .get_or_insert_with(|| {
                        "Alamat kantor tidak bisa diverifikasi warga sekitar.".into()
                    });
            }
            self.clock_h += 1.0 / 3.0;
            self.persist_save();
        }
        let (comp, _) = self.listing_recruiter(&l);
        let msg = if l.scam.is_some() {
            format!("Cek lokasi (+20 mnt): Ruko {comp} kosong / tidak dikenal warga sekitar!")
        } else {
            let (_, wl) = self.workplace_for(&l.job_id);
            format!("Cek lokasi (+20 mnt): {comp} aktif beroperasi di sekitar {wl}.")
        };
        self.board_chat_reply = msg.clone();
        self.board_notice = msg;
    }

    pub fn report_selected_listing(&mut self) -> bool {
        let Some(l) = self.listings.get(self.board_selected).cloned() else {
            return false;
        };
        self.board_chat_reply.clear();
        self.listings.remove(self.board_selected);
        self.board_selected = self
            .board_selected
            .min(self.listings.len().saturating_sub(1));
        let valid = l.scam.is_some();
        if valid {
            self.run.uang += 25_000;
            self.run.gain_skill(Skill::Jeli, 4);
            self.run.stats.add(StatKey::NamaBaik, 4);
            self.board_notice =
                "Laporan valid! Loker palsu dicabut (+Rp 25.000, +4 Jeli, +Nama Baik)!".into();
        } else {
            self.run.stats.add(StatKey::NamaBaik, -3);
            self.board_notice = "Itu lowongan asli! Hati-hati salah lapor (-3 Nama Baik).".into();
        }
        self.toast = self.board_notice.clone();
        self.persist_save();
        valid
    }

    pub fn buy_warung_meal(&mut self, fancy: bool) -> bool {
        let cost = if fancy { 20_000 } else { 10_000 };
        if self.run.uang < cost {
            self.toast = "Uang kurang buat makan di Warung Bu Sari!".into();
            return false;
        }
        self.run.uang -= cost;
        self.run
            .stats
            .add(StatKey::Kesehatan, if fancy { 16 } else { 10 });
        self.run
            .stats
            .add(StatKey::Waras, if fancy { 12 } else { 6 });
        self.run
            .stats
            .add(StatKey::Energi, if fancy { 22 } else { 15 });
        self.run.stats.add(StatKey::Relasi, 2);
        self.clock_h = (self.clock_h + 0.25).min(23.75);
        self.toast = if fancy {
            "Makan paket komplit Warung Bu Sari (+15 mnt, -Rp 20.000, +Energi +Sehat +Waras)."
                .into()
        } else {
            "Makan nasi bungkus Warung Bu Sari (+15 mnt, -Rp 10.000, +Energi +Sehat +Waras).".into()
        };
        self.persist_save();
        true
    }

    pub fn refuel_angkot(&mut self) -> bool {
        let cost = 15_000;
        if self.angkot_fuel >= 99.99 {
            self.toast = "Tangki angkot masih penuh.".into();
            return false;
        }
        if self.run.uang < cost {
            self.toast = "Uang kurang untuk isi BBM!".into();
            return false;
        }
        self.run.uang -= cost;
        self.angkot_fuel = 100.0;
        self.toast = "BBM Angkot terisi penuh (-Rp 15.000).".into();
        self.persist_save();
        true
    }

    pub fn buy_upgrade(&mut self, idx: usize) -> bool {
        let (name, cost, already) = match idx {
            0 => ("Sepatu Kerja", 95_000, self.has_shoes),
            1 => ("Kipas Kos", 140_000, self.has_fan),
            2 => ("Rompi & Peluit", 75_000, self.has_vest),
            _ => ("Laptop Bekas", 450_000, self.has_laptop),
        };
        if already {
            self.toast = format!("{name} sudah kamu miliki.");
            return false;
        }
        if self.run.uang < cost {
            self.toast = format!("Uang belum cukup untuk {name} (Rp {}).", fmt_rp(cost));
            return false;
        }
        self.run.uang -= cost;
        match idx {
            0 => self.has_shoes = true,
            1 => self.has_fan = true,
            2 => self.has_vest = true,
            _ => {
                self.has_laptop = true;
                self.run.gain_skill(Skill::Jeli, 10);
                self.run.gain_skill(Skill::Ilmu, 10);
            }
        }
        self.toast = format!("Berhasil membeli {name}!");
        self.check_achievements();
        self.persist_save();
        true
    }

    pub fn housing_info(&self) -> HousingInfo {
        HOUSING_TIERS[(self.housing_tier as usize).min(HOUSING_TIERS.len() - 1)]
    }

    pub fn vehicle_info(&self) -> VehicleInfo {
        VEHICLE_TIERS[(self.vehicle_tier as usize).min(VEHICLE_TIERS.len() - 1)]
    }

    pub fn has_achievement(&self, id: &str) -> bool {
        self.achievements.iter().any(|a| a == id)
    }

    pub fn has_claimed_achievement(&self, id: &str) -> bool {
        self.claimed_achievements.iter().any(|a| a == id)
    }

    pub fn unclaimed_achievement_count(&self) -> usize {
        self.achievements
            .iter()
            .filter(|id| !self.has_claimed_achievement(id))
            .count()
    }

    pub fn claim_achievement(&mut self, id: &str) -> bool {
        let Some(def) = ACHIEVEMENT_DEFS.iter().find(|d| d.id == id) else {
            return false;
        };
        if !self.has_achievement(id) || self.has_claimed_achievement(id) {
            return false;
        }
        self.claimed_achievements.push(id.to_string());
        self.run.uang = self.run.uang.saturating_add(def.reward);
        self.run.stats.add(StatKey::NamaBaik, 2);
        self.toast = format!(
            "Hadiah {} diklaim! +Rp {} (+2 Nama Baik)",
            def.title,
            fmt_rp(def.reward)
        );
        self.persist_save();
        true
    }

    pub fn achievement_progress(&self, id: &str) -> f32 {
        match id {
            "first_park" => (self.total_parked_all.max(self.parked_today) as f32).clamp(0.0, 1.0),
            "park_10" => (self.total_parked_all as f32 / 10.0).clamp(0.0, 1.0),
            "first_upgrade" => {
                if self.has_shoes || self.has_fan || self.has_vest || self.has_laptop {
                    1.0
                } else {
                    0.0
                }
            }
            "new_outfit" => {
                if self.outfit_mask > 1 || !self.wardrobe.owned.is_empty() {
                    1.0
                } else {
                    0.0
                }
            }
            "cash_1m" => (self.run.uang.max(0) as f32 / 1_000_000.0).clamp(0.0, 1.0),
            "upgrade_home" => {
                if self.housing_tier >= 1 {
                    1.0
                } else {
                    (self.run.uang.max(0) as f32 / HOUSING_TIERS[1].cost as f32).clamp(0.0, 0.99)
                }
            }
            "first_vehicle" => {
                if self.vehicle_tier >= 1 {
                    1.0
                } else {
                    (self.run.uang.max(0) as f32 / VEHICLE_TIERS[1].cost as f32).clamp(0.0, 0.99)
                }
            }
            "debt_free_2m" => {
                let cash_p = (self.run.uang.max(0) as f32 / 2_000_000.0).clamp(0.0, 1.0);
                if self.run.utang == 0 {
                    cash_p
                } else {
                    (cash_p * 0.65).min(0.95)
                }
            }
            "tier2_career" => {
                if self.job_tier() >= 2 {
                    1.0
                } else {
                    (self.job_tier() as f32 / 2.0).clamp(0.0, 0.9)
                }
            }
            _ => 0.0,
        }
    }

    pub fn check_achievements(&mut self) -> bool {
        let mut unlocked_any = false;
        for def in ACHIEVEMENT_DEFS {
            if self.has_achievement(def.id) {
                continue;
            }
            let met = match def.id {
                "first_park" => self.total_parked_all >= 1 || self.parked_today >= 1,
                "park_10" => self.total_parked_all >= 10,
                "first_upgrade" => {
                    self.has_shoes || self.has_fan || self.has_vest || self.has_laptop
                }
                "new_outfit" => self.outfit_mask > 1 || !self.wardrobe.owned.is_empty(),
                "cash_1m" => self.run.uang >= 1_000_000,
                "upgrade_home" => self.housing_tier >= 1,
                "first_vehicle" => self.vehicle_tier >= 1,
                "debt_free_2m" => self.run.uang >= 2_000_000 && self.run.utang == 0,
                "tier2_career" => self.job_tier() >= 2,
                _ => false,
            };
            if met {
                self.achievements.push(def.id.to_string());
                self.achievement_toast = Some((def.title.to_string(), def.reward, 5.2));
                self.toast = format!(
                    "TARGET TERCAPAI: {}! Klaim +Rp {} di HP [Tab] -> Target.",
                    def.title,
                    fmt_rp(def.reward)
                );
                unlocked_any = true;
            }
        }
        unlocked_any
    }

    pub fn tick_achievement_toast(&mut self, dt: f32) {
        if let Some((_, _, ref mut rem)) = self.achievement_toast {
            *rem -= dt;
            if *rem <= 0.0 {
                self.achievement_toast = None;
            }
        }
    }

    pub fn next_active_goal(&self) -> ActiveGoal {
        for def in ACHIEVEMENT_DEFS {
            if !self.has_achievement(def.id) {
                return ActiveGoal {
                    title: def.title.to_string(),
                    detail: def.desc.to_string(),
                    progress: self.achievement_progress(def.id),
                    reward_text: format!("+Rp {}", fmt_rp(def.reward)),
                };
            }
        }
        ActiveGoal {
            title: "Legenda Kota Gemah".into(),
            detail: "Kejar jabatan Bos Tambang Bumi Rata!".into(),
            progress: (self.job_tier() as f32 / 4.0).clamp(0.0, 1.0),
            reward_text: "Tamat Puncak".into(),
        }
    }

    pub fn career_ladder(&self) -> Vec<CareerStep> {
        const SPECS: &[(&str, &str, u8, i64, i64, i32, u8)] = &[
            ("tukang_parkir", "Tukang Parkir", 0, 75_000, 0, 0, 0),
            ("supir_angkot", "Supir Angkot", 1, 135_000, 250_000, 15, 0),
            (
                "supir_ambulans",
                "Supir Ambulans",
                2,
                215_000,
                750_000,
                45,
                0,
            ),
            (
                "supir_truk_tambang",
                "Supir Truk Tambang",
                2,
                320_000,
                1_500_000,
                40,
                1,
            ),
            (
                "pemilik_rental",
                "Pemilik Rental",
                3,
                680_000,
                5_000_000,
                50,
                2,
            ),
            (
                "bos_tambang",
                "Bos Tambang",
                4,
                2_200_000,
                14_000_000,
                65,
                3,
            ),
        ];
        let nama = self.run.stats.nama_baik;
        SPECS
            .iter()
            .map(
                |&(id, name, tier, fallback_wage, modal, min_nama, min_veh)| {
                    let wage = self
                        .content
                        .job(id)
                        .map(|j| j.wage)
                        .unwrap_or(fallback_wage);
                    let is_current = self.run.job_id == id;
                    let unlocked = is_current
                        || (self.run.uang >= modal
                            && nama >= min_nama
                            && self.vehicle_tier >= min_veh);
                    CareerStep {
                        job_id: id,
                        name,
                        tier,
                        wage,
                        min_modal: modal,
                        min_nama,
                        min_vehicle: min_veh,
                        unlocked,
                        is_current,
                    }
                },
            )
            .collect()
    }

    pub fn buy_housing(&mut self, tier: u8) -> bool {
        let Some(info) = HOUSING_TIERS.get(tier as usize).copied() else {
            return false;
        };
        if tier <= self.housing_tier {
            self.toast = format!("Hunian {} sudah lebih baik / dimiliki.", info.name);
            return false;
        }
        if self.run.uang < info.cost {
            self.toast = format!(
                "Modal belum cukup untuk {} (Rp {}).",
                info.name,
                fmt_rp(info.cost)
            );
            return false;
        }
        self.run.uang -= info.cost;
        self.housing_tier = tier;
        self.run.stats.add(StatKey::Waras, 8);
        self.run.stats.add(StatKey::NamaBaik, 4);
        self.toast = format!("Pindah ke {}! Tidur jadi jauh lebih nyaman.", info.name);
        self.check_achievements();
        self.persist_save();
        true
    }

    pub fn buy_vehicle(&mut self, tier: u8) -> bool {
        let Some(info) = VEHICLE_TIERS.get(tier as usize).copied() else {
            return false;
        };
        if tier <= self.vehicle_tier {
            self.toast = format!("Kendaraan {} sudah kamu miliki.", info.name);
            return false;
        }
        if self.run.uang < info.cost {
            self.toast = format!(
                "Modal belum cukup untuk {} (Rp {}).",
                info.name,
                fmt_rp(info.cost)
            );
            return false;
        }
        self.run.uang -= info.cost;
        self.vehicle_tier = tier;
        self.run.stats.add(StatKey::NamaBaik, 3);
        self.toast = format!(
            "Beli {}! Mobilitas +{}%.",
            info.name,
            ((info.speed_mult - 1.0) * 100.0).round()
        );
        self.check_achievements();
        self.persist_save();
        true
    }

    pub fn buy_or_wear_outfit(&mut self, idx: usize) -> bool {
        let Some(info) = OUTFIT_ITEMS.get(idx).copied() else {
            return false;
        };
        let previous = (
            self.run.clone(),
            self.wardrobe.clone(),
            self.outfit_mask,
            self.active_outfit,
            self.achievements.clone(),
            self.achievement_toast.clone(),
        );
        let bit = 1u8 << (idx.min(7));
        let owned = (self.outfit_mask & bit) != 0;
        if !owned {
            if self.run.uang < info.cost {
                self.toast = format!(
                    "Uang belum cukup untuk {} (Rp {}).",
                    info.name,
                    fmt_rp(info.cost)
                );
                return false;
            }
            self.run.uang -= info.cost;
            self.outfit_mask |= bit;
            if info.nama_bonus > 0 {
                self.run.stats.add(StatKey::NamaBaik, info.nama_bonus);
            }
            self.toast = format!("Membeli & memakai {}!", info.name);
        } else {
            self.toast = format!("Memakai {}.", info.name);
        }
        self.active_outfit = idx;
        self.wardrobe.active_set = Some(idx);
        let mut look = crate::creator::HeroAppearance::from_session(self);
        look.apply_set(&info);
        self.wardrobe.appearance = look.serialize();
        self.pending_outfit = Some(idx);
        self.check_achievements();
        self.persist_save();
        if self.save_failed {
            (
                self.run,
                self.wardrobe,
                self.outfit_mask,
                self.active_outfit,
                self.achievements,
                self.achievement_toast,
            ) = previous;
            self.pending_outfit = None;
            return false;
        }
        true
    }

    #[cfg(test)]
    pub fn record_parking_complaint(&mut self) {
        self.park_complaints += 5_000;
        self.run.uang = self.run.uang.saturating_sub(5_000);
        self.run.stats.add(StatKey::NamaBaik, -2);
        self.toast = "Pelanggan kesal menunggu lama! Komplain -Rp 5.000.".into();
        self.persist_save();
    }

    pub fn apply_red_light_fine(&mut self) {
        const FINE: i64 = 50_000;
        if self.run.uang >= FINE {
            self.run.uang -= FINE;
        } else {
            let rem = FINE - self.run.uang.max(0);
            self.run.uang = 0;
            self.run.utang += rem;
        }
        self.run.stats.add(StatKey::NamaBaik, -3);
        self.police_pullover_timer = 3.2;
        self.angkot_speed = 0.0;
        self.amb_speed = 0.0;
        self.toast = "TILANG POLANTAS! Terobos lampu merah — Denda Rp 50.000!".into();
        self.inbox.insert(
            0,
            ChatMsg {
                sender: "E-Tilang Polantas".into(),
                role: "Satlantas Kota Gemah Ripah".into(),
                text: "Pelanggaran menerobos lampu merah APILL Simpang. Denda Rp 50.000 dipotong otomatis.".into(),
                time: self.clock_text().replace(':', "."),
            },
        );
        self.inbox.truncate(4);
        self.check_ending();
        self.persist_save();
    }

    pub fn complete_ambulans_delivery(&mut self) {
        self.amb_has_patient = false;
        self.amb_patient_phase = 0;
        self.amb_patient_timer = 0.0;
        self.amb_calls_done += 1;
        // Rotasi ke lokasi panggilan berikutnya agar tidak farming di titik yang sama!
        self.amb_call_idx = (self.amb_call_idx + 1) % AMB_CALLS.len();
        self.amb_call_pos = AMB_CALLS[self.amb_call_idx].0;
        self.worked_today = true;
        self.run.uang += 50_000;
        self.shift_cash_earned += 50_000;
        self.run.stats.add(StatKey::NamaBaik, 4);
        self.amb_siren = false;
        self.toast = "Pasien tiba · +Rp50.000. Pulang ke kos untuk gajian.".into();
        self.check_achievements();
        self.persist_save();
    }

    pub fn do_tambang_shift(&mut self) -> bool {
        if !self.is_mining_job() {
            self.toast =
                "Masuk jalur tambang lewat promosi sopir atau rekomendasi keluarga pasien.".into();
            return false;
        }
        if self.clock_h + 2.5 > 23.0 {
            self.toast = "Inspeksi perlu 2,5 jam. Mulai paling lambat pukul 20.30.".into();
            return false;
        }
        self.tambang_shifts_today += 1;
        self.worked_today = true;
        self.clock_h += 2.5;
        self.run.uang += 60_000;
        self.shift_cash_earned += 60_000;
        self.run.stats.add(StatKey::Energi, -20);
        self.run.stats.add(StatKey::Waras, -3);
        self.toast = "Shift inspeksi tambang selesai! (+Rp 60.000, +2.5 jam)".into();
        self.check_achievements();
        self.persist_save();
        true
    }

    pub fn next_slot(&mut self) {
        self.save_slot = (self.save_slot + 1) % 3;
        self.confirm_overwrite = false;
        self.save_failed = false;
        self.has_saved_run = !matches!(load_run(&self.storage, self.save_slot), Ok(None));
    }

    pub fn request_new_run(&mut self) {
        if self.has_saved_run && !self.confirm_overwrite {
            self.confirm_overwrite = true;
        } else {
            self.start_new_run();
        }
    }

    pub fn start_new_run(&mut self) {
        self.prepare_new_run();
        self.refresh_listings();
        self.persist_save();
    }

    fn prepare_new_run(&mut self) {
        self.reset_session();
        let seed = current_seed();
        let bg =
            &self.content.backgrounds()[self.selected_bg_idx % self.content.backgrounds().len()];
        let sim = Sim::new(&self.content, seed);
        self.run = sim.start_run(&bg.id);
        let mut start = crate::creator::HeroAppearance::load(&self.storage, self.save_slot);
        start.clear_paid();
        self.wardrobe.active_set = (start.top_idx == 0
            && start.top_color_idx == 1
            && start.bottom_idx == 0
            && start.bottom_color_idx == 0)
            .then_some(0);
        self.active_outfit = self.wardrobe.active_set.unwrap_or(usize::MAX);
        self.wardrobe.appearance = start.serialize();
        self.reload_look = true;
        self.rng = Rng::new(seed.wrapping_add(17));
        self.phase = if self.help_seen {
            GamePhase::Playing
        } else {
            GamePhase::Help
        };
        self.help_seen = true;
        self.toast = format!(
            "{} · Kamu sudah bekerja sebagai {}. Papan loker untuk ganti kerja.",
            bg.nama,
            self.job_name()
        );
    }

    pub fn continue_saved_run(&mut self) {
        self.confirm_overwrite = false;
        match load_session(&self.storage, self.save_slot) {
            Ok(Some((loaded, snapshot))) => {
                self.reset_session();
                self.run = loaded;
                self.reload_look = true;
                if let Some(snap) = snapshot {
                    self.player_pos = Vec2::new(snap.player_x, snap.player_z);
                    self.player_yaw = snap.player_yaw;
                    self.clock_h = snap.clock_h;
                    self.worked_today = snap.worked_today;
                    self.board_seen = snap.board_seen;
                    self.board_refreshes_left = snap.board_refreshes_left;
                    self.parked_today = snap.parked_today;
                    self.parking_started = snap.parked_today > 0;
                    self.angkot_stops_today = snap.angkot_stops_today;
                    self.shift_cash_earned = snap.shift_cash_earned;
                    self.angkot_pos = Vec2::new(snap.angkot_x, snap.angkot_z);
                    self.angkot_yaw = snap.angkot_yaw;
                    self.angkot_passengers = snap.angkot_passengers;
                    self.angkot_target_stop = snap
                        .angkot_target_stop
                        .min(crate::district::ANGKOT_STOPS.len() - 1);
                    self.listings = snap.listings;
                    if let Some(p) = snap.progress {
                        self.rng = p.rng;
                        self.active_event = p
                            .active_event_id
                            .and_then(|id| self.content.event(&id).cloned());
                        self.day_summary = p.day_summary;
                        self.board_selected =
                            p.board_selected.min(self.listings.len().saturating_sub(1));
                        self.chatted_ids = p.chatted_ids;
                        self.checked_addr_ids = p.checked_addr_ids;
                        self.inbox = p.inbox;
                        self.has_shoes = p.has_shoes;
                        self.has_fan = p.has_fan;
                        self.has_vest = p.has_vest;
                        self.has_laptop = p.has_laptop;
                        self.housing_tier = p.housing_tier.min((HOUSING_TIERS.len() - 1) as u8);
                        self.vehicle_tier = p.vehicle_tier.min((VEHICLE_TIERS.len() - 1) as u8);
                        self.outfit_mask = p.outfit_mask | 1;
                        self.wardrobe = p.wardrobe;
                        self.active_outfit = self.wardrobe.active_set.unwrap_or(usize::MAX);
                        self.achievements = p.achievements;
                        self.claimed_achievements = p.claimed_achievements;
                        self.total_parked_all = p.total_parked_all;
                        self.total_angkot_stops_all = p.total_angkot_stops_all;
                        self.park_complaints = p.park_complaints;
                        self.park_tips = p.park_tips;
                        self.driving_angkot = p.driving_angkot;
                        self.angkot_fuel = p.angkot_fuel.clamp(0.0, 100.0);
                        self.driving_ambulans = p.driving_ambulans && !self.driving_angkot;
                        self.amb_pos = Vec2::from_array(p.amb_pos);
                        self.amb_yaw = p.amb_yaw;
                        self.amb_siren = p.amb_siren && self.driving_ambulans;
                        self.amb_has_patient = p.amb_has_patient;
                        self.amb_call_pos = Vec2::from_array(p.amb_call_pos);
                        self.amb_calls_done = p.amb_calls_done;
                        self.amb_call_idx = AMB_CALLS
                            .iter()
                            .position(|(p, _)| p.distance(self.amb_call_pos) < 0.5)
                            .unwrap_or(self.amb_calls_done as usize % AMB_CALLS.len());
                        self.amb_call_pos = AMB_CALLS[self.amb_call_idx].0;
                        self.amb_patient_phase = if self.amb_has_patient { 2 } else { 0 };
                        self.driving_angkot &= self.is_angkot_job();
                        self.driving_ambulans &= self.run.job_id == "supir_ambulans";
                        self.amb_siren &= self.driving_ambulans;
                        self.tambang_shifts_today = p.tambang_shifts_today;
                        self.extra_paid = p.extra_paid;
                        self.extra_route = p.extra_route && !p.extra_paid;
                    } else if self.worked_today {
                        // Save v0.16 belum menyimpan jumlah panggilan atau inspeksi.
                        if self.run.job_id == "supir_ambulans" {
                            self.amb_calls_done = 1;
                        } else if self.is_mining_job() {
                            self.tambang_shifts_today = 1;
                        }
                    }
                } else {
                    self.refresh_listings();
                    self.board_seen = true;
                }
                if self.wardrobe.appearance.is_empty() {
                    // Keep the worn pieces from a v0.30 career exactly once.
                    let prior = crate::creator::HeroAppearance::from_session(self);
                    self.wardrobe.appearance = prior.serialize();
                    self.wardrobe.owned = prior.legacy_items();
                }
                self.phase = if self.run.is_finished() {
                    GamePhase::Ending
                } else if self.active_event.is_some() {
                    GamePhase::Event
                } else {
                    GamePhase::Playing
                };
                if let Ok(Some(raw_d)) = il_platform::Storage::read_string(
                    &self.storage,
                    &Self::district_key(self.save_slot),
                ) {
                    self.active_district = DistrictId::from_key(&raw_d);
                } else {
                    self.active_district =
                        Self::job_district(&self.run.job_id, self.run.day as u64);
                }
                self.toast = format!(
                    "Melanjutkan Hari {} sebagai {} di {} ({}).",
                    self.run.day + 1,
                    self.job_name(),
                    self.active_district.profile().name,
                    self.clock_text()
                );
            }
            Err(err) => {
                self.save_failed = true;
                self.toast = format!("Save tidak bisa dibuka. {err}");
            }
            Ok(None) => {
                self.toast = "Belum ada save tersimpan. Tekan [Enter] untuk mulai baru.".into();
                self.has_saved_run = false;
            }
        }
    }

    pub fn job_name(&self) -> String {
        self.content
            .job(&self.run.job_id)
            .map(|j| j.nama.clone())
            .unwrap_or_else(|| self.run.job_id.clone())
    }

    pub fn job_tier(&self) -> u8 {
        self.content
            .job(&self.run.job_id)
            .map(|j| j.tier)
            .unwrap_or(0)
    }

    pub fn clock_text(&self) -> String {
        let h = self.clock_h.rem_euclid(24.0);
        format!(
            "{:02}:{:02}",
            h.floor() as u32,
            ((h - h.floor()) * 60.0) as u32
        )
    }

    pub fn tick_clock(&mut self, dt: f32) {
        if self.phase != GamePhase::Playing {
            return;
        }
        self.clock_h += dt / REAL_SECONDS_PER_GAME_HOUR;
        if self.clock_h >= 24.0 {
            self.run.stats.add(StatKey::Kesehatan, -8);
            self.run.stats.add(StatKey::Waras, -4);
            self.sleep_at_home("Ketiduran di pinggir jalan");
        }
    }

    pub fn refresh_listings(&mut self) {
        self.chatted_ids.clear();
        self.checked_addr_ids.clear();
        self.board_chat_reply.clear();
        self.listings = generate_listings(&self.run, &self.content, &mut self.rng, 4);
        self.board_selected = 0;
    }

    pub fn try_refresh_listings(&mut self) -> bool {
        self.board_chat_reply.clear();
        if self.clock_h + 0.75 >= 24.0 {
            self.board_notice = "Sudah terlalu malam. Cek lagi besok pagi.".into();
            return false;
        }
        if self.board_refreshes_left == 0 {
            self.board_notice = "Belum ada brosur baru hari ini. Cek lagi besok pagi.".into();
            return false;
        }
        self.board_refreshes_left -= 1;
        self.clock_h += 0.75;
        self.refresh_listings();
        self.board_notice = format!(
            "Menunggu brosur baru (+45 mnt). Sisa ganti hari ini: {}.",
            self.board_refreshes_left
        );
        self.persist_save();
        true
    }

    pub fn listing_details(&self, idx: usize) -> Option<(f32, String, String, f32)> {
        let l = self.listings.get(idx)?;
        // Tidak lagi membocorkan scam lewat angka peluang 92%!
        // Pemain memakai pembacaan brosur & petunjuk Jeli (`visible_hint`).
        let (chance, reqs) = if let Some(job) = self.content.job(&l.job_id) {
            let ch = il_core::loker::accept_chance(job, &self.run, l.source);
            let mut r = Vec::new();
            if job.requires.ijazah {
                r.push("Ijazah".to_string());
            }
            if job.requires.nama_baik > 0 {
                r.push(format!("Nama baik >={}", job.requires.nama_baik));
            }
            if job.requires.relasi > 0 {
                r.push(format!("Relasi >={}", job.requires.relasi));
            }
            for s in &job.requires.skills {
                r.push(format!("{:?} >={}", s.skill, s.min));
            }
            (
                ch,
                if r.is_empty() {
                    "Tanpa syarat khusus".to_string()
                } else {
                    r.join(", ")
                },
            )
        } else {
            (0.5, "Sesuai wawancara".to_string())
        };
        let (wp, wl) = self.workplace_for(&l.job_id);
        Some((chance, reqs, wl, wp.distance(self.player_pos)))
    }

    pub fn apply_to_listing(&mut self, idx: usize) {
        // The board is also accessible via the phone while driving.
        if self.driving_angkot || self.driving_ambulans || self.amb_has_patient {
            self.board_notice =
                "Selesaikan pengantaran dan turun sebelum melamar pekerjaan lain.".into();
            self.board_chat_reply.clear();
            return;
        }
        let Some(listing) = self.listings.get(idx).cloned() else {
            return;
        };
        let outcome = apply_listing(&mut self.run, &listing, &self.content, &mut self.rng);
        let msg = match outcome {
            ApplyOutcome::Accepted { job_id } => {
                let nama = self
                    .content
                    .job(&job_id)
                    .map(|j| j.nama.as_str())
                    .unwrap_or(&job_id);
                let target_d = Self::job_district(&job_id, listing.id);
                self.active_district = target_d;
                self.worked_today = false;
                self.parked_today = 0;
                self.parking_target = None;
                self.parking_started = false;
                self.run.flags.remove("kopdus_lembur");
        self.run.flags.remove("angkot_lembur");
                self.angkot_stops_today = 0;
                self.angkot_target_stop = 1;
                self.boarding_time = 0.;
                self.angkot_passengers = 0;
                self.angkot_pos = ANGKOT_BAY_POS;
                self.angkot_yaw = AMB_BAY_YAW;
                self.amb_pos = AMB_BAY_POS;
                self.amb_yaw = AMB_BAY_YAW;
                self.amb_siren = false;
                self.amb_calls_done = 0;
                self.amb_has_patient = false;
                self.amb_patient_phase = 0;
                self.tambang_shifts_today = 0;
                self.extra_route = false;
                self.wrong_way = false;
                self.reset_parking = true;
                format!(
                    "Diterima sebagai {nama} di {}. Ikuti rute kuning ke tempat kerja.",
                    target_d.profile().name
                )
            }
            ApplyOutcome::Rejected { reason, chance } => {
                format!("Ditolak ({:.0}% peluang): {reason}", chance * 100.0)
            }
            ApplyOutcome::Scammed {
                uang_hilang,
                pinjol_hantu,
                ..
            } => {
                if pinjol_hantu > 0 {
                    format!(
                        "TERTIPU LOKER PALSU! Rugi Rp {} + pinjol KTP Rp {}!",
                        fmt_rp(uang_hilang),
                        fmt_rp(pinjol_hantu)
                    )
                } else {
                    format!(
                        "TERTIPU LOKER PALSU! Uang melayang Rp {}!",
                        fmt_rp(uang_hilang)
                    )
                }
            }
        };
        self.board_chat_reply.clear();
        self.board_notice = msg.clone();
        self.toast = msg;
        self.listings.remove(idx);
        self.board_selected = self
            .board_selected
            .min(self.listings.len().saturating_sub(1));
        self.check_ending();
        self.persist_save();
    }

    pub fn parking_pay_vehicle(&self, action: Interact, is_car: bool) -> i64 {
        let amount = match (action, is_car) {
            (Interact::ParkVehicle, false) => 2_000,
            (Interact::HelpExitVehicle, false) => 1_000,
            (Interact::ParkVehicle, true) => 5_000,
            (Interact::HelpExitVehicle, true) => 2_000,
            _ => return 0,
        };
        if self.is_parking_job() {
            amount + if self.has_vest { 1_000 } else { 0 }
        } else {
            amount / 2
        }
    }

    #[allow(dead_code)]
    pub fn record_parking_cash(&mut self, action: Interact) {
        self.record_parking_cash_vehicle(action, false);
    }

    pub fn record_parking_cash_vehicle(&mut self, action: Interact, is_car: bool) -> &'static str {
        let paid = self.parking_pay_vehicle(action, is_car);
        let quote = self.random_park_quote(
            if action == Interact::ParkVehicle {
                ParkQuoteKind::HappyArrive
            } else {
                ParkQuoteKind::HappyExit
            },
            is_car,
        );
        if paid == 0 {
            return quote;
        }
        if self.has_vest && self.is_parking_job() {
            self.park_tips += 1_000;
        }
        self.run.uang = self.run.uang.saturating_add(paid);
        self.shift_cash_earned += paid;
        if self.is_parking_job() && action == Interact::ParkVehicle {
            self.parking_started = true;
            self.parked_today += 1;
            self.total_parked_all = self.total_parked_all.saturating_add(1);
            self.worked_today = true;
        }
        self.run.stats.add(StatKey::NamaBaik, 1);
        let kind = if is_car { "Mobil" } else { "Motor" };
        let label = if action == Interact::ParkVehicle {
            "masuk KOPDUS"
        } else {
            "keluar aman"
        };
        self.toast = format!("{kind} {label} +Rp {} tunai! “{quote}”", fmt_rp(paid));
        self.check_achievements();
        self.persist_save();
        quote
    }

    /// Bayar langsung di tempat sesuai skenario nyata pengunjung KOPDUS (tidak perlu pulang ke kos!).
    pub fn record_parking_scenario(
        &mut self,
        action: Interact,
        is_car: bool,
        scenario: crate::parking::ParkScenario,
        prepaid: bool,
    ) -> (i64, &'static str) {
        use crate::parking::ParkScenario;
        let base = if is_car { 5_000 } else { 2_000 };
        let vest_tip = if self.has_vest && self.is_parking_job() {
            1_000
        } else {
            0
        };
        let is_park = self.is_parking_job();
        let role_mul = |amt: i64| if is_park { amt } else { amt / 2 };
        let r = self.rng.next_u64() % 100;
        let (paid, quote, note): (i64, &'static str, &'static str) = match (action, scenario) {
            (Interact::ParkVehicle, ParkScenario::PayOnArrive) => (
                role_mul(base + vest_tip),
                if is_car {
                    "Nih duluan ya Bang, nanti saya buru-buru."
                } else {
                    "Nih Bang langsung bayar, makasih ya!"
                },
                "bayar depan",
            ),
            (Interact::ParkVehicle, ParkScenario::QuickErrand) => (
                0,
                "Bentar doang kok Bang, ambil minum di KOPDUS.",
                "mampir kilat",
            ),
            (Interact::ParkVehicle, ParkScenario::BigShop) => (
                0,
                "Belanja banyak nih Bang, nanti sekalian pas keluar.",
                "belanja banyak",
            ),
            (Interact::ParkVehicle, _) => (
                0,
                if is_car {
                    "Pas di garis ya Bang? Ntar pas keluar saya kasih."
                } else {
                    "Ntar ya Bang sekalian pas keluar."
                },
                "bayar pas keluar",
            ),
            (Interact::HelpExitVehicle, ParkScenario::PayOnArrive) if prepaid => {
                if r < 30 {
                    (
                        if is_car { 2_000 } else { 1_000 },
                        "Makasih dibantuin keluar Bang, nih tambahan es teh!",
                        "tip tambahan",
                    )
                } else {
                    (
                        0,
                        "Makasih Bang! Tadi udah bayar di depan ya.",
                        "sudah bayar depan",
                    )
                }
            }
            (Interact::HelpExitVehicle, ParkScenario::QuickErrand) => {
                if r < 25 {
                    (0, "Bentar doang kok Bang, makasih ya!", "numpang sebentar")
                } else {
                    (
                        role_mul(base),
                        self.random_park_quote(ParkQuoteKind::HappyExit, is_car),
                        "tunai langsung",
                    )
                }
            }
            (Interact::HelpExitVehicle, ParkScenario::BigShop) => {
                let tip = if is_car {
                    2_000 + ((r % 4) as i64) * 1_000
                } else {
                    1_000 + ((r % 3) as i64) * 1_000
                };
                (
                    role_mul(base + tip + vest_tip),
                    "Banyak nih belanjaan, ambil kembaliannya aja Bang!",
                    "tip belanja besar",
                )
            }
            (Interact::HelpExitVehicle, ParkScenario::NoSmallChange) => {
                if r < 65 {
                    let partial = if is_car { 2_000 } else { 1_000 };
                    (
                        role_mul(partial),
                        "Waduh receh abis Bang, adanya segini dulu ya!",
                        "uang receh kurang",
                    )
                } else {
                    (
                        0,
                        "Lupa bawa dompet kecil Bang, besok saya lebihin ya!",
                        "nyusul besok",
                    )
                }
            }
            (Interact::HelpExitVehicle, _) => {
                let tip = if r < 25 { 1_000 } else { 0 };
                (
                    role_mul(base + tip + vest_tip),
                    self.random_park_quote(ParkQuoteKind::HappyExit, is_car),
                    if tip > 0 {
                        "tunai + tip"
                    } else {
                        "tunai langsung"
                    },
                )
            }
            _ => (0, "Oke Bang, makasih!", ""),
        };
        if self.has_vest && self.is_parking_job() && paid > base {
            self.park_tips += 1_000;
        }
        if paid > 0 {
            self.run.uang = self.run.uang.saturating_add(paid);
            self.shift_cash_earned += paid;
        }
        if self.is_parking_job() {
            self.parking_started = true;
            if action == Interact::ParkVehicle
                || (action == Interact::HelpExitVehicle
                    && scenario == ParkScenario::SelfParkStubborn)
            {
                self.parked_today += 1;
                self.total_parked_all = self.total_parked_all.saturating_add(1);
                self.worked_today = true;
            }
        }
        self.run.stats.add(StatKey::NamaBaik, 1);
        let kind = if is_car { "Mobil" } else { "Motor" };
        let step = if action == Interact::ParkVehicle {
            "masuk"
        } else {
            "keluar"
        };
        self.toast = if paid > 0 {
            format!(
                "{kind} {step} +Rp {} tunai ({note}) · “{quote}”",
                fmt_rp(paid)
            )
        } else {
            format!("{kind} {step} ({note}) · “{quote}”")
        };
        self.check_achievements();
        self.persist_save();
        (paid, quote)
    }

    pub fn random_park_quote(&mut self, kind: ParkQuoteKind, is_car: bool) -> &'static str {
        const ANGRY_ARRIVE: &[&str] = &[
            "woi tukang parkir pea mana ini??",
            "ah bodo amat ga diparkirin, nanti pas balik saya mau langsung pergi",
            "parkir sendiri deh, tukang parkirnya ngilang!",
            "buset lama bener, tinggal aja lah",
            "gak jelas ni parkiran, awas nanti ga tak bayar!",
            "mana sih abangnya, panas banget nih!",
            "yaudah parkir miring sendiri, salah siapa ga jaga",
            "tidur kali ya tukang parkirnya...",
            "bodo amat masuk KOPDUS dulu, entar keluar liat aja",
            "sepi amat, ini parkiran ada yang jaga nggak sih?",
        ];
        const ANGRY_EXIT: &[&str] = &[
            "ah bodo amat, keluar sendiri aja! ga usah dibayar",
            "orang keluar malah bengong, percuma!",
            "woi tahan dulu jalan! tukang parkirnya tidur ya?!",
            "peluitnya disimpen di mana sih Bang",
            "kapok parkir di KOPDUS kalo begini",
            "serem amat mundur sendiri, ga bayar ah!",
            "yaudah cabut sendiri aja, makasih kosong",
            "gak ada aba-aba sama sekali, cabut!",
            "nyaris kesenggol angkot gara-gara ga ditahan!",
            "lain kali ga mau ngasih uang parkir lagi ah",
        ];
        const HAPPY_ARRIVE: &[&str] = &[
            "Mantap Bang, makasih ya!",
            "Sip Bang, jagain helm saya ya",
            "Lurus dikit? Oke siap Bang!",
            "Rapi bener parkirannya, makasih!",
            "Sebentar ya Bang cuma beli minum di KOPDUS",
            "Oke aman Bang!",
            "Keren Bang, cepat tanggap!",
            "Siap Bang, nanti pas keluar panggil ya",
        ];
        const HAPPY_EXIT: &[&str] = &[
            "Makasih ya Bang, kembaliannya ambil aja!",
            "Hati-hati juga Bang, panas nih!",
            "Sip mantap Bang, sehat terus!",
            "Awas belakang! Oke makasih Bang!",
            "Rezeki lancar ya Bang!",
            "Nih Bang buat beli es teh",
            "Enak bener dibantuin keluar, makasih!",
            "Sukses terus Bang di KOPDUS!",
        ];
        let bank: &[&str] = if is_car {
            match kind {
                ParkQuoteKind::HappyArrive => &[
                    "Pas di garis ini, Bang? Makasih!",
                    "Spion kiri aman, ya? Terima kasih!",
                    "Saya maju sedikit lagi ya, Bang.",
                    "Makasih, Bang. Pintunya bisa dibuka lebar di sini.",
                ],
                ParkQuoteKind::HappyExit => &[
                    "Belakang mobil aman? Sip, makasih!",
                    "Tolong lihat sisi kiri ya, Bang. Saya mundur.",
                    "Makasih sudah bantu keluar, Bang!",
                ],
                ParkQuoteKind::AngryArrive => &[
                    "Dari tadi nunggu, saya parkir sendiri saja!",
                    "Mobil segini besar, kok nggak ada yang pandu?",
                    "Ya sudah, saya lihat spion sendiri.",
                ],
                ParkQuoteKind::AngryExit => &[
                    "Susah mundur kalau nggak ada yang lihat belakang!",
                    "Sudah klakson kok nggak dibantu keluar?",
                    "Tadi parkir sendiri, sekarang keluar sendiri juga!",
                ],
            }
        } else {
            match kind {
                ParkQuoteKind::AngryArrive => ANGRY_ARRIVE,
                ParkQuoteKind::AngryExit => ANGRY_EXIT,
                ParkQuoteKind::HappyArrive => HAPPY_ARRIVE,
                ParkQuoteKind::HappyExit => HAPPY_EXIT,
            }
        };
        let idx = (self.rng.next_u64() as usize) % bank.len();
        bank[idx]
    }

    pub fn record_parking_complaint_quote(&mut self, quote: &str, is_car: bool) {
        let fine = if is_car { 5_000 } else { 3_000 };
        self.park_complaints += fine;
        self.run.uang = (self.run.uang - fine).max(0);
        self.run.stats.add(StatKey::NamaBaik, -2);
        self.toast = format!("\"{quote}\" (-Rp {}, -2 Nama Baik)", fmt_rp(fine));
    }

    pub fn record_angkot_fare(&mut self, amount: i64, msg: String) {
        self.run.uang = self.run.uang.saturating_add(amount);
        self.shift_cash_earned += amount;
        if self.is_angkot_job() {
            self.angkot_stops_today += 1;
            self.total_angkot_stops_all = self.total_angkot_stops_all.saturating_add(1);
            if self.angkot_stops_today >= 3 {
                self.worked_today = true;
            }
        }
        self.run.stats.add(StatKey::Relasi, 1);
        self.toast = msg;
        self.check_achievements();
        self.persist_save();
    }

    pub fn setoran(&self) -> i64 {
        // Tukang parkir murni tunai di tempat — tidak ada setoran/upah harian otomatis saat tidur.
        if self.is_angkot_job() && self.angkot_stops_today >= 3 {
            25_000
        } else {
            0
        }
    }

    pub fn can_sleep_now(&self) -> bool {
        self.shift_work_fraction() > 0.0 || self.clock_h >= 18.0
    }

    pub fn daytime_nap(&mut self) {
        self.clock_h = (self.clock_h + 2.5).min(23.5);
        self.run.stats.add(StatKey::Energi, 20);
        self.run.stats.add(StatKey::Kesehatan, 10);
        self.run.stats.add(StatKey::Waras, 10);
        self.toast = format!(
            "Istirahat siang di Kos Putra (+2,5 jam -> {}, +20 Energi +10 Waras).",
            self.clock_text()
        );
        self.persist_save();
    }

    pub fn try_sleep(&mut self) {
        if !self.can_sleep_now() {
            self.toast =
                "Belum melayani apa pun hari ini! Layani minimal 1 kendaraan dulu, atau tunggu malam (>=18:00)."
                    .into();
            return;
        }
        self.sleep_at_home("Tidur di Kos Putra");
    }

    pub fn sleep_at_home(&mut self, how: &str) {
        let seed = self.rng.next_u64();
        let mut sim = Sim::new(&self.content, seed);
        let work_frac = self.shift_work_fraction();
        let setoran = self.setoran();
        let cash_only = self.is_parking_job();
        self.run.uang -= setoran;
        let report = sim.step_day_interactive_opts(&mut self.run, work_frac, !cash_only);
        let net = report.wage_earned + self.shift_cash_earned
            - self.park_complaints
            - setoran
            - report.living_cost;
        if self.has_fan {
            self.run.stats.add(StatKey::Waras, 10);
        }
        let h_info = self.housing_info();
        if h_info.sleep_energy > 0 {
            self.run.stats.add(StatKey::Energi, h_info.sleep_energy);
        }
        if h_info.sleep_waras > 0 {
            self.run.stats.add(StatKey::Waras, h_info.sleep_waras);
        }
        if h_info.sleep_nama > 0 {
            self.run.stats.add(StatKey::NamaBaik, h_info.sleep_nama);
        }
        let mut msg = if cash_only {
            format!(
                "Hari {} ({how}, {} dilayani): tunai langsung Rp {} - komplain Rp {} - hidup Rp {} = {}Rp {}",
                self.run.day,
                self.parked_today,
                fmt_rp(self.shift_cash_earned),
                fmt_rp(self.park_complaints),
                fmt_rp(report.living_cost),
                if net >= 0 { "+" } else { "-" },
                fmt_rp(net.abs())
            )
        } else {
            format!(
                "Hari {} ({how}, kerja {:.0}%): upah Rp {} + tunai Rp {} - komplain Rp {} - setoran Rp {} - hidup Rp {} = {}Rp {}",
                self.run.day,
                work_frac * 100.0,
                fmt_rp(report.wage_earned),
                fmt_rp(self.shift_cash_earned),
                fmt_rp(self.park_complaints),
                fmt_rp(setoran),
                fmt_rp(report.living_cost),
                if net >= 0 { "+" } else { "-" },
                fmt_rp(net.abs())
            )
        };
        if let Some(ref p) = report.promoted_to {
            let nama = self.content.job(p).map(|j| j.nama.as_str()).unwrap_or(p);
            msg.push_str(&format!(" · NAIK JABATAN ke {nama}!"));
        }
        if self.run.day == 1 {
            self.inbox.insert(
                0,
                ChatMsg {
                    sender: "Ibu".into(),
                    role: "Keluarga".into(),
                    text: "Nak, sudah dapat kerja? Jangan lupa makan. Di rumah baik-baik saja."
                        .into(),
                    time: "19.30".into(),
                },
            );
        }
        self.inbox.truncate(4);
        self.day_summary = msg.clone();
        self.toast = msg;
        self.worked_today = false;
        self.reset_parking = true;
        self.parked_today = 0;
        self.parking_target = None;
        self.parking_started = false;
        self.run.flags.remove("kopdus_lembur");
        self.run.flags.remove("angkot_lembur");
        self.park_complaints = 0;
        self.park_tips = 0;
        self.angkot_stops_today = 0;
        self.amb_calls_done = 0;
        self.tambang_shifts_today = 0;
        self.extra_paid = false;
        self.extra_route = false;
        self.shift_cash_earned = 0;
        self.board_refreshes_left = 2;
        self.driving_angkot = false;
        self.driving_ambulans = false;
        self.amb_siren = false;
        self.angkot_speed = 0.0;
        self.amb_speed = 0.0;
        self.boarding_time = 0.;
        self.angkot_target_stop = 1;
        self.angkot_passengers = 0;
        self.angkot_pos = ANGKOT_BAY_POS;
        self.angkot_yaw = AMB_BAY_YAW;
        self.amb_pos = AMB_BAY_POS;
        self.amb_yaw = AMB_BAY_YAW;
        self.amb_has_patient = false;
        self.amb_patient_phase = 0;
        self.amb_patient_timer = 0.;
        self.wrong_way = false;
        self.clock_h = WORK_START_H;
        self.player_pos = PLAYER_SPAWN_POS;
        self.refresh_listings();

        if work_frac >= 1. {
            self.run.flags.insert("sari_shift".into(), 1);
        }
        if !self.run.is_finished() && self.maybe_trigger_interactive_event() {
            self.phase = GamePhase::Event;
        } else {
            self.phase = GamePhase::Playing;
        }
        self.check_ending();
        self.persist_save();
    }

    fn maybe_trigger_interactive_event(&mut self) -> bool {
        if let Some(pos) = self
            .run
            .pending_events
            .iter()
            .position(|p| p.due_day <= self.run.day)
        {
            let p = self.run.pending_events.remove(pos);
            if let Some(ev) = self.content.event(&p.event_id).cloned() {
                self.active_event = Some(ev);
                return true;
            }
        }
        if self.run.flag("sari_shift") > 0 && self.run.flag("sari_tamat") == 0 {
            let chapter = if self.run.flag("sari_alamat") >= 2 {
                Some("sari_alamat")
            } else if self.run.flag("sari_warga") > 0 {
                Some("sari_tetangga")
            } else if self.run.flag("sari_cek") == 0 && self.run.flag("sari_titip") == 0 {
                Some("sari_pesan")
            } else {
                None
            };
            if let Some(ev) = chapter.and_then(|id| self.content.event(id)) {
                self.active_event = Some(ev.clone());
                return true;
            }
        }
        if self.rng.chance(0.45) {
            let mut sim = Sim::new(&self.content, self.rng.next_u64());
            self.active_event = sim.pick_random_event(&self.run).cloned();
            return self.active_event.is_some();
        }
        false
    }

    pub fn choose_event_option(&mut self, idx: usize) {
        let Some(ev) = self.active_event.as_ref() else {
            return;
        };
        let Some(choice) = ev.choices.get(idx) else {
            return;
        };
        let label = choice.text.clone();
        let chapter = ev.id.starts_with("sari_");
        let mut sim = Sim::new(&self.content, self.rng.next_u64());
        sim.resolve_choice(&mut self.run, ev, idx);
        self.active_event = None;
        self.toast = format!("Pilihanmu: {label}");
        if chapter {
            self.inbox.insert(
                0,
                ChatMsg {
                    sender: "Bu Sari".into(),
                    role: "Kabar Dini".into(),
                    text: self
                        .story_hint()
                        .unwrap_or_else(|| format!("Terima kasih sudah bantu Dini! {label}")),
                    time: self.clock_text().replace(':', "."),
                },
            );
            self.inbox.truncate(4);
        }
        self.phase = GamePhase::Playing;
        self.check_achievements();
        self.check_ending();
        self.persist_save();
    }

    pub fn take_pinjol(&mut self) {
        self.run.uang += 2_000_000;
        self.run.utang += 2_500_000;
        self.run.stats.add(StatKey::Waras, -6);
        self.toast = "Dana Pinjol cair +Rp 2.000.000 (utang +Rp 2.500.000, bunga 14%/bln)".into();
        self.check_ending();
        self.persist_save();
    }

    pub fn repay_debt(&mut self) {
        if self.run.utang <= 0 {
            self.toast = "Kamu tidak punya utang.".into();
            return;
        }
        if self.run.uang <= 100_000 {
            self.toast = "Uang belum cukup untuk mencicil.".into();
            return;
        }
        let pay = self.run.utang.min(self.run.uang.min(1_000_000));
        self.run.uang -= pay;
        self.run.utang -= pay;
        self.run.stats.add(StatKey::Waras, 4);
        self.toast = format!(
            "Bayar cicilan Rp {}! Sisa utang: Rp {}.",
            fmt_rp(pay),
            fmt_rp(self.run.utang)
        );
        self.persist_save();
    }

    pub fn check_ending(&mut self) {
        if let Some(eid) = evaluate_ending(&self.run, &self.content) {
            self.run.ending_id = Some(eid.clone());
            self.buku_nasib.record_ending(&eid);
            if !self.debug_mode && self.buku_nasib.save(&mut self.storage).is_err() {
                self.toast = "Buku Nasib gagal disimpan.".into();
            }
            self.phase = GamePhase::Ending;
        }
    }

    pub fn persist_save(&mut self) {
        if self.debug_mode {
            return;
        }
        let snap = WorldSnapshot {
            player_x: self.player_pos.x,
            player_z: self.player_pos.y,
            player_yaw: self.player_yaw,
            clock_h: self.clock_h,
            worked_today: self.worked_today,
            board_seen: self.board_seen,
            board_refreshes_left: self.board_refreshes_left,
            parked_today: self.parked_today,
            angkot_stops_today: self.angkot_stops_today,
            shift_cash_earned: self.shift_cash_earned,
            angkot_x: self.angkot_pos.x,
            angkot_z: self.angkot_pos.y,
            angkot_yaw: self.angkot_yaw,
            angkot_passengers: self.angkot_passengers,
            angkot_target_stop: self.angkot_target_stop,
            listings: self.listings.clone(),
            progress: Some(SessionProgress {
                rng: self.rng.clone(),
                active_event_id: self.active_event.as_ref().map(|e| e.id.clone()),
                day_summary: self.day_summary.clone(),
                board_selected: self.board_selected,
                chatted_ids: self.chatted_ids.clone(),
                checked_addr_ids: self.checked_addr_ids.clone(),
                inbox: self.inbox.clone(),
                has_shoes: self.has_shoes,
                has_fan: self.has_fan,
                has_vest: self.has_vest,
                has_laptop: self.has_laptop,
                park_complaints: self.park_complaints,
                park_tips: self.park_tips,
                driving_angkot: self.driving_angkot,
                angkot_fuel: self.angkot_fuel,
                driving_ambulans: self.driving_ambulans,
                amb_pos: self.amb_pos.to_array(),
                amb_yaw: self.amb_yaw,
                amb_siren: self.amb_siren,
                amb_has_patient: self.amb_has_patient,
                amb_call_pos: self.amb_call_pos.to_array(),
                amb_calls_done: self.amb_calls_done,
                tambang_shifts_today: self.tambang_shifts_today,
                extra_route: self.extra_route,
                extra_paid: self.extra_paid,
                housing_tier: self.housing_tier,
                vehicle_tier: self.vehicle_tier,
                outfit_mask: self.outfit_mask,
                wardrobe: self.wardrobe.clone(),
                achievements: self.achievements.clone(),
                claimed_achievements: self.claimed_achievements.clone(),
                total_parked_all: self.total_parked_all,
                total_angkot_stops_all: self.total_angkot_stops_all,
            }),
        };
        self.save_failed = false;
        match save_session(&mut self.storage, self.save_slot, &self.run, &snap) {
            Ok(()) => {
                self.has_saved_run = true;
                let _ = il_platform::Storage::write_string(
                    &mut self.storage,
                    &Self::district_key(self.save_slot),
                    self.active_district.to_key(),
                );
            }
            Err(err) => {
                self.save_failed = true;
                self.toast = format!("Progres gagal disimpan. {err}");
            }
        }
    }
}

pub fn fmt_rp(val: i64) -> String {
    let s = val.abs().to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if val < 0 {
        format!("-{formatted}")
    } else {
        formatted
    }
}

fn initial_inbox() -> Vec<ChatMsg> {
    vec![
        ChatMsg {
            sender: "Pak Darto".into(),
            role: "Pemilik Kos Putra".into(),
            text: "Pagi, Mas. Tiga hari lagi bayar kos ya (Rp350.000). Kalau belum dapat kerja, cek papan loker dekat Warung Bu Sari.".into(),
            time: "06.45".into(),
        },
        ChatMsg {
            sender: "Bu Sari".into(),
            role: "Warung Bu Sari".into(),
            text: "Sarapan nasi uduk & gorengan hangat sudah buka! Mampir sini tekan [E] kalau lapar.".into(),
            time: "06.55".into(),
        },
    ]
}

fn current_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(20261225)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> GameSession {
        let dir = std::env::temp_dir().join(format!(
            "info-loker-{}-{}",
            std::process::id(),
            current_seed()
        ));
        let mut game = GameSession::with_storage(LocalFsStorage::new(dir), false);
        game.start_new_run();
        game
    }

    #[test]
    fn first_job_guides_the_player_without_an_application() {
        let mut game = session();
        game.debug_mode = true;
        game.run.job_id = "tukang_parkir".into();
        assert!(!game.board_seen);
        assert_eq!(game.current_objective().target_pos, Some(PARKING_DUTY_POS));
        let position = Vec2::new(13., 11.4);
        game.parking_target = Some((position, false));
        game.player_pos = position + Vec2::X * 2.;
        assert!(game.current_objective().hint.contains("[E]"));
        for _ in 0..3 {
            game.record_parking_cash_vehicle(Interact::ParkVehicle, false);
        }
        // Upah langsung masuk dompet tanpa harus pulang/tidur; misi tetap jaga KOPDUS!
        assert!(game.run.uang > 450_000);
        assert!(game.current_objective().title.contains("Kopdus"));
        game.try_sleep();
        assert_eq!(game.run.day, 1);
        assert!(game.parking_target.is_none() && !game.parking_started);
    }

    #[test]
    fn overtime_switches_routes_and_survives_saving() {
        let mut game = session();
        game.run.job_id = "tukang_parkir".into();
        game.toggle_overtime();
        assert!(!game.overtime());
        game.parked_today = 3;
        assert_eq!(
            game.current_objective().target_pos,
            Some(crate::district::BOARD_POS + Vec2::Y * 1.2)
        );
        game.clock_h = 19.0;
        assert_eq!(game.current_objective().target_pos, Some(HOME_INTERACT_POS));
        game.toggle_overtime();
        game.continue_saved_run();
        assert!(game.overtime());
        assert_eq!(game.current_objective().target_pos, Some(PARKING_DUTY_POS));
        game.toggle_extra();
        assert!(!game.overtime() && game.extra_route);
        game.toggle_extra();
        assert_eq!(game.current_objective().target_pos, Some(HOME_INTERACT_POS));
    }

    #[test]
    fn dini_branches_use_real_tasks_and_reward_once() {
        for branch in 0..2 {
            let mut game = session();
            game.run.job_id = "tukang_parkir".into();
            game.parked_today = 3;
            game.try_sleep();
            game.continue_saved_run();
            assert_eq!(game.active_event.as_ref().unwrap().id, "sari_pesan");
            game.choose_event_option(branch);
            game.parked_today = 3;
            if branch == 0 {
                game.open_board();
                game.board_selected = 0;
                game.check_address_selected_listing();
                game.check_address_selected_listing();
                assert_eq!(game.run.flag("sari_alamat"), 1);
                game.continue_saved_run();
                game.board_selected = 1;
                game.check_address_selected_listing();
                assert_eq!(game.run.flag("sari_alamat"), 2);
            } else {
                game.toggle_extra();
                game.player_pos = crate::local::stop(game.active_district).counter();
                assert!(game.finish_extra());
                assert!(!game.finish_extra());
                game.continue_saved_run();
                assert_eq!(game.run.flag("sari_warga"), 1);
            }
            game.try_sleep();
            let expected = if branch == 0 {
                "sari_alamat"
            } else {
                "sari_tetangga"
            };
            assert_eq!(game.active_event.as_ref().unwrap().id, expected);
            let cash = game.run.uang;
            game.choose_event_option(0);
            game.choose_event_option(0);
            game.continue_saved_run();
            assert_eq!(game.run.uang, cash + if branch == 0 { 20_000 } else { 0 });
            assert_eq!(game.run.flag("sari_tamat"), 1);
            assert!(game.story_hint().is_none());
            assert!(game.active_event.is_none());
        }
    }

    #[test]
    fn practice_trip_preserves_career_and_returns_to_map() {
        let mut game = session();
        game.phase = GamePhase::Playing;
        let before = (
            game.clock_h,
            game.run.uang,
            game.player_pos,
            game.angkot_pos,
        );
        let mut app = App::new();
        app.insert_resource(game)
            .init_resource::<crate::sleep::SleepSeq>()
            .init_resource::<crate::world_view::EatingSeq>()
            .init_resource::<crate::creator::CreatorState>()
            .init_resource::<crate::ui::PendingUiActions>()
            .init_resource::<crate::sfx::SfxQueue>()
            .add_systems(Update, crate::ui::handle_game_input);
        for (key, phase) in [
            (KeyCode::KeyM, GamePhase::Map),
            (KeyCode::KeyJ, GamePhase::Jakarta),
            (KeyCode::Escape, GamePhase::Map),
            (KeyCode::KeyM, GamePhase::Playing),
        ] {
            let mut keys = ButtonInput::default();
            keys.press(key);
            app.insert_resource(keys);
            app.update();
            let mut game = app.world_mut().resource_mut::<GameSession>();
            assert_eq!(game.phase, phase);
            if phase == GamePhase::Jakarta {
                game.tick_clock(180.);
            }
            assert_eq!(
                (
                    game.clock_h,
                    game.run.uang,
                    game.player_pos,
                    game.angkot_pos
                ),
                before
            );
        }
    }

    #[test]
    fn cars_never_ask_for_a_helmet() {
        let mut g = session();
        for kind in [
            ParkQuoteKind::HappyArrive,
            ParkQuoteKind::HappyExit,
            ParkQuoteKind::AngryArrive,
            ParkQuoteKind::AngryExit,
        ] {
            for _ in 0..64 {
                assert!(
                    !g.random_park_quote(kind, true)
                        .to_lowercase()
                        .contains("helm")
                );
            }
        }
    }

    #[test]
    fn six_visitors_park_walk_to_shop_and_rejoin_traffic() {
        for seed in [52, 1, 119, 324, 823, 775, 94, 98] {
            run_parking_shift(seed);
        }
    }
    fn run_parking_shift(seed: u64) {
        use crate::anims::{AnimClip, CharAnimState};
        use crate::district::{PARKING_BAYS, build_district_colliders};
        use crate::motion::{Body, Contacts, collect_contacts};
        use crate::parking::{self, Customer, Trip};
        use crate::world_view::{ParkState, ParkableMotor, Player, WorldColliders};
        let mut game = session();
        game.phase = GamePhase::Playing;
        game.rng = Rng::new(seed);
        let entry = Vec2::new(PARKING_BAYS[4].0.x, 8.9);
        game.player_pos = entry;
        let mut app = App::new();
        let mut clock = Time::<()>::default();
        clock.advance_by(std::time::Duration::from_secs_f32(0.05));
        app.insert_resource(clock)
            .insert_resource(game)
            .init_resource::<Contacts>()
            .init_resource::<crate::sfx::SpatialAudioState>()
            .init_resource::<crate::sfx::SpatialSfxQueue>()
            .insert_resource(WorldColliders {
                boxes: build_district_colliders(),
            })
            .add_systems(
                Update,
                (
                    collect_contacts,
                    crate::world_view::update_world_life,
                    parking::update,
                )
                    .chain(),
            );
        app.world_mut().spawn(Player);
        app.world_mut().spawn((
            Body::Van,
            Body::Van.pose(Vec2::new(56., parking::LANE), std::f32::consts::FRAC_PI_2),
            crate::world_view::AmbientTraffic {
                z_lane: parking::LANE,
                velocity: -6.4,
                speed: -6.4,
                min_x: -204.,
                max_x: 204.,
                horn_cd: 0.0,
                is_minibus: false,
                red_runner: false,
                pulled_over: false,
            },
        ));
        // Include the entrance bystander and opposing foot traffic at the kerb.
        app.world_mut()
            .spawn((Body::Person, Transform::from_xyz(19.4, 0.12, 26.2)));
        for (x, z, dir) in [(9.8, 6.1, 1.), (34.1, 6.75, -1.)] {
            app.world_mut().spawn((
                Body::Person,
                Transform::from_xyz(x, 0.12, z),
                CharAnimState::new("man_worker", AnimClip::Walk),
                crate::world_view::SidewalkNpc {
                    detour: default(),
                    z_walk: z,
                    velocity: Vec2::X * dir * 1.4,
                    blocked_time: 0.,
                    stroll_timer: 8.,
                    routine: crate::world_view::Routine::new(22),
                    pause: 0.,
                    speed: 1.4,
                    dir,
                    min_x: -48.,
                    max_x: 48.,
                },
            ));
        }
        let mut actors = vec![];
        for (i, &(target_pos, _, is_car)) in PARKING_BAYS.iter().enumerate() {
            let customer = app
                .world_mut()
                .spawn((
                    Body::Person,
                    Visibility::Hidden,
                    Transform::default(),
                    Customer::default(),
                    CharAnimState::new("man_casual", AnimClip::Drive),
                ))
                .id();
            let id = app
                .world_mut()
                .spawn((
                    if is_car { Body::Van } else { Body::Bike },
                    Visibility::Inherited,
                    Transform::default(),
                    ParkableMotor {
                        bay_idx: i,
                        trip: Trip::start(i, customer),
                        is_car,
                        scenario: parking::ParkScenario::PayOnExit,
                        prepaid: false,
                        state: ParkState::Leaving,
                        timer: 0.,
                        countdown: 0.,
                        max_countdown: 60.,
                        skipped_attendant: true,
                        speech: "kemarin".into(),
                        speech_timer: 3.,
                        angry: true,
                        target_pos,
                    },
                ))
                .id();
            actors.push((id, customer));
        }
        let mut walked = [false; 6];
        let mut returned = [false; 6];
        let mut last = [None::<Vec2>; 6];
        let mut done = [false; 6];
        for frame in 0..4200 {
            app.update();
            if frame == 260 {
                assert_eq!(app.world().resource::<GameSession>().player_pos, entry);
                assert_eq!(
                    app.world().get::<ParkableMotor>(actors[4].0).unwrap().state,
                    ParkState::Arriving
                );
                app.world_mut().resource_mut::<GameSession>().player_pos = Vec2::new(11., 19.);
            }
            for (i, &(id, person)) in actors.iter().enumerate() {
                if done[i] {
                    continue;
                }
                let p = app.world().get::<Transform>(id).unwrap().translation.xz();
                let q = app
                    .world()
                    .get::<Transform>(person)
                    .unwrap()
                    .translation
                    .xz();
                let visible = *app.world().get::<Visibility>(person).unwrap() != Visibility::Hidden;
                let mut m = app.world_mut().get_mut::<ParkableMotor>(id).unwrap();
                if frame == 0 {
                    assert!(
                        m.speech.is_empty()
                            && !m.skipped_attendant
                            && !m.angry
                            && p.y == parking::LANE
                    );
                }
                if m.pending() {
                    assert!(returned[i] && last[i].unwrap().x < -200.);
                    done[i] = true;
                    continue;
                }
                if let Some(old) = last[i] {
                    assert!(p.distance(old) < 0.42, "bay {i}, jump {old:?} -> {p:?}");
                }
                last[i] = Some(p);
                match m.state {
                    ParkState::WaitingToPark => m.state = ParkState::MovingIn,
                    ParkState::Parked if q.y > 27.6 && visible => walked[i] = true,
                    ParkState::WaitingToExit => {
                        assert!(visible && walked[i]);
                        returned[i] = true;
                        m.state = ParkState::Leaving;
                    }
                    _ => {}
                }
                if frame == 4199 {
                    panic!(
                        "seed {seed} stuck {i} {:?} {p:?} {q:?} {walked:?} {returned:?}",
                        m.state
                    );
                }
            }
            if done.iter().all(|d| *d) {
                return;
            }
        }
        panic!("unfinished {done:?}");
    }

    #[test]
    fn interactive_shifts_can_reach_mining_management_without_granting_skills() {
        let mut game = session();
        game.debug_mode = true; // Tanpa I/O per aksi selama simulasi panjang.
        game.rng = Rng::new(77);
        game.run.job_id = "supir_truk_tambang".into();
        assert!(game.buy_upgrade(1)); // Kipas kos untuk menjaga Waras.
        for _ in 0..1500 {
            assert!(
                game.do_tambang_shift(),
                "Hari {} pekerjaan {} riwayat {:?}",
                game.run.day,
                game.run.job_id,
                game.run.history
            );
            game.try_sleep();
            if let Some(event) = &game.active_event {
                // Tolak uang gelap dan bayar kursus saat ditawarkan.
                let idx = match event.id.as_str() {
                    "evt_kursus_teknik"
                    | "evt_banjir_musiman"
                    | "evt_arisan_rt"
                    | "evt_harga_batu_anjlok" => 0,
                    _ => event.choices.len() - 1,
                };
                game.choose_event_option(idx);
            }
            if game.run.job_id == "bos_tambang" || game.run.is_finished() {
                break;
            }
        }
        assert_eq!(
            game.run.job_id, "bos_tambang",
            "Hari {}, {:?}, {:?}",
            game.run.day, game.run.ending_id, game.run.skills
        );
    }

    #[test]
    fn keyboard_saves_and_resumes_the_selected_slot() {
        use crate::sfx::SfxQueue;
        use crate::ui::{PendingUiActions, handle_game_input};
        let mut game = session();
        game.phase = GamePhase::Menu;
        let mut app = App::new();
        app.insert_resource(game)
            .init_resource::<crate::sleep::SleepSeq>()
            .init_resource::<crate::world_view::EatingSeq>()
            .init_resource::<crate::creator::CreatorState>()
            .init_resource::<PendingUiActions>()
            .init_resource::<SfxQueue>()
            .add_systems(Update, handle_game_input);
        let press = |app: &mut App, key| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            app.insert_resource(keys);
            app.update();
        };
        press(&mut app, KeyCode::KeyV);
        press(&mut app, KeyCode::Enter);
        {
            let mut game = app.world_mut().resource_mut::<GameSession>();
            assert_eq!(game.save_slot, 1);
            assert_eq!(game.phase, GamePhase::Playing);
            game.clock_h = 14.5;
        }
        press(&mut app, KeyCode::F5);
        let game = app.world().resource::<GameSession>();
        let (_, snap) = load_session(&game.storage, 1).unwrap().unwrap();
        assert_eq!(snap.unwrap().clock_h, 14.5);
        press(&mut app, KeyCode::Escape);
        assert_eq!(
            app.world().resource::<GameSession>().phase,
            GamePhase::Pause
        );
        press(&mut app, KeyCode::Escape);
        assert_eq!(
            app.world().resource::<GameSession>().phase,
            GamePhase::Playing
        );
        app.world_mut()
            .resource_mut::<PendingUiActions>()
            .0
            .push(crate::ui::UiAction::SetPhase(GamePhase::Menu));
        app.update();
        press(&mut app, KeyCode::Enter);
        assert!(app.world().resource::<GameSession>().confirm_overwrite);
        press(&mut app, KeyCode::Escape);
        press(&mut app, KeyCode::KeyC);
        assert_eq!(app.world().resource::<GameSession>().clock_h, 14.5);
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::KeyP);
        assert_eq!(app.world().resource::<GameSession>().run.utang, 0);
    }

    #[test]
    fn legacy_world_migrates_once_and_cannot_replace_new_progress() {
        use il_platform::{Storage, save_run};
        let mut game = session();
        save_run(&mut game.storage, 0, &game.run).unwrap();
        game.storage
            .write_string(
                "world_0",
                r#"{
            "player_x":1.0,"player_z":2.0,"player_yaw":0.0,"clock_h":13.75,
            "worked_today":false,"board_seen":true,"board_refreshes_left":0,
            "parked_today":2,"angkot_stops_today":0,"shift_cash_earned":4000,
            "angkot_x":15.0,"angkot_z":-4.0,"angkot_yaw":0.0,
            "angkot_passengers":1,"angkot_target_stop":99,"listings":[]
        }"#,
            )
            .unwrap();
        game.continue_saved_run();
        assert_eq!(game.clock_h, 13.75);
        assert_eq!(game.parked_today, 2);
        assert!(game.angkot_target_stop < crate::district::ANGKOT_STOPS.len());
        assert_eq!(game.angkot_fuel, 100.0);
        game.clock_h = 15.5;
        game.persist_save();
        game.storage.write_string("world_0", "invalid").unwrap();
        game.continue_saved_run();
        assert_eq!(game.clock_h, 15.5);
        assert!(!game.save_failed);
    }

    #[test]
    fn parking_exit_gives_tip_without_counting_another_motor() {
        let mut game = session();
        assert!(game.buy_upgrade(2));
        let before = game.run.uang;
        game.record_parking_cash(Interact::ParkVehicle);
        game.record_parking_cash(Interact::HelpExitVehicle);
        assert_eq!(game.parked_today, 1);
        assert_eq!(game.run.uang - before, 5_000);
        assert!(game.toast.contains("2.000"));
    }

    #[test]
    fn parking_scenarios_pay_immediately_with_varied_timing() {
        use crate::parking::{ParkScenario, next_arrival_delay, roll_patience, shopping_duration};
        let mut game = session();
        let before = game.run.uang;
        // PayOnExit: masuk Rp 0, keluar langsung masuk dompet!
        let (p_in, _) = game.record_parking_scenario(
            Interact::ParkVehicle,
            false,
            ParkScenario::PayOnExit,
            false,
        );
        assert_eq!(p_in, 0);
        let (p_out, _) = game.record_parking_scenario(
            Interact::HelpExitVehicle,
            false,
            ParkScenario::PayOnExit,
            false,
        );
        assert!(p_out >= 2_000);
        assert_eq!(game.run.uang - before, p_out);
        // PayOnArrive: bayar di depan langsung masuk dompet!
        let before_car = game.run.uang;
        let (c_in, _) = game.record_parking_scenario(
            Interact::ParkVehicle,
            true,
            ParkScenario::PayOnArrive,
            false,
        );
        assert_eq!(c_in, 5_000);
        assert_eq!(game.run.uang - before_car, 5_000);
        // BigShop mobil keluar: bayar pokok + tip!
        let (big_out, _) = game.record_parking_scenario(
            Interact::HelpExitVehicle,
            true,
            ParkScenario::BigShop,
            false,
        );
        assert!(big_out >= 7_000);
        // SelfParkStubborn: masuk sendiri tapi tetap dihitung & dibayar saat dibantu keluar.
        let prev_count = game.parked_today;
        let (stub_out, _) = game.record_parking_scenario(
            Interact::HelpExitVehicle,
            false,
            ParkScenario::SelfParkStubborn,
            false,
        );
        assert!(stub_out >= 2_000);
        assert_eq!(game.parked_today, prev_count + 1);
        // Tidak memaksa pulang ke kos untuk gajian meskipun sudah melayani banyak kendaraan.
        assert!(game.current_objective().title.contains("Kopdus"));
        // Timing jam sibuk sore lebih rapat dibanding malam sepi.
        game.clock_h = 18.0;
        let rush_avg: f32 = (0..40)
            .map(|_| next_arrival_delay(&mut game, false))
            .sum::<f32>()
            / 40.0;
        game.clock_h = 23.0;
        let night_avg: f32 = (0..40)
            .map(|_| next_arrival_delay(&mut game, false))
            .sum::<f32>()
            / 40.0;
        assert!(rush_avg < night_avg, "rush={rush_avg} night={night_avg}");
        assert!(
            shopping_duration(&mut game, ParkScenario::QuickErrand, false)
                < shopping_duration(&mut game, ParkScenario::BigShop, true)
        );
        let pat = roll_patience(&mut game, ParkScenario::QuickErrand, false);
        assert!((25.0..=50.0).contains(&pat));
    }

    #[test]
    fn shift_summary_counts_instant_cash_and_charges_once() {
        let mut game = session();
        let before = game.run.uang;
        for _ in 0..3 {
            game.record_parking_cash(Interact::ParkVehicle);
        }
        game.record_parking_complaint();
        assert_eq!(game.setoran(), 0);
        game.try_sleep();
        let delta = game.run.uang - before;
        let sign = if delta < 0 { "-" } else { "+" };
        // Tukang parkir murni tunai langsung: tanpa setoran Rp 20.000 & tanpa upah ganda saat tidur!
        assert!(game.day_summary.contains("tunai langsung Rp 6.000"));
        assert!(!game.day_summary.contains("setoran"));
        assert!(!game.day_summary.contains("upah Rp"));
        assert!(
            game.day_summary
                .ends_with(&format!("= {sign}Rp {}", fmt_rp(delta.abs())))
        );
        assert_eq!(game.shift_work_fraction(), 0.0);
        game.run.job_id = "supir_ambulans".into();
        game.worked_today = true;
        assert_eq!(game.shift_work_fraction(), 0.0);
        game.amb_has_patient = true;
        game.complete_ambulans_delivery();
        assert_eq!(game.shift_work_fraction(), 1.0);
    }

    #[test]
    fn long_session_enter_exit_angkot_and_ambulans() {
        use crate::district::{AMB_BAY_POS, ANGKOT_BAY_POS, build_district_colliders};
        use crate::motion::{Body, Contacts};
        let boxes = build_district_colliders();
        let mut contacts = Contacts::default();
        let player_id = Entity::from_bits(1);
        let angkot_id = Entity::from_bits(2);
        let amb_id = Entity::from_bits(3);
        let mut game = session();
        game.phase = GamePhase::Playing;

        // Uji berulang naik -> jalan -> rem berhenti -> turun [F] pada angkot
        game.run.job_id = "supir_angkot".into();
        game.angkot_pos = ANGKOT_BAY_POS;
        game.angkot_yaw = -std::f32::consts::FRAC_PI_2;
        for cycle in 0..4 {
            game.player_pos = game.angkot_pos + Vec2::new(0.0, -2.5);
            assert!(game.can_enter_angkot(), "cycle {cycle}");
            game.driving_angkot = true;
            contacts.remove(player_id);
            for _ in 0..120 {
                let (p, y, v) = contacts.drive(
                    angkot_id,
                    game.angkot_pos,
                    game.angkot_yaw,
                    6.0,
                    0.0,
                    1.0 / 60.0,
                    &boxes,
                );
                assert!(p.is_finite() && y.is_finite());
                game.angkot_pos = p;
                game.angkot_yaw = y;
                game.angkot_speed = v;
                game.player_pos = p;
                contacts.place(angkot_id, Body::Van, p, y);
            }
            game.angkot_speed = 0.0;
            let exit = contacts
                .exit(player_id, game.angkot_pos, game.angkot_yaw, &boxes)
                .expect("angkot door clear");
            assert!(exit.is_finite());
            game.driving_angkot = false;
            game.player_pos = exit;
            contacts.place(player_id, Body::Person, exit, 0.0);
        }

        // Uji berulang naik -> sirene -> jalan -> rem berhenti -> turun [F] pada ambulans
        game.run.job_id = "supir_ambulans".into();
        game.amb_pos = AMB_BAY_POS;
        game.amb_yaw = AMB_BAY_YAW;
        for cycle in 0..4 {
            game.player_pos = game.amb_pos + Vec2::new(0.0, -2.4);
            assert!(game.can_enter_ambulance(), "amb cycle {cycle}");
            game.driving_ambulans = true;
            game.amb_siren = cycle % 2 == 0;
            contacts.remove(player_id);
            for _ in 0..90 {
                let (p, y, v) = contacts.drive(
                    amb_id,
                    game.amb_pos,
                    game.amb_yaw,
                    6.5,
                    0.0,
                    1.0 / 60.0,
                    &boxes,
                );
                assert!(p.is_finite() && y.is_finite());
                game.amb_pos = p;
                game.amb_yaw = y;
                game.amb_speed = v;
                game.player_pos = p;
                contacts.place(amb_id, Body::Van, p, y);
            }
            game.amb_speed = 0.0;
            game.amb_siren = false;
            let exit = contacts
                .exit(player_id, game.amb_pos, game.amb_yaw, &boxes)
                .expect("ambulance door clear");
            assert!(exit.is_finite());
            game.driving_ambulans = false;
            game.player_pos = exit;
            contacts.place(player_id, Body::Person, exit, 0.0);
        }
    }

    #[test]
    fn full_day_interactive_parking_morning_to_night() {
        use crate::parking::{ParkScenario, next_arrival_delay, roll_patience, shopping_duration};
        let mut game = session();
        game.run.job_id = "tukang_parkir".into();
        game.clock_h = 6.5;
        let start_uang = game.run.uang;
        let mut total_paid = 0_i64;
        let mut rush_samples = vec![];
        let mut morning_samples = vec![];
        // Simulasi seharian penuh pagi 06:30 -> malam 22:30 melayani skenario acak langsung
        for step in 0..24 {
            game.clock_h = 6.5 + step as f32 * 0.66;
            let is_car = step % 4 == 0;
            let sc = ParkScenario::roll(&mut game, is_car);
            let delay = next_arrival_delay(&mut game, is_car);
            let pat = roll_patience(&mut game, sc, is_car);
            let shop = shopping_duration(&mut game, sc, is_car);
            assert!(delay > 0.0 && pat >= 28.0 && shop >= 7.0);
            if game.clock_h < 10.5 && !is_car {
                morning_samples.push(delay);
            } else if (16.5..20.5).contains(&game.clock_h) && !is_car {
                rush_samples.push(delay);
            }
            if sc != ParkScenario::SelfParkStubborn {
                let (p_in, _) =
                    game.record_parking_scenario(Interact::ParkVehicle, is_car, sc, false);
                total_paid += p_in;
                let (p_out, _) =
                    game.record_parking_scenario(Interact::HelpExitVehicle, is_car, sc, p_in > 0);
                total_paid += p_out;
            } else {
                let (p_out, _) =
                    game.record_parking_scenario(Interact::HelpExitVehicle, is_car, sc, false);
                total_paid += p_out;
            }
            // Sebelum jam 22:00 tidak pernah dipaksa pulang ke kos untuk gajian!
            if game.clock_h < 22.0 && !game.extra_paid {
                assert!(game.current_objective().title.contains("Kopdus"));
            }
        }
        assert_eq!(game.run.uang, start_uang + total_paid);
        assert!(game.parked_today >= 20);
        // Akhiri hari dengan tidur di kos -> murni tunai tanpa setoran & tanpa upah tambahan
        let uang_before_sleep = game.run.uang;
        assert_eq!(game.setoran(), 0);
        game.try_sleep();
        assert_eq!(game.run.day, 1);
        assert!(game.run.uang < uang_before_sleep); // hanya dipotong biaya hidup harian!
        assert!(!game.day_summary.contains("setoran"));
    }

    #[test]
    fn resume_restores_progress_and_unanswered_event() {
        let mut game = session();
        game.run.uang = 1_000_000;
        for item in 0..4 {
            assert!(game.buy_upgrade(item));
        }
        game.angkot_fuel = 42.0;
        game.amb_pos = Vec2::new(21.0, 2.0);
        game.amb_has_patient = true;
        game.chat_selected_listing();
        game.active_event = Some(game.content.events()[0].clone());
        game.phase = GamePhase::Event;
        game.persist_save();
        let mut loaded = session();
        loaded.storage = game.storage.clone();
        loaded.continue_saved_run();
        assert_eq!(loaded.phase, GamePhase::Event);
        assert_eq!(
            loaded.active_event.as_ref().unwrap().id,
            game.content.events()[0].id
        );
        assert_eq!(loaded.run, game.run);
        assert_eq!(loaded.rng, game.rng);
        assert_eq!(loaded.inbox[0].text, game.inbox[0].text);
        assert_eq!(loaded.angkot_fuel, 42.0);
        assert_eq!(loaded.amb_pos, game.amb_pos);
        assert!(loaded.amb_has_patient);
        assert!(loaded.has_shoes && loaded.has_fan && loaded.has_vest && loaded.has_laptop);
        loaded.choose_event_option(99);
        assert_eq!(loaded.phase, GamePhase::Event);
        loaded.choose_event_option(0);
        loaded.continue_saved_run();
        assert!(loaded.active_event.is_none());
    }

    #[test]
    fn three_independent_slots_and_overwrite_confirmation() {
        let mut game = session();
        game.run.uang = 123;
        game.persist_save();
        for slot in 1..=2 {
            game.next_slot();
            assert!(!game.has_saved_run);
            game.request_new_run();
            assert_eq!(game.save_slot, slot);
            game.run.uang = i64::from(slot);
            game.persist_save();
        }
        game.next_slot();
        game.request_new_run();
        assert!(game.confirm_overwrite);
        game.continue_saved_run();
        assert_eq!(game.run.uang, 123);
        for slot in 1..=2 {
            game.next_slot();
            game.continue_saved_run();
            assert_eq!(game.run.uang, slot);
        }
        game.request_new_run();
        game.request_new_run();
        assert!(!game.confirm_overwrite);
        assert_eq!(game.run.uang, game.content.backgrounds()[0].uang);
    }

    #[test]
    fn debug_session_never_replaces_real_save() {
        let mut game = session();
        let original = game.run.clone();
        game.debug_mode = true;
        game.take_pinjol();
        game.persist_save();
        game.continue_saved_run();
        assert_eq!(game.run, original);
    }

    #[test]
    fn new_run_resets_equipment_vehicles_and_inbox() {
        let mut game = session();
        game.has_fan = true;
        game.driving_ambulans = true;
        game.amb_calls_done = 2;
        game.angkot_fuel = 4.0;
        game.chat_selected_listing();
        game.start_new_run();
        assert!(!game.has_fan && !game.driving_ambulans);
        assert_eq!(game.amb_calls_done, 0);
        assert_eq!(game.angkot_fuel, 100.0);
        assert_eq!(game.inbox.len(), initial_inbox().len());
    }

    #[test]
    fn investigations_and_reports_stay_with_the_right_flyer() {
        let mut game = session();
        game.listings[0].scam = Some(ScamPattern::BayarAdminDulu);
        game.listings[0].visible_hint = None;
        game.chat_selected_listing();
        assert_eq!(
            game.listings[0].visible_hint.as_deref(),
            Some(ScamPattern::BayarAdminDulu.red_flag_hint())
        );
        game.check_address_selected_listing();
        let checked = game.clock_h;
        game.continue_saved_run();
        assert_eq!(game.clock_h, checked);
        assert!(game.listings[0].visible_hint.is_some());
        game.check_address_selected_listing();
        assert_eq!(game.clock_h, checked);
        for _ in 0..2 {
            assert!(game.try_refresh_listings());
            assert!(game.board_chat_reply.is_empty());
            let before = game.clock_h;
            game.check_address_selected_listing();
            assert!(game.clock_h > before);
        }
        game.listings.truncate(1);
        game.listings[0].scam = Some(ScamPattern::LokasiKabur);
        let before = game.run.uang;
        assert!(game.report_selected_listing());
        game.continue_saved_run();
        game.open_board();
        assert_eq!(game.run.uang, before + 25_000);
        assert!(game.listings.is_empty());
        assert!(!game.try_refresh_listings());
    }

    #[test]
    fn settings_roundtrip_and_clamp() {
        use il_platform::MemoryStorage;
        let mut st = MemoryStorage::default();
        let cfg = GameSettings {
            bgm_volume: 1.5,
            sfx_volume: -0.3,
            muted: true,
            mouse_sens: 3.0,
            fullscreen: true,
        };
        let mut clamped = cfg.clone();
        clamped.clamp_all();
        clamped.save(&mut st, false);
        let loaded = GameSettings::load(&st);
        assert_eq!(loaded.bgm_volume, 1.0);
        assert_eq!(loaded.sfx_volume, 0.0);
        assert!(loaded.muted);
        assert_eq!(loaded.mouse_sens, 2.0);
        assert!(loaded.fullscreen);
    }

    #[test]
    fn gacha_resets_previous_job_and_uses_lht_ambulance() {
        let mut game = session();
        game.start_new_run();
        game.parked_today = 2;
        game.angkot_stops_today = 2;
        game.amb_calls_done = 1;
        game.amb_has_patient = true;
        game.amb_patient_phase = 2;
        // Pilih kartu Relawan Ambulans Malam (index 4)
        game.roulette_target = 4;
        game.apply_fate_and_start();
        assert_eq!(game.run.job_id, "supir_ambulans");
        assert_eq!(game.parked_today, 0);
        assert_eq!(game.angkot_stops_today, 0);
        assert_eq!(game.amb_calls_done, 0);
        assert!(!game.amb_has_patient);
        assert_eq!(game.amb_patient_phase, 0);
        assert_eq!(game.active_district, DistrictId::ArteriMedikaJaya);
        // Ambulans di sisi Utara menghadap Timur (+X) = LHT Indonesia (tidak lawan arah!)
        assert!(game.amb_pos.y < 0.0);
        assert!(crate::motion::direction(game.amb_yaw).x > 0.9);
        // Rotasi panggilan pasien setelah pengantaran
        let first_call = game.amb_call_pos;
        game.complete_ambulans_delivery();
        assert_ne!(game.amb_call_pos, first_call);
        // Seluruh halte angkot bebas dari tiang listrik (-24.0, -5.5)
        for (stop, _) in crate::district::ANGKOT_STOPS {
            assert!(stop.distance(Vec2::new(-24.0, -5.5)) > 3.5);
        }
    }

    #[test]
    fn districts_roundtrip_and_map_jobs() {
        let mut game = session();
        game.start_new_run();
        game.travel_to_district(DistrictId::SimpangKemakmuran, true);
        assert_eq!(game.active_district, DistrictId::SimpangKemakmuran);
        assert_eq!(
            GameSession::job_district("supir_ambulans", 0),
            DistrictId::ArteriMedikaJaya
        );
        assert_eq!(
            GameSession::job_district("supir_angkot", 0),
            DistrictId::SimpangKemakmuran
        );
        let mut reloaded = GameSession::with_storage(game.storage.clone(), false);
        reloaded.save_slot = game.save_slot;
        reloaded.continue_saved_run();
        assert_eq!(reloaded.active_district, DistrictId::SimpangKemakmuran);
        assert_eq!(ALL_DISTRICTS.len(), 4);
    }

    #[test]
    fn driving_is_job_specific_and_boarding_pays_once_after_a_full_stop() {
        use crate::ambulance::advance;
        use crate::sfx::SfxQueue;
        let mut game = session();
        let mut sounds = SfxQueue::default();
        game.player_pos = game.amb_pos;
        assert!(!game.can_enter_ambulance());
        game.run.job_id = "supir_angkot".into();
        game.player_pos = game.angkot_pos;
        assert!(game.can_enter_angkot());
        game.driving_angkot = true;
        let before = game.run.uang;
        for stop in 1..=3 {
            let previous = game.run.uang;
            let goal = game.transport_goal();
            game.angkot_yaw = goal.y.signum() * std::f32::consts::FRAC_PI_2;
            game.angkot_pos = goal;
            game.angkot_speed = 2.;
            advance(&mut game, 0.1, &mut sounds, 1., 1., 1.);
            assert!(!game.transferring());
            game.angkot_speed = 0.;
            advance(&mut game, 0.1, &mut sounds, 1., 1., 1.);
            assert!(game.transferring());
            assert_eq!(game.run.uang, previous);
            let mut input = ButtonInput::default();
            input.press(KeyCode::KeyW);
            assert_eq!(crate::transit::controls(&game, &input, 0.1), (0., 0.));
            advance(&mut game, 1., &mut sounds, 1., 1., 1.);
            assert_eq!(game.angkot_stops_today, stop);
        }
        assert_eq!(game.run.uang - before, 19_500);
        assert_eq!(game.setoran(), 25_000);
        assert_eq!(
            game.transport_goal(),
            crate::transit::berth(HOME_INTERACT_POS)
        );
        game.angkot_pos = game.transport_goal();
        advance(&mut game, 2., &mut sounds, 1., 1., 1.);
        assert_eq!(game.angkot_stops_today, 3);
        game.try_sleep();
        assert_eq!(game.angkot_target_stop, 1);
        assert_eq!(game.angkot_pos, ANGKOT_BAY_POS);
        assert_eq!(game.angkot_passengers, 0);
    }

    #[test]
    fn patient_resumes_in_transit_and_next_call_waits_until_tomorrow() {
        use crate::ambulance::advance;
        use crate::sfx::SfxQueue;
        let mut game = session();
        let mut sounds = SfxQueue::default();
        game.run.job_id = "supir_ambulans".into();
        game.driving_ambulans = true;
        game.amb_call_idx = 2;
        game.amb_call_pos = AMB_CALLS[2].0;
        game.amb_pos = game.transport_goal();
        game.player_pos = game.amb_pos;
        game.amb_speed = 4.;
        advance(&mut game, 0.1, &mut sounds, 1., 1., 1.);
        assert_eq!(game.amb_patient_phase, 0);
        game.amb_speed = 0.;
        advance(&mut game, 0.1, &mut sounds, 1., 1., 1.);
        assert!(game.transferring());
        let district = game.active_district;
        let count = game.listings.len();
        game.apply_to_listing(0);
        assert_eq!(game.listings.len(), count);
        assert!(game.board_notice.contains("turun"));
        game.travel_to_district(DistrictId::SimpangKemakmuran, true);
        assert!(game.driving_ambulans);
        assert_eq!(game.active_district, district);
        advance(&mut game, 1., &mut sounds, 1., 1., 1.);
        game.continue_saved_run();
        assert_eq!(game.amb_patient_phase, 2);
        assert_eq!(game.transport_goal(), AMB_BAY_POS);
        assert_eq!(game.amb_call_idx, 2);
        let before = game.run.uang;
        game.amb_pos = AMB_BAY_POS;
        advance(&mut game, 0.1, &mut sounds, 1., 1., 1.);
        assert!(game.transferring());
        advance(&mut game, 1., &mut sounds, 1., 1., 1.);
        assert_eq!(game.run.uang - before, 50_000);
        assert_eq!(game.amb_call_pos, AMB_CALLS[3].0);
        assert_eq!(game.amb_calls_done, 1);
        game.try_sleep();
        assert!(!game.amb_has_patient && !game.driving_ambulans);
        assert_eq!(game.amb_calls_done, 0);
        assert_eq!(game.amb_call_pos, AMB_CALLS[3].0);
    }

    #[test]
    fn keyboard_transport_shifts_reach_home_in_live_traffic() {
        use crate::anims::{AnimClip, CharAnimState};
        use crate::motion::{Body, Contacts, collect_contacts};
        use crate::world_view::*;
        use bevy::input::mouse::{MouseMotion, MouseWheel};
        for card in [2, 4] {
            let mut game = session();
            game.debug_mode = true;
            game.roulette_target = card;
            game.apply_fate_and_start();
            let mut app = App::new();
            let mut clock = Time::<()>::default();
            clock.advance_by(std::time::Duration::from_secs_f32(0.05));
            app.insert_resource(clock)
                .insert_resource(game)
                .init_resource::<ButtonInput<KeyCode>>()
                .add_message::<MouseMotion>()
                .add_message::<MouseWheel>()
                .init_resource::<crate::sfx::SfxQueue>()
                .init_resource::<Contacts>()
                .init_resource::<crate::sfx::SpatialAudioState>()
                .init_resource::<crate::sfx::SpatialSfxQueue>()
                .init_resource::<crate::world_view::EatingSeq>()
                .init_resource::<WorldColliders>()
                .add_systems(
                    Update,
                    (
                        crate::district_theme::sync_district_themes,
                        collect_contacts,
                        move_player_angkot_and_camera,
                        update_world_life,
                        crate::ambulance::update_ambulance_and_pax,
                    )
                        .chain(),
                );
            let world = app.world_mut();
            world.spawn((
                Player,
                Transform::default(),
                Visibility::Visible,
                CharAnimState::new("man_casual", AnimClip::Idle),
                NearbyInteract(None),
            ));
            world.spawn((
                PlayerAngkot,
                Body::Angkot,
                Transform::default(),
                Visibility::Visible,
            ));
            world.spawn((
                PlayerAmbulans,
                Body::Ambulance,
                Transform::default(),
                Visibility::Visible,
            ));
            world.spawn((
                Camera3d::default(),
                Transform::default(),
                FollowCamera::default(),
            ));
            for (slot, (x, z, speed)) in TRAFFIC_STARTS.into_iter().enumerate() {
                world.spawn((
                    Body::Van,
                    Body::Van.pose(
                        Vec2::new(x, z),
                        -speed.signum() * std::f32::consts::FRAC_PI_2,
                    ),
                    AmbientTraffic {
                        z_lane: z,
                        velocity: speed,
                        speed,
                        min_x: -204.,
                        max_x: 204.,
                        horn_cd: 0.0,
                        is_minibus: false,
                        red_runner: false,
                        pulled_over: false,
                    },
                    DistrictTraffic { slot },
                    DistrictHidden(false),
                    Visibility::Visible,
                ));
            }
            for frame in 0..2400 {
                let game = app.world().resource::<GameSession>();
                let goal = game.transport_goal();
                let braking = game.player_pos.distance(goal) < 1.5;
                let exit = braking
                    && game.shift_work_fraction() >= 1.
                    && game.amb_speed.abs().max(game.angkot_speed.abs()) < 0.1;
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.reset_all();
                if frame == 0 || exit {
                    keys.press(KeyCode::KeyF);
                } else if braking {
                    keys.press(KeyCode::Space);
                } else {
                    keys.press(KeyCode::KeyR);
                    keys.press(KeyCode::KeyW);
                }
                app.update();
                if exit {
                    break;
                }
            }
            let game = app.world().resource::<GameSession>();
            assert!(
                game.shift_work_fraction() >= 1.
                    && !game.driving_angkot
                    && !game.driving_ambulans
                    && game.player_pos.distance(HOME_INTERACT_POS) < 6.,
                "card {card}, position {:?}, target {:?}, {}",
                game.player_pos,
                game.transport_goal(),
                game.toast
            );
        }
    }

    #[test]
    fn opposite_pedestrians_pass_the_gantry_in_every_district() {
        use crate::anims::{AnimClip, CharAnimState};
        use crate::motion::{Body, Contacts, collect_contacts};
        use crate::world_view::*;
        for district in ALL_DISTRICTS {
            let mut game = session();
            game.phase = GamePhase::Playing;
            game.active_district = district;
            game.player_pos = PLAYER_SPAWN_POS;
            let mut app = App::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(0.04));
            app.insert_resource(game)
                .insert_resource(time)
                .init_resource::<Contacts>()
                .init_resource::<crate::sfx::SpatialAudioState>()
                .init_resource::<crate::sfx::SpatialSfxQueue>()
                .init_resource::<crate::world_view::EatingSeq>()
                .init_resource::<WorldColliders>()
                .add_systems(
                    Update,
                    (
                        crate::district_theme::sync_district_themes,
                        collect_contacts,
                        update_world_life,
                    )
                        .chain(),
                );
            app.world_mut().spawn(Player);
            let walkers = [(32., 6.1, 1.), (46., 7., -1.)].map(|(x, z, dir)| {
                app.world_mut()
                    .spawn((
                        Body::Person,
                        Transform::from_xyz(x, 0.12, z),
                        CharAnimState::new("man_worker", AnimClip::Walk),
                        SidewalkNpc {
                            detour: default(),
                            z_walk: z,
                            velocity: Vec2::X * dir * 1.4,
                            blocked_time: 0.,
                            stroll_timer: 30.,
                            routine: crate::world_view::Routine::new(1),
                            pause: 0.,
                            speed: 1.4,
                            dir,
                            min_x: -50.,
                            max_x: 50.,
                        },
                    ))
                    .id()
            });
            for _ in 0..350 {
                app.update();
                let world = app.world();
                for id in walkers {
                    let p = world.get::<Transform>(id).unwrap().translation.xz();
                    assert!(
                        world.resource::<Contacts>().clear(
                            id,
                            Body::Person,
                            p,
                            0.,
                            &world.resource::<WorldColliders>().boxes
                        ),
                        "{district:?} overlap at {p:?}"
                    );
                }
            }
            for (id, dir) in walkers.into_iter().zip([1., -1.]) {
                let x = app.world().get::<Transform>(id).unwrap().translation.x;
                assert!((x - 39.) * dir > 3., "{district:?} stuck at {x}");
            }
        }
    }

    #[test]
    fn extra_work_is_optional_persistent_and_once_per_day() {
        let mut game = session();
        game.run.job_id = "tukang_parkir".into();
        game.toggle_extra();
        assert!(!game.extra_route);
        game.parked_today = 3;
        game.toggle_extra();
        assert!(!game.finish_extra());
        game.continue_saved_run();
        assert!(game.extra_route);
        let target = crate::local::stop(game.active_district).counter();
        assert_eq!(game.current_objective().target_pos, Some(target));
        game.player_pos = target;
        let before = (game.clock_h, game.run.uang);
        assert!(game.finish_extra());
        assert_eq!(game.clock_h, before.0 + 0.25);
        game.continue_saved_run();
        assert_eq!(game.run.uang, before.1 + 12_000);
        game.clock_h = 19.0;
        assert_eq!(game.current_objective().target_pos, Some(HOME_INTERACT_POS));
        assert!(!game.finish_extra());
        game.travel_to_district(DistrictId::ArteriMedikaJaya, true);
        game.player_pos = crate::local::stop(game.active_district).counter();
        assert!(!game.finish_extra());
        game.try_sleep();
        assert!(!game.extra_paid && !game.extra_route);
        game.parked_today = 3;
        game.clock_h = 23.75;
        assert!(!game.can_do_extra());
    }

    #[test]
    fn mining_needs_the_job_and_time_for_a_whole_shift() {
        let mut game = session();
        let before = game.run.uang;
        game.do_tambang_shift();
        assert_eq!(game.run.uang, before);
        game.run.job_id = "mandor_tambang".into();
        game.board_seen = true;
        assert!(game.current_objective().title.contains("Tambang"));
        game.do_tambang_shift();
        assert_eq!(game.run.uang, before + 60_000);
        assert_eq!(game.shift_work_fraction(), 1.0);
        game.clock_h = 23.75;
        game.do_tambang_shift();
        assert_eq!(game.clock_h, 23.75);
        assert_eq!(game.run.uang, before + 60_000);
    }

    #[test]
    fn progression_housing_vehicle_outfit_achievements_and_save_reload() {
        let mut game = session();
        game.debug_mode = false;
        game.run.job_id = "tukang_parkir".into();
        game.run.uang = 3_000_000;
        game.run.utang = 0;

        // Beli baju baru -> memicu achievement new_outfit (+40rb) & pending_outfit
        assert!(game.buy_or_wear_outfit(1));
        assert_eq!(game.pending_outfit, Some(1));
        assert_eq!(game.active_outfit, 1);
        assert!(game.has_achievement("new_outfit"));
        assert!(game.has_achievement("cash_1m"));
        assert!(game.has_achievement("debt_free_2m"));
        assert_eq!(game.unclaimed_achievement_count(), 3);
        let pre_claim = game.run.uang;
        assert!(game.claim_achievement("new_outfit"));
        assert_eq!(game.run.uang, pre_claim + 40_000);
        assert!(!game.claim_achievement("new_outfit"));
        assert_eq!(game.unclaimed_achievement_count(), 2);

        // Upgrade hunian -> Kos AC (+200rb reward saat diklaim)
        assert!(game.buy_housing(1));
        assert_eq!(game.housing_tier, 1);
        assert!(game.has_achievement("upgrade_home"));

        // Beli kendaraan -> Motor Bebek Bekas (+150rb reward saat diklaim)
        assert!(game.buy_vehicle(1));
        assert_eq!(game.vehicle_tier, 1);
        assert!(game.vehicle_info().speed_mult > 1.2);
        assert!(game.has_achievement("first_vehicle"));

        // Karier ladder menunjukkan syarat & unlock Supir Angkot
        let ladder = game.career_ladder();
        assert!(ladder.len() == 6);
        assert!(
            ladder
                .iter()
                .any(|s| s.job_id == "bos_tambang" && !s.unlocked)
        );
        assert!(
            ladder
                .iter()
                .any(|s| s.job_id == "tukang_parkir" && s.is_current)
        );

        // Pastikan total_parked_all & klaim persist lewat LocalFsStorage
        game.record_parking_cash_vehicle(Interact::ParkVehicle, false);
        assert!(game.total_parked_all >= 1);
        assert!(game.has_achievement("first_park"));

        let uang_before = game.run.uang;
        let ach_len = game.achievements.len();
        let claimed_len = game.claimed_achievements.len();
        game.persist_save();
        game.housing_tier = 0;
        game.vehicle_tier = 0;
        game.outfit_mask = 1;
        game.achievements.clear();
        game.claimed_achievements.clear();
        game.total_parked_all = 0;
        game.continue_saved_run();

        assert_eq!(game.housing_tier, 1);
        assert_eq!(game.vehicle_tier, 1);
        assert_eq!(game.outfit_mask & (1 << 1), 1 << 1);
        assert_eq!(game.total_parked_all, 1);
        assert_eq!(game.achievements.len(), ach_len);
        assert_eq!(game.claimed_achievements.len(), claimed_len);
        assert!(game.has_claimed_achievement("new_outfit"));
        assert_eq!(game.run.uang, uang_before);
    }
}
