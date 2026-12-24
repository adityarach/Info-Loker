# 03 — Blueprint (Desain Game + Arsitektur Teknis)

**Produk**: INFO LOKER · **Versi**: 0.1 (draft) · **Tanggal**: 24 Des 2026
Dokumen terkait: [BRD](01-BRD.md) · [PRD](02-PRD.md) · [Implementation Plan](04-Implementation-Plan.md)

> Semua angka stat/ekonomi di dokumen ini adalah **placeholder desain** untuk dikalibrasi lewat simulator keseimbangan (§J.9) dan data riil — bukan nilai final.

---

# BAGIAN I — CETAK BIRU DESAIN GAME

## A. Pilar Kreatif & Tone

| Pilar | Arti | Contoh |
|-------|------|--------|
| **Ketawa miris** | Humor getir ala keseharian, bukan olok-olok kelompok | Gaji "sesuai UMR" tapi lembur tak dihitung |
| **Dunia sibuk & hidup** | Setiap sudut penuh aktivitas khas | Pedagang keliling, klakson, pak ogah, tukang tambal ban |
| **Pilihan punya harga** | Tak ada pilihan gratis | Jalan pintas cepat naik, tapi "ketahuan" 3 bulan kemudian |
| **Gagal itu seru** | Kegagalan = konten | Ending "Gaji Tertahan Selamanya" |
| **Hormat budaya** | Otentik, bukan karikatur | Konsultan budaya, tanpa mengejek agama/etnis |

Tagline opsi: *"Hidup itu keras. Untung ada info loker."*

## B. Dunia: Kota Gemah Ripah (fiksi)

Kota kolase Nusantara. Setiap distrik punya identitas daerah dominan, tetapi **tidak** menyebut daerah asli secara literal agar bebas stereotipe (rujukan budaya halus lewat arsitektur, musik, dialek ringan).

| Distrik | Nuansa | Fungsi gameplay | Musik utama | Ambient khas |
|---------|--------|-----------------|-------------|--------------|
| **Terminal & Pasar Gemah** (hub) | Jawa/Betawi urban | Papan loker utama, parkir, angkot, warung | Dangdut koplo, gambang kromong (aransemen ringan) | Klakson, kondektur teriak trayek, pedagang, bakso/tahu keliling |
| **Kampung Kos Mawar** | Permukiman padat | Rumah/kos pemain, tetangga, utang warung | Keroncong santai, lo-fi campursari | Anak main, azan, TV tetangga, hujan di seng |
| **Pelabuhan Sungai Bahari** | Pesisir Sulawesi/Sumatra | Kuli panggul, ekspedisi, nelayan | Lagu pesisir, perkusi, gambus ringan | Kapal, derek, mesin diesel, camar |
| **Kawasan Industri Jaya Raya** | Kawasan pabrik | Buruh, satpam, konstruksi | Elektro-dangdut, rock melayu | Mesin, bel shift, sirene |
| **Bumi Rata (Kota Tambang)** | Kalimantan-esque | Truk, alat berat, mandor, bos tambang | Sape-inspired, perkusi Nusantara | Raungan truk, ledakan jauh, sirene tambang |
| **Lembah Sawah Subur** | Jawa/Sunda pedesaan | Tani, tengkulak, mudik, tradisi | Gamelan, degung, suling | Katak, kentongan, ayam, azan jauh |
| **Perumahan Griya Asri & Kantor Kabupaten** | Menengah-atas & birokrasi | Honorer/PNS, satpam, jasa | Pop instrumental, gamelan modern | AC, ketikan, interkom |
| **Pulau Wisata Pasir Emas** (pasca-rilis) | Bali/Lombok-esque | Pariwisata, hiburan | Gamelan gong kebyar (dengan konsultan) | Ombak, upacara, turis |

**Kalender & budaya** (event musiman, FR-015): 17-an (panjat pinang, balap karung, lomba), Ramadan & Lebaran (mudik, THR), Natal, Nyepi, Imlek, Waisak, Maulid, musim hujan/banjir, tahun ajaran baru, panen. Diperlakukan penuh hormat; fokus pada suasana sosial & ekonomi (mis. THR, lonjakan penumpang, harga naik), bukan olok-olok ritual.

