# INFO LOKER — Dokumen Perencanaan

> *Game simulasi karier 3rd-person bernuansa Indonesia: dari tukang parkir sampai bos tambang... atau bangkrut, terlilit pinjol, kena tipu "loker abal-abal".*

Status: **Vertical Slice v0.7 (Clean-Slate District, Windows Desktop, Bevy 0.20.1)** (25 Des 2026) · Bahasa dokumen: Indonesia · Platform urutan rilis: **Web → Desktop → Mobile**
(Prototipe peta OSM v0.6 tersimpan aman di branch `archive/v0.6-osm-prototype`.)

## Cara Main Sekarang (Windows)

```powershell
.\run-game.ps1
```

Atau jalankan langsung binary hasil build: `apps/info_loker/target/debug/info_loker.exe`.

**Alur satu hari (kerja GTA/RPG nyata):** bangun jam **07:00** di **Kos Mawar** → ikuti panah emas ke **Papan Info Loker** (`[E]`, kamera zoom langsung ke papan kayu 3D) untuk membaca brosur fotokopi (peluang diterima, syarat, jam kerja, lokasi & jarak) → lakukan pekerjaan langsung di dunia:
- **Tukang Parkir**: datangi motor di **Lahan Parkir Pasar** → tekan `[E]` (animasi `Wave` + peluit) untuk aba-aba parkir (`+Rp 2.000`) dan bantu keluar (`+Rp 1.000`).
- **Supir Angkot**: dekati angkot biru → tekan `[F]` untuk masuk & menyetir dengan `WASD`, berhenti di halte hijau untuk jemput penumpang (`+Rp 5.000`).
- **Pulang**: kembali ke **Kos Mawar** (`[E]`) untuk tidur agar upah harian dibayar, biaya hidup dipotong, dan kejadian kota muncul.

| Tombol | Fungsi |
|---|---|
| `WASD` / Panah | Jalan third-person atau mengemudi angkot di Kota Gemah Ripah (karakter manusia CC0 Quaternius + animasi UAL1, 14 NPC aktif) |
| `Shift` | Lari cepat (dengan transisi crossfade animasi baked) |
| Gerak `Mouse` | Lihat atas / bawah / kanan / kiri bebas (cursor terkunci saat bermain) |
| `Scroll Mouse` | Zoom kamera dekat / jauh |
| `E` | Interaksi di **Papan Info Loker** (zoom papan gabus 3D), **Motor Parkir** (aba-aba peluit), atau **Kos Mawar** (tidur & gajian) |
| `F` | Naik / turun **Angkot Biru** yang bisa dikendarai |
| `1`–`4` / Panah / `Enter` | Di Papan Info Loker: pilih brosur miring & lamar kerja; `R` ganti brosur |
| `Tab` | Buka/tutup **HP In-Game** (dompet, pinjol, cicil utang, pintasan intip papan) |
| `M` | Buka/tutup **Peta Distrik penuh** (Kos, Lahan Parkir, Papan, Angkot, Klinik, Tambang) |
| `H` / `F1` | Buka/tutup **Panduan** |
| `B` / `K` / `Esc` | Buku Nasib / Kredit & Lisensi (OSM, CC0, OFL) / Kembali ke Menu |

