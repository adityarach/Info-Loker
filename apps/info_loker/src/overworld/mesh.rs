//! Geometry generation is worker-only. One draw for a 306 m cell.
use super::{data::Tile, mvt::Feature, *};
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Lod {
    #[default]
    Near,
    Mid,
    Far,
}

impl Lod {
    pub(super) fn at(key: IVec2, center: IVec2) -> Self {
        match (key - center).abs().max_element() {
            0 | 1 => Self::Near,
            2 => Self::Mid,
            _ => Self::Far,
        }
    }
}

#[derive(Default)]
struct Batch {
    lod: Lod,
    pos: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    norm: Vec<[f32; 3]>,
}
fn color(rgb: u32) -> Vec3 {
    Vec3::new(
        (rgb >> 16) as f32,
        (rgb >> 8 & 255) as f32,
        (rgb & 255) as f32,
    ) / 255.
}
fn xyz(p: Vec2, h: f32) -> Vec3 {
    Vec3::new(p.x, h, p.y)
}
impl Batch {
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, tint: Vec3) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n = if n.y < -0.001 { -n } else { n };
        self.pos.extend([a.to_array(), b.to_array(), c.to_array()]);
        self.norm.extend([n.to_array(); 3]);
        self.colors.extend([(tint * tint).extend(1.).to_array(); 3]);
    }
    fn quad(&mut self, p: [Vec3; 4], tint: Vec3) {
        self.tri(p[0], p[1], p[2], tint);
        self.tri(p[2], p[3], p[0], tint);
    }
    fn panel(&mut self, a: Vec2, b: Vec2, low: f32, high: f32, c: Vec3) {
        self.quad([xyz(a, low), xyz(a, high), xyz(b, high), xyz(b, low)], c);
    }
    fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.norm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

