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
  - `cargo check` & `cargo clippy` berhasil di `x86_64-pc-windows-gnu` (semua crate Bevy 0.20.1 lolos typecheck).
  - **`cargo build` (linking) GAGAL** karena **`dlltool.exe` tidak ditemukan** pada `x86_64-pc-windows-gnu` (dipanggil oleh `getrandom`, `windows-result`, `windows-strings`, `windows-sys`).
  - **Solusi untuk menjalankan binary Bevy lokal** (pilih salah satu, belum dipasang otomatis):
    1. Pasang **Visual Studio Build Tools (C++ workload)** lalu `rustup default stable-msvc` (paling direkomendasikan untuk Windows + Bevy).
    2. Atau pasang **MinGW-w64 / WinLibs** (`dlltool.exe` masuk ke `PATH`) jika tetap ingin toolchain GNU.
  - Target `wasm32-unknown-unknown`, `wasm-bindgen`, `trunk`, dan Android SDK/NDK belum terpasang (diperlukan untuk build web/mobile G0).
