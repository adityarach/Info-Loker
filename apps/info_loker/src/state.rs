//! State permainan utama INFO LOKER (v0.7 Clean-Slate Rebuild).
//!
//! Gameplay kerja **GTA / RPG nyata** di distrik terkurasi Kota Gemah Ripah:
//! - **Tukang Parkir**: kendaraan datang masuk ke Lahan Parkir Pasar -> tekan `[E]` (animasi `Wave` + peluit)
//!   -> dapat uang parkir langsung + tip saat bantu keluar!
//! - **Supir Angkot**: naik angkot biru (`[F]`) -> nyetir langsung dengan `WASD` -> berhenti di halte
//!   untuk jemput penumpang NPC -> antar ke tujuan untuk ongkos!
//! - **Papan Info Loker 3D**: kamera zoom mendekat ke papan kayu nyata, baca peluang/syarat/risiko.

use crate::district::{
    ANGKOT_BAY_POS, BOARD_POS, HOME_INTERACT_POS, KLINIK_POS, PARKING_DUTY_POS, PLAYER_SPAWN_POS,
    TAMBANG_POS,
};
use bevy::prelude::*;
use il_content::load_vertical_slice;
use il_core::ending::evaluate_ending;
use il_core::loker::{ApplyOutcome, Listing, ScamPattern, apply_listing, generate_listings};
use il_core::sim::Sim;
use il_core::{Content, Event, Rng, RunState, Skill, StatKey};
use il_platform::{
    BukuNasib, LocalFsStorage, WorldSnapshot, load_run, load_world, save_run, save_world,
};

pub const WORK_START_H: f32 = 7.0;
pub const REAL_SECONDS_PER_GAME_HOUR: f32 = 90.0;

