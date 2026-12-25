//! Generator tekstur PBR prosedural (albedo + normal map) yang tajam & dapat diulang (tileable).
//! Tanpa file eksternal atau hak cipta: aspal tropis, fasad ruko Indonesia, genteng terakota,
//! tanah/rumput tropis, dan paving block (conblock).

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource)]
#[allow(dead_code)]
pub struct ProceduralTextures {
    pub asphalt_albedo: Handle<Image>,
    pub asphalt_normal: Handle<Image>,
    pub ruko_cream: Handle<Image>,
    pub ruko_sage: Handle<Image>,
    pub ruko_peach: Handle<Image>,
    pub ruko_normal: Handle<Image>,
    pub house_cream: Handle<Image>,
    pub house_warm: Handle<Image>,
    pub roof_tile_albedo: Handle<Image>,
    pub roof_tile_normal: Handle<Image>,
    pub rooftop_concrete: Handle<Image>,
    pub ground_albedo: Handle<Image>,
    pub conblock_albedo: Handle<Image>,
}

pub fn build_textures(images: &mut Assets<Image>) -> ProceduralTextures {
    let (asph_col, asph_nrm) = gen_asphalt(256);
    let (rc_col, r_nrm) = gen_ruko_facade(256, [232, 218, 192], [62, 78, 92]);
    let (rs_col, _) = gen_ruko_facade(256, [206, 220, 200], [56, 74, 86]);
    let (rp_col, _) = gen_ruko_facade(256, [230, 196, 170], [64, 72, 84]);
    let hc_col = gen_house_facade(256, [242, 232, 212], [116, 86, 56]);
    let hw_col = gen_house_facade(256, [236, 212, 184], [92, 68, 48]);
    let (roof_col, roof_nrm) = gen_genteng_roof(256);
    let rt_col = gen_rooftop_concrete(256);
    let ground_col = gen_tropical_ground(256);
    let conblock_col = gen_conblock(256);

    ProceduralTextures {
        asphalt_albedo: images.add(make_image(256, asph_col, true)),
        asphalt_normal: images.add(make_image(256, asph_nrm, false)),
        ruko_cream: images.add(make_image(256, rc_col, true)),
        ruko_sage: images.add(make_image(256, rs_col, true)),
        ruko_peach: images.add(make_image(256, rp_col, true)),
        ruko_normal: images.add(make_image(256, r_nrm, false)),
        house_cream: images.add(make_image(256, hc_col, true)),
        house_warm: images.add(make_image(256, hw_col, true)),
        roof_tile_albedo: images.add(make_image(256, roof_col, true)),
        roof_tile_normal: images.add(make_image(256, roof_nrm, false)),
        rooftop_concrete: images.add(make_image(256, rt_col, true)),
        ground_albedo: images.add(make_image(256, ground_col, true)),
        conblock_albedo: images.add(make_image(256, conblock_col, true)),
    }
}

fn make_image(size: u32, rgba: Vec<u8>, srgb: bool) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        if srgb {
            TextureFormat::Rgba8UnormSrgb
        } else {
            TextureFormat::Rgba8Unorm
        },
        RenderAssetUsages::RENDER_WORLD,
    );
    let mut desc = ImageSamplerDescriptor::linear();
    desc.address_mode_u = ImageAddressMode::Repeat;
    desc.address_mode_v = ImageAddressMode::Repeat;
    desc.mipmap_filter = ImageFilterMode::Linear;
    img.sampler = ImageSampler::Descriptor(desc);
    img
}

/// Hash deterministik cepat untuk noise tileable.
fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32 ^ seed;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n & 0xFFFF) as f32 / 65535.0
}

fn smooth_noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let fx = u * period as f32;
    let fy = v * period as f32;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);

    let wrap = |c: i32| ((c % period) + period) % period;
    let a = hash2(wrap(x0), wrap(y0), seed);
    let b = hash2(wrap(x0 + 1), wrap(y0), seed);
    let c = hash2(wrap(x0), wrap(y0 + 1), seed);
    let d = hash2(wrap(x0 + 1), wrap(y0 + 1), seed);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

fn fbm(u: f32, v: f32, base_period: i32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.55;
    let mut p = base_period;
    for o in 0..4 {
        sum += smooth_noise(u, v, p, seed.wrapping_add(o * 97)) * amp;
        p *= 2;
        amp *= 0.5;
    }
    sum
}

