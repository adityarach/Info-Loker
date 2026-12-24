//! Validator otomatis S10 (docs/05 §5.8):
//! - Cek anggaran segitiga per chunk & geometri NaN/degenerate.
//! - Cek kebocoran nama nyata di manifest maupun seluruh chunk keluaran.

use crate::anonymize::scan_text_for_leaks;
use crate::model::{BakedChunk, PackConfig, PackManifest};

#[derive(Clone, Debug)]
pub struct ValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub total_triangles: usize,
    pub total_buildings: usize,
    pub total_road_segments: usize,
    pub total_slots: usize,
    pub forbidden_leaks: Vec<String>,
}

impl ValidationReport {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty() && self.forbidden_leaks.is_empty()
    }
}

pub fn validate_pack(
    chunks: &[BakedChunk],
    cfg: &PackConfig,
    forbidden_names: &[String],
) -> ValidationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut total_triangles = 0usize;
    let mut total_buildings = 0usize;
    let mut total_road_segments = 0usize;
    let mut total_slots = 0usize;
    let mut forbidden_leaks = Vec::new();

    if chunks.is_empty() {
        errors.push("Pack tidak menghasilkan satu pun chunk".into());
    }

    for ch in chunks {
        let tris = ch.buildings.triangle_count() + ch.roads.triangle_count();
        total_triangles += tris;
        total_buildings += ch.building_count;
        total_road_segments += ch.road_segment_count;
        total_slots += ch.slots.len();

        if tris > cfg.max_triangles_per_chunk {
            errors.push(format!(
                "Chunk ({}, {}) melebihi anggaran segitiga: {tris} > {}",
                ch.cx, ch.cz, cfg.max_triangles_per_chunk
            ));
        }

        // Cek nilai NaN / Inf pada posisi vertex
        for pos in ch
            .buildings
            .positions
            .iter()
            .chain(ch.roads.positions.iter())
        {
            if !pos[0].is_finite() || !pos[1].is_finite() || !pos[2].is_finite() {
                errors.push(format!("Vertex non-finite di chunk ({}, {})", ch.cx, ch.cz));
                break;
            }
        }

        // Cek kebocoran nama nyata di label jalan & slot
        for label in ch
            .road_labels
            .iter()
            .chain(ch.slots.iter().map(|s| &s.label))
        {
            let hits = scan_text_for_leaks(label, forbidden_names);
            forbidden_leaks.extend(hits);
        }
    }

    forbidden_leaks.sort();
    forbidden_leaks.dedup();

    if total_slots == 0 {
        warnings.push("Tidak ada slot gameplay (POI) yang terpetakan dari pack ini".into());
    }

    ValidationReport {
        errors,
        warnings,
        total_triangles,
        total_buildings,
        total_road_segments,
        total_slots,
        forbidden_leaks,
    }
}

pub fn build_manifest(
    cfg: &PackConfig,
    chunk_files: Vec<String>,
    report: &ValidationReport,
    dropped_tags: usize,
) -> PackManifest {
    PackManifest {
        schema_version: 1,
        pack_id: cfg.id.clone(),
        display_name: cfg.display_name.clone(),
        attribution: "© OpenStreetMap contributors".into(),
        license: "ODbL 1.0 (https://www.openstreetmap.org/copyright)".into(),
        seed: cfg.seed,
        chunk_size_m: cfg.chunk_size_m as f32,
        chunk_files,
        total_buildings: report.total_buildings,
        total_road_segments: report.total_road_segments,
        total_triangles: report.total_triangles,
        total_slots: report.total_slots,
        anonymization_dropped_tags: dropped_tags,
        forbidden_leaks: report.forbidden_leaks.clone(),
    }
}
