//! Convert a streamed Geofabrik window to the same metre-based geometry
//! consumed by the desktop mesh builder. Do not quantize via MVT pixels.
use super::{CELL, TILE, mesh, mvt::Feature, project};
use bevy::{math::DVec2, prelude::*};
use osm_baker::partition::{Cell, Kind, Point, RADIUS, Record, Window};
use std::{
    collections::{HashMap, HashSet},
    io,
    sync::Arc,
};

pub type Scene = HashMap<IVec2, Arc<Vec<Feature>>>;
type Nodes = Vec<(i64, Point)>;

fn metres(value: &str) -> Option<f32> {
    let s = value.trim().replace(',', ".");
    let (n, unit) = if let Some(n) = s.strip_suffix("ft") {
        (n, 0.3048)
    } else if let Some(n) = s.strip_suffix("cm") {
        (n, 0.01)
    } else {
        (s.trim_end_matches('m'), 1.)
    };
    let v = n.trim().parse::<f32>().ok()? * unit;
    (v.is_finite() && v >= 0.).then_some(v)
}

fn classify(r: &Record) -> Option<Feature> {
    let tag = |k| r.tag(k).unwrap_or("");
    let yes = |k| !matches!(tag(k), "" | "no" | "false" | "0");
    let number = |k| metres(tag(k));
    let food = matches!(
        tag("amenity"),
        "restaurant" | "cafe" | "fast_food" | "food_court"
    ) || tag("shop") == "food";
    let shop = yes("shop") || food;
    let mosque = tag("building") == "mosque"
        || (tag("amenity") == "place_of_worship" && tag("religion") == "muslim");
    let mut f = Feature {
        geom: 3,
        osm_layer: tag("layer").trim().parse().unwrap_or(0),
        ..default()
    };
    let (layer, class) = if r.object.kind == Kind::Node {
        f.geom = 1;
        if tag("highway") == "crossing" && !matches!(tag("crossing"), "unmarked" | "no") {
            ("street_object", "crossing")
        } else if tag("barrier") == "bollard" {
            ("street_object", "bollard")
        } else if tag("natural") == "tree" {
            f.height = number("height").unwrap_or_default();
            let palm = matches!(tag("genus"), "Cocos" | "Areca" | "Elaeis" | "Phoenix")
                || tag("species") == "Cocos nucifera";
            ("street_object", if palm { "palm" } else { "tree" })
        } else if tag("highway") == "street_lamp" || tag("power") == "pole" {
            f.height = number("height").unwrap_or_default();
            (
                "street_object",
                if tag("highway") == "street_lamp" {
                    "lamp"
                } else {
                    "pole"
                },
            )
        } else if mosque {
            f.kind = "muslim".into();
            ("poi", "place_of_worship")
        } else if shop {
            ("poi", if food { "food" } else { "shop" })
        } else {
            return None;
        }
    } else if yes("building") || yes("building:part") {
        if tag("location") == "underground" || tag("building") == "underground" {
            return None;
        }
        // Monas is already described by separate building:part elements.
        if r.object.id == 1159084257
            && r.object.kind == Kind::Way
            && tag("name") == "Monumen Nasional"
        {
            return None;
        }
        let levels = number("building:levels").filter(|&n| n > 0.);
        f.base = number("min_height")
            .or_else(|| number("building:min_level").map(|n| n * 3.2))
            .unwrap_or(0.)
            .min(700.);
        let estimated = match tag("building") {
            "apartments" | "office" | "hotel" => 12.8,
            "warehouse" | "industrial" => 7.,
            "commercial" | "school" | "retail" => 6.4,
            "mosque" => 8.,
            _ => 4.,
        };
        f.height = number("height")
            .filter(|&v| v > 0.)
            .or_else(|| levels.map(|n| n * 3.2 + number("roof:height").unwrap_or(0.)))
            .unwrap_or(estimated)
            .clamp(f.base + 0.2, 800.);
        f.roof_height = number("roof:height");
        f.kind = tag("roof:shape").to_owned();
        f.surface = tag("roof:material").to_owned();
        f.wall = tag("building:material").to_owned();
        let paint = |uk, us| {
            super::materials::osm_color(tag(uk)).or_else(|| super::materials::osm_color(tag(us)))
        };
        f.wall_color = paint("building:colour", "building:color");
        f.roof_color = paint("roof:colour", "roof:color");
        f.levels = levels.map(|n| n.round().clamp(1., 120.) as u8);
        (
            "building",
            if mosque {
                "mosque"
            } else if food {
                "food"
            } else if shop || matches!(tag("building"), "retail" | "shop") {
                "shop"
            } else if yes("office") && tag("building") == "yes" {
                "office"
            } else {
                tag("building")
            },
        )
    } else if matches!(
        tag("barrier"),
        "fence" | "wall" | "city_wall" | "guard_rail" | "jersey_barrier"
    ) {
        f.geom = 2;
        f.height = number("height").unwrap_or(0.);
        ("barrier", tag("barrier"))
    } else if matches!(tag("power"), "line" | "minor_line")
        && !matches!(tag("location"), "underground" | "underwater")
    {
        f.geom = 2;
        ("power", tag("power"))
    } else if tag("natural") == "water"
        || tag("waterway") == "riverbank"
        || matches!(tag("landuse"), "reservoir" | "basin")
    {
        ("water", tag("water"))
    } else if yes("waterway")
        || yes("highway")
        || matches!(tag("railway"), "rail" | "light_rail" | "tram")
        || (tag("railway") == "subway" && yes("bridge"))
        || matches!(tag("aeroway"), "taxiway" | "runway")
    {
        if yes("tunnel")
            || tag("location") == "underground"
            || matches!(tag("highway"), "construction" | "proposed" | "abandoned")
        {
            return None;
        }
        f.bridge = yes("bridge");
        if f.bridge {
            f.deck_width = number("est_width").filter(|w| (1.0..=60.).contains(w));
        }
        f.surface = tag("surface").to_owned();
        f.geom = if tag("area") == "yes" { 3 } else { 2 };
        f.width = number("width")
            .filter(|&w| w > 0.0)
            .map(|w| w.clamp(0.5, 160.));
        if yes("waterway") {
            ("waterway", tag("waterway"))
        } else if yes("highway") {
            let sides = |general: &str, both: &str, left: &str, right: &str| {
                [("left", left), ("right", right)].map(|(side, key)| {
                    let val = if !key.is_empty() {
                        key
                    } else if !both.is_empty() {
                        both
                    } else {
                        general
                    };
                    match val {
                        "yes" | "both" | "raised" | "kerb" => Some(true),
                        "left" | "right" => Some(val == side),
                        "no" | "none" | "separate" => Some(false),
                        _ => None,
                    }
                })
            };
            f.sidewalk = sides(
                tag("sidewalk"),
                tag("sidewalk:both"),
                tag("sidewalk:left"),
                tag("sidewalk:right"),
            );
            f.drains = sides(
                tag("drain"),
                tag("drain:both"),
                tag("drain:left"),
                tag("drain:right"),
            );
            f.median = match (tag("median"), tag("divider")) {
                ("no" | "false" | "0" | "painted" | "none", _) => Some(false),
                ("", "") => None,
                (v, d) => {
                    Some(!v.is_empty() || matches!(d, "island" | "kerb" | "barrier" | "median"))
                }
            };
            f.one_way = matches!(tag("oneway"), "yes" | "1" | "-1");
            f.kind = tag("footway").to_owned();
            if f.width.is_none() {
                f.width = number("lanes")
                    .filter(|&n| (1.0..=12.).contains(&n))
                    .map(|n| n * 3.2);
            }
            (
                "transportation",
                match tag("highway").trim_end_matches("_link") {
                    "residential" | "living_street" | "unclassified" => "minor",
                    "cycleway" | "steps" | "footway" | "pedestrian" | "bridleway" => "path",
                    other => other,
                },
            )
        } else if yes("railway") {
            ("transportation", "rail")
        } else {
            ("aeroway", tag("aeroway"))
        }
    } else if tag("natural") == "wood" || tag("landuse") == "forest" {
        ("landcover", "wood")
    } else if tag("leisure") == "park"
        || matches!(tag("natural"), "grassland" | "scrub")
        || matches!(tag("landuse"), "grass" | "meadow")
    {
        ("landcover", "grass")
    } else if tag("leisure") == "pitch" {
        ("landuse", "pitch")
    } else if matches!(
        tag("landuse"),
        "industrial" | "commercial" | "retail" | "cemetery" | "railway"
    ) {
        ("landuse", tag("landuse"))
    } else if yes("area:highway") {
        ("transportation", tag("area:highway"))
    } else {
        return None;
    };
    f.layer = layer.to_owned();
    f.class = class.to_owned();
    Some(f)
}

