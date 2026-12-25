//! State permainan utama (`GamePhase` & `GameSession`) yang menghubungkan Bevy dengan `il_core`.
//!
//! Alur satu hari (dibuat masuk akal seperti kehidupan asli):
//! pagi 06:00 di kos -> baca Papan Info Loker (opsional, cari kerja lebih baik) ->
//! jalan ke tempat kerja sesuai profesi -> tekan [E] di sana untuk shift (6 jam) ->
//! pulang ke kos -> tidur (upah dibayar, biaya hidup dipotong, kejadian muncul) -> hari berikutnya.

use crate::minigame::ShiftMinigame;
use bevy::prelude::*;
use il_content::load_vertical_slice;
use il_core::ending::evaluate_ending;
use il_core::loker::{ApplyOutcome, Listing, apply_listing, generate_listings};
use il_core::policy::Strategy;
use il_core::sim::Sim;
use il_core::{Content, Event, Rng, RunState, StatKey};
use il_platform::{BukuNasib, LocalFsStorage, load_run, save_run};
use il_world::LoadedWorld;
use osm_baker::model::SlotKind;
use std::path::Path;

pub const WORK_START_H: f32 = 6.0;
pub const SHIFT_HOURS: f32 = 6.0;
pub const WORK_CLOSE_H: f32 = 19.0;
/// Detik nyata untuk satu jam di dalam game (1 hari penuh = 30 menit, agar pemain santai eksplorasi).
pub const REAL_SECONDS_PER_GAME_HOUR: f32 = 75.0;
pub const INTERACT_RADIUS: f32 = 7.5;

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
    Shift,
    Event,
    BukuNasib,
    Credits,
    Ending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interact {
    Board,
    Work,
    Home,
}

#[derive(Resource)]
pub struct GameSession {
    pub phase: GamePhase,
    pub content: Content,
    pub world: LoadedWorld,
    pub storage: LocalFsStorage,
    pub buku_nasib: BukuNasib,
    pub selected_bg_idx: usize,
    pub run: RunState,
    pub rng: Rng,
    pub listings: Vec<Listing>,
    pub board_selected: usize,
    pub board_seen: bool,
    pub board_notice: String,
    pub active_event: Option<Event>,
    pub shift: Option<ShiftMinigame>,
    pub toast: String,
    pub has_saved_run: bool,
    pub player_pos: Vec2,
    pub player_yaw: f32,
    pub home_pos: Vec2,
    pub player_spawn: Vec2,
    pub clock_h: f32,
    pub worked_today: bool,
    pub shift_mult: f32,
    pub help_seen: bool,
    pub day_summary: String,
}

impl GameSession {
    pub fn init() -> Self {
        let content = load_vertical_slice().expect("konten vertical slice valid");
        let world = load_pack_any(&["packs/p1_real_ri/out", "../../packs/p1_real_ri/out"])
            .or_else(|| {
                load_pack_any(&["packs/p1_kota_padat/out", "../../packs/p1_kota_padat/out"])
            })
            .unwrap_or_else(LoadedWorld::default_demo_in_memory);
        let storage = LocalFsStorage::default_game_dir();
        let buku_nasib = BukuNasib::load(&storage);
        let has_saved_run = load_run(&storage, 0).ok().flatten().is_some();
        let seed = current_seed();
        let sim = Sim::new(&content, seed);
        let run = sim.start_run(&content.backgrounds()[0].id);
        let home_pos = pick_home(&world);
        let player_spawn = free_point_near(&world, home_pos, &[3.0, 4.5, 6.0, 8.0]);

        Self {
            phase: GamePhase::Menu,
            content,
            world,
            storage,
            buku_nasib,
            selected_bg_idx: 0,
            run,
            rng: Rng::new(seed ^ 0x55AA_1234),
            listings: Vec::new(),
            board_selected: 0,
            board_seen: false,
            board_notice: String::new(),
            active_event: None,
            shift: None,
            toast: "Selamat datang di Kota Gemah Ripah! Pilih latar belakangmu.".into(),
            has_saved_run,
            player_pos: player_spawn,
            player_yaw: 0.0,
            home_pos,
            player_spawn,
            clock_h: WORK_START_H,
            worked_today: false,
            shift_mult: 1.0,
            help_seen: false,
            day_summary: String::new(),
        }
    }

    /// Untuk uji visual otomatis: `INFO_LOKER_DEBUG=playing|board|phone|map|help|shift`.
    pub fn apply_debug_env(&mut self) {
        let Ok(mode) = std::env::var("INFO_LOKER_DEBUG") else {
            return;
        };
        self.start_new_run();
        self.help_seen = true;
        match mode.as_str() {
            "board" => self.open_board(),
            "phone" => self.phase = GamePhase::Phone,
            "map" => self.phase = GamePhase::Map,
            "help" => self.phase = GamePhase::Help,
            "shift" => self.begin_shift(),
            _ => self.phase = GamePhase::Playing,
        }
    }

