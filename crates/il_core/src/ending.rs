//! Evaluasi kondisi ending (puncak, mapan, gagal, moral, absurd, pensiun).

use crate::content::Content;
use crate::sim::RunState;

/// Maksimal usia pensiun (hari dari usia 18: 42 tahun * 360 hari = 15120 hari).
/// Untuk simulasi cepat dan pace run, 1 bulan = 30 hari, 1 tahun = 360 hari.
pub const START_AGE: u32 = 18;
pub const RETIRE_AGE: u32 = 60;
pub const DAYS_PER_MONTH: u32 = 30;
pub const DAYS_PER_YEAR: u32 = 360;

/// Cek apakah kondisi ending otomatis tercapai pada akhir hari.
pub fn evaluate_ending(state: &RunState, content: &Content) -> Option<String> {
    if let Some(id) = &state.ending_id {
        return Some(id.clone());
    }

    // Gagal kesehatan fatal
    if state.stats.kesehatan <= 0 {
        return pick_existing(content, &["sakit_parah", "bangkrut"]);
    }

    // Terlilit pinjol / utang ekstrem
    if state.utang >= 60_000_000 && state.stats.waras <= 35 {
        return pick_existing(content, &["terlilit_pinjol", "bangkrut_total"]);
    }
    if state.uang <= -40_000_000 {
        return pick_existing(content, &["bangkrut_total", "terlilit_pinjol"]);
    }

    // Burnout ekstrem
    if state.stats.waras <= 0 {
        return pick_existing(content, &["burnout_berat", "terlilit_pinjol"]);
    }

    // Hukum / korupsi terbongkar berdasarkan flag & nurani
    let curang = state.flag("skandal_korupsi");
    if curang >= 3 && state.stats.nurani <= -30 {
        return pick_existing(content, &["tertangkap_korupsi"]);
    }

    // Puncak karier tambang jika bertahan lama & uang cukup
    let job = content.job(&state.job_id);
    if let Some(j) = job {
        if j.id == "bos_tambang" && state.tenure_days >= 360 {
            if state.flag("demo_warga") >= 2 && state.stats.nama_baik < 35 {
                return pick_existing(content, &["bangkrut_tambang"]);
            }
            if state.uang >= 200_000_000 {
                return pick_existing(content, &["bos_tambang_disegani"]);
            }
        }
        if j.id == "pemilik_rental" && state.tenure_days >= 540 && state.uang >= 120_000_000 {
            return pick_existing(content, &["pemilik_rental_sukses"]);
        }
    }

    // Ending absurd/rahasia: tertipu terlalu sering sampai viral (peluang kecil & lucu)
    if state.flag("kena_scam") >= 10 && state.day >= 1080 {
        return pick_existing(content, &["korban_loker_palsu"]);
    }

    // Pensiun saat mencapai usia 60
    if state.age() >= RETIRE_AGE {
        return Some(classify_retirement(state, content));
    }

    None
}

fn classify_retirement(state: &RunState, content: &Content) -> String {
    let tier = content.job(&state.job_id).map(|j| j.tier).unwrap_or(0);
    if tier >= 4 && state.uang >= 100_000_000 {
        return pick_existing(content, &["bos_tambang_disegani", "pensiun_mapan"])
            .unwrap_or_else(|| "pensiun_biasa".into());
    }
    if tier >= 4 && state.uang < 20_000_000 {
        return pick_existing(content, &["bangkrut_tambang", "pensiun_biasa"])
            .unwrap_or_else(|| "pensiun_biasa".into());
    }
    if state.utang > 20_000_000 && state.utang > state.uang {
        return pick_existing(content, &["terlilit_pinjol", "pensiun_biasa"])
            .unwrap_or_else(|| "pensiun_biasa".into());
    }
    if state.job_id == "supir_ambulans" && state.stats.nurani >= 40 && state.stats.nama_baik >= 65 {
        return pick_existing(content, &["pahlawan_ambulans", "pensiun_mapan"])
            .unwrap_or_else(|| "pensiun_biasa".into());
    }
    if state.job_id == "juru_parkir_resmi" && state.stats.relasi >= 70 {
        return pick_existing(content, &["bos_parkir_kota", "pensiun_mapan"])
            .unwrap_or_else(|| "pensiun_biasa".into());
    }
    if tier >= 2 && state.uang >= 40_000_000 {
        return pick_existing(content, &["pensiun_mapan", "pensiun_biasa"])
            .unwrap_or_else(|| "pensiun_biasa".into());
    }
    if state.flag("kena_scam") >= 4 {
        return pick_existing(content, &["korban_loker_palsu", "pensiun_biasa"])
            .unwrap_or_else(|| "pensiun_biasa".into());
    }
    pick_existing(content, &["pensiun_biasa"]).unwrap_or_else(|| {
        content
            .endings()
            .first()
            .map(|e| e.id.clone())
            .unwrap_or_default()
    })
}

fn pick_existing(content: &Content, ids: &[&str]) -> Option<String> {
    ids.iter()
        .find(|id| content.ending(id).is_some())
        .map(|s| (*s).to_string())
}
