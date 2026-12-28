//! Procedural architecture in local metres. The footprint is always owned by
//! the OSM polygon. Detail is attached to it, never a second building.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Kampung,
    Modern,
    Terrace,
    Ruko,
    Warung,
    Mosque,
    Office,
    Industrial,
    Other,
}

impl Style {
    fn choose(f: &Feature, poi: &str, size: f32, seed: usize) -> Self {
        use Style::*;
        match f.class.as_str() {
            "mosque" => Mosque,
            "warehouse" | "industrial" | "factory" | "hangar" | "shed" | "garage" | "garages" => {
                Industrial
            }
            "church" | "temple" | "cathedral" | "synagogue" | "roof" | "school" | "university" => {
                Other
            }
            _ if poi == "mosque" => Mosque,
            "food" => Warung,
            _ if poi == "food" && f.height <= 10. => Warung,
            "shop" | "retail" | "kiosk" | "marketplace" => Ruko,
            _ if poi == "shop" && f.height <= 12. => Ruko,
            "office" | "government_office" | "commercial" | "bank" | "hotel" | "hospital" => Office,
            "terrace" | "semidetached_house" => Terrace,
            "detached" | "villa" | "bungalow" | "apartments" => Modern,
            "house" | "residential" | "yes" | "" | "building" => {
                if f.height >= 12. || size > 600. {
                    return Other;
                }
                if f.kind == "flat" || f.height > 5.5 {
                    Modern
                } else if size > 115. && seed.is_multiple_of(3) {
                    Terrace
                } else if size < 65. || seed.is_multiple_of(2) {
                    Kampung
                } else {
                    Modern
                }
            }
            _ => Other,
        }
    }

    fn palette(self, salt: usize) -> (u32, u32) {
        use Style::*;
        let colors = match self {
            Kampung => [
                (0xe5ce9e, 0xa25036),
                (0xb6d7c5, 0xa95b3c),
                (0xdee2bf, 0x90482f),
                (0xf1e2cc, 0xb15f37),
            ],
            Modern => [
                (0xf0ede2, 0x56575c),
                (0xe6dbcc, 0x755653),
                (0xe0ddda, 0x675b53),
                (0xe9e5de, 0x4d555f),
            ],
            Terrace => [
                (0xf0e0ba, 0xb6593a),
                (0xeae6ca, 0x9c5240),
                (0xddd6c7, 0x91523d),
                (0xe7e5d5, 0x8b5949),
            ],
            Ruko | Warung => [
                (0xf4dbad, 0x9a593d),
                (0x9dccce, 0x9b6957),
                (0xe0dacc, 0x99634d),
                (0xd4e6db, 0xa65a43),
            ],
            Office => [
                (0xbbcace, 0x9ca7ad),
                (0xdedacf, 0xb2b5bb),
                (0xe5e5db, 0xb7bdc0),
                (0xb2bec4, 0x949ea3),
            ],
            Mosque => [(0xf3ecd7, 0x328467); 4],
            Industrial => [
                (0xb8bfc2, 0x8b9ba6),
                (0xbbc7cd, 0x819baa),
                (0xdbdedb, 0xadb1b4),
                (0xe1d9cb, 0xa18e81),
            ],
            Other => [
                (0xdedcd1, 0xb9bbb8),
                (0xe5dac8, 0xc1b9b6),
                (0xe5d5be, 0xb7aba6),
                (0xcbd5cd, 0xa4b1b7),
            ],
        };
        colors[salt % colors.len()]
    }