pub struct ObjectiveInfo {
    pub title: String,
    pub hint: String,
    pub target_pos: Option<Vec2>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GamePhase {
    #[default]
    Menu,
    Playing,
    Help,
    Phone,
    Board,
    Map,
    Event,
    BukuNasib,
    Credits,
    Ending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PhoneTab {
    #[default]
    Status,
    Inbox,
    Pinjol,
    Toko,
}

#[derive(Clone, Debug)]
pub struct ChatMsg {
    pub sender: String,
    pub role: String,
    pub text: String,
    pub time: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interact {
    Board,
    Home,
    EnterAngkot,
    EnterAmbulans,
    ParkVehicle,
    HelpExitVehicle,
    StartParkingDuty,
    WarungMeal,
    RefuelStation,
    KlinikCheckIn,
    TambangShift,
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
    pub angkot_quote: String,
    pub parked_today: u32,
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
    pub amb_calls_done: u32,
    pub tambang_shifts_today: u32,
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
    pub debug_mode: bool,
}

impl GameSession {
    pub fn init() -> Self {
        let content = load_vertical_slice().expect("konten vertical slice valid");
        let storage = LocalFsStorage::default_game_dir();
        let buku_nasib = BukuNasib::load(&storage);
        let has_saved_run = load_run(&storage, 0).ok().flatten().is_some();
        let seed = current_seed();
        let sim = Sim::new(&content, seed);
        let run = sim.start_run(&content.backgrounds()[0].id);

        Self {
            phase: GamePhase::Menu,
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
            angkot_quote: String::new(),
            parked_today: 0,
            park_complaints: 0,
            park_tips: 0,
            shift_cash_earned: 0,
            driving_ambulans: false,
            amb_pos: Vec2::new(KLINIK_POS.x, -8.6),
            amb_yaw: std::f32::consts::FRAC_PI_2,
            amb_speed: 0.0,
            amb_siren: false,
            amb_has_patient: false,
            amb_call_pos: Vec2::new(-32.0, 2.5),
            amb_calls_done: 0,
            tambang_shifts_today: 0,
            chatted_ids: Vec::new(),
            checked_addr_ids: Vec::new(),
            board_chat_reply: String::new(),
            phone_tab: PhoneTab::Status,
            inbox: initial_inbox(),
            has_shoes: false,
            has_fan: false,
            has_vest: false,
            has_laptop: false,
            debug_mode: std::env::var("INFO_LOKER_DEBUG").is_ok(),
        }
    }

    pub fn apply_debug_env(&mut self) {
        let Ok(mode) = std::env::var("INFO_LOKER_DEBUG") else {
            return;
        };
        self.start_new_run();
        self.help_seen = true;
        match mode.as_str() {
            "board" => self.open_board(),
            "board_chat" => {
                self.open_board();
                self.chat_selected_listing();
            }
            "phone" => {
                self.phone_tab = PhoneTab::Status;
                self.phase = GamePhase::Phone;
            }
            "phone_inbox" => {
                self.phone_tab = PhoneTab::Inbox;
                self.phase = GamePhase::Phone;
            }
            "phone_toko" => {
                self.phone_tab = PhoneTab::Toko;
                self.phase = GamePhase::Phone;
            }
            "map" => self.phase = GamePhase::Map,
            "help" => self.phase = GamePhase::Help,
            "menu" => self.phase = GamePhase::Menu,
            "parkir" => {
                self.player_pos = Vec2::new(15.2, 9.6);
                self.player_yaw = -2.35;
                self.parked_today = 1;
                self.park_tips = 1_000;
                self.phase = GamePhase::Playing;
            }
            "angkot" => {
                self.driving_angkot = true;
                self.angkot_passengers = 3;
                self.angkot_fuel = 78.0;
                self.angkot_stops_today = 1;
                self.angkot_quote = "\"Kiri di depan papan loker, Bang!\"".into();
                self.player_pos = self.angkot_pos;
                self.phase = GamePhase::Playing;
            }
            "ambulans" => {
                self.run.job_id = "supir_ambulans".into();
                self.driving_ambulans = true;
                self.amb_siren = true;
                self.amb_pos = Vec2::new(26.0, -2.6);
                self.amb_yaw = std::f32::consts::FRAC_PI_2;
                self.player_pos = self.amb_pos;
                self.phase = GamePhase::Playing;
            }
            _ => self.phase = GamePhase::Playing,
        }
    }

    pub fn workplace_for(&self, job_id: &str) -> (Vec2, String) {
        match job_id {
            "tukang_parkir" | "juru_parkir_resmi" => {
                (PARKING_DUTY_POS, "Lahan Parkir Pasar".into())
            }
            "kenek_angkot" | "supir_angkot" | "supir_travel" | "pemilik_rental" => {
                (ANGKOT_BAY_POS, "Pangkalan Angkot Timur".into())
            }
            "supir_ambulans" => (KLINIK_POS + Vec2::new(0.0, 6.0), "Klinik Harapan".into()),
            _ => (TAMBANG_POS + Vec2::new(0.0, -6.0), "Kantor Tambang".into()),
        }
    }

    pub fn current_objective(&self) -> ObjectiveInfo {
        let dist = |p: Vec2| format!(" ({:.0} m)", p.distance(self.player_pos));
        if self.driving_ambulans {
            let target = if self.amb_has_patient {
                KLINIK_POS + Vec2::new(0.0, 6.0)
            } else {
                self.amb_call_pos
            };
            let label = if self.amb_has_patient {
                "Antar pasien ke Klinik Harapan"
            } else {
                "Jemput pasien panggilan darurat"
            };
            return ObjectiveInfo {
                title: format!("{label}{}", dist(target)),
                hint: "[G] Sirene · WASD setir · [F] turun.".into(),
                target_pos: Some(target),
            };
        }
        if self.driving_angkot {
            let (stop_pos, stop_name) = crate::district::ANGKOT_STOPS[self.angkot_target_stop];
            return ObjectiveInfo {
                title: format!("Antar penumpang · {stop_name}{}", dist(stop_pos)),
                hint: format!(
                    "Penumpang: {} orang · BBM {:.0}% · [F] turun.",
                    self.angkot_passengers, self.angkot_fuel
                ),
                target_pos: Some(stop_pos),
            };
        }
        if !self.board_seen && self.run.day == 0 {
            ObjectiveInfo {
                title: "Cari kerja di papan loker".into(),
                hint: format!("Papan Info Loker{}", dist(BOARD_POS)),
                target_pos: Some(BOARD_POS),
            }
        } else if self.is_parking_job() && self.parked_today < 3 {
            ObjectiveInfo {
                title: format!(
                    "Parkir motor {}/3{}",
                    self.parked_today,
                    dist(PARKING_DUTY_POS)
                ),
                hint: "Hampiri motor di Lahan Parkir Pasar lalu tekan [E].".into(),
                target_pos: Some(PARKING_DUTY_POS),
            }
        } else if self.is_angkot_job() && self.angkot_stops_today < 3 {
            ObjectiveInfo {
                title: format!(
                    "Tarik angkot {}/3 halte{}",
                    self.angkot_stops_today,
                    dist(self.angkot_pos)
                ),
                hint: "Tekan [F] di dekat angkot biru lalu berhenti di halte hijau.".into(),
                target_pos: Some(self.angkot_pos),
            }
        } else if self.run.job_id == "supir_ambulans" && !self.worked_today {
            ObjectiveInfo {
                title: format!("Siaga di Klinik Harapan{}", dist(KLINIK_POS)),
                hint: "Misi ambulans penuh menyusul; sementara cukup absen shift di depan Klinik."
                    .into(),
                target_pos: Some(KLINIK_POS + Vec2::new(0.0, 6.0)),
            }
        } else {
            ObjectiveInfo {
                title: format!("Pulang ke Kos{}", dist(HOME_INTERACT_POS)),
                hint: "Tekan [E] di gerbang Kos Putra untuk tidur & cairkan upah shift.".into(),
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

    pub fn shift_work_fraction(&self) -> f32 {
        if self.is_parking_job() {
            (self.parked_today as f32 / 3.0).clamp(0.0, 1.33)
        } else if self.is_angkot_job() {
            (self.angkot_stops_today as f32 / 3.0).clamp(0.0, 1.33)
        } else if self.run.job_id == "supir_ambulans" {
            if self.amb_calls_done > 0 {
                (self.amb_calls_done as f32).clamp(0.0, 1.33)
            } else if self.worked_today {
                1.0
            } else {
                0.0
            }
        } else if self.tambang_shifts_today > 0 || self.worked_today {
            1.0
        } else {
            0.0
        }
    }

    pub fn open_board(&mut self) {
        if self.listings.is_empty() {
            self.refresh_listings();
        }
        self.board_seen = true;
        self.board_notice.clear();
        self.board_chat_reply.clear();
        self.board_selected = self
            .board_selected
            .min(self.listings.len().saturating_sub(1));
        self.phase = GamePhase::Board;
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
        if !self.chatted_ids.contains(&l.id) {
            self.chatted_ids.push(l.id);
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
        self.inbox.insert(
            0,
            ChatMsg {
                sender: rec.into(),
                role: comp.into(),
                text: reply,
                time: self.clock_text().replace(':', "."),
            },
        );
    }

    pub fn check_address_selected_listing(&mut self) {
        let Some(l) = self.listings.get(self.board_selected).cloned() else {
            return;
        };
        if !self.checked_addr_ids.contains(&l.id) {
            self.checked_addr_ids.push(l.id);
            self.clock_h = (self.clock_h + 0.33).min(23.5);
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
        self.listings.remove(self.board_selected);
        self.board_selected = self
            .board_selected
            .min(self.listings.len().saturating_sub(1));
        if l.scam.is_some() {
            self.run.uang += 25_000;
            self.run.gain_skill(Skill::Jeli, 4);
            self.run.stats.add(StatKey::NamaBaik, 4);
            self.board_notice =
                "Laporan valid! Loker palsu dicabut (+Rp 25.000, +4 Jeli, +Nama Baik)!".into();
            self.toast = self.board_notice.clone();
            true
        } else {
            self.run.stats.add(StatKey::NamaBaik, -3);
            self.board_notice = "Itu lowongan asli! Hati-hati salah lapor (-3 Nama Baik).".into();
            self.toast = self.board_notice.clone();
            false
        }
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
            .add(StatKey::Kesehatan, if fancy { 14 } else { 8 });
        self.run
            .stats
            .add(StatKey::Waras, if fancy { 10 } else { 5 });
        self.run.stats.add(StatKey::Relasi, 2);
        self.toast = if fancy {
            "Makan paket komplit Warung Bu Sari (-Rp 20.000, +Sehat +Waras +Relasi).".into()
        } else {
            "Makan nasi bungkus Warung Bu Sari (-Rp 10.000, +Sehat +Waras).".into()
        };
        self.persist_save();
        true
    }

    pub fn refuel_angkot(&mut self) -> bool {
        let cost = 15_000;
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
        self.persist_save();
        true
    }

    pub fn record_parking_complaint(&mut self) {
        self.park_complaints += 5_000;
        self.run.uang = (self.run.uang - 5_000).max(0);
        self.run.stats.add(StatKey::NamaBaik, -2);
        self.toast = "Pelanggan kesal menunggu lama! Komplain -Rp 5.000.".into();
    }

    pub fn complete_ambulans_delivery(&mut self) {
        self.amb_has_patient = false;
        self.amb_calls_done += 1;
        self.worked_today = true;
        self.run.uang += 50_000;
        self.shift_cash_earned += 50_000;
        self.run.stats.add(StatKey::NamaBaik, 4);
        self.toast = "Pasien tiba selamat di Klinik Harapan! Bonus +Rp 50.000!".into();
        self.persist_save();
    }

    pub fn do_tambang_shift(&mut self) {
        self.tambang_shifts_today += 1;
        self.worked_today = true;
        self.clock_h = (self.clock_h + 2.5).min(23.0);
        self.run.uang += 60_000;
        self.shift_cash_earned += 60_000;
        self.run.stats.add(StatKey::Energi, -20);
        self.run.stats.add(StatKey::Waras, -3);
        self.toast = "Shift inspeksi tambang selesai! (+Rp 60.000, +2.5 jam)".into();
        self.persist_save();
    }

    pub fn start_new_run(&mut self) {
        let seed = current_seed();
        let bg =
            &self.content.backgrounds()[self.selected_bg_idx % self.content.backgrounds().len()];
        let sim = Sim::new(&self.content, seed);
        self.run = sim.start_run(&bg.id);
        self.rng = Rng::new(seed.wrapping_add(17));
        self.listings = generate_listings(&self.run, &self.content, &mut self.rng, 4);
        self.board_selected = 0;
        self.board_seen = false;
        self.board_refreshes_left = 2;
        self.board_notice.clear();
        self.active_event = None;
        self.clock_h = WORK_START_H;
        self.worked_today = false;
        self.parked_today = 0;
        self.angkot_stops_today = 0;
        self.shift_cash_earned = 0;
        self.driving_angkot = false;
        self.angkot_pos = ANGKOT_BAY_POS;
        self.angkot_yaw = -std::f32::consts::FRAC_PI_2;
        self.angkot_speed = 0.0;
        self.angkot_passengers = 0;
        self.angkot_target_stop = 1;
        self.day_summary.clear();
        self.player_pos = PLAYER_SPAWN_POS;
        self.player_yaw = -std::f32::consts::FRAC_PI_2;
        self.phase = if self.help_seen {
            GamePhase::Playing
        } else {
            GamePhase::Help
        };
        self.help_seen = true;
        self.toast = format!(
            "Hari 1: {} ({}). Dekati Papan Info Loker [E], Lahan Parkir, atau naik Angkot [F]!",
            self.job_name(),
            bg.nama
        );
        self.persist_save();
    }

    pub fn continue_saved_run(&mut self) {
        match load_run(&self.storage, 0) {
            Ok(Some(loaded)) => {
                self.run = loaded;
                self.active_event = None;
                self.driving_angkot = false;
                if let Ok(Some(snap)) = load_world(&self.storage, 0) {
                    self.player_pos = Vec2::new(snap.player_x, snap.player_z);
                    self.player_yaw = snap.player_yaw;
                    self.clock_h = snap.clock_h;
                    self.worked_today = snap.worked_today;
                    self.board_seen = snap.board_seen;
                    self.board_refreshes_left = snap.board_refreshes_left;
                    self.parked_today = snap.parked_today;
                    self.angkot_stops_today = snap.angkot_stops_today;
                    self.shift_cash_earned = snap.shift_cash_earned;
                    self.angkot_pos = Vec2::new(snap.angkot_x, snap.angkot_z);
                    self.angkot_yaw = snap.angkot_yaw;
                    self.angkot_passengers = snap.angkot_passengers;
                    self.angkot_target_stop = snap.angkot_target_stop;
                    self.listings = snap.listings;
                } else {
                    self.listings = generate_listings(&self.run, &self.content, &mut self.rng, 4);
                    self.board_seen = true;
                    self.board_refreshes_left = 2;
                    self.clock_h = WORK_START_H;
                    self.worked_today = false;
                    self.parked_today = 0;
                    self.angkot_stops_today = 0;
                    self.player_pos = PLAYER_SPAWN_POS;
                }
                self.board_selected = 0;
                self.phase = if self.run.is_finished() {
                    GamePhase::Ending
                } else {
                    GamePhase::Playing
                };
                self.toast = format!(
                    "Melanjutkan Hari {} sebagai {} ({}).",
                    self.run.day + 1,
                    self.job_name(),
                    self.clock_text()
                );
            }
            _ => {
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
        self.listings = generate_listings(&self.run, &self.content, &mut self.rng, 4);
        self.board_selected = 0;
    }

    pub fn try_refresh_listings(&mut self) -> bool {
        if self.board_refreshes_left == 0 {
            self.board_notice = "Belum ada brosur baru hari ini. Cek lagi besok pagi.".into();
            return false;
        }
        self.board_refreshes_left -= 1;
        self.clock_h = (self.clock_h + 0.75).min(23.5);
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
                self.worked_today = false;
                format!("DITERIMA sebagai {nama}! Ikuti penanda biru di peta [M].")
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
        self.board_notice = msg.clone();
        self.toast = msg;
        self.listings.remove(idx);
        self.board_selected = self
            .board_selected
            .min(self.listings.len().saturating_sub(1));
        self.check_ending();
        self.persist_save();
    }

    pub fn record_parking_cash(&mut self, amount: i64, msg: String) {
        let paid = if self.is_parking_job() {
            amount + if self.has_vest { 1_000 } else { 0 }
        } else {
            amount / 2
        };
        if self.has_vest && self.is_parking_job() {
            self.park_tips += 1_000;
        }
        self.run.uang = self.run.uang.saturating_add(paid);
        self.shift_cash_earned += paid;
        if self.is_parking_job() {
            self.parked_today += 1;
            if self.parked_today >= 3 {
                self.worked_today = true;
            }
        }
        self.run.stats.add(StatKey::NamaBaik, 1);
        self.toast = msg;
        self.persist_save();
    }

    pub fn record_angkot_fare(&mut self, amount: i64, msg: String) {
        self.run.uang = self.run.uang.saturating_add(amount);
        self.shift_cash_earned += amount;
        if self.is_angkot_job() {
            self.angkot_stops_today += 1;
            if self.angkot_stops_today >= 3 {
                self.worked_today = true;
            }
        }
        self.run.stats.add(StatKey::Relasi, 1);
        self.toast = msg;
        self.persist_save();
    }

    pub fn try_sleep(&mut self) {
        if self.shift_work_fraction() <= 0.0 && self.clock_h < 18.0 {
            self.toast =
                "Belum kerja hari ini! Kerja dulu biar dapat upah, atau tunggu malam (>=18:00)."
                    .into();
            return;
        }
        self.sleep_at_home("Tidur di Kos Putra");
    }

    pub fn sleep_at_home(&mut self, how: &str) {
        let seed = self.rng.next_u64();
        let mut sim = Sim::new(&self.content, seed);
        let work_frac = self.shift_work_fraction();
        let before = self.run.uang;
        let report = sim.step_day_interactive(&mut self.run, work_frac);
        let net = self.run.uang - before;
        let setoran = if self.is_parking_job() && self.parked_today >= 3 {
            20_000
        } else if self.is_angkot_job() && self.angkot_stops_today >= 3 {
            25_000
        } else {
            0
        };
        if setoran > 0 {
            self.run.uang -= setoran;
        }
        if self.has_fan {
            self.run.stats.add(StatKey::Waras, 10);
        }
        let mut msg = format!(
            "Hari {} ({how}, kerja {:.0}%): upah Rp {} + tip Rp {} - setoran Rp {} - hidup Rp {} = {}Rp {}",
            self.run.day,
            work_frac * 100.0,
            fmt_rp(report.wage_earned),
            fmt_rp(self.shift_cash_earned),
            fmt_rp(setoran),
            fmt_rp(report.living_cost),
            if net - setoran >= 0 { "+" } else { "-" },
            fmt_rp((net - setoran).abs())
        );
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
        self.day_summary = msg.clone();
        self.toast = msg;
        self.worked_today = false;
        self.parked_today = 0;
        self.park_complaints = 0;
        self.park_tips = 0;
        self.angkot_stops_today = 0;
        self.amb_calls_done = 0;
        self.tambang_shifts_today = 0;
        self.shift_cash_earned = 0;
        self.board_refreshes_left = 2;
        self.driving_angkot = false;
        self.driving_ambulans = false;
        self.amb_siren = false;
        self.angkot_quote.clear();
        self.clock_h = WORK_START_H;
        self.player_pos = PLAYER_SPAWN_POS;
        self.refresh_listings();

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
        if self.rng.chance(0.45) {
            let job_id = self.run.job_id.clone();
            let track = self
                .content
                .job(&job_id)
                .map(|j| j.track.clone())
                .unwrap_or_default();
            let candidates: Vec<Event> = self
                .content
                .events()
                .iter()
                .filter(|e| {
                    e.random
                        && (e.when.jobs.is_empty() || e.when.jobs.contains(&job_id))
                        && (e.when.tracks.is_empty() || e.when.tracks.contains(&track))
                        && e.when.uang_lt.is_none_or(|m| self.run.uang < m)
                        && e.when.uang_gt.is_none_or(|m| self.run.uang > m)
                        && e.when.utang_gt.is_none_or(|m| self.run.utang > m)
                })
                .cloned()
                .collect();
            if !candidates.is_empty() {
                let idx = (self.rng.next_u64() as usize) % candidates.len();
                self.active_event = Some(candidates[idx].clone());
                return true;
            }
        }
        false
    }

    pub fn choose_event_option(&mut self, idx: usize) {
        let Some(ev) = self.active_event.take() else {
            self.phase = GamePhase::Playing;
            return;
        };
        let label = ev
            .choices
            .get(idx)
            .map(|c| c.text.clone())
            .unwrap_or_default();
        let mut sim = Sim::new(&self.content, self.rng.next_u64());
        sim.resolve_choice(&mut self.run, &ev, idx);
        self.toast = format!("Pilihanmu: {label}");
        self.phase = GamePhase::Playing;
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
            let _ = self.buku_nasib.save(&mut self.storage);
            self.phase = GamePhase::Ending;
        }
    }

    pub fn persist_save(&mut self) {
        if save_run(&mut self.storage, 0, &self.run).is_ok() {
            self.has_saved_run = true;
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
        };
        let _ = save_world(&mut self.storage, 0, &snap);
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
