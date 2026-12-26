//! Mesin simulasi harian deterministik untuk INFO LOKER.

use crate::content::Content;
use crate::ending::{DAYS_PER_MONTH, DAYS_PER_YEAR, START_AGE, evaluate_ending};
use crate::loker::{Listing, apply_listing, generate_listings, meets_requirements};
use crate::model::{
    Background, Condition, Effect, Event, Pending, SKILL_COUNT, Skill, StatKey, Stats,
};
use crate::policy::Strategy;
use crate::rng::Rng;
use crate::save::CURRENT_SCHEMA_VERSION;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Biaya hidup dasar per hari (placeholder desain; dikalibrasi di simulator).
pub const BASE_LIVING_COST_DAILY: i64 = 45_000;
/// Bunga pinjol per bulan (tinggi untuk menciptakan risiko spiral utang).
pub const PINJOL_INTEREST_MONTHLY: f64 = 0.14;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunState {
    pub schema_version: u32,
    pub day: u32,
    pub uang: i64,
    pub utang: i64,
    pub stats: Stats,
    pub skills: [i32; SKILL_COUNT],
    pub ijazah: bool,
    pub job_id: String,
    pub tenure_days: u32,
    pub pending_events: Vec<Pending>,
    pub flags: BTreeMap<String, i32>,
    pub history: Vec<String>,
    pub ending_id: Option<String>,
    pub peak_tier: u8,
}

impl RunState {
    pub fn new(bg: &Background, start_job: String) -> Self {
        let mut skills = [10; SKILL_COUNT];
        for s in &bg.skills {
            skills[s.skill.idx()] = s.min.clamp(0, 100);
        }
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            day: 0,
            uang: bg.uang,
            utang: bg.utang,
            stats: Stats {
                energi: 100,
                kesehatan: 85,
                waras: 80,
                nama_baik: bg.nama_baik.clamp(0, 100),
                relasi: bg.relasi.clamp(0, 100),
                nurani: bg.nurani.clamp(-100, 100),
            },
            skills,
            ijazah: bg.ijazah,
            job_id: start_job,
            tenure_days: 0,
            pending_events: Vec::new(),
            flags: BTreeMap::new(),
            history: Vec::new(),
            ending_id: None,
            peak_tier: 0,
        }
    }

    pub fn age(&self) -> u32 {
        START_AGE + self.day / DAYS_PER_YEAR
    }

    pub fn skill(&self, s: Skill) -> i32 {
        self.skills[s.idx()]
    }

    pub fn set_skill(&mut self, s: Skill, v: i32) {
        self.skills[s.idx()] = v.clamp(0, 100);
    }

    pub fn gain_skill(&mut self, s: Skill, delta: i32) {
        let cur = self.skills[s.idx()];
        self.skills[s.idx()] = (cur + delta).clamp(0, 100);
    }

    pub fn flag(&self, name: &str) -> i32 {
        *self.flags.get(name).unwrap_or(&0)
    }

    pub fn add_flag(&mut self, name: &str, delta: i32) {
        let e = self.flags.entry(name.to_string()).or_insert(0);
        *e = e.saturating_add(delta);
    }

    pub fn is_finished(&self) -> bool {
        self.ending_id.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct DayReport {
    pub day: u32,
    pub wage_earned: i64,
    pub living_cost: i64,
    pub event_triggered: Option<String>,
    pub promoted_to: Option<String>,
    pub laid_off: bool,
    pub ending_id: Option<String>,
}

pub struct Sim<'a> {
    pub content: &'a Content,
    pub rng: Rng,
    record_history: bool,
}

impl<'a> Sim<'a> {
    pub fn new(content: &'a Content, seed: u64) -> Self {
        Self {
            content,
            rng: Rng::new(seed),
            record_history: true,
        }
    }

    pub fn with_history(mut self, enabled: bool) -> Self {
        self.record_history = enabled;
        self
    }

