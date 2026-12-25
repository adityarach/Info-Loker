# INFO LOKER — Dokumen Perencanaan

> *Game simulasi karier 3rd-person bernuansa Indonesia: dari tukang parkir sampai bos tambang... atau bangkrut, terlilit pinjol, kena tipu "loker abal-abal".*

Status: **Vertical Slice v0.16 (Kota Gemah Ripah Lengkap Tahap 1, Windows Desktop, Bevy 0.20.1)** (25 Des 2026) · Bahasa dokumen: Indonesia · Platform urutan rilis: **Web → Desktop → Mobile**
(Prototipe peta OSM v0.6 tersimpan aman di branch `archive/v0.6-osm-prototype`. Screenshot terbaru selalu menggantikan versi lama di folder **`screenshots/`**.)

## Cara Main Sekarang (Windows)

```powershell
.\run-game.ps1
```

Atau jalankan langsung binary hasil build: `apps/info_loker/target/debug/info_loker.exe`.

**Alur satu hari (kerja GTA/RPG nyata + investigasi loker):** bangun jam **07:00** di **Kos Putra** → ikuti panah emas ke **Papan Info Loker** (`[E]`, papan 3D + 4 brosur warna): **Chat perekrut (`[C]`)**, **Cek lokasi (`[I]`)**, **Lapor loker palsu (`[Q]`)**, atau **Lamar (`[Enter]`)**.
- **Tukang Parkir**: datangi motor (merah/putih/teal) di **Lahan Parkir Pasar** → `[E]` (`Wave` + peluit, `+Rp 2.000` parkir, `+Rp 1.000` bantu keluar, setoran `Rp 20.000`/shift, komplain bila dibiarkan lama).
- **Supir Angkot**: `[F]` naik/turun angkot biru (ada **BBM**, kutipan penumpang `"Kiri di depan, Bang!"`, halte hijau, setoran `Rp 25.000`/shift, isi BBM `[E]` dekat pangkalan `-Rp 15.000`).
- **Supir Ambulans**: `[F]` naik Ambulans depan **Klinik Harapan** → `[G]` nyalakan **Sirene** (lampu merah/biru berkedip + SFX), jemput pasien darurat & antar ke Klinik (`+Rp 50.000`).
- **Tambang**: `[E]` di **Kantor Tambang** untuk shift inspeksi (`+Rp 60.000`, +2.5 jam).
- **Warung Bu Sari**: `[E]` makan nasi bungkus (`-Rp 10.000`, +Sehat +Waras +Relasi).
- **HP (`[Tab]`)**: 4 tab (`[1]` Status & 4 bar, `[2]` Ngobrol/Inbox Pak Darto/Bu Sari/Ibu/Perekrut, `[3]` DanaKilat Pinjol, `[4]` Toko Upgrade: Sepatu Kerja, Kipas Kos, Rompi & Peluit, Laptop Bekas).
- **Pulang**: kembali ke **Kos Putra** (`[E]`) untuk tidur (upah proporsional kerja nyata; tidak kerja = Rp 0 upah). Save otomatis menyimpan state tengah hari lengkap.

| Tombol | Fungsi |
|---|---|
| `WASD` / Panah | Jalan third-person atau mengemudi angkot/ambulans di Kota Gemah Ripah |
| `Shift` | Lari cepat (bonus +15% bila beli Sepatu Kerja) |
| Gerak `Mouse` / `Scroll` | Lihat bebas / zoom kamera |
| `E` | Interaksi (Papan Info Loker, Motor Parkir, Warung Bu Sari, BBM, Klinik, Tambang, Kos Putra) |
| `F` / `G` | Naik/turun **Angkot** & **Ambulans** / Toggle **Sirene** ambulans |
| `1`–`4` / `C` / `I` / `Q` / `R` / `Enter` | Di Papan Info Loker: pilih brosur, chat perekrut, cek lokasi, lapor scam, ganti brosur (2×/hari), lamar kerja |
| `Tab` (`1`–`4`) | HP In-Game (`Status`, `Ngobrol`, `DanaKilat`, `Toko`) |
| `M` / `H` / `B` / `K` / `Esc` | Peta Distrik / Panduan / Buku Nasib / Kredit & Lisensi / Menu |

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