## C. Sistem Inti

### C.1 Waktu
- Tahun fiksi bermula usia 18. Run berakhir paling lama usia ±60 (pensiun) kecuali ending lebih cepat.
- **1 hari** playable ≈ 5–8 menit nyata. Setelah shift pertama pada suatu pekerjaan, pemain boleh **lompat waktu** (mingguan/bulanan) dengan auto-resolve + event acak tersaring.
- Siklus hari: Pagi (persiapan, cek loker) → Siang (shift) → Sore (urusan/relasi) → Malam (istirahat/kerja sampingan).

### C.2 Statistik
| Stat | Rentang | Efek |
|------|---------|------|
| Uang (Rp) | tak terbatas | Biaya hidup, investasi, sogok |
| Utang | ≥ 0 | Bunga; terlalu tinggi memicu penagih |
| Energi | 0–100 / hari | Aksi menurunkan; tidur memulihkan |
| Kesehatan | 0–100 | Terlalu rendah → sakit/ending buruk |
| Waras (mental) | 0–100 | Stres akibat utang/kerja; memengaruhi performa & keputusan |
| Nama Baik | 0–100 | Syarat promosi, kepercayaan pelanggan |
| Relasi (koneksi) | 0–100 + hubungan per NPC | Membuka loker "orang dalam" |
| **Nurani** *(tersembunyi)* | −100…+100 | Mengubah ending & event moral (jujur vs. curang) |

**Skill**: Fisik · Nyetir · Dagang · Ngomong · Teknis · Ilmu (pendidikan) · **Jeli** (membaca scam & detail) — naik lewat pemakaian.

### C.3 Papan Info Loker (fitur ikon)
```
Sumber loker ──> Daftar listing ──> Cek syarat & tanda bahaya ──> Lamar ──> Tes/wawancara ──> Hasil
  • Tiang/papan      • posisi, gaji,        • (skill Jeli membuka           • peluang = f(syarat
  • Grup chat WA-ish   syarat, lokasi,          petunjuk tambahan)             terpenuhi, Ngomong,
  • Orang dalam        tenggat                                                 Nama Baik, Relasi, RNG)
  • Koran/medsos
```
**Pola loker palsu** (≥ 6 di slice):
1. "Bayar biaya administrasi/seragam dulu."
2. Gaji tidak masuk akal untuk "tanpa pengalaman".
3. Wawancara hanya via chat, minta data pribadi/KTP/OTP.
4. Lokasi kerja kabur / "ditempatkan di luar negeri".
5. Tekanan waktu: "kuota tinggal 2 orang, transfer hari ini!"
6. Skema "rekrut orang lagi dapat bonus" (piramida).
Tertipu → kehilangan uang/data/waktu; efek lanjutan (spam penagih, kena jerat pinjol atas nama pemain).

### C.4 Rumus Lamaran (konseptual)
```
skor = bobot_syarat × (syarat_terpenuhi / syarat_total)
     + bobot_relasi × (Relasi_terkait_NPC)
     + bobot_ngomong × (Skill Ngomong)
     + bobot_nama × (Nama Baik)
     + acak_terkontrol(seed)
peluang diterima = clamp(skor, 5%, 95%)
```
Selalu ada peluang kecil (≥ 5%) agar "nekat" terasa mungkin, dan sisa risiko (≤ 95%) agar tidak ada kepastian. Bobot dikalibrasi lewat simulator.

### C.5 Ekonomi & Utang
- Kebutuhan: kos, makan, transport, kesehatan, cicilan. Biaya naik acak (inflasi event).
- **Utang**: warung (bunga 0, tekanan sosial), koperasi, **pinjol** (cepat, bunga tinggi, penagih), rentenir (butuh relasi), bank (butuh jaminan/ijazah).
- Spiral utang punya **jalur keluar** (jual aset, pindah kerja, bantuan relasi, negosiasi) — agar kegagalan terasa adil.

