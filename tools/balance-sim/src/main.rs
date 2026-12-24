//! Simulator keseimbangan Monte-Carlo (Blueprint §J.9).
//! Menjalankan ribuan "kehidupan" headless untuk memeriksa anggaran distribusi ending:
//! Puncak <= 35%, Mapan ~30%, Biasa ~15%, Gagal >= 20%, Absurd ~5%.

use il_content::load_vertical_slice;
use il_core::EndingCategory;
use il_core::ending::DAYS_PER_YEAR;
use il_core::policy::Strategy;
use il_core::sim::Sim;
use std::collections::BTreeMap;

const RUNS_PER_COMBO: u64 = 1_000;
const MAX_DAYS: u32 = 45 * DAYS_PER_YEAR;

fn main() {
    let content = load_vertical_slice().unwrap_or_else(|errs| {
        for e in errs {
            eprintln!("ERR konten: {e}");
        }
        std::process::exit(1);
    });

    let mut total_runs: u64 = 0;
    let mut cat_counts: BTreeMap<&'static str, u64> = BTreeMap::new();
    let mut ending_counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut total_days: u64 = 0;
    let mut peak_job_counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut strat_cats: BTreeMap<&'static str, BTreeMap<&'static str, u64>> = BTreeMap::new();

    for (bg_i, bg) in content.backgrounds().iter().enumerate() {
        for (st_i, &strategy) in Strategy::ALL.iter().enumerate() {
            for r in 0..RUNS_PER_COMBO {
                let seed = 0x10_000 * (bg_i as u64 + 1) + 0x100 * (st_i as u64 + 1) + r;
                let mut sim = Sim::new(&content, seed).with_history(false);
                let state = sim.run_full(&bg.id, strategy, MAX_DAYS);

                total_runs += 1;
                total_days += state.day as u64;
                *peak_job_counts.entry(state.job_id.clone()).or_insert(0) += 1;

                let eid = state.ending_id.unwrap_or_else(|| "pensiun_biasa".into());
                *ending_counts.entry(eid.clone()).or_insert(0) += 1;

                let cat = content
                    .ending(&eid)
                    .map(|e| e.category)
                    .unwrap_or(EndingCategory::Biasa);
                let key = match cat {
                    EndingCategory::Puncak => "puncak",
                    EndingCategory::Mapan => "mapan",
                    EndingCategory::Biasa => "biasa",
                    EndingCategory::Gagal => "gagal",
                    EndingCategory::Moral => "moral",
                    EndingCategory::Absurd => "absurd",
                };
                *cat_counts.entry(key).or_insert(0) += 1;
                *strat_cats
                    .entry(strategy.name())
                    .or_default()
                    .entry(key)
                    .or_insert(0) += 1;
            }
        }
    }

    let pct = |n: u64| (n as f64) * 100.0 / (total_runs as f64);
    println!("=== INFO LOKER balance-sim ===");
    println!("Total simulasi : {total_runs}");
    println!(
        "Rata-rata usia : {:.1} tahun ({:.0} hari)",
        18.0 + (total_days as f64 / total_runs as f64) / 360.0,
        total_days as f64 / total_runs as f64
    );
    println!("\nDistribusi Kategori Ending:");
    for k in ["puncak", "mapan", "biasa", "gagal", "moral", "absurd"] {
        let n = *cat_counts.get(k).unwrap_or(&0);
        println!("  {k:<8}: {n:>6} ({:>5.1}%)", pct(n));
    }

    println!("\nEnding Teratas:");
    let mut sorted_endings: Vec<_> = ending_counts.into_iter().collect();
    sorted_endings.sort_by_key(|a| std::cmp::Reverse(a.1));
    for (id, n) in sorted_endings {
        println!("  {id:<26}: {n:>6} ({:>5.1}%)", pct(n));
    }

    println!("\nPekerjaan Akhir Teratas:");
    let mut sorted_jobs: Vec<_> = peak_job_counts.into_iter().collect();
    sorted_jobs.sort_by_key(|a| std::cmp::Reverse(a.1));
    for (id, n) in sorted_jobs.into_iter().take(8) {
        println!("  {id:<26}: {n:>6} ({:>5.1}%)", pct(n));
    }

    println!("\nDistribusi per Strategi:");
    let per_strat = (RUNS_PER_COMBO * content.backgrounds().len() as u64) as f64;
    for st in Strategy::ALL {
        let m = strat_cats.get(st.name()).unwrap();
        let sp = |k| (*m.get(k).unwrap_or(&0) as f64) * 100.0 / per_strat;
        println!(
            "  {:<6}: puncak {:4.1}% | mapan {:4.1}% | biasa {:4.1}% | gagal {:4.1}% | moral {:4.1}% | absurd {:4.1}%",
            st.name(),
            sp("puncak"),
            sp("mapan"),
            sp("biasa"),
            sp("gagal"),
            sp("moral"),
            sp("absurd"),
        );
    }

    let puncak_pct = pct(*cat_counts.get("puncak").unwrap_or(&0));
    let gagal_moral_pct =
        pct(*cat_counts.get("gagal").unwrap_or(&0) + *cat_counts.get("moral").unwrap_or(&0));
    println!("\nCek Anggaran Blueprint §C.7:");
    println!(
        "  Puncak <= 35%       : {:>5.1}%  {}",
        puncak_pct,
        if puncak_pct <= 35.0 {
            "OK"
        } else {
            "PERLU TUNING"
        }
    );
    println!(
        "  Gagal+Moral >= 20%  : {:>5.1}%  {}",
        gagal_moral_pct,
        if gagal_moral_pct >= 20.0 {
            "OK"
        } else {
            "PERLU TUNING"
        }
    );
}
