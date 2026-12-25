//! Loader dunia dari artefak `osm-baker` (`manifest.json` + `chunk_*.json`).
//! Crate ini sengaja bebas dari Bevy agar mudah diuji dan bisa dipakai di web/desktop/mobile.

use osm_baker::model::{BakedChunk, BuildingBox, GameplaySlot, PackManifest, RoadPath, SlotKind};
use std::fs;
use std::path::Path;

/// Collider 2D persegi panjang (AABB) dengan tinggi untuk tabrakan pemain & kamera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderBox {
    pub min_x: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_z: f32,
    pub max_y: f32,
}

impl ColliderBox {
    pub fn from_building(b: &BuildingBox) -> Self {
        Self {
            min_x: b.min_x,
            min_z: b.min_z,
            max_x: b.max_x,
            max_z: b.max_z,
            max_y: b.height,
        }
    }

    pub fn from_center(cx: f32, cz: f32, half_x: f32, half_z: f32, height: f32) -> Self {
        Self {
            min_x: cx - half_x,
            min_z: cz - half_z,
            max_x: cx + half_x,
            max_z: cz + half_z,
            max_y: height,
        }
    }

    pub fn contains_point_xz(&self, x: f32, z: f32, pad: f32) -> bool {
        x >= self.min_x - pad
            && x <= self.max_x + pad
            && z >= self.min_z - pad
            && z <= self.max_z + pad
    }