    pub fn start_run(&self, bg_id: &str) -> RunState {
        let bg = self
            .content
            .background(bg_id)
            .unwrap_or_else(|| &self.content.backgrounds()[0]);
        RunState::new(bg, self.content.entry_job().id.clone())
    }

    /// Jalankan satu hari penuh dengan agen/strategi otomatis (dipakai auto-resolve & balance-sim).
    pub fn step_day(&mut self, state: &mut RunState, strategy: Strategy) -> DayReport {
        if state.is_finished() {
            return DayReport {
                day: state.day,
                wage_earned: 0,
                living_cost: 0,
                event_triggered: None,
                promoted_to: None,
                laid_off: false,
                ending_id: state.ending_id.clone(),
            };
        }

        state.day += 1;
        state.tenure_days += 1;
        state.stats.energi = 100;

        let (
            wage_earned,
            job_tier,
            energy_cost,
            stress,
            main_skill,
            layoff_p,
            accident_p,
            volatility,
        ) = match self.content.job(&state.job_id) {
            Some(j) => (
                j.wage,
                j.tier,
                j.energy,
                j.stress,
                j.main_skill,
                j.layoff_monthly,
                j.accident_daily,
                j.volatility,
            ),
            None => (0, 0, 20, 1, Skill::Fisik, 0.0, 0.0, 0.0),
        };
        if job_tier > state.peak_tier {
            state.peak_tier = job_tier;
        }

        // Shift kerja (dengan fluktuasi pendapatan untuk usaha/tambang)
        let fluct = if volatility > 0.0 {
            1.0 + (self.rng.f32() * 2.0 - 1.0) * volatility
        } else {
            1.0
        };
        let skill_bonus = 1.0 + (state.skill(main_skill) as f32 * 0.005);
        let actual_wage = ((wage_earned as f32) * fluct * skill_bonus).round() as i64;
        state.uang += actual_wage;
        state.stats.add(StatKey::Energi, -energy_cost);
        if self.rng.chance(0.28) {
            state.gain_skill(main_skill, 1);
        }
        self.train_support_skills(state, job_tier);
        if self.rng.chance(0.10) {
            state.stats.add(StatKey::Relasi, 1);
        }
        if self.rng.chance(0.14) {
            state.stats.add(StatKey::Waras, -stress);
        }

        // Biaya hidup harian meningkat pelan bersama tier gaya hidup
        let lifestyle_mul = 1.0 + (job_tier as f32) * 0.45;
        let living_cost = (BASE_LIVING_COST_DAILY as f32 * lifestyle_mul).round() as i64;
        state.uang -= living_cost;

        // Risiko kecelakaan kerja harian
        if self.rng.chance(accident_p) {
            state.stats.add(StatKey::Kesehatan, -16);
            state.stats.add(StatKey::Waras, -6);
            state.uang -= 350_000;
            if self.record_history {
                state.history.push(format!("h{}:kecelakaan", state.day));
            }
        }

        // Hari libur / istirahat mingguan: penghasilan stabil memungkinkan istirahat layak
        if state.day.is_multiple_of(7) {
            if state.uang >= 0 && state.utang < 10_000_000 {
                let comfort = 3 + job_tier.min(3) as i32;
                state.stats.add(StatKey::Waras, comfort);
                state.stats.add(StatKey::Kesehatan, 2);
            } else {
                // Terlilit utang atau defisit membuat hari libur pun penuh cemas
                state.stats.add(StatKey::Waras, -2);
            }
        }

        // Pemulihan kesehatan & mental dasar bila kondisi finansial stabil
        if state.uang >= 0 && state.stats.kesehatan < 95 && self.rng.chance(0.14) {
            state.stats.add(StatKey::Kesehatan, 1);
        }
        if state.uang < 0 && state.stats.waras > 0 && self.rng.chance(0.35) {
            state.stats.add(StatKey::Waras, -2);
        }
        // Tekanan gaya hidup tinggi di tambang & bos
        if state.day.is_multiple_of(30) && job_tier >= 3 && self.rng.chance(0.30) {
            state.stats.add(StatKey::Waras, -3);
        }

        // Utang / pinjol darurat & cicilan
        if strategy.wants_pinjol_when_broke(state) {
            let loan = 2_000_000i64;
            state.uang += loan;
            state.utang += loan;
            state.stats.add(StatKey::Waras, -4);
            if self.record_history {
                state.history.push(format!("h{}:ambil_pinjol", state.day));
            }
        } else if state.utang > 0 && state.uang > 1_500_000 {
            let pay = (state.utang).min(state.uang / 3);
            state.uang -= pay;
            state.utang -= pay;
        }

        // 1) Event tertunda ("bom waktu") yang jatuh tempo hari ini
        let mut event_triggered = None;
        let mut fired_pending = false;
        if !state.pending_events.is_empty()
            && let Some(pos) = state
                .pending_events
                .iter()
                .position(|p| p.due_day <= state.day)
        {
            fired_pending = true;
            let p = state.pending_events.remove(pos);
            // Event lain yang juga jatuh tempo ditunda 1 hari agar tidak menumpuk
            for rest in &mut state.pending_events {
                if rest.due_day <= state.day {
                    rest.due_day = state.day + 1;
                }
            }
            if let Some(ev) = self.content.event(&p.event_id) {
                let idx = strategy.pick_choice(ev, &mut self.rng);
                self.resolve_choice(state, ev, idx);
                event_triggered = Some(ev.id.clone());
            }
        }
        if !fired_pending && self.rng.chance(0.18) {
            // 2) Event acak berdasarkan kondisi (tanpa clone Event)
            if let Some(ev_i) = self.pick_random_event_idx(state) {
                let ev = &self.content.events()[ev_i];
                let idx = strategy.pick_choice(ev, &mut self.rng);
                self.resolve_choice(state, ev, idx);
                if self.record_history {
                    event_triggered = Some(ev.id.clone());
                }
            }
        }

        // 3) Evaluasi bulanan: bunga utang, PHK, promosi, papan loker
        let mut promoted_to = None;
        let mut laid_off = false;
        if state.day.is_multiple_of(DAYS_PER_MONTH) {
            if state.utang > 0 {
                let interest = (state.utang as f64 * PINJOL_INTEREST_MONTHLY).round() as i64;
                state.utang = state.utang.saturating_add(interest);
                if state.utang > 15_000_000 {
                    state.stats.add(StatKey::Waras, -6);
                    state.stats.add(StatKey::NamaBaik, -3);
                }
            }

            if state.stats.kesehatan < 40 && state.uang > 200_000 {
                state.uang -= 200_000;
                state.stats.add(StatKey::Kesehatan, 12);
            }

            // Cek PHK
            let bad_rep_factor = if state.stats.nama_baik < 35 { 2.0 } else { 1.0 };
            if !state.is_finished() && self.rng.chance((layoff_p * bad_rep_factor).min(0.45)) {
                self.fire_player(state);
                laid_off = true;
            }

            // Cek promosi otomatis bila syarat terpenuhi
            if !state.is_finished()
                && !laid_off
                && let Some(next_id) = self.try_promote(state)
            {
                promoted_to = Some(next_id);
            }

            // Cek papan info loker tiap 2 bulan agar tidak melompat-lompat tiap bulan
            if !state.is_finished()
                && !laid_off
                && promoted_to.is_none()
                && state.day.is_multiple_of(60)
            {
                let listings: Vec<Listing> =
                    generate_listings(state, self.content, &mut self.rng, 3);
                for l in &listings {
                    if strategy.should_apply_listing(state, l, self.content) {
                        let _ = apply_listing(state, l, self.content, &mut self.rng);
                        break;
                    }
                }
            }
        }

        // 4) Cek ending
        let ending_id = evaluate_ending(state, self.content);
        if let Some(ref eid) = ending_id {
            state.ending_id = Some(eid.clone());
        }

        DayReport {
            day: state.day,
            wage_earned: actual_wage,
            living_cost,
            event_triggered,
            promoted_to,
            laid_off,
            ending_id,
        }
    }

