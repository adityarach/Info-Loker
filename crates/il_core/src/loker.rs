//! Papan Info Loker: daftar lowongan asli vs loker palsu (scam), sumber, dan rumus lamaran.
//! Sesuai Blueprint §C.3 & §C.4 (peluang selalu di-clamp ke [5%, 95%]).

use crate::content::Content;
use crate::model::{JobNode, Requirements, Skill, StatKey};
use crate::rng::Rng;
use crate::sim::RunState;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LokerSource {
    PapanTiang,
    GrupChat,
    OrangDalam,
}

/// 6 pola penipuan loker sesuai Blueprint §C.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScamPattern {
    BayarAdminDulu,
    GajiTidakMasukAkal,
    MintaKtpOtp,
    LokasiKabur,
    TekananTransfer,
    SkemaRekrutPiramida,
}

impl ScamPattern {
    pub const ALL: [ScamPattern; 6] = [
        ScamPattern::BayarAdminDulu,
        ScamPattern::GajiTidakMasukAkal,
        ScamPattern::MintaKtpOtp,
        ScamPattern::LokasiKabur,
        ScamPattern::TekananTransfer,
        ScamPattern::SkemaRekrutPiramida,
    ];

    pub fn red_flag_hint(self) -> &'static str {
        match self {
            ScamPattern::BayarAdminDulu => "Minta biaya administrasi/seragam sebelum mulai kerja",
            ScamPattern::GajiTidakMasukAkal => {
                "Gaji terlalu tinggi untuk syarat 'tanpa pengalaman'"
            }
            ScamPattern::MintaKtpOtp => "Wawancara hanya via chat dan meminta foto KTP/kode OTP",
            ScamPattern::LokasiKabur => {
                "Alamat kantor kabur atau janji penempatan luar negeri tak jelas"
            }
            ScamPattern::TekananTransfer => {
                "Mendesak transfer hari ini karena 'kuota tinggal 2 orang'"
            }
            ScamPattern::SkemaRekrutPiramida => {
                "Menjanjikan bonus besar tiap berhasil merekrut orang baru"
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listing {
    pub id: u64,
    pub source: LokerSource,
    /// ID pekerjaan tujuan bila asli; untuk scam berisi label posisi umpan.
    pub job_id: String,
    pub title: String,
    pub advertised_wage: i64,
    pub scam: Option<ScamPattern>,
    /// Petunjuk bahaya yang terungkap tergantung skill Jeli pemain.
    pub visible_hint: Option<String>,
    pub expires_day: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ApplyOutcome {
    Accepted {
        job_id: String,
    },
    Rejected {
        reason: String,
        chance: f32,
    },
    Scammed {
        pattern: ScamPattern,
        uang_hilang: i64,
        pinjol_hantu: i64,
    },
}

/// Cek apakah seluruh syarat terpenuhi dan hitung rasio keterpenuhan [0, 1].
pub fn requirements_ratio(req: &Requirements, state: &RunState) -> f32 {
    let mut total = 0usize;
    let mut met = 0usize;

    for s in &req.skills {
        total += 1;
        if state.skill(s.skill) >= s.min {
            met += 1;
        }
    }
    if req.nama_baik > 0 {
        total += 1;
        if state.stats.nama_baik >= req.nama_baik {
            met += 1;
        }
    }
    if req.relasi > 0 {
        total += 1;
        if state.stats.relasi >= req.relasi {
            met += 1;
        }
    }
    if req.ijazah {
        total += 1;
        if state.ijazah {
            met += 1;
        }
    }

    if total == 0 {
        1.0
    } else {
        met as f32 / total as f32
    }
}

pub fn meets_requirements(req: &Requirements, state: &RunState) -> bool {
    (requirements_ratio(req, state) - 1.0).abs() < f32::EPSILON
}

/// Rumus peluang diterima (Blueprint §C.4): selalu di-clamp ke [0.05, 0.95].
pub fn accept_chance(job: &JobNode, state: &RunState, source: LokerSource) -> f32 {
    let req_ratio = requirements_ratio(&job.requires, state);
    let relasi = state.stats.relasi as f32 / 100.0;
    let ngomong = state.skill(Skill::Ngomong) as f32 / 100.0;
    let nama = state.stats.nama_baik as f32 / 100.0;
    let source_bonus = match source {
        LokerSource::OrangDalam => 0.18,
        LokerSource::PapanTiang => 0.0,
        LokerSource::GrupChat => -0.04,
    };

    let score = 0.50 * req_ratio + 0.18 * relasi + 0.17 * ngomong + 0.15 * nama + source_bonus;
    score.clamp(0.05, 0.95)
}

/// Generate papan loker baru untuk hari ini.
/// Tingkat scam ±15–25% di papan/grup chat; lebih rendah di jalur orang dalam.
pub fn generate_listings(
    state: &RunState,
    content: &Content,
    rng: &mut Rng,
    count: usize,
) -> Vec<Listing> {
    let mut candidates: Vec<&JobNode> = content
        .jobs()
        .iter()
        .filter(|j| j.public || j.entry)
        .collect();
    if candidates.is_empty() {
        return Vec::new();
    }

    let jeli = state.skill(Skill::Jeli);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let source = match rng.next_u64() % 10 {
            0..=4 => LokerSource::PapanTiang,
            5..=7 => LokerSource::GrupChat,
            _ => {
                if state.stats.relasi >= 25 {
                    LokerSource::OrangDalam
                } else {
                    LokerSource::GrupChat
                }
            }
        };
        let scam_prob = match source {
            LokerSource::PapanTiang => 0.18,
            LokerSource::GrupChat => 0.25,
            LokerSource::OrangDalam => 0.06,
        };
        // Acak tanpa pengulangan sampai semua jenis pekerjaan publik terpakai.
        let remaining = candidates.len() - i % candidates.len();
        let selected = (rng.next_u64() as usize) % remaining;
        candidates.swap(selected, remaining - 1);
        let job = candidates[remaining - 1];
        let is_scam = rng.chance(scam_prob);
        let scam = if is_scam {
            Some(ScamPattern::ALL[(rng.next_u64() as usize) % ScamPattern::ALL.len()])
        } else {
            None
        };

        let advertised_wage = match scam {
            Some(ScamPattern::GajiTidakMasukAkal) => job.wage.saturating_mul(3),
            Some(_) => job.wage + (job.wage / 3),
            None => job.wage,
        };

        // Skill Jeli membuka petunjuk scam sebelum melamar.
        let detect_chance = (0.20 + jeli as f32 * 0.008).clamp(0.20, 0.92);
        let visible_hint = scam.and_then(|p| {
            if rng.chance(detect_chance) {
                Some(p.red_flag_hint().to_string())
            } else {
                None
            }
        });

        out.push(Listing {
            id: (state.day as u64) * 100 + i as u64,
            source,
            job_id: job.id.clone(),
            title: job.nama.clone(),
            advertised_wage,
            scam,
            visible_hint,
            expires_day: state.day + 3,
        });
    }
    out
}

/// Terapkan lamaran ke state pemain.
pub fn apply_listing(
    state: &mut RunState,
    listing: &Listing,
    content: &Content,
    rng: &mut Rng,
) -> ApplyOutcome {
    if let Some(pattern) = listing.scam {
        // Skill Jeli yang tinggi masih memberi kesempatan sadar sebelum transfer/serah KTP.
        let dodge_prob = (state.skill(Skill::Jeli) as f32 * 0.006).clamp(0.05, 0.55);
        if rng.chance(dodge_prob) {
            state.gain_skill(Skill::Jeli, 2);
            return ApplyOutcome::Rejected {
                reason: "Kecurigaan terbukti, kamu batal melamar di menit akhir".into(),
                chance: 0.0,
            };
        }

        let (uang_hilang, pinjol_hantu) = match pattern {
            ScamPattern::BayarAdminDulu | ScamPattern::TekananTransfer => {
                (rng.range_i64(150_000, 750_000), 0)
            }
            ScamPattern::MintaKtpOtp => (
                rng.range_i64(50_000, 200_000),
                rng.range_i64(1_500_000, 4_500_000),
            ),
            ScamPattern::SkemaRekrutPiramida => (rng.range_i64(300_000, 1_200_000), 0),
            ScamPattern::GajiTidakMasukAkal | ScamPattern::LokasiKabur => {
                (rng.range_i64(100_000, 400_000), 0)
            }
        };

        state.uang -= uang_hilang;
        state.utang += pinjol_hantu;
        state.stats.add(StatKey::Waras, -12);
        state.stats.add(StatKey::NamaBaik, -5);
        state.gain_skill(Skill::Jeli, 4); // Belajar dari pengalaman pahit
        state.add_flag("kena_scam", 1);
        state
            .history
            .push(format!("h{}:kena_scam:{pattern:?}", state.day));
        return ApplyOutcome::Scammed {
            pattern,
            uang_hilang,
            pinjol_hantu,
        };
    }

    let Some(job) = content.job(&listing.job_id) else {
        return ApplyOutcome::Rejected {
            reason: "Lowongan sudah ditutup".into(),
            chance: 0.0,
        };
    };
    let chance = accept_chance(job, state, listing.source);
    if rng.chance(chance) {
        state.job_id = job.id.clone();
        state.tenure_days = 0;
        state.stats.add(StatKey::Waras, 4);
        state
            .history
            .push(format!("h{}:diterima:{}", state.day, job.id));
        ApplyOutcome::Accepted {
            job_id: job.id.clone(),
        }
    } else {
        state.stats.add(StatKey::Waras, -2);
        ApplyOutcome::Rejected {
            reason: "Belum sesuai kriteria perusahaan".into(),
            chance,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::ContentData;
    use crate::model::{Background, EndingCategory, EndingDef, SkillReq};

    fn test_content() -> Content {
        Content::from_data(ContentData {
            jobs: vec![
                JobNode {
                    id: "parkir".into(),
                    nama: "Tukang Parkir".into(),
                    track: "t".into(),
                    tier: 0,
                    wage: 80_000,
                    volatility: 0.1,
                    energy: 25,
                    stress: 1,
                    main_skill: Skill::Fisik,
                    public: true,
                    layoff_monthly: 0.01,
                    accident_daily: 0.0,
                    requires: Default::default(),
                    leads_to: vec![],
                    entry: true,
                },
                JobNode {
                    id: "tambang".into(),
                    nama: "Supir Truk".into(),
                    track: "t".into(),
                    tier: 2,
                    wage: 350_000,
                    volatility: 0.05,
                    energy: 35,
                    stress: 3,
                    main_skill: Skill::Nyetir,
                    public: true,
                    layoff_monthly: 0.03,
                    accident_daily: 0.004,
                    requires: Requirements {
                        skills: vec![SkillReq {
                            skill: Skill::Nyetir,
                            min: 40,
                        }],
                        nama_baik: 40,
                        relasi: 20,
                        ijazah: false,
                    },
                    leads_to: vec![],
                    entry: false,
                },
            ],
            backgrounds: vec![Background {
                id: "bg".into(),
                nama: "BG".into(),
                uang: 500_000,
                utang: 0,
                skills: vec![],
                ijazah: false,
                nama_baik: 50,
                relasi: 10,
                nurani: 0,
            }],
            events: vec![],
            endings: vec![EndingDef {
                id: "pensiun_biasa".into(),
                nama: "Pensiun".into(),
                category: EndingCategory::Biasa,
                deskripsi: "-".into(),
            }],
        })
        .unwrap()
    }

    #[test]
    fn board_cycles_through_available_jobs_before_repeating() {
        let c = test_content();
        let s = RunState::new(c.background("bg").unwrap(), c.entry_job().id.clone());
        for seed in 0..100 {
            let listings = generate_listings(&s, &c, &mut Rng::new(seed), 4);
            assert_ne!(listings[0].job_id, listings[1].job_id);
            assert_ne!(listings[2].job_id, listings[3].job_id);
        }
    }

    #[test]
    fn accept_chance_is_clamped() {
        let c = test_content();
        let mut s = RunState::new(c.background("bg").unwrap(), c.entry_job().id.clone());
        let job = c.job("tambang").unwrap();
        let low = accept_chance(job, &s, LokerSource::GrupChat);
        assert!((0.05..=0.95).contains(&low));

        s.set_skill(Skill::Ngomong, 100);
        s.set_skill(Skill::Nyetir, 100);
        s.stats.nama_baik = 100;
        s.stats.relasi = 100;
        let high = accept_chance(job, &s, LokerSource::OrangDalam);
        assert!((0.05..=0.95).contains(&high));
        assert!(high > low);
    }

    #[test]
    fn scam_ktp_adds_pinjol_debt_and_flag() {
        let c = test_content();
        let mut s = RunState::new(c.background("bg").unwrap(), c.entry_job().id.clone());
        s.set_skill(Skill::Jeli, 0);
        let listing = Listing {
            id: 1,
            source: LokerSource::GrupChat,
            job_id: "tambang".into(),
            title: "Admin Gaji Fantastis".into(),
            advertised_wage: 999_000,
            scam: Some(ScamPattern::MintaKtpOtp),
            visible_hint: None,
            expires_day: 5,
        };
        let mut rng = Rng::new(99);
        let out = apply_listing(&mut s, &listing, &c, &mut rng);
        match out {
            ApplyOutcome::Scammed { pinjol_hantu, .. } => {
                assert!(pinjol_hantu > 0);
                assert_eq!(s.flag("kena_scam"), 1);
            }
            ApplyOutcome::Rejected { .. } => {
                // Peluang kecil sadar di menit akhir tetap sah
                assert_eq!(s.flag("kena_scam"), 0);
            }
            ApplyOutcome::Accepted { .. } => panic!("scam tidak boleh diterima jadi kerja asli"),
        }
    }
}