fn edges(p: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    p.iter().copied().zip(p.iter().copied().cycle().skip(1))
}
pub(super) fn area(p: &[Vec2]) -> f32 {
    let Some(&o) = p.first() else { return 0. };
    edges(p).map(|(a, b)| (a - o).perp_dot(b - o)).sum::<f32>() * 0.5
}
fn contains(r: &[Vec2], p: Vec2) -> bool {
    edges(r).fold(false, |odd, (a, b)| {
        odd ^ ((a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y))
    })
}
fn owns(p: Vec2, lo: Vec2) -> bool {
    p.cmpge(lo).all() && p.cmplt(lo + CELL).all()
}
fn roof(rings: &[Vec<Vec2>]) -> Vec<[Vec2; 3]> {
    let mut vertices = vec![];
    let mut holes = vec![];
    for r in rings {
        if !vertices.is_empty() {
            holes.push(vertices.len() / 2)
        }
        for p in r {
            vertices.extend([p.x as f64, p.y as f64]);
        }
    }
    let get = |i: usize| Vec2::new(vertices[i * 2] as f32, vertices[i * 2 + 1] as f32);
    earcutr::earcut(&vertices, &holes, 2)
        .unwrap_or_default()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| [get(t[0]), get(t[1]), get(t[2])])
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn building(
    buf: &mut Batch,
    t: &Tile,
    f: &Feature,
    rings: &[Vec<Vec2>],
    center: Vec2,
    monas: Option<Vec2>,
    pois: &[(&str, Vec2)],
) {
    let ring = &rings[0];
    let mut z = f32::INFINITY;
    let mut floor = 0.0_f32;
    for &p in ring {
        let h = t.height(p);
        z = z.min(h);
        floor = floor.max(h)
    }
    let monument = monas.filter(|p| p.distance(center) < 52.);
    if let Some(p) = monument {
        floor = t.height(p);
        if f.height >= 108. {
            if f.height == 132. {
                obelisk(buf, p, floor);
            }
            return;
        }
    }
    let base = floor + f.base.clamp(0., 700.);
    let height = if f.height > 0. {
        f.height.min(800.).max(f.base + 0.2)
    } else {
        f.base + 3.6
    };
    let peak = floor + height;
    let salt = (center.x * 39. + center.y * 997.) as usize;
    let style = pois
        .iter()
        .find(|(_, p)| contains(ring, *p) && !rings[1..].iter().any(|r| contains(r, *p)))
        .map_or("", |e| e.0);
    let shop = f.class == "shop" || style == "shop";
    let mosque = f.class == "mosque" || style == "mosque";
    let walls = if monument.is_some() {
        color(0xf5eee2)
    } else {
        color([0xe1c9a5, 0xe4dfd0, 0xb3cac2, 0xddd5c9, 0xefdbab, 0xbac6ce][salt % 6])
    };
    let roof_color = if monument.is_some() {
        color(0xe2dece)
    } else if mosque {
        color(0x399482)
    } else if height > 11. || shop {
        color(0xaab5b7)
    } else {
        color([0xb35839, 0x904935, 0xb07148, 0x706761, 0x8a5550][salt % 5])
    };
    let pitched = f.kind != "flat"
        && !mosque
        && monument.is_none()
        && f.base == 0.
        && rings.len() == 1
        && ring.len() >= 4
        && ring.len() <= 10
        && (!shop || matches!(f.kind.as_str(), "gabled" | "hipped"))
        && (height < 11. || f.roof_height.is_some())
        && edges(ring).all(|(a, b)| (b - a).perp_dot(center - a) >= 0.);
    let rise = if pitched {
        f.roof_height
            .unwrap_or_else(|| (area(ring).sqrt() * 0.2).clamp(0.85, 3.8))
            .min((height - 2.8).max(0.))
    } else {
        0.
    };
    let top = peak - rise;
    // A ridge between the short ends of a four-sided house avoids a
    // pyramid roof on every long, narrow Indonesian lot.
    let ridge = pitched && ring.len() == 4 && f.kind != "pyramidal" && rise > 0.;
    if ridge {
        let i = usize::from(ring[0].distance_squared(ring[1]) > ring[1].distance_squared(ring[2]));
        let [a, b, c, d] = [0, 1, 2, 3].map(|j| ring[(i + j) % 4]);
        let end_a = (a + b) * 0.5;
        let end_b = (c + d) * 0.5;
        let gable = f.kind == "gabled" || (f.kind.is_empty() && salt.is_multiple_of(3));
        let inset = if gable {
            0.
        } else {
            (a.distance(b) * 0.46 / end_a.distance(end_b).max(0.1)).min(0.48)
        };
        let u = xyz(end_a.lerp(end_b, inset), peak);
        let v = xyz(end_b.lerp(end_a, inset), peak);
        let end = if gable { walls } else { roof_color };
        buf.tri(xyz(a, top), xyz(b, top), u, end);
        buf.tri(xyz(c, top), xyz(d, top), v, end);
        buf.quad([xyz(b, top), xyz(c, top), v, u], roof_color);
        buf.quad([xyz(d, top), xyz(a, top), u, v], roof_color);
    }
    for r in rings {
        for (a, b) in edges(r) {
            let len = a.distance(b);
            if len < 0.01 {
                continue;
            }
            let dir = (b - a) / len;
            let out = -dir.perp();
            buf.panel(a, b, if f.base > 0. { base } else { z - 0.35 }, top, walls);
            if pitched && !ridge {
                buf.tri(xyz(a, top), xyz(b, top), xyz(center, peak), roof_color);
            }
            if buf.lod == Lod::Far
                || monument.is_some()
                || len < 2.8
                || top - base < 3.
                || len > 180.
            {
                continue;
            }
            if buf.lod == Lod::Mid {
                // One recessed colour band in place of individual shop fronts.
                buf.panel(
                    a + dir * 0.5 + out * 0.07,
                    b - dir * 0.5 + out * 0.07,
                    base + 0.7,
                    base + 2.53,
                    color(0x516c79),
                );
                continue;
            }
            let bays = (len / 3.4).round().clamp(1., 14.) as usize;
            let span = len / bays as f32;
            for i in 0..bays {
                let p = a + dir * (i as f32 * span) + out * 0.055;
                let door = i == bays / 2;
                let left = p + dir * (0.17 * span);
                let right = p + dir * (0.83 * span);
                buf.panel(
                    left,
                    right,
                    base + if door || shop { 0. } else { 0.84 },
                    base + 2.53,
                    color(if door { 0x654936 } else { 0x365460 }),
                );
                if shop {
                    buf.quad(
                        [
                            xyz(p, base + 2.98),
                            xyz(p + dir * span, base + 2.98),
                            xyz(p + dir * span + out * 0.8, base + 2.65),
                            xyz(p + out * 0.8, base + 2.65),
                        ],
                        color(if i % 2 == 0 { 0xc2533c } else { 0xeadbb5 }),
                    );
                }
            }
            let floors = ((top - base) / 3.4).round().clamp(1., 28.) as i32;
            for i in 1..floors {
                let h = base + (top - base) * i as f32 / floors as f32;
                buf.panel(
                    a + dir * 0.4 + out * 0.07,
                    b - dir * 0.4 + out * 0.07,
                    h + 0.4,
                    h + 2.25,
                    color(0x516c79),
                );
            }
        }
    }
    if !pitched {
        for tri in roof(rings) {
            let [a, b, c] = tri.map(|p| xyz(p, top));
            buf.tri(a, b, c, roof_color)
        }
    }
    if mosque && contains(ring, center) && rings.len() == 1 {
        let radius = edges(ring)
            .map(|(a, b)| (b - a).normalize_or_zero().perp_dot(center - a).abs())
            .fold(6., f32::min)
            * 0.74;
        for i in 0..16 {
            let point = |u: f32, v: f32| {
                xyz(
                    center + Vec2::from_angle(u * std::f32::consts::TAU / 16.) * radius * v.cos(),
                    top + radius * (v.sin()),
                )
            };
            for j in 0..5 {
                let (u, v) = (i as f32, j as f32 * 0.31416);
                buf.quad(
                    [
                        point(u, v),
                        point(u + 1., v),
                        point(u + 1., v + 0.31416),
                        point(u, v + 0.31416),
                    ],
                    color(0x3e9f80),
                )
            }
        }
    }
}
fn strip(t: &Tile, buf: &mut Batch, a: Vec2, b: Vec2, w: f32, h: f32, rgb: u32) {
    let side = (b - a).normalize_or_zero().perp() * w;
    buf.quad(
        [a - side, a + side, b + side, b - side].map(|p| xyz(p, t.height(p) + h)),
        color(rgb),
    );
}

