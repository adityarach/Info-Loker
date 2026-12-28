//! Geometry generation is worker-only. One draw for a 306 m cell.
use super::{data::Tile, materials::Surface, mvt::Feature, *};
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};
use bevy::{
    mesh::{MeshVertexAttribute, VertexAttributeValues},
    render::render_resource::VertexFormat,
};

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
    colors: Vec<[u8; 4]>,
    uv: Vec<[u16; 2]>,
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
    fn face(&mut self, p: [Vec3; 3], tint: Vec3, surface: Surface) {
        self.triangle(
            p,
            tint,
            [surface.uv(0., 1.), surface.uv(1., 1.), surface.uv(0.5, 0.)],
        );
    }
    fn rgba(tint: Vec3) -> [u8; 4] {
        (tint * tint)
            .extend(1.)
            .to_array()
            .map(|v| (v * 255. + 0.5) as u8)
    }
    fn triangle(&mut self, [a, b, c]: [Vec3; 3], tint: Vec3, uv: [[u16; 2]; 3]) {
        self.uv.extend(uv);
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n = if n.y < -0.001 { -n } else { n };
        self.pos.extend([a.to_array(), b.to_array(), c.to_array()]);
        self.norm.extend([n.to_array(); 3]);
        let color = Self::rgba(tint);
        self.colors.extend([color; 3]);
    }
    fn quad(&mut self, p: [Vec3; 4], tint: Vec3) {
        self.textured(p, tint, Surface::Plain);
    }
    // Lower left, upper left, upper right, lower right in the surface plane.
    fn textured(&mut self, p: [Vec3; 4], tint: Vec3, s: Surface) {
        self.mapped(
            p,
            tint,
            [s.uv(0., 1.), s.uv(0., 0.), s.uv(1., 0.), s.uv(1., 1.)],
        );
    }
    fn mapped(&mut self, p: [Vec3; 4], tint: Vec3, uv: [[u16; 2]; 4]) {
        self.triangle([p[0], p[1], p[2]], tint, [uv[0], uv[1], uv[2]]);
        self.triangle([p[2], p[3], p[0]], tint, [uv[2], uv[3], uv[0]]);
    }
    fn facade(&mut self, a: Vec2, b: Vec2, low: f32, high: f32, tint: Vec3, s: Surface) {
        self.textured(
            [xyz(a, low), xyz(a, high), xyz(b, high), xyz(b, low)],
            tint,
            s,
        );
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
        // Write packed attributes directly, avoiding a second full-size CPU
        // allocation when the worker hands the mesh to the renderer.
        .with_inserted_attribute(
            MeshVertexAttribute {
                format: VertexFormat::Unorm8x4,
                ..Mesh::ATTRIBUTE_COLOR
            },
            VertexAttributeValues::Unorm8x4(self.colors),
        )
        .with_inserted_attribute(
            MeshVertexAttribute {
                format: VertexFormat::Unorm16x2,
                ..Mesh::ATTRIBUTE_UV_0
            },
            VertexAttributeValues::Unorm16x2(self.uv),
        )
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

// MVT may group thousands of disjoint outlines under one feature.
// Split once per cell. Each exterior keeps only its own courtyard rings.
struct Lot<'a> {
    paths: &'a [Vec<Vec2>],
    min: Vec2,
    max: Vec2,
    base: f32,
}
fn lots(f: &Feature) -> impl Iterator<Item = Lot<'_>> {
    f.paths.chunk_by(|_, next| area(next) < 0.).map(|paths| {
        let min = paths[0]
            .iter()
            .copied()
            .fold(Vec2::splat(f32::INFINITY), Vec2::min);
        let max = paths[0]
            .iter()
            .copied()
            .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max);
        Lot {
            paths,
            min,
            max,
            base: f.base,
        }
    })
}

#[derive(Default)]
struct StreetEdges<'a>(Vec<(Vec2, Vec2, f32)>, Vec<Lot<'a>>);

impl StreetEdges<'_> {
    fn nearest(&self, p: Vec2) -> Option<Vec2> {
        let mut best = 65_f32.powi(2);
        let mut result = None;
        for &(a, b, _) in &self.0 {
            let d = b - a;
            let q = a + d * ((p - a).dot(d) / d.length_squared().max(0.001)).clamp(0., 1.);
            if p.distance_squared(q) < best {
                best = p.distance_squared(q);
                result = Some(q);
            }
        }
        result
    }
    fn covers(&self, p: Vec2, margin: f32) -> bool {
        self.0
            .iter()
            .any(|&(a, b, w)| distance2(p, a, b) < (w + margin).powi(2))
    }

    fn frontage(&self, ring: &[Vec2], center: Vec2) -> Option<usize> {
        let road = self.nearest(center);
        edges(ring)
            .enumerate()
            .filter(|(_, (a, b))| a.distance(*b) >= 2.8)
            .min_by_key(|(_, (a, b))| {
                let mid = (*a + *b) * 0.5;
                let score = if let Some(p) = road {
                    let facing = -(*b - *a)
                        .normalize_or_zero()
                        .perp()
                        .dot((p - mid).normalize_or_zero());
                    mid.distance(p) - facing * 12.
                } else {
                    -a.distance(*b)
                };
                (score * 100.) as i32
            })
            .map(|(i, _)| i)
    }
}