    fn wall(self, f: &Feature, salt: usize) -> (Surface, Vec3) {
        let (fallback, _) = self.palette(salt);
        let (finish, tint) = match f.wall.as_str() {
            "brick" | "bricks" => (Surface::Brick, 0xbf8262),
            "wood" | "timber" => (Surface::Boards, 0xb68965),
            "glass" => (Surface::Curtain, 0xffffff),
            "concrete" => (Surface::Plaster, 0xd1cec7),
            "metal" | "steel" => (Surface::Zinc, 0xbfc6ca),
            "stone" => (Surface::Stone, 0xb2aaa1),
            _ if self == Self::Industrial => (Surface::Zinc, fallback),
            _ if self == Self::Kampung && f.wall.is_empty() && salt.is_multiple_of(7) => {
                (Surface::Brick, 0xc48e6c)
            }
            _ => (Surface::Plinth, fallback),
        };
        (finish, color(f.wall_color.unwrap_or(tint)))
    }
}

// A facade is described in metres along the wall, metres above its datum,
// and metres outwards. All protruding shades clear head height.
struct Wall {
    start: Vec2,
    dir: Vec2,
    out: Vec2,
    length: f32,
    base: f32,
    h: f32,
    front: bool,
}

impl Wall {
    fn at(&self, x: f32, d: f32) -> Vec2 {
        self.start + self.dir * x + self.out * d
    }
    fn panel(
        &self,
        buf: &mut Batch,
        x: std::ops::Range<f32>,
        y: std::ops::Range<f32>,
        depth: f32,
        s: Surface,
        tint: Vec3,
    ) {
        if x.end <= x.start || y.end <= y.start {
            return;
        }
        // Outer OSM rings advance to the viewer's left on the XZ plane.
        // Keep the outward-facing winding and reverse only the horizontal UV.
        let a = self.at(x.start, depth);
        let b = self.at(x.end, depth);
        let lo = self.base + y.start;
        let hi = self.base + y.end;
        buf.mapped(
            [xyz(a, lo), xyz(a, hi), xyz(b, hi), xyz(b, lo)],
            tint,
            [s.uv(1., 1.), s.uv(1., 0.), s.uv(0., 0.), s.uv(0., 1.)],
        );
    }

    // A projecting sill, fascia or pilaster with a top and side returns.
    fn trim(
        &self,
        buf: &mut Batch,
        x: std::ops::Range<f32>,
        y: std::ops::Range<f32>,
        depth: f32,
        c: Vec3,
    ) {
        let a = self.at(x.start, depth);
        let b = self.at(x.end, depth);
        let u = self.at(x.start, 0.);
        let v = self.at(x.end, 0.);
        let lo = self.base + y.start;
        let hi = self.base + y.end;
        buf.panel(a, b, lo, hi, c);
        buf.quad([xyz(a, hi), xyz(u, hi), xyz(v, hi), xyz(b, hi)], c);
        buf.panel(u, a, lo, hi, c * 0.78);
        buf.panel(b, v, lo, hi, c * 0.78);
        if y.start > 0. {
            buf.quad([xyz(u, lo), xyz(a, lo), xyz(b, lo), xyz(v, lo)], c * 0.68);
        }
    }

    fn canopy(
        &self,
        buf: &mut Batch,
        roads: &StreetEdges,
        x: std::ops::Range<f32>,
        y: f32,
        s: Surface,
        tint: Vec3,
    ) {
        let mut depth = match s {
            Surface::Awning => 1.05,
            Surface::Tile => 0.84,
            _ => 0.66,
        };
        for k in 0..=4 {
            let offset = x.start + (x.end - x.start) * k as f32 / 4.;
            if roads.covers(self.at(offset, depth), 0.12) {
                depth = 0.27;
                break;
            }
        }
        let pitch = if s == Surface::Plaster {
            0.
        } else {
            0.22 * depth
        };
        let h = self.base + y;
        buf.textured(
            [
                xyz(self.at(x.start, depth), h - pitch),
                xyz(self.at(x.start, 0.), h),
                xyz(self.at(x.end, 0.), h),
                xyz(self.at(x.end, depth), h - pitch),
            ],
            tint,
            s,
        );
        for side in [x.start, x.end] {
            let base = self.at(side, 0.);
            let edge = self.at(side, depth);
            buf.quad(
                [
                    xyz(base, h),
                    xyz(edge, h - pitch),
                    xyz(edge, h - pitch - 0.13),
                    xyz(base, h - 0.13),
                ],
                tint * 0.72,
            );
        }
        self.panel(
            buf,
            x,
            y - pitch - 0.13..y - pitch,
            depth,
            Surface::Plain,
            if s == Surface::Awning {
                color(0x8c3726)
            } else {
                tint * 0.74
            },
        );
    }