fn height_to_normal(heights: &[f32], size: usize, strength: f32) -> Vec<u8> {
    let mut out = Vec::with_capacity(size * size * 4);
    let idx = |x: isize, y: isize| {
        let wx = ((x % size as isize) + size as isize) as usize % size;
        let wy = ((y % size as isize) + size as isize) as usize % size;
        heights[wy * size + wx]
    };
    for y in 0..size as isize {
        for x in 0..size as isize {
            let dx = (idx(x + 1, y) - idx(x - 1, y)) * strength;
            let dy = (idx(x, y + 1) - idx(x, y - 1)) * strength;
            let nx = -dx;
            let ny = -dy;
            let nz = 1.0_f32;
            let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
            out.push(((nx * inv * 0.5 + 0.5) * 255.0) as u8);
            out.push(((ny * inv * 0.5 + 0.5) * 255.0) as u8);
            out.push(((nz * inv * 0.5 + 0.5) * 255.0) as u8);
            out.push(255);
        }
    }
    out
}

fn gen_asphalt(size: usize) -> (Vec<u8>, Vec<u8>) {
    let mut rgba = Vec::with_capacity(size * size * 4);
    let mut heights = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let grain = hash2(x as i32, y as i32, 11);
            let macro_wear = fbm(u, v, 6, 42);
            let damp = smooth_noise(u, v, 3, 77);
            let darken = if damp > 0.68 { 0.80 } else { 1.0 };
            let base = (44.0 + macro_wear * 18.0 + (grain - 0.5) * 18.0) * darken;
            let r = base.clamp(22.0, 95.0) as u8;
            let g = (base + 2.0).clamp(22.0, 97.0) as u8;
            let b = (base + 6.0).clamp(24.0, 102.0) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);
            heights.push(grain * 0.65 + macro_wear * 0.35);
        }
    }
    (rgba, height_to_normal(&heights, size, 2.2))
}

/// Fasad ruko khas Indonesia: rolling door di lantai dasar, noda hujan tropis,
/// jendela berbingkai & louver di lantai atas.
fn gen_ruko_facade(size: usize, wall_rgb: [u8; 3], win_rgb: [u8; 3]) -> (Vec<u8>, Vec<u8>) {
    let mut rgba = Vec::with_capacity(size * size * 4);
    let mut heights = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let stucco = fbm(u, v, 8, 131);
            let rain_streak = smooth_noise(u, v * 0.25, 16, 211);
            let stain = (1.0 - (rain_streak * 0.14 + (1.0 - stucco) * 0.12)).clamp(0.76, 1.05);

            // Lantai berulang vertikal (tiap 0.5 = 1 lantai)
            let local_v = (v * 2.0) % 1.0;
            let local_u = (u * 2.0) % 1.0;
            let is_ground_door = v > 0.56 && local_u > 0.14 && local_u < 0.86;
            let is_upper_win =
                v < 0.44 && local_v > 0.26 && local_v < 0.72 && local_u > 0.18 && local_u < 0.82;

            let (rgb, h) = if is_ground_door {
                // Rolling door berulir horizontal
                let slat = ((v * 90.0).sin() * 0.5 + 0.5) * 26.0;
                (
                    [
                        (76.0 + slat).min(130.0) as u8,
                        (82.0 + slat).min(136.0) as u8,
                        (88.0 + slat).min(144.0) as u8,
                    ],
                    0.25 + slat / 120.0,
                )
            } else if is_upper_win {
                let frame = local_u < 0.22 || local_u > 0.78 || local_v < 0.31 || local_v > 0.67;
                if frame {
                    ([185, 178, 164], 0.65)
                } else {
                    // Kaca dengan sedikit kilau hangat sore
                    let glow = (1.0 - local_v) * 28.0;
                    (
                        [
                            (win_rgb[0] as f32 + glow).min(240.0) as u8,
                            (win_rgb[1] as f32 + glow * 0.8).min(240.0) as u8,
                            (win_rgb[2] as f32 + glow * 0.4).min(240.0) as u8,
                        ],
                        0.15,
                    )
                }
            } else if (v - 0.50).abs() < 0.035 {
                // Lis beton pemisah lantai
                ([195, 190, 178], 0.90)
            } else {
                (
                    [
                        (wall_rgb[0] as f32 * stain).clamp(0.0, 255.0) as u8,
                        (wall_rgb[1] as f32 * stain).clamp(0.0, 255.0) as u8,
                        (wall_rgb[2] as f32 * stain).clamp(0.0, 255.0) as u8,
                    ],
                    0.55 + stucco * 0.2,
                )
            };

            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            heights.push(h);
        }
    }
    (rgba, height_to_normal(&heights, size, 2.5))
}