    /// Jalankan satu hari penuh dalam mode **interaktif** (untuk pemain manusia).
    /// - Tidak membayar gaji bila `work_fraction <= 0.0`.
    /// - Tidak pernah mengambil pinjol, mencicil utang, memilih event, atau melamar kerja otomatis.
    pub fn step_day_interactive(&mut self, state: &mut RunState, work_fraction: f32) -> DayReport {
        self.step_day_interactive_opts(state, work_fraction, true)
    }

    /// Sama seperti `step_day_interactive`, tetapi memungkinkan pekerjaan tunai langsung
    /// (seperti Tukang Parkir) melewati gaji harian tambahan saat tidur.
    pub fn step_day_interactive_opts(
        &mut self,
        state: &mut RunState,
        work_fraction: f32,
        pay_wage: bool,
    ) -> DayReport {
        if state.is_finished() {
            return DayReport {
                day: state.day,
                wage_earned: 0,
                living_cost: 0,
                event_triggered: None,
                promoted_to: None,
                laid_off: false,
                ending_id: state.ending_id.clone(),
            };
        }

        state.day += 1;
        let worked = work_fraction > 0.0;
        if worked {
            state.tenure_days += 1;
        }
        state.stats.energi = 100;

        let (wage_earned, job_tier, energy_cost, stress, main_skill, volatility) =
            match self.content.job(&state.job_id) {
                Some(j) => (
                    j.wage,
                    j.tier,
                    j.energy,
                    j.stress,
                    j.main_skill,
                    j.volatility,
                ),
                None => (0, 0, 20, 1, Skill::Fisik, 0.0),
            };
        if job_tier > state.peak_tier {
            state.peak_tier = job_tier;
        }

        let frac = work_fraction.clamp(0.0, 1.35);
        let actual_wage = if worked && pay_wage {
            let fluct = if volatility > 0.0 {
                1.0 + (self.rng.f32() * 2.0 - 1.0) * volatility
            } else {
                1.0
            };
            let skill_bonus = 1.0 + (state.skill(main_skill) as f32 * 0.005);
            ((wage_earned as f32) * fluct * skill_bonus * frac).round() as i64
        } else {
            0
        };
        state.uang += actual_wage;

        if worked {
            state.stats.add(
                StatKey::Energi,
                -((energy_cost as f32 * frac.min(1.0)) as i32),
            );
            if self.rng.chance(0.45) {
                state.gain_skill(main_skill, 1);
            }
            self.train_support_skills(state, job_tier);
            // Jalur angkot memerlukan Nyetir dan jalur rental memerlukan Dagang.
            if state.job_id == "kenek_angkot" && self.rng.chance(0.45) {
                state.gain_skill(Skill::Nyetir, 1);
            }
            if state.job_id == "supir_travel" && self.rng.chance(0.20) {
                state.gain_skill(Skill::Dagang, 1);
            }
            if self.rng.chance(0.20) {
                state.stats.add(StatKey::Relasi, 1);
            }
            if self.rng.chance(0.20) {
                state.stats.add(StatKey::Waras, -stress);
            }
        } else {
            // Tidak bekerja membuat gelisah jika uang menipis, tetapi energi pulih penuh.
            if state.uang < 200_000 {
                state.stats.add(StatKey::Waras, -2);
            }
        }

        // Biaya hidup harian meningkat pelan bersama tier gaya hidup.
        let lifestyle_mul = 1.0 + (job_tier as f32) * 0.35;
        let living_cost = (BASE_LIVING_COST_DAILY as f32 * lifestyle_mul).round() as i64;
        state.uang -= living_cost;

        if state.day.is_multiple_of(7) && state.uang >= 0 && state.utang < 10_000_000 {
            state.stats.add(StatKey::Waras, 3);
            state.stats.add(StatKey::Kesehatan, 2);
        }
        if state.uang < 0 && state.stats.waras > 0 {
            state.stats.add(StatKey::Waras, -2);
        }

        // Bunga utang bulanan & cek promosi jika syarat terpenuhi (tanpa PHK/lamar/pinjol otomatis!).
        let mut promoted_to = None;
        if state.day.is_multiple_of(DAYS_PER_MONTH) && state.utang > 0 {
            let interest = (state.utang as f64 * PINJOL_INTEREST_MONTHLY).round() as i64;
            state.utang = state.utang.saturating_add(interest);
        }
        if worked && !state.is_finished() {
            promoted_to = self.try_promote(state);
        }

        let ending_id = evaluate_ending(state, self.content);
        if let Some(ref eid) = ending_id {
            state.ending_id = Some(eid.clone());
        }

        DayReport {
            day: state.day,
            wage_earned: actual_wage,
            living_cost,
            event_triggered: None,
            promoted_to,
            laid_off: false,
            ending_id,
        }
    }