    fn frontage(
        &self,
        buf: &mut Batch,
        style: Style,
        seed: usize,
        roof: Vec3,
        roads: &StreetEdges,
    ) {
        use Style::*;
        let w = self.length;
        let h = self.h;
        let white = Vec3::ONE;
        let width = match style {
            Terrace | Ruko => 4.5,
            Industrial => 6.5,
            Office => 5.,
            Mosque => 3.,
            _ => 3.4,
        };
        let count = (w / width).round().clamp(1., 14.) as usize;
        let span = w / count as f32;
        let accent = color([0x884c34, 0x225e62, 0x9a693f, 0x486877, 0x963c2e][seed % 5]);
        let lintel = (h - 0.38).min(2.55);
        for i in 0..count {
            let x = i as f32 * span;
            let mid = x + span * 0.5;
            let entrance = i == count / 2 || style == Terrace;
            match style {
                Ruko | Warung => {
                    let sign = if style == Warung {
                        Surface::Warung
                    } else {
                        Surface::Toko
                    };
                    let shop = if i == 0 && (style == Warung || count > 1) {
                        sign
                    } else {
                        Surface::Storefront
                    };
                    self.panel(
                        buf,
                        x + 0.13..x + span - 0.13,
                        0.0..lintel,
                        0.052,
                        shop,
                        white,
                    );
                    self.trim(buf, x..x + 0.13, 0.0..h, 0.16, accent);
                    if i + 1 == count {
                        self.trim(buf, w - 0.13..w, 0.0..h, 0.16, accent);
                    }
                    if style == Ruko && h > 3. {
                        self.panel(
                            buf,
                            x + 0.13..x + span,
                            lintel + 0.1..h,
                            0.07,
                            Surface::Plaster,
                            accent,
                        );
                    }
                }
                Mosque => self.panel(
                    buf,
                    x + 0.14..x + span - 0.14,
                    0.0..(h - 0.22).min(4.7),
                    0.05,
                    Surface::Arch,
                    white,
                ),
                Industrial => {
                    let half = (span * 0.41).min(2.75);
                    self.panel(
                        buf,
                        mid - half..mid + half,
                        0.0..(h - 0.42).min(5.1),
                        0.06,
                        Surface::Roller,
                        white,
                    );
                    self.panel(
                        buf,
                        x..x + 0.17,
                        0.0..h,
                        0.08,
                        Surface::Plain,
                        color(0x55646a),
                    );
                }
                _ => {
                    let modern = matches!(style, Modern | Terrace | Office);
                    let door = if modern {
                        Surface::ModernDoor
                    } else {
                        Surface::Door
                    };
                    let half = if style == Office {
                        span * 0.44
                    } else if entrance {
                        0.68
                    } else {
                        (span * 0.32).min(1.12)
                    };
                    let window = match style {
                        Kampung => Surface::Shutters,
                        Office => Surface::Curtain,
                        _ => Surface::Window,
                    };
                    let sill = if entrance {
                        0.
                    } else if style == Office {
                        0.22
                    } else {
                        0.78
                    };
                    let side = if style == Terrace { span * 0.19 } else { 0. };
                    let center = mid - side;
                    if entrance && modern {
                        self.panel(
                            buf,
                            center - half - 0.12..center + half + 0.12,
                            0.0..h,
                            0.029,
                            Surface::Stone,
                            color(0x83776a),
                        );
                    }
                    self.panel(
                        buf,
                        center - half..center + half,
                        sill..lintel,
                        0.062,
                        if entrance { door } else { window },
                        white,
                    );
                    if style == Terrace && span > 3.4 {
                        self.panel(
                            buf,
                            mid + 0.22..x + span - 0.26,
                            0.72..lintel,
                            0.055,
                            Surface::Window,
                            white,
                        );
                    }
                    if !entrance {
                        self.trim(
                            buf,
                            center - half - 0.06..center + half + 0.06,
                            sill - 0.08..sill,
                            0.16,
                            color(0xddd7c9),
                        );
                    }
                    if style == Kampung {
                        self.panel(
                            buf,
                            mid - 0.59..mid + 0.59,
                            lintel + 0.05..(lintel + 0.3).min(h - 0.05),
                            0.047,
                            Surface::Vent,
                            white,
                        );
                    }
                    if entrance && style != Kampung && h >= 2.7 {
                        self.canopy(
                            buf,
                            roads,
                            x + 0.1..x + span - 0.1,
                            (h - 0.04).min(2.92),
                            Surface::Plaster,
                            color(0xe7e2d7),
                        );
                    }
                }
            }
        }
        match style {
            Ruko | Warung => self.canopy(
                buf,
                roads,
                0.0..w,
                (h - 0.03).min(2.92),
                Surface::Awning,
                white,
            ),
            Kampung => self.canopy(
                buf,
                roads,
                0.0..w,
                (h - 0.02).min(3.05),
                Surface::Tile,
                roof,
            ),
            Mosque => self.panel(
                buf,
                0.0..w,
                h - 0.24..h,
                0.09,
                Surface::Plain,
                color(0x337760),
            ),
            Industrial => self.panel(buf, 0.0..w, h - 0.26..h, 0.08, Surface::Plain, accent),
            _ => (),
        }
    }