### C.6 Konsekuensi Tertunda
Antrian "bom waktu": aksi tertentu menjadwalkan event di masa depan (audit, laporan warga, kecelakaan akibat kelalaian, balas budi relasi). Tersimpan di save.

### C.7 Anggaran Hasil (supaya tidak semua bagus)
Target distribusi hasil run untuk pemain "rata-rata" (diverifikasi simulator, [Target]):

| Kategori | Target |
|----------|--------|
| Puncak karier (bos/pimpinan/juragan) | ≤ 35% |
| Mapan/aman (jabatan menengah, stabil) | ~30% |
| Pas-pasan / berputar | ~15% |
| Gagal "menarik" (bangkrut, pinjol, ditipu, PHK) | ≥ 20% |
| Absurd/rahasia | ~5% |

## D. Graf Karier

### D.1 Tingkat
**T0 Serabutan → T1 Pekerja Lapangan → T2 Operator/Spesialis → T3 Mandor/Supervisor/Juragan → T4 Pemilik/Pimpinan**

### D.2 Jalur Utama (v1.0) & Minigame Signature

| # | Jalur | Contoh rantai | Minigame signature | Bahaya khas |
|---|-------|---------------|--------------------|-------------|
| 1 | **Transportasi & Tambang** | Tukang parkir → Juru parkir resmi → Kenek → Supir angkot → **Supir ambulans** → Supir truk tambang → Operator alat berat → Mandor → Pengawas → Manajer → **Bos tambang** | Parkir (arahkan mobil, tarik karcis), Angkot (ngetem & rute), Ambulans (balap waktu, macet, "pak ogah"), Truk (muatan & jalan licin), Mandor (jadwal tim) | Razia, kecelakaan, izin/AMDAL, demo warga, harga komoditas anjlok |
| 2 | **Dagang & Kuliner** | Pedagang asongan → Gerobak gorengan → Warung tegal → Franchise lokal → Juragan kuliner | Racik & layani antrean, atur stok | Rugi bandar, harga bahan naik, razia, keracunan |
| 3 | **Pelabuhan & Logistik** | Kuli panggul → Checker → Mandor dermaga → Ekspedisi kecil → Pemilik ekspedisi | Angkut-susun, hitung muatan | Cedera, penyelundupan (godaan), cuaca |
| 4 | **Konstruksi** | Kuli bangunan → Tukang → Mandor → Pemborong → Kontraktor | Susun/pasang, kelola material & jadwal | Proyek mangkrak, tender curang, K3 |
| 5 | **Birokrasi** | Honorer → Tes CPNS (minigame ujian) → Staf → Kasi → Kabid | Antrean berkas, rapat, laporan | Pungli (godaan), mutasi, audit |
| 6 | **Tani & Agro** | Buruh tani → Penggarap → Petani pemilik → Tengkulak/Koperasi → Eksportir | Tanam-panen, negosiasi harga | Gagal panen, harga jatuh, hama, ijon |
| 7 | **Keamanan & Jasa** | Satpam → Danru → Kepala keamanan → Pemilik jasa keamanan | Patroli, deteksi | "Backing", konflik, lembur |
| 8 | **Kesehatan & Sosial** *(terhubung dari ambulans)* | Cleaning service RS → Petugas ambulans → Pelatihan P3K → Perawat/administrasi RS (butuh Ilmu) | Triase cepat | Burnout, shift malam |
| 9 | **Digital & Kreator** *(pasca-rilis)* | Admin olshop → Kreator konten → Agensi | Edit/rilis konten | Investasi bodong, cancel culture fiktif, pinjol |
| 10 | **Hiburan** *(pasca-rilis)* | Pengamen → Penyanyi organ tunggal → Orkes → Artis lokal | Ritme/panggung | Honor ngaret, manajer nakal |
| 11 | **Politik (satir, fiktif)** *(DLC)* | Tim sukses → Caleg → Anggota dewan | Kampanye, lobi | Janji vs. kenyataan, fiktif total |