    pub fn run_full(&mut self, bg_id: &str, strategy: Strategy, max_days: u32) -> RunState {
        let mut state = self.start_run(bg_id);
        for _ in 0..max_days {
            if state.is_finished() {
                break;
            }
            self.step_day(&mut state, strategy);
        }
        if state.ending_id.is_none() {
            state.ending_id = evaluate_ending(&state, self.content)
                .or_else(|| self.content.ending("pensiun_biasa").map(|e| e.id.clone()));
        }
        state
    }

    pub fn resolve_choice(&mut self, state: &mut RunState, ev: &Event, choice_idx: usize) {
        let Some(ch) = ev.choices.get(choice_idx) else {
            return;
        };
        if self.record_history {
            state
                .history
                .push(format!("h{}:{}:{}", state.day, ev.id, ch.id));
        }
        for eff in &ch.effects {
            self.apply_effect(state, eff);
        }
        if let Some(chance) = &ch.chance {
            let bonus = chance
                .skill
                .map(|s| state.skill(s) as f32 * chance.scale)
                .unwrap_or(0.0);
            let ok = self.rng.chance((chance.base + bonus).clamp(0.05, 0.95));
            if !ok {
                for eff in &ch.on_fail {
                    self.apply_effect(state, eff);
                }
            }
        }
        for sch in &ch.schedule {
            if self.rng.chance(sch.prob) {
                state.pending_events.push(Pending {
                    event_id: sch.event.clone(),
                    due_day: state.day + sch.in_days,
                });
            }
        }
    }

