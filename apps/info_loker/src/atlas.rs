//! Offline basemap drawn once from the same district data as the 3D scene.
//! Neighbourhood data © OpenStreetMap contributors, ODbL 1.0.
use crate::district::*;
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const SIZE: usize = 1024;
const SCALE: f32 = SIZE as f32 / (WORLD_MAX - WORLD_MIN);
type Ink = [u8; 3];
struct Atlas(Vec<u8>);

impl Atlas {
    fn paint(&mut self, min: Vec2, max: Vec2, ink: Ink, inside: impl Fn(Vec2) -> bool) {
        let pixel = |p: Vec2| {
            ((p - Vec2::splat(WORLD_MIN)) * SCALE).clamp(Vec2::ZERO, Vec2::splat(SIZE as f32))
        };
        let a = pixel(min).round().as_uvec2();
        let b = pixel(max).round().as_uvec2();
        for y in a.y..b.y {
            for x in a.x..b.x {
                let p = (Vec2::new(x as f32, y as f32) + 0.5) / SCALE + WORLD_MIN;
                if inside(p) {
                    let k = (y as usize * SIZE + x as usize) * 4;
                    self.0[k..k + 3].copy_from_slice(&ink);
                }
            }
        }
    }
    fn rect(&mut self, p: Vec2, w: f32, h: f32, ink: Ink) {
        let half = Vec2::new(w, h) * 0.5;
        self.paint(p - half, p + half, ink, |_| true);
    }
    fn street(&mut self, a: Vec2, b: Vec2, r: f32, ink: Ink) {
        let ab = b - a;
        self.paint(a.min(b) - r, a.max(b) + r, ink, |p| {
            let t = (p - a).dot(ab) / ab.length_squared().max(0.001);
            p.distance_squared(a + ab * t.clamp(0., 1.)) <= r * r
        });
    }
}

pub fn basemap(id: crate::state::DistrictId) -> Image {
    let place = crate::local::stop(id);
    let mut map = Atlas([38, 66, 62, 255].repeat(SIZE * SIZE));
    for (extra, ink) in [(0.45, [93, 123, 111]), (0., [62, 86, 84])] {
        for &[x, z, xx, zz, r] in lanes().chain(place.links) {
            map.street(Vec2::new(x, z), Vec2::new(xx, zz), r + extra, ink);
        }
    }
    for (half, ink) in [
        (SIDEWALK_OUTER, [135, 153, 139]),
        (ROAD_HALF_W + 0.34, [215, 216, 188]),
        (ROAD_HALF_W, [35, 49, 63]),
    ] {
        map.rect(Vec2::ZERO, GATEWAY_EDGE * 2.0, 2. * half, ink);
        map.rect(Vec2::ZERO, 2. * half, GATEWAY_EDGE * 2.0, ink);
    }
    for axis in [Vec2::X, Vec2::Y] {
        for i in -19i32..=19 {
            if i.abs() < 2 {
                continue;
            }
            let p = axis * i as f32 * 6.5;
            map.street(p - axis * 1.35, p + axis * 1.35, 0.19, [204, 167, 90]);
        }
        for sign in [-1., 1.] {
            for j in -3..=3 {
                let p = axis * sign * 6.55 + axis.perp() * j as f32 * 1.25;
                map.street(p - axis * 1.18, p + axis * 1.18, 0.32, [229, 230, 210]);
            }
        }
    }
    let lot = PARKING_MAX - PARKING_MIN;
    map.rect(
        (PARKING_MIN + PARKING_MAX) * 0.5,
        lot.x,
        lot.y,
        [84, 93, 101],
    );
    for (pos, _, car) in PARKING_BAYS {
        let w = if car { 3.8 } else { 2.25 };
        map.rect(pos, w, 5.6, [180, 185, 173]);
        map.rect(pos, w - 0.45, 5., [80, 92, 100]);
    }
    for b in crate::district_theme::district_boxes(id) {
        let min = Vec2::new(b.min_x, b.min_z);
        let max = Vec2::new(b.max_x, b.max_z);
        let p = (min + max) * 0.5;
        let size = max - min;
        if p.y.abs() < 0.1 && size.x > 2. && b.max_y < 1. {
            map.rect(p, size.x, 0.72, [222, 212, 176]);
        } else if (size.x - 2.64).abs() < 0.01 && b.max_y < 1. {
            map.rect(p, 3.4, 2.3, [226, 142, 82]);
        } else if (size.x - 1.1).abs() < 0.01 && b.max_y > 6. {
            map.rect(p, 1.4, 1.4, [238, 230, 206]);
        }
        if size.min_element() < 1.5 || b.max_y < 2.8 {
            continue;
        }
        let ink = if p.distance(place.center) < 0.2 {
            [77, 184, 231]
        } else if p.distance(KOS_POS) < 1. {
            [64, 196, 144]
        } else if p.distance(KLINIK_POS) < 1. {
            [221, 87, 85]
        } else if p.distance(WARUNG_POS) < 1. {
            [79, 181, 184]
        } else if p.distance(KOPDUS_POS) < 5. {
            [168, 78, 101]
        } else if p.distance(TAMBANG_POS) < 1. {
            [218, 153, 67]
        } else if p.distance(SPBU_POS) < 6.5 {
            [228, 72, 68]
        } else if p.distance(MASJID_POS) < 7.5 {
            [46, 178, 122]
        } else if p.distance(SMK_POS) < 9.5 {
            [68, 148, 224]
        } else if p.distance(TERMINAL_POS) < 6.5 {
            [228, 180, 52]
        } else if p.distance(KELURAHAN_POS) < 7.0 {
            [208, 132, 76]
        } else if b.max_y > 7. {
            [133, 149, 146]
        } else {
            [95, 122, 115]
        };
        map.rect(p + 0.5, size.x + 0.4, size.y + 0.4, [24, 44, 45]);
        map.rect(p, size.x, size.y, ink);
        map.rect(
            p - Vec2::Y * (size.y * 0.5 - 0.18),
            size.x,
            0.36,
            ink.map(|c: u8| c.saturating_add(26)),
        );
    }
    for &(x, z, _, s) in PLANTS {
        let p = Vec2::new(x, z);
        map.street(p, p, s * 0.94, [79, 144, 98]);
    }
    map.rect(BOARD_POS, 2.9, 1., [254, 196, 58]);
    Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        map.0,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
