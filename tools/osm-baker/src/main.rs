//! CLI `osm-baker` (docs/05 §8).
//! Subcommand:
//!   demo-pack --out <dir>
//!   bake-pbf  --input <file.osm.pbf> --config <pack.json> --out <dir>
//!   scan      --dir <dir> --forbidden "nama1,nama2"

use osm_baker::anonymize::{anonymize_map, scan_text_for_leaks};
use osm_baker::baker::bake_chunks;
use osm_baker::collage::apply_collage_transform;
use osm_baker::model::{GeoBbox, PackConfig, RawBuilding, RawMap, RawPoi, RawRoad, Vec2};
use osm_baker::validate::{build_manifest, validate_pack};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("");
    let res = match cmd {
        #[cfg(feature = "pbf")]
        "index" => {
            let input = find_arg(&args, "--input").unwrap_or("data/indonesia-latest.osm.pbf");
            let out = find_arg(&args, "--out").unwrap_or("data/indonesia-z17");
            osm_baker::partition::build(Path::new(input), Path::new(out))
                .map(|m| println!("{m:#?}"))
                .map_err(|e| e.to_string())
        }
        "query" => query_index(&args).map_err(|e| e.to_string()),
        "demo-pack" => {
            let out = find_arg(&args, "--out")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("packs/p1_demo/out"));
            run_demo_pack(&out)
        }
        "bake-pbf" => {
            let input = find_arg(&args, "--input");
            let config = find_arg(&args, "--config");
            let out = find_arg(&args, "--out");
            match (input, config, out) {
                (Some(inp), Some(cfg_p), Some(out_p)) => {
                    run_bake_pbf(Path::new(inp), Path::new(cfg_p), Path::new(out_p))
                }
                _ => Err("Pemakaian: osm-baker bake-pbf --input <file.osm.pbf> --config <pack.json> --out <dir>".into()),
            }
        }
        "scan" => {
            let dir = find_arg(&args, "--dir");
            let list = find_arg(&args, "--forbidden").unwrap_or("");
            match dir {
                Some(d) => {
                    let forbidden: Vec<String> = list
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    run_scan(Path::new(d), &forbidden)
                }
                None => {
                    Err("Pemakaian: osm-baker scan --dir <dir> --forbidden \"nama1,nama2\"".into())
                }
            }
        }
        _ => Err(
            "Subcommand tersedia: demo-pack | bake-pbf | scan | index (fitur pbf) | query".into(),
        ),
    };

    if let Err(e) = res {
        eprintln!("ERR: {e}");
        std::process::exit(1);
    }
}

fn find_arg<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].as_str())
}

fn query_index(args: &[String]) -> std::io::Result<()> {
    use osm_baker::partition::{Cell, Index, RADIUS, Window};
    use std::io::{Error, ErrorKind};
    let usage = || {
        Error::new(
            ErrorKind::InvalidInput,
            "query [--index DIR] (--lat LAT --lon LON | --places places.tsv) [--radius 0..8] [--dump]",
        )
    };
    let dir = find_arg(args, "--index").unwrap_or("data/indonesia-z17");
    let mut window = Window::new(Index::open(Path::new(dir))?);
    let radius = match find_arg(args, "--radius") {
        Some(r) => r.parse().map_err(|_| usage())?,
        None => RADIUS,
    };
    let mut run = |label: &str, lon: &str, lat: &str| -> std::io::Result<()> {
        let center = Cell::at(
            lon.parse().map_err(|_| usage())?,
            lat.parse().map_err(|_| usage())?,
        )?;
        let start = std::time::Instant::now();
        let stats = window.update(center, radius)?;
        println!(
            "{}",
            serde_json::json!({"name":label,"cell":center,"stats":stats,"ms":start.elapsed().as_millis()})
        );
        if args.iter().any(|a| a == "--dump") {
            for r in window.records() {
                println!("{}", serde_json::to_string(r)?)
            }
        }
        Ok(())
    };
    if let Some(places) = find_arg(args, "--places") {
        for line in fs::read_to_string(places)?.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            if fields.len() != 5 {
                return Err(usage());
            }
            run(fields[2], fields[3], fields[4])?;
        }
        Ok(())
    } else {
        run(
            "point",
            find_arg(args, "--lon").ok_or_else(usage)?,
            find_arg(args, "--lat").ok_or_else(usage)?,
        )
    }
}