// Use node identities rather than a position epsilon. Incomplete chains must
// never get a straight closing edge across a river or a neighbourhood.
fn stitch(mut pieces: Vec<Nodes>) -> Option<Vec<Nodes>> {
    let mut rings = vec![];
    while let Some(mut chain) = pieces.pop() {
        if chain.len() < 2 {
            return None;
        }
        while chain.first()?.0 != chain.last()?.0 {
            let id = chain.last()?.0;
            let i = pieces.iter().position(|p| {
                p.first().is_some_and(|x| x.0 == id) || p.last().is_some_and(|x| x.0 == id)
            })?;
            let mut part = pieces.swap_remove(i);
            if part[0].0 != id {
                part.reverse()
            }
            chain.extend(part.into_iter().skip(1));
        }
        if chain.len() < 4 {
            return None;
        }
        rings.push(chain)
    }
    Some(rings)
}

fn world(p: Point) -> DVec2 {
    project(p.lon_e7 as f64 / 1e7, p.lat_e7 as f64 / 1e7)
}
fn path(nodes: &[(i64, Point)], polygon: bool) -> Vec<DVec2> {
    let mut points: Vec<_> = nodes.iter().map(|(_, p)| world(*p)).collect();
    points.dedup();
    if polygon && points.first() == points.last() {
        points.pop();
    }
    points
}
fn contains(r: &[DVec2], p: DVec2) -> bool {
    r.iter()
        .zip(r.iter().cycle().skip(1))
        .fold(false, |odd, (a, b)| {
            odd ^ ((a.y > p.y) != (b.y > p.y)
                && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x)
        })
}