    // ---------------------------------------------------------------- lokasi & interaksi

    pub fn board_positions(&self) -> Vec<Vec2> {
        self.world
            .slots
            .iter()
            .filter(|s| s.kind == SlotKind::InfoLokerBoard)
            .map(|s| Vec2::new(s.pos[0], s.pos[2]))
            .collect()
    }

    /// Papan Info Loker terdekat dari kos (target misi).
    pub fn main_board_pos(&self) -> Vec2 {
        let boards = self.board_positions();
        let nearest = boards.iter().copied().min_by(|a, b| {
            a.distance(self.home_pos)
                .partial_cmp(&b.distance(self.home_pos))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        match nearest {
            Some(p) => free_point_near(&self.world, p, &[2.5, 4.0, 6.0]),
            None => free_point_near(&self.world, self.home_pos, &[18.0, 24.0]),
        }
    }

    /// Posisi & nama tempat kerja untuk sebuah pekerjaan.
    pub fn workplace_for(&self, job_id: &str) -> (Vec2, String) {
        let (kinds, label, bearing_deg) = workplace_spec(job_id);
        for kind in kinds {
            let mut best: Option<(Vec2, f32)> = None;
            for s in &self.world.slots {
                if s.kind == *kind {
                    let p = Vec2::new(s.pos[0], s.pos[2]);
                    let d = p.distance(self.home_pos);
                    if (30.0..=260.0).contains(&d) && best.is_none_or(|(_, bd)| d < bd) {
                        best = Some((p, d));
                    }
                }
            }
            if let Some((p, _)) = best {
                return (
                    free_point_near(&self.world, p, &[2.5, 4.0, 6.0, 9.0]),
                    label.to_string(),
                );
            }
        }
        let ang = bearing_deg.to_radians();
        let anchor = self.home_pos + Vec2::new(ang.cos(), ang.sin()) * 55.0;
        (
            free_point_near(&self.world, anchor, &[0.0, 3.0, 6.0, 10.0, 15.0]),
            label.to_string(),
        )
    }

    pub fn current_workplace(&self) -> (Vec2, String) {
        self.workplace_for(&self.run.job_id)
    }

    pub fn interaction_near(&self, pos: Vec2) -> Option<(Interact, String, f32)> {
        let mut best: Option<(Interact, String, f32)> = None;
        let mut consider = |kind: Interact, label: String, p: Vec2| {
            let d = p.distance(pos);
            if d <= INTERACT_RADIUS && best.as_ref().is_none_or(|(_, _, bd)| d < *bd) {
                best = Some((kind, label, d));
            }
        };
        for b in self.board_positions() {
            consider(Interact::Board, "Papan Info Loker".into(), b);
        }
        consider(Interact::Home, "Kos Mawar (rumahmu)".into(), self.home_pos);
        let (wp, wl) = self.current_workplace();
        consider(Interact::Work, wl, wp);
        best
    }

    // ---------------------------------------------------------------- misi

    pub fn current_objective(&self) -> ObjectiveInfo {
        let dist_to = |p: Vec2| format!(" ({:.0} m)", p.distance(self.player_pos));
        if !self.board_seen && self.run.day == 0 {
            let p = self.main_board_pos();
            ObjectiveInfo {
                title: format!("LANGKAH 1 · Baca Papan Info Loker{}", dist_to(p)),
                hint: "Ikuti panah emas ke papan pengumuman. Tekan [E] di depannya untuk membaca lowongan & melamar kerja.".into(),
                target_pos: Some(p),
            }
        } else if !self.worked_today && self.clock_h < WORK_CLOSE_H {
            let (p, label) = self.current_workplace();
            ObjectiveInfo {
                title: format!("Pergi kerja · {label}{}", dist_to(p)),
                hint: format!(
                    "Kamu {}. Tekan [E] di tempat kerja untuk mulai shift. Upah dihitung saat kamu tidur.",
                    self.job_name()
                ),
                target_pos: Some(p),
            }
        } else {
            ObjectiveInfo {
                title: format!("Pulang ke kos & tidur{}", dist_to(self.home_pos)),
                hint: "Tekan [E] di gerbang kos. Upah masuk, biaya hidup dipotong, lalu hari berganti.".into(),
                target_pos: Some(self.home_pos),
            }
        }
    }

    // ---------------------------------------------------------------- siklus run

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
        self.board_notice.clear();
        self.active_event = None;
        self.shift = None;
        self.clock_h = WORK_START_H;
        self.worked_today = false;
        self.shift_mult = 1.0;
        self.day_summary.clear();
        self.player_pos = self.player_spawn;
        self.phase = if self.help_seen {
            GamePhase::Playing
        } else {
            GamePhase::Help
        };
        self.help_seen = true;
        self.toast = format!(
            "Hari 1 · {} ({}). Ikuti panah emas & kartu MISI di kiri atas.",
            self.job_name(),
            bg.nama
        );
        self.persist_save();
    }

    pub fn continue_saved_run(&mut self) {
        match load_run(&self.storage, 0) {
            Ok(Some(loaded)) => {
                self.run = loaded;
                self.listings = generate_listings(&self.run, &self.content, &mut self.rng, 4);
                self.board_selected = 0;
                self.board_seen = true;
                self.active_event = None;
                self.shift = None;
                self.clock_h = WORK_START_H;
                self.worked_today = false;
                self.player_pos = self.player_spawn;
                self.phase = if self.run.is_finished() {
                    GamePhase::Ending
                } else {
                    GamePhase::Playing
                };
                self.toast = format!(
                    "Melanjutkan Hari {} sebagai {}.",
                    self.run.day + 1,
                    self.job_name()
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
        let hh = h.floor() as u32;
        let mm = ((h - h.floor()) * 60.0) as u32;
        format!("{hh:02}:{mm:02}")
    }

    /// Dipanggil tiap frame saat bermain bebas; jam berjalan & memaksa tidur lewat tengah malam.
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

    pub fn open_board(&mut self) {
        if self.listings.is_empty() {
            self.refresh_listings();
        }
        self.board_seen = true;
        self.board_notice.clear();
        self.board_selected = self
            .board_selected
            .min(self.listings.len().saturating_sub(1));
        self.phase = GamePhase::Board;
    }

    pub fn listing_details(&self, idx: usize) -> Option<(f32, String, String, f32)> {
        let l = self.listings.get(idx)?;
        let (chance, reqs) = if l.scam.is_some() {
            (0.92, "Tanpa syarat (langsung masuk?!)".to_string())
        } else if let Some(job) = self.content.job(&l.job_id) {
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
            (0.5, "Belum diketahui".to_string())
        };
        let (wp, wl) = self.workplace_for(&l.job_id);
        let dist = wp.distance(self.player_pos);
        Some((chance, reqs, wl, dist))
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
                format!(
                    "DITERIMA! Kamu resmi jadi {nama}. Ikuti titik biru di peta [M] untuk bekerja."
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
                        "TERTIPU LOKER PALSU! Rugi Rp {} + KTP dipakai pinjol Rp {}!",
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

    pub fn try_start_shift(&mut self) {
        if self.worked_today {
            self.toast = "Kamu sudah kerja hari ini. Pulang ke kos & istirahat dulu.".into();
            return;
        }
        if self.clock_h >= WORK_CLOSE_H {
            self.toast = "Sudah malam, tempat kerja tutup. Pulang & tidur dulu.".into();
            return;
        }
        self.begin_shift();
    }

    pub fn begin_shift(&mut self) {
        let jname = self.job_name();
        let jid = self.run.job_id.clone();
        self.shift = Some(ShiftMinigame::for_job(&jid, &jname));
        self.phase = GamePhase::Shift;
    }

    /// Shift selesai: jam maju 6 jam, upah dicatat. Uang dibayar saat tidur.
    pub fn complete_shift(&mut self, performance_mult: f32) {
        self.shift = None;
        self.shift_mult = performance_mult;
        self.worked_today = true;
        self.clock_h = (self.clock_h + SHIFT_HOURS).min(23.5);
        let verdict = match performance_mult {
            m if m >= 1.4 => "luar biasa, bonus besar!",
            m if m >= 1.15 => "bagus, ada bonus.",
            m if m >= 0.9 => "cukup standar.",
            _ => "kurang rapi, upah dipotong.",
        };
        self.toast = format!(
            "Shift selesai ({}) — {verdict} Sekarang pulang ke kos & tidur agar upah dibayar.",
            self.clock_text()
        );
        self.phase = GamePhase::Playing;
    }

    pub fn sleep_at_home(&mut self, how: &str) {
        let mult = if self.worked_today {
            self.shift_mult
        } else {
            0.0
        };
        let label = if self.worked_today {
            how.to_string()
        } else {
            format!("{how}, tanpa kerja = tanpa upah")
        };
        self.finish_shift_and_advance_day(mult, &label);
        self.worked_today = false;
        self.shift_mult = 1.0;
        self.clock_h = WORK_START_H;
        self.player_pos = self.player_spawn;
    }

    pub fn try_sleep(&mut self) {
        if !self.worked_today && self.clock_h < 12.0 {
            self.toast =
                "Masih pagi, belum waktunya tidur. Pergi kerja dulu supaya ada upah!".into();
            return;
        }
        self.sleep_at_home("Tidur di kos");
    }

    /// Pindah hari: upah, biaya hidup, utang, promosi/PHK, lalu kejadian.
    pub fn finish_shift_and_advance_day(&mut self, performance_mult: f32, source_label: &str) {
        let seed = self.rng.next_u64();
        let mut sim = Sim::new(&self.content, seed);
        let before_uang = self.run.uang;
        let report = sim.step_day(&mut self.run, Strategy::Moral);

        let delta_bonus = ((report.wage_earned as f32) * (performance_mult - 1.0)).round() as i64;
        self.run.uang = self.run.uang.saturating_add(delta_bonus);
        if performance_mult >= 1.2 {
            self.run.stats.add(StatKey::NamaBaik, 2);
            self.run.stats.add(StatKey::Relasi, 1);
        }

        let wage_final = (report.wage_earned + delta_bonus).max(0);
        let net = self.run.uang - before_uang;
        let mut msg = format!(
            "Hari {} ({source_label}): upah Rp {} − biaya hidup Rp {} = {}Rp {}",
            self.run.day,
            fmt_rp(wage_final),
            fmt_rp(report.living_cost),
            if net >= 0 { "+" } else { "−" },
            fmt_rp(net.abs())
        );
        if let Some(ref p) = report.promoted_to {
            let nama = self.content.job(p).map(|j| j.nama.as_str()).unwrap_or(p);
            msg.push_str(&format!(" · NAIK JABATAN → {nama}!"));
        }
        if report.laid_off {
            msg.push_str(" · KENA PHK! Kembali serabutan.");
        }
        self.day_summary = msg.clone();
        self.toast = msg;
        self.shift = None;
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
        self.toast =
            "Dana Pinjol cair +Rp 2.000.000 (utang +Rp 2.500.000, bunga 14%/bulan!)".into();
        self.check_ending();
        self.persist_save();
    }

    pub fn repay_debt(&mut self) {
        if self.run.utang <= 0 {
            self.toast = "Kamu tidak punya utang. Mantap!".into();
            return;
        }
        if self.run.uang <= 100_000 {
            self.toast = "Uang belum cukup untuk mencicil utang.".into();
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
    }
}

/// Spesifikasi tempat kerja per profesi: jenis slot OSM (berurutan), nama, dan arah cadangan (derajat).
fn workplace_spec(job_id: &str) -> (&'static [SlotKind], &'static str, f32) {
    match job_id {
        "tukang_parkir" | "juru_parkir_resmi" => (
            &[SlotKind::Parking, SlotKind::Market],
            "Lahan Parkir Pasar",
            20.0,
        ),
        "kenek_angkot" | "supir_angkot" | "supir_travel" | "pemilik_rental" => (
            &[SlotKind::Terminal, SlotKind::Market],
            "Pangkalan Angkot",
            110.0,
        ),
        "supir_ambulans" => (
            &[SlotKind::Hospital, SlotKind::Terminal],
            "Klinik / Pos Ambulans",
            200.0,
        ),
        _ => (
            &[SlotKind::Mine, SlotKind::Industrial, SlotKind::Market],
            "Kantor Tambang Bumi Rata",
            290.0,
        ),
    }
}

fn load_pack_any(candidates: &[&str]) -> Option<LoadedWorld> {
    for c in candidates {
        let p = Path::new(c);
        if p.exists()
            && let Ok(w) = LoadedWorld::load_from_dir(p)
        {
            return Some(w);
        }
    }
    None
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

fn current_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(20261225)
}

fn is_blocked(world: &LoadedWorld, p: Vec2, pad: f32) -> bool {
    world
        .colliders
        .iter()
        .any(|b| b.contains_point_xz(p.x, p.y, pad))
}

/// Titik bebas gedung terdekat dari `anchor` (mencoba radius bertahap, 16 arah).
pub fn free_point_near(world: &LoadedWorld, anchor: Vec2, radii: &[f32]) -> Vec2 {
    for &radius in radii {
        for i in 0..16 {
            let ang = i as f32 * std::f32::consts::TAU / 16.0;
            let cand = anchor + Vec2::new(ang.cos(), ang.sin()) * radius;
            if !is_blocked(world, cand, 1.4) {
                return cand;
            }
        }
    }
    anchor
}

/// Kos berada di dekat papan loker pertama, di titik bebas gedung.
fn pick_home(world: &LoadedWorld) -> Vec2 {
    let anchor = world
        .slots
        .iter()
        .find(|s| s.kind == SlotKind::InfoLokerBoard)
        .or_else(|| world.slots.first())
        .map(|s| Vec2::new(s.pos[0], s.pos[2]))
        .unwrap_or(Vec2::new(0.0, 12.0));
    free_point_near(world, anchor, &[22.0, 28.0, 36.0, 46.0, 14.0])
}
