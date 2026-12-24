# 09 — Rencana Spike G0 (Rust/Bevy + Peta OSM)

**Produk**: INFO LOKER · **Versi**: 0.2 (draft) · **Tanggal**: 24 Des 2026
Dokumen terkait: [06 Tech Stack](06-Tech-Stack-Rust.md) · [05 Peta](05-Map-OSM-Pipeline.md) · [04 Implementation Plan](04-Implementation-Plan.md)

Tujuan: **membuktikan** (dengan pengukuran) bahwa Rust + Bevy + peta OSM ter-bake bisa memenuhi target performa & ukuran di web dan mobile, serta bahwa jembatan iklan/IAP layak. Hasilnya adalah keputusan **GO / GO-dengan-penyesuaian / PINDAH-STACK**.

Durasi: 4–6 minggu (solo+AI). Tidak ada fitur gameplay produksi di fase ini.

---

## 1. Pertanyaan yang Harus Dijawab

| ID | Pertanyaan | Metode ukur |
|----|-----------|-------------|
| Q1 | Berapa FPS karakter 3rd-person di blok kota OSM ter-bake pada desktop menengah, Android menengah (native), Android (browser/WebView WASM), iPhone (bila ada)? | FPS rata-rata & 1% terendah selama skenario jalan 5 menit |
| Q2 | Berapa ukuran bundel WASM & waktu muat sampai interaktif di 4G? | Ukuran terkompresi (brotli); waktu dari tab baru ke input pertama |
| Q3 | Apakah pipeline `osm-baker` menghasilkan pack P1 yang memenuhi anggaran (segitiga, draw call, ukuran chunk)? | Laporan `validate` |
| Q4 | Apakah anonimisasi lolos (nol nama nyata di artefak)? | Pemindai CI |
| Q5 | Apakah streaming chunk bebas *hitch* >50 ms? | Log frame time |
| Q6 | Apakah iklan *rewarded* + pembelian uji dapat dijalankan dari build Android Rust? | Demo tertulis |
| Q7 | Stabilitas: sesi 30 menit tanpa crash/context loss/kebocoran memori? | Uji tahan |
| Q8 | Seberapa berat Bevy API churn bagi AI-coding (jumlah kesalahan kompilasi akibat API salah per tiket)? | Catatan sesi |

## 2. Pekerjaan

| Minggu | Pekerjaan | Keluaran |
|--------|-----------|----------|
| 1 | Setup workspace, toolchain, CI dasar; kunci versi Bevy; scene Bevy: karakter placeholder + kamera orbit + 1.000 prop instancing; build desktop + WASM | Repo hidup, demo desktop & web |
| 2 | `osm-baker` v0: ekstrak AOI kecil (±1×1 km) dari ekstrak OSM, anonimisasi, jalan + bangunan low-poly, chunking; viewer di Bevy | Chunk pack P1-mini, laporan validate |
| 3 | Streaming chunk, LOD sederhana, collider & navigasi dasar; joystick virtual/ sentuh; ukur FPS desktop/web | Data Q1 (desktop/web), Q5 |
| 4 | Android native build (toolchain mobile Bevy); uji di ≥ 3 HP; pembungkus WebView sebagai pembanding | Data Q1 (mobile), Q7 |
| 5 | Spike iklan rewarded + IAP uji (Q6); ukuran WASM & optimasi (Q2) | Demo Q6, Q2 |
| 6 | Laporan G0, keputusan, perbarui ADR/docs; (opsional) bandingkan dengan prototipe TS + Babylon.js pada skenario sama | `docs/spike-report.md` |

## 3. Skenario Uji Baku

- Peta: pack P1-mini (±1×1 km), ±10.000 bangunan terparse → hanya yang dalam radius muat yang aktif.
- Skenario: karakter berjalan rute tetap 5 menit melintasi pasar, jalan raya, kampung padat; 30 NPC & 20 kendaraan placeholder.
- Perangkat: (1) PC menengah (GPU terintegrasi baru), (2) ≥ 3 Android menengah (RAM 4 GB kelas), (3) browser desktop Chrome/Firefox, (4) browser Android Chrome, (5) bila ada iPhone.
- Catat: model perangkat, OS, versi browser, resolusi, kualitas grafis.

## 4. Kriteria Keputusan

| Hasil | Kriteria | Tindakan |
|-------|----------|----------|
| **GO** | Q1: ≥ 60 FPS desktop, ≥ 30 FPS di ≥ 2 dari 3 Android; Q2: WASM ≤ batas yang dapat diterima (disepakati, ukuran awal diperkirakan ≤ 25–40 MB terkompresi [Target kasar]); Q3/Q4 lulus; Q6 layak (atau fallback WebView jelas) | Lanjut Fase 1 dengan stack Rust |
| **GO dengan penyesuaian** | Satu target gagal tetapi ada mitigasi jelas (mis. radius muat lebih kecil, WebView untuk mobile) | Catat penyesuaian, lanjut |
| **PINDAH-STACK** | Web < 25 FPS di perangkat target, atau jembatan iklan/IAP > estimasi 3 minggu tanpa jaminan, atau churn API membuat AI-coding tidak produktif | Kembali ke TS + Babylon.js (dokumen 03 §J) dengan pelajaran spike |

## 5. Templat Laporan (`docs/spike-report.md`)

```
# Spike G0 — Laporan
Tanggal, versi Bevy, versi Rust, commit
## Hasil per pertanyaan (Q1–Q8): angka mentah + grafik + kesimpulan
## Perangkat uji (tabel)
## Ukuran artefak (WASM, APK, chunk)
## Masalah & solusi sementara
## Keputusan: GO / GO-penyesuaian / PINDAH-STACK  + alasan
## Perubahan ADR & anggaran yang diusulkan
```

## 6. Yang Perlu Anda Siapkan (blocking)

- Instal toolchain (Rust, target WASM) dan, untuk Android, SDK/NDK (AI bisa memandu).
- Sediakan ≥ 3 HP Android menengah (aktifkan mode developer/USB debugging).
- Putuskan lokasi penyimpanan ekstrak OSM (disk lokal).
- Buat repo GitHub (private) dan beri tahu saya untuk melakukan push.
- (Opsional) akun developer Google Play (biaya pendaftaran sekali) untuk uji iklan/IAP internal — jangan bagikan kredensial ke chat.
