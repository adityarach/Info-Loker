# 05 — Spesifikasi Peta & Pipeline OpenStreetMap

**Produk**: INFO LOKER · **Versi**: 0.2 (draft) · **Tanggal**: 24 Des 2026
Dokumen terkait: [PRD](02-PRD.md) · [Blueprint](03-Blueprint.md) · [Tech Stack Rust](06-Tech-Stack-Rust.md) · [Legal](08-Legal-Compliance-Satire.md) · [Spike G0](09-Spike-Plan-G0.md)

> **Status**: spesifikasi rencana. Belum ada kode pipeline yang ditulis atau data yang diunduh. Klaim teknis/legal yang berasal dari ringkasan pencarian ditandai **[perlu verifikasi]**.

---

## 1. Permintaan & Cara Menyelaraskannya

Permintaan Anda: peta game **persis sama dengan OpenStreetMap (OSM) Indonesia, sedetail mungkin**. Keputusan sebelumnya: **tidak boleh memakai nama tempat nyata di Indonesia** (dan tone satir sangat berani). Dua hal ini bertabrakan bila ditafsirkan literal, sehingga dokumen ini menetapkan tafsiran berikut. **Mohon koreksi bila salah.**

| Aspek | Keputusan (usulan) |
|-------|--------------------|
| **Geometri & topologi** | Diambil dari OSM: jalan, persimpangan, jumlah lajur, satu arah, jembatan/terowongan, rel, sungai, jejak bangunan (footprint), lahan (permukiman, pasar, industri, sawah, area tambang), taman |
| **Nama & teks** | **Dibuang seluruhnya**; diganti nama fiktif hasil generator. Tidak ada nama jalan, desa, kota, toko, perusahaan, atau instansi nyata di dalam game |
| **Lokasi nyata dikenali?** | Tata ruang tetap mirip kawasan asalnya (itu intinya), tetapi **kolase**: tiap distrik game memakai potongan dari kawasan berbeda, diputar/dicermin/digeser, dan digabung menjadi satu "Kota Gemah Ripah". Tidak ada satu kota nyata yang direproduksi utuh |
| **Cakupan** | Bukan seluruh Indonesia. Dunia dibangun dari beberapa **Region Pack** (lihat §3). Detail maksimum **di dalam** area bermain; di luar itu hanya latar siluet |
| **Peristiwa & tokoh** | 100% fiktif, termasuk lokasi tambang (tidak ada kejadian yang dikaitkan dengan lokasi/perusahaan nyata) |

**Mengapa tidak "seluruh Indonesia persis"?** (fakta dari pencarian, **[perlu verifikasi]** angka persisnya)
- Ekstrak OSM Indonesia di Geofabrik ±1,6 GB (`.osm.pbf`), Jawa ±859 MB, Sumatra ±270 MB, Sulawesi ±151 MB, Kalimantan ±141 MB. Itu hanya data mentah vektor; mengubahnya jadi 3D dengan detail penuh berarti ratusan GB–TB aset, di luar jangkauan unduhan web/mobile dan kemampuan satu pembuat.
- Kualitas data tidak merata: Jakarta dan Surabaya sangat lengkap untuk footprint bangunan, tetapi tag tinggi bangunan (`height`, `building:levels`) jarang di luar pusat bisnis; Kalimantan bercak-bercak dan nyaris tanpa tag tinggi. Artinya "persis" untuk tinggi bangunan **tidak mungkin** — dipakai heuristik (§5.5).

## 2. Lisensi & Kewajiban Data (ringkas; detail di dokumen 08)

Berdasarkan ringkasan pencarian (merujuk openstreetmap.org dan osmfoundation.org) **[perlu verifikasi ke teks resmi & penasihat hukum]**:

