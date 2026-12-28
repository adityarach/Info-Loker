use super::*;
use osmpbf::{BlobDecode, BlobReader, Element, RelMemberType};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::io::{BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::time::Instant;

type Pair = (u64, u64);
type Output = BufWriter<File>;
const RUN: usize = 2_000_000;
fn writer(dir: &Path, name: &str) -> io::Result<Output> {
    Ok(BufWriter::with_capacity(
        1024 * 1024,
        File::create(dir.join(name))?,
    ))
}
fn put(out: &mut Output, (a, b): Pair) -> io::Result<()> {
    out.write_all(&a.to_le_bytes())?;
    out.write_all(&b.to_le_bytes())
}

// Keep only 16 low ID bits + two E7 coordinates per node, grouped by high bits.
// Geofabrik snapshots are sorted by type and ID. Never silently accept a diff.
#[derive(Default)]
struct Page {
    ids: Vec<u16>,
    xy: Vec<Point>,
}
#[derive(Default)]
struct Nodes {
    pages: Vec<Page>,
    last: i64,
}
impl Nodes {
    fn add(&mut self, id: i64, p: Point) -> io::Result<()> {
        if id <= self.last || id >> 16 > 4_000_000 {
            return Err(invalid("butuh snapshot Geofabrik urut ID node"));
        }
        self.last = id;
        let i = (id >> 16) as usize;
        if i >= self.pages.len() {
            if let Some(prev) = self.pages.last_mut() {
                prev.ids.shrink_to_fit();
                prev.xy.shrink_to_fit();
            }
            self.pages.resize_with(i + 1, Page::default);
        }
        self.pages[i].ids.push(id as u16);
        self.pages[i].xy.push(p);
        Ok(())
    }
    fn get(&self, id: i64) -> Option<Point> {
        let page = self.pages.get((id >> 16) as usize)?;
        let i = page.ids.binary_search(&(id as u16)).ok()?;
        Some(page.xy[i])
    }
}

// External merge sort bounds the posting buffer independently of country size.
struct Runs {
    dir: PathBuf,
    buf: Vec<Pair>,
    paths: Vec<PathBuf>,
}
impl Runs {
    fn push(&mut self, key: u64, offset: u64) -> io::Result<()> {
        self.buf.push((key, offset));
        if self.buf.len() >= RUN {
            self.flush()?
        }
        Ok(())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        self.buf.sort_unstable();
        self.buf.dedup();
        let name = format!("run-{}.tmp", self.paths.len());
        let mut out = writer(&self.dir, &name)?;
        for pair in self.buf.drain(..) {
            put(&mut out, pair)?
        }
        out.flush()?;
        self.paths.push(self.dir.join(name));
        Ok(())
    }
    fn merge(mut self, m: &mut Manifest) -> io::Result<()> {
        self.flush()?;
        drop(self.buf);
        let mut heap = BinaryHeap::new();
        let mut files = vec![];
        let mut index = writer(&self.dir, "cells.idx")?;
        let mut pages = writer(&self.dir, "pages.idx")?;
        for (i, path) in self.paths.iter().enumerate() {
            let file = File::open(path)?;
            let n = file.metadata()?.len() / 16;
            let mut r = BufReader::with_capacity(256 * 1024, file);
            heap.push(Reverse((next_pair(&mut r)?, i)));
            files.push((r, n - 1));
        }
        let mut last = 0;
        while let Some(Reverse((pair, i))) = heap.pop() {
            if m.entries.is_multiple_of(PAGE as u64) {
                put(&mut pages, (pair.0, m.entries))?
            }
            if pair.0 != last && pair.0 < PARENT {
                if pair.0 >= 1 << (2 * ZOOM) {
                    m.occupied_leaf_cells += 1
                } else {
                    m.occupied_parent_cells += 1
                }
            }
            last = pair.0;
            put(&mut index, pair)?;
            m.entries += 1;
            let (file, left) = &mut files[i];
            if *left > 0 {
                heap.push(Reverse((next_pair(file)?, i)));
                *left -= 1;
            }
        }
        index.flush()?;
        pages.flush()?;
        drop(files);
        for path in self.paths {
            fs::remove_file(path)?
        }
        Ok(())
    }
}

fn text(buf: &mut Vec<u8>, s: &str) -> io::Result<()> {
    let len = u32::try_from(s.len()).map_err(|_| invalid("teks terlalu panjang"))?;
    buf.extend(len.to_le_bytes());
    buf.extend(s.as_bytes());
    Ok(())
}
struct Builder {
    nodes: Nodes,
    stats: Manifest,
    runs: Runs,
    records: Output,
    ids: Output,
    last_key: u64,
    buf: Vec<u8>,
    points: Vec<(i64, Point)>,
    started: Instant,
}
impl Builder {
    fn begin<'a>(
        &mut self,
        object: ObjectId,
        tags: impl Iterator<Item = (&'a str, &'a str)>,
    ) -> io::Result<()> {
        let key = object.packed()?;
        if key <= self.last_key {
            return Err(invalid("urutan ID objek PBF salah"));
        }
        self.last_key = key;
        put(&mut self.ids, (key, self.stats.record_bytes))?;
        self.stats.objects += 1;
        self.buf.clear();
        self.buf.extend(key.to_le_bytes());
        self.buf.extend([0; 4]);
        let mut count = 0u32;
        for (k, v) in tags {
            text(&mut self.buf, k)?;
            text(&mut self.buf, v)?;
            count += 1;
        }
        self.buf[8..12].copy_from_slice(&count.to_le_bytes());
        Ok(())
    }
    fn finish(&mut self) -> io::Result<()> {
        if self.buf.len() > MAX_RECORD {
            return Err(invalid("objek PBF terlalu besar"));
        }
        self.records
            .write_all(&(self.buf.len() as u32).to_le_bytes())?;
        self.records.write_all(&self.buf)?;
        self.stats.record_bytes += 4 + self.buf.len() as u64;
        Ok(())
    }
    fn geometry(&mut self) -> io::Result<()> {
        let offset = self.stats.record_bytes;
        if !self.points.is_empty() {
            let bbox = bounds(self.points.iter().map(|p| p.1))?;
            covering(bbox, |k| self.runs.push(k, offset))?;
        }
        self.buf.extend((self.points.len() as u32).to_le_bytes());
        for (id, p) in self.points.drain(..) {
            self.buf.extend(id.to_le_bytes());
            self.buf.extend(p.lon_e7.to_le_bytes());
            self.buf.extend(p.lat_e7.to_le_bytes());
        }
        self.finish()
    }
    fn node<'a>(
        &mut self,
        id: i64,
        p: Point,
        tags: impl Iterator<Item = (&'a str, &'a str)>,
    ) -> io::Result<()> {
        self.nodes.add(id, p)?;
        self.stats.nodes += 1;
        if self.stats.nodes.is_multiple_of(25_000_000) {
            self.report()
        }
        let mut tags = tags.peekable();
        if tags.peek().is_some() {
            self.stats.tagged_nodes += 1;
            self.begin(
                ObjectId {
                    kind: Kind::Node,
                    id,
                },
                tags,
            )?;
            self.points.push((id, p));
            self.geometry()?;
        }
        Ok(())
    }
    fn report(&self) {
        eprintln!(
            "{:.1}s | {} nodes | {} ways | {} relations | {} MiB",
            self.started.elapsed().as_secs_f64(),
            self.stats.nodes,
            self.stats.ways,
            self.stats.relations,
            self.stats.record_bytes >> 20
        );
    }
    fn element(&mut self, e: Element<'_>) -> io::Result<()> {
        match e {
            Element::Node(n) => self.node(
                n.id(),
                Point {
                    lon_e7: n.decimicro_lon(),
                    lat_e7: n.decimicro_lat(),
                },
                n.tags(),
            ),
            Element::DenseNode(n) => self.node(
                n.id(),
                Point {
                    lon_e7: n.decimicro_lon(),
                    lat_e7: n.decimicro_lat(),
                },
                n.tags(),
            ),
            Element::Way(w) => {
                self.stats.ways += 1;
                if self.stats.ways.is_multiple_of(2_000_000) {
                    self.report()
                }
                self.begin(
                    ObjectId {
                        kind: Kind::Way,
                        id: w.id(),
                    },
                    w.tags(),
                )?;
                let mut complete = true;
                for id in w.refs() {
                    if let Some(p) = self.nodes.get(id) {
                        self.points.push((id, p))
                    } else {
                        self.stats.missing_node_refs += 1;
                        complete = false
                    }
                }
                if !complete || self.points.is_empty() {
                    self.stats.unresolved_ways += 1;
                    self.points.clear(); // never join across a missing reference
                }
                self.geometry()
            }
            Element::Relation(r) => {
                self.stats.relations += 1;
                self.begin(
                    ObjectId {
                        kind: Kind::Relation,
                        id: r.id(),
                    },
                    r.tags(),
                )?;
                let offset = self.stats.record_bytes;
                let at = self.buf.len();
                self.buf.extend([0; 4]);
                let mut count = 0u32;
                for member in r.members() {
                    let kind = match member.member_type {
                        RelMemberType::Node => Kind::Node,
                        RelMemberType::Way => Kind::Way,
                        RelMemberType::Relation => Kind::Relation,
                    };
                    let id = member.member_id;
                    let key = ObjectId { kind, id }.packed()?;
                    self.runs.push(PARENT | key, offset)?;
                    self.buf.extend(key.to_le_bytes());
                    text(&mut self.buf, member.role().map_err(io::Error::other)?)?;
                    if kind == Kind::Node {
                        if let Some(p) = self.nodes.get(id) {
                            self.points.push((id, p))
                        } else {
                            self.stats.incomplete_members += 1;
                        }
                    }
                    count += 1;
                }
                self.buf[at..at + 4].copy_from_slice(&count.to_le_bytes());
                // Save even untagged member nodes, without indexing the whole relation bbox.
                self.buf.extend((self.points.len() as u32).to_le_bytes());
                for (id, p) in self.points.drain(..) {
                    self.buf.extend(id.to_le_bytes());
                    self.buf.extend(p.lon_e7.to_le_bytes());
                    self.buf.extend(p.lat_e7.to_le_bytes());
                }
                self.finish()
            }
        }
    }
}

