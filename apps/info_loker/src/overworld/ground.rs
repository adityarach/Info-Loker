//! Geometry shared by foundations, narrow streets and small ponds.
use super::*;

const GRID: f32 = CELL / 8.;

// A straight edge is piecewise linear in the DEM. Split at vertical,
// horizontal and NW-SE triangle boundaries, including long wall spans.
fn sections(a: Vec2, b: Vec2, mut visit: impl FnMut(Vec2, Vec2)) {
    let mut cuts = Vec::new();
    for axis in [Vec2::X, Vec2::Y, Vec2::new(1., -1.)] {
        let x = a.dot(axis) / GRID;
        let y = b.dot(axis) / GRID;
        let first = (x.min(y).floor() as i32 + 1).max(-64);
        let last = (x.max(y).ceil() as i32).min(65);
        for i in first..last {
            cuts.push((i as f32 - x) / (y - x));
        }
    }
    cuts.sort_unstable_by(f32::total_cmp);
    let mut prev = a;
    for f in cuts {
        let p = a.lerp(b, f);
        visit(prev, p);
        prev = p;
    }
    visit(prev, b);
}

pub(super) fn range(t: &Tile, rings: &[Vec<Vec2>]) -> (f32, f32) {
    let mut low = f32::INFINITY;
    let mut high = f32::NEG_INFINITY;
    let mut sample = |p| {
        let h = t.height(p);
        low = low.min(h);
        high = high.max(h);
    };
    let mut min = Vec2::splat(TILE);
    let mut max = Vec2::ZERO;
    for r in rings {
        for (a, b) in edges(r) {
            min = min.min(a);
            max = max.max(a);
            sections(a, b, |p, _| sample(p));
        }
    }
    // The remaining extrema can only be at interior grid nodes.
    let start = (min / GRID).ceil().as_ivec2().max(IVec2::ZERO);
    let end = (max / GRID).floor().as_ivec2().min(IVec2::splat(64));
    for y in start.y..=end.y {
        for x in start.x..=end.x {
            let p = Vec2::new(x as f32, y as f32) * GRID;
            if submerged(rings, p) {
                sample(p);
            }
        }
    }
    (low, high)
}

// Subtract a convex triangle from each convex piece, preserving both
// sides of a concavity. Only the inside fragment needs the next edge.
fn subtract(pieces: &mut Vec<Vec<Vec2>>, tri: [Vec2; 3]) {
    let sign = area(&tri).signum();
    let mut keep = Vec::new();
    for mut poly in pieces.drain(..) {
        let outside = |a: Vec2, b: Vec2, p: Vec2| (b - a).perp_dot(p - a);
        let winding = area(&poly).signum();
        if edges(&tri).any(|(a, b)| poly.iter().all(|&p| outside(a, b, p) * sign <= 0.))
            || edges(&poly)
                .any(|(a, b)| a != b && tri.iter().all(|&p| outside(a, b, p) * winding <= 0.))
        {
            keep.push(poly);
            continue;
        }
        for (a, b) in edges(&tri) {
            let n = (b - a).perp() * sign;
            let out = cut(&poly, -n, -a.dot(n));
            if area(&out).abs() > 1e-6 {
                keep.push(out);
            }
            poly = cut(&poly, n, a.dot(n));
            if poly.len() < 3 {
                break;
            }
        }
    }
    *pieces = keep;
}

fn draw(
    buf: &mut Batch,
    poly: &[Vec2],
    tint: Vec3,
    vertex: impl Fn(Vec2) -> Vec3,
    uv: impl Fn(Vec2) -> [u16; 2],
) {
    for i in 2..poly.len() {
        let tri = [poly[0], poly[i - 1], poly[i]];
        if area(&tri).abs() > 1e-6 {
            buf.triangle(tri.map(&vertex), tint, tri.map(&uv));
        }
    }
}

