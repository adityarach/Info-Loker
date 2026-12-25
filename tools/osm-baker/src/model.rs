//! Model data internal untuk pipeline `osm-baker`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeoBbox {
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64,
    pub max_lon: f64,
}

impl GeoBbox {
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        lat >= self.min_lat && lat <= self.max_lat && lon >= self.min_lon && lon <= self.max_lon
    }

    pub fn center(&self) -> (f64, f64) {
        (
            (self.min_lat + self.max_lat) * 0.5,
            (self.min_lon + self.max_lon) * 0.5,
        )
    }
}

/// Konfigurasi Region Pack (format JSON agar minim dependensi).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PackConfig {
    pub id: String,
    pub display_name: String,
    pub bbox: GeoBbox,
    pub seed: u64,
    pub chunk_size_m: f64,
    /// Transformasi kolase (docs/05 §5.3) agar tata ruang tak identik orientasinya.
    pub rotate_deg: f64,
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub shift_x: f64,
    pub shift_y: f64,
    /// Toleransi penyederhanaan footprint/polyline (meter).
    pub simplify_tolerance_m: f64,
    /// Batas anggaran segitiga per chunk (mobile menengah).
    pub max_triangles_per_chunk: usize,
    /// Nama nyata tambahan yang wajib diblokir selain daftar dari sumber OSM.
    #[serde(default)]
    pub extra_forbidden_names: Vec<String>,
}

/// Elemen mentah setelah proyeksi ke koordinat meter lokal (sebelum/sesudah anonimisasi).
#[derive(Clone, Debug, Default)]
pub struct RawMap {
    pub roads: Vec<RawRoad>,
    pub buildings: Vec<RawBuilding>,
    pub lands: Vec<RawLand>,
    pub pois: Vec<RawPoi>,
    /// Seluruh nilai teks `name*`/`brand`/`operator` yang ditemukan di sumber (untuk uji anti-bocor).
    pub source_names: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct RawRoad {
    pub points: Vec<Vec2>,
    pub tags: BTreeMap<String, String>,
    pub fictional_name: Option<String>,
}

#[derive(Clone, Debug)]
pub struct RawBuilding {
    /// Ring luar tertutup (minimal 3 titik unik).
    pub outer: Vec<Vec2>,
    pub holes: Vec<Vec<Vec2>>,
    pub tags: BTreeMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct RawLand {
    pub outer: Vec<Vec2>,
    pub kind: LandKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandKind {
    Water,
    Park,
    Residential,
    Commercial,
    Industrial,
    Farmland,
    Mine,
}

#[derive(Clone, Debug)]
pub struct RawPoi {
    pub pos: Vec2,
    pub tags: BTreeMap<String, String>,
    pub fictional_name: Option<String>,
}

/// Peran gameplay hasil pemetaan semantik tag OSM (docs/05 §5.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    Parking,
    Terminal,
    Market,
    Hospital,
    Industrial,
    Mine,
    Farmland,
    Residential,
    InfoLokerBoard,
    SensitiveGeneric,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeshData {
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn push_tri(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
        let base = self.positions.len() as u32;
        self.positions.push(a);
        self.positions.push(b);
        self.positions.push(c);
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    pub fn push_quad(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]) {
        let base = self.positions.len() as u32;
        self.positions.push(a);
        self.positions.push(b);
        self.positions.push(c);
        self.positions.push(d);
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

impl Default for MeshData {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameplaySlot {
    pub kind: SlotKind,
    pub pos: [f32; 3],
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildingBox {
    pub min_x: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_z: f32,
    pub height: f32,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoadPath {
    pub points: Vec<[f32; 2]>,
    pub width: f32,
    pub class: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BakedChunk {
    pub cx: i32,
    pub cz: i32,
    pub size_m: f32,
    pub buildings: MeshData,
    pub roads: MeshData,
    #[serde(default)]
    pub building_boxes: Vec<BuildingBox>,
    #[serde(default)]
    pub road_paths: Vec<RoadPath>,
    pub slots: Vec<GameplaySlot>,
    pub road_labels: Vec<String>,
    pub building_count: usize,
    pub road_segment_count: usize,
    pub lod_distances_m: [f32; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PackManifest {
    pub schema_version: u32,
    pub pack_id: String,
    pub display_name: String,
    pub attribution: String,
    pub license: String,
    pub seed: u64,
    pub chunk_size_m: f32,
    pub chunk_files: Vec<String>,
    pub total_buildings: usize,
    pub total_road_segments: usize,
    pub total_triangles: usize,
    pub total_slots: usize,
    pub anonymization_dropped_tags: usize,
    pub forbidden_leaks: Vec<String>,
}