struct Batch {
    tiles: HashMap<IVec2, Vec<Feature>>,
}
impl Batch {
    fn push(&mut self, template: &Feature, paths: &[Vec<DVec2>]) {
        let Some(first) = paths.first() else { return };
        if first.len() < template.geom as usize {
            return;
        }
        let min = first
            .iter()
            .copied()
            .fold(DVec2::splat(f64::INFINITY), DVec2::min);
        let max = first
            .iter()
            .copied()
            .fold(DVec2::splat(f64::NEG_INFINITY), DVec2::max);
        for (&key, features) in &mut self.tiles {
            let origin = key.as_dvec2() * 8.;
            if max.cmplt(origin).any() || min.cmpgt(origin + 8.).any() {
                continue;
            }
            let local = |p: DVec2| (p - origin).as_vec2() * CELL;
            let mut f = template.clone();
            f.min = local(min);
            f.max = local(max);
            for (i, r) in paths.iter().enumerate() {
                let mut points: Vec<_> = r.iter().copied().map(local).collect();
                if f.geom == 3 {
                    if f.layer != "building"
                        && (f.min.min_element() < -TILE || f.max.max_element() > TILE * 2.)
                    {
                        points = mesh::clip(&points, Vec2::ZERO, TILE);
                    }
                    let a = mesh::area(&points);
                    if points.len() < 3 || a.abs() < 0.01 {
                        if i == 0 { break } else { continue }
                    }
                    if (a < 0.) != (i > 0) {
                        points.reverse()
                    }
                }
                f.paths.push(points);
            }
            if !f.paths.is_empty() {
                features.push(f)
            }
        }
    }
}

