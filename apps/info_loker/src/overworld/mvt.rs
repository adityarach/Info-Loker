//! Bounded MVT 2 reader. Geometry remains in tile-local Mercator metres, Y south.
use super::TILE;
use bevy::prelude::*;

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Default, Debug, Clone)]
pub struct Feature {
    pub layer: String,
    pub class: String,
    pub kind: String,
    pub surface: String,
    // Left and right relative to OSM way direction. None means unspecified.
    pub sidewalk: [Option<bool>; 2],
    pub median: Option<bool>,
    pub one_way: bool,
    pub drains: [Option<bool>; 2],
    pub wall: String,
    pub wall_color: Option<u32>,
    pub roof_color: Option<u32>,
    pub levels: Option<u8>,
    pub bridge: bool,
    pub osm_layer: i8,
    pub deck_width: Option<f32>,
    pub height: f32,
    pub roof_height: Option<f32>,
    pub width: Option<f32>,
    pub base: f32,
    pub geom: u64,
    pub paths: Vec<Vec<Vec2>>,
    pub min: Vec2,
    pub max: Vec2,
}

fn take<'a>(s: &mut &'a [u8], len: usize) -> Result<&'a [u8]> {
    let (a, b) = s.split_at_checked(len).ok_or("MVT terpotong")?;
    *s = b;
    Ok(a)
}

fn var(s: &mut &[u8]) -> Result<u64> {
    let mut n = 0;
    for shift in (0..64).step_by(7) {
        let b = take(s, 1)?[0];
        n |= u64::from(b & 127) << shift;
        if b < 128 {
            return Ok(n);
        }
    }
    Err("varint MVT")
}

fn field<'a>(s: &mut &'a [u8]) -> Result<(u64, u64, &'a [u8])> {
    let tag = var(s)?;
    let (value, bytes) = match tag & 7 {
        0 => (var(s)?, &[][..]),
        1 => (0, take(s, 8)?),
        2 => {
            let n = var(s)?;
            (0, take(s, n as usize)?)
        }
        5 => (0, take(s, 4)?),
        _ => return Err("wire MVT"),
    };
    Ok((tag >> 3, value, bytes))
}
fn delta(n: u64) -> i64 {
    ((n >> 1) as i64) ^ -((n & 1) as i64)
}
fn attr(mut bytes: &[u8]) -> Result<String> {
    let (k, v, b) = field(&mut bytes)?;
    Ok(match k {
        1 => String::from_utf8_lossy(b).into_owned(),
        2 => f32::from_le_bytes(b.try_into().map_err(|_| "float")?).to_string(),
        3 => f64::from_le_bytes(b.try_into().map_err(|_| "double")?).to_string(),
        6 => delta(v).to_string(),
        _ => v.to_string(),
    })
}

fn geometry(f: &mut Feature, mut bytes: &[u8], scale: f32) -> Result<()> {
    let (mut x, mut y) = (0i64, 0i64);
    f.min = Vec2::splat(f32::INFINITY);
    f.max = -f.min;
    while !bytes.is_empty() {
        let cmd = var(&mut bytes)?;
        match cmd & 7 {
            1 | 2 => {
                for _ in 0..cmd >> 3 {
                    if cmd & 7 == 1 {
                        f.paths.push(Vec::new());
                    }
                    x += delta(var(&mut bytes)? as u32 as u64);
                    y += delta(var(&mut bytes)? as u32 as u64);
                    let p = Vec2::new(x as f32, y as f32) * scale;
                    if p.abs().max_element() > TILE * 8.0 {
                        return Err("koordinat MVT");
                    }
                    f.min = f.min.min(p);
                    f.max = f.max.max(p);
                    f.paths.last_mut().ok_or("jalur MVT")?.push(p);
                }
            }
            7 => (), // closed implicitly, without duplicating first vertex
            _ => return Err("perintah MVT"),
        }
    }
    Ok(())
}

fn layer(mut bytes: &[u8], out: &mut Vec<Feature>) -> Result<()> {
    let (mut name, mut size) = ("", 4096);
    let (mut keys, mut vals, mut entries) = (vec![], vec![], vec![]);
    while !bytes.is_empty() {
        let (k, n, b) = field(&mut bytes)?;
        match k {
            1 => name = std::str::from_utf8(b).unwrap_or_default(),
            2 => entries.push(b),
            3 => keys.push(std::str::from_utf8(b).unwrap_or_default()),
            4 => vals.push(attr(b)?),
            5 => size = n,
            _ => (),
        }
    }
    if !matches!(
        name,
        "building"
            | "transportation"
            | "water"
            | "waterway"
            | "landcover"
            | "landuse"
            | "park"
            | "poi"
            | "aeroway"
    ) {
        return Ok(());
    }
    if size == 0 {
        return Err("extent MVT");
    }
    for mut item in entries {
        let mut f = Feature {
            layer: name.into(),
            ..default()
        };
        let mut skip = false;
        while !item.is_empty() {
            let (k, n, mut b) = field(&mut item)?;
            match k {
                2 => {
                    while !b.is_empty() {
                        let key = *keys.get(var(&mut b)? as usize).ok_or("key MVT")?;
                        let v = vals.get(var(&mut b)? as usize).ok_or("tag MVT")?;
                        match key {
                            "class" => f.class = v.clone(),
                            "oneway" => f.one_way = matches!(v.as_str(), "yes" | "1" | "-1"),
                            "subclass" => f.kind = v.clone(),
                            "surface" | "roof:material" => f.surface = v.clone(),
                            "building:material" => f.wall = v.clone(),
                            "building:colour" | "building:color" => {
                                f.wall_color = super::materials::osm_color(v)
                            }
                            "roof:colour" | "roof:color" => {
                                f.roof_color = super::materials::osm_color(v)
                            }
                            "building:levels" => f.levels = v.parse::<u8>().ok().filter(|n| *n > 0),
                            "render_height" => f.height = v.parse().unwrap_or(0.),
                            "render_min_height" => f.base = v.parse().unwrap_or(0.),
                            "brunnel" => {
                                skip |= v == "tunnel";
                                f.bridge = v == "bridge"
                            }
                            "hide_3d" => skip |= v == "1" || v == "true",
                            _ => (),
                        }
                    }
                }
                3 => f.geom = n,
                4 => geometry(&mut f, b, TILE / size as f32)?,
                _ => (),
            }
        }
        if !skip && !f.paths.is_empty() && f.max.min_element() >= 0. && f.min.max_element() <= TILE
        {
            out.push(f)
        }
    }
    Ok(())
}

// The national index supplies all geometry except the coastline mask.
// MVT fields are unordered. Inspect the layer name before allocating tag
// tables or decoding potentially thousands of unrelated building outlines.
fn water_layer(mut bytes: &[u8]) -> Result<bool> {
    while !bytes.is_empty() {
        let (k, _, b) = field(&mut bytes)?;
        if k == 1 {
            return Ok(b == b"water");
        }
    }
    Ok(false)
}

pub fn decode(mut data: &[u8], ocean_only: bool) -> Result<Vec<Feature>> {
    let mut out = Vec::new();
    while !data.is_empty() {
        let (k, _, b) = field(&mut data)?;
        if k == 3 && (!ocean_only || water_layer(b)?) {
            layer(b, &mut out)?;
        }
    }
    if ocean_only {
        out.retain(|f| f.class == "ocean");
        return Ok(out);
    }
    out.sort_by_key(|f| match f.layer.as_str() {
        "landuse" | "landcover" | "park" => 0,
        "water" | "waterway" => 1,
        "building" => 3,
        _ => 2,
    });
    Ok(out)
}
