# 06 — Tech Stack Rust (Pengganti Blueprint §J.1)

**Produk**: INFO LOKER · **Versi**: 0.2 (draft) · **Tanggal**: 24 Des 2026
Dokumen ini **menggantikan** keputusan stack di [Blueprint §J](03-Blueprint.md) (TypeScript + Babylon.js) berdasarkan keputusan Anda: **Rust** demi performa & ringan, **seluruh pembangunan ditulis oleh AI** (lihat [07](07-AI-Development-Playbook.md)). Alur validasi tetap lewat [Spike G0](09-Spike-Plan-G0.md).

> Status klaim: hasil riset web (status Bevy per pencarian: rilis 0.18 Januari 2026 dan 0.19 Juni 2026, belum 1.0) ditandai **[perlu verifikasi]**. Versi pasti dikunci di Sprint 1 dengan memeriksa bevy.org / crates.io / docs.rs.

---

## 1. Keputusan

| ADR | Keputusan | Alasan | Catatan risiko |
|-----|-----------|--------|----------------|
| R-1 | **Bahasa**: Rust (edisi terbaru stabil) | Performa, tanpa GC, satu bahasa untuk game + tools + pipeline peta; kompiler ketat membantu kualitas kode tulisan AI | Waktu kompilasi; kurva belajar bila Anda perlu membaca/men-debug |
| R-2 | **Engine**: **Bevy** (versi dikunci per rilis) | Rust-native, ECS, target web (WASM), desktop, mobile, WebGPU via `wgpu` | **Belum 1.0**, API render/UI/scene berubah tiap rilis minor; tanpa editor visual resmi **[perlu verifikasi]** |
| R-3 | **Core simulasi terpisah dari Bevy** (`il_core`) | Deterministik, bisa diuji tanpa GPU, dipakai simulator keseimbangan; meminimalkan dampak perubahan API Bevy | — |
| R-4 | **Desktop**: aplikasi Bevy native (tanpa Tauri/Electron) | Lebih ringan; satu binary | Integrasi Steamworks perlu crate/jembatan (riset di Fase 5) |
| R-5 | **Web**: Bevy → WASM (`wasm32-unknown-unknown`), render **WebGL2 baseline**, WebGPU progresif | Jangkauan terluas; WebGPU belum bisa dianggap ada di semua perangkat | Ukuran WASM besar, batas cahaya WebGL2, tanpa multithread default **[perlu verifikasi]** |
| R-6 | **Mobile**: Bevy native Android/iOS; **fallback**: build WASM yang sama di dalam WebView (Capacitor) | Jalur cepat bila jembatan native sulit | Android disebut "berfungsi tapi ada keanehan per perangkat"; **iklan & IAP butuh SDK native** (Kotlin/Java, Swift/ObjC) → perlu jembatan (JNI/FFI) |
| R-7 | **UI**: UI in-engine Bevy (pilihan crate final di Sprint 1, mis. `bevy_ui`; `bevy_egui` hanya untuk alat dev) | Satu basis kode lintas platform | Lokalisasi, teks panjang, aksesibilitas lebih berat daripada HTML; ada cadangan: overlay HTML hanya di web |
| R-8 | **Konten**: data (RON/JSON/TOML) + `serde` + validator di `xtask content-lint` | Writer/AI menambah konten tanpa mengubah kode | — |
| R-9 | **Audio**: audio bawaan Bevy atau crate komunitas (diputuskan di G0 sesuai versi) | Adaptif per lapisan | Kompatibilitas WASM/mobile diuji |
| R-10 | **Save**: format berversi (`serde` + `postcard`/RON/JSON, dipilih di G0), migrasi; web: IndexedDB/`localStorage` via JS glue; native: file | Offline-first | — |
| R-11 | **Backend minimal**: tidak ada di MVP. Nanti: serverless untuk cloud save/validasi IAP/statistik (bahasa & vendor dipilih Fase 4–6; Rust bila memungkinkan) | Biaya ops ≈ 0 awal | Validasi pembelian wajib server-side |
| R-12 | **Pipeline peta**: `tools/osm-baker` (Rust CLI) — lihat [05](05-Map-OSM-Pipeline.md) | Satu bahasa | — |

### Mengapa tidak otomatis "lebih ringan"
"Enteng" perlu diukur, bukan diasumsikan: Rust cepat di CPU, tetapi **bundel WASM Bevy bisa besar** dan render web tetap dibatasi WebGL2. Mitigasi: `opt-level`/LTO/`wasm-opt`, kompresi brotli, pemuatan aset streaming, fitur Bevy dimatikan yang tak dipakai, anggaran per fitur. Target di PRD NFR-03 (muat awal ≤ 20 MB) **mungkin perlu dilonggarkan** menjadi demo web dengan layar muat; diputuskan setelah ukuran WASM nyata diukur di Spike G0.

## 2. Struktur Workspace (usulan)

```
info-loker/
├─ Cargo.toml                 # workspace
├─ crates/
│  ├─ il_core/                # sim headless: stat, karier, event, ekonomi, loker, save, RNG ber-seed
│  ├─ il_content/             # tipe data konten + validator + loader
│  ├─ il_world/               # streaming chunk peta, navigasi, spawn POI/NPC
│  ├─ il_game/                # aplikasi Bevy: plugin gameplay, kamera, controller, minigame
│  ├─ il_ui/                  # HUD/menu/HP in-game
│  ├─ il_audio/               # musik adaptif, ambient
│  └─ il_platform/            # trait: Storage, Purchases, Ads, Achievements + impl per platform
├─ tools/
│  ├─ osm-baker/              # CLI pipeline peta
│  ├─ balance-sim/            # Monte-Carlo ribuan run (memakai il_core)
│  └─ xtask/                  # content-lint, build web, paket
├─ content/                   # data karier, event, loker, bahasa
├─ packs/                     # konfigurasi Region Pack (bukan data mentah OSM)
├─ web/                       # index.html, JS glue (storage, pembayaran, iklan web), service worker
├─ mobile/                    # proyek Android/iOS pembungkus + jembatan iklan/IAP
└─ docs/
```

