# 02 — Product Requirements Document (PRD)

**Produk**: INFO LOKER · **Versi**: 0.1 (draft) · **Tanggal**: 24 Des 2026
Dokumen terkait: [BRD](01-BRD.md) · [Blueprint](03-Blueprint.md) · [Implementation Plan](04-Implementation-Plan.md)

---

## 1. Visi & Prinsip Produk

**Visi**: "Rasakan hidup mencari nafkah di Indonesia — lucu, getir, dan penuh kejutan — lewat satu papan info loker."

**Prinsip desain** (urutan prioritas saat ada konflik):
1. **Penasaran > kemenangan** — ending buruk harus semenarik ending sukses.
2. **Otentik tapi aman** — terasa "Indonesia banget" tanpa mengolok kelompok nyata.
3. **Pilihan bermakna** — setiap persimpangan karier punya trade-off jelas (uang vs. kesehatan vs. nurani vs. koneksi).
4. **Sesi pendek, hidup panjang** — satu "hari" 5–8 menit; satu run penuh 60–120 menit.
5. **Satu codebase, tiga platform** — kontrol & UI adaptif, logika sama.

**Non-goals v1.0**: multiplayer, gacha/judi, merek nyata, open world seluas GTA, voice acting penuh.

## 2. Pengguna & Skenario Utama

