//! Transformasi kolase (docs/05 §5.3): putar, cermin, dan geser koordinat pack
//! agar orientasi dan posisi tidak identik dengan kota sumber sambil menjaga topologi lokal.

use crate::model::{PackConfig, RawMap, Vec2};

pub fn apply_collage_transform(map: &mut RawMap, cfg: &PackConfig) {
    let rad = cfg.rotate_deg.to_radians();
    let (sin_a, cos_a) = rad.sin_cos();
    let sx = if cfg.mirror_x { -1.0 } else { 1.0 };
    let sy = if cfg.mirror_y { -1.0 } else { 1.0 };

    let xform = |p: Vec2| -> Vec2 {
        let mx = p.x * sx;
        let my = p.y * sy;
        Vec2 {
            x: mx * cos_a - my * sin_a + cfg.shift_x,
            y: mx * sin_a + my * cos_a + cfg.shift_y,
        }
    };

    for r in &mut map.roads {
        for p in &mut r.points {
            *p = xform(*p);
        }
    }
    for b in &mut map.buildings {
        for p in &mut b.outer {
            *p = xform(*p);
        }
        for h in &mut b.holes {
            for p in h {
                *p = xform(*p);
            }
        }
    }
    for l in &mut map.lands {
        for p in &mut l.outer {
            *p = xform(*p);
        }
    }
    for poi in &mut map.pois {
        poi.pos = xform(poi.pos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{GeoBbox, RawPoi};
    use std::collections::BTreeMap;

    #[test]
    fn rotate_90_and_shift_preserves_distance() {
        let cfg = PackConfig {
            id: "t".into(),
            display_name: "T".into(),
            bbox: GeoBbox {
                min_lat: 0.0,
                min_lon: 0.0,
                max_lat: 0.01,
                max_lon: 0.01,
            },
            seed: 1,
            chunk_size_m: 128.0,
            rotate_deg: 90.0,
            mirror_x: false,
            mirror_y: false,
            shift_x: 100.0,
            shift_y: -50.0,
            simplify_tolerance_m: 0.5,
            max_triangles_per_chunk: 50_000,
            extra_forbidden_names: vec![],
        };
        let mut map = RawMap {
            pois: vec![RawPoi {
                pos: Vec2 { x: 10.0, y: 0.0 },
                tags: BTreeMap::new(),
                fictional_name: None,
            }],
            ..Default::default()
        };
        apply_collage_transform(&mut map, &cfg);
        assert!((map.pois[0].pos.x - 100.0).abs() < 1e-6);
        assert!((map.pois[0].pos.y - (-40.0)).abs() < 1e-6);
    }
}
