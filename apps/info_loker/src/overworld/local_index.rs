//! Optional local layer. Open and query on an I/O worker, including cache eviction.
//! Geometry still comes from MVT until the local mesh conversion stage.
use bevy::tasks::{IoTaskPool, Task, block_on, poll_once};
use osm_baker::partition::{Cell, Index, RADIUS, Summary, Window};
use std::{io, path::PathBuf};

fn locate() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("INFO_LOKER_INDEX") {
        return Some(path.into());
    }
    let root = PathBuf::from(crate::resolve_assets_dir());
    root.ancestors()
        .map(|a| a.join("data/indonesia-z17"))
        .find(|p| p.join("manifest.json").is_file())
}

struct Loaded {
    center: Cell,
    window: Window,
    stats: Summary,
}
#[derive(Default)]
pub(super) struct LocalIndex {
    pending: Option<Task<io::Result<Option<Loaded>>>>,
    loaded: Option<Loaded>,
    unavailable: bool,
    disabled: bool,
    pub line: String,
}

impl LocalIndex {
    pub fn update(&mut self, center: Cell, toggle: bool) {
        if toggle {
            let disabled = !self.disabled;
            *self = Self {
                disabled,
                ..Self::default()
            };
        }
        if self.disabled || self.unavailable {
            return;
        }
        if let Some(task) = &mut self.pending {
            if let Some(result) = block_on(poll_once(task)) {
                self.pending = None;
                match result {
                    Ok(Some(loaded)) => {
                        let s = &loaded.stats;
                        self.line = format!(
                            "Indeks lokal   /   {} objek   •   {} bangunan   •   {} ruas jalan   •   {} titik bertag     [I] sembunyikan\n",
                            s.features, s.buildings, s.roads, s.points
                        );
                        self.loaded = Some(loaded);
                    }
                    Ok(None) => {
                        self.unavailable = true;
                        self.line.clear();
                        return;
                    }
                    Err(err) => {
                        bevy::log::warn!("Indeks lokal tidak tersedia: {err}");
                        self.unavailable = true;
                        self.line = "Indeks lokal gagal dibaca. Peta standar tetap aktif.\n".into();
                        return;
                    }
                }
            } else {
                return;
            }
        }
        if let Some(loaded) = &self.loaded
            && loaded.center == center
        {
            return;
        }
        let previous = self.loaded.take();
        self.line = "Membaca indeks lokal ...\n".into();
        self.pending = Some(IoTaskPool::get().spawn(async move {
            let mut window = match previous {
                Some(old) => old.window,
                None => {
                    let Some(path) = locate() else {
                        return Ok(None);
                    };
                    Window::new(Index::open(&path)?)
                }
            };
            let stats = window.update(center, RADIUS)?;
            Ok(Some(Loaded {
                center,
                window,
                stats,
            }))
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a local data/indonesia-z17 pack"]
    fn cpu_stream_rejects_stale_position() {
        IoTaskPool::get_or_init(bevy::tasks::TaskPool::new);
        let mut local = LocalIndex::default();
        let jakarta = Cell::at(106.827168, -6.1754049).unwrap();
        let ambon = Cell::at(128.178785, -3.6959434).unwrap();
        local.update(jakarta, false);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while local.loaded.is_none() {
            local.update(ambon, false);
            assert!(!local.unavailable && std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let done = local.loaded.as_ref().unwrap();
        assert_eq!(done.center, ambon);
        assert_eq!(done.stats.cells, 49);
        assert!(done.stats.roads > 0);
        local.update(ambon, true);
        assert!(local.loaded.is_none() && local.pending.is_none() && local.line.is_empty());
    }
}
