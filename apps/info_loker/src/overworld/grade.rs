//! Elevated ways are separate from the street network underneath.
//! OSM layer orders decks. Neither the clearance nor the pier layout
//! is a surveyed dimension. Keep all distances relative to the full way.
use super::*;

#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub(super) struct Span {
    a: Vec2,
    b: Vec2,
    width: f32,
    lift: [f32; 2],
    walkable: bool,
    layer: i8,
}

impl Span {
    pub(super) fn covers(&self, p: Vec2) -> bool {
        distance2(p, self.a, self.b) < self.width * self.width
    }

    pub(super) fn walk_height(&self, p: Vec2, ground: f32) -> Option<f32> {
        if !self.walkable || !self.covers(p) {
            return None;
        }
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.length_squared().max(0.001)).clamp(0., 1.);
        let h = self.lift[0].lerp(self.lift[1], t);
        (ground == 0. || h < 0.8).then_some(h.max(ground))
    }
}

// A shared cross section at each node closes the outside of curved decks.
fn normal(path: &[Vec2], i: usize) -> Vec2 {
    let dir = |a: usize, b: usize| (path[b] - path[a]).normalize_or_zero().perp();
    let left = dir(i.saturating_sub(1), i);
    let right = dir(i, (i + 1).min(path.len() - 1));
    let n = (left + right).normalize_or_zero();
    n / n.dot(left).max(n.dot(right)).max(0.67)
}

pub(super) fn viaduct(
    t: &Tile,
    buf: &mut Batch,
    f: &Feature,
    lo: Vec2,
    crossings: &mut Crossings,
    roads: &StreetEdges,
    water: &[Vec<Vec2>],
) {
    let rail = f.class == "rail";
    let w = if rail {
        half_width(f).max(1.65)
    } else {
        half_width(f)
    };
    let outer = (w + 0.34).max(f.deck_width.unwrap_or_default() * 0.5);
    let finish = if rail {
        (0x807b74, Surface::Gravel)
    } else {
        paving(f, w)
    };
    for path in &f.paths {
        let total: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
        // Short river bridges have less space for an approach. Long
        // flyovers rise one estimated storey per positive layer.
        let rise = 6.8 * f.osm_layer.clamp(1, 4) as f32;
        let ramp = (rise / 0.065).min(total * 0.45).max(0.01);
        let top = rise.min((total * 0.045).max(0.9));
        let lift = |s: f32| 0.35 + top * (s.min(total - s) / ramp).clamp(0., 1.);
        let mut station = 0.;
        for (i, pair) in path.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let len = a.distance(b);
            let start = station;
            station += len;
            if len < 0.01
                || a.max(b).cmplt(lo - outer - 3.).any()
                || a.min(b).cmpgt(lo + CELL + outer + 3.).any()
            {
                continue;
            }
            let n = (len / 5.).ceil() as usize;
            let (left, right) = (normal(path, i), normal(path, i + 1));
            let cross = |j: usize| {
                let u = j as f32 / n as f32;
                let p = a.lerp(b, u);
                (p, left.lerp(right, u), lift(start + u * len))
            };
            for j in 0..n {
                let (p, r, h) = cross(j);
                let (q, s, k) = cross(j + 1);
                if p.max(q).cmplt(lo - outer).any() || p.min(q).cmpgt(lo + CELL + outer).any() {
                    continue;
                }
                crossings.bridges.push(Span {
                    a: p,
                    b: q,
                    width: outer,
                    lift: [h, k],
                    walkable: !rail && f.class != "motorway",
                    layer: f.osm_layer,
                });
                if !owns((p + q) * 0.5, lo) {
                    continue;
                }
                let y = t.height(p) + h;
                let z = t.height(q) + k;
                let depth = (top * 0.17).clamp(0.28, 1.15);
                let mut band = |x: f32, low: f32, u: f32, high: f32, rgb, mat: Surface| {
                    buf.mapped(
                        [
                            xyz(p + r * x, y + low),
                            xyz(p + r * u, y + high),
                            xyz(q + s * u, z + high),
                            xyz(q + s * x, z + low),
                        ],
                        color(rgb),
                        [
                            mat.uv(0., 1.),
                            mat.uv(1., 1.),
                            mat.uv(1., 0.),
                            mat.uv(0., 0.),
                        ],
                    );
                };
                band(-w, 0., w, 0., finish.0, finish.1);
                band(-outer, -depth, outer, -depth, 0x877f72, Surface::Plaster);
                for sign in [-1., 1.] {
                    let x = sign * outer;
                    let lip = x - sign * 0.22;
                    band(sign * w, 0., lip, 0., 0x797771, Surface::Asphalt);
                    band(x, -depth, x, 0.78, 0xb5afa2, Surface::Plaster);
                    band(lip, 0., lip, 0.78, 0xaaa599, Surface::Plaster);
                    band(lip, 0.78, x, 0.78, 0xddd7c7, Surface::Plaster);
                    if rail {
                        let rail_x = sign * 0.53;
                        band(
                            rail_x,
                            0.045,
                            rail_x + sign * 0.1,
                            0.045,
                            0x999794,
                            Surface::Zinc,
                        );
                    } else if w >= 2.6 {
                        band(
                            sign * (w - 0.26),
                            0.02,
                            sign * (w - 0.13),
                            0.02,
                            0xeee8cd,
                            Surface::Plain,
                        );
                    }
                }
            }
            // Space supports along the complete way, not from the cell
            // edge. Reject sites in ground traffic and building footprints.
            let spacing = 28.;
            let mut d = (start / spacing).ceil() * spacing;
            while d < station {
                let p = a.lerp(b, (d - start) / len);
                let h = lift(d);
                if h > 3.
                    && owns(p, lo)
                    && !roads.covers(p, 1.6)
                    && !roads.on_lot(p)
                    && !crossings.bridges.iter().any(|s| {
                        s.layer < f.osm_layer && distance2(p, s.a, s.b) < (s.width + 1.5).powi(2)
                    })
                    && !submerged(water, p)
                    && !crossings.wet(p)
                    && !crossings.obstructed(p)
                {
                    let y = t.height(p);
                    let radius = if rail { 0.61 } else { 0.95 };
                    post(buf, p, y - 0.25, y + h - 0.16, radius, Surface::Plaster);
                    let cap = y + h - (top * 0.17).clamp(0.28, 1.15);
                    let axis = (b - a).normalize_or_zero();
                    let reach = axis.perp() * outer * 0.74;
                    let end = axis * radius;
                    let points = [
                        p - reach - end,
                        p - reach + end,
                        p + reach + end,
                        p + reach - end,
                    ];
                    for (u, v) in edges(&points) {
                        buf.facade(
                            u,
                            v,
                            cap - 0.65,
                            cap + 0.1,
                            color(0xa9a396),
                            Surface::Plaster,
                        );
                    }
                    buf.quad(points.map(|v| xyz(v, cap - 0.65)), color(0x887f75));
                    crossings.barriers.push((p, p, radius));
                }
                d += spacing;
            }
        }
    }
}