#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct Crossings {
    rivers: Vec<(Vec2, Vec2, f32)>,
    bridges: Vec<(Vec2, Vec2, f32)>,
}
fn distance2(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let v = b - a;
    let u = ((p - a).dot(v) / v.length_squared().max(0.001)).clamp(0., 1.);
    p.distance_squared(a + v * u)
}
impl Crossings {
    pub fn bridge(&self, p: Vec2) -> bool {
        self.bridges
            .iter()
            .any(|&(a, b, w)| distance2(p, a, b) < w * w)
    }
    pub fn wet(&self, p: Vec2) -> bool {
        self.rivers
            .iter()
            .any(|&(a, b, w)| distance2(p, a, b) < w * w)
    }
}
fn road(t: &Tile, buf: &mut Batch, f: &Feature, lo: Vec2, crossing: &mut Crossings) {
    let river = f.layer == "waterway";
    let w = if let Some(width) = f.width {
        width * 0.5
    } else if river {
        if f.class == "river" { 5. } else { 1.5 }
    } else {
        match f.class.as_str() {
            "motorway" | "trunk" => 6.5,
            "primary" => 5.,
            "secondary" => 4.,
            "tertiary" => 3.5,
            "minor" => 2.6,
            "service" => 1.9,
            "rail" | "transit" => 1.1,
            "path" | "track" => 0.95,
            "runway" => 17.,
            "taxiway" => 8.,
            "ferry" | "bridge" => return,
            _ => 1.6,
        }
    };
    let h = if river {
        0.17
    } else if f.bridge {
        1.2
    } else {
        0.35
    };
    for path in &f.paths {
        // Round the outside of bends where two independent strips would
        // otherwise leave triangular gaps. Only the cell owning the joint emits it.
        for bend in path.windows(3) {
            let p = bend[1];
            if !owns(p, lo) {
                continue;
            }
            let incoming = (p - bend[0]).normalize_or_zero();
            let outgoing = (bend[2] - p).normalize_or_zero();
            let turn = incoming.perp_dot(outgoing).atan2(incoming.dot(outgoing));
            if turn.abs() < 0.04 {
                continue;
            }
            let side = -turn.signum() * incoming.perp() * w;
            let n = (turn.abs() * 4.).ceil() as i32;
            let tint = color(if river {
                0x388799
            } else if w < 1.5 {
                0x928d82
            } else {
                0x50545b
            });
            let arc = |i: i32| {
                let v = p + Vec2::from_angle(turn * i as f32 / n as f32).rotate(side);
                xyz(v, t.height(v) + h)
            };
            for i in 0..n {
                buf.tri(xyz(p, t.height(p) + h), arc(i), arc(i + 1), tint)
            }
        }
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.max(b).cmplt(lo - w - 2.).any() || a.min(b).cmpgt(lo + CELL + w + 2.).any() {
                continue;
            }
            if river {
                crossing.rivers.push((a, b, w))
            } else if f.bridge {
                crossing.bridges.push((a, b, w))
            }
            let count = (a.distance(b) / 5.).ceil() as usize;
            for j in 0..count {
                let u = a.lerp(b, j as f32 / count as f32);
                let v = a.lerp(b, (j + 1) as f32 / count as f32);
                if !owns((u + v) * 0.5, lo) {
                    continue;
                }
                let ext = (v - u).normalize_or_zero() * 0.075;
                if river {
                    strip(t, buf, u - ext, v + ext, w, h, 0x388799);
                    continue;
                }
                if buf.lod != Lod::Far {
                    strip(t, buf, u - ext, v + ext, w + 0.38, h - 0.07, 0xb7b2a4);
                }
                strip(
                    t,
                    buf,
                    u - ext,
                    v + ext,
                    w,
                    h,
                    if w < 1.5 { 0x928d82 } else { 0x50545b },
                );
                if buf.lod == Lod::Near && (3.5..8.).contains(&w) {
                    if j % 2 == 0 {
                        strip(t, buf, u, v, 0.095, h + 0.04, 0xffda76)
                    }
                    for sign in [-1., 1.] {
                        let offset = ext.normalize_or_zero().perp() * (w - 0.28) * sign;
                        strip(t, buf, u + offset, v + offset, 0.085, h + 0.045, 0xeee8cd);
                    }
                }
            }
        }
    }
}

