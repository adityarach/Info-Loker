use super::{
    mvt::{self, Feature},
    *,
};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::{Mutex, OnceLock},
};

pub fn places() -> Vec<(&'static str, &'static str, DVec2)> {
    include_str!("../../assets/indonesia/places.tsv")
        .lines()
        .map(|line| {
            let a: Vec<_> = line.split('\t').collect();
            (
                a[1],
                a[2],
                project(a[3].parse().unwrap(), a[4].parse().unwrap()),
            )
        })
        .collect()
}

pub fn inside(p: DVec2) -> bool {
    // Pre-bin edges by latitude. Even-odd filling preserves inner rings (Oecusse).
    type Edge = (DVec2, DVec2);
    static BINS: OnceLock<Vec<Vec<Edge>>> = OnceLock::new();
    let bins = BINS.get_or_init(|| {
        let mut bins = vec![vec![]; 2048];
        for line in include_str!("../../assets/indonesia/border.tsv").lines() {
            let points: Vec<_> = line
                .split_whitespace()
                .map(|pair| {
                    let (x, y) = pair.split_once(',').unwrap();
                    project(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect();
            for e in points.windows(2) {
                let (a, b) = (e[0], e[1]);
                for bin in &mut bins[band(a.y.min(b.y))..=band(a.y.max(b.y))] {
                    bin.push((a, b))
                }
            }
        }
        bins
    });
    fn band(y: f64) -> usize {
        ((y / 4. - 61. * 256.) as usize).min(2047)
    }
    bins[band(p.y)].iter().fold(false, |odd, &(a, b)| {
        odd ^ ((a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x)
    })
}

fn root() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| PathBuf::from(crate::resolve_assets_dir()).join("indonesia"))
        .clone()
}

fn cache() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("InfoLoker")
        .join("osm-v1")
}

fn fetch(url: &str) -> Option<Vec<u8>> {
    if std::env::var_os("INFO_LOKER_OFFLINE").is_some() {
        return None;
    }
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c =
            Command::new(PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/curl.exe"));
        c.creation_flags(0x08000000);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("curl");
    let result = cmd
        .args([
            "-q",
            "--fail",
            "--silent",
            "--compressed",
            "--max-time",
            "14",
            "--max-filesize",
            "8388608",
            "--user-agent",
            "InfoLoker/1.0",
            url,
        ])
        .output()
        .ok()?;
    (result.status.success() && result.stdout.len() <= 8_388_608).then_some(result.stdout)
}

fn vector_url(x: i32, y: i32) -> Option<String> {
    static VERSION: Mutex<Option<String>> = Mutex::new(None);
    let mut version = VERSION.lock().ok()?;
    if version.is_none() {
        let bytes = fetch("https://tiles.openfreemap.org/planet")?;
        let json: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        let v = json["tiles"][0]
            .as_str()?
            .strip_prefix("https://tiles.openfreemap.org/planet/")?
            .strip_suffix("/{z}/{x}/{y}.pbf")?;
        if !v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        *version = Some(v.to_owned());
    }
    Some(format!(
        "https://tiles.openfreemap.org/planet/{}/14/{x}/{y}.pbf",
        version.as_ref()?
    ))
}

fn read<T>(
    name: String,
    url: impl FnOnce() -> Option<String>,
    decode: impl Fn(&[u8]) -> Option<T>,
) -> Option<T> {
    let path = cache().join(&name);
    for p in [root().join(name), path.clone()] {
        if let Ok(bytes) = fs::read(p)
            && let Some(v) = decode(&bytes)
        {
            return Some(v);
        }
    }
    let bytes = fetch(&url()?)?;
    let val = decode(&bytes)?;
    if fs::create_dir_all(cache()).is_ok() {
        // Limit user cache to 512 MiB. Evict least recently written first.
        static LOCK: Mutex<()> = Mutex::new(());
        if let Ok(_guard) = LOCK.lock() {
            if let Ok(entries) = fs::read_dir(cache()) {
                let mut files: Vec<_> = entries
                    .flatten()
                    .filter_map(|e| {
                        let m = e.metadata().ok()?;
                        if !m.is_file() || !matches!(e.path().extension()?.to_str()?, "png" | "mvt")
                        {
                            return None;
                        }
                        Some((m.modified().ok()?, m.len(), e.path()))
                    })
                    .collect();
                let mut len = files.iter().map(|e| e.1).sum::<u64>() + bytes.len() as u64;
                if len > 512 * 1024 * 1024 {
                    files.sort();
                    for (_, size, file) in files {
                        if len <= 480 * 1024 * 1024 {
                            break;
                        }
                        if fs::remove_file(file).is_ok() {
                            len -= size
                        }
                    }
                }
            }
            let _ = fs::write(path, bytes);
        }
    }
    Some(val)
}

pub struct Tile {
    pub features: Vec<Feature>,
    pub relief: Vec<f32>,
    pub detailed: bool,
    pub indexed: bool,
    pub precise: bool,
}
fn decode_dem(bytes: &[u8]) -> Option<image::RgbImage> {
    let img = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    if img.into_dimensions().ok()? != (256, 256) {
        return None;
    }
    Some(image::load_from_memory(bytes).ok()?.into_rgb8())
}

fn coarse_height(low: &image::ImageBuffer<image::Luma<u16>, Vec<u16>>, px: f32, py: f32) -> f32 {
    let at = |x: u32, y: u32| {
        low.get_pixel_checked(x, y)
            .map_or(0., |p| (p[0] as f32 - 12000.).max(0.))
    };
    let (x, y) = (px as u32, py as u32);
    let row = |j| at(x, j) * (1. - px.fract()) + at(x + 1, j) * px.fract();
    row(y) * (1. - py.fract()) + row(y + 1) * py.fract()
}

impl Tile {
    #[cfg(test)]
    pub fn load(key: IVec2) -> Self {
        Self::load_for(key, false)
    }
    pub fn load_for(key: IVec2, indexed: bool) -> Self {
        let (x, y) = (key.x, key.y);
        let features = read(
            format!("14-{x}-{y}.mvt"),
            || if indexed { None } else { vector_url(x, y) },
            |bytes| {
                let mut list = mvt::decode(bytes).ok()?;
                // A coastline way alone cannot tell which side of a whole tile
                // is ocean. Keep only the cached ocean mask, never duplicate ways.
                if indexed {
                    list.retain(|f| f.layer == "water" && f.class == "ocean");
                }
                Some(list)
            },
        );
        let (a, b) = (x / 4, y / 4);
        let dem = read(
            format!("12-{a}-{b}.png"),
            || {
                Some(format!(
                    "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/12/{a}/{b}.png"
                ))
            },
            decode_dem,
        );
        // The sample at u/v = 256 is the first pixel of the adjacent DEM.
        // Consult packaged and cached neighbours without starting extra network requests.
        let edge = |dx, dy| read(format!("12-{}-{}.png", a + dx, b + dy), || None, decode_dem);
        let east = if x % 4 == 3 { edge(1, 0) } else { None };
        let south = if y % 4 == 3 { edge(0, 1) } else { None };
        let corner = if x % 4 == 3 && y % 4 == 3 {
            edge(1, 1)
        } else {
            None
        };
        let mut relief = vec![];
        for j in 0..=64 {
            for i in 0..=64 {
                let (u, v) = ((x % 4 * 64 + i) as u32, (y % 4 * 64 + j) as u32);
                // The terrain grid and overlays share the same interpolator.
                let h = if let Some(ref d) = dem {
                    let adjacent = match (u == 256, v == 256) {
                        (true, true) => corner.as_ref(),
                        (true, false) => east.as_ref(),
                        (false, true) => south.as_ref(),
                        _ => None,
                    };
                    let [r, g, b] = if let Some(n) = adjacent {
                        n.get_pixel(u % 256, v % 256).0
                    } else {
                        d.get_pixel(u.min(255), v.min(255)).0
                    };
                    (r as f32 * 256. + g as f32 - 32768. + b as f32 / 256.).max(0.)
                } else {
                    static LOW: OnceLock<image::ImageBuffer<image::Luma<u16>, Vec<u16>>> =
                        OnceLock::new();
                    let low = LOW.get_or_init(|| {
                        image::open(root().join("relief.png"))
                            .map(|i| i.into_luma16())
                            .unwrap_or_default()
                    });
                    // Adjacent samples on the national raster are ~1.2 km apart.
                    // Interpolate instead of rendering plateaus with a one-vertex cliff.
                    let px = (x - 97 * 128) as f32 * 2. + i as f32 / 32.;
                    let py = (y - 61 * 128) as f32 * 2. + j as f32 / 32.;
                    coarse_height(low, px, py)
                };
                relief.push(h)
            }
        }
        Self {
            indexed,
            detailed: indexed || features.is_some(),
            features: features.unwrap_or_default(),
            relief,
            precise: dem.is_some(),
        }
    }

    pub fn height(&self, p: Vec2) -> f32 {
        let uv = (p * 64. / TILE).clamp(Vec2::ZERO, Vec2::splat(63.99999));
        let idx = uv.y as usize * 65 + uv.x as usize;
        let h = &self.relief[idx..];
        let (x, y) = (uv.x.fract(), uv.y.fract());
        // The terrain faces share their northwest to southeast diagonal.
        if x >= y {
            h[0] * (1. - x) + h[1] * (x - y) + h[66] * y
        } else {
            h[0] * (1. - y) + h[65] * (y - x) + h[66] * x
        }
    }
}