#[path = "architecture.rs"]
mod architecture;
#[path = "grade.rs"]
mod grade;
#[path = "ground.rs"]
mod ground;
#[path = "infrastructure.rs"]
mod infrastructure;
use architecture::building;

fn strip(t: &Tile, buf: &mut Batch, a: Vec2, b: Vec2, w: f32, h: f32, (rgb, s): (u32, Surface)) {
    let side = (b - a).normalize_or_zero().perp() * w;
    buf.mapped(
        [a - side, a + side, b + side, b - side].map(|p| xyz(p, t.height(p) + h)),
        color(rgb),
        [s.uv(0., 1.), s.uv(1., 1.), s.uv(1., 0.), s.uv(0., 0.)],
    );
}

fn paving(f: &Feature, w: f32) -> (u32, Surface) {
    if f.layer == "waterway" && matches!(f.class.as_str(), "ditch" | "drain") {
        return (0x475b57, Surface::Water);
    }
    if f.layer == "waterway" {
        return (0x388799, Surface::Water);
    }
    match f.surface.as_str() {
        "gravel" | "dirt" | "unpaved" | "ground" | "compacted" | "sand" | "fine_gravel" => {
            (0xb69775, Surface::Gravel)
        }
        "paving_stones" | "cobblestone" => (0xb2a89b, Surface::Paving),
        "concrete" | "concrete:plates" => (0xb4b0a7, Surface::Asphalt),
        "asphalt" => (0x5d6065, Surface::Asphalt),
        _ if f.class == "track" => (0xb79b76, Surface::Gravel),
        _ if w < 1.5 => (0xaea99c, Surface::Paving),
        _ => (0x5d6065, Surface::Asphalt),
    }
}

#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct Crossings {
    barriers: Vec<(Vec2, Vec2, f32)>,
    paving: Vec<(Vec2, Vec2, f32, f32)>,
    rivers: Vec<(Vec2, Vec2, f32)>,
    bridges: Vec<grade::Span>,
}
fn distance2(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let v = b - a;
    let u = ((p - a).dot(v) / v.length_squared().max(0.001)).clamp(0., 1.);
    p.distance_squared(a + v * u)
}
impl Crossings {
    pub fn obstructed(&self, p: Vec2) -> bool {
        self.barriers
            .iter()
            .any(|&(a, b, w)| distance2(p, a, b) < (w + 0.24).powi(2))
    }
    pub fn height(&self, p: Vec2) -> f32 {
        let ground = self
            .paving
            .iter()
            .filter(|&&(a, b, w, _)| distance2(p, a, b) <= w * w)
            .map(|r| r.3)
            .fold(0., f32::max);
        // Keep the ground route under a flyover. A low crossing over
        // water still provides a walking surface between its approaches.
        self.bridges
            .iter()
            .filter_map(|s| s.walk_height(p, ground))
            .min_by(f32::total_cmp)
            .unwrap_or(ground)
    }
    pub fn footbridge(&self, p: Vec2) -> bool {
        self.bridges.iter().any(|s| s.walk_height(p, 0.).is_some())
    }
    pub fn bridge(&self, p: Vec2) -> bool {
        self.bridges.iter().any(|s| s.covers(p))
    }
    pub fn wet(&self, p: Vec2) -> bool {
        self.rivers
            .iter()
            .any(|&(a, b, w)| distance2(p, a, b) < w * w)
    }
}
fn half_width(f: &Feature) -> f32 {
    if let Some(width) = f.width {
        width * 0.5
    } else if f.layer == "waterway" {
        match f.class.as_str() {
            "river" => 5.,
            "ditch" | "drain" => 0.4,
            _ => 1.5,
        }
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
            "ferry" | "bridge" => 0.,
            _ => 1.6,
        }
    }
}
fn road(
    t: &Tile,
    buf: &mut Batch,
    f: &Feature,
    lo: Vec2,
    crossing: &mut Crossings,
    extras: &mut Extras,
    roads: &StreetEdges,
) {
    let river = f.layer == "waterway";
    let w = half_width(f);
    if w <= 0. {
        return;
    }
    let finish = paving(f, w);
    if f.bridge && !river {
        grade::viaduct(t, buf, f, lo, crossing, roads, &[]);
        return;
    }
    let h = if river { 0.17 } else { 0.35 };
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
            let arc = |i: i32| {
                let v = p + Vec2::from_angle(turn * i as f32 / n as f32).rotate(side);
                xyz(v, t.height(v) + h)
            };
            for i in 0..n {
                buf.face(
                    [xyz(p, t.height(p) + h), arc(i), arc(i + 1)],
                    color(finish.0),
                    finish.1,
                )
            }
        }
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.max(b).cmplt(lo - w - 2.).any() || a.min(b).cmpgt(lo + CELL + w + 2.).any() {
                continue;
            }
            if river {
                crossing.rivers.push((a, b, w))
            } else {
                crossing.paving.push((a, b, w, h));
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
                    strip(t, buf, u - ext, v + ext, w, h, finish);
                } else {
                    ground::roadbed(t, buf, u - ext, v + ext, w, finish, roads);
                }
                let omit = infrastructure::Segment {
                    a: u,
                    b: v,
                    way: f,
                    width: w,
                    index: j,
                }
                .decorate(t, buf, roads, extras, crossing);
                if omit {
                    continue;
                }
                if buf.lod == Lod::Near && finish.1 == Surface::Asphalt && w >= 2.6 {
                    let d = (v - u).normalize_or_zero().perp() * w;
                    extras
                        .heat
                        .push([u - d, u + d, v + d, v - d].map(|p| xyz(p, t.height(p) + h + 0.43)));
                }
                if buf.lod == Lod::Near && finish.1 == Surface::Asphalt && (3.5..8.).contains(&w) {
                    if j % 2 == 0 && !f.one_way {
                        strip(t, buf, u, v, 0.095, h + 0.04, (0xffda76, Surface::Plain))
                    }
                    for sign in [-1., 1.] {
                        let offset = ext.normalize_or_zero().perp() * (w - 0.28) * sign;
                        strip(
                            t,
                            buf,
                            u + offset,
                            v + offset,
                            0.085,
                            h + 0.045,
                            (0xeee8cd, Surface::Plain),
                        );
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
                        let surface = if rgb == 0x398397 {
                            Surface::Water
                        } else {
                            Surface::Asphalt
                        };
                        let points = [points[0], points[i - 1], points[i]];
                        buf.triangle(
                            points.map(vertex),
                            color(rgb),
                            points.map(|p| {
                                let q = ((p - origin) / step).clamp(Vec2::ZERO, Vec2::ONE);
                                surface.uv(q.x, q.y)
                            }),
                        );
                    }
                }
            }
        }
    }
}

