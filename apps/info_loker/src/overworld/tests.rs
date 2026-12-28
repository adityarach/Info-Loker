use super::*;
#[test]
fn national_boundary_includes_remote_islands_excludes_neighbours() {
    for (lon, lat) in [
        (95.32, 5.89),
        (141.00, -8.3),
        (127.6, 0.74),
        (128.18, -3.7),
        (106.82, -6.17),
        (108.38, 3.94),
        (122.87, -10.74),
    ] {
        assert!(data::inside(project(lon, lat)), "{lon},{lat}");
    }
    for (lon, lat) in [
        (125.58, -8.56),
        (124.38, -9.21),
        (103.85, 1.29),
        (147., -6.),
        (100., -24.),
    ] {
        assert!(!data::inside(project(lon, lat)), "{lon},{lat}");
    }
}
#[test]
fn atlas_covers_all_admin_centres() {
    let places = data::places();
    assert_eq!(places.len(), 38);
    let mut total = 0;
    for (_, city, p) in places {
        assert!(data::inside(p), "{city}");
        let ll = coord(p);
        assert!(project(ll.x, ll.y).distance(p) < 1e-7);
        let key = p.as_ivec2() / 8;
        let t = data::Tile::load(key);
        assert!(t.detailed && t.precise, "{city}");
        let h = t.height(local(p, key));
        assert!(h.is_finite() && h < 5050., "{city} elevation {h}");
        let c = mesh::make(&t, p.as_ivec2(), None);
        assert!(c.mesh.count_vertices() > 10000);
        total += c.blocks.len();
        println!(
            "{city} | {h:.1} m | {} buildings | {} paths",
            c.blocks.len(),
            c.streets
        );
    }
    assert!(total > 200);
}
#[test]
fn border_between_neighbouring_cells_uses_identical_elevation() {
    let a = data::Tile::load(IVec2::new(13052, 8473));
    let b = data::Tile::load(IVec2::new(13053, 8473));
    for i in 0..64 {
        let y = TILE * i as f32 / 64.;
        assert!((a.height(Vec2::new(TILE, y)) - b.height(Vec2::new(0., y))).abs() < 0.02)
    }
}
#[test]
fn invalid_coordinates_and_truncated_data_do_not_spawn() {
    for s in ["", "NaN,106", "-6,inf", "-999,112", "-6,104,45"] {
        assert!(parse_point(s).is_none())
    }
    assert!(data::inside(parse_point("-6.1754, 106.8272").unwrap()));
    for bytes in [&[26, 2, 0][..], &[255; 14], &[26, 1, 255]] {
        assert!(mvt::decode(bytes, false).is_err())
    }
}
#[test]
fn walking_respects_polygon_footprints() {
    let footprints = [vec![vec![
        Vec2::ZERO,
        Vec2::X * 3.,
        Vec2::splat(3.),
        Vec2::Y * 3.,
    ]]];
    assert!(mesh::blocked(&footprints, Vec2::ONE));
    assert!(mesh::blocked(&footprints, Vec2::new(1., -0.2)));
    assert!(!mesh::blocked(&footprints, Vec2::splat(5.)));
}

#[test]
#[ignore = "Contacts the public OpenFreeMap and Mapzen endpoints"]
fn stream_outside_seed() {
    for (lon, lat) in [(106.7953, -6.29194), (108.38, 3.94)] {
        let p = project(lon, lat);
        assert!(data::inside(p));
        let tile = data::Tile::load(p.as_ivec2() / 8);
        assert!(
            tile.detailed && tile.precise,
            "{lon} {lat}, vector={} DEM={}",
            tile.detailed,
            tile.precise
        );
        assert!(!tile.features.is_empty());
    }
}

#[test]
fn offline_window_for_every_province() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/indonesia");
    let mut covered = std::collections::HashSet::new();
    for (_, city, p) in data::places() {
        for dy in -3..=3 {
            for dx in -3..=3 {
                let key = (p.as_ivec2() + IVec2::new(dx, dy)) / 8;
                if covered.insert(key) {
                    assert!(
                        root.join(format!("14-{}-{}.mvt", key.x, key.y)).is_file(),
                        "{city}"
                    );
                    assert!(
                        root.join(format!("12-{}-{}.png", key.x / 4, key.y / 4))
                            .is_file(),
                        "{city}"
                    );
                    let t = data::Tile::load(key);
                    assert!(t.detailed && t.precise, "{city}");
                }
            }
        }
    }
}
#[test]
fn f10_round_trip_preserves_the_city() {
    let mut app = App::new();
    let mut game = GameSession::init();
    game.phase = GamePhase::Playing;
    let pos = game.player_pos;
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .insert_resource(game)
        .insert_resource(UiFonts {
            body: default(),
            bold: default(),
            typewriter: default(),
            mono_old: default(),
            hand: default(),
        })
        .init_resource::<crate::ui::PendingUiActions>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Atlas>()
        .add_systems(Update, toggle);
    let old = app
        .world_mut()
        .spawn((Camera::default(), FollowCamera::default()))
        .id();
    app.world_mut().spawn(CursorOptions::default());
    app.update();
    for active in [true, false] {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F10);
        app.update();
        let w = app.world_mut();
        assert_eq!(w.resource::<Atlas>().active, active);
        assert_ne!(w.get::<Camera>(old).unwrap().is_active, active);
        assert_eq!(w.resource::<GameSession>().player_pos, pos);
        assert!(w.resource::<GameSession>().phase == GamePhase::Playing);
        if !active {
            assert_eq!(w.query::<&National>().iter(w).count(), 0)
        }
    }
}

