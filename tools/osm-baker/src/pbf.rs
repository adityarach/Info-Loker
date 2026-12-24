//! Pembaca ekstrak `.osm.pbf` nyata memakai `osmpbf 0.3.8` (streaming 2-pass hemat RAM).
//! Pass 1: kumpulkan koordinat node & POI dalam bbox + nama sumber untuk blocklist.
//! Pass 2: bangun `RawRoad` & `RawBuilding` dari `Element::Way`.

use crate::model::{GeoBbox, RawBuilding, RawMap, RawPoi, RawRoad, Vec2};
use crate::project::LocalProjection;
use osmpbf::{Element, ElementReader};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

pub fn read_pbf_aoi(path: &Path, bbox: GeoBbox) -> Result<RawMap, String> {
    let proj = LocalProjection::from_bbox(bbox);
    let mut node_coords: HashMap<i64, Vec2> = HashMap::new();
    let mut pois: Vec<RawPoi> = Vec::new();
    let mut source_names: Vec<String> = Vec::new();

    // Pass 1: Node & DenseNode di dalam bbox
    let reader1 = ElementReader::from_path(path).map_err(|e| format!("gagal buka PBF: {e}"))?;
    reader1
        .for_each(|el| match el {
            Element::Node(n) => {
                if bbox.contains(n.lat(), n.lon()) {
                    let pos = proj.project(n.lat(), n.lon());
                    node_coords.insert(n.id(), pos);
                    let tags = collect_tags(n.tags(), &mut source_names);
                    if is_interesting_poi(&tags) {
                        pois.push(RawPoi {
                            pos,
                            tags,
                            fictional_name: None,
                        });
                    }
                }
            }
            Element::DenseNode(n) => {
                if bbox.contains(n.lat(), n.lon()) {
                    let pos = proj.project(n.lat(), n.lon());
                    node_coords.insert(n.id(), pos);
                    let tags = collect_tags(n.tags(), &mut source_names);
                    if is_interesting_poi(&tags) {
                        pois.push(RawPoi {
                            pos,
                            tags,
                            fictional_name: None,
                        });
                    }
                }
            }
            _ => {}
        })
        .map_err(|e| format!("gagal baca pass 1 PBF: {e}"))?;

    // Pass 2: Way (jalan & bangunan)
    let mut roads = Vec::new();
    let mut buildings = Vec::new();
    let reader2 =
        ElementReader::from_path(path).map_err(|e| format!("gagal buka ulang PBF: {e}"))?;
    reader2
        .for_each(|el| {
            if let Element::Way(w) = el {
                let mut has_highway = false;
                let mut has_building = false;
                for (k, _) in w.tags() {
                    if k == "highway" {
                        has_highway = true;
                    } else if k == "building" {
                        has_building = true;
                    }
                }
                if !has_highway && !has_building {
                    return;
                }
                let pts: Vec<Vec2> = w
                    .refs()
                    .filter_map(|nid| node_coords.get(&nid).copied())
                    .collect();
                if pts.len() < 2 {
                    return;
                }
                let tags = collect_tags(w.tags(), &mut source_names);
                if has_building && pts.len() >= 3 {
                    buildings.push(RawBuilding {
                        outer: pts,
                        holes: Vec::new(),
                        tags,
                    });
                } else if has_highway {
                    roads.push(RawRoad {
                        points: pts,
                        tags,
                        fictional_name: None,
                    });
                }
            }
        })
        .map_err(|e| format!("gagal baca pass 2 PBF: {e}"))?;

    Ok(RawMap {
        roads,
        buildings,
        lands: Vec::new(),
        pois,
        source_names,
    })
}

fn collect_tags<'a>(
    iter: impl Iterator<Item = (&'a str, &'a str)>,
    source_names: &mut Vec<String>,
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for (k, v) in iter {
        if (k.starts_with("name") || k == "brand" || k == "operator") && v.trim().len() >= 3 {
            source_names.push(v.to_string());
        }
        map.insert(k.to_string(), v.to_string());
    }
    map
}

fn is_interesting_poi(tags: &BTreeMap<String, String>) -> bool {
    tags.contains_key("amenity")
        || tags.contains_key("shop")
        || tags.get("highway").map(String::as_str) == Some("bus_stop")
}