### D.3 Diagram: Jalur 1 (Transportasi & Tambang) + Cabang Gagal

```mermaid
flowchart TD
    S([Mulai: Serabutan]) --> P[Tukang Parkir]
    P --> JP[Juru Parkir Resmi]
    P --> KN[Kenek Angkot]
    KN --> SA[Supir Angkot]
    JP --> SA
    SA --> OJ[Ojol / Supir Travel]
    SA --> AMB[Supir Ambulans]
    AMB --> RS[Petugas RS / Kesehatan]
    AMB --> TT[Supir Truk Tambang]
    SA --> TT
    TT --> AB[Operator Alat Berat]
    AB --> MD[Mandor Tambang]
    MD --> PW[Pengawas Lapangan]
    PW --> MG[Manajer Operasional]
    MG --> BOS[[BOS TAMBANG]]
    OJ --> ARM[Pemilik Armada Rental]

    P -. razia / utang warung .-> X1{{Bangkrut / Serabutan lagi}}
    SA -. kecelakaan fatal .-> X2{{Penjara / Kehilangan SIM}}
    TT -. PHK massal harga anjlok .-> X3{{PHK}}
    MG -. suap izin terbongkar .-> X4{{Ditangkap}}
    BOS -. demo warga & izin dicabut .-> X5{{Bangkrut Tambang}}
```

### D.4 Aturan Persimpangan
- **Tonggak** (mis. setelah 6 bulan di satu pekerjaan, atau setelah event kunci) memunculkan pilihan: *lanjut / pindah jalur / ambil risiko / jalan pintas*.
- Setiap opsi punya **petunjuk risiko samar** ("kayaknya aman", "banyak yang kapok") bukan persentase persis; skill Jeli memperjelas petunjuk.
- **Jalur silang** menjamin variasi: ambulans bisa ke RS atau tambang; satpam bisa jadi "backing" dsb.

## E. Event Engine (data-driven)

Contoh skema event (JSON, divalidasi Zod di runtime & CI):

```json
{
  "id": "evt_razia_satpol_pp_01",
  "tags": ["jalanan", "parkir"],
  "when": { "district": "terminal_pasar", "job_in": ["tukang_parkir"], "stat": { "nama_baik": { "lt": 60 } } },
  "weight": 3,
  "text_key": "evt.razia.intro",
  "choices": [
    {
      "id": "kabur",
      "text_key": "evt.razia.kabur",
      "effects": [{ "stat": "energi", "delta": -20 }],
      "chance": { "base": 0.55, "skill": "fisik", "scale": 0.004 },
      "on_fail": [{ "stat": "uang", "delta": -150000 }, { "schedule": "evt_denda_pengadilan", "in_days": 14 }]
    },
    {
      "id": "bayar_damai",
      "text_key": "evt.razia.damai",
      "effects": [{ "stat": "uang", "delta": -50000 }, { "stat": "nurani", "delta": -5 }],
      "schedule": [{ "event": "evt_oknum_balik_minta", "in_days": 30, "prob": 0.4 }]
    }
  ]
}
```
Nilai di atas hanya contoh format. Kunci terjemahan (`text_key`) mengarah ke file bahasa; tidak ada teks di kode.

## F. Katalog Ending (draf; target ≥ 30 di v1.0)

| Kategori | Contoh ending |
|----------|---------------|
| **Puncak** | Bos Tambang Disegani · Juragan Kuliner Nasional · Kontraktor Kondang · Eksportir Kopi |
| **Mapan** | Kepala Seksi Teladan · Mandor Senior Pensiun Damai · Pemilik Armada Rental |
| **Biasa-hangat** | Warung Kecil, Hati Besar · Supir Ambulans Pahlawan Kampung |
| **Gagal menarik** | Terlilit Pinjol · Korban Loker Palsu · Bangkrut Tambang · Gaji Tertahan Selamanya · PHK Massal |
| **Moral/hukum** | Tertangkap KPK-esque (lembaga fiktif) · Dipenjara karena Kelalaian · Whistleblower |
| **Absurd/rahasia** | Viral karena Salah Posting · Dapat Warisan Tak Terduga · Pensiun jadi Pengamen Legendaris · Ending "Balik ke Tukang Parkir, tapi Bos Parkir" |

