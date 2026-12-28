//! Local road furniture in metre space. No fabricated street connections.
use super::*;

impl StreetEdges<'_> {
    // Include footprints owned by the next cell, without duplicating
    // their rendered walls or their collision polygons.
    pub(super) fn on_lot(&self, p: Vec2) -> bool {
        self.1.iter().any(|f| {
            p.cmpge(f.min - 0.4).all()
                && p.cmple(f.max + 0.4).all()
                && (submerged(f.paths, p)
                    || f.paths
                        .iter()
                        .any(|r| edges(r).any(|(a, b)| distance2(p, a, b) < 0.16)))
        })
    }

    // Reject a curb where actual mapped frontage leaves too little room.
    pub(super) fn built_over(&self, a: Vec2, b: Vec2) -> bool {
        self.1.iter().any(|f| {
            f.min.cmple(a.max(b)).all()
                && f.max.cmpge(a.min(b)).all()
                && [a, (a + b) * 0.5, b].iter().any(|p| submerged(f.paths, *p))
        })
    }

    // Suppress markings and continuous kerbs at transverse approaches.
    pub(super) fn junction(&self, p: Vec2, axis: Vec2, margin: f32) -> bool {
        self.0.iter().any(|&(a, b, w)| {
            let d = b - a;
            w >= 1.35
                && axis.perp_dot(d).powi(2) > 0.115 * d.length_squared()
                && distance2(p, a, b) < (w + margin).powi(2)
        })
    }

    fn axis_at(&self, p: Vec2) -> Option<(Vec2, f32)> {
        self.0
            .iter()
            .filter(|&&(a, b, w)| w >= 1.35 && distance2(p, a, b) < (w + 0.55).powi(2))
            .min_by(|&&(a, b, _), &&(c, d, _)| distance2(p, a, b).total_cmp(&distance2(p, c, d)))
            .map(|&(a, b, w)| ((b - a).normalize_or_zero(), w))
    }
}

// A band with two different edge heights follows the cross-slope of the DEM.
// The same code makes gutter lips, curb faces and the two sides of a median.
struct Section<'a> {
    tile: &'a Tile,
    a: Vec2,
    b: Vec2,
    side: Vec2,
}
impl Section<'_> {
    fn band(
        &self,
        buf: &mut Batch,
        left: (f32, f32),
        right: (f32, f32),
        tint: u32,
        finish: Surface,
    ) {
        let point = |p: Vec2, (x, h): (f32, f32)| {
            let q = p + self.side * x;
            xyz(q, self.tile.height(q) + h)
        };
        buf.mapped(
            [
                point(self.a, left),
                point(self.a, right),
                point(self.b, right),
                point(self.b, left),
            ],
            color(tint),
            [
                finish.uv(0., 1.),
                finish.uv(1., 1.),
                finish.uv(1., 0.),
                finish.uv(0., 0.),
            ],
        );
    }
    fn light_and_dark(&self, buf: &mut Batch, x: f32, low: f32, high: f32) {
        let n = ((self.a.distance(self.b) / 1.25).round() as usize).clamp(1, 6);
        for i in 0..n {
            let part = Section {
                a: self.a.lerp(self.b, i as f32 / n as f32),
                b: self.a.lerp(self.b, (i + 1) as f32 / n as f32),
                ..*self
            };
            let paint = if i % 2 == 0 { 0x444646 } else { 0xe4e2d7 };
            part.band(buf, (x, low), (x, high), paint, Surface::Plaster);
            part.band(buf, (x, high), (x + 0.16, high), paint, Surface::Plaster);
        }
    }
    fn pavement(
        &self,
        buf: &mut Batch,
        extras: &mut Extras,
        x: f32,
        width: f32,
        standalone: bool,
        marker: bool,
    ) {
        let end = x + width;
        self.band(buf, (x, 0.51), (end, 0.51), 0xb3aba1, Surface::Paving);
        self.band(buf, (end, 0.51), (end, -0.05), 0x918774, Surface::Plaster);
        if buf.lod == Lod::Near {
            for p in [self.a, self.b] {
                let start = p + self.side * x;
                let stop = p + self.side * end;
                let face = Section {
                    a: start,
                    b: stop,
                    side: Vec2::ZERO,
                    ..*self
                };
                face.band(buf, (0., -0.04), (0., 0.51), 0x918774, Surface::Plaster);
            }
            self.light_and_dark(buf, x, if standalone { -0.03 } else { 0.24 }, 0.53);
            let guide = x + width * 0.55;
            self.band(
                buf,
                (guide - 0.135, 0.526),
                (guide + 0.135, 0.526),
                0xf3b634,
                Surface::Paving,
            );
            if marker && width > 1.35 && extras.bollards.len() < 36 {
                let p = self.a.lerp(self.b, 0.5) + self.side * (x + 0.32);
                extras.bollards.push(Transform::from_translation(xyz(
                    p,
                    self.tile.height(p) + 0.91,
                )));
            }
        } else {
            self.band(buf, (x, -0.04), (x, 0.51), 0xbcb2a1, Surface::Plaster);
        }
    }
    fn gutter(&self, buf: &mut Batch, x: f32) {
        self.band(buf, (x, 0.35), (x + 0.06, 0.29), 0x89867e, Surface::Plaster);
        self.band(
            buf,
            (x + 0.06, 0.29),
            (x + 0.33, 0.29),
            0x353e3e,
            Surface::Plain,
        );
        self.band(
            buf,
            (x + 0.33, 0.29),
            (x + 0.37, 0.43),
            0x938e81,
            Surface::Plaster,
        );
        if buf.lod == Lod::Near {
            self.band(
                buf,
                (x + 0.37, 0.43),
                (x + 0.46, 0.43),
                0xa5a19b,
                Surface::Plaster,
            );
            let grate = Section {
                b: self.a.lerp(self.b, 0.16),
                ..*self
            };
            grate.band(
                buf,
                (x + 0.035, 0.37),
                (x + 0.34, 0.37),
                0x686e6e,
                Surface::Zinc,
            );
        }
    }
}

