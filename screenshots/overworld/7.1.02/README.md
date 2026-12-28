# 7.1.02 · Tanah dan tapak di Fatmawati

28 Desember 2026 · [Rencana](../../../docs/10-Realisme-Overworld.md) · [Pembanding 7.1.01](../7.1.01/README.md) · Kode `3e6bf32` · Penilai internal Codex

**Status terbaru 28 Desember 2026 — 7.1.02 REVISI.** Penilaian visual sebagian. Keputusan ini menggantikan kesimpulan internal di akhir laporan. Langkah 7.1.03 ditunda.

## Temuan eyeballing pengguna

Pengguna melaporkan masalah berulang saat memeriksa tampilan secara manual.

| Temuan | Yang perlu dibuktikan saat revisi |
|---|---|
| Banyak gedung tampak tenggelam. Tanah terlihat menembus bangunan. | Periksa keempat sisi bangunan, terutama sisi menanjak. Tanah tidak boleh menutupi pintu, jendela atau lantai dasar yang seharusnya terlihat. Periksa juga sisi menurun agar fondasi tidak melayang. |
| Banyak gundukan menyerupai bukit di tengah kota. | Bandingkan profil tanah hasil render dengan data elevasi di jalan dan di seluruh tapak. Periksa juga batas petak. Pertahankan lereng yang didukung data. Di wilayah tinggi sekalipun, bangunan harus berpijak wajar. |
| Jalan dan bangunan tampak saling menembus. Pengguna juga melihat tumpang tindih lain. | Telusuri seluruh lebar jalan hingga tepinya, termasuk tikungan dan gang. Periksa perpotongan permukaan jalan dengan dinding dan tapak pada ketinggian yang sama. Bedakan dari lintasan bertingkat yang sah. Catat benturan lain secara terpisah. |

**Batas bukti.** Lokasi persis, sudut kamera dan tangkapan layar dari pemeriksaan pengguna belum tersedia. Penyebab belum dipastikan. Ini temuan visual. Perilaku tabrakan pemain belum diuji. Jarak minimum 0,52 m pada rute kamera hanya mengukur lintasan tersebut. Angka itu tidak menjamin seluruh permukaan jalan bebas dari bangunan.

**Tindakan pertama untuk akun berikutnya.** Reproduksi contoh terburuk sebelum menyunting kode. Mulai dari sampel lama Fatmawati–Banjarsari IV dan Malioboro, lalu periksa blok di luar rute kamera. Keduanya titik awal pencarian, lokasi temuan pengguna belum diketahui. Simpan koordinat, arah, tinggi kamera, profil dan gambar dari jalan serta udara. Jika belum terulang, catat cakupan pencarian dan biarkan temuan terbuka.

**Sebelum menutup 7.1.02**, bandingkan tiap kasus dari kamera yang sama sebelum dan sesudah revisi, termasuk rekaman bergerak dan sudut terburuk. Catat hasil per kasus, uji teknis yang relevan dan biaya frame. Periksa kembali kolong JORR dan MRT agar perbaikan lama tetap berfungsi. Selama masalah utama masih terlihat, pertahankan status Revisi.

## Hasil pengujian awal sebelum umpan balik

**Penilaian awal pada sampel geometri dasar.** Ruang di bawah JORR kini terbaca dari jalan. Dua titik ukur pada jalur barat memberi jarak aspal–bawah dek 5,63 m dan 5,65 m. Keduanya adalah hasil model. Tinggi fisik JORR di lokasi ini belum tersedia dalam data yang diperiksa.

| Dari selatan, sebelum | Posisi sama, sesudah |
|---|---|
| ![JORR sebelum](kolong-sebelum.png) | ![JORR sesudah](kolong-sesudah.png) |

[Video awal](../7.1.01/jakarta-standar.mp4) · [Video sesudah](jakarta-standar.mp4) · [Tiga lintasan standar](hasil.csv) · [Log dan pose](pengukuran.zip)

## Denah dan elevasi