pub(super) fn roadbed(
    t: &Tile,
    buf: &mut Batch,
    a: Vec2,
    b: Vec2,
    w: f32,
    finish: (u32, Surface),
    roads: &StreetEdges,
) {
    let axis = b - a;
    let side = axis.normalize_or_zero().perp() * w;
    let corners = [a - side, a + side, b + side, b - side];
    let mut pieces = Vec::new();
    let mut trimmed = false;
    // Preserve the mapped axis and the full building outline. Only
    // subtract the part of a narrow road actually covered by a lot.
    if w <= 2.6 {
        let min = a.min(b) - side.abs();
        let max = a.max(b) + side.abs();
        for f in &roads.1 {
            if f.base > 0. || f.min.cmpgt(max).any() || f.max.cmplt(min).any() {
                continue;
            }
            if !trimmed {
                pieces.push(corners.to_vec());
                trimmed = true;
            }
            for tri in roof(f.paths) {
                subtract(&mut pieces, tri);
            }
        }
    }
    // Where a strip crosses a DEM crease, both triangles of the
    // original quad can leave the ground. Split on the actual grid.
    for normal in [Vec2::X, Vec2::Y, Vec2::new(1., -1.)] {
        let mid = (a + b).dot(normal) * 0.5;
        let radius = axis.dot(normal).abs() * 0.5 + side.dot(normal).abs();
        let mut line = (((mid - radius) / GRID).floor() + 1.) * GRID;
        while line < mid + radius {
            if !trimmed {
                pieces.push(corners.to_vec());
                trimmed = true;
            }
            for i in 0..pieces.len() {
                let poly = &pieces[i];
                if poly.iter().any(|v| v.dot(normal) < line)
                    && poly.iter().any(|v| v.dot(normal) > line)
                {
                    let left = cut(poly, -normal, -line);
                    pieces[i] = cut(poly, normal, line);
                    pieces.push(left);
                }
            }
            line += GRID;
        }
    }
    let (rgb, mat) = finish;
    let vertex = |p| xyz(p, t.height(p) + 0.35);
    let uv = |p: Vec2| {
        mat.uv(
            (0.5 + (p - a).dot(side) / (2. * w * w)).clamp(0., 1.),
            (1. - (p - a).dot(axis) / axis.length_squared().max(1e-6)).clamp(0., 1.),
        )
    };
    if trimmed {
        for poly in &pieces {
            draw(buf, poly, color(rgb), vertex, uv);
        }
    } else {
        buf.mapped(corners.map(vertex), color(rgb), corners.map(uv));
    }
    // Connect the exposed edges to terrain instead of suspending
    // a second, wider sheet of gravel above it.
    if buf.lod == Lod::Far {
        return;
    }
    for offset in [-side, side] {
        let mut edge = |p: Vec2, q: Vec2| {
            // Slope the shoulder into the ground on wide roads. Keep
            // the edge vertical at a building or in a narrow alley.
            let out = offset * (0.52 / w);
            let spread = if w > 2.6 && !roads.built_over(p + out, q + out) {
                out
            } else {
                Vec2::ZERO
            };
            let toe = |v: Vec2| xyz(v + spread, t.height(v + spread) - 0.08);
            buf.textured(
                [toe(p), vertex(p), vertex(q), toe(q)],
                color(0x999284),
                Surface::Gravel,
            );
        };
        if trimmed {
            for poly in &pieces {
                for (p, q) in edges(poly) {
                    let on_side = |v: Vec2| (v - a - offset).dot(offset).abs() < 0.002;
                    if on_side(p) && on_side(q) {
                        edge(p, q);
                    }
                }
            }
        } else {
            edge(a + offset, b + offset);
        }
    }
}

pub(super) struct Pond {
    min: Vec2,
    max: Vec2,
    pub level: f32,
    triangles: Vec<[Vec2; 3]>,
}

impl Pond {
    pub(super) fn new(f: &Feature, rings: &[Vec<Vec2>], t: &Tile) -> Option<Self> {
        // One complete, modest, still water body in a single DEM tile.
        // Do not derive unrelated levels on either side of a z14 seam.
        if f.layer != "water"
            || f.class != "pond"
            || rings.len() != 1
            || rings[0].len() > 64
            || f.min.min_element() < 0.
            || f.max.max_element() > TILE
            || (f.max - f.min).max_element() > 200.
        {
            return None;
        }
        let triangles = roof(rings);
        if triangles.is_empty() {
            return None;
        }
        let (low, high) = range(t, rings);
        if high - low > 4. {
            return None;
        }
        Some(Self {
            min: f.min,
            max: f.max,
            level: low - 0.08,
            triangles,
        })
    }
    pub(super) fn distance2(&self, p: Vec2) -> f32 {
        p.distance_squared(p.clamp(self.min, self.max))
    }
    pub(super) fn overlaps(&self, min: Vec2, max: Vec2) -> bool {
        self.min.cmple(max).all() && self.max.cmpge(min).all()
    }
    pub(super) fn draw(&self, buf: &mut Batch, t: &Tile, ring: &[Vec2], lo: Vec2) {
        for tri in &self.triangles {
            let poly = clip(tri, lo, CELL);
            draw(
                buf,
                &poly,
                color(0x398397),
                |p| xyz(p, self.level),
                |p| {
                    let q = (p - self.min) / (self.max - self.min).max(Vec2::splat(0.01));
                    Surface::Water.uv(q.x, q.y)
                },
            );
        }
        for (a, b) in edges(ring) {
            sections(a, b, |p, q| {
                if owns((p + q) * 0.5, lo) {
                    buf.textured(
                        [
                            xyz(p, self.level - 0.1),
                            xyz(p, t.height(p)),
                            xyz(q, t.height(q)),
                            xyz(q, self.level - 0.1),
                        ],
                        color(0x907f69),
                        Surface::Stone,
                    );
                }
            });
        }
    }
}

pub(super) fn shore_patch(
    buf: &mut Batch,
    t: &Tile,
    [a, _, c, _]: [Vec3; 4],
    tint: Vec3,
    surface: Surface,
    ponds: &[Pond],
    step: usize,
) {
    // Reuse the finest subdivision along the cut, also at lower LOD.
    for i in 0..step {
        for j in 0..step {
            let p = a.xz() + Vec2::new(i as f32, j as f32) * STEP;
            let mut pieces = vec![
                vec![p, p + Vec2::Y * STEP, p + STEP],
                vec![p, p + STEP, p + Vec2::X * STEP],
            ];
            for pond in ponds.iter().filter(|pond| pond.overlaps(p, p + STEP)) {
                for &tri in &pond.triangles {
                    subtract(&mut pieces, tri);
                }
            }
            for poly in pieces {
                draw(
                    buf,
                    &poly,
                    tint,
                    |v| xyz(v, t.height(v)),
                    |v| {
                        let q = ((v - a.xz()) / (c.xz() - a.xz())).clamp(Vec2::ZERO, Vec2::ONE);
                        surface.uv(q.x, 1. - q.y)
                    },
                );
            }
        }
    }
}