pub fn scene(window: &mut Window, center: Cell) -> io::Result<Scene> {
    let mut batch = Batch {
        tiles: HashMap::new(),
    };
    for cell in center.window(RADIUS)? {
        batch
            .tiles
            .entry(IVec2::new(cell.x as i32 / 8, cell.y as i32 / 8))
            .or_default();
    }
    let mut used = HashSet::new();
    let mut relations = vec![];
    let mut needed = HashSet::new();
    for r in window.surface_relations()? {
        if r.tag("type") == Some("building") {
            if r.members.iter().any(|(_, role)| role == "part") {
                used.extend(
                    r.members
                        .iter()
                        .filter(|(_, role)| role == "outline")
                        .map(|(id, _)| *id),
                );
            }
            continue;
        }
        if let Some(feature) = classify(&r)
            && feature.geom == 3
        {
            needed.extend(
                r.members
                    .iter()
                    .filter(|(id, _)| id.kind == Kind::Way)
                    .map(|(id, _)| *id),
            );
            relations.push((r, feature));
        }
    }
    let mut ways: HashMap<_, _> = window
        .records()
        .filter(|r| needed.contains(&r.object))
        .map(|r| (r.object, r.points.clone()))
        .collect();
    // Avoid unbounded disk seeks on incomplete national/border relations.
    let mut budget = 512;
    'relation: for (r, f) in relations {
        let mut parts = [vec![], vec![]];
        for (id, role) in &r.members {
            if !matches!(role.as_str(), "" | "inner" | "outer") {
                continue;
            }
            if id.kind != Kind::Way {
                continue 'relation;
            }
            if !ways.contains_key(id) {
                if budget == 0 {
                    continue 'relation;
                }
                budget -= 1;
                let Some(record) = window.index().object(*id)? else {
                    continue 'relation;
                };
                ways.insert(*id, record.points);
            }
            parts[usize::from(role == "inner")].push(ways[id].clone());
        }
        let [outer, inner] = parts;
        let (Some(outer), Some(inner)) = (stitch(outer), stitch(inner)) else {
            continue;
        };
        let mut polygons: Vec<_> = outer.iter().map(|r| vec![path(r, true)]).collect();
        if polygons.is_empty() {
            continue;
        }
        for hole in inner {
            let hole = path(&hole, true);
            if hole.len() < 3 {
                continue 'relation;
            }
            let Some(parent) = polygons
                .iter_mut()
                .find(|rings| contains(&rings[0], hole[0]))
            else {
                continue 'relation;
            };
            parent.push(hole);
        }
        for rings in polygons {
            batch.push(&f, &rings)
        }
        for (id, role) in &r.members {
            if matches!(role.as_str(), "outer" | "") {
                used.insert(*id);
            }
        }
    }
    for r in window.records() {
        let Some(f) = classify(r) else { continue };
        if f.geom == 3
            && (used.contains(&r.object)
                || r.points.len() < 4
                || r.points[0].0 != r.points.last().unwrap().0)
        {
            continue;
        }
        batch.push(&f, &[path(&r.points, f.geom == 3)]);
    }
    Ok(batch
        .tiles
        .into_iter()
        .map(|(key, mut features)| {
            features.sort_by_key(|f| match f.layer.as_str() {
                "landuse" => 0,
                "landcover" => 1,
                "water" | "waterway" => 3,
                "building" => 4,
                _ => 2,
            });
            (key, Arc::new(features))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use osm_baker::partition::ObjectId;
    fn way(tags: &[(&str, &str)]) -> Record {
        Record {
            object: ObjectId {
                id: 24,
                kind: Kind::Way,
            },
            points: vec![],
            members: vec![],
            tags: tags
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }
    #[test]
    fn elevated_rail_is_distinct_from_a_tunnel() {
        let f = classify(&way(&[
            ("railway", "subway"),
            ("bridge", "yes"),
            ("layer", "3"),
        ]))
        .unwrap();
        assert!(f.bridge && f.osm_layer == 3 && f.class == "rail");
        assert!(classify(&way(&[("railway", "subway"), ("tunnel", "yes")])).is_none());
        let f = classify(&way(&[
            ("highway", "motorway"),
            ("bridge", "yes"),
            ("width", "9.5"),
            ("est_width", "14"),
        ]))
        .unwrap();
        assert_eq!((f.width, f.deck_width), (Some(9.5), Some(14.)));
    }
    #[test]
    fn architectural_tags_survive_classification() {
        let f = classify(&way(&[
            ("building", "yes"),
            ("building:material", "brick"),
            ("building:colour", "#A34"),
            ("roof:color", "#5094AA"),
            ("building:levels", "2"),
            ("amenity", "fast_food"),
        ]))
        .unwrap();
        assert_eq!(
            (f.wall_color, f.roof_color, f.levels),
            (Some(0xaa3344), Some(0x5094aa), Some(2))
        );
        assert_eq!((f.class.as_str(), f.wall.as_str()), ("food", "brick"));
        let f = classify(&way(&[
            ("building", "industrial"),
            ("building:colour", "invalid"),
            ("roof:colour", "red"),
        ]))
        .unwrap();
        assert_eq!(f.wall_color, None);
        assert!(f.roof_color.is_some());
    }

    #[test]
    fn road_sides_and_infrastructure_tags() {
        let road = classify(&way(&[
            ("highway", "secondary"),
            ("sidewalk:both", "separate"),
            ("sidewalk:right", "yes"),
            ("drain", "left"),
            ("oneway", "yes"),
            ("divider", "kerb"),
        ]))
        .unwrap();
        assert_eq!(road.sidewalk, [Some(false), Some(true)]);
        assert_eq!(road.drains, [Some(true), Some(false)]);
        assert!(road.one_way && road.median == Some(true));
        for value in ["no", "painted"] {
            let road = classify(&way(&[("highway", "primary"), ("median", value)])).unwrap();
            assert_eq!(road.median, Some(false));
        }
        assert_eq!(
            classify(&way(&[("power", "minor_line")])).unwrap().layer,
            "power"
        );
        assert!(classify(&way(&[("power", "line"), ("location", "underground")])).is_none());
        assert_eq!(classify(&way(&[("barrier", "fence")])).unwrap().geom, 2);
    }
    #[test]
    fn dimensions_and_layers() {
        let b = classify(&way(&[
            ("building", "retail"),
            ("height", "12,5 m"),
            ("min_height", "300cm"),
            ("building:levels", "8"),
        ]))
        .unwrap();
        assert_eq!((b.height, b.base, b.class.as_str()), (12.5, 3., "shop"));
        let levels = classify(&way(&[
            ("building", "yes"),
            ("building:levels", "3"),
            ("height", "NaN"),
        ]))
        .unwrap();
        assert!((levels.height - 9.6).abs() < 0.01);
        let bridge = classify(&way(&[
            ("highway", "residential"),
            ("width", "5.5 m"),
            ("bridge", "yes"),
        ]))
        .unwrap();
        assert!(bridge.bridge && bridge.width == Some(5.5));
        assert!(classify(&way(&[("highway", "trunk"), ("tunnel", "yes")])).is_none());
        assert_eq!(classify(&way(&[("waterway", "river")])).unwrap().geom, 2);
        assert_eq!(classify(&way(&[("natural", "water")])).unwrap().geom, 3);
    }
    #[test]
    fn joins_reversed_segments_but_not_broken_rings() {
        let part = |ids: &[i64]| {
            ids.iter()
                .map(|&id| {
                    (
                        id,
                        Point {
                            lon_e7: id as i32,
                            lat_e7: 0,
                        },
                    )
                })
                .collect()
        };
        assert!(stitch(vec![part(&[1, 2, 3]), part(&[4, 3])]).is_none());
        let result = stitch(vec![part(&[1, 2]), part(&[3, 2]), part(&[3, 4, 1])]).unwrap();
        assert_eq!(result[0].len(), 5);
        assert_eq!(result[0][0].0, result[0][4].0);
    }
    #[test]
    fn holes_remain_open_for_walking() {
        let square = |s: f32| {
            vec![
                Vec2::new(-s, -s),
                Vec2::new(s, -s),
                Vec2::splat(s),
                Vec2::new(-s, s),
            ]
        };
        let blocks = [vec![square(8.), square(3.)]];
        assert!(!mesh::blocked(&blocks, Vec2::ZERO));
        assert!(mesh::blocked(&blocks, Vec2::new(4., 0.)));
        assert!(mesh::blocked(&blocks, Vec2::new(2.85, 0.)));
    }
}