pub fn build(input: &Path, out: &Path) -> io::Result<Manifest> {
    if out.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "folder tujuan sudah ada",
        ));
    }
    let dir = out.with_added_extension("building");
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(&dir)?;
    let mut b = Builder {
        started: Instant::now(),
        nodes: Nodes::default(),
        stats: Manifest {
            format: FORMAT,
            zoom: ZOOM,
            source: input
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            source_bytes: fs::metadata(input)?.len(),
            ..Default::default()
        },
        runs: Runs {
            dir: dir.clone(),
            buf: Vec::with_capacity(RUN),
            paths: vec![],
        },
        records: writer(&dir, "records.bin")?,
        ids: writer(&dir, "objects.idx")?,
        last_key: 0,
        buf: vec![],
        points: vec![],
    };
    for blob in BlobReader::from_path(input).map_err(io::Error::other)? {
        if let BlobDecode::OsmData(block) = blob
            .map_err(io::Error::other)?
            .decode()
            .map_err(io::Error::other)?
        {
            for element in block.elements() {
                b.element(element)?
            }
        }
    }
    b.report();
    drop(b.nodes);
    b.records.flush()?;
    b.ids.flush()?;
    drop(b.records);
    drop(b.ids);
    if b.stats.objects == 0 {
        return Err(invalid("tidak ada objek"));
    }
    b.runs.merge(&mut b.stats)?;
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec_pretty(&b.stats)?,
    )?;
    fs::rename(&dir, out)?;
    Ok(b.stats)
}