- Data OSM berlisensi **ODbL**. Game 3D yang dikompilasi dari data OSM dapat diperlakukan sebagai **Produced Work** — kode game, aset, dan logika Anda **tidak** wajib dibuka (share-alike tidak menjangkau Produced Work), **dengan syarat** aset yang dikirim bukan "pintu belakang" untuk mengekstrak data vektor OSM aslinya dengan mudah.
- **Atribusi wajib** pada publikasi: “© OpenStreetMap contributors”, pernyataan lisensi ODbL, dan tautan ke https://www.openstreetmap.org/copyright (di layar Kredit/Tentang, halaman toko).
- Jika Anda **mengubah** data OSM sebagai basis data dan mendistribusikan basis data itu, share-alike berlaku. Karena itu: **jangan merilis hasil olahan vektor (graf jalan, footprint) dalam format terbuka**; kirim hanya mesh ter-bake + graf navigasi minimal; simpan sumber olahan internal. Keputusan final soal apakah graf navigasi di klien dianggap "basis data turunan" harus dikonfirmasi hukum.
- Pakai **ekstrak (Geofabrik/planet)** untuk unduhan massal; jangan memukul server tile/Nominatim/Overpass publik untuk keperluan massal **[perlu verifikasi kebijakan penggunaan]**.
- Data elevasi (DEM) bukan bagian OSM — lisensinya terpisah dan harus dicek per sumber (§5.4).

## 3. Region Pack (rencana cakupan)

Satu Region Pack = area bermain ±2×2 km hingga ±4×4 km (final diputuskan di spike) yang di-bake menjadi chunk. Kandidat sumber *internal* (tidak tampil di game):

| Pack (nama fiksi) | Karakter | Sumber kandidat internal | Kualitas data (hasil pencarian) | Distrik game |
|-------------------|----------|--------------------------|----------------------------------|--------------|
| **P1 Pusat Kota Padat** | Pasar, terminal, kampung padat, ruko | Kawasan urban Jawa (data terlengkap) | Footprint sangat lengkap; tinggi bangunan sedang di CBD | Terminal & Pasar Gemah, Kampung Kos Mawar, Perumahan & Kantor |
| **P2 Pelabuhan & Industri** | Dermaga, gudang, pabrik | Kota pelabuhan/industri besar | Footprint baik, tinggi sparse | Pelabuhan Sungai Bahari, Kawasan Industri Jaya Raya |
| **P3 Tambang & Hutan Tepi** | Area quarry/tambang, jalan hauling, mes | Wilayah tambang (Kalimantan/lain) | Patchy; footprint rendah–sedang, tinggi nyaris nol | Bumi Rata |
| **P4 Desa & Sawah** | Sawah, desa linier, irigasi | Pedesaan Jawa | Jalan baik; bangunan variatif | Lembah Sawah Subur |
| **P5 Pesisir/Wisata** (pasca-rilis) | Resor, pantai | Kawasan wisata | Tergantung | Pulau Wisata Pasir Emas |

Pilihan lokasi spesifik dilakukan di G0 oleh **skor kelayakan**: kepadatan fitur, kelengkapan tag, keragaman bentuk, risiko dikenali (hindari landmark ikonik, lokasi sensitif, objek vital, instansi, tempat ibadah penting sebagai pusat adegan).

**Peta gabungan**: distrik disusun lewat "jembatan" fiktif (jalan tol/sungai/rel) dengan zona transisi agar tak terlihat tersambung secara geografis.

## 4. Diagram Pipeline

```mermaid
flowchart TD
    A[Ekstrak OSM .osm.pbf per pulau] --> B[S1 Pilih AOI per pack - bbox/poligon]
    B --> C[S2 Parse fitur: jalan, bangunan, lahan, air, rel, POI]
    C --> D[S3 Anonimisasi: hapus nama/teks, generator nama fiktif, cek tabrakan]
    D --> E[S4 Transformasi kolase: putar, cermin, geser, potong]
    E --> F[S5 Semantik: peta tag ke peran gameplay]
    F --> G[S6 Terrain opsional dari DEM]
    G --> H[S7 Generasi 3D low-poly: jalan, bangunan, prop]
    H --> I[S8 Chunking dan LOD]
    I --> J[S9 Graf navigasi dan slot pekerjaan/POI]
    J --> K[S10 Validasi otomatis: geometri, budget, bebas nama nyata]
    K --> L[S11 Paket: chunk biner terkompresi + manifest]
    L --> M[(CDN web / bundel desktop / bundel mobile)]
```

