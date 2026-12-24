# Catatan Versi Bevy — INFO LOKER

Dokumen wajib sesuai [06-Tech-Stack-Rust.md](06-Tech-Stack-Rust.md) §8.

- **Versi terkunci**: `bevy = "0.20.1"` (crate spike terpisah di `crates/il_spike_bevy/`)
- **Toolchain terverifikasi**: `rustc 1.100.1` (`x86_64-pc-windows-gnu`), edisi Rust `2024`
- **Catatan API Bevy 0.20.1 yang terverifikasi lewat kompiler**:
  - `DirectionalLight`: field bayangan adalah **`shadow_maps_enabled`** (bukan `shadows_enabled`).
  - `GlobalAmbientLight` (resource) digunakan sebagai pengganti resource `AmbientLight`.
  - `MessageReader<MouseMotion>` (`bevy::input::mouse::MouseMotion`) untuk membaca delta gerak mouse (bukan `EventReader`).
  - `Mesh3d`, `MeshMaterial3d`, `Camera3d::default()`, `WindowPlugin` dengan `resolution: (1280, 720).into()` dan `focused: true`.
  - `FrameTimeDiagnosticsPlugin` (`bevy::diagnostic::FrameTimeDiagnosticsPlugin`) + `DiagnosticsStore` untuk HUD FPS.
- **Catatan environment (terverifikasi 25 Des 2026)**:
  - WinLibs MinGW-w64 (`BrechtSanders.WinLibs.POSIX.UCRT` `16.2.0-14.0.0-r3`) sudah terpasang via `winget` sehingga `dlltool.exe`/`gcc`/`ar`/`strip` tersedia untuk `x86_64-pc-windows-gnu`.
  - **`osm-baker --features pbf`** (`osmpbf 0.3.8`) lolos `cargo check` bersih.
  - **`apps/info_loker`** (`info_loker.exe`) **berhasil di-build, di-link, dan dijalankan** pada Windows 11 Pro (Intel Arc Graphics, backend **Vulkan**, GPU clustering & GPU preprocessing aktif, keluar bersih saat jendela ditutup).
  - **Jebakan penting Windows GNU**: binary debug unstripped Bevy 0.20.1 membengkak hingga **2.238 MB** dan ditolak loader PE Windows (`%1 is not a valid Win32 application`). Setelah di-strip menjadi **122,9 MB**, aplikasi berjalan normal. Solusi permanen: `debug = false` dan `strip = "symbols"` di `[profile.dev]` & `[profile.release]`.
  - **`apps/info_loker` v0.3**: fitur `wav` (`hound 3.5.1`) wajib diaktifkan pada `bevy` di `Cargo.toml` bila memutar WAV via `AudioPlayer`. Tanpa `features = ["wav"]`, Bevy default hanya menyertakan `lewton` (OGG Vorbis) dan **panic `UnrecognizedFormat`** saat SFX diputar (menyebabkan game langsung tertutup saat memilih menu).
  - Tombol UI klik mouse di Bevy 0.20.1 memakai `bevy::ui_widgets::{Button, Activate, observe}` (`observe(|_ev: On<Activate>, ...| ...)`).
  - Target `wasm32-unknown-unknown`, `wasm-bindgen`, `trunk`, dan Android SDK/NDK belum terpasang (diperlukan untuk build web/mobile G0).
