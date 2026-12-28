use super::*;

fn way(points: &[(i64, i32, i32)]) -> Record {
    Record {
        object: ObjectId {
            kind: Kind::Way,
            id: 42,
        },
        tags: vec![],
        members: vec![],
        points: points
            .iter()
            .map(|&(id, lon_e7, lat_e7)| (id, Point { lon_e7, lat_e7 }))
            .collect(),
    }
}

#[test]
fn z17_projection_and_window_match_desktop() {
    let c = Cell::at(106.827168, -6.1754049).unwrap();
    assert_eq!(
        c,
        Cell {
            x: 104430,
            y: 67788
        }
    );
    let cells = c.window(RADIUS).unwrap();
    assert_eq!(cells.len(), 49);
    assert_eq!(cells[0], c);
    assert!(
        cells
            .iter()
            .all(|k| k.x.abs_diff(c.x) <= 3 && k.y.abs_diff(c.y) <= 3)
    );
    assert!(c.window(-1).is_err());
    assert!(c.window(10000).is_err());
    assert!(Cell::at(f64::NAN, 0.).is_err());
    assert!(Cell::at(110., -90.).is_err());
}
#[test]
fn spanning_features_and_empty_corners() {
    let c = Cell::at(0.001, -0.001).unwrap();
    let line = way(&[(1, -200000, -10000), (2, 200000, -10000)]);
    assert!(line.intersects(c, c).unwrap());
    let area = way(&[
        (1, -300000, 300000),
        (2, 300000, 300000),
        (3, 300000, -300000),
        (4, -300000, -300000),
        (1, -300000, 300000),
    ]);
    assert!(area.intersects(c, c).unwrap());
    let around = way(&[
        (1, -300000, 300000),
        (2, 300000, 300000),
        (3, 300000, -300000),
    ]);
    assert!(!around.intersects(c, c).unwrap());
    for r in [line, area, around] {
        let mut keys = vec![];
        covering(bounds(r.points.iter().map(|x| x.1)).unwrap(), |key| {
            keys.push(key);
            Ok(())
        })
        .unwrap();
        assert!(keys.len() <= 4);
        assert!((0..=ZOOM).any(|s| keys.contains(&c.ancestor(s).key(s))))
    }
}

#[test]
fn rejects_broken_records() {
    assert!(Record::parse(&[]).is_err());
    let mut bytes = vec![0; 16];
    bytes[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Record::parse(&bytes).is_err());
    assert!(ObjectId::unpack(PARENT).is_err());
}

#[test]
#[ignore = "requires data/indonesia-z17 generated from the Geofabrik snapshot"]
fn local_indonesia_pack() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut w = Window::new(Index::open(&root.join("data/indonesia-z17")).unwrap());
    assert_eq!(w.index().manifest.unresolved_ways, 0);
    let mut n = 0;
    let places =
        fs::read_to_string(root.join("apps/info_loker/assets/indonesia/places.tsv")).unwrap();
    for row in places.lines() {
        let cols: Vec<_> = row.split('\t').collect();
        let c = Cell::at(cols[3].parse().unwrap(), cols[4].parse().unwrap()).unwrap();
        let stats = w.update(c, RADIUS).unwrap();
        assert_eq!(stats.cells, 49);
        assert!(stats.roads > 0 && stats.features > 0, "{}", cols[2]);
        let ids: std::collections::HashSet<_> = w.records().map(|r| r.object).collect();
        assert_eq!(ids.len(), stats.features);
        let same = w.update(c, RADIUS).unwrap();
        assert_eq!((same.loaded, same.evicted), (0, 0));
        let mut c2 = c;
        c2.x += 1;
        let adjacent = w.update(c2, RADIUS).unwrap();
        assert!(adjacent.retained > 0 && adjacent.evicted > 0);
        n += 1;
    }
    assert_eq!(n, 38);
    let c = Cell::at(106.7953, -6.29194).unwrap();
    let stats = w.update(c, RADIUS).unwrap();
    assert!(stats.roads > 0);
    let sample = w
        .records()
        .find(|r| r.tag("highway").is_some() && r.object.kind == Kind::Way)
        .unwrap()
        .object;
    let road = w.index().object(sample).unwrap().unwrap();
    assert_eq!(road.object, sample);
    assert!(!road.points.is_empty());
    let mut links = 0;
    let candidates: Vec<_> = w
        .records()
        .filter(|r| r.tag("highway").is_some())
        .map(|r| r.object)
        .take(100)
        .collect();
    for id in candidates {
        for r in w.index().parents(id).unwrap() {
            assert!(r.members.iter().any(|(k, _)| *k == id));
            assert_eq!(
                w.index().object(r.object).unwrap().unwrap().members,
                r.members
            );
            links += 1;
        }
    }
    assert!(links > 0);
}