## 5. Tahapan Rinci

### 5.1 S1–S2 Akuisisi & Parsing
- Input: `.osm.pbf` per pulau/wilayah (unduh dari ekstrak, bukan API publik).
- Parsing streaming di Rust (crate `osmpbf` disebut dalam riset; **[verifikasi versi & API di docs.rs saat implementasi]**).
- Fitur yang diambil: `highway=*` (+`lanes`, `oneway`, `bridge`, `tunnel`, `layer`, `surface`, `lit`, `sidewalk`), `building=*` (+`building:levels`, `height`, `roof:*`), `landuse=*`, `natural=water`, `waterway=*`, `railway=*`, `leisure=park`, `amenity=*` terpilih (marketplace, parking, bus_station, hospital, clinic, school, fuel, place_of_worship, dll.), `barrier=*`, `public_transport=*`/`highway=bus_stop`.
- Relasi multipolygon (bangunan berlubang, area air besar) ditangani eksplisit; fitur tak valid dibuang & dilaporkan.
- Tag area tambang/dermaga yang tepat (mis. `landuse=quarry`, tag pelabuhan) **dicek di taginfo/wiki OSM saat implementasi**; jangan berasumsi.

### 5.2 S3 Anonimisasi (wajib, otomatis, diuji)
1. **Hapus semua tag teks**: `name*`, `alt_name`, `old_name`, `official_name`, `addr:*`, `brand`, `operator`, `network`, `ref` (nomor jalan), `phone`, `website`, `email`, `description`, `note`, `wikipedia`, `wikidata`, dll. Prinsipnya *whitelist* tag yang boleh bertahan, bukan blacklist.
2. **Generator nama fiktif** bergaya Indonesia (silabel/afiks Jawa, Sunda, Batak, Bugis, Melayu, dll.) untuk jalan, kampung, distrik, toko. Nama tidak boleh ofensif.
3. **Cek tabrakan**: kumpulkan seluruh nilai `name` dari ekstrak sumber → *bloom filter/set*; tolak nama hasil generator yang identik atau sangat mirip (jarak edit kecil) dengan nama nyata di area yang sama atau terkenal nasional.
4. **Perlakuan khusus**: tempat ibadah, makam, sekolah, rumah sakit, kantor polisi/pemerintah/militer diberi bentuk generik dan **tidak dijadikan latar lelucon**; instansi satir selalu fiktif (Blueprint §I, dokumen 08).
5. Uji CI: pemindai yang gagal bila string nama nyata (dari set sumber) muncul di artefak keluaran (manifest, tekstur, data lokalisasi).

### 5.3 S4 Transformasi Kolase
- Per pack: rotasi acak (kelipatan 90° atau sudut bebas), cermin, geser origin, potong poligon batas.
- Tujuan: menghilangkan orientasi/kesamaan persis dengan lokasi asal tanpa merusak topologi lokal (kemacetan, pola kampung padat, geometri persimpangan tetap otentik).

### 5.4 S6 Terrain
- OSM tidak memuat elevasi. Opsi: **DEM** (mis. SRTM atau Copernicus DEM) untuk bukit/lembah — **cek lisensi & atribusi masing-masing [perlu verifikasi]**; atau datar + variasi prosedural ringan di v1.
- Tambang: lubang/teras (benches) dimodelkan prosedural dari poligon area tambang (kedalaman terkontrol), bukan dari data nyata.