// Fit the vector surface to exactly the same piecewise planar triangles
// used by the DEM mesh. Long triangles must not cut into slopes.
fn cut(poly: &[Vec2], normal: Vec2, edge: f32) -> Vec<Vec2> {
    let mut result = Vec::with_capacity(poly.len() + 1);
    for (a, b) in edges(poly) {
        let da = a.dot(normal) - edge;
        let db = b.dot(normal) - edge;
        if da >= 0. {
            result.push(a)
        }
        if (da < 0.) != (db < 0.) {
            result.push(a.lerp(b, da / (da - db)))
        }
    }
    result
}
pub(super) fn clip(poly: &[Vec2], lo: Vec2, size: f32) -> Vec<Vec2> {
    let mut r = poly.to_vec();
    for dir in [Vec2::X, Vec2::Y] {
        let min = dir.dot(lo);
        r = cut(&r, dir, min);
        r = cut(&r, -dir, -(min + size));
    }
    r
}
fn surface(buf: &mut Batch, t: &Tile, rings: &[Vec<Vec2>], lo: Vec2, rgb: u32) {
    let clipped: Vec<_> = rings
        .iter()
        .map(|r| clip(r, lo, CELL))
        .filter(|p| p.len() >= 3)
        .collect();
    if clipped.is_empty() {
        return;
    }
    let step = CELL / 8.;
    let z = if rgb == 0x398397 { 0.15 } else { 0.105 };
    for tri in roof(&clipped) {
        let cells = tri.map(|v| {
            ((v - lo) / step)
                .clamp(Vec2::ZERO, Vec2::splat(7.))
                .as_ivec2()
        });
        let min = cells[0].min(cells[1]).min(cells[2]);
        let max = cells[0].max(cells[1]).max(cells[2]);
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let origin = lo + IVec2::new(x, y).as_vec2() * step;
                let patch = clip(&tri, origin, step);
                if patch.len() < 3 {
                    continue;
                }
                for n in [Vec2::new(1., -1.), Vec2::new(-1., 1.)] {
                    let points = cut(&patch, n, n.dot(origin));
                    let vertex = |v| xyz(v, t.height(v) + z);
                    for i in 2..points.len() {
                        buf.tri(
                            vertex(points[0]),
                            vertex(points[i - 1]),
                            vertex(points[i]),
                            color(rgb),
                        );
                    }
                }
            }
        }
    }
}

