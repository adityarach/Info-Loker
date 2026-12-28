//! Read-only spatial pack. The Bevy client only needs this module, not the PBF decoder.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

#[cfg(feature = "pbf")]
mod build;
#[cfg(feature = "pbf")]
pub use build::build;

pub const ZOOM: u32 = 17;
pub const WORLD: u32 = 1 << ZOOM;
pub const RADIUS: i32 = 3;
const FORMAT: u32 = 1;
const PAGE: usize = 256;
const MAX_RECORD: usize = 32 * 1024 * 1024;
const PARENT: u64 = 1 << 63;
const ID_BITS: u32 = 60;

pub fn project(lon: f64, lat: f64) -> [f64; 2] {
    [
        (lon + 180.) / 360. * WORLD as f64,
        (1. - lat.to_radians().tan().asinh() / std::f64::consts::PI) * 0.5 * WORLD as f64,
    ]
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Cell {
    pub x: u32,
    pub y: u32,
}
impl Cell {
    pub fn at(lon: f64, lat: f64) -> io::Result<Self> {
        let [x, y] = project(lon, lat);
        if !(-86.0..86.0).contains(&lat) || ![x, y].iter().all(|n| (0.0..WORLD as f64).contains(n))
        {
            return Err(invalid("koordinat di luar Web Mercator"));
        }
        Ok(Self {
            x: x as u32,
            y: y as u32,
        })
    }
    fn ancestor(self, shift: u32) -> Self {
        Self {
            x: self.x >> shift,
            y: self.y >> shift,
        }
    }
    // Leading marker bit keeps keys for different resolutions disjoint.
    fn key(self, shift: u32) -> u64 {
        let z = ZOOM - shift;
        (1u64 << (2 * z)) | ((self.x as u64) << z) | self.y as u64
    }
    pub fn window(self, r: i32) -> io::Result<Vec<Cell>> {
        if self.x >= WORLD || self.y >= WORLD || !(0..=8).contains(&r) {
            return Err(invalid("petak atau radius salah"));
        }
        let mut cells = vec![];
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (self.x as i32 + dx, self.y as i32 + dy);
                if (0..WORLD as i32).contains(&x) && (0..WORLD as i32).contains(&y) {
                    cells.push(Cell {
                        x: x as u32,
                        y: y as u32,
                    });
                }
            }
        }
        cells.sort_by_key(|c| self.x.abs_diff(c.x).pow(2) + self.y.abs_diff(c.y).pow(2));
        Ok(cells)
    }
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Manifest {
    pub format: u32,
    pub zoom: u32,
    pub source: String,
    pub source_bytes: u64,
    pub nodes: u64,
    pub tagged_nodes: u64,
    pub ways: u64,
    pub relations: u64,
    pub missing_node_refs: u64,
    pub unresolved_ways: u64,
    pub incomplete_members: u64,
    pub occupied_leaf_cells: u64,
    pub occupied_parent_cells: u64,
    pub entries: u64,
    pub record_bytes: u64,
    pub objects: u64,
}

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[repr(u8)]
pub enum Kind {
    Node = 0,
    Way = 1,
    Relation = 2,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct ObjectId {
    pub kind: Kind,
    pub id: i64,
}
impl ObjectId {
    fn packed(self) -> io::Result<u64> {
        if !(0..1i64 << ID_BITS).contains(&self.id) {
            return Err(invalid("ID objek OSM salah"));
        }
        Ok(((self.kind as u64) << ID_BITS) | self.id as u64)
    }
    fn unpack(v: u64) -> io::Result<Self> {
        let kind = match v >> ID_BITS {
            0 => Kind::Node,
            1 => Kind::Way,
            2 => Kind::Relation,
            _ => return Err(invalid("tipe OSM salah")),
        };
        Ok(Self {
            kind,
            id: (v & ((1 << ID_BITS) - 1)) as i64,
        })
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Point {
    pub lon_e7: i32,
    pub lat_e7: i32,
}
impl Point {
    fn cell(self) -> io::Result<Cell> {
        Cell::at(self.lon_e7 as f64 / 1e7, self.lat_e7 as f64 / 1e7)
    }
}
#[derive(Serialize, Debug)]
pub struct Record {
    pub object: ObjectId,
    pub tags: Vec<(String, String)>,
    /// Node IDs and exact WGS84 coordinates in 10^-7 degrees.
    pub points: Vec<(i64, Point)>,
    pub members: Vec<(ObjectId, String)>,
}

// A small object stays in one or a few leaf cells. Long ways are stored once,
// referenced by at most four coarser cells and filtered again on lookup.
fn bounds(points: impl Iterator<Item = Point>) -> io::Result<(Cell, Cell)> {
    let (mut x, mut y, mut u, mut v) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for p in points {
        x = x.min(p.lon_e7);
        y = y.min(p.lat_e7);
        u = u.max(p.lon_e7);
        v = v.max(p.lat_e7);
    }
    if x > u {
        return Err(invalid("geometri kosong"));
    }
    Ok((
        Point {
            lon_e7: x,
            lat_e7: v,
        }
        .cell()?,
        Point {
            lon_e7: u,
            lat_e7: y,
        }
        .cell()?,
    ))
}
#[cfg(any(feature = "pbf", test))]
fn covering(
    (mut a, mut b): (Cell, Cell),
    mut emit: impl FnMut(u64) -> io::Result<()>,
) -> io::Result<()> {
    let mut shift = 0;
    while b.x - a.x > 1 || b.y - a.y > 1 {
        a = a.ancestor(1);
        b = b.ancestor(1);
        shift += 1;
    }
    for x in a.x..=b.x {
        for y in a.y..=b.y {
            emit(Cell { x, y }.key(shift))?
        }
    }
    Ok(())
}

fn next_pair(reader: &mut impl Read) -> io::Result<(u64, u64)> {
    let mut pair = [0; 16];
    reader.read_exact(&mut pair)?;
    Ok((
        u64::from_le_bytes(pair[..8].try_into().unwrap()),
        u64::from_le_bytes(pair[8..].try_into().unwrap()),
    ))
}

fn number<const N: usize>(input: &mut &[u8]) -> io::Result<[u8; N]> {
    let mut a = [0; N];
    input.read_exact(&mut a)?;
    Ok(a)
}
fn count(input: &mut &[u8]) -> io::Result<usize> {
    Ok(u32::from_le_bytes(number(input)?) as usize)
}
fn string(input: &mut &[u8]) -> io::Result<String> {
    let size = count(input)?;
    let (a, b) = input
        .split_at_checked(size)
        .ok_or_else(|| invalid("teks terpotong"))?;
    *input = b;
    Ok(std::str::from_utf8(a)
        .map_err(|_| invalid("teks OSM bukan UTF8"))?
        .to_owned())
}
impl Record {
    fn parse(mut input: &[u8]) -> io::Result<Self> {
        let object = ObjectId::unpack(u64::from_le_bytes(number(&mut input)?))?;
        let mut tags = Vec::new();
        for _ in 0..count(&mut input)? {
            tags.push((string(&mut input)?, string(&mut input)?))
        }
        let mut members = vec![];
        if object.kind == Kind::Relation {
            for _ in 0..count(&mut input)? {
                let k = ObjectId::unpack(u64::from_le_bytes(number(&mut input)?))?;
                members.push((k, string(&mut input)?))
            }
        }
        let n = count(&mut input)?;
        if n.checked_mul(16) != Some(input.len()) {
            return Err(invalid("jumlah koordinat salah"));
        }
        let mut points = Vec::with_capacity(n);
        for _ in 0..n {
            let id = i64::from_le_bytes(number(&mut input)?);
            let lon_e7 = i32::from_le_bytes(number(&mut input)?);
            let lat_e7 = i32::from_le_bytes(number(&mut input)?);
            points.push((id, Point { lon_e7, lat_e7 }));
        }
        Ok(Self {
            object,
            tags,
            points,
            members,
        })
    }
    pub fn tag(&self, key: &str) -> Option<&str> {
        self.tags
            .iter()
            .find_map(|(k, v)| (k == key).then_some(v.as_str()))
    }

    // Reject false positives from coarser cells. A road may cross a window with
    // both ends outside, or a closed area may cover it without an edge inside.
    fn intersects(&self, lo: Cell, hi: Cell) -> io::Result<bool> {
        if self.points.is_empty() {
            return Ok(false);
        }
        let (a, b) = bounds(self.points.iter().map(|x| x.1))?;
        if b.x < lo.x || b.y < lo.y || a.x > hi.x || a.y > hi.y {
            return Ok(false);
        }
        if a.x >= lo.x && a.y >= lo.y && b.x <= hi.x && b.y <= hi.y {
            return Ok(true);
        }
        let upper = [(hi.x + 1 - lo.x) as f64, (hi.y + 1 - lo.y) as f64];
        let local = |p: Point| {
            let [x, y] = project(p.lon_e7 as f64 / 1e7, p.lat_e7 as f64 / 1e7);
            [x - lo.x as f64, y - lo.y as f64]
        };
        let mut in_ring = false;
        let mut u = local(self.points[0].1);
        for &(_, p) in &self.points[1..] {
            let v = local(p);
            let (mut first, mut last) = (0.0_f64, 1.0_f64);
            for i in 0..2 {
                let delta = v[i] - u[i];
                if delta == 0. {
                    if u[i] < 0. || u[i] >= upper[i] {
                        last = -1.;
                        break;
                    }
                } else {
                    let near = -u[i] / delta;
                    let far = (upper[i] - u[i]) / delta;
                    first = first.max(near.min(far));
                    last = last.min(near.max(far));
                }
            }
            if first <= last {
                return Ok(true);
            }
            if (u[1] > 0.) != (v[1] > 0.) && u[0] - u[1] * (v[0] - u[0]) / (v[1] - u[1]) > 0. {
                in_ring = !in_ring
            }
            u = v;
        }
        Ok(in_ring
            && self.points.len() >= 4
            && self.points[0].0 == self.points.last().unwrap().0
            && self.tag("area") != Some("no"))
    }
}

pub struct Index {
    pub manifest: Manifest,
    pages: Vec<(u64, u64)>,
    cells: File,
    objects: File,
    records: io::BufReader<File>,
}
fn checked_file(dir: &Path, name: &str, len: u64) -> io::Result<File> {
    let f = File::open(dir.join(name))?;
    if f.metadata()?.len() != len {
        return Err(invalid("ukuran berkas indeks tidak cocok"));
    }
    Ok(f)
}
fn size(n: u64) -> io::Result<u64> {
    n.checked_mul(16)
        .ok_or_else(|| invalid("indeks terlalu besar"))
}

impl Index {
    pub fn open(dir: &Path) -> io::Result<Self> {
        let m: Manifest = serde_json::from_slice(&fs::read(dir.join("manifest.json"))?)?;
        if m.format != FORMAT || m.zoom != ZOOM || m.entries == 0 {
            return Err(invalid("versi indeks atau zoom tidak cocok"));
        }
        let n = m.entries.div_ceil(PAGE as u64);
        let mut input = io::BufReader::new(checked_file(dir, "pages.idx", size(n)?)?);
        let mut pages = vec![];
        for i in 0..n {
            let (k, at) = next_pair(&mut input)?;
            if at != i * PAGE as u64 || pages.last().is_some_and(|&(last, _)| last > k) {
                return Err(invalid("urutan indeks salah"));
            }
            pages.push((k, at))
        }
        Ok(Self {
            cells: checked_file(dir, "cells.idx", size(m.entries)?)?,
            objects: checked_file(dir, "objects.idx", size(m.objects)?)?,
            records: io::BufReader::new(checked_file(dir, "records.bin", m.record_bytes)?),
            pages,
            manifest: m,
        })
    }
    fn offsets(&mut self, key: u64, output: &mut Vec<u64>) -> io::Result<()> {
        // Include previous page when an equal key begins on a page boundary.
        let page = self
            .pages
            .partition_point(|&(k, _)| k < key)
            .saturating_sub(1);
        let mut at = self.pages[page].1;
        self.cells.seek(SeekFrom::Start(at * 16))?;
        let mut buf = [0; PAGE * 16];
        while at < self.manifest.entries {
            let len = (self.manifest.entries - at).min(PAGE as u64);
            let n = len as usize * 16;
            self.cells.read_exact(&mut buf[..n])?;
            let mut bytes = &buf[..n];
            while !bytes.is_empty() {
                let (k, off) = next_pair(&mut bytes)?;
                if k > key {
                    return Ok(());
                }
                if k == key {
                    output.push(off)
                }
            }
            at += len;
        }
        Ok(())
    }
    fn read(&mut self, at: u64) -> io::Result<Record> {
        if at >= self.manifest.record_bytes {
            return Err(invalid("offset di luar indeks"));
        }
        let position = self.records.stream_position()?;
        self.records.seek_relative(at as i64 - position as i64)?;
        let mut bytes = [0; 4];
        self.records.read_exact(&mut bytes)?;
        let n = u32::from_le_bytes(bytes) as usize;
        if n > MAX_RECORD {
            return Err(invalid("record melebihi batas"));
        }
        let mut payload = vec![0; n];
        self.records.read_exact(&mut payload)?;
        Record::parse(&payload)
    }
    /// Access a way by its ID, e.g. when assembling a multipolygon from its members.
    pub fn object(&mut self, id: ObjectId) -> io::Result<Option<Record>> {
        let key = id.packed()?;
        let (mut a, mut b) = (0, self.manifest.objects);
        while a < b {
            let mid = a + (b - a) / 2;
            self.objects.seek(SeekFrom::Start(mid * 16))?;
            let (k, off) = next_pair(&mut self.objects)?;
            match k.cmp(&key) {
                std::cmp::Ordering::Equal => return self.read(off).map(Some),
                std::cmp::Ordering::Less => a = mid + 1,
                std::cmp::Ordering::Greater => b = mid,
            }
        }
        Ok(None)
    }
    pub fn parents(&mut self, id: ObjectId) -> io::Result<Vec<Record>> {
        let mut offsets = vec![];
        self.offsets(PARENT | id.packed()?, &mut offsets)?;
        offsets.dedup();
        offsets.into_iter().map(|at| self.read(at)).collect()
    }
}

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// One active window per consumer, independent of the rendering engine.
/// Membership, ID and feature data stay on disk until requested.
pub struct Window {
    index: Index,
    postings: HashMap<u64, Vec<u64>>,
    records: BTreeMap<u64, Record>,
    visible: Vec<u64>,
    way_parents: Option<Vec<(u64, u64)>>,
}
#[derive(Debug, Serialize, Default)]
pub struct Summary {
    pub cells: usize,
    pub features: usize,
    pub buildings: usize,
    pub roads: usize,
    pub water: usize,
    pub points: usize,
    pub loaded: usize,
    pub retained: usize,
    pub evicted: usize,
}
impl Window {
    pub fn new(index: Index) -> Self {
        Self {
            index,
            postings: HashMap::new(),
            records: BTreeMap::new(),
            visible: vec![],
            way_parents: None,
        }
    }
    pub fn records(&self) -> impl Iterator<Item = &Record> {
        self.visible.iter().map(|k| &self.records[k])
    }
    pub fn index(&mut self) -> &mut Index {
        &mut self.index
    }
    /// Read the compact way-to-relation tail once, instead of doing a random
    /// disk search per way in a dense city. Only decode unique visible parents.
    pub fn surface_relations(&mut self) -> io::Result<Vec<Record>> {
        if self.way_parents.is_none() {
            let start = PARENT | (Kind::Way as u64) << ID_BITS;
            let end = PARENT | (Kind::Relation as u64) << ID_BITS;
            let i = self
                .index
                .pages
                .partition_point(|&(k, _)| k < start)
                .saturating_sub(1);
            let at = self.index.pages[i].1;
            self.index.cells.seek(SeekFrom::Start(at * 16))?;
            let mut reader = io::BufReader::new(&mut self.index.cells);
            let mut entries = vec![];
            for _ in at..self.index.manifest.entries {
                let (k, pos) = next_pair(&mut reader)?;
                if k >= end {
                    break;
                }
                if k >= start {
                    entries.push((k - start, pos))
                }
            }
            self.way_parents = Some(entries);
        }
        let parents = self.way_parents.as_ref().unwrap();
        let mut offsets = BTreeSet::new();
        for record in self.records().filter(|r| r.object.kind == Kind::Way) {
            let id = record.object.id as u64;
            let start = parents.partition_point(|&(k, _)| k < id);
            for &(k, off) in &parents[start..] {
                if k != id {
                    break;
                }
                offsets.insert(off);
            }
        }
        let mut result = vec![];
        for off in offsets {
            let r = self.index.read(off)?;
            if matches!(r.tag("type"), Some("multipolygon" | "building")) {
                result.push(r)
            }
        }
        Ok(result)
    }
    pub fn update(&mut self, center: Cell, radius: i32) -> io::Result<Summary> {
        let cells = center.window(radius)?;
        let mut keys = BTreeSet::new();
        let (mut lo, mut hi) = (center, center);
        for c in &cells {
            lo.x = lo.x.min(c.x);
            lo.y = lo.y.min(c.y);
            hi.x = hi.x.max(c.x);
            hi.y = hi.y.max(c.y);
            for shift in 0..=ZOOM {
                if !keys.insert(c.ancestor(shift).key(shift)) {
                    break;
                }
            }
        }
        self.postings.retain(|key, _| keys.contains(key));
        let mut hits = vec![];
        for key in keys {
            if let std::collections::hash_map::Entry::Vacant(slot) = self.postings.entry(key) {
                let mut refs = Vec::new();
                self.index.offsets(key, &mut refs)?;
                slot.insert(refs);
            }
            hits.extend_from_slice(&self.postings[&key]);
        }
        hits.sort_unstable();
        hits.dedup();
        self.visible.clear();
        let old = self.records.len();
        self.records.retain(|k, _| hits.binary_search(k).is_ok());
        let mut stats = Summary {
            cells: cells.len(),
            retained: self.records.len(),
            evicted: old - self.records.len(),
            ..Default::default()
        };
        for off in hits {
            let record = match self.records.entry(off) {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    stats.loaded += 1;
                    e.insert(self.index.read(off)?)
                }
            };
            if !record.intersects(lo, hi)? {
                continue;
            }
            self.visible.push(off);
            stats.features += 1;
            if record.object.kind == Kind::Node {
                stats.points += 1;
                continue;
            }
            if record.tag("building").is_some_and(|s| s != "no") {
                stats.buildings += 1
            }
            if record.tag("highway").is_some() {
                stats.roads += 1
            }
            if record.tag("waterway").is_some()
                || matches!(record.tag("natural"), Some("water" | "coastline"))
            {
                stats.water += 1
            }
        }
        Ok(stats)
    }
}
#[cfg(test)]
mod tests;
