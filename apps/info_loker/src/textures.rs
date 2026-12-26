//! Textures for asphalt, ground and staggered paving.
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource)]
pub struct ProceduralTextures {
    pub asphalt_albedo: Handle<Image>,
    pub asphalt_normal: Handle<Image>,
    pub asphalt_roughness: Handle<Image>,
    pub ground_albedo: Handle<Image>,
    pub ground_normal: Handle<Image>,
    pub ground_roughness: Handle<Image>,
    pub conblock_albedo: Handle<Image>,
    pub conblock_normal: Handle<Image>,
    pub wall_albedo: Handle<Image>,
    pub wall_normal: Handle<Image>,
}

pub fn build_textures(images: &mut Assets<Image>) -> ProceduralTextures {
    let (asph_col, asph_nrm, asph_rough) = gen_asphalt(512);
    let (ground_col, ground_nrm, ground_rough) = gen_tropical_ground_pbr(256);
    let (conblock_col, conblock_nrm) = gen_conblock(512);
    let (wall_col, wall_nrm) = gen_concrete_wall(512);

    ProceduralTextures {
        asphalt_albedo: images.add(make_image(512, asph_col, Layer::Albedo)),
        asphalt_normal: images.add(make_image(512, asph_nrm, Layer::Normal)),
        asphalt_roughness: images.add(make_image(512, asph_rough, Layer::Roughness)),
        ground_albedo: images.add(make_image(256, ground_col, Layer::Albedo)),
        ground_normal: images.add(make_image(256, ground_nrm, Layer::Normal)),
        ground_roughness: images.add(make_image(256, ground_rough, Layer::Roughness)),
        conblock_albedo: images.add(make_image(512, conblock_col, Layer::Albedo)),
        conblock_normal: images.add(make_image(512, conblock_nrm, Layer::Normal)),
        wall_albedo: images.add(make_image(512, wall_col, Layer::Albedo)),
        wall_normal: images.add(make_image(512, wall_nrm, Layer::Normal)),
    }
}

#[derive(Clone, Copy)]
enum Layer {
    Albedo,
    Normal,
    Roughness,
}

fn make_image(size: u32, rgba: Vec<u8>, layer: Layer) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        if matches!(layer, Layer::Albedo) {
            TextureFormat::Rgba8UnormSrgb
        } else {
            TextureFormat::Rgba8Unorm
        },
        RenderAssetUsages::RENDER_WORLD,
    );
    // Bevy expects every level packed consecutively for a single-layer image.
    // Downsample colours in linear space and re-normalize surface normals.
    let bytes = img.data.as_mut().unwrap();
    let mut width = size as usize;
    let mut start = 0;
    while width > 1 {
        for y in (0..width).step_by(2) {
            for x in (0..width).step_by(2) {
                let mut sum = Vec3::ZERO;
                for k in [0, 1, width, width + 1] {
                    let i = start + (y * width + x + k) * 4;
                    let rgb =
                        Vec3::new(bytes[i] as f32, bytes[i + 1] as f32, bytes[i + 2] as f32) / 255.;
                    sum += match layer {
                        Layer::Albedo => rgb * rgb,
                        Layer::Normal => rgb * 2. - Vec3::ONE,
                        Layer::Roughness => rgb,
                    };
                }
                let out = match layer {
                    Layer::Albedo => (sum * 0.25).map(f32::sqrt),
                    Layer::Normal => sum.normalize_or_zero() * 0.5 + Vec3::splat(0.5),
                    Layer::Roughness => sum * 0.25,
                };
                bytes.extend((out * 255.).round().to_array().map(|c| c as u8));
                bytes.push(255);
            }
        }
        start += width * width * 4;
        width /= 2;
        img.texture_descriptor.mip_level_count += 1;
    }
    let mut desc = ImageSamplerDescriptor::linear();
    desc.anisotropy_clamp = 8;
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

fn gen_asphalt(size: usize) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut rgba = Vec::with_capacity(size * size * 4);
    let mut rough_rgba = Vec::with_capacity(size * size * 4);
    let mut heights = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let grain = hash2(x as i32, y as i32, 11);
            let fine = hash2(x as i32, y as i32, 53);
            let macro_wear = fbm(u, v, 5, 42);
            let puddle_n = fbm(u, v, 3, 77);
            // Organic tire-track darkening & wet puddles reflecting brake lights/lamps!
            let tire = (1.0 - ((v * 2.0 - 1.0).abs() - 0.35).abs() * 5.0).clamp(0.0, 1.0);
            let crack_n = (fbm(u, v, 8, 913) - 0.50).abs();
            let crack = if crack_n < 0.012 { 0.62 } else { 1.0 };
            let wet = ((puddle_n - 0.54) / 0.16).clamp(0.0, 1.0);
            let damp = ((puddle_n - 0.44) / 0.22).clamp(0.0, 1.0);

            let dry_base = 34.0 + macro_wear * 20.0 + (grain - 0.5) * 20.0 + (fine - 0.5) * 8.0;
            let darken = (1.0 - 0.10 * damp - 0.10 * wet - 0.10 * tire) * crack;
            let base = dry_base * darken;
            let r = base.clamp(16.0, 74.0) as u8;
            let g = (base + 1.5).clamp(17.0, 76.0) as u8;
            let b = (base + 4.5 + wet * 4.0).clamp(19.0, 84.0) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);

            // Green channel = roughness (glTF/Bevy convention), Blue = metallic (0).
            let dry_r = 0.88 - tire * 0.12 + (grain - 0.5) * 0.08;
            let rough = dry_r * (1.0 - damp * 0.14) * (1.0 - wet * 0.29);
            let rg = (rough.clamp(0.07, 0.96) * 255.0) as u8;
            rough_rgba.extend_from_slice(&[255, rg, 0, 255]);

            // Flatten height inside glossy wet puddles so reflections stay smooth!
            let h = (grain * 0.60 + macro_wear * 0.30 + fine * 0.10) * (1.0 - wet * 0.90) * crack;
            heights.push(h);
        }
    }
    (rgba, height_to_normal(&heights, size, 0.72), rough_rgba)
}