fn run_demo_pack(out_dir: &Path) -> Result<(), String> {
    let cfg = PackConfig {
        id: "p1_demo_gemah".into(),
        display_name: "Terminal & Pasar Gemah (Demo Sintetis)".into(),
        bbox: GeoBbox {
            min_lat: -0.002,
            min_lon: -0.002,
            max_lat: 0.002,
            max_lon: 0.002,
        },
        seed: 20261225,
        chunk_size_m: 128.0,
        rotate_deg: 90.0,
        mirror_x: true,
        mirror_y: false,
        shift_x: 0.0,
        shift_y: 0.0,
        simplify_tolerance_m: 0.5,
        max_triangles_per_chunk: 50_000,
        extra_forbidden_names: vec![
            "jakarta".into(),
            "surabaya".into(),
            "jalan sudirman".into(),
            "bank bca".into(),
            "pt freeport".into(),
        ],
    };

    // Peta sintetis berisi jebakan nama nyata untuk membuktikan anonimisasi bekerja.
    let mut map = RawMap {
        roads: vec![
            RawRoad {
                points: vec![Vec2 { x: -160.0, y: 0.0 }, Vec2 { x: 160.0, y: 0.0 }],
                tags: BTreeMap::from([
                    ("highway".into(), "primary".into()),
                    ("lanes".into(), "4".into()),
                    ("name".into(), "Jalan Sudirman".into()),
                    ("ref".into(), "JKT-01".into()),
                ]),
                fictional_name: None,
            },
            RawRoad {
                points: vec![Vec2 { x: 0.0, y: -160.0 }, Vec2 { x: 0.0, y: 160.0 }],
                tags: BTreeMap::from([
                    ("highway".into(), "secondary".into()),
                    ("name".into(), "Jalan Surabaya Raya".into()),
                ]),
                fictional_name: None,
            },
        ],
        buildings: vec![
            RawBuilding {
                outer: rect(-40.0, -35.0, 24.0, 18.0),
                holes: vec![],
                tags: BTreeMap::from([
                    ("building".into(), "commercial".into()),
                    ("building:levels".into(), "3".into()),
                    ("brand".into(), "Bank BCA".into()),
                    ("phone".into(), "021-555-9999".into()),
                ]),
            },
            RawBuilding {
                outer: rect(20.0, 18.0, 28.0, 22.0),
                holes: vec![],
                tags: BTreeMap::from([
                    ("building".into(), "retail".into()),
                    ("amenity".into(), "marketplace".into()),
                    ("name".into(), "Pasar Jakarta".into()),
                ]),
            },
            RawBuilding {
                outer: rect(-110.0, 30.0, 35.0, 24.0),
                holes: vec![],
                tags: BTreeMap::from([
                    ("building".into(), "industrial".into()),
                    ("height".into(), "14m".into()),
                    ("operator".into(), "PT Freeport".into()),
                ]),
            },
        ],
        lands: vec![],
        pois: vec![
            RawPoi {
                pos: Vec2 { x: -12.0, y: 14.0 },
                tags: BTreeMap::from([
                    ("amenity".into(), "bus_station".into()),
                    ("name".into(), "Terminal Jakarta Pusat".into()),
                ]),
                fictional_name: None,
            },
            RawPoi {
                pos: Vec2 { x: 16.0, y: -14.0 },
                tags: BTreeMap::from([
                    ("amenity".into(), "parking".into()),
                    ("name".into(), "Parkir Sudirman".into()),
                ]),
                fictional_name: None,
            },
        ],
        source_names: vec![],
    };

    finalize_and_write(&mut map, &cfg, out_dir)
}

#[cfg(feature = "pbf")]
fn run_bake_pbf(input: &Path, config_path: &Path, out_dir: &Path) -> Result<(), String> {
    let raw_cfg = fs::read_to_string(config_path)
        .map_err(|e| format!("gagal baca config {}: {e}", config_path.display()))?;
    let cfg: PackConfig =
        serde_json::from_str(&raw_cfg).map_err(|e| format!("config JSON tidak valid: {e}"))?;
    let mut map = osm_baker::pbf::read_pbf_aoi(input, cfg.bbox)?;
    finalize_and_write(&mut map, &cfg, out_dir)
}

#[cfg(not(feature = "pbf"))]
fn run_bake_pbf(_input: &Path, _config_path: &Path, _out_dir: &Path) -> Result<(), String> {
    Err("Fitur `pbf` dinonaktifkan saat kompilasi".into())
}

fn finalize_and_write(map: &mut RawMap, cfg: &PackConfig, out_dir: &Path) -> Result<(), String> {
    let anon = anonymize_map(map, cfg.seed, &cfg.extra_forbidden_names);
    let mut forbidden = cfg.extra_forbidden_names.clone();
    forbidden.extend(map.source_names.iter().cloned());

    apply_collage_transform(map, cfg);
    let chunks = bake_chunks(map, cfg);
    let report = validate_pack(&chunks, cfg, &forbidden);
    if !report.is_ok() {
        return Err(format!(
            "Validasi gagal: errors={:?}, leaks={:?}",
            report.errors, report.forbidden_leaks
        ));
    }

    fs::create_dir_all(out_dir)
        .map_err(|e| format!("gagal buat dir {}: {e}", out_dir.display()))?;
    let mut chunk_files = Vec::new();
    for ch in &chunks {
        let fname = format!("chunk_{}_{}.json", ch.cx, ch.cz);
        let body = serde_json::to_string(ch).map_err(|e| e.to_string())?;
        fs::write(out_dir.join(&fname), body).map_err(|e| e.to_string())?;
        chunk_files.push(fname);
    }

    let manifest = build_manifest(cfg, chunk_files, &report, anon.dropped_tags);
    let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("manifest.json"), manifest_json).map_err(|e| e.to_string())?;

    println!("=== INFO LOKER osm-baker ===");
    println!("Pack            : {} ({})", cfg.id, cfg.display_name);
    println!("Chunks          : {}", chunks.len());
    println!("Bangunan        : {}", report.total_buildings);
    println!("Segmen jalan    : {}", report.total_road_segments);
    println!("Total segitiga  : {}", report.total_triangles);
    println!("Slot gameplay   : {}", report.total_slots);
    println!("Tag dibuang     : {}", anon.dropped_tags);
    println!("Bocor nama nyata: {}", report.forbidden_leaks.len());
    println!("Output          : {}", out_dir.display());
    Ok(())
}

fn run_scan(dir: &Path, forbidden: &[String]) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("gagal baca dir: {e}"))?;
    let mut leaks = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            for hit in scan_text_for_leaks(&text, forbidden) {
                leaks.push(format!("{} -> {}", path.display(), hit));
            }
        }
    }
    if leaks.is_empty() {
        println!("SCAN OK: 0 kebocoran nama nyata di {}", dir.display());
        Ok(())
    } else {
        Err(format!("Kebocoran ditemukan:\n{}", leaks.join("\n")))
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Vec<Vec2> {
    vec![
        Vec2 { x, y },
        Vec2 { x: x + w, y },
        Vec2 { x: x + w, y: y + h },
        Vec2 { x, y: y + h },
    ]
}