Aturan: `il_core` dan `il_content` **tidak boleh** bergantung pada Bevy (memudahkan uji & migrasi versi Bevy).

## 3. Target Build

| Platform | Target | Alat build (**[verifikasi saat Sprint 1]**) | Distribusi |
|----------|--------|----------------------------------------------|-----------|
| Web | `wasm32-unknown-unknown` | `wasm-bindgen` + bundler (mis. Trunk) | Hosting statis/CDN, itch.io |
| Windows | `x86_64-pc-windows-msvc` | `cargo build --release` | Steam, itch.io |
| macOS/Linux | native | cargo | Menyusul |
| Android | `aarch64-linux-android` (+ `armv7` bila perlu) | Toolchain mobile Bevy (mis. `cargo-apk`/`xbuild`/`cargo-mobile2` — pilihan diverifikasi) | Google Play |
| iOS | `aarch64-apple-ios` | Xcode + proyek pembungkus (butuh Mac) | App Store |

## 4. Integrasi Monetisasi Mobile (risiko tertinggi)

Keputusan: **gratis, iklan *rewarded* opsional (tanpa popup), pembelian item**.
- SDK iklan & billing toko umumnya berupa SDK native → perlu **lapisan jembatan** di `il_platform` (trait `Ads`, `Purchases`) dengan implementasi Android (JNI/Kotlin) dan iOS (Swift via FFI).
- Validasi pembelian di server; item bersifat kosmetik/kemudahan non-pay-to-win; tidak ada loot box.
- **Spike khusus** (G0-M): tampilkan satu iklan rewarded uji + satu pembelian uji dari app Rust di Android. Jika biaya/risiko terlalu tinggi → aktifkan fallback R-6 (WASM dalam WebView + plugin Capacitor untuk iklan/IAP).

## 5. Anggaran Performa & Ukuran [Target]

Sama dengan Blueprint §J.6 dan dokumen 05 §6, ditambah:
- Ukuran WASM terkompresi: **diukur di G0**, dengan batas keras yang ditetapkan sesudahnya.
- Waktu muat web sampai menu: ≤ 8 dtk di 4G umum (dilonggarkan dari 5 dtk bila WASM besar) [Target].
- Memori puncak mobile ≤ 1,2 GB; web ≤ 800 MB [Target].

## 6. Pengujian & CI

- `cargo fmt`, `cargo clippy -D warnings`, `cargo test` (tanpa GPU untuk `il_core`).
- `xtask content-lint`: skema, referensi silang, kunci bahasa.
- `balance-sim` terjadwal; gagal bila distribusi ending di luar toleransi (Blueprint §C.7).
- Smoke test web (browser headless) memuat build WASM; benchmark FPS terotomatisasi di perangkat uji (manual untuk mobile).
- Matriks CI: Linux (tes), Windows (build), WASM (build + ukuran), Android (build berkala).
- Lockfile `Cargo.lock` di-commit; `cargo audit`/`cargo deny` berkala (**[verifikasi alat saat setup]**).

## 7. Perbandingan dengan Stack Awal (untuk transparansi)

| Aspek | TS + Babylon.js (rencana awal) | Rust + Bevy (kini) |
|-------|-------------------------------|--------------------|
| Iterasi harian | Cepat (hot reload) | Lebih lambat (kompilasi) |
| Stabilitas API | Relatif stabil | Berubah tiap rilis minor |
| Editor/alat | Inspector Babylon, ekosistem web | Minim editor resmi |
| Web | Native, bundel kecil | WASM besar, batas WebGL2 |
| Desktop | Perlu pembungkus | Native langsung |
| Mobile + iklan/IAP | Plugin Capacitor umum | Jembatan native manual |
| Performa CPU & memori | Baik | Sangat baik |
| Satu bahasa untuk tools peta | Tidak | Ya |
| Kecocokan AI-coding | Data pelatihan melimpah | Kompiler ketat membantu, tetapi API Bevy yang berubah memicu halusinasi → wajib verifikasi docs.rs per versi |

**Pintu keluar** (kriteria di G0): bila FPS web/mobile atau ukuran WASM gagal, atau jembatan iklan/IAP terlalu mahal, kembali ke TS + Babylon.js; `il_core` dapat dipertahankan sebagai crate WASM atau diporting.

## 8. Aturan Teknis Khusus Rust/Bevy

1. Kunci versi Bevy + semua crate terkait di `Cargo.lock`; catat di `docs/bevy-version-notes.md` perubahan API yang dipakai.
2. Sebelum memakai API Bevy/crate pihak ketiga: cek **docs.rs untuk versi terkunci** (aturan `no-invented-code`).
3. Satu plugin Bevy per fitur; sistem kecil; hindari `unsafe` kecuali dijustifikasi & ditinjau.
4. Tidak ada `unwrap()` pada jalur produksi; kesalahan dikembalikan sebagai `Result` dan ditampilkan sopan.
5. Profil: `release` dengan LTO; profil `web-release` kecil (`opt-level = "s"/"z"` dievaluasi).
6. Perubahan versi Bevy dilakukan di cabang khusus, satu rilis minor sekali, hanya di antara milestone — bukan di tengah fase.