### 5.5 S7 Generasi 3D Low-Poly
| Elemen | Aturan |
|--------|--------|
| **Jalan** | Pita mesh dari centerline; lebar dari kelas `highway` & `lanes` (tabel lebar default); marka & trotoar sebagai tekstur/atlas; jembatan = deck dinaikkan + pilar; terowongan = portal sederhana; persimpangan dihaluskan |
| **Bangunan** | Footprint disederhanakan (Douglas–Peucker/Visvalingam, toleransi ≈ 0,5–1 m [Target]); ekstrusi tinggi: `height` bila ada → `building:levels × 3 m` → heuristik (tipe `building=*`, luas footprint, zona lahan, jarak ke pusat) dengan *seed* deterministik; atap datar/pelana/limasan sederhana dari tag/aturan; fasad via atlas tekstur + variasi warna per distrik |
| **Lahan** | Permukiman/komersial/industri/sawah/taman = tekstur ground + prop prosedural (pohon, tiang listrik, kabel sederhana, lapak pasar, parkiran, spanduk loker) |
| **Air** | Poligon air; sungai sebagai ribbon; dermaga prosedural |
| **Prop khas Indonesia** | Warung/gerobak, pos ronda, tiang listrik dengan selebaran **INFO LOKER** (papan loker), angkot, pak ogah/jalur putar, spanduk, jemuran, motor parkir |
| **Gaya** | Palet terbatas, flat/low-poly, siluet tebal, tanpa tekstur foto, shader murah |

### 5.6 S8 Chunking, LOD, Streaming
- Grid chunk (mis. 128–256 m [Target; final dari spike]); tiap chunk memuat mesh statis ter-merge per material, instance prop, collider sederhana, referensi navigasi.
- LOD: LOD0 ≤ 150 m (detail penuh), LOD1 ≤ 400 m (bangunan tanpa prop), LOD2 siluet blok/impostor.
- Format biner kustom, versi-skema, terkompresi (zstd/brotli, kompresi mesh seperti meshopt — **[verifikasi crate & kompatibilitas WASM]**); manifest berisi hash.
- Streaming asinkron berdasarkan posisi pemain; anggaran memori dan *hitch* dipantau.

### 5.7 S9 Semantik & Slot Gameplay
| Tag OSM (sumber) | Peran di game |
|------------------|---------------|
| `amenity=parking`, tepi jalan ramai | Lahan **tukang parkir** |
| `amenity=marketplace`, `shop=*` | Pasar/lapak; peluang dagang |
| `highway=bus_stop`, `amenity=bus_station` | Titik ngetem angkot; terminal; papan loker utama |
| `amenity=hospital/clinic` | Tujuan ambulans; pekerjaan sektor kesehatan |
| `landuse=industrial`, gudang | Kawasan industri, kuli, satpam |
| area tambang (tag diverifikasi) | Bumi Rata: truk, alat berat, mandor |
| `landuse=farmland` | Sawah, petani, tengkulak |
| `landuse=residential` dengan kepadatan tinggi | Kampung kos; NPC tetangga |
| jaringan `highway` | Graf lalu lintas (angkot/ambulans/truk), rute fiktif (bukan rute nyata) |

Penempatan loker (papan fisik), NPC, pekerjaan, dan event diatur oleh generator berbasis aturan + *seed*; desainer dapat menimpa lewat file "pin" manual per pack.

### 5.8 S10 Validasi Otomatis
- Geometri: tidak ada poligon degenerate/self-intersect di mesh akhir; mesh *watertight* bila perlu collider.
- Budget: segitiga & draw call per chunk di bawah batas; ukuran chunk terkompresi di bawah batas.
- Navigasi: seluruh POI kunci terhubung (tidak ada pulau tak terjangkau).
- Kepatuhan: tidak ada nama nyata (§5.2), atribusi hadir di data kredit.
- Visual: tangkapan layar otomatis per chunk sampel untuk tinjauan manusia.

## 6. Skala & Anggaran [Target — diukur di Spike G0]

