use super::*;

fn plain() -> Tile {
    Tile {
        relief: vec![10.; 65 * 65],
        features: vec![],
        precise: true,
        indexed: true,
        detailed: true,
    }
}

#[test]
fn foundation_accounts_for_extrema_between_corners() {
    let mut tile = plain();
    tile.relief[66] = 18.;
    tile.relief[1] = 6.;
    let rings = [vec![
        Vec2::ZERO,
        Vec2::new(80., 0.),
        Vec2::splat(80.),
        Vec2::new(0., 80.),
    ]];
    assert_eq!(ground::range(&tile, &rings), (6., 18.));
}

#[test]
fn alley_loses_only_the_part_inside_a_house() {
    let min = Vec2::new(12., 10.5);
    let max = Vec2::new(14., 14.);
    let house = Feature {
        min,
        max,
        paths: vec![vec![
            min,
            Vec2::new(max.x, min.y),
            max,
            Vec2::new(min.x, max.y),
        ]],
        ..default()
    };
    let mut buf = Batch::default();
    ground::roadbed(
        &plain(),
        &mut buf,
        Vec2::new(10., 10.),
        Vec2::new(15., 10.),
        1.5,
        (0xababab, Surface::Paving),
        &StreetEdges(vec![], lots(&house).collect()),
    );
    let surface: f32 = buf
        .pos
        .as_chunks::<3>()
        .0
        .iter()
        .map(|tri| {
            let poly = tri.map(|p| Vec2::new(p[0], p[2]));
            let size = area(&poly).abs();
            if size > 1e-5 {
                assert!(!submerged(&house.paths, (poly[0] + poly[1] + poly[2]) / 3.));
            }
            size
        })
        .sum();
    assert!((surface - 13.).abs() < 0.001, "{surface}");
}

#[test]
fn pond_cuts_terrain_without_losing_other_land_at_lod_seams() {
    let mut t = plain();
    t.relief[8] = 11.;
    let min = Vec2::new(CELL - 12., 4.);
    let max = Vec2::new(CELL + 12., 20.);
    let pond = Feature {
        min,
        max,
        layer: "water".into(),
        class: "pond".into(),
        geom: 3,
        paths: vec![vec![
            min,
            Vec2::new(max.x, min.y),
            max,
            Vec2::new(min.x, max.y),
        ]],
        ..default()
    };
    let expected = t.height(Vec2::new(min.x, max.y)) - 0.08;
    for key in [IVec2::ZERO, IVec2::X] {
        for lod in [Lod::Near, Lod::Mid, Lod::Far] {
            let c = make_lod(&t, key, Some(std::slice::from_ref(&pond)), lod);
            let level = c.extras.water_level.unwrap();
            assert!((level - expected).abs() < 0.001, "{level} != {expected}");
            let mut size = 0.;
            let mut wet = 0.;
            for tri in positions(&c).as_chunks::<3>().0 {
                let a = area(&tri.map(|p| Vec2::new(p[0], p[2]))).abs();
                size += a as f64;
                if tri.iter().all(|v| (v[1] - level).abs() < 0.001) {
                    wet += a;
                }
            }
            assert!((wet - 192.).abs() < 0.02, "{wet}");
            assert!((size - (CELL as f64).powi(2)).abs() < 0.2, "{size}");
        }
    }
}

fn positions(c: &Chunk) -> &[[f32; 3]] {
    let Some(VertexAttributeValues::Float32x3(p)) = c.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!()
    };
    p
}

// Intersect the actual rendered triangles with a vertical line in local metres.
fn hits(c: &Chunk, p: Vec2) -> Vec<f32> {
    let mut heights = vec![];
    for tri in positions(c).as_chunks::<3>().0 {
        let [a, b, d] = tri.map(Vec3::from_array);
        let (u, v, q) = (b.xz() - a.xz(), d.xz() - a.xz(), p - a.xz());
        let det = u.perp_dot(v);
        if det.abs() < 1e-6 {
            continue;
        }
        let x = q.perp_dot(v) / det;
        let y = u.perp_dot(q) / det;
        if x >= -1e-5 && y >= -1e-5 && x + y <= 1.00001 {
            heights.push(a.y + x * (b.y - a.y) + y * (d.y - a.y));
        }
    }
    heights.sort_by(f32::total_cmp);
    heights.dedup_by(|a, b| (*a - *b).abs() < 0.001);
    heights
}