#[test]
#[ignore = "requires data/indonesia-z17 and INFO_LOKER_OFFLINE=1"]
fn local_mesh_national() {
    use osm_baker::partition::{Index, Window};
    assert!(std::env::var_os("INFO_LOKER_OFFLINE").is_some());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/indonesia-z17");
    let mut w = Window::new(Index::open(&root).unwrap());
    let mut places = data::places();
    places.extend([
        ("Jakarta", "TB Simatupang", project(106.7953, -6.29194)),
        ("Kepri", "Natuna", project(108.38, 3.94)),
    ]);
    let mut counts = [0; 4];
    for (_, name, p) in places {
        let c = p.as_ivec2();
        let cell = Cell {
            x: c.x as u32,
            y: c.y as u32,
        };
        w.update(cell, RADIUS).unwrap();
        let scene = geofabrik::scene(&mut w, cell).unwrap();
        let key = c / 8;
        let t = data::Tile::load_for(key, true);
        assert!(t.features.iter().all(|f| f.class == "ocean"));
        assert!(t.precise, "missing DEM in {name}");
        let local = &scene[&key];
        let chunk = mesh::make(&t, c, Some(local));
        assert!(chunk.mesh.count_vertices() >= 48 * 48 * 6);
        assert!(chunk.streets > 0, "{name} missing roads");
        if matches!(name, "TB Simatupang" | "Natuna") {
            assert!(!chunk.blocks.is_empty());
            assert!(t.features.is_empty());
        }
        let wet = local
            .iter()
            .filter(|f| matches!(f.layer.as_str(), "water" | "waterway"))
            .count();
        counts[0] += chunk.blocks.len();
        counts[1] += chunk.streets;
        counts[2] += wet;
        counts[3] += 1;
        println!(
            "{name}: {} footprints, {} paths, {wet} water features, {} vertices",
            chunk.blocks.len(),
            chunk.streets,
            chunk.mesh.count_vertices()
        );
        if matches!(name, "Jakarta" | "TB Simatupang" | "Natuna" | "Ambon") {
            let mut tiles = HashMap::new();
            for c in cell.window(RADIUS).unwrap() {
                let c = IVec2::new(c.x as i32, c.y as i32);
                let tile = tiles
                    .entry(c / 8)
                    .or_insert_with(|| data::Tile::load_for(c / 8, true));
                let built = mesh::make(tile, c, Some(&scene[&(c / 8)]));
                assert!(built.mesh.count_vertices() >= 48 * 48 * 6);
            }
        }
    }
    println!("total {counts:?}");
    assert!(counts[0] > 200 && counts[1] > 100 && counts[2] > 10 && counts[3] == 40);
}

#[test]
#[ignore = "requires local national index and offline mode"]
fn partition_budget() {
    use osm_baker::partition::{Index, Window};
    assert!(std::env::var_os("INFO_LOKER_OFFLINE").is_some());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/indonesia-z17");
    let mut w = Window::new(Index::open(&root).unwrap());
    let full = std::env::var_os("INFO_LOKER_TEST_FULL_DETAIL").is_some();
    for (name, p) in [
        ("Jakarta", project(106.7953, -6.29194)),
        ("Yogyakarta", project(110.365, -7.8)),
        ("Ambon", project(128.181, -3.695)),
    ] {
        let start = std::time::Instant::now();
        let c = p.as_ivec2();
        let center = Cell {
            x: c.x as u32,
            y: c.y as u32,
        };
        w.update(center, RADIUS).unwrap();
        let scene = geofabrik::scene(&mut w, center).unwrap();
        let mut tiles = HashMap::new();
        let mut chunks = Vec::new();
        let mut vertices = [0usize; 3];
        for cell in center.window(RADIUS).unwrap() {
            let k = IVec2::new(cell.x as i32, cell.y as i32);
            let tile = tiles
                .entry(k / 8)
                .or_insert_with(|| data::Tile::load_for(k / 8, true));
            let lod = if full {
                mesh::Lod::Near
            } else {
                mesh::Lod::at(k, c)
            };
            let chunk = mesh::make_lod(tile, k, Some(&scene[&(k / 8)]), lod);
            vertices[((k - c).abs().max_element() as usize).saturating_sub(1)] +=
                chunk.mesh.count_vertices();
            chunks.push(chunk);
        }
        println!(
            "{name} {vertices:?} {} bytes {} ms",
            chunks
                .iter()
                .map(|c| c.mesh.count_vertices() as u64 * c.mesh.get_vertex_size())
                .sum::<u64>(),
            start.elapsed().as_millis()
        );
        assert_eq!(chunks.len(), 49);
    }
}

