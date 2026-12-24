//! Strategi bot untuk `balance-sim` (aman, nekat, moral, rakus, acak).
//! Tidak dipakai saat pemain manusia bermain langsung.

use crate::content::Content;
use crate::loker::Listing;
use crate::model::Event;
use crate::rng::Rng;
use crate::sim::RunState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    Aman,
    Nekat,
    Moral,
    Rakus,
    Acak,
}

impl Strategy {
    pub const ALL: [Strategy; 5] = [
        Strategy::Aman,
        Strategy::Nekat,
        Strategy::Moral,
        Strategy::Rakus,
        Strategy::Acak,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Strategy::Aman => "aman",
            Strategy::Nekat => "nekat",
            Strategy::Moral => "moral",
            Strategy::Rakus => "rakus",
            Strategy::Acak => "acak",
        }
    }

    pub fn pick_choice(self, ev: &Event, rng: &mut Rng) -> usize {
        if ev.choices.len() <= 1 {
            return 0;
        }
        match self {
            Strategy::Acak => (rng.next_u64() as usize) % ev.choices.len(),
            Strategy::Moral => {
                // Cenderung pilih opsi tanpa risiko turun nurani / tanpa efek flag korupsi.
                ev.choices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, ch)| {
                        let mut score = 0i32;
                        for eff in &ch.effects {
                            match eff {
                                crate::model::Effect::Stat {
                                    stat: crate::model::StatKey::Nurani,
                                    delta,
                                } => score += *delta * 3,
                                crate::model::Effect::Flag { name, delta }
                                    if name.contains("korupsi") || name.contains("suap") =>
                                {
                                    score -= *delta * 20;
                                }
                                _ => {}
                            }
                        }
                        if ch.chance.is_some() {
                            score -= 5;
                        }
                        score
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            }
            Strategy::Rakus => {
                // Mengejar uang tertinggi atau opsi dengan flag korupsi/cepat kaya.
                ev.choices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, ch)| {
                        let mut score = 0i64;
                        for eff in &ch.effects {
                            match eff {
                                crate::model::Effect::Uang { delta } => score += *delta,
                                crate::model::Effect::Flag { name, delta }
                                    if name.contains("korupsi") || name.contains("suap") =>
                                {
                                    score += (*delta as i64) * 500_000;
                                }
                                _ => {}
                            }
                        }
                        score
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            }
            Strategy::Aman => {
                // Hindari opsi berpeluang gagal tinggi & jaga nama baik/kesehatan.
                ev.choices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, ch)| {
                        let mut score = 0i32;
                        if ch.chance.is_some() {
                            score -= 30;
                        }
                        for eff in &ch.effects {
                            match eff {
                                crate::model::Effect::Stat {
                                    stat: crate::model::StatKey::Kesehatan,
                                    delta,
                                } => score += *delta * 3,
                                crate::model::Effect::Stat {
                                    stat: crate::model::StatKey::NamaBaik,
                                    delta,
                                } => score += *delta * 2,
                                crate::model::Effect::Utang { delta } => {
                                    score -= (*delta / 100_000) as i32
                                }
                                _ => {}
                            }
                        }
                        score
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            }
            Strategy::Nekat => {
                // Suka ambil opsi berisiko / peluang.
                ev.choices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, ch)| if ch.chance.is_some() { 10 } else { 0 })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            }
        }
    }

    pub fn should_apply_listing(
        self,
        state: &RunState,
        listing: &Listing,
        content: &Content,
    ) -> bool {
        let current_wage = content.job(&state.job_id).map(|j| j.wage).unwrap_or(0);
        // Jika ada petunjuk scam yang terlihat: Aman & Moral menghindari; Nekat tetap tergiur.
        if listing.visible_hint.is_some() {
            return matches!(self, Strategy::Nekat);
        }
        match self {
            Strategy::Aman | Strategy::Moral => {
                // Hanya pindah jika gaji jauh lebih tinggi & tidak tergesa-gesa
                listing.advertised_wage >= (current_wage * 15) / 10 && state.tenure_days >= 150
            }
            Strategy::Rakus | Strategy::Nekat => listing.advertised_wage > current_wage,
            Strategy::Acak => listing.advertised_wage >= current_wage && state.tenure_days >= 90,
        }
    }

    pub fn wants_pinjol_when_broke(self, state: &RunState) -> bool {
        if state.uang >= 0 {
            return false;
        }
        match self {
            Strategy::Aman | Strategy::Moral => state.uang < -400_000 && state.utang < 5_000_000,
            Strategy::Rakus | Strategy::Nekat | Strategy::Acak => state.utang < 80_000_000,
        }
    }
}