pub type Footprint = Vec<Vec<Vec2>>;
pub struct Chunk {
    pub crossings: Crossings,
    pub water: Vec<Vec<Vec2>>,
    pub trunks: Vec<Vec2>,
    pub mesh: Mesh,
    pub blocks: Vec<Footprint>,
    pub streets: usize,
}
const N: usize = 48;
const STEP: f32 = CELL / N as f32;
// Retain all full-resolution boundary samples at LOD transitions. Each
// half of a patch is planar because 1, 2 and 3 divide the six steps per
// DEM interval and both meshes use the same NW-SE diagonal.
fn terrain_patch(buf: &mut Batch, t: &Tile, lo: Vec2, i: usize, j: usize, step: usize, tint: Vec3) {
    let point = |x: usize, y: usize| {
        let p = lo + Vec2::new(x as f32, y as f32) * STEP;
        xyz(p, t.height(p))
    };
    let a = point(i, j);
    let b = point(i, j + step);
    let c = point(i + step, j + step);
    let d = point(i + step, j);
    if step == 1 || (i > 0 && j > 0 && i + step < N && j + step < N) {
        buf.quad([a, b, c, d], tint);
        return;
    }
    // The diagonal endpoints are shared. Split only the two outer sides
    // of each triangle, including the corner with two fine edges.
    let mut face = |u: Vec3, v: Vec3, w: Vec3, left: bool, right: bool| {
        if !left && !right {
            buf.tri(u, v, w, tint);
            return;
        }
        let mid = (u + v + w) / 3.;
        let mut edge = |p: Vec3, q: Vec3, fine: bool| {
            let n = if fine { step } else { 1 };
            for k in 0..n {
                buf.tri(
                    p.lerp(q, k as f32 / n as f32),
                    p.lerp(q, (k + 1) as f32 / n as f32),
                    mid,
                    tint,
                );
            }
        };
        edge(u, v, left);
        edge(v, w, right);
        edge(w, u, false);
    };
    face(a, b, c, i == 0, j + step == N);
    face(c, d, a, i + step == N, j == 0);
}

#[cfg(test)]
pub fn make(tile: &Tile, key: IVec2, local_features: Option<&[Feature]>) -> Chunk {
    make_lod(tile, key, local_features, Lod::Near)
}