    /// Dorong lingkaran (x, z, radius) keluar dari AABB lewat sumbu penetrasi terkecil.
    pub fn push_circle_out(&self, x: &mut f32, z: &mut f32, radius: f32) {
        let closest_x = x.clamp(self.min_x, self.max_x);
        let closest_z = z.clamp(self.min_z, self.max_z);
        let dx = *x - closest_x;
        let dz = *z - closest_z;
        let dist_sq = dx * dx + dz * dz;

        if dist_sq > radius * radius {
            return;
        }
        if dist_sq > 1e-6 {
            let dist = dist_sq.sqrt();
            let push = radius - dist;
            *x += (dx / dist) * push;
            *z += (dz / dist) * push;
        } else {
            // Titik berada persis di dalam kotak: keluarkan lewat sisi terdekat.
            let left = (*x - self.min_x).abs();
            let right = (self.max_x - *x).abs();
            let top = (*z - self.min_z).abs();
            let bottom = (self.max_z - *z).abs();
            let m = left.min(right).min(top).min(bottom);
            if (m - left).abs() < 1e-5 {
                *x = self.min_x - radius;
            } else if (m - right).abs() < 1e-5 {
                *x = self.max_x + radius;
            } else if (m - top).abs() < 1e-5 {
                *z = self.min_z - radius;
            } else {
                *z = self.max_z + radius;
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct LoadedWorld {
    pub manifest: PackManifest,
    pub chunks: Vec<BakedChunk>,
    pub slots: Vec<GameplaySlot>,
    pub colliders: Vec<ColliderBox>,
    pub road_paths: Vec<RoadPath>,
}

impl LoadedWorld {
    /// Muat pack hasil `osm-baker` dari folder berisi `manifest.json`.
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        let manifest_path = dir.join("manifest.json");
        let raw_manifest = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("gagal baca manifest {}: {e}", manifest_path.display()))?;
        let manifest: PackManifest = serde_json::from_str(&raw_manifest)
            .map_err(|e| format!("manifest JSON tidak valid: {e}"))?;

        let mut chunks = Vec::with_capacity(manifest.chunk_files.len());
        let mut slots = Vec::new();
        let mut colliders = Vec::new();
        let mut road_paths = Vec::new();
        for fname in &manifest.chunk_files {
            let p = dir.join(fname);
            let raw = fs::read_to_string(&p)
                .map_err(|e| format!("gagal baca chunk {}: {e}", p.display()))?;
            let ch: BakedChunk =
                serde_json::from_str(&raw).map_err(|e| format!("chunk JSON tidak valid: {e}"))?;
            slots.extend(ch.slots.iter().cloned());
            for b in &ch.building_boxes {
                colliders.push(ColliderBox::from_building(b));
            }
            road_paths.extend(ch.road_paths.iter().cloned());
            chunks.push(ch);
        }

        Ok(Self {
            manifest,
            chunks,
            slots,
            colliders,
            road_paths,
        })
    }

    /// Cari slot interaksi terdekat dalam radius `max_dist_m`.
    pub fn nearest_slot(&self, x: f32, z: f32, max_dist_m: f32) -> Option<(&GameplaySlot, f32)> {
        let max_sq = max_dist_m * max_dist_m;
        let mut best: Option<(&GameplaySlot, f32)> = None;
        for s in &self.slots {
            let dx = s.pos[0] - x;
            let dz = s.pos[2] - z;
            let d_sq = dx * dx + dz * dz;
            if d_sq <= max_sq && best.is_none_or(|(_, bd)| d_sq < bd * bd) {
                best = Some((s, d_sq.sqrt()));
            }
        }
        best
    }

    /// Daftar slot berdasarkan peran gameplay (mis. seluruh Papan Info Loker).
    pub fn slots_of_kind(&self, kind: SlotKind) -> Vec<&GameplaySlot> {
        self.slots.iter().filter(|s| s.kind == kind).collect()
    }

    /// Batas persegi panjang dunia (min_x, max_x, min_z, max_z) berdasarkan chunk terpasang.
    pub fn world_bounds(&self) -> (f32, f32, f32, f32) {
        if self.chunks.is_empty() {
            return (-64.0, 64.0, -64.0, 64.0);
        }
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for ch in &self.chunks {
            let x0 = ch.cx as f32 * ch.size_m;
            let z0 = ch.cz as f32 * ch.size_m;
            min_x = min_x.min(x0);
            max_x = max_x.max(x0 + ch.size_m);
            min_z = min_z.min(z0);
            max_z = max_z.max(z0 + ch.size_m);
        }
        (min_x, max_x, min_z, max_z)
    }

    /// Bangun dunia demo sintetis langsung di memori (fallback bila folder pack belum ada).
    pub fn default_demo_in_memory() -> Self {
        use osm_baker::anonymize::anonymize_map;
        use osm_baker::baker::bake_chunks;
        use osm_baker::collage::apply_collage_transform;
        use osm_baker::model::{GeoBbox, PackConfig, RawBuilding, RawMap, RawPoi, RawRoad, Vec2};
        use osm_baker::validate::{build_manifest, validate_pack};
        use std::collections::BTreeMap;

        let cfg = PackConfig {
            id: "p1_embedded_gemah".into(),
            display_name: "Terminal & Pasar Gemah".into(),
            bbox: GeoBbox {
                min_lat: -0.002,
                min_lon: -0.002,
                max_lat: 0.002,
                max_lon: 0.002,
            },
            seed: 20261225,
            chunk_size_m: 128.0,
            rotate_deg: 0.0,
            mirror_x: false,
            mirror_y: false,
            shift_x: 0.0,
            shift_y: 0.0,
            simplify_tolerance_m: 0.5,
            max_triangles_per_chunk: 50_000,
            extra_forbidden_names: vec!["jakarta".into(), "surabaya".into()],
        };

        let rect = |x: f64, y: f64, w: f64, h: f64| {
            vec![
                Vec2 { x, y },
                Vec2 { x: x + w, y },
                Vec2 { x: x + w, y: y + h },
                Vec2 { x, y: y + h },
            ]
        };

        let mut map = RawMap {
            roads: vec![
                RawRoad {
                    points: vec![Vec2 { x: -120.0, y: 0.0 }, Vec2 { x: 120.0, y: 0.0 }],
                    tags: BTreeMap::from([
                        ("highway".into(), "primary".into()),
                        ("lanes".into(), "4".into()),
                    ]),
                    fictional_name: None,
                },
                RawRoad {
                    points: vec![Vec2 { x: 0.0, y: -120.0 }, Vec2 { x: 0.0, y: 120.0 }],
                    tags: BTreeMap::from([("highway".into(), "secondary".into())]),
                    fictional_name: None,
                },
                RawRoad {
                    points: vec![Vec2 { x: -120.0, y: 45.0 }, Vec2 { x: 120.0, y: 45.0 }],
                    tags: BTreeMap::from([("highway".into(), "residential".into())]),
                    fictional_name: None,
                },
            ],
            buildings: vec![
                // Deretan ruko & warung sekitar simpang Terminal Gemah
                RawBuilding {
                    outer: rect(-36.0, -30.0, 18.0, 16.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "commercial".into()),
                        ("building:levels".into(), "2".into()),
                    ]),
                },
                RawBuilding {
                    outer: rect(-16.0, -30.0, 10.0, 14.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "retail".into()),
                        ("building:levels".into(), "3".into()),
                    ]),
                },
                RawBuilding {
                    outer: rect(14.0, -32.0, 22.0, 18.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "retail".into()),
                        ("amenity".into(), "marketplace".into()),
                        ("building:levels".into(), "2".into()),
                    ]),
                },
                RawBuilding {
                    outer: rect(14.0, 12.0, 18.0, 16.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "commercial".into()),
                        ("building:levels".into(), "4".into()),
                    ]),
                },
                RawBuilding {
                    outer: rect(-38.0, 12.0, 16.0, 18.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "hospital".into()),
                        ("amenity".into(), "hospital".into()),
                        ("building:levels".into(), "3".into()),
                    ]),
                },
                // Kampung Kos Mawar di selatan
                RawBuilding {
                    outer: rect(-34.0, 56.0, 14.0, 12.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "residential".into()),
                        ("building:levels".into(), "2".into()),
                    ]),
                },
                RawBuilding {
                    outer: rect(-16.0, 56.0, 12.0, 12.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "residential".into()),
                        ("building:levels".into(), "1".into()),
                    ]),
                },
                RawBuilding {
                    outer: rect(14.0, 56.0, 22.0, 16.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "industrial".into()),
                        ("landuse".into(), "industrial".into()),
                        ("height".into(), "10m".into()),
                    ]),
                },
                RawBuilding {
                    outer: rect(56.0, -34.0, 28.0, 22.0),
                    holes: vec![],
                    tags: BTreeMap::from([
                        ("building".into(), "industrial".into()),
                        ("landuse".into(), "quarry".into()),
                        ("height".into(), "12m".into()),
                    ]),
                },
            ],
            lands: vec![],
            pois: vec![
                RawPoi {
                    pos: Vec2 { x: 8.0, y: 6.0 },
                    tags: BTreeMap::from([("amenity".into(), "bus_station".into())]),
                    fictional_name: Some("Terminal Gemah".into()),
                },
                RawPoi {
                    pos: Vec2 { x: -8.0, y: -8.0 },
                    tags: BTreeMap::from([("amenity".into(), "parking".into())]),
                    fictional_name: Some("Pos Parkir Simpang".into()),
                },
                RawPoi {
                    pos: Vec2 { x: 24.0, y: -12.0 },
                    tags: BTreeMap::from([("amenity".into(), "marketplace".into())]),
                    fictional_name: Some("Pasar Gemah".into()),
                },
                RawPoi {
                    pos: Vec2 { x: -24.0, y: 12.0 },
                    tags: BTreeMap::from([("amenity".into(), "hospital".into())]),
                    fictional_name: Some("Klinik Harapan".into()),
                },
                RawPoi {
                    pos: Vec2 { x: 60.0, y: -12.0 },
                    tags: BTreeMap::from([("landuse".into(), "quarry".into())]),
                    fictional_name: Some("Kantor Tambang Bumi Rata".into()),
                },
            ],
            source_names: vec![],
        };

        let anon = anonymize_map(&mut map, cfg.seed, &cfg.extra_forbidden_names);
        apply_collage_transform(&mut map, &cfg);
        let chunks = bake_chunks(&map, &cfg);
        let report = validate_pack(&chunks, &cfg, &cfg.extra_forbidden_names);
        let manifest = build_manifest(&cfg, Vec::new(), &report, anon.dropped_tags);
        let slots: Vec<GameplaySlot> = chunks
            .iter()
            .flat_map(|c| c.slots.iter().cloned())
            .collect();
        let colliders: Vec<ColliderBox> = chunks
            .iter()
            .flat_map(|c| c.building_boxes.iter().map(ColliderBox::from_building))
            .collect();
        let road_paths: Vec<RoadPath> = chunks
            .iter()
            .flat_map(|c| c.road_paths.iter().cloned())
            .collect();
        Self {
            manifest,
            chunks,
            slots,
            colliders,
            road_paths,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_demo_world_has_slots_colliders_and_odbl_attribution() {
        let world = LoadedWorld::default_demo_in_memory();
        assert!(!world.chunks.is_empty());
        assert!(!world.colliders.is_empty());
        assert!(world.manifest.attribution.contains("OpenStreetMap"));
        assert!(!world.slots_of_kind(SlotKind::InfoLokerBoard).is_empty());
        assert!(!world.slots_of_kind(SlotKind::Parking).is_empty());
        assert!(!world.slots_of_kind(SlotKind::Mine).is_empty());
        let near = world.nearest_slot(0.0, 0.0, 40.0);
        assert!(near.is_some());
    }

    #[test]
    fn collider_pushes_circle_out_cleanly() {
        let box_c = ColliderBox::from_center(0.0, 0.0, 5.0, 5.0, 8.0);
        let mut x = 4.6;
        let mut z = 0.0;
        box_c.push_circle_out(&mut x, &mut z, 0.6);
        assert!(x >= 5.59);
        assert_eq!(z, 0.0);
    }
}