## G. Cetak Biru Audio

| Elemen | Arahan |
|--------|--------|
| **Palet musik** | Dangdut koplo (kendang), gamelan Jawa/Sunda/Bali (hormat), keroncong, campursari, gambus/melayu, sape-inspired, perkusi daerah; aransemen modern ringan agar tidak jenuh |
| **Adaptif** | Lapisan (*stem*): dasar → ritme → melodi → tegang; berubah per distrik, waktu, dan situasi (kejar-kejaran, utang menumpuk) |
| **Ambient** | Layer lokasi + waktu + cuaca; azan sebagai suasana (tidak di-*loop*, tidak dijadikan bahan lelucon, volume/frekuensi hormat); sirene tambang; pedagang keliling; kentongan |
| **Suara karakter** | "Gumam" gaya khas + seruan ikonik singkat ("Kiri-kiri!", "Ayo, ayo!") |
| **Produksi** | Orisinal; kolaborasi musisi daerah; **dilarang** mengambil lagu populer (risiko hak cipta/royalti) |
| **Teknis** | Format Opus/OGG (web), kompresi seperlunya; streaming musik, SFX preload; audio aktif setelah interaksi pertama |

## H. Arah Visual & Kamera

- **Gaya**: low-poly diorama berwarna hangat, tekstur atlas kecil, siluet jelas (terbaca di layar HP). Palet bervariasi per distrik (kuning-oranye pasar, hijau sawah, biru-baja pelabuhan, oranye-debu tambang).
- **Karakter**: modular (badan, kepala, baju, aksesori) dengan 1 rig bersama; animasi inti: idle, jalan, lari, interaksi, kerja (per profesi 1–3 animasi).
- **Kendaraan**: angkot, ambulans, truk tambang, motor — kontrol arcade (bukan simulasi fisika penuh).
- **Kamera**: third-person *orbit-follow* di belakang bahu; tabrakan kamera; mode "sinematik" saat dialog; jarak bisa diatur.
- **UI**: bergaya "papan pengumuman, kertas selebaran fotokopian, layar HP", tipografi bersahabat & terbaca di layar kecil; palet kontras tinggi.
- **Aset**: dibuat di Blender → GLB (kompresi meshopt/Draco) + tekstur KTX2. Aset hasil generatif AI hanya untuk prototipe/blockout kecuali status lisensi & konsistensi gaya dipastikan.

## I. Pedoman Otentisitas & Keamanan Konten

**Lakukan**
- Rekrut *sensitivity reader* per rumpun budaya yang ditampilkan.
- Humor menyasar **situasi & sistem** (macet, birokrasi, gaji telat, pinjol), bukan identitas kelompok.
- Gunakan nama fiksi untuk tempat, perusahaan, institusi, partai. Parodi merek dibuat orisinal.
- Dialek/bahasa daerah sebagai bumbu, diperiksa penutur asli.
- Tampilkan profesi dengan martabat; tiap pekerjaan punya sisi manusiawi.

**Hindari**
- Karikatur etnis/agama; menjadikan ritual keagamaan lelucon.
- Rokok/miras eksplisit, narkoba, judi (simulasi), kekerasan grafis, konten seksual (demi rating 13+/15+).
- Menyebut nama tokoh/instansi/perusahaan nyata.
- Glorifikasi korupsi/penipuan — konsekuensi selalu nyata.

**Proses**: daftar periksa konten sensitif per rilis; ulasan kultural di akhir Alpha & Beta; kanal laporan komunitas.

---

# BAGIAN II — CETAK BIRU TEKNIS