pub(super) fn make_lod(
    tile: &Tile,
    key: IVec2,
    local_features: Option<&[Feature]>,
    lod: Lod,
) -> Chunk {
    let mut crossings = Crossings::default();
    let t = tile;
    let lo = (key % 8).as_vec2() * CELL;
    let mut buf = Batch { lod, ..default() };
    let step = match lod {
        Lod::Near => 1,
        Lod::Mid => 2,
        Lod::Far => 3,
    };
    let mut blocks = vec![];
    let mut water = vec![];
    let mut trunks = vec![];
    let mut streets = 0;
    let mut paint = [0x879d69; N * N];
    let monas = local(project(106.827168, -6.1754049), key / 8);
    let features = || {
        t.features
            .iter()
            .chain(local_features.unwrap_or_default())
            .filter(|f| f.max.cmpge(lo - 100.).all() && f.min.cmple(lo + CELL + 100.).all())
    };
    let pois = features()
        .filter(|f| f.layer == "poi")
        .filter_map(|f| {
            let kind = match f.class.as_str() {
                "place_of_worship" if f.kind == "muslim" => "mosque",
                "shop" | "restaurant" | "cafe" | "bakery" | "fast_food" => "shop",
                _ => return None,
            };
            Some((kind, f.min))
        })
        .collect::<Vec<_>>();
    for f in features() {
        if f.geom == 2 {
            if matches!(f.layer.as_str(), "transportation" | "waterway" | "aeroway") {
                if f.max.cmpge(lo).all() && f.min.cmple(lo + CELL).all() {
                    streets += 1
                }
                road(t, &mut buf, f, lo, &mut crossings)
            }
            continue;
        }
        if f.geom != 3 {
            continue;
        }
        let mut i = 0;
        while i < f.paths.len() {
            let first = i;
            i += 1;
            while i < f.paths.len() && area(&f.paths[i]) < 0. {
                i += 1
            }
            let rings = &f.paths[first..i];
            let r = &rings[0];
            if r.len() < 3 {
                continue;
            }
            let min = r
                .iter()
                .copied()
                .fold(Vec2::splat(f32::INFINITY), Vec2::min);
            let max = r
                .iter()
                .copied()
                .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max);
            if max.cmplt(lo).any() || min.cmpgt(lo + CELL).any() {
                continue;
            }
            if f.layer == "building" {
                let center = (min + max) * 0.5;
                if owns(center, lo) {
                    building(&mut buf, t, f, rings, center, Some(monas), &pois);
                    if f.base < 2. {
                        blocks.push(rings.to_vec())
                    }
                }
                continue;
            }
            let rgb = match f.layer.as_str() {
                "water" => 0x398397,
                "transportation" | "aeroway" => 0x787b7b,
                "landcover" | "park" if f.class == "wood" => 0x447851,
                "landcover" | "park" => 0x68a25c,
                "landuse" if matches!(f.class.as_str(), "grass" | "pitch" | "cemetery") => 0x81ac65,
                "landuse" => 0xc1b49c,
                _ => continue,
            };
            if rgb == 0x398397 || rgb == 0x787b7b {
                surface(&mut buf, t, rings, lo, rgb);
                if rgb == 0x398397 {
                    water.extend_from_slice(rings);
                }
            }
            let uv = |p: Vec2| {
                ((p - lo) / STEP)
                    .clamp(Vec2::ZERO, Vec2::splat((N - 1) as f32))
                    .as_uvec2()
            };
            for y in uv(min).y..=uv(max).y {
                for x in uv(min).x..=uv(max).x {
                    let p = lo + (Vec2::new(x as f32, y as f32) + 0.5) * STEP;
                    if contains(r, p) && !rings[1..].iter().any(|hole| contains(hole, p)) {
                        paint[y as usize * N + x as usize] = rgb;
                    }
                }
            }
        }
    }
    for j in 0..N {
        for i in 0..N {
            let a = lo + Vec2::new(i as f32, j as f32) * STEP;
            let rgb = paint[j * N + i];
            if i % step == 0 && j % step == 0 {
                let tint = paint[(j + step / 2) * N + i + step / 2];
                let shade = 0.98 + ((i * 97 + j * 631) % 7) as f32 * 0.004;
                let color = match tint {
                    0x398397 => color(0x879d69),
                    0x787b7b => color(0x879d69) * shade,
                    _ => color(tint) * shade,
                };
                terrain_patch(&mut buf, t, lo, i, j, step, color);
            }
            // Always scatter trees on the original 48x48 grid.
            let seed = (key.x as u32).wrapping_mul(67321)
                ^ (key.y as u32).wrapping_mul(13743)
                ^ (i + j * N) as u32;
            if (rgb == 0x447851 && noise(seed) < 0.37) || (rgb == 0x68a25c && noise(seed) < 0.018) {
                let p = tree_location(a, seed);
                if !blocked(&blocks, p)
                    && !submerged(&water, p)
                    && !crossings.wet(p)
                    && !crossings.bridge(p)
                {
                    trunks.push(tree(&mut buf, t, p, seed))
                }
            }
        }
    }
    Chunk {
        mesh: buf.finish(),
        crossings,
        blocks,
        water,
        trunks,
        streets,
    }
}