    fn floors(&self, buf: &mut Batch, style: Style, levels: usize, seed: usize) {
        use Style::*;
        let width = self.length;
        let count = match style {
            Office => (width / 5.4).round(),
            Ruko | Terrace => (width / 4.5).round(),
            _ => (width / 12.).round(),
        }
        .clamp(1., 10.) as usize;
        let span = width / count as f32;
        for i in usize::from(self.front)..levels {
            let z = i as f32 * self.h;
            if style == Industrial {
                self.panel(
                    buf,
                    0.45..width - 0.45,
                    z + self.h * 0.68..z + self.h * 0.87,
                    0.045,
                    Surface::Windows,
                    Vec3::ONE,
                );
                continue;
            }
            let tint = color([0xf1f5ef, 0xe1ebf4, 0xf5ead5, 0xd8e5e5][(i / 3 + seed) % 4]);
            for n in 0..count {
                let x = n as f32 * span;
                let (s, pad, bottom, top) = match style {
                    Office => (Surface::Curtain, 0.11, 0.09, 0.96),
                    Ruko | Terrace => (Surface::Window, 0.4, 0.17, 0.79),
                    Kampung if span < 6. => (Surface::Shutters, 0.73, 0.29, 0.83),
                    _ if span < 6. => (Surface::Window, 0.76, 0.29, 0.81),
                    _ => (Surface::Windows, 0.65, 0.29, 0.8),
                };
                self.panel(
                    buf,
                    x + pad..x + span - pad,
                    z + bottom * self.h..z + top * self.h,
                    0.05,
                    s,
                    tint,
                );
            }
            if self.front && matches!(style, Ruko | Modern | Terrace) {
                self.trim(buf, 0.0..width, z..z + 0.15, 0.28, color(0xe9dfca));
                if style == Ruko && i <= 3 {
                    // Narrow concrete sun fins between upper shop-house bays.
                    for n in 0..=count {
                        let x = (n as f32 * span).clamp(0.09, width - 0.09);
                        self.trim(
                            buf,
                            x - 0.085..x + 0.085,
                            z + 0.15..z + self.h - 0.12,
                            0.24,
                            color([0xf7edda, 0x52686c, 0x925a41][seed % 3]),
                        );
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn building(
    buf: &mut Batch,
    t: &Tile,
    f: &Feature,
    rings: &[Vec<Vec2>],
    center: Vec2,
    monas: Option<Vec2>,
    pois: &[(&str, Vec2)],
    roads: &StreetEdges,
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
    let poi = pois
        .iter()
        .filter(|(_, p)| contains(ring, *p) && !rings[1..].iter().any(|r| contains(r, *p)))
        .map(|v| v.0)
        .max_by_key(|s| match *s {
            "mosque" => 3,
            "food" => 2,
            _ => 1,
        })
        .unwrap_or("");
    let size = area(ring).abs();
    let style = Style::choose(f, poi, size, salt);
    let mosque = style == Style::Mosque;
    let (wall, walls) = if monument.is_some() {
        (Surface::Plain, color(0xf5eee2))
    } else {
        style.wall(f, salt)
    };
    let roof_color = if monument.is_some() {
        color(0xe2dece)
    } else {
        color(style.palette(salt).1)
    };
    let metal = matches!(
        f.surface.as_str(),
        "metal" | "metal_sheet" | "zinc" | "corrugated_metal" | "tin"
    ) || (f.surface.is_empty()
        && matches!(f.class.as_str(), "warehouse" | "industrial" | "shed"));
    let roof_finish = if metal {
        Surface::Zinc
    } else if f.surface == "concrete" {
        Surface::Plaster
    } else {
        Surface::Tile
    };
    let roof_color = if metal {
        color([0xa7adae, 0xb8bdb9, 0x95a3ae][salt % 3])
    } else {
        roof_color
    };
    let roof_color = f.roof_color.map(color).unwrap_or(roof_color);
    let explicit = matches!(
        f.kind.as_str(),
        "gabled" | "hipped" | "pyramidal" | "half-hipped"
    );
    let pitched = f.kind != "flat"
        && !mosque
        && monument.is_none()
        && f.base == 0.
        && rings.len() == 1
        && ring.len() >= 4
        && ring.len() <= 18
        && (explicit
            || (height < 11.
                && !matches!(style, Style::Ruko | Style::Office)
                && !(style == Style::Modern && salt.is_multiple_of(3))))
        && edges(ring).all(|(a, b)| (b - a).perp_dot(center - a) >= 0.);
    let rise = if pitched {
        f.roof_height
            .unwrap_or_else(|| (area(ring).sqrt() * 0.2).clamp(0.85, 3.8))
            .min((height - 2.8).max(0.))
    } else {
        0.
    };
    // Reserve the dome inside the mapped total height. A flat roof or
    // courtyard must not acquire a dome above an inner void.
    let dome = if mosque && rings.len() == 1 && f.kind != "flat" && contains(ring, center) {
        let clearance = edges(ring)
            .map(|(a, b)| distance2(center, a, b))
            .fold(f32::INFINITY, f32::min)
            .sqrt();
        (clearance * 0.73).min(6.).min((peak - base - 3.).max(0.))
    } else {
        0.
    };
    let top = peak - rise - dome;
    // A ridge between the short ends of a four-sided house avoids a
    // pyramid roof on every long, narrow Indonesian lot.
    let ridge = pitched && ring.len() == 4 && f.kind != "pyramidal" && rise > 0.;
    if ridge {
        let i = usize::from(ring[0].distance_squared(ring[1]) > ring[1].distance_squared(ring[2]));
        let [a, b, c, d] = [0, 1, 2, 3].map(|j| ring[(i + j) % 4]);
        let end_a = (a + b) * 0.5;
        let end_b = (c + d) * 0.5;
        let gable = f.kind == "gabled"
            || (f.kind.is_empty()
                && (matches!(style, Style::Industrial | Style::Terrace) || salt.is_multiple_of(3)));
        let inset = if gable {
            0.
        } else {
            (a.distance(b) * 0.46 / end_a.distance(end_b).max(0.1)).min(0.48)
        };
        let u = xyz(end_a.lerp(end_b, inset), peak);
        let v = xyz(end_b.lerp(end_a, inset), peak);
        let end = if gable { walls } else { roof_color };
        let cap = if gable { Surface::Plaster } else { roof_finish };
        buf.face([xyz(a, top), xyz(b, top), u], end, cap);
        buf.face([xyz(c, top), xyz(d, top), v], end, cap);
        let uv = [
            roof_finish.uv(0., 1.),
            roof_finish.uv(1., 1.),
            roof_finish.uv(1. - inset, 0.),
            roof_finish.uv(inset, 0.),
        ];
        buf.mapped([xyz(b, top), xyz(c, top), v, u], roof_color, uv);
        buf.mapped([xyz(d, top), xyz(a, top), u, v], roof_color, uv);
    }
    let levels = if matches!(style, Style::Industrial | Style::Mosque) {
        1
    } else {
        let guess = f
            .levels
            .map_or_else(|| ((top - base) / 3.4).round(), f32::from);
        (guess as usize).clamp(1, ((top - base) / 2.65).clamp(1., 36.) as usize)
    };
    let floor_h = (top - base) / levels as f32;
    let front = if buf.lod == Lod::Near && f.base == 0. && f.class != "roof" {
        roads.frontage(ring, center)
    } else {
        None
    };
    for (r_index, r) in rings.iter().enumerate() {
        for (edge, (a, b)) in edges(r).enumerate() {
            let facing = r_index == 0 && front == Some(edge);
            let len = a.distance(b);
            if len < 0.01 {
                continue;
            }
            let dir = (b - a) / len;
            let out = -dir.perp();
            buf.facade(
                a,
                b,
                if f.base > 0. { base } else { z - 0.35 },
                top,
                walls,
                wall,
            );
            if pitched && !ridge {
                buf.face(
                    [xyz(a, top), xyz(b, top), xyz(center, peak)],
                    roof_color,
                    roof_finish,
                );
            }
            if buf.lod == Lod::Far
                || monument.is_some()
                || len < 2.8
                || top - base < 2.65
                || len > 180.
            {
                continue;
            }
            let facade = Wall {
                start: a,
                dir,
                out,
                length: len,
                base,
                h: floor_h,
                front: facing,
            };
            if buf.lod == Lod::Mid {
                if top - base >= 3. || style == Style::Ruko {
                    let finish = match style {
                        Style::Industrial => Surface::Roller,
                        Style::Office => Surface::Curtain,
                        Style::Mosque if len < 7. => Surface::Arch,
                        _ => Surface::Windows,
                    };
                    facade.panel(
                        buf,
                        0.46..len - 0.46,
                        0.65..2.46,
                        0.08,
                        finish,
                        color(0xe4eef5),
                    );
                }
                continue;
            }
            if f.class == "roof" {
                continue;
            }
            if facing {
                facade.frontage(buf, style, salt, roof_color, roads);
                if top - base > 4. && !mosque {
                    let h = top - base;
                    let trim = if pitched {
                        roof_color * 0.8
                    } else {
                        color(0xf2ead9)
                    };
                    facade.trim(buf, 0.0..len, h - 0.12..h, 0.32, trim);
                }
            }
            if wall != Surface::Curtain || facing {
                facade.floors(buf, style, levels, salt);
            }
        }
    }
    if !pitched {
        for tri in roof(rings) {
            let [a, b, c] = tri.map(|p| xyz(p, top));
            buf.face(
                [a, b, c],
                roof_color,
                if metal {
                    Surface::Zinc
                } else {
                    Surface::Plaster
                },
            )
        }
    }
    if dome > 0.05 {
        let radius = dome;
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
                    if j == 0 { color(0xd9b962) } else { roof_color },
                )
            }
        }
    }
}