    fn apply_effect(&mut self, state: &mut RunState, eff: &Effect) {
        match eff {
            Effect::Uang { delta } => state.uang = state.uang.saturating_add(*delta),
            Effect::Utang { delta } => state.utang = (state.utang.saturating_add(*delta)).max(0),
            Effect::Stat { stat, delta } => state.stats.add(*stat, *delta),
            Effect::Skill { skill, delta } => state.gain_skill(*skill, *delta),
            Effect::Flag { name, delta } => state.add_flag(name, *delta),
            Effect::Fired => self.fire_player(state),
            Effect::SetJob { job } => {
                if self.content.job(job).is_some() {
                    state.job_id = job.clone();
                    state.tenure_days = 0;
                }
            }
            Effect::Hospital { cost, kesehatan } => {
                state.uang = state.uang.saturating_sub(*cost);
                state.stats.add(StatKey::Kesehatan, *kesehatan);
            }
            Effect::Schedule {
                event,
                in_days,
                prob,
            } => {
                if self.rng.chance(*prob) {
                    state.pending_events.push(Pending {
                        event_id: event.clone(),
                        due_day: state.day + in_days,
                    });
                }
            }
            Effect::Ending { id } => {
                if self.content.ending(id).is_some() {
                    state.ending_id = Some(id.clone());
                }
            }
        }
    }