![Sumbu jalan, tapak, rute dan potongan vertikal JORR](denah.svg)

Denah memakai koordinat dari indeks Indonesia lokal. Garis ungu menunjukkan sumbu, ketebalannya simbolis. Lintasan merah mengikuti [titik kamera](../../../apps/info_loker/src/overworld/benchmark.rs). Bandingkan dengan [sudut udara sebelum](../7.1.01/jakarta-udara-standar-sebelum.png) dan [sesudah](udara-sesudah.png). Angka di bawah memakai meter vertikal. Ketelitian desimal berguna untuk memeriksa perhitungan ulang. Resolusi horizontal DEM sekitar 38 m.

| Titik uji lintang, bujur | DEM | Aspal, paving atau air | Bawah dek | Atas dek |
|---|---:|---:|---:|---:|
| Utara −6.292151, 106.795185 | 38,019 | 38,369 | 43,996 | 45,146 |
| Di antara dek −6.292236, 106.795184 | 37,268 | 37,618 | — | — |
| Selatan −6.292324, 106.795182 | 36,651 | 37,001 | 42,653 | 43,803 |
| Kamera mata −6.291060, 106.795182 | 43,542 | 43,892 | 63,114 (MRT) | 65,044 (MRT) |
| Gang −6.290477, 106.794999 | 43,282 | 43,632 | — | — |
| Kolam −7.800680, 110.365510 | 111,551 | 110,922 | — | — |

[Uji geometri](../../../apps/info_loker/src/overworld/geometry_tests.rs) memotong segitiga hasil generator secara vertikal. Pada rute sepanjang 60 detik, 1.201 sampel termasuk titik akhir memberi rentang DEM 39,081–43,998 m. Tidak ada sampel yang mengenai batas bangunan atau penghalang yang diuji. Jarak terdekat ke tapak di dua petak adalah 0,524 m dalam proyeksi lokal, sekitar 0,52 m setelah koreksi lintang. Tes ini tidak menyimulasikan kendali pemain, seluruh akses pejalan kaki, kanopi atau benda bergerak.

Di sekitar peralihan z17 (104418, 67831) → (104418, 67830), 54 sampel dalam pita ±5 m memiliki segitiga tanah dan permukaan jalan. Selisih terbesar antara pijakan dan segitiga terdekat sekitar 0,00001 m. Kedua petak memakai satu DEM z14. Batas antara sumber DEM berbeda belum diuji di koridor ini.

## Sumber dan perkiraan

