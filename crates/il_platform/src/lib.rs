//! Abstraksi layanan platform (`Storage`, `Ads`, `Purchases`, `Achievements`)
//! dan koleksi meta-progres `BukuNasib` (FR-071, FR-080, ADR R-6).

use il_core::loker::Listing;
use il_core::save::{SaveEnvelope, SaveError, load_from_json, save_envelope, save_to_json};
use il_core::{Rng, RunState};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

pub trait Storage: Send + Sync {
    fn read_string(&self, key: &str) -> Result<Option<String>, String>;
    fn write_string(&mut self, key: &str, value: &str) -> Result<(), String>;
}

pub trait AdsAdapter: Send + Sync {
    /// Iklan *rewarded* selalu opsional atas pilihan pemain (tanpa popup/interstitial).
    fn rewarded_available(&self) -> bool;
    fn show_rewarded(&mut self, placement: &str) -> Result<bool, String>;
}

pub trait PurchasesAdapter: Send + Sync {
    fn buy_item(&mut self, sku: &str) -> Result<bool, String>;
    fn restore_purchases(&mut self) -> Result<Vec<String>, String>;
}

pub trait AchievementsAdapter: Send + Sync {
    fn unlock(&mut self, id: &str);
}

/// Penyimpanan berbasis memori (dipakai unit test & mode demo tanpa disk).
#[derive(Clone, Debug, Default)]
pub struct MemoryStorage {
    data: BTreeMap<String, String>,
}

impl Storage for MemoryStorage {
    fn read_string(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.data.get(key).cloned())
    }

    fn write_string(&mut self, key: &str, value: &str) -> Result<(), String> {
        self.data.insert(key.to_string(), value.to_string());
        Ok(())
    }
}

/// Penyimpanan file lokal JSON untuk Desktop (dan dev/smoke test).
#[derive(Clone, Debug)]
pub struct LocalFsStorage {
    dir: PathBuf,
}

impl LocalFsStorage {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn default_game_dir() -> Self {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        Self::new(base.join("InfoLoker").join("saves"))
    }

    fn path_for(&self, key: &str) -> PathBuf {
        let safe: String = key
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.dir.join(format!("{safe}.json"))
    }
}

impl Storage for LocalFsStorage {
    fn read_string(&self, key: &str) -> Result<Option<String>, String> {
        let p = self.path_for(key);
        if !p.exists() {
            return Ok(None);
        }
        fs::read_to_string(&p)
            .map(Some)
            .map_err(|e| format!("gagal baca save {}: {e}", p.display()))
    }

    fn write_string(&mut self, key: &str, value: &str) -> Result<(), String> {
        fs::create_dir_all(&self.dir)
            .map_err(|e| format!("gagal buat folder save {}: {e}", self.dir.display()))?;
        let p = self.path_for(key);
        // Ganti slot hanya setelah seluruh isi baru berhasil ditulis.
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, value)
            .and_then(|_| fs::rename(&tmp, &p))
            .map_err(|e| format!("gagal tulis save {}: {e}", p.display()))
    }
}

/// Adapter stub untuk desktop/web MVP (iklan tidak aktif, tanpa popup).
#[derive(Default)]
pub struct NoopAds;
impl AdsAdapter for NoopAds {
    fn rewarded_available(&self) -> bool {
        false
    }
    fn show_rewarded(&mut self, _placement: &str) -> Result<bool, String> {
        Ok(false)
    }
}

#[derive(Default)]
pub struct NoopPurchases;
impl PurchasesAdapter for NoopPurchases {
    fn buy_item(&mut self, _sku: &str) -> Result<bool, String> {
        Ok(false)
    }
    fn restore_purchases(&mut self) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }
}

#[derive(Default)]
pub struct NoopAchievements;
impl AchievementsAdapter for NoopAchievements {
    fn unlock(&mut self, _id: &str) {}
}

pub const SAVE_SLOT_PREFIX: &str = "slot_";
pub const WORLD_SLOT_PREFIX: &str = "world_";
pub const BUKU_NASIB_KEY: &str = "buku_nasib";

/// Snapshot state dunia tengah hari agar lanjut save tetap konsisten (v0.8).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub player_x: f32,
    pub player_z: f32,
    pub player_yaw: f32,
    pub clock_h: f32,
    pub worked_today: bool,
    pub board_seen: bool,
    pub board_refreshes_left: u8,
    pub parked_today: u32,
    pub angkot_stops_today: u32,
    pub shift_cash_earned: i64,
    pub angkot_x: f32,
    pub angkot_z: f32,
    pub angkot_yaw: f32,
    pub angkot_passengers: u32,
    pub angkot_target_stop: usize,
    pub listings: Vec<Listing>,
    #[serde(default)]
    pub progress: Option<SessionProgress>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMsg {
    pub sender: String,
    pub role: String,
    pub text: String,
    pub time: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionProgress {
    pub rng: Rng,
    pub active_event_id: Option<String>,
    pub day_summary: String,
    pub board_selected: usize,
    pub chatted_ids: Vec<u64>,
    pub checked_addr_ids: Vec<u64>,
    pub inbox: Vec<ChatMsg>,
    pub has_shoes: bool,
    pub has_fan: bool,
    pub has_vest: bool,
    pub has_laptop: bool,
    pub park_complaints: i64,
    pub park_tips: i64,
    pub driving_angkot: bool,
    pub angkot_fuel: f32,
    pub driving_ambulans: bool,
    pub amb_pos: [f32; 2],
    pub amb_yaw: f32,
    pub amb_siren: bool,
    pub amb_has_patient: bool,
    pub amb_call_pos: [f32; 2],
    pub amb_calls_done: u32,
    pub tambang_shifts_today: u32,
    #[serde(default)]
    pub extra_route: bool,
    #[serde(default)]
    pub extra_paid: bool,
    #[serde(default)]
    pub housing_tier: u8,
    #[serde(default)]
    pub vehicle_tier: u8,
    #[serde(default)]
    pub outfit_mask: u8,
    #[serde(default)]
    pub wardrobe: Wardrobe,
    #[serde(default)]
    pub achievements: Vec<String>,
    #[serde(default)]
    pub claimed_achievements: Vec<String>,
    #[serde(default)]
    pub total_parked_all: u32,
    #[serde(default)]
    pub total_angkot_stops_all: u32,
}

/// Stored with the same atomic write as the career balance.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Wardrobe {
    pub appearance: String,
    pub owned: Vec<String>,
    pub active_set: Option<usize>,
}