#[test]
fn lod_plan_stays_stable_at_a_cell_boundary() {
    let mut plan = StreamPlan::default();
    let start = IVec2::new(104400, 67760);
    let p = start.as_dvec2() + 0.5;
    plan.update(p);
    let mut counts = [0; 3];
    for &k in &plan.cells {
        counts[mesh::Lod::at(k, plan.anchor) as usize] += 1;
    }
    assert_eq!(counts, [9, 16, 24]);
    for dx in [0.51, 0.49, 0.58] {
        plan.update(p + DVec2::X * dx);
        assert_eq!(plan.anchor, start);
        assert_eq!(plan.cells[0], (p + DVec2::X * dx).as_ivec2());
    }
    plan.update(p + DVec2::X * 0.65);
    assert_eq!(plan.anchor, start + IVec2::X);
    plan.update(p + DVec2::X * 0.47);
    assert_eq!(plan.anchor, start + IVec2::X);
    plan.update(project(128.18, -3.7));
    assert_eq!(plan.anchor, plan.cells[0]);
}

#[test]
fn lod_keeps_collisions_and_reduces_vertices() {
    let mut total = [0; 3];
    for (_, name, p) in data::places() {
        if !matches!(name, "Jakarta" | "Ambon" | "Yogyakarta") {
            continue;
        }
        let key = p.as_ivec2();
        let tile = data::Tile::load(key / 8);
        let near = mesh::make(&tile, key, None);
        let mut last = near.mesh.count_vertices();
        total[0] += last;
        for lod in [mesh::Lod::Mid, mesh::Lod::Far] {
            let built = mesh::make_lod(&tile, key, None, lod);
            assert_eq!(near.blocks, built.blocks);
            assert_eq!(near.water, built.water);
            assert_eq!(near.trunks, built.trunks);
            assert_eq!(near.streets, built.streets);
            assert_eq!(near.crossings, built.crossings);
            let count = built.mesh.count_vertices();
            assert!(count < last);
            last = count;
            total[lod as usize] += count;
        }
    }
    assert!(total[2] < total[0] / 2);
}

#[test]
fn ocean_mask_matches_standard_tiles() {
    let mut oceans = 0;
    for (_, _, p) in data::places() {
        let key = p.as_ivec2() / 8;
        let full = data::Tile::load(key);
        let mask = data::Tile::load_for(key, true);
        let original = full
            .features
            .iter()
            .filter(|f| f.layer == "water" && f.class == "ocean")
            .map(|f| &f.paths);
        assert!(original.eq(mask.features.iter().map(|f| &f.paths)));
        oceans += mask.features.len();
    }
    assert!(oceans > 0);
}

#[test]
#[ignore = "requires offline mode and national index"]
fn headless_lod_stream() {
    assert!(std::env::var_os("INFO_LOKER_OFFLINE").is_some());
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_resource::<Atlas>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, stream);
    let p = project(106.7953, -6.29194).floor() + 0.5;
    app.world_mut().resource_mut::<Atlas>().enter();
    for (pos, overlap) in [
        (p, 0),
        (p + DVec2::X * 0.52, 42),
        (p + DVec2::X, 49),
        (p, 42),
        (project(128.181, -3.695), 0),
    ] {
        app.world_mut().resource_mut::<Atlas>().pos = pos;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            app.update();
            let a = app.world().resource::<Atlas>();
            assert!(a.visible.len() >= overlap && a.visible.len() <= 49);
            assert!(a.jobs.len() <= 3 && a.loading.len() <= 4 && a.tiles.len() <= 4);
            assert!(a.visible.keys().all(|k| a.plan.cells.contains(k)));
            if a.plan.settled && a.local.ready() {
                assert!(a.local.active());
                assert_eq!(a.visible.len(), 49);
                assert!(
                    a.visible
                        .iter()
                        .all(|(k, v)| v.lod == mesh::Lod::at(*k, a.plan.anchor))
                );
                let w = app.world_mut();
                assert_eq!(w.query::<&Mesh3d>().iter(w).count(), 49);
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}