    fn fire_player(&mut self, state: &mut RunState) {
        let fallback = self.content.entry_job().id.clone();
        if state.job_id != fallback {
            if self.record_history {
                state
                    .history
                    .push(format!("h{}:phk:{}", state.day, state.job_id));
            }
            state.job_id = fallback;
            state.tenure_days = 0;
            state.stats.add(StatKey::Waras, -8);
            state.stats.add(StatKey::NamaBaik, -5);
        }
    }

    fn train_support_skills(&mut self, state: &mut RunState, job_tier: u8) {
        // Kerja harian di kota juga perlahan mengasah skill pendukung (teknis/ilmu/dagang) saat naik tier
        if job_tier >= 2 && self.rng.chance(0.08) {
            state.gain_skill(Skill::Teknis, 1);
            state.gain_skill(Skill::Ngomong, 1);
        }
        if job_tier >= 3 && self.rng.chance(0.06) {
            state.gain_skill(Skill::Ilmu, 1);
            state.gain_skill(Skill::Dagang, 1);
        }
    }

    fn try_promote(&mut self, state: &mut RunState) -> Option<String> {
        let job = self.content.job(&state.job_id)?;
        for p in &job.leads_to {
            if state.tenure_days < p.min_tenure_days {
                continue;
            }
            if !meets_requirements(&p.requires, state) {
                continue;
            }
            let rel_bonus = (state.stats.relasi as f32) * 0.002;
            let rep_bonus = ((state.stats.nama_baik - 50) as f32) * 0.002;
            let prob = (p.chance + rel_bonus + rep_bonus).clamp(0.05, 0.90);
            if self.rng.chance(prob) {
                let next_job = p.job.clone();
                state.job_id = next_job.clone();
                state.tenure_days = 0;
                state.stats.add(StatKey::Waras, 6);
                if self.record_history {
                    state
                        .history
                        .push(format!("h{}:promosi:{next_job}", state.day));
                }
                return Some(next_job);
            }
        }
        None
    }

    /// Gunakan syarat dan bobot event yang sama untuk permainan interaktif.
    pub fn pick_random_event(&mut self, state: &RunState) -> Option<&Event> {
        let idx = self.pick_random_event_idx(state)?;
        self.content.events().get(idx)
    }

    fn pick_random_event_idx(&mut self, state: &RunState) -> Option<usize> {
        let cur_job = self.content.job(&state.job_id)?;
        let events = self.content.events();
        let mut total_w: u64 = 0;
        for e in events {
            if e.random && e.weight > 0 && cond_met(&e.when, state, &cur_job.track, cur_job.tier) {
                total_w += e.weight as u64;
            }
        }
        if total_w == 0 {
            return None;
        }
        let mut roll = self.rng.next_u64() % total_w;
        for (i, e) in events.iter().enumerate() {
            if e.random && e.weight > 0 && cond_met(&e.when, state, &cur_job.track, cur_job.tier) {
                let w = e.weight as u64;
                if roll < w {
                    return Some(i);
                }
                roll -= w;
            }
        }
        None
    }
}