fn gen_tropical_ground_pbr(size: usize) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut rgba = Vec::with_capacity(size * size * 4);
    let mut height = Vec::with_capacity(size * size);
    let mut rough = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let n = fbm(u, v, 6, 809);
            let fine = hash2(x as i32, y as i32, 919);
            let dry = smooth_noise(u, v, 4, 333);
            let r = (58.0 + n * 24.0 + dry * 16.0 + fine * 8.0).clamp(36.0, 118.0) as u8;
            let g = (84.0 + n * 28.0 + fine * 10.0).clamp(50.0, 138.0) as u8;
            let b = (40.0 + n * 16.0 + fine * 6.0).clamp(24.0, 82.0) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);
            height.push(n * 0.55 + fine * 0.25 + dry * 0.20);
            let rv = (205.0 + (1.0 - n) * 38.0 - dry * 22.0).clamp(160.0, 248.0) as u8;
            rough.extend_from_slice(&[255, rv, 0, 255]);
        }
    }
    (rgba, height_to_normal(&height, size, 1.35), rough)
}

fn gen_conblock(size: usize) -> (Vec<u8>, Vec<u8>) {
    let mut rgba = Vec::with_capacity(size * size * 4);
    let mut height = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let row = (v * 16.).floor() as i32;
            let block = u * 8. + if row % 2 == 0 { 0. } else { 0.5 };
            let bu = block.fract();
            let bv = (v * 16.).fract();
            let sand = hash2(x as i32, y as i32, 701) - 0.5;
            let wear = hash2(block as i32 % 8, row, 20) - 0.5;
            let grime = fbm(u, v, 4, 33);
            let edge = bu.min(1. - bu).min(0.5 * bv.min(1. - bv));
            let bevel = ((edge - 0.011 + sand * 0.007) * 28.).clamp(0., 1.);
            let col = 78. + bevel * (54. + wear * 24.) + sand * 16. + (grime - 0.5) * 22.;
            let moss = ((0.52 - grime) * 18.0).max(0.0) * (1.0 - bevel * 0.65);
            let r = (col - moss * 0.6).clamp(32.0, 178.0) as u8;
            let g = (col - 4. + moss * 0.5).clamp(34.0, 174.0) as u8;
            let b = (col - 12. - moss * 0.5).clamp(28.0, 162.0) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);
            height.push(bevel * 0.36 + sand * 0.09);
        }
    }
    (rgba, height_to_normal(&height, size, 1.05))
}

/// Tembok pagar beton kusam khas jalanan Indonesia: sambungan panel, lelehan hujan, & lumut dasar.
fn gen_concrete_wall(size: usize) -> (Vec<u8>, Vec<u8>) {
    let mut rgba = Vec::with_capacity(size * size * 4);
    let mut height = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let grain = hash2(x as i32, y as i32, 313) - 0.5;
            let macro_n = fbm(u, v, 5, 557);
            let streak = smooth_noise(u, 0.2, 20, 619);
            let seam = (u * 4.0).fract().min(1.0 - (u * 4.0).fract());
            let joint = if seam < 0.015 { 0.72 } else { 1.0 };
            let bot_moss = ((v - 0.68) / 0.32).clamp(0.0, 1.0);
            let top_drip = ((0.22 - v) / 0.22).clamp(0.0, 1.0) * (0.4 + 0.6 * streak);
            let grime = 1.0 - 0.30 * bot_moss - 0.24 * top_drip - 0.14 * (streak * macro_n);
            let base = (128.0 + (macro_n - 0.5) * 32.0 + grain * 18.0) * grime * joint;
            let r = (base - bot_moss * 14.0).clamp(24.0, 178.0) as u8;
            let g = (base + bot_moss * 6.0).clamp(26.0, 178.0) as u8;
            let b = (base - 6.0 - bot_moss * 12.0).clamp(22.0, 168.0) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);
            height.push((0.5 + grain * 0.22 + macro_n * 0.28) * joint);
        }
    }
    (rgba, height_to_normal(&height, size, 0.90))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_roughness_mips_average_each_channel() {
        let image = make_image(
            2,
            vec![
                255, 40, 0, 255, 255, 80, 0, 255, 255, 120, 0, 255, 255, 160, 0, 255,
            ],
            Layer::Roughness,
        );
        assert_eq!(&image.data.unwrap()[16..], &[255, 100, 0, 255]);
    }

    #[test]
    fn full_mip_chain_preserves_flat_normals() {
        let image = make_image(8, [128, 128, 255, 255].repeat(64), Layer::Normal);
        assert_eq!(image.texture_descriptor.mip_level_count, 4);
        let bytes = image.data.unwrap();
        assert_eq!(bytes.len(), 4 * (64 + 16 + 4 + 1));
        assert_eq!(&bytes[bytes.len() - 4..], &[128, 128, 255, 255]);
    }
}
