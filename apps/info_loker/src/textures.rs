//! Textures for asphalt, ground and staggered paving.
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource)]
pub struct ProceduralTextures {
    pub asphalt_albedo: Handle<Image>,
    pub asphalt_normal: Handle<Image>,
    pub ground_albedo: Handle<Image>,
    pub conblock_albedo: Handle<Image>,
}

pub fn build_textures(images: &mut Assets<Image>) -> ProceduralTextures {
    let (asph_col, asph_nrm) = gen_asphalt(256);
    let ground_col = gen_tropical_ground(256);
    let conblock_col = gen_conblock(256);

    ProceduralTextures {
        asphalt_albedo: images.add(make_image(256, asph_col, true)),
        asphalt_normal: images.add(make_image(256, asph_nrm, false)),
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
            let row = (v * 16.0).floor() as i32;
            let off = if row % 2 == 0 { 0.0 } else { 0.5 };
            let bu = (u * 8.0 + off) % 1.0;
            let bv = (v * 16.0) % 1.0;
            let mortar = bu < 0.032 || bv < 0.062;
            let n = hash2(x as i32, y as i32, 701) * 18.0;
            let vcol = if mortar { 122.0 } else { 155.0 + n };
            rgba.extend_from_slice(&[vcol as u8, (vcol - 5.0) as u8, (vcol - 15.0) as u8, 255]);
        }
    }
    rgba
}