// Variation is keyed by absolute world cell, so repeat visits keep the same canopy.
fn noise(mut s: u32) -> f32 {
    s ^= s >> 16;
    s = s.wrapping_mul(0x7feb352d);
    s ^= s >> 15;
    s = s.wrapping_mul(0x846ca68b);
    s ^= s >> 16;
    s as f32 / u32::MAX as f32
}
fn tree_location(lo: Vec2, seed: u32) -> Vec2 {
    lo + (Vec2::new(noise(seed.wrapping_add(1)), noise(seed.wrapping_add(2))) * 0.74 + 0.13) * STEP
}
fn tree(buf: &mut Batch, t: &Tile, p: Vec2, seed: u32) -> Vec2 {
    let rand = |i| noise(seed.wrapping_add(i));
    let h = t.height(p);
    let tall = 5. + rand(3) * 8.;
    let size = 2.1 + rand(4) * 2.4;
    let tint = color([0x315e3e, 0x497838, 0x487c51, 0x326b45, 0x64843c][seed as usize % 5]);
    for d in [Vec2::X, Vec2::Y] {
        buf.panel(
            p - d * 0.23,
            p + d * 0.23,
            h - 0.1,
            h + tall * 0.78,
            color(0x5c4835),
        );
    }
    let sides = match buf.lod {
        Lod::Near => 7,
        Lod::Mid => 6,
        Lod::Far => 4,
    };
    for i in 0..sides {
        let leaf = |k: u32| {
            xyz(
                p + Vec2::from_angle(k as f32 * std::f32::consts::TAU / sides as f32 + rand(6))
                    * size
                    * (0.75 + rand(9 + k % sides) * 0.4),
                h + tall * (0.63 + rand(17 + k % sides) * 0.14),
            )
        };
        let a = leaf(i);
        let b = leaf(i + 1);
        let top = xyz(p + Vec2::splat(rand(7) - 0.5), h + tall);
        if buf.lod == Lod::Near {
            let x = a.lerp(top, 0.55) + (a - top).with_y(0.) * 0.29;
            let y = b.lerp(top, 0.55) + (b - top).with_y(0.) * 0.29;
            buf.quad([a, b, y, x], tint * 0.9);
            buf.tri(x, y, top, tint);
        } else {
            buf.tri(a, b, top, tint);
        }
        buf.tri(a, b, xyz(p, h + tall * 0.38), tint * 0.64);
    }
    p
}
pub fn submerged(rings: &[Vec<Vec2>], p: Vec2) -> bool {
    rings
        .iter()
        .fold(false, |odd, ring| odd ^ contains(ring, p))
}

