# 04 — Implementation Plan

**Produk**: INFO LOKER · **Versi**: 0.1 (draft) · **Tanggal**: 24 Des 2026
Dokumen terkait: [BRD](01-BRD.md) · [PRD](02-PRD.md) · [Blueprint](03-Blueprint.md)

> Semua durasi adalah **estimasi perencanaan** berdasarkan asumsi tim A1 (README): 1 programmer utama, 1 artis 3D, 1 komposer/sound (part-time), 1 writer/desainer, + AI assist. Bila tim berbeda, skala ulang. Setiap fase berakhir dengan **gate** — jika tidak lolos, berhenti & revisi, jangan lanjut.

---

## Prioritas aktif · 28 Desember 2026

Untuk Jelajah Indonesia, ikuti [rencana visual desktop tahap 7.1](10-Realisme-Overworld.md). Nomor tahap ini mengikuti perkembangan Overworld F10 dan terpisah dari penomoran fase produk di bawah. Dahulukan desktop Windows. Jadwal web dan mobile di bagian lama tetap tersimpan sebagai riwayat perencanaan.

Kerjakan satu langkah pada satu waktu. Catat [progres, bukti dan kekurangan](10-Realisme-Overworld.md#catatan-progres) setelah setiap sesi. Hasil tes teknis, kesesuaian visual dan kelancaran dilaporkan terpisah.

## 0. Catatan: Mode Solo (keputusan terkunci)

Pembuat tunggal berarti **aset 3D, kode, desain, dan musik** semuanya antre di satu orang. Penyesuaian wajib:

1. **Cakupan dipangkas dulu, diperluas kemudian**: Vertical Slice → Beta Web dengan **2 jalur** (Transportasi–Tambang + Dagang), baru tambah jalur lain sebagai update gratis/DLC.
2. **Aset**: kit modular kecil, palet warna terbatas, 1 rig karakter, kendaraan arcade sederhana; manfaatkan aset berlisensi jelas dan generatif AI (blockout/prototipe; status lisensi dicek).
3. **Audio**: beli/komisi paket musik per daerah; jangan komposisi sendiri bila bukan keahlian.
4. **Minigame**: satu mekanik dasar dipakai ulang dengan variasi (mis. "antar-tepat-waktu" untuk angkot/ambulans/truk).
5. **Jadwal realistis solo**: ±24–30 bulan sampai mobile (Fase 0–6 di bawah dikali ~1,8–2,2). Jangan mulai Fase berikutnya sebelum gate lolos.
6. **Mobile gratis + iklan rewarded + item** dijadwalkan terakhir (Fase 6) dan hanya jika G2/G3 menunjukkan retensi cukup.

## 0b. Addendum v0.2 — Rust + Bevy, Peta OSM, Pengembangan oleh AI

Perubahan yang berlaku atas seluruh fase di bawah:

| Area | Perubahan |
|------|-----------|
| Stack | TS + Babylon.js/Tauri/Capacitor di dokumen ini → baca sebagai **cadangan**; stack utama Rust + Bevy ([06](06-Tech-Stack-Rust.md)) |
| Fase 0 | Diganti oleh **Spike G0** ([09](09-Spike-Plan-G0.md)): 4–6 minggu; menguji Bevy (web/Android), pipeline `osm-baker` mini, jembatan iklan/IAP |
| Fase 1 | Tambah epik: **E1-11** `il_platform` (trait Storage/Ads/Purchases), **E1-12** `osm-baker` v1 untuk Pack P1 (extract→anonymize→bake→validate), **E1-13** streaming chunk di `il_world` |
| Fase 2 | Dunia 3D distrik 1 (E2-1) kini = **Pack P1** hasil pipeline OSM, bukan kit modular manual; tambah prop khas (papan INFO LOKER, warung, angkot) |
| Fase 3 | Pack P2 (pelabuhan/industri) & P3 (tambang; hibrida prosedural); Pack P4 (sawah) menyusul |
| Fase 5 | Desktop = build native Bevy (tidak ada Tauri); integrasi Steamworks diriset di fase ini |
| Fase 6 | Mobile native Bevy + jembatan iklan *rewarded* & IAP; fallback WASM-di-WebView; iOS butuh Mac |
| Pipeline kerja | Seluruh tiket mengikuti [07 — Playbook AI](07-AI-Development-Playbook.md) |
| Kepatuhan | Daftar periksa [08](08-Legal-Compliance-Satire.md) menjadi syarat tiap gate rilis |

**Jadwal**: pipeline peta menambah ±6–8 minggu usaha (time-box MVP pipeline P1) pada Fase 1–2. Penulisan oleh AI mempercepat pengetikan kode, tetapi **tidak** menghapus waktu uji perangkat, penyetelan keseimbangan, produksi aset/musik, dan keputusan manusia — estimasi total solo tetap ±24–30 bulan sebagai asumsi awal, dikoreksi setelah G0.

## 1. Ringkasan Jadwal (versi tim kecil — kalikan ±2 untuk solo)

| Fase | Nama | Durasi | Kumulatif | Gate |
|------|------|--------|-----------|------|
| 0 | Pra-produksi & Spike Teknis | 4 mgg | mgg 4 | **G0** |
| 1 | Fondasi: Core Sim + Tooling | 6 mgg | mgg 10 | G0.5 |
| 2 | **Vertical Slice** (web) | 8 mgg | mgg 18 | **G1** |
| 3 | Alpha Konten | 12 mgg | mgg 30 | G1.5 |
| 4 | **Beta Web** (rilis publik demo/penuh) | 8 mgg | mgg 38 | **G2** |
| 5 | **Desktop** + Steam | 6 mgg | mgg 44 | G-D / rilis v1.0 |
| 6 | **Mobile** (Android → iOS) | 10 mgg | mgg 54 | **G3**/G4 |
| 7 | Live-ops & Ekspansi | berkelanjutan | — | — |

Total sampai mobile ≈ **54 minggu (±13 bulan)** + buffer 15–20% → **±14–15 bulan** [Asumsi].

```mermaid
flowchart LR
    F0[F0 Spike 4m] --> G0{G0}
    G0 --> F1[F1 Fondasi 6m]
    F1 --> F2[F2 Vertical Slice 8m]
    F2 --> G1{G1 Playtest}
    G1 --> F3[F3 Alpha Konten 12m]
    F3 --> F4[F4 Beta Web 8m]
    F4 --> G2{G2 Minat nyata?}
    G2 --> F5[F5 Desktop 6m]
    F5 --> F6[F6 Mobile 10m]
    F6 --> F7[F7 Live-ops]
```

## 2. Tim & Peran

| Peran | Tanggung jawab | Keterlibatan |
|-------|----------------|--------------|
| Product owner / Creative director | Visi, prioritas, keputusan | Penuh |
| Programmer utama | `game-core`, engine-3d, build multi-platform | Penuh |
| Artis 3D / environment | Aset low-poly, karakter modular, animasi dasar | Penuh (Fase 2+) |
| Writer / game designer | Event, dialog, loker, graf karier, balancing | Penuh/separuh |
| Komposer & sound designer | Musik adaptif, ambient, SFX | Part-time (kontrak per paket lagu) |
| UI/UX (bisa dirangkap) | HUD, HP in-game, tipografi | Part-time |
| QA / playtest | Uji manual, komunitas | Part-time (Fase 4+) |
| Konsultan budaya & legal | Sensitivity read; IGRS/PSE/UU PDP | Per kebutuhan |

## 3. Fase Rinci

### FASE 0 — Pra-produksi & Spike Teknis (4 minggu)

**Tujuan**: memastikan konsep, gaya visual, dan stack teknis layak sebelum investasi besar.

| ID | Tugas | Output | Selesai bila |
|----|-------|--------|--------------|
| P0-1 | Finalisasi nama, tone, pilar (README + Blueprint §A) | Dokumen disetujui | Pemilik produk tanda tangan |
| P0-2 | **Spike teknis 3D**: karakter 3rd-person berjalan di blok kota 100 m² dengan kamera orbit, 50–100 objek, instancing, joystick virtual | Demo web | FPS terukur di desktop + ≥ 3 Android menengah + 1 iPhone (bila ada) |
| P0-3 | Spike **wrapper**: bundle demo dalam Tauri (Windows) & Capacitor (Android) | APK/EXE uji | WebGL stabil ≥ 30 menit tanpa context loss |
| P0-4 | **Uji gaya visual**: 1 adegan (terminal+pasar) siang & malam, 1 karakter modular | Gambar/video | Disetujui |
| P0-5 | Riset kompetitor harga & survei kecil (≈100 responden) soal minat konsep | Laporan | Insight tercatat |
| P0-6 | Kerangka legal: cek nama/merek judul, rencana IGRS/PSE, pedoman konten | Checklist | Konsultan ditunjuk |
| P0-7 | Buat repo (GitHub), CI dasar, monorepo skeleton, lisensi aset | Repo hidup | CI hijau |
| P0-8 | Susun prototipe kertas: 1 run Jalur Transportasi dengan kartu (uji "seru?") | Catatan playtest | ≥ 5 orang main |

**Gate G0**: ≥ 30 FPS di Android menengah (browser & WebView), ≥ 60 FPS desktop; gaya visual disetujui; prototipe kertas seru. **Jika gagal** → evaluasi alternatif: kurangi kompleksitas (2.5D), Three.js, atau Godot (ADR Blueprint §J.1).

### FASE 1 — Fondasi: Core Sim + Tooling (6 minggu)

| ID | Epik | Rincian | Acceptance |
|----|------|---------|------------|
| E1-1 | `game-core` state & stat | RunState, stat, skill, waktu harian | Unit test; RNG deterministik |
| E1-2 | Graf karier | Node pekerjaan, syarat, promosi/demosi, persimpangan | Uji properti: tak ada node buntu |
| E1-3 | Event engine | Kondisi, bobot, pilihan, efek, event tertunda | 20 event contoh berjalan |
| E1-4 | Loker & lamaran | Listing, scam pattern, rumus peluang | 6 pola scam; uji distribusi |
| E1-5 | Ekonomi & utang | Biaya hidup, pinjol, bunga | Skenario spiral utang punya jalan keluar |
| E1-6 | Save & migrasi | Versi skema, slot, auto-save | Tes migrasi v1→v2 |
| E1-7 | `content` & skema Zod | Validator + `content-lint` di CI | CI gagal bila data salah |
| E1-8 | `balance-sim` v0 | 10k run bot, laporan ending | Menghasilkan laporan distribusi |
| E1-9 | UI shell | Menu, HUD, HP in-game (kerangka), i18n | Teks bahasa dari file |
| E1-10 | Platform adapter | Storage/Input web | Antarmuka tetap & mockable |

**Gate G0.5**: core sim dapat memainkan run penuh headless; simulator menghasilkan distribusi ending (belum seimbang, tapi bervariasi).

### FASE 2 — Vertical Slice (8 minggu)

**Cakupan** (satu potong game yang *terasa final*): 1 distrik (Terminal & Pasar + Kos), Jalur Transportasi (±8 pekerjaan: parkir → ambulans/truk), 3 minigame, ±20 event, 5 ending, 3 lagu, 8 ambient, UI akhir, web build.

| ID | Epik | Rincian | Acceptance |
|----|------|---------|------------|
| E2-1 | Dunia 3D distrik 1 | Modular kit bangunan/pasar/terminal/kos, pencahayaan baked | ≥ 30 FPS mobile menengah |
| E2-2 | Karakter & NPC | 1 rig, kustomisasi ringan, 10 NPC (varian) | Animasi idle/jalan/lari/interaksi |
| E2-3 | Controller & kamera | Orbit-follow, tabrakan, joystick virtual | Nyaman di KB+M & sentuh |
| E2-4 | Interaksi & dialog | Prompt kontekstual, UI dialog/pilihan | Semua M di FR-012 |
| E2-5 | Papan Info Loker | Papan fisik + HP chat, scam, lamaran | FR-020–023 |
| E2-6 | Minigame Parkir | Arahkan mobil, karcis, razia | ≤ 4 mnt/shift |
| E2-7 | Minigame Angkot | Ngetem, rute, penumpang | ≤ 4 mnt/shift |
| E2-8 | Minigame Ambulans | Balap waktu, macet, pak ogah | ≤ 4 mnt/shift |
| E2-9 | Auto-resolve shift | Hasil statistik | FR-032 |
| E2-10 | Audio v1 | 3 lagu adaptif, ambient, SFX inti, layar "ketuk untuk mulai" | FR-090–093 |
| E2-11 | Rekap hari, persimpangan, ending | UI & alur | 5 ending tercapai di playtest |
| E2-12 | PWA & build web | Service worker, cache, ≤ 20 MB awal | NFR-03/04 |
| E2-13 | Playtest 1 | 20 orang, formulir + rekaman | Laporan temuan |

**Gate G1** (BRD §12): ≥ 60% playtester mau main lagi; ≥ 1 run penuh/pemain; tidak ada masalah performa kritis. **Jika gagal** → iterasi fase 2 (maks 4 minggu tambahan) atau pivot.

### FASE 3 — Alpha Konten (12 minggu)

| ID | Epik | Target |
|----|------|--------|
| E3-1 | Distrik tambahan | Pelabuhan, Kawasan Industri, Kota Tambang (distrik Sawah/Birokrasi di Fase 4–5) |
| E3-2 | Jalur karier | + Dagang, Konstruksi, Birokrasi → total 4 jalur, ±28 pekerjaan |
| E3-3 | Minigame | +5 (Truk Tambang, Alat Berat, Mandor, Warung, Konstruksi) |
| E3-4 | Event & ending | 80 event, 18 ending |
| E3-5 | Meta-progres | Buku Nasib, latar belakang (5), unlock |
| E3-6 | Audio | 12 lagu, ambient lengkap |
| E3-7 | Keseimbangan | `balance-sim` terhadap target §C.7; iterasi bobot |
| E3-8 | Kalibrasi ekonomi | Riset gaji & biaya hidup (FR-045) |
| E3-9 | Sensitivity read #1 | Perbaikan konten |
| E3-10 | Aksesibilitas | FR-083 |

**Gate G1.5**: distribusi ending di simulator dalam toleransi; alpha dimainkan penuh internal tanpa blocker; ulasan budaya #1 selesai.

### FASE 4 — Beta Web (8 minggu)

| ID | Epik | Rincian |
|----|------|---------|
| E4-1 | Polesan & performa | Optimasi muat, kualitas adaptif, perbaikan bug |
| E4-2 | Analytics opt-in & privasi | FR-102 + kebijakan privasi |
| E4-3 | Monetisasi web | Demo → paywall lembut → pembayaran (payment gateway lokal, pilih saat fase ini) |
| E4-4 | Kartu ending & berbagi | FR-072 |
| E4-5 | Klasifikasi & kepatuhan | Ajukan IGRS; PSE bila perlu; cek konten |
| E4-6 | Pemasaran | Trailer, halaman itch.io/situs, kit media, kirim ke streamer lokal |
| E4-7 | Beta terbuka | ≥ 50 playtester, forum/Discord, perbaikan mingguan |
| E4-8 | Sensitivity read #2 | Final |

**Gate G2** (BRD BO-1): ≥ 5.000 sesi demo, D1 ≥ 25%, ≥ 30% selesai 1 run. **Jika gagal** → analisis funnel; perbaiki onboarding/hook sebelum memperluas platform.

### FASE 5 — Desktop + Steam (6 minggu)

| ID | Epik | Rincian |
|----|------|---------|
| E5-1 | Pembungkus Tauri 2 | Windows dulu; build, instalasi, auto-update (bila ada) |
| E5-2 | Input gamepad & layar penuh | Dukungan kontroler, resolusi, rasio aspek |
| E5-3 | Integrasi Steamworks | Achievements, cloud save — riset opsi integrasi saat fase ini |
| E5-4 | Konten ke v1.0 | Jalur ke-5…8, distrik 4–6, event 150+, ending 30+ (konten ini dikerjakan paralel sejak Fase 4) |
| E5-5 | Halaman Steam & wishlist | Kapsul, trailer, deskripsi; rilis |
| E5-6 | Uji kompatibilitas | GPU/OS beragam; keputusan Electron bila perlu (gate G-D) |

**Rilis v1.0 Desktop** bila kriteria PRD §10 terpenuhi.

### FASE 6 — Mobile (10 minggu)

| ID | Epik | Rincian |
|----|------|---------|
| E6-1 | Pembungkus Capacitor (Android) | Build AAB, ikon, splash, izin |
| E6-2 | UX sentuh | Joystick, tombol aksi, UI diperbesar, safe area, orientasi |
| E6-3 | Optimasi mobile | Tekstur lebih kecil, LOD, batas memori; uji ≥ 5 perangkat |
| E6-4 | Monetisasi (sesuai G3) | Premium atau iklan rewarded + IAP kosmetik |
| E6-5 | Kepatuhan toko | Data safety, kebijakan privasi, rating (IGRS + kuesioner toko) |
| E6-6 | Rilis Android (soft launch Indonesia) | Pantau crash & retensi |
| E6-7 | iOS (bila G4 positif) | Xcode, TestFlight, kebijakan Apple |

### FASE 7 — Live-ops
Paket jalur baru (Digital/Kreator, Hiburan, Politik-satir), event musiman (Lebaran, 17-an, Natal, Nyepi, Imlek), lokalisasi Inggris, statistik ending global, mode tantangan harian (seed bersama), evaluasi konsol.

## 4. Backlog Sprint Awal (2 sprint pertama, 2 minggu/sprint)

**Sprint 1 (Fase 0)**
1. Buat repo & monorepo skeleton (pnpm), CI lint/typecheck/test.
2. Spike: scene Babylon + karakter placeholder + kamera orbit + joystick virtual + 100 objek ber-instancing.
3. Ukur FPS di desktop & 3 Android; catat di `docs/spike-report.md`.
4. Prototipe kertas Jalur Transportasi (kartu event, tabel peluang).
5. Daftar nama final + pengecekan awal merek.

**Sprint 2 (Fase 0)**
1. Wrapper Tauri (Windows) & Capacitor (Android) dengan demo spike.
2. Uji gaya visual adegan terminal/pasar (siang/malam).
3. Survei minat (formulir) + riset harga.
4. Keputusan G0 + perbarui ADR.

## 5. Definition of Done (per tugas)

Untuk pekerjaan visual F10, terapkan juga [aturan penilaian tahap 7.1](10-Realisme-Overworld.md#aturan-penilaian). Bandingkan gambar dari kamera yang sama, periksa gerak dan laporkan kekurangan yang masih terlihat.

- Memenuhi acceptance criteria yang terkait (PRD).
- Kode: lint & typecheck lulus; tes relevan hijau; ulasan kode (self-review atau pasangan).
- Konten: lulus `content-lint`, kunci bahasa tersedia, lolos daftar periksa konten sensitif.
- Aset: sumber & lisensi dicatat di `docs/asset-ledger.md`; budget performa terpenuhi.
- Diuji di minimal 1 desktop + 1 mobile (bila relevan).
- Dokumentasi/ADR diperbarui bila ada keputusan arsitektur.
- Perubahan di-commit & di-push ke repo GitHub.

## 6. Manajemen Kualitas & Playtest

| Kegiatan | Waktu | Alat |
|----------|-------|------|
| Tes otomatis (unit/properti) | Tiap commit | Vitest |
| Smoke test web | Tiap PR | Playwright |
| Simulator keseimbangan | Tiap malam/tiap perubahan konten | `balance-sim` |
| Benchmark performa | Tiap rilis kandidat | Skrip FPS/memori |
| Playtest terarah | Akhir Fase 2, 3, 4 | Form + rekaman layar |
| Uji perangkat mobile | Fase 0, 6 | Perangkat fisik ≥ 5 |

## 7. Registri Risiko Eksekusi

| ID | Risiko | Prob. | Dampak | Pemilik | Mitigasi / Pemicu |
|----|--------|-------|--------|---------|-------------------|
| R1 | Performa mobile/WebView tak tercapai | Sedang | Tinggi | Programmer | G0; kualitas adaptif; fallback 2.5D/Godot; pemicu: <25 FPS di 2 dari 3 perangkat |
| R2 | Scope creep (minigame/jalur) | Tinggi | Tinggi | Product owner | Gate ketat; satu minigame signature per pekerjaan; fitur *Could* ditunda |
| R3 | Ekonomi/keseimbangan tak "klik" | Sedang | Sedang | Designer | Simulator sejak Fase 1; iterasi data bukan kode |
| R4 | Aset 3D bottleneck | Sedang | Tinggi | Artis | Kit modular, aset berlisensi/AI-assisted yang diperiksa, blockout dulu |
| R5 | Isu SARA/pencemaran | Rendah–Sedang | Tinggi | PO | Pedoman §I, sensitivity read, nama fiksi |
| R6 | Hak cipta musik/aset | Rendah | Tinggi | PO | Ledger aset, kontrak komposer, tanpa sampling |
| R7 | Kegagalan G2 (minat rendah) | Sedang | Tinggi | PO | Iterasi hook; pivot ke model gratis-iklan; stop-loss sebelum Fase 5 |
| R8 | Kelelahan tim | Sedang | Sedang | PO | Sprint 2 minggu, buffer, ruang bernapas pasca-gate |
| R9 | Perubahan kebijakan platform/regulasi | Rendah | Sedang | PO | Pantau kebijakan; konsultan legal |
| R10 | Integrasi Steam/IAP lebih rumit dari perkiraan | Sedang | Sedang | Programmer | Riset dini di Fase 4; alternatif Electron/plugin pihak ketiga |

## 8. Perkiraan Anggaran Waktu per Disiplin (kasar, [Asumsi])

| Disiplin | Porsi usaha total |
|----------|-------------------|
| Programming (core, 3D, UI, platform) | ±35% |
| Aset 3D & animasi | ±25% |
| Desain & writing (event, dialog, loker) | ±15% |
| Audio | ±8% |
| QA/Playtest/Balancing | ±10% |
| Legal/PM/Marketing | ±7% |

## 9. Langkah Selanjutnya (7 hari ke depan)

1. **Jawab pertanyaan terbuka** di [README](../README.md) (tim, gaya visual, model mobile, tone, judul).
2. Setujui/koreksi PRD cakupan Vertical Slice (PRD §7).
3. Saya dapat **menginisialisasi repo + monorepo skeleton + spike Babylon.js** (Sprint 1) bila disetujui.
4. Tentukan konsultan budaya & komposer (undang 2–3 kandidat membuat sampel 30 detik).
5. Mulai survei minat 100 responden (formulir singkat).

## 10. Lampiran — Matriks Keterlacakan Ringkas

| Tujuan Bisnis (BRD) | Fitur PRD | Fase | Gate |
|---------------------|-----------|------|------|
| BO-1 validasi demo | FR-001…023, FR-030–033, FR-060–062, FR-071, FR-080 | 2, 4 | G1, G2 |
| BO-3 rilis desktop | FR-034, FR-050–054, FR-070–073, FR-082–083 | 3, 5 | G2/G-D |
| BO-4 mobile | FR-010 (sentuh), NFR-02, FR-104 | 6 | G3/G4 |
| BO-6 referensi budaya | FR-014/015, FR-090–092, Blueprint §B, §G, §I | 3–5 | G1.5 |