/// Satu penulisan untuk saldo, inventaris, dan dunia. Format lama tetap dapat dibaca.
pub fn save_session(
    storage: &mut dyn Storage,
    slot: u8,
    state: &RunState,
    world: &WorldSnapshot,
) -> Result<(), SaveError> {
    #[derive(Serialize)]
    struct Session<'a> {
        #[serde(flatten)]
        run: SaveEnvelope,
        world: &'a WorldSnapshot,
    }
    let raw = serde_json::to_string(&Session {
        run: save_envelope(state)?,
        world,
    })
    .map_err(|e| SaveError::Serialization(e.to_string()))?;
    storage
        .write_string(&format!("{SAVE_SLOT_PREFIX}{slot}"), &raw)
        .map_err(SaveError::Serialization)
}

pub fn load_session(
    storage: &dyn Storage,
    slot: u8,
) -> Result<Option<(RunState, Option<WorldSnapshot>)>, SaveError> {
    #[derive(Deserialize)]
    struct Session {
        world: Option<WorldSnapshot>,
    }
    let Some(raw) = storage
        .read_string(&format!("{SAVE_SLOT_PREFIX}{slot}"))
        .map_err(SaveError::Serialization)?
    else {
        return Ok(None);
    };
    let state = load_from_json(&raw)?;
    let session: Session =
        serde_json::from_str(&raw).map_err(|e| SaveError::Serialization(e.to_string()))?;
    let world = match session.world {
        Some(world) => Some(world),
        None => load_world(storage, slot).map_err(SaveError::Serialization)?,
    };
    Ok(Some((state, world)))
}

pub fn save_world(storage: &mut dyn Storage, slot: u8, snap: &WorldSnapshot) -> Result<(), String> {
    let raw = serde_json::to_string(snap).map_err(|e| e.to_string())?;
    storage.write_string(&format!("{WORLD_SLOT_PREFIX}{slot}"), &raw)
}

pub fn load_world(storage: &dyn Storage, slot: u8) -> Result<Option<WorldSnapshot>, String> {
    let raw = storage.read_string(&format!("{WORLD_SLOT_PREFIX}{slot}"))?;
    match raw {
        Some(s) => serde_json::from_str(&s)
            .map(Some)
            .map_err(|e| e.to_string()),
        None => Ok(None),
    }
}

pub fn save_run(storage: &mut dyn Storage, slot: u8, state: &RunState) -> Result<(), SaveError> {
    let raw = save_to_json(state)?;
    storage
        .write_string(&format!("{SAVE_SLOT_PREFIX}{slot}"), &raw)
        .map_err(SaveError::Serialization)
}

pub fn load_run(storage: &dyn Storage, slot: u8) -> Result<Option<RunState>, SaveError> {
    let raw = storage
        .read_string(&format!("{SAVE_SLOT_PREFIX}{slot}"))
        .map_err(SaveError::Serialization)?;
    match raw {
        Some(s) => load_from_json(&s).map(Some),
        None => Ok(None),
    }
}

/// Koleksi ending yang pernah ditemukan pemain lintas run (FR-071).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BukuNasib {
    pub unlocked_endings: BTreeSet<String>,
    pub total_runs: u32,
}

impl BukuNasib {
    pub fn record_ending(&mut self, ending_id: &str) {
        self.total_runs = self.total_runs.saturating_add(1);
        self.unlocked_endings.insert(ending_id.to_string());
    }

    pub fn load(storage: &dyn Storage) -> Self {
        storage
            .read_string(BUKU_NASIB_KEY)
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, storage: &mut dyn Storage) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        storage.write_string(BUKU_NASIB_KEY, &json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use il_core::Background;

    #[test]
    fn memory_storage_save_load_and_buku_nasib() {
        let mut store = MemoryStorage::default();
        let bg = Background {
            id: "bg".into(),
            nama: "Perantau".into(),
            uang: 300_000,
            utang: 0,
            skills: vec![],
            ijazah: false,
            nama_baik: 50,
            relasi: 10,
            nurani: 10,
        };
        let state = RunState::new(&bg, "tukang_parkir".into());
        save_run(&mut store, 0, &state).unwrap();
        let loaded = load_run(&store, 0).unwrap().unwrap();
        assert_eq!(state, loaded);

        let mut buku = BukuNasib::load(&store);
        assert_eq!(buku.total_runs, 0);
        buku.record_ending("pahlawan_ambulans");
        buku.record_ending("terlilit_pinjol");
        buku.save(&mut store).unwrap();

        let reloaded = BukuNasib::load(&store);
        assert_eq!(reloaded.total_runs, 2);
        assert!(reloaded.unlocked_endings.contains("pahlawan_ambulans"));
    }
}