// OSM supplies stacked building:part footprints for Monas. The two overlapping
// shaft prisms describe one tapering obelisk, not two separate towers.
fn obelisk(buf: &mut Batch, p: Vec2, h: f32) {
    let ivory = color(0xf8f5e8);
    let square = |width: f32, y: f32| {
        [
            Vec2::NEG_ONE,
            Vec2::new(1., -1.),
            Vec2::ONE,
            Vec2::new(-1., 1.),
        ]
        .map(|v| xyz(p + Vec2::from_angle(-0.05).rotate(v) * width * 0.5, h + y))
    };
    let mut prev = square(12.4, 22.);
    for (width, y, tint) in [
        (6.4, 105., ivory),
        (9.8, 108., ivory),
        (13.4, 109., ivory),
        (13.4, 110., ivory),
        (11.5, 110., ivory),
        (11.5, 113.5, color(0x34444a)),
        (13., 113.5, ivory),
        (13., 115., ivory),
    ] {
        let next = square(width, y);
        for i in 0..4 {
            let j = (i + 1) % 4;
            buf.quad([prev[i], prev[j], next[j], next[i]], tint);
        }
        prev = next;
    }
    buf.quad(prev, ivory);
    flame(buf, p, h);
}

fn flame(buf: &mut Batch, p: Vec2, floor: f32) {
    let ring = |k: usize, level: usize| {
        let a = k as f32 * std::f32::consts::TAU / 16. + level as f32 * 0.46;
        let offset =
            Vec2::from_angle(a) * [1.6, 3.1, 2.4, 1.65, 0.1][level] * (1. + 0.18 * (k % 2) as f32);
        xyz(
            p + offset + Vec2::X * [0., 0., 0.35, -0.3, 1.3][level],
            floor + [115., 120., 124., 127., 132.][level],
        )
    };
    for i in 0..16 {
        for j in 0..4 {
            buf.quad(
                [
                    ring(i, j),
                    ring(i + 1, j),
                    ring(i + 1, j + 1),
                    ring(i, j + 1),
                ],
                color(if i % 2 == 0 { 0xffbc15 } else { 0xff8d00 }),
            );
        }
    }
}
pub fn blocked(blocks: &[Footprint], p: Vec2) -> bool {
    blocks.iter().any(|rings| {
        submerged(rings, p)
            || rings
                .iter()
                .any(|r| edges(r).any(|(a, b)| distance2(p, a, b) < 0.16))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plain() -> Tile {
        Tile {
            features: vec![],
            relief: vec![10.; 65 * 65],
            precise: true,
            indexed: true,
            detailed: true,
        }
    }

    #[test]
    fn ridge_height_includes_roof() {
        let mut batch = Batch::default();
        let ring = vec![Vec2::ZERO, Vec2::X * 6., Vec2::new(6., 14.), Vec2::Y * 14.];
        let f = Feature {
            height: 7.,
            roof_height: Some(2.),
            kind: "gabled".into(),
            ..default()
        };
        building(
            &mut batch,
            &plain(),
            &f,
            &[ring],
            Vec2::new(3., 7.),
            None,
            &[],
        );
        assert!(batch.pos.iter().all(|p| p[1] <= 17.01));
        assert!(batch.pos.contains(&[3., 17., 0.]));
        assert!(batch.pos.contains(&[3., 17., 14.]));
        assert!(batch.pos.contains(&[0., 15., 0.]));
    }

    #[test]
    fn bridge_and_river_are_separate_surfaces() {
        let tile = plain();
        let mut batch = Batch::default();
        let mut lines = Crossings::default();
        let road_feature = Feature {
            layer: "transportation".into(),
            width: Some(6.),
            bridge: true,
            paths: vec![vec![Vec2::new(10., 25.), Vec2::new(40., 25.)]],
            ..default()
        };
        let river = Feature {
            layer: "waterway".into(),
            width: Some(10.),
            paths: vec![vec![Vec2::new(25., 10.), Vec2::new(25., 40.)]],
            ..default()
        };
        road(&tile, &mut batch, &road_feature, Vec2::ZERO, &mut lines);
        road(&tile, &mut batch, &river, Vec2::ZERO, &mut lines);
        assert!(lines.wet(Vec2::splat(25.)) && lines.bridge(Vec2::splat(25.)));
        assert!(lines.wet(Vec2::new(25., 29.)) && !lines.bridge(Vec2::new(25., 29.)));
        assert!(batch.pos.iter().any(|p| p[1] > 11.));
        assert!(batch.pos.iter().any(|p| (p[1] - 10.17).abs() < 0.01));
    }
}
