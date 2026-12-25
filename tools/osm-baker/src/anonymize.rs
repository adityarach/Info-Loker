//! Anonimisasi ketat sesuai docs/05 §5.2 & docs/08 §4.2:
//! - Prinsip WHITELIST tag (seluruh tag teks/nama/merek/kontak/alamat dibuang otomatis).
//! - Generator nama fiktif bernuansa Nusantara + cek tabrakan terhadap nama nyata.
//! - Pemindai kebocoran nama nyata untuk CI.

use crate::model::RawMap;
use std::collections::{BTreeMap, HashSet};

/// Whitelist ketat: hanya tag struktural/geometri/semantik ini yang boleh bertahan.
const ALLOWED_TAGS: &[&str] = &[
    "highway",
    "lanes",
    "oneway",
    "bridge",
    "tunnel",
    "layer",
    "surface",
    "lit",
    "sidewalk",
    "building",
    "building:levels",
    "height",
    "roof:shape",
    "landuse",
    "natural",
    "waterway",
    "railway",
    "leisure",
    "amenity",
    "shop",
    "barrier",
    "public_transport",
];

/// Prefix/key sumber yang dikumpulkan untuk dijadikan blocklist anti-bocor sebelum dibuang.
const SENSITIVE_TEXT_KEYS: &[&str] = &[
    "name",
    "alt_name",
    "old_name",
    "official_name",
    "brand",
    "operator",
    "network",
    "addr:street",
    "addr:city",
];

const STREET_PREFIXES: &[&str] = &["Jalan", "Gang", "Lorong", "Simpang"];
const SYLLABLES_A: &[&str] = &[
    "Gema", "Cakra", "Tirta", "Rimba", "Wana", "Karya", "Daya", "Puri", "Arta", "Loka", "Sakti",
    "Nusa", "Kencana", "Raga", "Sinar", "Bintang", "Teras", "Warga",
];
const SYLLABLES_B: &[&str] = &[
    "Lestara", "Mulyo", "Rindang", "Teduh", "Subur", "Sejuk", "Damai", "Harap", "Gemah", "Sentosa",
    "Pustaka", "Tama", "Kerta", "Wibawa", "Karsa", "Bina",
];
const PLACE_TYPES: &[&str] = &["Pasar", "Terminal", "Pelataran", "Pos", "Kios", "Balai"];

pub struct AnonymizeReport {
    pub dropped_tags: usize,
    pub forbidden_count: usize,
    pub renamed_roads: usize,
    pub renamed_pois: usize,
}

/// Bersihkan seluruh tag sesuai whitelist, kumpulkan nama sumber untuk blocklist,
/// dan beri nama fiktif bebas tabrakan.
pub fn anonymize_map(map: &mut RawMap, seed: u64, extra_forbidden: &[String]) -> AnonymizeReport {
    let mut forbidden: HashSet<String> = HashSet::new();
    for s in extra_forbidden {
        if let Some(n) = normalize_token(s) {
            forbidden.insert(n);
        }
    }
    for s in &map.source_names {
        if let Some(n) = normalize_token(s) {
            forbidden.insert(n);
        }
    }

    let mut dropped_tags = 0usize;

    for r in &mut map.roads {
        dropped_tags += collect_and_whitelist(&mut r.tags, &mut forbidden, &mut map.source_names);
    }
    for b in &mut map.buildings {
        dropped_tags += collect_and_whitelist(&mut b.tags, &mut forbidden, &mut map.source_names);
    }
    for p in &mut map.pois {
        dropped_tags += collect_and_whitelist(&mut p.tags, &mut forbidden, &mut map.source_names);
    }

    let mut rng = seed ^ 0xA5A5_5A5A_F0F0_0F0F;
    let mut used_names = HashSet::new();
    let mut renamed_roads = 0usize;
    for r in &mut map.roads {
        let name = gen_unique_name(&mut rng, true, &forbidden, &mut used_names);
        r.fictional_name = Some(name);
        renamed_roads += 1;
    }

    let mut renamed_pois = 0usize;
    for p in &mut map.pois {
        let name = gen_unique_name(&mut rng, false, &forbidden, &mut used_names);
        p.fictional_name = Some(name);
        renamed_pois += 1;
    }

    AnonymizeReport {
        dropped_tags,
        forbidden_count: forbidden.len(),
        renamed_roads,
        renamed_pois,
    }
}

fn collect_and_whitelist(
    tags: &mut BTreeMap<String, String>,
    forbidden: &mut HashSet<String>,
    source_names: &mut Vec<String>,
) -> usize {
    for (k, v) in tags.iter() {
        if (k.starts_with("name") || SENSITIVE_TEXT_KEYS.contains(&k.as_str()))
            && v.trim().len() >= 3
        {
            if let Some(n) = normalize_token(v) {
                forbidden.insert(n);
            }
            source_names.push(v.clone());
        }
    }
    let before = tags.len();
    tags.retain(|k, _| ALLOWED_TAGS.contains(&k.as_str()));
    before - tags.len()
}

fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn gen_unique_name(
    rng: &mut u64,
    is_road: bool,
    forbidden: &HashSet<String>,
    used: &mut HashSet<String>,
) -> String {
    for attempt in 0..64u32 {
        let prefix = if is_road {
            STREET_PREFIXES[(next_u64(rng) as usize) % STREET_PREFIXES.len()]
        } else {
            PLACE_TYPES[(next_u64(rng) as usize) % PLACE_TYPES.len()]
        };
        let a = SYLLABLES_A[(next_u64(rng) as usize) % SYLLABLES_A.len()];
        let b = SYLLABLES_B[(next_u64(rng) as usize) % SYLLABLES_B.len()];
        let candidate = if attempt < 16 {
            format!("{prefix} {a} {b}")
        } else {
            let num = (next_u64(rng) % 99) + 1;
            format!("{prefix} {a} {b} {num}")
        };

        let norm = normalize_token(&candidate).unwrap_or_default();
        let has_forbidden_word = norm.split_whitespace().any(|w| forbidden.contains(w));
        if !has_forbidden_word
            && !forbidden.contains(&norm)
            && !used.contains(&norm)
            && !close_to_any(&norm, forbidden)
        {
            used.insert(norm);
            return candidate;
        }
    }
    let fallback = format!("Ruas Fiktif {}", next_u64(rng) % 100_000);
    used.insert(normalize_token(&fallback).unwrap_or_default());
    fallback
}

/// Tolak nama fiktif yang terlalu mirip (jarak edit Levenshtein <= 1) dengan nama sumber.
fn close_to_any(candidate: &str, forbidden: &HashSet<String>) -> bool {
    if candidate.len() < 5 {
        return false;
    }
    for f in forbidden {
        if f.len() >= 5
            && (f.len() as isize - candidate.len() as isize).abs() <= 1
            && is_edit_dist_le1(candidate, f)
        {
            return true;
        }
    }
    false
}

fn is_edit_dist_le1(a: &str, b: &str) -> bool {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let (mut i, mut j, mut edits) = (0, 0, 0);
    while i < ac.len() && j < bc.len() {
        if ac[i] == bc[j] {
            i += 1;
            j += 1;
        } else {
            edits += 1;
            if edits > 1 {
                return false;
            }
            if ac.len() > bc.len() {
                i += 1;
            } else if bc.len() > ac.len() {
                j += 1;
            } else {
                i += 1;
                j += 1;
            }
        }
    }
    edits + (ac.len() - i) + (bc.len() - j) <= 1
}

/// Pindai teks keluaran (manifest/chunk) terhadap daftar nama nyata yang dilarang.
/// Menggunakan batas kata/normalisasi agar tidak memicu false positive parsial.
pub fn scan_text_for_leaks(text: &str, forbidden: &[String]) -> Vec<String> {
    let low = text.to_lowercase();
    let mut hits = Vec::new();
    for raw in forbidden {
        let trimmed = raw.trim().to_lowercase();
        if trimmed.len() < 4 {
            continue;
        }
        let found = if trimmed.contains(' ') {
            low.contains(&trimmed)
        } else {
            low.split(|c: char| !c.is_alphanumeric())
                .any(|tok| tok == trimmed)
        };
        if found {
            hits.push(raw.clone());
        }
    }
    hits.sort();
    hits.dedup();
    hits
}

pub fn normalize_token(s: &str) -> Option<String> {
    let out: String = s
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ')
        .collect();
    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    (collapsed.len() >= 3).then_some(collapsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{RawBuilding, RawRoad, Vec2};

    #[test]
    fn whitelist_strips_all_real_name_and_contact_tags() {
        let mut map = RawMap {
            roads: vec![RawRoad {
                points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 10.0, y: 0.0 }],
                tags: BTreeMap::from([
                    ("highway".into(), "primary".into()),
                    ("name".into(), "Jalan Sudirman".into()),
                    ("ref".into(), "JKT-01".into()),
                    ("operator".into(), "Pemda Nyata".into()),
                ]),
                fictional_name: None,
            }],
            buildings: vec![RawBuilding {
                outer: vec![
                    Vec2 { x: 0.0, y: 0.0 },
                    Vec2 { x: 5.0, y: 0.0 },
                    Vec2 { x: 5.0, y: 5.0 },
                ],
                holes: vec![],
                tags: BTreeMap::from([
                    ("building".into(), "commercial".into()),
                    ("brand".into(), "Toko Nyata".into()),
                    ("phone".into(), "08123456789".into()),
                    ("addr:street".into(), "Jalan Sudirman".into()),
                ]),
            }],
            lands: vec![],
            pois: vec![],
            source_names: vec![],
        };

        let rep = anonymize_map(&mut map, 7, &["jakarta".into()]);
        assert_eq!(rep.dropped_tags, 6);
        assert!(map.roads[0].tags.contains_key("highway"));
        assert!(!map.roads[0].tags.contains_key("name"));
        assert!(!map.buildings[0].tags.contains_key("brand"));
        assert!(!map.buildings[0].tags.contains_key("phone"));
        let generated = map.roads[0].fictional_name.as_deref().unwrap();
        assert_ne!(generated.to_lowercase(), "jalan sudirman");
    }

    #[test]
    fn leak_scanner_detects_exact_name_without_false_positive() {
        let leaks = scan_text_for_leaks(
            "Selamat datang di pabrik jalan sudirman",
            &["bri".into(), "jalan sudirman".into(), "jakarta".into()],
        );
        assert_eq!(leaks, vec!["jalan sudirman".to_string()]);
    }
}