> **PEMBARUAN v0.2**: keputusan stack (ADR-1, 2, 5, 6, 7, 10 di §J.1) **digantikan** oleh [06 — Tech Stack Rust](06-Tech-Stack-Rust.md) (Rust + Bevy). Peta dunia kini berbasis OpenStreetMap — lihat [05 — Peta & Pipeline OSM](05-Map-OSM-Pipeline.md). Isi §J di bawah dipertahankan sebagai **rencana cadangan** (TS + Babylon.js) dan rujukan konsep arsitektur (core headless, konten data-driven, simulator keseimbangan) yang tetap berlaku.
> Bagian §B (Dunia) kini dibaca bersama dokumen 05: distrik di tabel §B dibangun dari Region Pack OSM yang dikolase; semua nama tetap fiktif. Catatan "Bali/Kalimantan-esque" hanyalah rujukan internal.

## J. Arsitektur

### J.1 Keputusan Arsitektur (ADR ringkas)

| ADR | Keputusan | Alasan | Alternatif & kapan beralih |
|-----|-----------|--------|-----------------------------|
| ADR-1 | **Bahasa**: TypeScript (strict) | Satu bahasa untuk sim + render + UI; ekosistem web | — |
| ADR-2 | **Engine 3D**: **Babylon.js** (WebGL2 baseline, WebGPU progresif) | Engine lengkap (kamera, input, loader, UI helper); cocok untuk tim kecil, tidak perlu merakit semua sendiri. Hasil riset: Babylon sudah punya `WebGPUEngine`, tapi di WebView mobile kerap jatuh ke WebGL2 → **jadikan WebGL2 baseline** | **Three.js** bila ingin bundle lebih kecil & kontrol penuh (lebih banyak kode sendiri). **Godot 4** bila hasil spike menunjukkan web/mobile WebView tak memadai: ekspor web memakai renderer *Compatibility* (WebGL2) dan sebaiknya tanpa thread agar tak butuh header COOP/COEP; ekspor native desktop/mobile lebih kuat |
| ADR-3 | **Core simulasi terpisah & headless** (`game-core`) | Dapat diuji, deterministik, dipakai semua platform, dan dijalankan di CI untuk simulator keseimbangan | — |
| ADR-4 | **Konten sebagai data** (JSON/YAML + skema Zod) | Writer menambah konten tanpa dev; validasi di CI | Ink/inkjs untuk dialog panjang bila perlu |
| ADR-5 | **UI overlay HTML/CSS** (Preact atau Svelte ringan) di atas kanvas | Teks/aksesibilitas/lokalisasi lebih mudah dibanding UI di dalam 3D | Babylon GUI untuk elemen in-world |
| ADR-6 | **Desktop**: **Tauri 2** | Ukuran kecil; memakai WebView OS (Windows: WebView2 berbasis Chromium) | **Electron** bila WebGL di WebKitGTK (Linux)/macOS bermasalah atau integrasi Steam butuh Chromium konsisten (gate G-D) |
| ADR-7 | **Mobile**: **Capacitor** (WebView Android/iOS) | Ekosistem plugin IAP/iklan matang (*klaim umum; belum diverifikasi untuk versi terbaru*) | **Tauri 2 mobile** (stabil sejak 2.0, tetapi ekosistem plugin untuk iklan/IAP belum diverifikasi); **Godot native** bila WebView mobile gagal capai 30 FPS |
| ADR-8 | **Persistensi**: IndexedDB (web/mobile WebView), file lokal (desktop), save berversi + migrasi | | Cloud save fase akhir |
| ADR-9 | **Backend minimal**: tidak ada di MVP. Opsional: layanan serverless untuk cloud save, validasi pembelian, statistik ending | Offline-first, biaya ops ≈ 0 awal | Pilih vendor saat fase 5 |
| ADR-10 | **Monorepo** pnpm workspaces | Berbagi `game-core`/`content`/`ui` antar app | — |

> **Gate G0 (spike teknis)** mengesahkan atau mengubah ADR-2/6/7 berdasarkan pengukuran nyata di perangkat target — bukan opini.

### J.2 Diagram Komponen