User story (prioritas MoSCoW: **M**ust, **S**hould, **C**ould, **W**on't-for-now):

| ID | Sebagai... | Saya ingin... | Agar... | Prio |
|----|------------|---------------|---------|------|
| US-01 | Pemain baru | langsung bisa jalan-jalan di kota dari browser tanpa instal | cepat mencoba | M |
| US-02 | Pemain | memilih latar belakang tokoh (mis. perantau, lulusan SMK, korban PHK) | tiap run terasa berbeda | M |
| US-03 | Pemain | membaca papan info loker dan memilih lamaran | menentukan arah karier | M |
| US-04 | Pemain | membedakan loker asli dan loker palsu | tidak tertipu & merasa pintar | M |
| US-05 | Pemain | bekerja dengan minigame khas tiap pekerjaan | pekerjaan terasa hidup | M |
| US-06 | Pemain | mengambil keputusan di persimpangan (naik jabatan / pindah jalur / cari jalan pintas) | ada rasa kontrol | M |
| US-07 | Pemain | gagal dengan cara menarik (bangkrut, pinjol, PHK) dan tetap dapat "ending" | gagal tetap menghibur | M |
| US-08 | Pemain | melihat koleksi ending (Buku Nasib) | ada tujuan replay | M |
| US-09 | Pemain | membuka latar belakang/perk baru dari run sebelumnya | ada progres meta | S |
| US-10 | Pemain mobile | kontrol sentuh yang nyaman | main di jalan/angkot | M |
| US-11 | Pemain | menyimpan otomatis & melanjutkan di perangkat lain | tidak kehilangan progres | S |
| US-12 | Streamer | mode berbagi ending (kartu ending gambar) | konten viral | S |
| US-13 | Pemain | mengatur teks besar, kontras tinggi, kontrol ulang | aksesibel | S |
| US-14 | Pemain | mengikuti event budaya (Lebaran, 17-an, Nyepi, Natal, Imlek) | merasakan kalender Indonesia | C |

## 3. Matriks Platform

| Aspek | Web (PWA) | Desktop | Mobile |
|-------|-----------|---------|--------|
| Rilis | R1 (demo & penuh) | R2 | R3 |
| Input | Keyboard+mouse, gamepad (opsional) | KB+M, gamepad | Joystick virtual + sentuh |
| Grafis target | WebGL 2 baseline (WebGPU opsional bila stabil) | 60 FPS | 30 FPS di Android menengah |
| Penyimpanan | IndexedDB | File lokal | File lokal/IndexedDB di WebView |
| Fitur platform | Instalasi PWA, offline cache | Steam achievements, cloud save, fullscreen | Notifikasi opsional, IAP/iklan (sesuai model) |
| Distribusi | Situs sendiri, itch.io | Steam, itch.io | Google Play → App Store |

## 4. Loop Gameplay

```
MAKRO (satu run, ±60–120 mnt)  : Latar belakang → Hari demi hari → Persimpangan karier → Ending → Buku Nasib → Run baru
MESO  (satu "hari", 5–8 mnt)   : Bangun di kos → Cek papan/HP info loker → Jalan ke tempat kerja → Shift (minigame) → Kejadian sore/malam → Rekap harian
MIKRO (detik–menit)             : Jalan 3rd-person, interaksi NPC, dialog pilihan, minigame, kejadian acak
```

## 5. Requirement Fungsional

Format acceptance criteria: *Given/When/Then* ringkas. Prioritas: M/S/C.

### 5.1 Memulai Run & Karakter
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-001 | Pemain memilih **latar belakang** (≥ 5 di v1.0; ≥ 3 di vertical slice) yang menetapkan stat awal, utang/modal, dan syarat pekerjaan | M | Tiap latar punya stat awal berbeda & 1 perk unik; terlihat di layar ringkasan |
| FR-002 | Kustomisasi karakter ringan (nama, gaya rambut/baju, warna) | S | Pilihan tersimpan & tampil di model 3D |
| FR-003 | Seed run (angka acak) agar bisa diulang/dibagikan | C | Seed sama + keputusan sama → hasil sama |

### 5.2 Dunia & Navigasi Third-Person
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-010 | Karakter bergerak 3D, kamera orbit-follow dengan tabrakan kamera | M | Tidak tembus dinding; kamera tidak menjepit |
| FR-011 | Dunia dibagi **distrik** yang dimuat per area (streaming) | M | Perpindahan antar distrik ≤ 3 detik (desktop) / ≤ 6 detik (mobile) |
| FR-012 | **Interaksi kontekstual** (tombol/ketuk) dengan NPC, papan, kendaraan, pintu | M | Prompt muncul ≤ 2 m; semua platform |
| FR-013 | **Fast travel** antar titik terbuka (angkot/ojek) memakai uang & waktu | S | Biaya & waktu terpotong; kejadian di jalan bisa terjadi |
| FR-014 | Siklus waktu (pagi–malam), cuaca (cerah/hujan/banjir musiman) | S | Memengaruhi pekerjaan/kejadian tertentu |
| FR-015 | Kalender Indonesia (hari libur, Lebaran/mudik, 17-an, dsb.) | C | Event & diskon/ lonjakan permintaan sesuai tanggal |
| FR-016 | **Peta berbasis OSM**: jalan, bangunan, lahan, air, rel dari data OpenStreetMap, di-bake menjadi chunk 3D low-poly (dokumen 05) | M | Pack P1 dimainkan; topologi jalan & footprint sesuai sumber; ≥ 30 FPS di Android menengah (G0) |
| FR-017 | **Anonimisasi peta**: nol nama/teks nyata pada artefak; nama fiktif konsisten per distrik | M | Pemindai CI lulus; sampel manual bersih |
| FR-018 | **Kolase & transformasi** distrik dari beberapa area sumber | S | Tidak ada satu kawasan nyata yang tampil utuh/berorientasi sama |
| FR-019 | **Atribusi OSM** di Kredit/Tentang dan halaman toko | M | Teks “© OpenStreetMap contributors” + ODbL + tautan hadir di semua build |

### 5.3 Papan Info Loker
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-020 | Sumber loker: tiang/papan fisik, grup chat "Info Loker Kota" (UI HP), "orang dalam" (butuh koneksi) | M | Min. 3 sumber di vertical slice; tiap sumber punya kualitas & kecepatan beda |
| FR-021 | Tiap loker memuat: posisi, gaji, syarat (ijazah/SIM/skill/koneksi), lokasi, tenggat, risiko tersembunyi | M | Data dari konten JSON; tervalidasi skema |
| FR-022 | **Loker palsu/scam** (±15–25% listing) dengan tanda bahaya (bayar dulu, gaji tak masuk akal, nomor pribadi, "tanpa wawancara") | M | Ada ≥ 6 pola scam; skill **Jeli** menampilkan petunjuk; tertipu → rugi uang/reputasi/data |
| FR-023 | Melamar: cek syarat → peluang diterima (rumus transparan sebagian) → wawancara/tes | M | Hasil bisa diterima/ditolak/ditawar; alasan penolakan ditampilkan |
| FR-024 | Pemain boleh **melamar banyak** loker; hasil datang bertahap (hari berikutnya) | S | Notifikasi di HP in-game |

### 5.4 Bekerja & Minigame
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-030 | Tiap pekerjaan punya **shift** dengan 1 *signature minigame* + aksi bersama (angkat, antar, bayar, lapor) | M | Hasil shift memengaruhi gaji, kelelahan, reputasi |
| FR-031 | Minigame punya kesulitan adaptif berdasar level skill | S | Skill tinggi = tantangan & bonus lebih besar |
| FR-032 | Opsi **"lewati shift"** (auto-resolve) dengan hasil rata-rata | M | Tersedia setelah shift pertama; hasil memakai skill & RNG berbobot |
| FR-033 | Daftar minigame vertical slice: **Parkir, Angkot, Ambulans** | M | Masing-masing selesai ≤ 4 mnt, bisa dimainkan di semua platform |
| FR-034 | Minigame penuh v1.0: tambahan **Truk Tambang, Alat Berat, Mandor (manajemen), Warung/Dagang, Pelabuhan (angkut), Konstruksi** | S | Lihat Blueprint §D |

### 5.5 Statistik, Ekonomi, Waktu
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-040 | Stat utama: **Uang, Utang, Energi, Kesehatan, Waras (mental), Nama Baik, Relasi, Nurani (tersembunyi)** | M | Berubah akibat aksi; tampil di HUD (kecuali Nurani) |
| FR-041 | Skill: Fisik, Nyetir, Dagang, Ngomong (lobi), Teknis, Ilmu, Jeli | M | Naik lewat latihan kerja; memengaruhi syarat & minigame |
| FR-042 | Biaya hidup harian/bulanan (kos, makan, transport, cicilan) | M | Saldo negatif memicu utang/pinjol |
| FR-043 | **Pinjol/rentenir/kredit** sebagai mekanik risiko: pinjaman cepat tapi bunga tinggi, penagih, dampak ke Waras & Nama Baik | M | Spiral utang bisa berujung ending buruk, dengan jalur keluar yang valid |
| FR-044 | Asuransi/jaring pengaman (mis. BPJS fiktif "Jaminan Warga") memengaruhi biaya sakit/PHK | S | Memiliki iuran & manfaat |
| FR-045 | Kalibrasi ekonomi berbasis data (skala gaji realistis) | S | Tabel gaji dikalibrasi dengan sumber resmi/survei sebelum beta (Bukan angka final di dokumen ini) |

### 5.6 Graf Karier & Persimpangan
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-050 | Karier = **graf berarah** (node pekerjaan, edge syarat), bukan pohon linear | M | Ada jalur silang (mis. angkot → truk tambang) |
| FR-051 | **Persimpangan** pada tonggak tertentu: pindah jalur, ambil risiko, ambil jalan pintas ("ngebut", "nyogok", "backing") | M | Tiap opsi menampilkan petunjuk risiko (samar, bukan angka pasti) |
| FR-052 | **Naik jabatan** berdasar kinerja, masa kerja, reputasi, koneksi, momen acak | M | Terlihat "progress promosi" kualitatif |
| FR-053 | **Turun/PHK/bangkrut** dapat terjadi di semua tingkat, bukan hanya jalur berisiko | M | Probabilitas dipengaruhi stat & event |
| FR-054 | Minimal jalur: vertical slice 1 jalur (Transportasi, ±8 pekerjaan); v1.0 ≥ 8 jalur (±45 pekerjaan) | M | Lihat §7 |

### 5.7 Kejadian (Event) & Konsekuensi
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-060 | Mesin event berbasis data: kondisi → pilihan → efek (instan & **tertunda**) | M | Penulis konten bisa menambah event tanpa mengubah kode |
| FR-061 | Event **tertunda** ("ketahuan 3 bulan kemudian") | M | Konsekuensi muncul sesuai jadwal & disimpan di save |
| FR-062 | Pool event menurut: lokasi, pekerjaan, musim, stat, relasi NPC | M | ≥ 20 event (slice), ≥ 150 event (v1.0) |
| FR-063 | Event besar tak terduga (banjir, PHK massal, razia, harga naik, kecelakaan) | S | Tidak bisa dihindari 100% tapi bisa dimitigasi |

### 5.8 Ending & Meta-progres
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-070 | Run berakhir saat: mencapai puncak, gagal total, pensiun, atau umur tercapai | M | Setiap kondisi memicu ending terdefinisi |
| FR-071 | **Buku Nasib**: koleksi ending (terkunci/siluet sampai ditemukan), hint samar | M | ≥ 5 ending (slice), ≥ 30 (v1.0); data persisten |
| FR-072 | Kartu ending dapat dibagikan sebagai gambar | S | Ekspor PNG dengan nama tokoh, jalur, ending, stat |
| FR-073 | Unlock meta: latar belakang baru, perk awal, kosmetik | S | Syarat unlock berbasis ending |
| FR-074 | Statistik ending global (anonim) — "x% pemain jadi bos tambang" | C | Opt-in, tanpa data pribadi |

### 5.9 Simpan, Pengaturan, Aksesibilitas
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-080 | Auto-save tiap akhir hari + manual; ≥ 3 slot | M | Save terversi & dimigrasi antar versi game |
| FR-081 | Cloud save lintas perangkat | S | Konflik diselesaikan dengan pilihan pemain |
| FR-082 | Pengaturan: volume (musik/SFX/ambient), kualitas grafis (otomatis + manual), bahasa, ukuran teks, kontras, kontrol | M | Persisten |
| FR-083 | Aksesibilitas: teks skalabel, mode kontras tinggi, subtitle SFX penting, kurangi gerak (*reduced motion*), peringatan konten | S | Lulus daftar periksa internal |
| FR-084 | Pengaturan konten sensitif (mis. kurangi referensi utang/pinjol) | C | Toggle, tidak mengubah progres |

### 5.10 Audio
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-090 | Musik adaptif per distrik, waktu, dan situasi | M | Transisi mulus tanpa jeda >0,5 dtk |
| FR-091 | Ambient khas (pasar, terminal, sirene tambang, azan sebagai ambient hormat, pedagang keliling, hujan) | M | ≥ 8 loop ambient di slice |
| FR-092 | Voice: "gumam" gaya karakter + beberapa seruan khas (mis. "Kiri, kiri!") | S | Tanpa VO penuh di v1.0 |
| FR-093 | Layar "Ketuk untuk Mulai" di web/mobile (syarat browser untuk audio) | M | Audio aktif setelah interaksi pertama |

### 5.11 Lokalisasi, Telemetri, Monetisasi
| ID | Requirement | Prio | Acceptance Criteria |
|----|-------------|------|---------------------|
| FR-100 | Semua teks dari file bahasa (tanpa hardcode) | M | Ganti bahasa tanpa rebuild |
| FR-101 | Bahasa: Indonesia (M), Inggris (S, pasca-v1.0) | M/S | |
| FR-102 | Analytics ringan & **opt-in**: durasi sesi, pekerjaan dipilih, ending, titik berhenti | S | Tidak menyimpan data pribadi; sesuai UU PDP |
| FR-103 | Web: layar demo → paywall lembut (setelah Bab 1) → kode/pembayaran | S | Alur beli ≤ 3 langkah |
| FR-104 | Mobile: iklan *rewarded* hanya atas pilihan pemain, IAP kosmetik | C | Sesuai gate G3 |

## 6. Requirement Non-Fungsional

| ID | Kategori | Requirement [Target] |
|----|----------|----------------------|
| NFR-01 | Performa Web/Desktop | ≥ 60 FPS desktop menengah (GPU terintegrasi baru); ≥ 30 FPS laptop lama |
| NFR-02 | Performa Mobile | ≥ 30 FPS di Android RAM 4 GB kelas menengah; suhu/baterai wajar (sesi 30 mnt tidak throttling berat) |
| NFR-03 | Ukuran unduhan web | Muat awal (menu + tutorial) ≤ **20 MB** terkompresi; total streaming ≤ 150 MB |
| NFR-04 | Waktu muat | Menu interaktif ≤ 5 dtk pada 4G/Wi-Fi umum; kunjungan berikutnya via cache ≤ 2 dtk |
| NFR-05 | Offline | Setelah dimuat, gim bisa dimainkan tanpa koneksi (PWA & desktop/mobile) |
| NFR-06 | Kompatibilitas | Chrome/Edge/Firefox/Safari terbaru; Android 9+ (dikonfirmasi saat spike); iOS 16+ (dikonfirmasi) |
| NFR-07 | Stabilitas | Crash-free sessions ≥ 99%; tidak ada kehilangan save |
| NFR-08 | Keamanan | Tidak ada rahasia di klien; validasi pembelian di server; integritas save ringan (bukan anti-cheat ketat) |
| NFR-09 | Privasi | Minim data, opt-in, kebijakan privasi, hapus data atas permintaan |
| NFR-10 | Determinisme | Simulasi inti memakai RNG ber-seed → bisa diuji & di-*replay* |
| NFR-11 | Maintainability | Konten data-driven + skema tervalidasi; cakupan tes inti sim ≥ 80% [Target] |
| NFR-12 | Aksesibilitas | Lihat FR-083 |

## 7. Cakupan Konten per Rilis

| Elemen | Vertical Slice | Beta Web (R1) | v1.0 Desktop (R2) | Mobile (R3) | Pasca-rilis |
|--------|---------------|---------------|-------------------|-------------|-------------|
| Distrik | 1 (Terminal & Pasar + Kos) | 3 | 5–6 | 5–6 | +Pulau Wisata, +Kota Tambang ekspansi |
| Jalur karier | 1 (Transportasi) | 4 | 8 | 8 | +Digital/Kreator, +Hiburan, +Politik (DLC) |
| Pekerjaan (node) | ±8 | ±28 | ±45 | ±45 | +30 |
| Minigame signature | 3 | 8 | 12 | 12 | +6 |
| Event | 20 | 80 | 150+ | 150+ | +50/paket |
| Ending | 5 | 18 | 30+ | 30+ | +10/paket |
| Latar belakang | 3 | 5 | 6 | 6 | +2 |
| Lagu orisinal | 3 | 12 | 25 | 25 | +5/paket |
| Bahasa | ID | ID | ID | ID | EN |

## 8. Alur UX Utama (layar)

1. **Splash + "Ketuk untuk mulai"** → **Menu utama** (Main, Lanjut, Buku Nasib, Pengaturan, Tentang).
2. **Pilih latar belakang** → ringkasan stat → **Mulai**.
3. **Dunia 3D** dengan HUD: uang, energi, waras, jam, tujuan hari, tombol HP.
4. **HP in-game**: Info Loker (grup chat), Lamaran, Dompet/Utang, Kontak, Peta, Catatan.
5. **Shift/minigame** → **rekap hari** (gaji, pengeluaran, kejadian, perubahan stat).
6. **Persimpangan karier** (layar keputusan dengan petunjuk risiko).
7. **Ending** → kartu ending → Buku Nasib → run baru.

Kontrol (default):
- **Desktop/Web**: WASD/panah, mouse orbit, `E` interaksi, `Tab` HP, `Esc` menu; gamepad opsional.
- **Mobile**: joystick kiri, geser kanan untuk orbit, tombol aksi kontekstual, HP via ikon.

## 9. Metrik Produk [Target]

| Metrik | Target |
|--------|--------|
| Demo web: waktu muat sampai interaktif | ≤ 5 dtk (median) |
| D1 / D7 retention (demo web) | ≥ 25% / ≥ 10% |
| Penyelesaian run pertama | ≥ 30% |
| Rata-rata ending berbeda ditemukan per pemain aktif | ≥ 3 |
| Distribusi ending (QA simulasi) | ≤ 35% run mencapai puncak karier; ≥ 25% berakhir kegagalan "menarik" (lihat Blueprint §C.7) |
| Crash-free sessions | ≥ 99% |
| Konversi demo → beli | dikumpulkan di beta; target ditetapkan di G2 |

## 10. Kriteria Rilis

- **Beta Web**: semua requirement **M** tingkat Beta terpenuhi; NFR-03/04/07 lolos; playtest ≥ 50 orang; checklist konten sensitif lulus.
- **v1.0 Desktop**: semua **M** + ≥ 70% **S**; IGRS tuntas; build Windows tanpa crash blocker; Steam page siap.
- **Mobile**: NFR-02 lolos di ≥ 5 perangkat uji; sentuh UX lulus playtest; kebijakan toko terpenuhi.

## 11. Dependensi & Pertanyaan Terbuka

- Hasil spike teknis Fase 0 menentukan final stack & batas performa (ADR Blueprint §J).
- Riset kalibrasi gaji/biaya hidup (FR-045) — **belum ada data**; perlu sumber (mis. BPS/UMR daerah) saat Fase 3.
- Keputusan model mobile ditunda ke G3.
- Apakah rilis web penuh berbayar atau seluruhnya gratis + donasi? (keputusan bisnis, BRD §8).
