//! Generator 3D low-poly + chunking grid (docs/05 §5.5–5.7):
//! - Jalan: centerline -> pita quad (lebar berdasar kelas `highway` & `lanes`).
//! - Bangunan: penyederhanaan Douglas-Peucker -> triangulasi atap (`earcutr`) + dinding ekstrusi.
//! - Tinggi bangunan: `height` -> `building:levels * 3.0` -> heuristik deterministik.
//! - Pemetaan semantik tag OSM -> slot gameplay (`Parking`, `Terminal`, `Market`, dll.).

use crate::model::{
    BakedChunk, BuildingBox, GameplaySlot, MeshData, PackConfig, RawBuilding, RawMap, RawPoi,
    RawRoad, RoadPath, SlotKind, Vec2,
};
use crate::project::simplify_polyline;
use std::collections::BTreeMap;

/// Tinggi lantai default dalam meter (docs/05 §5.5).
const METERS_PER_LEVEL: f32 = 3.0;

pub fn bake_chunks(map: &RawMap, cfg: &PackConfig) -> Vec<BakedChunk> {
    let chunk_size = cfg.chunk_size_m.max(32.0);
    let mut grid: BTreeMap<(i32, i32), BakedChunk> = BTreeMap::new();

    let chunk_key = |p: Vec2| -> (i32, i32) {
        (
            (p.x / chunk_size).floor() as i32,
            (p.y / chunk_size).floor() as i32,
        )
    };

    // 1. Bangunan -> ekstrusi 3D ke chunk centroid
    for (idx, b) in map.buildings.iter().enumerate() {
        let simplified = clean_ring(&b.outer, cfg.simplify_tolerance_m);
        if simplified.len() < 3 {
            continue;
        }
        let center = centroid(&simplified);
        let key = chunk_key(center);
        let h = estimate_building_height(b, &simplified, cfg.seed.wrapping_add(idx as u64));
        let chunk = get_chunk(&mut grid, key, chunk_size as f32);
        if extrude_building(&mut chunk.buildings, &simplified, &b.holes, h) {
            chunk.building_count += 1;
            let (mut min_x, mut max_x, mut min_z, mut max_z) =
                (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for p in &simplified {
                min_x = min_x.min(p.x as f32);
                max_x = max_x.max(p.x as f32);
                min_z = min_z.min(p.y as f32);
                max_z = max_z.max(p.y as f32);
            }
            let kind = b
                .tags
                .get("building")
                .cloned()
                .unwrap_or_else(|| "yes".into());
            chunk.building_boxes.push(BuildingBox {
                min_x,
                min_z,
                max_x,
                max_z,
                height: h,
                kind,
            });
        }
        if let Some(slot_kind) = map_tags_to_slot(&b.tags) {
            chunk.slots.push(GameplaySlot {
                kind: slot_kind,
                pos: [center.x as f32, 0.0, center.y as f32],
                label: default_slot_label(slot_kind).to_string(),
            });
        }
    }

    // 2. Jalan -> pita quad per segmen ke chunk titik tengah
    for r in &map.roads {
        let pts = simplify_polyline(&r.points, cfg.simplify_tolerance_m);
        if pts.len() < 2 {
            continue;
        }
        let width = estimate_road_width(r);
        let elevation = road_elevation(r);
        if pts.len() >= 2 {
            let mid_pt = pts[pts.len() / 2];
            let key = chunk_key(mid_pt);
            let chunk = get_chunk(&mut grid, key, chunk_size as f32);
            chunk.road_paths.push(RoadPath {
                points: pts.iter().map(|p| [p.x as f32, p.y as f32]).collect(),
                width,
                class: r.tags.get("highway").cloned().unwrap_or_default(),
            });
        }
        for seg in pts.windows(2) {
            let mid = Vec2 {
                x: (seg[0].x + seg[1].x) * 0.5,
                y: (seg[0].y + seg[1].y) * 0.5,
            };
            let key = chunk_key(mid);
            let chunk = get_chunk(&mut grid, key, chunk_size as f32);
            if append_road_ribbon(&mut chunk.roads, seg[0], seg[1], width, elevation) {
                chunk.road_segment_count += 1;
                if let Some(ref name) = r.fictional_name
                    && !chunk.road_labels.contains(name)
                {
                    chunk.road_labels.push(name.clone());
                }
            }
        }
    }

    // 3. POI -> slot gameplay & papan Info Loker
    for poi in &map.pois {
        if let Some(kind) = map_poi_to_slot(poi) {
            let key = chunk_key(poi.pos);
            let chunk = get_chunk(&mut grid, key, chunk_size as f32);
            let label = poi
                .fictional_name
                .clone()
                .unwrap_or_else(|| default_slot_label(kind).to_string());
            chunk.slots.push(GameplaySlot {
                kind,
                pos: [poi.pos.x as f32, 0.0, poi.pos.y as f32],
                label,
            });
            // Tambahkan papan Info Loker otomatis di terminal/pasar
            if matches!(kind, SlotKind::Terminal | SlotKind::Market) {
                chunk.slots.push(GameplaySlot {
                    kind: SlotKind::InfoLokerBoard,
                    pos: [poi.pos.x as f32 + 3.0, 0.0, poi.pos.y as f32 + 2.0],
                    label: "Papan Info Loker".into(),
                });
            }
        }
    }

    grid.into_values().collect()
}

fn get_chunk(
    grid: &mut BTreeMap<(i32, i32), BakedChunk>,
    key: (i32, i32),
    chunk_size_m: f32,
) -> &mut BakedChunk {
    grid.entry(key).or_insert_with(|| BakedChunk {
        cx: key.0,
        cz: key.1,
        size_m: chunk_size_m,
        buildings: MeshData::new(),
        roads: MeshData::new(),
        building_boxes: Vec::new(),
        road_paths: Vec::new(),
        slots: Vec::new(),
        road_labels: Vec::new(),
        building_count: 0,
        road_segment_count: 0,
        lod_distances_m: [150.0, 400.0, 800.0],
    })
}

pub fn estimate_building_height(b: &RawBuilding, ring: &[Vec2], seed: u64) -> f32 {
    if let Some(raw_h) = b.tags.get("height")
        && let Some(h) = parse_meters(raw_h)
    {
        return h.clamp(2.5, 120.0);
    }
    if let Some(raw_lvl) = b.tags.get("building:levels")
        && let Ok(lvl) = raw_lvl.trim().parse::<f32>()
        && lvl > 0.0
    {
        return (lvl * METERS_PER_LEVEL).clamp(2.5, 120.0);
    }

    // Heuristik deterministik bila tag tinggi tidak tersedia (umum di data luar CBD Jakarta).
    let area = polygon_area(ring).abs();
    let btype = b.tags.get("building").map(String::as_str).unwrap_or("yes");
    let jitter = ((seed.wrapping_mul(6364136223846793005) >> 32) % 100) as f32 / 100.0;
    let base = match btype {
        "commercial" | "retail" | "office" => 6.0 + jitter * 12.0,
        "industrial" | "warehouse" => 7.0 + jitter * 5.0,
        "apartments" | "hotel" => 12.0 + jitter * 18.0,
        "hospital" | "school" => 7.5 + jitter * 4.5,
        _ => {
            if area > 400.0 {
                6.0 + jitter * 6.0
            } else {
                3.2 + jitter * 3.5
            }
        }
    };
    base.clamp(2.8, 60.0)
}

pub fn estimate_road_width(r: &RawRoad) -> f32 {
    if let Some(raw_lanes) = r.tags.get("lanes")
        && let Ok(lanes) = raw_lanes.trim().parse::<f32>()
        && lanes >= 1.0
    {
        return (lanes * 3.2).clamp(2.5, 24.0);
    }
    match r.tags.get("highway").map(String::as_str).unwrap_or("") {
        "motorway" | "trunk" => 14.0,
        "primary" => 10.0,
        "secondary" => 8.0,
        "tertiary" => 6.5,
        "residential" | "living_street" | "unclassified" => 5.0,
        "service" => 3.5,
        "footway" | "path" | "alley" => 2.2,
        _ => 4.5,
    }
}

fn road_elevation(r: &RawRoad) -> f32 {
    if r.tags.get("bridge").map(String::as_str) == Some("yes") {
        4.5
    } else if r.tags.get("tunnel").map(String::as_str) == Some("yes") {
        -0.2
    } else {
        0.08
    }
}

fn extrude_building(mesh: &mut MeshData, outer: &[Vec2], holes: &[Vec<Vec2>], height: f32) -> bool {
    let mut flat: Vec<f64> = Vec::with_capacity(outer.len() * 2);
    for p in outer {
        flat.push(p.x);
        flat.push(p.y);
    }
    let mut hole_indices = Vec::new();
    let mut valid_holes: Vec<&[Vec2]> = Vec::new();
    for h in holes {
        if h.len() >= 3 {
            hole_indices.push(flat.len() / 2);
            for p in h {
                flat.push(p.x);
                flat.push(p.y);
            }
            valid_holes.push(h);
        }
    }

    let Ok(tri_idx) = earcutr::earcut(&flat, &hole_indices, 2) else {
        return false;
    };
    if tri_idx.len() < 3 {
        return false;
    }

    // Atap: di sistem right-handed Y-up Bevy, winding harus menghadap +Y (bukan terbalik/culled!)
    for tri in tri_idx.as_chunks::<3>().0 {
        let a = [flat[tri[0] * 2] as f32, height, flat[tri[0] * 2 + 1] as f32];
        let b = [flat[tri[1] * 2] as f32, height, flat[tri[1] * 2 + 1] as f32];
        let c = [flat[tri[2] * 2] as f32, height, flat[tri[2] * 2 + 1] as f32];
        let ny = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        if ny >= 0.0 {
            mesh.push_tri(a, b, c);
        } else {
            mesh.push_tri(a, c, b);
        }
    }

    // Dinding luar (pastikan menghadap keluar poligon)
    push_ring_walls(mesh, outer, height, false);
    for h in valid_holes {
        push_ring_walls(mesh, h, height, true);
    }
    true
}

fn push_ring_walls(mesh: &mut MeshData, ring: &[Vec2], height: f32, is_hole: bool) {
    // signed_area > 0 pada (x, z) berarti CCW di bidang XZ -> saat dilihat dari +Y normal keluar butuh orientasi terbalik.
    let area = polygon_area(ring);
    let reverse = if is_hole { area < 0.0 } else { area > 0.0 };
    let n = ring.len();
    for i in 0..n {
        let (a, b) = if reverse {
            (ring[(i + 1) % n], ring[i])
        } else {
            (ring[i], ring[(i + 1) % n])
        };
        mesh.push_quad(
            [a.x as f32, 0.0, a.y as f32],
            [b.x as f32, 0.0, b.y as f32],
            [b.x as f32, height, b.y as f32],
            [a.x as f32, height, a.y as f32],
        );
    }
}

fn append_road_ribbon(mesh: &mut MeshData, a: Vec2, b: Vec2, width: f32, y: f32) -> bool {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.05 {
        return false;
    }
    let nx = -dy / len * (width as f64 * 0.5);
    let ny = dx / len * (width as f64 * 0.5);
    let p0 = [(a.x + nx) as f32, y, (a.y + ny) as f32];
    let p1 = [(a.x - nx) as f32, y, (a.y - ny) as f32];
    let p2 = [(b.x - nx) as f32, y, (b.y - ny) as f32];
    let p3 = [(b.x + nx) as f32, y, (b.y + ny) as f32];
    // Pastikan normal menghadap +Y agar jalan aspal tidak pernah di-cull dari atas
    let normal_y = (p1[2] - p0[2]) * (p2[0] - p0[0]) - (p1[0] - p0[0]) * (p2[2] - p0[2]);
    if normal_y >= 0.0 {
        mesh.push_quad(p0, p1, p2, p3);
    } else {
        mesh.push_quad(p0, p3, p2, p1);
    }
    true
}

fn clean_ring(ring: &[Vec2], tolerance: f64) -> Vec<Vec2> {
    if ring.len() < 3 {
        return Vec::new();
    }
    let mut pts = ring.to_vec();
    if let (Some(f), Some(l)) = (pts.first(), pts.last())
        && (f.x - l.x).hypot(f.y - l.y) < 0.05
    {
        pts.pop();
    }
    let mut simp = simplify_polyline(&pts, tolerance);
    if simp.len() < 3 {
        simp = pts;
    }
    simp
}

fn centroid(ring: &[Vec2]) -> Vec2 {
    let n = ring.len() as f64;
    let (sx, sy) = ring
        .iter()
        .fold((0.0, 0.0), |(ax, ay), p| (ax + p.x, ay + p.y));
    Vec2 {
        x: sx / n,
        y: sy / n,
    }
}

fn polygon_area(ring: &[Vec2]) -> f64 {
    let mut sum = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    sum * 0.5
}

fn parse_meters(raw: &str) -> Option<f32> {
    let cleaned = raw.trim().trim_end_matches('m').trim();
    cleaned.parse::<f32>().ok()
}

fn map_poi_to_slot(poi: &RawPoi) -> Option<SlotKind> {
    map_tags_to_slot(&poi.tags)
}

pub fn map_tags_to_slot(tags: &BTreeMap<String, String>) -> Option<SlotKind> {
    if let Some(a) = tags.get("amenity").map(String::as_str) {
        return match a {
            "parking" => Some(SlotKind::Parking),
            "bus_station" => Some(SlotKind::Terminal),
            "marketplace" => Some(SlotKind::Market),
            "hospital" | "clinic" => Some(SlotKind::Hospital),
            "place_of_worship" | "school" | "grave_yard" => Some(SlotKind::SensitiveGeneric),
            _ => None,
        };
    }
    if tags.get("highway").map(String::as_str) == Some("bus_stop") {
        return Some(SlotKind::Terminal);
    }
    if tags.contains_key("shop") {
        return Some(SlotKind::Market);
    }
    if let Some(lu) = tags.get("landuse").map(String::as_str) {
        return match lu {
            "industrial" => Some(SlotKind::Industrial),
            "quarry" => Some(SlotKind::Mine),
            "farmland" => Some(SlotKind::Farmland),
            "residential" => Some(SlotKind::Residential),
            _ => None,
        };
    }
    None
}

fn default_slot_label(kind: SlotKind) -> &'static str {
    match kind {
        SlotKind::Parking => "Lahan Parkir",
        SlotKind::Terminal => "Halte / Terminal",
        SlotKind::Market => "Area Pasar",
        SlotKind::Hospital => "Klinik / RS",
        SlotKind::Industrial => "Kawasan Industri",
        SlotKind::Mine => "Area Tambang",
        SlotKind::Farmland => "Lahan Pertanian",
        SlotKind::Residential => "Permukiman",
        SlotKind::InfoLokerBoard => "Papan Info Loker",
        SlotKind::SensitiveGeneric => "Fasilitas Umum",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::GeoBbox;

    fn test_cfg() -> PackConfig {
        PackConfig {
            id: "test".into(),
            display_name: "Test".into(),
            bbox: GeoBbox {
                min_lat: 0.0,
                min_lon: 0.0,
                max_lat: 0.01,
                max_lon: 0.01,
            },
            seed: 42,
            chunk_size_m: 128.0,
            rotate_deg: 0.0,
            mirror_x: false,
            mirror_y: false,
            shift_x: 0.0,
            shift_y: 0.0,
            simplify_tolerance_m: 0.5,
            max_triangles_per_chunk: 50_000,
            extra_forbidden_names: vec![],
        }
    }

    #[test]
    fn height_prefers_explicit_then_levels_then_heuristic() {
        let ring = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 10.0, y: 0.0 },
            Vec2 { x: 10.0, y: 10.0 },
            Vec2 { x: 0.0, y: 10.0 },
        ];
        let b_height = RawBuilding {
            outer: ring.clone(),
            holes: vec![],
            tags: BTreeMap::from([
                ("height".into(), "18.5 m".into()),
                ("building:levels".into(), "2".into()),
            ]),
        };
        assert!((estimate_building_height(&b_height, &ring, 1) - 18.5).abs() < 1e-3);

        let b_levels = RawBuilding {
            outer: ring.clone(),
            holes: vec![],
            tags: BTreeMap::from([("building:levels".into(), "4".into())]),
        };
        assert!((estimate_building_height(&b_levels, &ring, 1) - 12.0).abs() < 1e-3);

        let b_fallback = RawBuilding {
            outer: ring.clone(),
            holes: vec![],
            tags: BTreeMap::from([("building".into(), "commercial".into())]),
        };
        let h = estimate_building_height(&b_fallback, &ring, 1);
        assert!((6.0..=18.0).contains(&h));
    }

    #[test]
    fn bakes_building_road_and_auto_info_loker_board() {
        let map = RawMap {
            roads: vec![RawRoad {
                points: vec![Vec2 { x: -20.0, y: 0.0 }, Vec2 { x: 20.0, y: 0.0 }],
                tags: BTreeMap::from([("highway".into(), "primary".into())]),
                fictional_name: Some("Jalan Gema Sari".into()),
            }],
            buildings: vec![RawBuilding {
                outer: vec![
                    Vec2 { x: 10.0, y: 10.0 },
                    Vec2 { x: 20.0, y: 10.0 },
                    Vec2 { x: 20.0, y: 20.0 },
                    Vec2 { x: 10.0, y: 20.0 },
                ],
                holes: vec![],
                tags: BTreeMap::from([("building".into(), "retail".into())]),
            }],
            lands: vec![],
            pois: vec![RawPoi {
                pos: Vec2 { x: 5.0, y: 5.0 },
                tags: BTreeMap::from([("amenity".into(), "bus_station".into())]),
                fictional_name: Some("Terminal Surya Jaya".into()),
            }],
            source_names: vec![],
        };

        let chunks = bake_chunks(&map, &test_cfg());
        assert!(!chunks.is_empty());
        let total_b_tris: usize = chunks.iter().map(|c| c.buildings.triangle_count()).sum();
        let total_r_tris: usize = chunks.iter().map(|c| c.roads.triangle_count()).sum();
        // Kotak: 2 segitiga atap + 4 dinding * 2 segitiga = 10 segitiga
        assert_eq!(total_b_tris, 10);
        // 1 segmen jalan = 2 segitiga
        assert_eq!(total_r_tris, 2);
        assert!(
            chunks
                .iter()
                .flat_map(|c| c.slots.iter())
                .any(|s| s.kind == SlotKind::InfoLokerBoard)
        );
    }
}