```mermaid
flowchart LR
    subgraph Content["packages/content"]
        C1[Karier JSON]
        C2[Event JSON]
        C3[Loker & Scam JSON]
        C4[Dialog dan Bahasa]
    end
    subgraph Core["packages/game-core (headless, deterministik)"]
        S1[State dan Stat]
        S2[Mesin Event]
        S3[Graf Karier]
        S4[Ekonomi dan Utang]
        S5[Loker dan Lamaran]
        S6[Save dan Migrasi]
        S7[RNG ber-seed]
    end
    subgraph Engine["packages/engine-3d (Babylon.js)"]
        E1[Scene dan Distrik Streaming]
        E2[Character Controller]
        E3[Kamera 3rd Person]
        E4[Minigame Runtime]
        E5[Audio Adaptif]
    end
    subgraph UI["packages/ui (HTML/CSS)"]
        U1[HUD]
        U2[HP In-Game]
        U3[Menu dan Pengaturan]
        U4[Dialog dan Event]
    end
    Content -->|divalidasi Zod| Core
    Core <-->|command / event bus| Engine
    Core <--> UI
    Engine --- UI
    subgraph Apps["apps/*"]
        A1[web - Vite PWA]
        A2[desktop - Tauri 2]
        A3[mobile - Capacitor]
    end
    Engine --> Apps
    UI --> Apps
    Core --> Apps
    Apps --> Platform[Platform Adapter: storage, input, IAP, ads, achievements]
```

### J.3 Struktur Repo (usulan)

```
info-loker/
├─ apps/
│  ├─ web/            # Vite + PWA
│  ├─ desktop/        # Tauri 2 (src-tauri)
│  └─ mobile/         # Capacitor (android/, ios/)
├─ packages/
│  ├─ game-core/      # sim headless (TS murni, tanpa DOM/Babylon)
│  ├─ content/        # data karier/event/loker/bahasa + skema Zod
│  ├─ engine-3d/      # Babylon.js: scene, controller, kamera, minigame
│  ├─ ui/             # komponen HUD/menu/HP
│  └─ platform/       # adapter: storage, input, purchases, achievements
├─ tools/
│  ├─ balance-sim/    # simulator Monte-Carlo ribuan "kehidupan"
│  ├─ content-lint/   # validasi skema & referensi silang
│  └─ asset-pipeline/ # Blender→GLB, kompresi tekstur
├─ docs/              # dokumen ini
└─ .github/workflows/ # CI/CD
```

### J.4 Pola Inti
- **State immutable + command/event**: UI & 3D mengirim *command* (mis. `ApplyJob`, `ChooseOption`), core menghasilkan *event* yang dikonsumsi render/audio/UI.
- **Fixed-timestep logic** untuk sim harian; render terpisah.
- **Minigame** = modul berantarmuka seragam: `start(ctx) → result {skor, efek}`; hasil diserahkan ke core. Auto-resolve memakai fungsi yang sama dengan model statistik.
- **Platform adapter**: antarmuka `Storage`, `Input`, `Purchases`, `Ads`, `Achievements` dengan implementasi per platform.

### J.5 Model Data Inti (ringkas, TypeScript)

```ts
type StatKey = 'uang'|'utang'|'energi'|'kesehatan'|'waras'|'namaBaik'|'relasi'|'nurani';
interface RunState {
  schemaVersion: number; seed: number; day: number; age: number;
  stats: Record<StatKey, number>; skills: Record<string, number>;
  jobId: string; tenureDays: number;
  pendingEvents: { eventId: string; dueDay: number }[];   // bom waktu
  flags: Record<string, boolean|number>; npcRelations: Record<string, number>;
  history: string[];                                       // jejak keputusan -> ending
}
interface JobNode { id: string; track: string; tier: 0|1|2|3|4; wagePerDay: number;
  requires: Requirement[]; leadsTo: { jobId: string; when: Condition }[];
  minigame?: string; riskProfile: string[]; }
```

### J.6 Anggaran Performa [Target]

