//! State permainan utama (`GamePhase` & `GameSession`) yang menghubungkan Bevy dengan `il_core`.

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
    Phone,
    Map,
    Shift,
    Event,
    BukuNasib,
    Credits,
    Ending,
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
    pub active_event: Option<Event>,
    pub shift: Option<ShiftMinigame>,
    pub toast: String,
    pub has_saved_run: bool,
    pub player_pos: Vec2,
    pub player_yaw: f32,
    pub spawn_pos: Vec2,
    pub tried_apply_listing: bool,
}

impl GameSession {
    pub fn init() -> Self {
        let content = load_vertical_slice().expect("konten vertical slice valid");
        let real_pack = Path::new("packs/p1_real_ri/out");
        let p1_pack = Path::new("packs/p1_kota_padat/out");
        let world = LoadedWorld::load_from_dir(real_pack)
            .or_else(|_| LoadedWorld::load_from_dir(p1_pack))
            .unwrap_or_else(|_| LoadedWorld::default_demo_in_memory());
        let storage = LocalFsStorage::default_game_dir();
        let buku_nasib = BukuNasib::load(&storage);
        let has_saved_run = load_run(&storage, 0).ok().flatten().is_some();
        let seed = current_seed();
        let sim = Sim::new(&content, seed);
        let run = sim.start_run(&content.backgrounds()[0].id);
        let spawn_pos = pick_safe_spawn(&world);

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
            active_event: None,
            shift: None,
            toast: "Selamat datang di Kota Gemah Ripah! Pilih latar belakangmu.".into(),
            has_saved_run,
            player_pos: spawn_pos,
            player_yaw: 0.0,
            spawn_pos,
            tried_apply_listing: false,
        }
    }

    pub fn current_objective(&self) -> ObjectiveInfo {
        let find_slot = |kinds: &[SlotKind]| -> Option<Vec2> {
            let mut best: Option<(Vec2, f32)> = None;
            for s in &self.world.slots {
                if kinds.contains(&s.kind) {
                    let p = Vec2::new(s.pos[0], s.pos[2]);
                    let d = p.distance(self.player_pos);
                    if best.is_none_or(|(_, bd)| d < bd) {
                        best = Some((p, d));
                    }
                }
            }
            best.map(|(p, _)| p)
        };

        let tier = self.job_tier();
        if self.run.day == 0 && !self.tried_apply_listing {
            let target = find_slot(&[SlotKind::InfoLokerBoard, SlotKind::Terminal]);
            let dist = target
                .map(|t| format!(" ({:.0} m)", t.distance(self.player_pos)))
                .unwrap_or_default();
            ObjectiveInfo {
                title: format!("1/5  Cari Papan Info Loker{dist}"),
                hint: "Ikuti panah emas di layar · tekan [E] di papan kuning atau [Tab] buka HP"
                    .into(),
                target_pos: target,
            }
        } else if self.run.day == 0 {
            let target = find_slot(&[SlotKind::Parking, SlotKind::Terminal, SlotKind::Market]);
            let dist = target
                .map(|t| format!(" ({:.0} m)", t.distance(self.player_pos)))
                .unwrap_or_default();
            ObjectiveInfo {
                title: format!("2/5  Selesaikan Shift Pertama{dist}"),
                hint: "Tekan [Space] di mana saja atau [E] dekat Pos Kerja untuk mulai cari nafkah"
                    .into(),
                target_pos: target,
            }
        } else if tier == 0 {
            let target = find_slot(&[SlotKind::InfoLokerBoard, SlotKind::Parking]);
            ObjectiveInfo {
                title: "3/5  Naik dari Serabutan -> Tier 1".into(),
                hint: "Raih Juru Parkir Resmi / Kenek Angkot · waspadai loker palsu di [Tab] HP!"
                    .into(),
                target_pos: target,
            }
        } else if tier == 1 {
            let target = find_slot(&[SlotKind::Hospital, SlotKind::Terminal]);
            ObjectiveInfo {
                title: "4/5  Tembus Supir Ambulans / Travel".into(),
                hint: "Jaga Nama Baik & asah Nyetir · hati-hati jerat Pinjol [P]!".into(),
                target_pos: target,
            }
        } else if tier < 4 {
            let target = find_slot(&[SlotKind::Mine, SlotKind::Industrial]);
            ObjectiveInfo {
                title: "5/5  Menuju Bos Tambang Bumi Rata".into(),
                hint: "Bertahan dari PHK & godaan suap — kejar kursi T4 (atau pensiun mapan)"
                    .into(),
                target_pos: target,
            }
        } else {
            let target = find_slot(&[SlotKind::Mine]);
            ObjectiveInfo {
                title: "TAHTA BOS TAMBANG  ·  Bertahan 1 Tahun".into(),
                hint: "Kumpulkan Rp 200 jt & hindari demo warga / audit Komisi Pengawas Dana!"
                    .into(),
                target_pos: target,
            }
        }
    }

    pub fn start_new_run(&mut self) {
        let seed = current_seed();
        let bg =
            &self.content.backgrounds()[self.selected_bg_idx % self.content.backgrounds().len()];
        let sim = Sim::new(&self.content, seed);
        self.run = sim.start_run(&bg.id);
        self.rng = Rng::new(seed.wrapping_add(17));
        self.listings = generate_listings(&self.run, &self.content, &mut self.rng, 4);
        self.active_event = None;
        self.shift = None;
        self.phase = GamePhase::Playing;
        self.toast = format!(
            "Hari 1 dimulai sebagai {} ({})! Cari papan kuning atau tekan [Tab] untuk HP Info Loker.",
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
                self.active_event = None;
                self.shift = None;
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

    pub fn refresh_listings(&mut self) {
        self.listings = generate_listings(&self.run, &self.content, &mut self.rng, 4);
    }

    pub fn apply_to_listing(&mut self, idx: usize) {
        let Some(listing) = self.listings.get(idx).cloned() else {
            return;
        };
        self.tried_apply_listing = true;
        let outcome = apply_listing(&mut self.run, &listing, &self.content, &mut self.rng);
        self.toast = match outcome {
            ApplyOutcome::Accepted { job_id } => {
                let nama = self
                    .content
                    .job(&job_id)
                    .map(|j| j.nama.as_str())
                    .unwrap_or(&job_id);
                format!("DITERIMA! Sekarang kamu bekerja sebagai {nama}!")
            }
            ApplyOutcome::Rejected { reason, chance } => {
                format!("Ditolak ({:.0}%): {reason}", chance * 100.0)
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
        self.listings.remove(idx);
        self.check_ending();
        self.persist_save();
    }

    pub fn begin_shift(&mut self) {
        let jname = self.job_name();
        let jid = self.run.job_id.clone();
        self.shift = Some(ShiftMinigame::for_job(&jid, &jname));
        self.phase = GamePhase::Shift;
    }

    /// Selesaikan hari (setelah minigame selesai atau auto-resolve) dan munculkan event bila ada.
    pub fn finish_shift_and_advance_day(&mut self, performance_mult: f32, source_label: &str) {
        let seed = self.rng.next_u64();
        let mut sim = Sim::new(&self.content, seed);
        let before_uang = self.run.uang;
        let report = sim.step_day(&mut self.run, Strategy::Moral);

        // Terapkan bonus/penalti performa minigame ke gaji hari ini
        let delta_bonus = ((report.wage_earned as f32) * (performance_mult - 1.0)).round() as i64;
        self.run.uang = self.run.uang.saturating_add(delta_bonus);
        if performance_mult >= 1.2 {
            self.run.stats.add(StatKey::NamaBaik, 2);
            self.run.stats.add(StatKey::Relasi, 1);
        }

        let net = self.run.uang - before_uang;
        let mut msg = format!(
            "Hari {} ({source_label}): bersih {}Rp {}",
            self.run.day,
            if net >= 0 { "+" } else { "-" },
            fmt_rp(net.abs())
        );
        if let Some(ref p) = report.promoted_to {
            let nama = self.content.job(p).map(|j| j.nama.as_str()).unwrap_or(p);
            msg.push_str(&format!(" | NAIK JABATAN -> {nama}!"));
        }
        if report.laid_off {
            msg.push_str(" | KENA PHK! Kembali serabutan.");
        }
        self.toast = msg;
        self.shift = None;

        // Perbarui papan info loker setiap 2 hari
        if self.run.day.is_multiple_of(2) || self.listings.is_empty() {
            self.refresh_listings();
        }

        // Cek apakah ada event interaktif hari ini (event tertunda atau acak)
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

/// Pilih titik spawn di dekat Papan Info Loker / Terminal yang dijamin bebas dari gedung OSM.
fn pick_safe_spawn(world: &LoadedWorld) -> Vec2 {
    let anchor = world
        .slots
        .iter()
        .find(|s| s.kind == SlotKind::InfoLokerBoard)
        .or_else(|| world.slots.first())
        .map(|s| Vec2::new(s.pos[0], s.pos[2]))
        .unwrap_or(Vec2::new(0.0, 12.0));

    for radius in [4.0_f32, 7.0, 10.0, 14.0, 20.0] {
        for angle_i in 0..12 {
            let ang = angle_i as f32 * std::f32::consts::TAU / 12.0;
            let cand = anchor + Vec2::new(ang.cos() * radius, ang.sin() * radius);
            let blocked = world
                .colliders
                .iter()
                .any(|b| b.contains_point_xz(cand.x, cand.y, 1.2));
            if !blocked {
                return cand;
            }
        }
    }
    anchor
}
