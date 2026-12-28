//! A single material for the entire national view, baked by tools/overworld_materials.py.
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Surface {
    Plain,
    Plaster,
    Tile,
    Window,
    Door,
    Storefront,
    Awning,
    Asphalt,
    Paving,
    Gravel,
    Grass,
    Leaves,
    Bark,
    Water,
    Zinc,
    Windows,
    Brick,
    Boards,
    Shutters,
    Vent,
    Roller,
    Arch,
    Warung,
    Toko,
    Curtain,
    ModernDoor,
    Stone,
    Plinth,
}

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 1792;
const LEVELS: u32 = 5;
fn mip_bytes() -> usize {
    (0..LEVELS)
        .map(|n| 4 * ((WIDTH >> n) * (HEIGHT >> n)) as usize)
        .sum()
}

impl Surface {
    pub fn uv(self, u: f32, v: f32) -> [u16; 2] {
        let index = self as u8;
        let origin = Vec2::new((index % 4) as f32, (index / 4) as f32);
        ((origin * 256. + 16. + Vec2::new(u, v) * 224.) / Vec2::new(WIDTH as f32, HEIGHT as f32))
            .to_array()
            .map(|v| (v * 65535. + 0.5) as u16)
    }
}

pub(super) fn osm_color(value: &str) -> Option<u32> {
    let value = value.trim();
    if let Some(s) = value.strip_prefix('#') {
        return match s.len() {
            6 => u32::from_str_radix(s, 16).ok(),
            3 => u32::from_str_radix(s, 16)
                .ok()
                .map(|n| ((n & 0xf00) << 8 | (n & 0xf0) << 4 | (n & 0xf)) * 17),
            _ => None,
        };
    }
    Some(match value.to_ascii_lowercase().as_str() {
        "white" => 0xf9f7f1,
        "black" => 0x282729,
        "silver" => 0xc0c0c0,
        "grey" | "gray" => 0x898988,
        "blue" => 0x487cb5,
        "green" => 0x458154,
        "red" => 0xb73d2e,
        "brown" => 0x91583a,
        "yellow" => 0xf6d975,
        "beige" => 0xf3e5c5,
        "orange" => 0xe48b44,
        "pink" => 0xedb9ba,
        "cream" => 0xfff2d5,
        "terracotta" => 0xb55736,
        _ => return None,
    })
}

pub(super) fn atlas(source: &[u8], format: TextureFormat) -> Image {
    let mut pixels = image::load_from_memory(source)
        .expect("embedded overworld atlas")
        .into_rgba8();
    let mut img = Image::new_uninit(
        Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    assert_eq!(pixels.dimensions(), (WIDTH, HEIGHT));
    img.texture_descriptor.mip_level_count = LEVELS;
    img.sampler = ImageSampler::linear();
    let mut data = Vec::with_capacity(mip_bytes());
    data.extend_from_slice(pixels.as_raw());
    for level in 1..LEVELS {
        pixels = image::imageops::resize(
            &pixels,
            WIDTH >> level,
            HEIGHT >> level,
            image::imageops::FilterType::Triangle,
        );
        data.extend_from_slice(pixels.as_raw());
    }
    img.data = Some(data);
    img
}

pub(super) fn material(images: &mut Assets<Image>) -> StandardMaterial {
    let color = images.add(atlas(
        include_bytes!("albedo.png"),
        TextureFormat::Rgba8UnormSrgb,
    ));
    let orm = images.add(atlas(include_bytes!("orm.png"), TextureFormat::Rgba8Unorm));
    StandardMaterial {
        base_color_texture: Some(color),
        metallic_roughness_texture: Some(orm.clone()),
        occlusion_texture: Some(orm),
        perceptual_roughness: 1.,
        metallic: 1.,
        cull_mode: None,
        ..default()
    }
}

#[test]
fn packed_atlases_match_bevy_channels_and_mip_sizes() {
    let mut images = Assets::<Image>::default();
    let mat = material(&mut images);
    let orm = mat.metallic_roughness_texture.as_ref().unwrap();
    assert_eq!(Some(orm), mat.occlusion_texture.as_ref());
    let linear = images.get(orm).unwrap();
    let color = images
        .get(mat.base_color_texture.as_ref().unwrap())
        .unwrap();
    assert_eq!(linear.texture_descriptor.format, TextureFormat::Rgba8Unorm);
    assert_eq!(
        color.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb
    );
    for tex in [linear, color] {
        assert_eq!(tex.texture_descriptor.mip_level_count, 5);
        let bytes = mip_bytes();
        assert_eq!(tex.data.as_ref().unwrap().len(), bytes);
    }
    let sample = |s: Surface, channel: usize| {
        let [u, v] = s.uv(0.35, 0.51);
        let (u, v) = (
            (u as usize * WIDTH as usize) >> 16,
            (v as usize * HEIGHT as usize) >> 16,
        );
        linear.data.as_ref().unwrap()[(v * 1024 + u) * 4 + channel]
    };
    assert!(sample(Surface::Window, 1) < sample(Surface::Asphalt, 1));
    assert!(sample(Surface::Zinc, 2) > sample(Surface::Tile, 2));
}