Save otomatis & koleksi **Buku Nasib** tersimpan di `%LOCALAPPDATA%\InfoLoker\saves\`.

## Daftar Dokumen

| # | Dokumen | Isi | Untuk siapa |
|---|---------|-----|-------------|
| 1 | [BRD — Business Requirements](docs/01-BRD.md) | Alasan bisnis, pasar, model monetisasi, biaya, risiko, regulasi | Pemilik produk / investor / partner |
| 2 | [PRD — Product Requirements](docs/02-PRD.md) | Fitur, user story, requirement fungsional & non-fungsional, kriteria rilis | Produk, desain, dev, QA |
| 3 | [Blueprint](docs/03-Blueprint.md) | Cetak biru desain game (dunia, karier, audio, budaya) + arsitektur teknis | Game designer, artis, komposer, engineer |
| 4 | [Implementation Plan](docs/04-Implementation-Plan.md) | Fase, milestone/gate, backlog epik, tim, jadwal, risiko eksekusi | Semua tim |
| 5 | [Peta & Pipeline OSM](docs/05-Map-OSM-Pipeline.md) | Spesifikasi peta berbasis OpenStreetMap: anonimisasi, kolase, 3D low-poly, chunk streaming, lisensi | Engineer, level/environment |
| 6 | [Tech Stack Rust](docs/06-Tech-Stack-Rust.md) | Stack Rust + Bevy (menggantikan §J Blueprint), workspace, target build, jembatan iklan/IAP | Engineer / AI |
| 7 | [Playbook Pengembangan oleh AI](docs/07-AI-Development-Playbook.md) | Pembagian peran AI vs Anda, alur kerja, pagar pengaman, definisi selesai | Semua |
| 8 | [Kepatuhan, Lisensi & Satir Berani](docs/08-Legal-Compliance-Satire.md) | ODbL, privasi, IGRS, batas merah satir, hak cipta, daftar periksa rilis | Pemilik produk, legal |
| 9 | [Rencana Spike G0](docs/09-Spike-Plan-G0.md) | Pertanyaan, jadwal, skenario uji, kriteria GO/NO-GO untuk Rust + peta OSM | Engineer / AI |

## Keputusan Kunci (ringkas)

1. **Konsep inti**: *life-career sim* run-based dengan **graf karier bercabang**; tidak semua jalur untung — ada bangkrut, PHK, pinjol, penipuan loker, penjara. Rasa ingin tahu pemain = "kalau pilih ini jadinya apa?".
2. **Fitur pembeda**: *Papan Info Loker* — lowongan asli vs **loker palsu (scam)**; pemain melatih "Jeli" membaca tanda bahaya. Ini sekaligus nama game dan hook edukatif.
3. **Dunia**: kota fiksi **Kota Gemah Ripah**. **Geometri** jalan/bangunan/lahan diambil dari **OpenStreetMap** (area nyata, dikolase & ditransformasi), tetapi **semua nama dan teks dibuang dan diganti nama fiksi** — tidak ada nama tempat/perusahaan/tokoh nyata. Cakupan lewat beberapa *Region Pack*, bukan seluruh Indonesia (lihat dokumen 05).
4. **Tampilan**: 3D **low-poly bergaya diorama**, kamera third-person (orbit-follow), bisa jalan di perangkat Android menengah.
5. **Teknologi (v0.2, keputusan Anda)**: **Rust + Bevy**; core simulasi terpisah dari engine (`il_core`); web = WASM, desktop = native, mobile = native Bevy dengan fallback WASM-di-WebView. Seluruh kode ditulis AI (lihat dokumen 06 & 07). Stack lama (TS + Babylon.js) menjadi **cadangan** bila Spike G0 gagal.
6. **Monetisasi**: web = demo gratis (Bab 1) → beli penuh; desktop = premium (Steam/itch.io); **mobile = gratis** dengan iklan *rewarded* yang opsional (tanpa popup/interstitial) + pembelian item (kosmetik/kemudahan non-pay-to-win). **Tanpa gacha/loot box/judi** (selaras tema & rating usia).
7. **Estimasi**: ±14 bulan untuk tim 4–6 orang; karena Anda **solo**, perkiraan realistis **±24–30 bulan** bila semua platform dikejar — maka cakupan dipangkas dan dirilis bertahap (lihat catatan solo di Implementation Plan §0).

## Asumsi yang Perlu Anda Konfirmasi

Dokumen ini dibuat dengan asumsi berikut. Ubah bila tidak cocok, nanti jadwal & biaya ikut menyesuaikan:

| # | Asumsi | Dampak jika salah |
|---|--------|-------------------|
| A1 | **TERKUNCI**: kerja **solo** dibantu AI; musik/sound & konsultan budaya via kontrak/aset berlisensi | Jadwal ±2× lebih panjang dari rencana tim |
| A2 | **TERKUNCI**: 3D low-poly | — |
| A3 | Single-player offline-first; online hanya opsional (cloud save, statistik ending global) | Multiplayer = proyek berbeda |
| A4 | Rating target **13+/15+** (IGRS), tanpa rokok eksplisit, tanpa simulasi judi | Rating 18+ membatasi distribusi mobile |
| A5 | Bahasa utama Indonesia; Inggris menyusul pasca-rilis | Menambah beban lokalisasi di awal |
| A6 | Belum ada repo/GitHub untuk proyek ini | Perlu dibuat sebelum Fase 0 |
| A7 | **TERKUNCI**: Rust + Bevy, ditulis AI; Anda sebagai PO/penguji/art director | Lihat dokumen 07 untuk hal yang tetap perlu dikerjakan manusia (akun, kunci, uji perangkat, hukum) |

## Keputusan Terkunci (24 Des 2026)

1. Tim: **solo** (dibantu AI).
2. Visual: **3D low-poly**.
3. Mobile: **gratis**; iklan non-intrusif (hanya *rewarded* atas pilihan pemain, **tanpa popup/interstitial**) + pembelian item.
4. Tone: **sangat berani** (satir tajam soal pungli, pinjol, tambang, birokrasi). Syarat: **tidak ada nama tempat/lembaga/perusahaan/tokoh nyata Indonesia** — semua fiktif. Sebutan seperti "Bali-esque/Kalimantan-esque" di Blueprint hanya catatan internal untuk artis/komposer, **bukan** teks di dalam game.
5. Judul **INFO LOKER** & nama kota fiksi: disetujui.

## Masih Terbuka

- **Tafsiran peta OSM** (dokumen 05 §1 & §10): geometri nyata + nama fiktif + kolase, bukan replika satu kota utuh; prioritas pack; tingkat "persis" (topologi & footprint vs. interior/fasad).
- **Rust + Bevy** dipilih Anda; validasi final tetap di Spike G0 (dokumen 09). Pintu keluar ke TS + Babylon.js tersedia.
- **Repo GitHub** (private) belum dibuat; diperlukan sebelum Sprint 1.
- Catatan: tone "sangat berani" bisa menaikkan rating ke 15+ dan meningkatkan risiko kontroversi; tetap pakai pedoman Blueprint §I (satir menyasar sistem/situasi, bukan kelompok).