fn gen_genteng_roof(size: usize) -> (Vec<u8>, Vec<u8>) {
    let mut rgba = Vec::with_capacity(size * size * 4);
    let mut heights = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let col = (u * 10.0 * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let row_phase = (v * 8.0) % 1.0;
            let wear = fbm(u, v, 8, 509);
            let shade = (0.72 + col * 0.28) * (0.78 + row_phase * 0.22) * (0.85 + wear * 0.22);
            rgba.push((186.0 * shade).clamp(60.0, 230.0) as u8);
            rgba.push((78.0 * shade).clamp(24.0, 120.0) as u8);
            rgba.push((48.0 * shade).clamp(16.0, 82.0) as u8);
            rgba.push(255);
            heights.push(col * 0.65 + row_phase * 0.35);
        }
    }
    (rgba, height_to_normal(&heights, size, 3.0))
}

fn gen_tropical_ground(size: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let n = fbm(u, v, 6, 809);
            let fine = hash2(x as i32, y as i32, 919);
            let dry = smooth_noise(u, v, 4, 333);
            let r = (74.0 + n * 30.0 + dry * 22.0 + fine * 8.0).clamp(44.0, 140.0) as u8;
            let g = (104.0 + n * 34.0 + fine * 10.0).clamp(62.0, 162.0) as u8;
            let b = (50.0 + n * 18.0 + fine * 6.0).clamp(28.0, 96.0) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    rgba
}

fn gen_conblock(size: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let row = (v * 8.0).floor() as i32;
            let off = if row % 2 == 0 { 0.0 } else { 0.5 };
            let bu = (u * 8.0 + off) % 1.0;
            let bv = (v * 8.0) % 1.0;
            let mortar = bu < 0.08 || bv < 0.08;
            let n = hash2(x as i32, y as i32, 701) * 18.0;
            let vcol = if mortar { 78.0 } else { 134.0 + n };
            rgba.extend_from_slice(&[vcol as u8, (vcol - 5.0) as u8, (vcol - 15.0) as u8, 255]);
        }
    }
    rgba
}

/// Fasad rumah/kos khas Indonesia: dinding plester hangat, lis bawah batu alam,
/// jendela kayu/kaca berventilasi (bukan rolling door di semua rumah!).
fn gen_house_facade(size: usize, wall_rgb: [u8; 3], trim_rgb: [u8; 3]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let stucco = fbm(u, v, 8, 307);
            let stain = (0.86 + stucco * 0.22).clamp(0.78, 1.04);
            let lu = (u * 2.0) % 1.0;
            let lv = (v * 2.0) % 1.0;
            let is_plinth = v > 0.86;
            let is_win = lv > 0.30 && lv < 0.68 && lu > 0.26 && lu < 0.74;
            let rgb = if is_plinth {
                let stone = (88.0 + hash2(x as i32, y as i32, 601) * 26.0) as u8;
                [stone, stone.saturating_sub(4), stone.saturating_sub(10)]
            } else if is_win {
                let frame =
                    lu < 0.31 || lu > 0.69 || lv < 0.35 || lv > 0.63 || (lu - 0.5).abs() < 0.025;
                if frame {
                    trim_rgb
                } else {
                    let refl = ((1.0 - lv) * 32.0) as u8;
                    [52 + refl / 2, 74 + refl / 2, 92 + refl / 2]
                }
            } else if (v - 0.50).abs() < 0.022 || v < 0.04 {
                trim_rgb
            } else {
                [
                    (wall_rgb[0] as f32 * stain).clamp(0.0, 255.0) as u8,
                    (wall_rgb[1] as f32 * stain).clamp(0.0, 255.0) as u8,
                    (wall_rgb[2] as f32 * stain).clamp(0.0, 255.0) as u8,
                ]
            };
            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    rgba
}

/// Dak beton/atap datar kota Indonesia (abu hangat bertekstur pelapukan hujan tropis).
fn gen_rooftop_concrete(size: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let m = fbm(u, v, 6, 409);
            let grain = hash2(x as i32, y as i32, 947) * 14.0;
            let base = (132.0 + m * 30.0 + grain).clamp(88.0, 185.0);
            rgba.extend_from_slice(&[
                (base + 10.0).min(200.0) as u8,
                (base + 2.0).min(190.0) as u8,
                (base - 8.0).max(70.0) as u8,
                255,
            ]);
        }
    }
    rgba
}