fn cond_met(c: &Condition, state: &RunState, track: &str, tier: u8) -> bool {
    if !c.jobs.is_empty() && !c.jobs.iter().any(|j| j == &state.job_id) {
        return false;
    }
    if !c.tracks.is_empty() && !c.tracks.iter().any(|t| t == track) {
        return false;
    }
    if let Some(m) = c.tier_min
        && tier < m
    {
        return false;
    }
    if let Some(m) = c.tier_max
        && tier > m
    {
        return false;
    }
    if let Some(m) = c.min_day
        && state.day < m
    {
        return false;
    }
    if let Some(m) = c.uang_lt
        && state.uang >= m
    {
        return false;
    }
    if let Some(m) = c.uang_gt
        && state.uang <= m
    {
        return false;
    }
    if let Some(m) = c.utang_gt
        && state.utang <= m
    {
        return false;
    }
    if let Some(m) = c.nama_baik_lt
        && state.stats.nama_baik >= m
    {
        return false;
    }
    if let Some(m) = c.nama_baik_gt
        && state.stats.nama_baik <= m
    {
        return false;
    }
    if let Some(m) = c.nurani_lt
        && state.stats.nurani >= m
    {
        return false;
    }
    if let Some(m) = c.waras_lt
        && state.stats.waras >= m
    {
        return false;
    }
    if let Some(f) = &c.flag_required
        && state.flag(f) <= 0
    {
        return false;
    }
    if let Some(f) = &c.flag_absent
        && state.flag(f) > 0
    {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::ContentData;
    use crate::model::{Choice, Effect, EndingCategory, EndingDef, Event, JobNode};

    fn minimal_content() -> Content {
        Content::from_data(ContentData {
            jobs: vec![JobNode {
                id: "j0".into(),
                nama: "Parkir".into(),
                track: "t".into(),
                tier: 0,
                wage: 100_000,
                volatility: 0.0,
                energy: 20,
                stress: 1,
                main_skill: Skill::Fisik,
                public: true,
                layoff_monthly: 0.0,
                accident_daily: 0.0,
                requires: Default::default(),
                leads_to: vec![],
                entry: true,
            }],
            backgrounds: vec![Background {
                id: "b0".into(),
                nama: "Perantau".into(),
                uang: 50_000,
                utang: 0,
                skills: vec![],
                ijazah: false,
                nama_baik: 50,
                relasi: 10,
                nurani: 0,
            }],
            events: vec![Event {
                id: "e0".into(),
                text: "Ujian".into(),
                random: true,
                weight: 10,
                tags: vec![],
                when: Condition::default(),
                choices: vec![Choice {
                    id: "c0".into(),
                    text: "Ambil".into(),
                    effects: vec![Effect::Uang { delta: 999_999 }],
                    chance: None,
                    on_fail: vec![],
                    schedule: vec![],
                }],
            }],
            endings: vec![EndingDef {
                id: "pensiun".into(),
                nama: "Pensiun".into(),
                category: EndingCategory::Biasa,
                deskripsi: "Selesai".into(),
            }],
        })
        .expect("content valid")
    }

    #[test]
    fn interactive_events_require_eligible_day_flags_and_positive_weight() {
        let mut content = minimal_content();
        let event = &mut content.data.events[0];
        event.when.min_day = Some(5);
        event.when.flag_required = Some("izin".into());
        let mut sim = Sim::new(&content, 77);
        let mut state = sim.start_run("b0");
        assert!(sim.pick_random_event(&state).is_none());
        state.day = 5;
        assert!(sim.pick_random_event(&state).is_none());
        state.add_flag("izin", 1);
        assert_eq!(sim.pick_random_event(&state).unwrap().id, "e0");
        content.data.events[0].weight = 0;
        assert!(Sim::new(&content, 77).pick_random_event(&state).is_none());
    }

    #[test]
    fn interactive_day_pays_zero_when_no_work() {
        let c = minimal_content();
        let mut sim = Sim::new(&c, 42);
        let mut state = sim.start_run("b0");
        let start_uang = state.uang;
        let report = sim.step_day_interactive(&mut state, 0.0);
        assert_eq!(report.wage_earned, 0);
        assert_eq!(state.tenure_days, 0);
        assert_eq!(state.uang, start_uang - report.living_cost);
    }

    #[test]
    fn interactive_day_scales_pay_and_never_auto_picks_events_or_pinjol() {
        let c = minimal_content();
        let mut sim = Sim::new(&c, 77);
        let mut state = sim.start_run("b0");
        state.uang = -10_000;
        let report = sim.step_day_interactive(&mut state, 0.5);
        assert!(report.wage_earned > 40_000 && report.wage_earned < 70_000);
        assert!(report.event_triggered.is_none());
        assert_eq!(
            state.utang, 0,
            "interactive mode must never auto-take pinjol"
        );
        assert!(
            state.history.is_empty(),
            "interactive mode must never auto-pick choices"
        );
    }
}