- **Jalan bertingkat.** Indeks Geofabrik memuat [JORR utara](https://www.openstreetmap.org/way/406623282) dan [selatan](https://www.openstreetmap.org/way/406623283) dengan `bridge=yes` dan `layer=1`. Masing-masing memiliki tiga lajur dan `est_width=14`. Lebar badan jalan selatan 9,50 m, utara dihitung 3 × 3,2 m. [Pembatas](https://www.openstreetmap.org/way/1188588929) bertingkat tidak lagi menghalangi jalan bawah. [Dua](https://www.openstreetmap.org/way/898547115) [jalur MRT](https://www.openstreetmap.org/way/898547117) memiliki `railway=subway`, `bridge=yes`, `layer=3`. Jalur terowongan tetap dikecualikan.
- **Model vertikal.** Sebelumnya semua jalan jembatan memakai DEM + 1,20 m, sedangkan aspal dasar DEM + 0,35 m. [Model baru](../../../apps/info_loker/src/overworld/grade.rs) memakai urutan layer dengan kenaikan perkiraan 6,8 m per tingkat, dibatasi panjang ruas dan dikurangi di pendekat. Tebal dek, pembatas tepi dan calon pilar setiap 28 m merupakan perkiraan. Lokasi yang mengenai jalan bawah, air, penghalang atau tapak disaring. Bentang dapat terlihat panjang saat beberapa calon pilar ditolak. Belum ada survei pilar atau profil memanjang. Sambungan antara dua way jembatan yang terpisah dapat turun terlalu cepat.
- **Gang dan bangunan.** [Banjarsari IV](https://www.openstreetmap.org/way/32222872) dan [mulut gang](https://www.openstreetmap.org/way/1109130841) mencatat lebar 3 m. [Tapak 505459846](https://www.openstreetmap.org/way/505459846) berjarak sekitar 0,53 m ke sumbu. [Tapak 505459806](https://www.openstreetmap.org/way/505459806) sekitar 0,49 m dan berada lebih jauh dari ujung rute. Keduanya hanya bertanda `building=yes`. [Pemotongan permukaan](../../../apps/info_loker/src/overworld/ground.rs) mempertahankan tapak dan sumbu. Lebar efektif yang menyempit mengikuti konflik di data. Bentuk, ketinggian dan posisi pintu belum terverifikasi. Fondasi memakai titik ekstrem DEM sepanjang dinding dan di dalam tapak. Lantai tetap horizontal dan bisa menyisakan alas tinggi di sisi menurun.
- **Air.** [Kolam dekat Benteng Vredeburg](https://www.openstreetmap.org/way/720738992) mengikuti poligon `water=pond`. Tinggi air diestimasi 8 cm di bawah titik DEM terendah pada tapak kolam. Tanah dipotong dan tepi ditutup hingga permukaan air. Aturan terbatas pada kolam utuh tanpa lubang dalam satu petak z14, maksimum 64 titik, bentang 200 m dan beda tinggi ≤4 m. Sungai, laut dan poligon lain tetap menggunakan metode sebelumnya. Uji kolam sintetis lintas petak memeriksa luas tanah dan air pada tiga tingkat detail.

Sumber lokal © OpenStreetMap contributors, [ODbL 1.0](https://www.openstreetmap.org/copyright), Geofabrik Indonesia `indonesia-261226.osm.pbf`, indeks format 1, DEM Mapzen Terrarium z12. Tautan way dapat berubah setelah tanggal ekstrak. Data lokal menjadi acuan pengukuran. Tidak ada pembandingan dengan foto lapangan atau pemutaran baru video referensi.

## Perbandingan di game

Kamera standar 1600 × 900, FOV vertikal 45°, siang kering. Empat kamera dari [tabel awal](../7.1.01/README.md#kamera-dan-rute-terkunci) dipakai ulang. Tujuh sudut tambahan direkam di kedua versi. Koordinat, tinggi relatif, arah dan pitch dikunci. Perubahan tinggi pijakan dapat mengubah posisi vertikal absolut, terutama di bawah tol.

| Sudut | Sebelum | Sesudah | Hasil pemeriksaan |
|---|---|---|---|
| Kolong | [awal](kolong-sebelum.png) | [baru](kolong-sesudah.png) | JORR sebelumnya berupa dua bidang rendah. Bagian bawah dek kini memiliki ketebalan dan pandangan ke jalan utara terbuka. |
| Sepanjang tol | [awal](samping-sebelum.png) | [baru](samping-sesudah.png) | Penyangga dan lubang di antara kedua dek terlihat. Pada versi awal, kamera berjalan sempat terangkat mengikuti dek tol. |
| Udara | [awal](../7.1.01/jakarta-udara-standar-sebelum.png) | [baru](udara-sesudah.png) | Dua badan tol dan jalur MRT melengkung terbaca. Sisi jalan masih kosong dan lengkung rel tampak bersudut. |
| Setinggi mata | [awal](../7.1.01/jakarta-mata-standar-sebelum.png) | [baru](mata-sesudah.png) | Jalur MRT tampak di atas jalan. Ujung trotoar dan saluran terputus tetap menjadi masalah langkah 03. |
| Masuk gang | [awal](gang-sebelum.png) | [baru](gang-sesudah.png) | Sudut rumah kiri masih sangat dekat dengan jalur. Bayangan baru menutupi sebagian pertemuan alas bangunan dengan paving. |
| Fasad dekat | [awal](../7.1.01/jakarta-dekat-standar-sebelum.png) | [baru](dekat-sesudah.png) | Bayangan MRT membuat kusen lebih sulit dibaca. Kamera ini tidak memperlihatkan seluruh fondasi. |
| Seberang | [awal](../7.1.01/jakarta-seberang-standar-sebelum.png) | [baru](seberang-sesudah.png) | Jejak deretan bangunan tetap. Sebagian muka lebih gelap. |
| Malioboro | [awal](malioboro-sebelum.png) | [baru](malioboro-sesudah.png) | Lebar celah berkurang dalam revisi. Masih ada garis hijau tipis di antara aspal dan area pejalan kaki, lebih terlihat daripada kondisi awal. Periksa sambungannya pada 7.1.03. |
| Air Yogyakarta | [awal](air-sebelum.png) | [baru](air-sesudah.png) | Air tenang memiliki bidang datar dengan dinding tepi. Tebing tampak terlalu seragam dan gelap. |
| Banjarsari IV dari atas | [awal](tapak-sebelum.png) | [baru](tapak-sesudah.png) | Sumbu gang dan posisi bangunan tetap. Bayangan rel melintasi atap dan pintu masuk gang. |
| Kolam dari atas | [awal](kolam-sebelum.png) | [baru](kolam-sesudah.png) | Belokan air dan jembatan tetap pada tempatnya. Tepi kolam terlihat lebih tegas. |

### Kamera tambahan

```text
kolong     -6.292580,106.795175 1.74 1 -6
samping    -6.29218,106.795215 1.74 85 -4
gang       -6.2904982,106.7951735 1.74 -68 3
malioboro  -7.79557,110.36548 4.5 -18 8
air        -7.80068,110.36551 4 4 9
tapak      -6.29047,106.79491 55 0 78
kolam      -7.80025,110.36551 105 0 74
```

## Teknis dan biaya

Build Cargo `dev` teroptimasi, Windows 11, Core Ultra 7 165H, Intel Arc terintegrasi, Vulkan 101.8991, 15,5 GiB RAM. Salinan kerja memuat edit lama yang sama di luar F10. SHA-256 executable sebelum `b15ef6c39890fbdc4fea3763a6cb3750cc509913cca1da356edee8d343810fb2`, sesudah `b3565a84b61274068c5bc34b2891c4f7f499b96bdce5756733362d0953986ec3`. Build dan Clippy lulus. 112 tes desktop offline lulus, termasuk pembentukan mesh di 40 lokasi, uji rute lokal dan pergantian tingkat detail. Uji jaringan `stream_outside_seed` dikecualikan.

```powershell
$env:INFO_LOKER_OFFLINE='1'
cargo build --locked --offline --manifest-path apps/info_loker/Cargo.toml
cargo clippy --locked --offline --manifest-path apps/info_loker/Cargo.toml --all-targets -- -D warnings
cargo test --locked --offline --manifest-path apps/info_loker/Cargo.toml -- --include-ignored --skip stream_outside_seed --test-threads=1 --nocapture
powershell -NoProfile -File tools/overworld_replay.ps1 -Mode timing -Profile standar -Label ulang02
python tools/overworld_stats.py --profiles standar --label ulang02
```

Aturan pemanasan, waktu frame, kamera dan pembuatan video mengikuti [metode awal](../7.1.01/README.md#metode-dan-batas-pengukuran). Gunakan label baru untuk pengulangan. Setelah ekstraksi arsip, data dapat dihitung ulang dengan `python tools/overworld_stats.py --profiles standar --root <folder> --label geo4`.

Ukuran atribut vertex 49 petak di Jakarta naik dari sekitar 36,5 menjadi 46,1 MiB, Yogyakarta 65,7 menjadi 73,8 MiB dan Ambon 41,3 menjadi 46,0 MiB dibandingkan [pengukuran tahap 7](../../../README.md#pengembangan-dan-pengujian). Ini tidak mencakup VRAM, tekstur atau seluruh memori proses.

### Riwayat percobaan

1. Pada render pertama dek sudah terpisah. Di gang, tinggi permukaan di satu titik meleset sekitar 1,5 cm dari DEM + 0,35 m. Setelah membelah strip tepat di garis segitiga DEM, selisih pada titik itu kurang dari 1 mm. Uji kolam sintetis sempat memakai acuan tanah datar pada data miring. Acuan dikoreksi ke titik terendah pada batas tapak uji.
2. Pengujian atlas cadangan macet di awal dan dua proses uji dihentikan. MVT mengelompokkan beberapa bangunan dalam satu entri. Pemotongan jalan kini memisahkan tiap tapak beserta halaman dalam sebelum triangulasi. Uji 38 pusat provinsi dan tes khusus poligon berkelompok lulus.
3. Percobaan dengan tepi aspal tegak membuka garis rumput di Malioboro. Bahu jalan lebar kini turun miring ke tanah bila tidak terhalang tapak. Perubahan ini tidak menyelesaikan sambungan simpang, saluran atau pintu masuk.
4. Kamera udara kolam memperlihatkan kotak warna di tepian yang baru dipotong. Koreksi akhir menginterpolasi warna pada segitiga yang sama. Dua kamera kolam diulang dengan executable SHA-256 `9c1f4e1657af575dc716ebc02be0d89c23e7c8fcf9afee67c669269b7ac65896`. Pola kotak di tepi air hilang. Build, Clippy dan seluruh tes offline diulang. Video dan pengukuran waktu Jakarta berasal dari `3e6bf32` sebelum koreksi warna lokal ini. Tidak ada pengukuran waktu kedua setelah koreksi.

## Gerak dan performa

**Stabil pada standar.** Setiap kolom waktu terburuk memakai maksimum tiga lintasan. FPS dan P95 memakai median tiga hasil. Durasi pengukuran 3 × 60 detik setelah pemanasan, tanpa perekaman gambar.

| Standar | Sebelum | Sesudah |
|---|---:|---:|
| Interval frame | 10.781 | 10.793 |
| FPS median | 59,99 | 60,00 |
| P95, anggaran ≤20 ms | 17,39 ms | 17,34 ms |
| Terburuk ±1 detik di batas | 25,08 ms | 20,31 ms |
| Terburuk di seluruh rute | 45,16 ms | 40,02 ms |
| Jeda >50 ms | 0 | 0 |
| Puncak working set | 6,638 GiB | 6,690 GiB |

Semua lintasan baru melintasi batas di detik 39,682 dengan minimum 42 dari 49 petak terlihat saat jendela bergeser. Jeda terburuk ada di detik 50,14 pada lintasan pertama. Selisih P95 sebesar 0,05 ms belum membuktikan peningkatan kecepatan. Beban latar dan suhu tidak dikendalikan. Profil hemat, tinggi dan RX 6600 belum diuji pada perubahan ini.

**Rekaman.** FFprobe membaca seluruh 1.200 frame pada 1280 × 720, 20 fps dan durasi 60 detik. Perbandingan kedua video mencakup frame 0, 330, 785, 796, 820, 920, 1020 dan 1196. Pada detik 0 dan 16,5 terlihat rel serta pilar di atas koridor. Di detik 39,25 dan 39,80 tidak tampak tanah terbuka menembus aspal saat petak berganti. Di detik 41 dan 46 terlihat ujung jalur pemandu dan trotoar yang terputus. Detik 51 dan 59,8 memperlihatkan dinding kiri dekat kamera dan paving yang menyempit. Sampel ini belum menyingkirkan kemungkinan kedipan singkat di frame lain.

**Keputusan internal awal, digantikan oleh temuan pengguna di atas.** Selesai untuk pemeriksaan geometri dasar pada sampel 7.1.02. Kesesuaian visual keseluruhan masih sebagian. Belum ada persetujuan pengguna. Langkah 03 belum dimulai. Tindakan berikutnya adalah mengikuti sambungan di mulut Banjarsari IV dari dua arah dan membandingkan celah aspal–area pejalan kaki di Malioboro.