pub type Footprint = Vec<Vec<Vec2>>;
#[derive(Default)]
pub(super) struct Extras {
    pub heat: Vec<[Vec3; 4]>,
    pub bollards: Vec<Transform>,
    pub lamps: Vec<Transform>,
    pub water_level: Option<f32>,
}
pub(super) fn heat_mesh(sheets: Vec<[Vec3; 4]>) -> Mesh {
    let mut batch = Batch::default();
    for sheet in sheets {
        batch.mapped(
            sheet,
            Vec3::ONE,
            [[0, 0], [65535, 0], [65535, 65535], [0, 65535]],
        );
    }
    batch.finish()
}
pub struct Chunk {
    pub(super) extras: Extras,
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
#[allow(clippy::too_many_arguments)]
fn terrain_patch(
    buf: &mut Batch,
    t: &Tile,
    lo: Vec2,
    i: usize,
    j: usize,
    step: usize,
    paint: &[u32],
    ponds: &[ground::Pond],
) {
    let ground = |idx: usize| match paint[idx] {
        0x398397 | 0x787b7b => color(0x879d69),
        rgb => color(rgb),
    };
    let tint = ground((j + step / 2) * N + i + step / 2);
    let point = |x: usize, y: usize| {
        let p = lo + Vec2::new(x as f32, y as f32) * STEP;
        xyz(p, t.height(p))
    };
    let a = point(i, j);
    let b = point(i, j + step);
    let c = point(i + step, j + step);
    let d = point(i + step, j);
    let surface = if tint.x > tint.y {
        Surface::Gravel
    } else {
        Surface::Grass
    };
    let shore = ponds.iter().any(|pond| pond.overlaps(a.xz(), c.xz()));
    if shore || step == 1 || (i > 0 && j > 0 && i + step < N && j + step < N) {
        let offset = buf.colors.len();
        // Blend the four neighbouring land-use samples at each grid vertex.
        // Use shared samples rather than a sharp 6 m staircase at park edges.
        let corner = |x: usize, y: usize| {
            let (x0, x1) = (x.saturating_sub(1), x.min(N - 1));
            let (y0, y1) = (y.saturating_sub(1) * N, y.min(N - 1) * N);
            Batch::rgba(
                (ground(y0 + x0) + ground(y0 + x1) + ground(y1 + x0) + ground(y1 + x1)) * 0.25,
            )
        };
        let [nw, sw, se, ne] = [
            corner(i, j),
            corner(i, j + step),
            corner(i + step, j + step),
            corner(i + step, j),
        ];
        if shore {
            ground::shore_patch(buf, t, [a, b, c, d], tint, surface, ponds, step);
            // Preserve the original terrain's colour gradient at each
            // new cut vertex, using the same NW-SE triangle diagonal.
            for (pos, rgba) in buf.pos[offset..].iter().zip(&mut buf.colors[offset..]) {
                let q = ((Vec2::new(pos[0], pos[2]) - a.xz()) / (c.xz() - a.xz()))
                    .clamp(Vec2::ZERO, Vec2::ONE);
                let (side, u, v) = if q.x > q.y {
                    (ne, q.x, q.y)
                } else {
                    (sw, q.y, q.x)
                };
                *rgba = std::array::from_fn(|k| {
                    ((1. - u) * nw[k] as f32 + (u - v) * side[k] as f32 + v * se[k] as f32).round()
                        as u8
                });
            }
        } else {
            buf.textured([a, b, c, d], tint, surface);
            buf.colors[offset..].copy_from_slice(&[nw, sw, se, se, ne, nw]);
        }
        return;
    }
    let uv = |v: Vec3| {
        let q = ((v.xz() - a.xz()) / (STEP * step as f32)).clamp(Vec2::ZERO, Vec2::ONE);
        surface.uv(q.x, 1. - q.y)
    };
    let mut emit = |points: [Vec3; 3]| buf.triangle(points, tint, points.map(uv));
    // The diagonal endpoints are shared. Split only the two outer sides
    // of each triangle, including the corner with two fine edges.
    let mut face = |u: Vec3, v: Vec3, w: Vec3, left: bool, right: bool| {
        if !left && !right {
            emit([u, v, w]);
            return;
        }
        let mid = (u + v + w) / 3.;
        let mut edge = |p: Vec3, q: Vec3, fine: bool| {
            let n = if fine { step } else { 1 };
            for k in 0..n {
                emit([
                    p.lerp(q, k as f32 / n as f32),
                    p.lerp(q, (k + 1) as f32 / n as f32),
                    mid,
                ]);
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
    let mut extras = Extras::default();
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
    let mut ponds = Vec::new();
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
    let mut roads = StreetEdges::default();
    roads.1.extend(
        features()
            .filter(|f| f.layer == "building" && f.geom == 3 && f.base < 2.)
            .flat_map(lots)
            .filter(|lot| lot.max.cmpge(lo - 25.).all() && lot.min.cmple(lo + CELL + 25.).all()),
    );
    for f in features().filter(|f| {
        f.geom == 2
            && !f.bridge
            && f.layer == "transportation"
            && !matches!(f.class.as_str(), "rail" | "transit" | "ferry")
    }) {
        let w = half_width(f);
        for pair in f.paths.iter().flat_map(|path| path.windows(2)) {
            let (a, b) = (pair[0], pair[1]);
            if a.max(b).cmpge(lo - 65.).all() && a.min(b).cmple(lo + CELL + 65.).all() {
                roads.0.push((a, b, w));
            }
        }
    }
    let pois = features()
        .filter(|f| f.layer == "poi")
        .filter_map(|f| {
            let kind = match f.class.as_str() {
                "place_of_worship" if f.kind == "muslim" => "mosque",
                "food" | "restaurant" | "cafe" | "fast_food" => "food",
                "shop" | "bakery" => "shop",
                _ => return None,
            };
            Some((kind, f.min))
        })
        .collect::<Vec<_>>();
    for f in features() {
        if f.geom == 2 {
            if f.layer == "barrier" && f.osm_layer == 0 {
                infrastructure::barrier(t, &mut buf, f, lo, &mut crossings);
            } else if f.layer == "power" {
                infrastructure::power(t, &mut buf, f, lo, &mut trunks);
            } else if matches!(f.layer.as_str(), "transportation" | "waterway" | "aeroway") {
                if f.max.cmpge(lo).all() && f.min.cmple(lo + CELL).all() {
                    streets += 1
                }
                if !(f.bridge && f.layer == "transportation") {
                    road(t, &mut buf, f, lo, &mut crossings, &mut extras, &roads)
                }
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
                    building(&mut buf, t, f, rings, center, Some(monas), &pois, &roads);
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
                if let Some(pond) = ground::Pond::new(f, rings, t) {
                    pond.draw(&mut buf, t, r, lo);
                    ponds.push(pond);
                } else {
                    surface(&mut buf, t, rings, lo, rgb);
                }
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
    // Evaluate support sites only after all ground obstacles are known.
    let mut decks = features()
        .filter(|f| f.geom == 2 && f.bridge && f.layer == "transportation")
        .collect::<Vec<_>>();
    decks.sort_by_key(|f| f.osm_layer);
    for f in decks {
        grade::viaduct(t, &mut buf, f, lo, &mut crossings, &roads, &water);
    }
    // Named nodes win over scattered vegetation. A point belongs to one
    // half-open cell even where neighbouring z14 tiles share a boundary.
    let generated_posts = extras.bollards.len();
    for f in features().filter(|f| f.layer == "street_object" && f.geom == 1) {
        let p = f.min;
        if f.class == "crossing" && owns(p, lo) {
            infrastructure::zebra(t, &mut buf, &roads, p);
            continue;
        }
        if !owns(p, lo)
            || roads.on_lot(p)
            || submerged(&water, p)
            || crossings.wet(p)
            || crossings.bridge(p)
            || (f.class != "bollard" && roads.covers(p, -0.3))
            || trunks.iter().any(|q: &Vec2| q.distance_squared(p) < 0.64)
        {
            continue;
        }
        let seed = p.x.to_bits() ^ p.y.to_bits().rotate_left(11);
        match f.class.as_str() {
            "bollard" => {
                if lod == Lod::Near {
                    extras.bollards.push(Transform::from_translation(xyz(
                        p,
                        t.height(p) + crossings.height(p) + 0.4,
                    )));
                }
            }
            "tree" | "palm" => {
                tree(&mut buf, t, p, seed, f.class == "palm", f.height);
            }
            "lamp" | "pole" => {
                let (at, dir) = street_post(&mut buf, t, p, f, &roads);
                if f.class == "lamp" && lod == Lod::Near {
                    extras.lamps.push(
                        Transform::from_translation(at)
                            .with_rotation(Quat::from_rotation_y(-dir.to_angle())),
                    );
                }
            }
            _ => continue,
        }
        trunks.push(p);
    }
    let mapped_count = trunks.len();
    for j in 0..N {
        for i in 0..N {
            let a = lo + Vec2::new(i as f32, j as f32) * STEP;
            let rgb = paint[j * N + i];
            if i % step == 0 && j % step == 0 {
                terrain_patch(&mut buf, t, lo, i, j, step, &paint, &ponds);
            }
            // Always scatter trees on the original 48x48 grid.
            let seed = (key.x as u32).wrapping_mul(67321)
                ^ (key.y as u32).wrapping_mul(13743)
                ^ (i + j * N) as u32;
            if (rgb == 0x447851 && noise(seed) < 0.37) || (rgb == 0x68a25c && noise(seed) < 0.018) {
                let p = tree_location(a, seed);
                if !trunks[..mapped_count]
                    .iter()
                    .any(|q| q.distance_squared(p) < 9.)
                    && !roads.covers(p, 0.65)
                    && !roads.on_lot(p)
                    && !submerged(&water, p)
                    && !crossings.wet(p)
                    && !crossings.bridge(p)
                {
                    tree(
                        &mut buf,
                        t,
                        p,
                        seed,
                        noise(seed.wrapping_add(41)) < 0.09,
                        0.,
                    );
                    trunks.push(p)
                }
            }
        }
    }
    // Give mapped objects and trees priority over decorative posts.
    let mapped = extras.bollards.split_off(generated_posts);
    let mut placed = Vec::with_capacity(generated_posts);
    extras.bollards.retain(|tr| {
        let p = tr.translation.xz();
        let clear = !roads.on_lot(p)
            && !crossings.wet(p)
            && !crossings.obstructed(p)
            && !submerged(&water, p)
            && !trunks
                .iter()
                .chain(&placed)
                .any(|q| q.distance_squared(p) < 0.81);
        if clear {
            placed.push(p);
        }
        clear
    });
    extras.bollards.extend(mapped);
    let center = lo + CELL * 0.5;
    extras.water_level = ponds
        .iter()
        .min_by(|a, b| a.distance2(center).total_cmp(&b.distance2(center)))
        .map(|p| p.level)
        .or_else(|| {
            water
                .iter()
                .flatten()
                .map(|&v| v.clamp(lo, lo + CELL))
                .min_by(|a, b| {
                    a.distance_squared(center)
                        .total_cmp(&b.distance_squared(center))
                })
                .map(|p| t.height(p) + 0.15)
        })
        .or_else(|| {
            crossings
                .rivers
                .first()
                .map(|(a, b, _)| t.height(((*a + *b) * 0.5).clamp(lo, lo + CELL)) + 0.17)
        });
    Chunk {
        extras,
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
fn post(buf: &mut Batch, p: Vec2, h: f32, top: f32, r: f32, finish: Surface) {
    let sides = match buf.lod {
        Lod::Near => 6,
        Lod::Mid => 4,
        Lod::Far => 3,
    };
    let tint = if finish == Surface::Bark {
        color(0x87674b)
    } else {
        color(0xbfc1ba)
    };
    for i in 0..sides {
        let dir = |j| Vec2::from_angle(std::f32::consts::TAU * j as f32 / sides as f32) * r;
        let (a, b) = (dir(i), dir(i + 1));
        buf.textured(
            [
                xyz(p + a, h - 0.12),
                xyz(p + a * 0.68, top),
                xyz(p + b * 0.68, top),
                xyz(p + b, h - 0.12),
            ],
            tint,
            finish,
        );
    }
}

fn street_post(
    buf: &mut Batch,
    t: &Tile,
    p: Vec2,
    f: &Feature,
    roads: &StreetEdges,
) -> (Vec3, Vec2) {
    let lamp = f.class == "lamp";
    let h = t.height(p);
    let top = h + if f.height > 0. {
        f.height.clamp(2., 22.)
    } else if lamp {
        6.5
    } else {
        9.
    };
    post(
        buf,
        p,
        h,
        top,
        0.14,
        if lamp {
            Surface::Zinc
        } else {
            Surface::Plaster
        },
    );
    let dir = roads
        .nearest(p)
        .and_then(|q| (q - p).try_normalize())
        .unwrap_or(Vec2::X);
    let a = if lamp { p } else { p - dir * 1.05 };
    let b = p + dir * if lamp { 1.55 } else { 1.05 };
    let side = dir.perp();
    buf.panel(a, b, top - 0.22, top - 0.09, color(0x4a5154));
    buf.quad(
        [
            xyz(a - side * 0.08, top - 0.09),
            xyz(a + side * 0.08, top - 0.09),
            xyz(b + side * 0.08, top - 0.09),
            xyz(b - side * 0.08, top - 0.09),
        ],
        color(0x737e80),
    );
    if lamp {
        let end = b + dir * 0.38;
        let start = b - dir * 0.38;
        for (z, rgb) in [(top, 0x626e77), (top - 0.22, 0xffedbd)] {
            buf.quad(
                [
                    xyz(start - side * 0.19, z),
                    xyz(start + side * 0.19, z),
                    xyz(end + side * 0.19, z),
                    xyz(end - side * 0.19, z),
                ],
                color(rgb),
            );
        }
        for s in [-0.19, 0.19] {
            buf.panel(
                start + side * s,
                end + side * s,
                top - 0.22,
                top,
                color(0x596260),
            );
        }
    } else if buf.lod == Lod::Near {
        for u in [-0.88, 0., 0.88] {
            let q = p + dir * u;
            buf.panel(
                q - dir * 0.1,
                q + dir * 0.1,
                top - 0.09,
                top + 0.17,
                color(0x4d4541),
            );
        }
    }
    (xyz(b, top - 0.24), dir)
}

fn tree(buf: &mut Batch, t: &Tile, p: Vec2, seed: u32, palm: bool, height: f32) {
    let rand = |i| noise(seed.wrapping_add(i));
    let h = t.height(p);
    let tall = if height > 0. {
        height.clamp(1.5, 42.)
    } else {
        5. + rand(3) * 8.
    };
    let size = (2.1 + rand(4) * 2.4).min(tall * 0.54);
    let tint = color([0x315e3e, 0x497838, 0x487c51, 0x326b45, 0x64843c][seed as usize % 5]);
    if palm {
        let crown = h + tall * 0.85;
        post(buf, p, h, crown, 0.19, Surface::Bark);
        let count = if buf.lod == Lod::Near { 12 } else { 7 };
        for i in 0..count {
            let dir = Vec2::from_angle(i as f32 * 2.4 + rand(7) * std::f32::consts::TAU);
            let span = size * (0.72 + rand(i + 17) * 0.28);
            let mid = p + dir * span * 0.5;
            let w = dir.perp() * span * 0.16;
            let crest = crown + span * 0.29;
            let tip = xyz(p + dir * span, crown - span * rand(i + 35) * 0.55);
            let a = xyz(mid - w, crest - 0.19);
            let b = xyz(mid + w, crest - 0.19);
            let ridge = xyz(mid, crest);
            let root = xyz(p, crown);
            for tri in [
                [root, a, ridge],
                [root, ridge, b],
                [ridge, a, tip],
                [ridge, tip, b],
            ] {
                buf.face(tri, tint * (1.05 + rand(i + 90) * 0.23), Surface::Leaves);
            }
        }
        return;
    }
    if buf.lod == Lod::Near {
        post(buf, p, h, h + tall * 0.74, 0.27, Surface::Bark);
    } else {
        for d in [Vec2::X, Vec2::Y] {
            buf.facade(
                p - d * 0.23,
                p + d * 0.23,
                h - 0.1,
                h + tall * 0.78,
                color(0x87674b),
                Surface::Bark,
            );
        }
    }
    let canopy_start = buf.pos.len();
    let sides = match buf.lod {
        Lod::Near => 9,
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
            buf.textured([a, x, y, b], tint * 1.1, Surface::Leaves);
            buf.face([x, y, top], tint * 1.2, Surface::Leaves);
        } else {
            buf.face([a, b, top], tint * 1.15, Surface::Leaves);
        }
        buf.face(
            [a, b, xyz(p, h + tall * 0.38)],
            tint * 0.79,
            Surface::Leaves,
        );
    }
    // Approximate an ellipsoid normal so adjoining leaf triangles share
    // lighting without subdividing every canopy or smoothing the trunk.
    let center = xyz(p, h + tall * 0.69);
    let vertical = (size / (0.31 * tall)).powi(2);
    for (pos, normal) in buf.pos[canopy_start..]
        .iter()
        .zip(&mut buf.norm[canopy_start..])
    {
        let d = Vec3::from_array(*pos) - center;
        *normal = Vec3::new(d.x, d.y * vertical + 0.35, d.z)
            .normalize_or_zero()
            .to_array();
    }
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
#[path = "geometry_tests.rs"]
mod geometry_tests;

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
    fn distinct_architecture_preserves_roof_and_footprint() {
        let ring = vec![Vec2::ZERO, Vec2::X * 5., Vec2::new(5., 12.), Vec2::Y * 12.];
        for (class, surface, height) in [
            ("house", Surface::Shutters, 4.),
            ("detached", Surface::ModernDoor, 4.),
            ("terrace", Surface::Window, 6.8),
            ("food", Surface::Warung, 4.),
            ("shop", Surface::Toko, 7.),
            ("mosque", Surface::Arch, 8.),
            ("warehouse", Surface::Roller, 7.),
            ("office", Surface::Curtain, 14.),
        ] {
            let f = Feature {
                height,
                class: class.into(),
                layer: "building".into(),
                geom: 3,
                paths: vec![ring.clone()],
                max: ring[2],
                ..default()
            };
            let mut batch = Batch::default();
            building(
                &mut batch,
                &plain(),
                &f,
                &f.paths,
                Vec2::new(2.5, 6.),
                None,
                &[],
                &StreetEdges::default(),
            );
            assert!(
                batch.uv.iter().any(|&[u, v]| (u >> 14) as u8
                    + 4 * ((u32::from(v) * 7) >> 16) as u8
                    == surface as u8),
                "{class}"
            );
            assert!(
                batch.pos.iter().all(|p| p[1] <= 10. + height + 0.01),
                "{class}"
            );
            for lod in [Lod::Near, Lod::Mid, Lod::Far] {
                let chunk = make_lod(&plain(), IVec2::ZERO, Some(std::slice::from_ref(&f)), lod);
                assert_eq!(chunk.blocks, std::slice::from_ref(&f.paths));
            }
        }
    }

    #[test]
    fn shop_front_tracks_street_and_uv_stays_in_its_swatch() {
        let lot = vec![Vec2::ZERO, Vec2::X * 8., Vec2::new(8., 12.), Vec2::Y * 12.];
        let roads = StreetEdges(vec![(Vec2::new(13., 0.), Vec2::new(13., 12.), 2.)], vec![]);
        let center = Vec2::new(4., 6.);
        assert_eq!(roads.frontage(&lot, center), Some(1));
        let mut batch = Batch::default();
        let f = Feature {
            height: 7.,
            class: "shop".into(),
            ..default()
        };
        building(&mut batch, &plain(), &f, &[lot], center, None, &[], &roads);
        let mut shop = false;
        for (uv, points) in batch
            .uv
            .as_chunks::<3>()
            .0
            .iter()
            .zip(batch.pos.as_chunks::<3>().0)
        {
            let index = |p: [u16; 2]| (p[0] >> 14) as u8 + 4 * ((u32::from(p[1]) * 7) >> 16) as u8;
            assert!(uv.iter().all(|p| index(*p) == index(uv[0])));
            if index(uv[0]) == Surface::Toko as u8 {
                // Looking west at the east wall, screen-right is north (-Z).
                for i in 0..3 {
                    let j = (i + 1) % 3;
                    if points[i][2] < points[j][2] {
                        assert!(uv[i][0] > uv[j][0]);
                    }
                }
            }
            if index(uv[0]) == Surface::Storefront as u8 {
                shop = true;
                assert!(points.iter().all(|v| v[0] > 8.));
            }
        }
        assert!(shop);
        let mesh = batch.finish();
        assert_eq!(mesh.get_vertex_size(), 32);
        assert_eq!(
            mesh.attribute(Mesh::ATTRIBUTE_UV_0).unwrap().len(),
            mesh.count_vertices()
        );
    }

    #[test]
    fn street_objects_respect_road_clearance_and_lod() {
        let mut tile = plain();
        let road = Feature {
            layer: "transportation".into(),
            geom: 2,
            width: Some(6.),
            surface: "gravel".into(),
            paths: vec![vec![Vec2::new(0., 15.), Vec2::new(70., 15.)]],
            ..default()
        };
        assert_eq!(paving(&road, 3.).1, Surface::Gravel);
        tile.features.push(road);
        for (class, y) in [
            ("pole", 8.),
            ("palm", 15.),
            ("lamp", 21.),
            ("tree", 48.),
            ("palm", 60.),
        ] {
            let p = Vec2::new(12., y);
            tile.features.push(Feature {
                layer: "street_object".into(),
                class: class.into(),
                geom: 1,
                min: p,
                max: p,
                ..default()
            });
        }
        for lod in [Lod::Near, Lod::Mid, Lod::Far] {
            let built = make_lod(&tile, IVec2::ZERO, None, lod);
            assert_eq!(built.trunks, [8., 21., 48., 60.].map(|y| Vec2::new(12., y)));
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
            &StreetEdges::default(),
        );
        assert!(batch.pos.iter().all(|p| p[1] <= 17.01));
        assert!(batch.pos.contains(&[3., 17., 0.]));
        assert!(batch.pos.contains(&[3., 17., 14.]));
        assert!(batch.pos.contains(&[0., 15., 0.]));
    }

    #[test]
    fn road_infrastructure_respects_intersections_and_lod() {
        let mut t = plain();
        let line = |layer: &str, class: &str, a: Vec2, b: Vec2| Feature {
            layer: layer.into(),
            class: class.into(),
            geom: 2,
            min: a.min(b),
            max: a.max(b),
            paths: vec![vec![a, b]],
            ..default()
        };
        let mut main = line(
            "transportation",
            "primary",
            Vec2::new(10., 50.),
            Vec2::new(150., 50.),
        );
        main.median = Some(true);
        main.sidewalk = [Some(true), Some(false)];
        t.features = vec![
            main,
            line(
                "transportation",
                "minor",
                Vec2::new(80., 12.),
                Vec2::new(80., 90.),
            ),
            line("barrier", "fence", Vec2::new(20., 70.), Vec2::new(50., 70.)),
            line(
                "power",
                "minor_line",
                Vec2::new(15., 78.),
                Vec2::new(60., 78.),
            ),
        ];
        let near = make(&t, IVec2::ZERO, None);
        assert!(near.crossings.obstructed(Vec2::new(25., 50.)));
        assert!(!near.crossings.obstructed(Vec2::new(80., 50.)));
        assert!(near.crossings.obstructed(Vec2::new(27., 70.)));
        assert!(near.crossings.height(Vec2::new(22., 43.7)) > 0.5);
        assert_eq!(near.crossings.height(Vec2::new(22., 56.3)), 0.);
        assert_eq!(near.trunks.len(), 2);
        assert!(!near.extras.bollards.is_empty());
        for lod in [Lod::Mid, Lod::Far] {
            let other = make_lod(&t, IVec2::ZERO, None, lod);
            assert_eq!(other.crossings, near.crossings);
            assert_eq!(other.trunks, near.trunks);
            assert!(other.extras.bollards.is_empty());
        }
        let (min, max) = (Vec2::new(15., 40.), Vec2::new(30., 44.));
        t.features.push(Feature {
            layer: "building".into(),
            geom: 3,
            min,
            max,
            paths: vec![vec![
                min,
                Vec2::new(max.x, min.y),
                max,
                Vec2::new(min.x, max.y),
            ]],
            ..default()
        });
        let tight = make(&t, IVec2::ZERO, None);
        assert_eq!(tight.crossings.height(Vec2::new(22., 43.7)), 0.);
        assert!(tight.crossings.height(Vec2::new(45., 43.7)) > 0.5);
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
        road(
            &tile,
            &mut batch,
            &road_feature,
            Vec2::ZERO,
            &mut lines,
            &mut Extras::default(),
            &StreetEdges::default(),
        );
        road(
            &tile,
            &mut batch,
            &river,
            Vec2::ZERO,
            &mut lines,
            &mut Extras::default(),
            &StreetEdges::default(),
        );
        assert!(lines.wet(Vec2::splat(25.)) && lines.bridge(Vec2::splat(25.)));
        assert!(lines.wet(Vec2::new(25., 29.)) && !lines.bridge(Vec2::new(25., 29.)));
        assert!(batch.pos.iter().any(|p| p[1] > 11.));
        assert!(batch.pos.iter().any(|p| (p[1] - 10.17).abs() < 0.01));
    }
}