| Metrik | Desktop | Mobile menengah |
|--------|---------|-----------------|
| FPS | 60 | 30 |
| Draw call per frame | ≤ 800 | ≤ 300 |
| Segitiga di layar | ≤ 1,5 juta | ≤ 300 ribu |
| Memori GPU tekstur | ≤ 1 GB | ≤ 256 MB |
| Cahaya dinamis | ≤ 4 | ≤ 1 (sisanya *baked*) |
| Muat awal web | ≤ 20 MB | ≤ 20 MB |

Teknik: instancing, atlas tekstur, LOD, occlusion sederhana per distrik, *baked lighting*, KTX2/meshopt, pooling objek, penonaktifan fitur otomatis berdasarkan benchmark awal (kualitas adaptif).

### J.7 Build & Rilis per Platform

| Platform | Build | Distribusi | Catatan |
|----------|-------|-----------|---------|
| Web | `vite build` + Service Worker (PWA) | Hosting statis/CDN (+ itch.io) | Cache aset, header keamanan; tak butuh header COOP/COEP bila tanpa thread |
| Desktop | Tauri bundler (MSI/NSIS, dll.) | Steam, itch.io | Integrasi Steamworks (achievements/cloud) → riset di Fase 5 |
| Android | Capacitor → AAB | Google Play | Uji ≥ 5 perangkat; kebijakan IAP/iklan |
| iOS | Capacitor → Xcode | App Store | Butuh Mac & akun developer; tahap lanjut |

### J.8 CI/CD & Kualitas
- GitHub Actions: lint, typecheck, unit test (Vitest), `content-lint`, build web, uji asap web dengan Playwright, artefak desktop/mobile terjadwal.
- **Tes inti**: unit test deterministik untuk game-core (cakupan ≥ 80%), uji properti untuk graf karier (tak ada node buntu/jalan keluar yatim).
- **Visual/performa**: skenario benchmark otomatis (FPS/memori) di tiap rilis kandidat.

### J.9 Simulator Keseimbangan (kunci "tidak semua bagus")
`tools/balance-sim` menjalankan ≥ 10.000 "kehidupan" headless dengan beberapa strategi bot (aman, nekat, moral, rakus, acak) dan melaporkan: distribusi ending, rata-rata panjang run, pekerjaan paling/jarang dipilih, titik kebuntuan utang. CI menggagalkan build bila distribusi menyimpang dari §C.7 melebihi toleransi.

### J.10 Keamanan & Privasi
- Tanpa rahasia di klien; kunci API hanya di server/serverless.
- Validasi pembelian di server (web/mobile) bila ada.
- Save ber-checksum ringan (anti-korupsi, bukan anti-cheat ketat).
- Analytics opt-in & minim data; kebijakan privasi; mematuhi UU PDP (konfirmasi legal).
- Rantai pasok: kunci versi dependensi (lockfile), audit berkala.

### J.11 Risiko Teknis & Mitigasi

| Risiko | Mitigasi |
|--------|----------|
| FPS mobile WebView rendah | Spike G0; kualitas adaptif; opsi 2.5D; opsi Godot native |
| Konteks WebGL hilang di iOS/Android WebView saat memori tinggi | Anggaran memori ketat; pemulihan konteks; uji tahan lama |
| Audio diblokir sampai interaksi | Layar "Ketuk untuk mulai" (FR-093) |
| WebKitGTK (Linux) lemah | Tunda Linux atau pakai Electron |
| Ledakan konten vs. kapasitas | Kit modular, data-driven, prioritas MoSCoW |
| Save rusak antar versi | `schemaVersion` + migrasi + tes migrasi |

---

*Sumber riset teknis: hasil pencarian web atas dokumentasi/artikel Godot (ekspor web Compatibility & mode tanpa thread), Babylon.js vs Three.js (dukungan WebGPU, fallback WebGL2 di WebView), Tauri 2 (dukungan mobile stabil, WebView OS). Ringkasan itu perlu dikonfirmasi lagi lewat prototipe dan dokumentasi resmi sebelum keputusan final.*