| Metrik | Desktop | Mobile menengah | Web |
|--------|---------|-----------------|-----|
| Radius muat aktif | ≥ 400 m | ≈ 250 m | ≈ 250–300 m |
| Draw call/frame | ≤ 800 | ≤ 300 | ≤ 300 |
| Segitiga aktif | ≤ 1,5 juta | ≤ 300 ribu | ≤ 300 ribu |
| Ukuran per pack (terkompresi) | ≤ 250 MB | ≤ 120 MB | streaming, muat awal ≤ 20 MB |
| Waktu muat chunk | ≤ 100 ms (latar) | ≤ 200 ms | ≤ 200 ms |

**Skala dunia**: geometri 1:1; jarak ditekan dengan kendaraan, angkot/ojek cepat, dan *fast travel*. Opsi kompresi 1:2–1:4 untuk jalan non-kritis jika playtest menunjukkan jalan kaki terlalu lama (diputuskan setelah playtest slice).

## 7. Peta & Konten Berani (batas)

Satir sangat berani diizinkan **terhadap situasi fiktif**: instansi fiktif, perusahaan tambang fiktif, tokoh fiktif. Lokasi hasil kolase dari area nyata **tidak boleh** dipasangkan dengan tuduhan korupsi/kejahatan yang identik dengan lokasi/entitas nyata yang masih bisa dikenali (mis. replika persis satu tambang nyata dengan skandal nyata). Aturan operasional ada di dokumen 08.

## 8. Alat & Struktur Kode (rencana)

- `tools/osm-baker/` (crate Rust CLI): `fetch` (catatan sumber, bukan unduh otomatis massal), `extract`, `anonymize`, `collage`, `bake`, `validate`, `pack`.
- Konfigurasi per pack: `packs/<id>/pack.toml` (bbox/poligon, seed, transformasi, kelas jalan→lebar, palet, pin manual).
- Reproduksibilitas: output deterministik (seed + versi input + versi baker) → hash manifest tercatat.
- Data mentah & olahan disimpan **di luar repo** (ukuran, lisensi); repo hanya menyimpan konfigurasi, hash, skrip.

## 9. Risiko Peta

| ID | Risiko | Mitigasi |
|----|--------|----------|
| M1 | Ukuran/detail melampaui anggaran mobile/web | LOD agresif, radius muat kecil, pack kecil, kompresi; skala 1:2 untuk jalan non-kritis |
| M2 | Tinggi bangunan tidak ada → kota terlihat datar/ janggal | Heuristik deterministik + variasi; landmark prosedural |
| M3 | Area terlalu mudah dikenali → risiko hukum/reputasi | Kolase, transformasi, hindari landmark, tinjauan hukum, nama fiktif |
| M4 | Kualitas data buruk di P3 (tambang) | Hibrida: footprint nyata minimal + prosedural; fallback sepenuhnya prosedural |
| M5 | Distribusi data dianggap basis data turunan (ODbL) | Kirim hanya mesh ter-bake; konsultasi hukum; atribusi benar |
| M6 | Waktu pembuatan pipeline mendominasi proyek | Time-box 6–8 minggu untuk MVP pipeline (P1 saja); tambah pack bertahap |
| M7 | Tabrakan nama dengan tempat nyata | Cek bloom filter + pemindai CI |
| M8 | Data kadaluarsa/berubah | Kunci versi ekstrak per rilis; tidak auto-update |

## 10. Keputusan yang Diminta dari Anda

1. Setujui tafsiran §1 (geometri nyata + nama fiktif + kolase)? Atau Anda ingin satu kota nyata direplikasi utuh (risiko hukum/reputasi lebih tinggi, dan bertentangan dengan keputusan "tanpa nama tempat Indonesia")?
2. Prioritas pack: P1 dulu (rekomendasi) lalu P2→P4→P3?
3. Seberapa jauh "persis" yang dibutuhkan: topologi jalan & footprint (rekomendasi) atau juga detail interior/fasad (di luar jangkauan solo)?