#[test]
#[ignore = "requires local Geofabrik z17 and offline mode"]
fn check_fatmawati_and_vredeburg() {
    use osm_baker::partition::{Index, Window};
    assert!(std::env::var_os("INFO_LOKER_OFFLINE").is_some());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/indonesia-z17");
    let mut window = Window::new(Index::open(&root).unwrap());
    for (lon, lat, name) in [
        (106.795185, -6.292151, "JORR N"),
        (106.795184, -6.292236, "divider"),
        (106.795182, -6.292324, "JORR S"),
        (106.795182, -6.291060, "eye"),
        (106.794999, -6.290477, "alley"),
        (110.36551, -7.80068, "pond"),
    ] {
        let pos = project(lon, lat);
        let key = pos.as_ivec2();
        let cell = Cell {
            x: key.x as u32,
            y: key.y as u32,
        };
        window.update(cell, RADIUS).unwrap();
        let scene = geofabrik::scene(&mut window, cell).unwrap();
        let t = Tile::load_for(key / 8, true);
        assert!(t.precise);
        let p = local(pos, key / 8);
        let dem = t.height(p);
        let chunk = make(&t, key, Some(&scene[&(key / 8)]));
        let layers = hits(&chunk, p);
        let h = chunk.crossings.height(p);
        println!("{name} {key:?} DEM={dem:.3} offset={h:.3} mesh={layers:?}");
        if name == "pond" {
            assert!(submerged(&chunk.water, p));
            assert_eq!(layers.len(), 1);
            assert!((layers[0] - chunk.extras.water_level.unwrap()).abs() < 0.005);
        } else {
            assert!(!chunk.crossings.obstructed(p) && !blocked(&chunk.blocks, p));
            assert!((h - 0.35).abs() < 0.001);
            assert!(layers.iter().any(|y| (y - dem - h).abs() < 0.05));
            if name.starts_with("JORR") {
                assert!(chunk.crossings.bridge(p));
                assert!(layers.iter().any(|y| *y - dem > 6.5));
                assert!(layers.iter().all(|y| *y - dem < 0.6 || *y - dem > 5.35));
            }
        }
    }
}

#[test]
#[ignore = "requires local Geofabrik z17 and offline mode"]
fn route_clearance_across_cell_edge() {
    use osm_baker::partition::{Index, Window};
    assert!(std::env::var_os("INFO_LOKER_OFFLINE").is_some());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/indonesia-z17");
    let mut window = Window::new(Index::open(&root).unwrap());
    let start = benchmark::pose(0.).0.as_ivec2();
    let cell = Cell {
        x: start.x as u32,
        y: start.y as u32,
    };
    window.update(cell, RADIUS).unwrap();
    let scene = geofabrik::scene(&mut window, cell).unwrap();
    let t = Tile::load_for(start / 8, true);
    let chunks = [start, start - IVec2::Y].map(|k| make(&t, k, Some(&scene[&(k / 8)])));
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    let mut clearance = f32::INFINITY;
    let mut worst = 0.0_f32;
    let mut seam = 0;
    for i in 0..=1200 {
        let pos = benchmark::pose(i as f64 / 20.).0;
        let key = pos.as_ivec2();
        let p = local(pos, start / 8);
        let chunk = &chunks[usize::from(key != start)];
        let h = t.height(p);
        min = min.min(h);
        max = max.max(h);
        let offset = chunk.crossings.height(p);
        assert!(!chunk.crossings.obstructed(p), "barrier at frame {i}");
        for c in &chunks {
            assert!(!blocked(&c.blocks, p), "building at frame {i}");
            for r in c.blocks.iter().flatten() {
                for (a, b) in edges(r) {
                    clearance = clearance.min(distance2(p, a, b));
                }
            }
        }
        // A road triangle straddling the boundary may belong to either
        // mesh. The terrain must still exist under that road on both sides.
        if (pos.y - start.y as f64).abs() * f64::from(CELL) < 5. {
            let layers: Vec<_> = chunks.iter().flat_map(|c| hits(c, p)).collect();
            assert!(
                layers.iter().any(|y| (y - h).abs() < 0.003),
                "missing terrain at {i}"
            );
            let error = layers
                .iter()
                .map(|y| (y - h - offset).abs())
                .fold(f32::INFINITY, f32::min);
            worst = worst.max(error);
            seam += 1;
        }
    }
    println!(
        "1201 samples, DEM {min:.3}..{max:.3}, min wall distance {:.3} projected m, {seam} seam samples, largest road error {worst:.5} m",
        clearance.sqrt()
    );
    assert!(seam > 0 && worst < 0.01);
}

#[test]
fn grouped_outlines_keep_courtyards_with_their_own_house() {
    let square = |p: Vec2, w: f32| vec![p, p + Vec2::X * w, p + Vec2::splat(w), p + Vec2::Y * w];
    let mut hole = square(Vec2::ONE, 2.);
    hole.reverse();
    let grouped = Feature {
        paths: vec![square(Vec2::ZERO, 4.), hole, square(Vec2::splat(10.), 4.)],
        ..default()
    };
    let roads = StreetEdges(vec![], lots(&grouped).collect());
    assert_eq!(roads.1.len(), 2);
    assert_eq!(roads.1[0].paths.len(), 2);
    assert!(!roads.on_lot(Vec2::splat(2.)));
    assert!(roads.on_lot(Vec2::splat(12.)));
}