pub(super) struct Segment<'a> {
    pub a: Vec2,
    pub b: Vec2,
    pub way: &'a Feature,
    pub width: f32,
    pub index: usize,
}
impl Segment<'_> {
    pub fn decorate(
        &self,
        t: &Tile,
        buf: &mut Batch,
        roads: &StreetEdges,
        extras: &mut Extras,
        crossing: &mut Crossings,
    ) -> bool {
        let f = self.way;
        if f.layer != "transportation"
            || matches!(f.class.as_str(), "rail" | "transit" | "runway" | "taxiway")
        {
            return false;
        }
        let (a, b, w) = (self.a, self.b, self.width);
        let dir = (b - a).normalize_or_zero();
        let mid = (a + b) * 0.5;
        let side = dir.perp();
        let path = f.kind == "sidewalk";
        let major = matches!(
            f.class.as_str(),
            "primary" | "secondary" | "tertiary" | "trunk"
        );
        let median = f.median.unwrap_or(!f.one_way && w >= 6.3 && major) && w >= 3.1;
        let junction = !f.bridge && roads.junction(mid, dir, 1.55);
        if junction || f.bridge {
            return junction;
        }
        if path {
            if buf.lod != Lod::Far {
                let section = Section {
                    tile: t,
                    a,
                    b,
                    side,
                };
                section.pavement(buf, extras, -w, 2. * w, true, self.index.is_multiple_of(3));
            }
            crossing.paving.push((a, b, w, 0.51));
            return true;
        }
        if median {
            let sec = Section {
                tile: t,
                a,
                b,
                side,
            };
            sec.band(buf, (-0.46, 0.59), (0.46, 0.59), 0x7f9357, Surface::Grass);
            for sign in [-1., 1.] {
                let edge = Section {
                    side: side * sign,
                    ..sec
                };
                edge.band(buf, (0.46, 0.34), (0.46, 0.6), 0xcac9bc, Surface::Plaster);
                edge.band(buf, (0.32, 0.6), (0.46, 0.6), 0xeeeada, Surface::Plain);
            }
            crossing.barriers.push((a, b, 0.46));
        }
        if w < 1.4 || f.class == "motorway" {
            return median;
        }
        for (i, normal) in [-side, side].into_iter().enumerate() {
            let walk = f.sidewalk[i].unwrap_or(major && w >= 3.1 && f.class != "trunk");
            let drain = f.drains[i].unwrap_or(walk || (w >= 2.5 && f.class == "minor"));
            if !drain && !walk {
                continue;
            }
            let sec = Section {
                tile: t,
                a,
                b,
                side: normal,
            };
            // Leave a gap across side streets and separately mapped footways.
            let edge = mid + normal * (w + 0.86);
            let lip = normal * (w + 0.42);
            if roads.junction(edge, dir, 1.1) || roads.built_over(a + lip, b + lip) {
                continue;
            }
            if drain && buf.lod != Lod::Far {
                sec.gutter(buf, w);
            }
            if walk {
                let offset = w + if drain { 0.46 } else { 0. };
                let width = if major { 1.75 } else { 1.25 };
                let center = normal * (offset + width * 0.5);
                let outside = normal * (offset + width);
                if roads.covers(mid + center, 0.)
                    || roads.built_over(a + outside, b + outside)
                    || roads.built_over(a + center, b + center)
                {
                    continue;
                }
                if buf.lod != Lod::Far {
                    sec.pavement(
                        buf,
                        extras,
                        offset,
                        width,
                        false,
                        self.index.is_multiple_of(3),
                    );
                }
                crossing
                    .paving
                    .push((a + center, b + center, width * 0.5, 0.51));
            }
        }
        median
    }
}

pub(super) fn zebra(t: &Tile, buf: &mut Batch, roads: &StreetEdges, p: Vec2) {
    if buf.lod != Lod::Near {
        return;
    }
    let Some((axis, w)) = roads.axis_at(p) else {
        return;
    };
    if w > 11. {
        return;
    }
    let count = (w / 0.42).floor() as usize;
    for i in 0..count {
        let mid = p + axis.perp() * ((i as f32 - (count - 1) as f32 * 0.5) * 0.8);
        strip(
            t,
            buf,
            mid - axis * 1.45,
            mid + axis * 1.45,
            0.21,
            0.423,
            (0xeeeade, Surface::Plain),
        );
    }
}

fn rail(buf: &mut Batch, a: Vec3, b: Vec3, r: f32, tint: Vec3) {
    let y = Vec3::Y * r;
    buf.quad([a - y, a + y, b + y, b - y], tint);
    let side = (b - a).cross(Vec3::Y).normalize_or_zero() * r;
    buf.quad([a - side, a + side, b + side, b - side], tint);
}

pub(super) fn barrier(t: &Tile, buf: &mut Batch, f: &Feature, lo: Vec2, crossings: &mut Crossings) {
    let fence = f.class == "fence" || f.class == "guard_rail";
    let height = if f.height > 0. {
        f.height.clamp(0.4, 5.)
    } else {
        match f.class.as_str() {
            "guard_rail" | "jersey_barrier" => 0.83,
            "city_wall" => 3.2,
            _ => 1.55,
        }
    };
    for line in &f.paths {
        for pair in line.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            if start.max(end).cmplt(lo - 2.).any() || start.min(end).cmpgt(lo + CELL + 2.).any() {
                continue;
            }
            crossings.barriers.push((start, end, 0.11));
            if buf.lod == Lod::Far {
                continue;
            }
            let n = (start.distance(end) / 3.2).ceil() as usize;
            for i in 0..n {
                let a = start.lerp(end, i as f32 / n as f32);
                let b = start.lerp(end, (i + 1) as f32 / n as f32);
                if !owns((a + b) * 0.5, lo) {
                    continue;
                }
                let (u, v) = (xyz(a, t.height(a)), xyz(b, t.height(b)));
                let top = Vec3::Y * height;
                if fence {
                    post(buf, a, u.y, u.y + height, 0.066, Surface::Zinc);
                    for h in [0.45, 0.93] {
                        rail(buf, u + top * h, v + top * h, 0.046, color(0x717979));
                    }
                    if buf.lod == Lod::Near && f.class == "fence" {
                        let bars = (a.distance(b) / 0.34).ceil() as usize;
                        let d = (b - a).normalize_or_zero() * 0.022;
                        for j in 1..bars {
                            let p = u.lerp(v, j as f32 / bars as f32);
                            buf.panel(p.xz() - d, p.xz() + d, p.y, p.y + height, color(0x435251));
                        }
                    }
                } else {
                    let side = (b - a).normalize_or_zero().perp() * 0.09;
                    let q = xyz(side, 0.);
                    for off in [-q, q] {
                        buf.textured(
                            [
                                u + off - Vec3::Y * 0.12,
                                u + off + top,
                                v + off + top,
                                v + off - Vec3::Y * 0.12,
                            ],
                            color(0xc3b7a5),
                            Surface::Stone,
                        );
                    }
                    buf.quad(
                        [u + top - q, u + top + q, v + top + q, v + top - q],
                        color(0xd4d0c5),
                    );
                }
            }
        }
    }
}

// Interpolate one continuous span in absolute tile metres. The owner of
// each subspan emits both wire ribbons, including across a streaming edge.
pub(super) fn power(t: &Tile, buf: &mut Batch, f: &Feature, lo: Vec2, poles: &mut Vec<Vec2>) {
    let tall = if f.class == "line" { 18. } else { 9. };
    for line in &f.paths {
        for &p in line {
            if owns(p, lo) && !poles.iter().any(|q| q.distance_squared(p) < 0.09) {
                poles.push(p);
                if buf.lod == Lod::Far {
                    continue;
                }
                let y = t.height(p);
                post(buf, p, y, y + tall, 0.16, Surface::Plaster);
                rail(
                    buf,
                    xyz(p - Vec2::X * 0.98, y + tall),
                    xyz(p + Vec2::X * 0.98, y + tall),
                    0.08,
                    color(0x4e595b),
                );
            }
        }
        if buf.lod == Lod::Far {
            continue;
        }
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if a.max(b).cmplt(lo - 4.).any() || a.min(b).cmpgt(lo + CELL + 4.).any() {
                continue;
            }
            let length = a.distance(b);
            let n = (length / 4.).ceil() as usize;
            let sag = (length * 0.026).min(tall * 0.22);
            let h0 = t.height(a) + tall;
            let h1 = t.height(b) + tall;
            let at = |s: f32| xyz(a.lerp(b, s), h0 + (h1 - h0) * s - 4. * sag * s * (1. - s));
            for i in 0..n {
                let u = at(i as f32 / n as f32);
                let v = at((i + 1) as f32 / n as f32);
                if !owns((u.xz() + v.xz()) * 0.5, lo) {
                    continue;
                }
                for x in [-0.81, 0., 0.81] {
                    let off = Vec3::X * x;
                    rail(buf, u + off, v + off, 0.019, color(0x303539));
                }
            }
        }
    }
}
