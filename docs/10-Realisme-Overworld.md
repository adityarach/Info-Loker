# 10 — Rencana implementasi visual Overworld desktop

**Tahap 7.1 · 28 Desember 2026 · Windows, Rust dan Bevy · mode F10**

**Aktif — 7.1.02 Revisi.** [Temuan eyeballing pengguna](../screenshots/overworld/7.1.02/README.md#temuan-eyeballing-pengguna) menunjukkan bangunan tenggelam, bukit di tengah kota yang perlu diperiksa dan jalan yang menembus bangunan. Tunda 7.1.03. Lihat [catatan progres](#catatan-progres).

Tujuannya agar pemain mengenali lingkungan Indonesia saat berjalan, melihat ke seberang jalan dan terbang di atas kota. Bentuk, ukuran, material dan cahaya harus tetap meyakinkan saat kamera bergerak. Gunakan koridor TB Simatupang sebagai lokasi kerja pertama. Malioboro dan perairan Yogyakarta menjadi tempat pemeriksaan silang. Perluasan nasional dilakukan setelah aturan pembentukannya terbukti di beberapa jenis wilayah.

Lingkup kerja mencakup lingkungan desktop. NPC, kendaraan, pekerjaan, alur cerita, port web dan penggantian engine ditunda. Pertahankan build lama dan indeks OSM. Satu sesi berfokus pada satu langkah aktif. Jika kuota hampir habis, simpan hasil, kekurangan dan tindakan berikutnya pada langkah yang sama.

## Acuan kualitas

| Acuan | Hal yang dibandingkan | Cara memeriksa |
|---|---|---|
| [Real City Generator](https://www.youtube.com/watch?v=21VsfnSMQLU) | Kepadatan blok, perbedaan ketinggian, ritme fasad, tajuk dan kedalaman kota | Kamera udara miring dan lintasan turun ke jalan |
| [Jakarta, Rebuilt in Code](https://youtu.be/X0ZicEQppRI) | Kontras malam, pencahayaan bangunan, permukaan basah dan pantulan | Kamera setinggi mata di lokasi yang sama saat kering dan setelah hujan |
| [TB Simatupang](https://insyntive.com/tbsimatupang/) dan [data OSM Indonesia](https://www.openstreetmap.org/relation/304751) | Arah jalan, jarak bangunan dari jalan, fungsi ruang tepi dan identitas setempat | Bandingkan denah dengan sumber peta serta detail jalan dengan referensi lokasi yang tersedia |
| Kualitas permainan dunia terbuka sekelas GTA V | Skala manusia, kontak benda dengan tanah, respons material dan kestabilan saat bergerak | Berjalan, berbelok, mendekati objek dan melewati perpindahan tingkat detail |

Peninjauan kedua video sejauh ini terbatas pada gambar pratinjau. Kualitas gerakan di video belum dibandingkan. Catat bagian yang benar-benar diamati pada setiap ulasan. OSM memberi geometri dan sebagian atribut. Detail hasil perkiraan harus diberi label, terutama saat referensi lokasi tidak tersedia.

## Urutan kerja

Nomor dalam tanda kurung merujuk ke [22 teknik tahap 7](../README.md#teknik-render-yang-dipakai). Kolom terakhir menetapkan apa yang harus tampak di hasil game. Simpan bukti sesuai [aturan penilaian](#aturan-penilaian) untuk setiap baris.

### A. Tetapkan pembanding dan benahi bentuk dasar

| Langkah | Satu fokus | Hasil yang diperiksa sebelum lanjut |
|---|---|---|
| 7.1.01 | Rekam kondisi awal | Satu rute Jakarta dapat diulang. Simpan gambar dekat, setinggi mata, seberang jalan dan udara, rekaman gerak, biaya frame dan daftar cacat. Ulangi satu pengambilan untuk membuktikan kamera sama. |
| 7.1.02 | Geometri tanah dan tapak (1) | Dari jalan dan udara, cocokkan jejak jalan, bangunan, air dan elevasi dengan OSM serta DEM. Periksa lereng dan batas petak. Tunjukkan lokasi yang sudah tepat, yang diperkirakan dan yang datanya kurang. |
| 7.1.03 | Sambungan jalan (1, 13) | Telusuri satu simpang, tikungan dan pintu masuk. Jalan menempel ke tanah, saluran bersambung, trotoar menyisakan akses, median tidak memotong belokan. Rekam dari kedua arah untuk mengecek celah dan permukaan berkedip. |

### B. Bangun pencahayaan siang sebagai patokan material

| Langkah | Satu fokus | Hasil yang diperiksa sebelum lanjut |
|---|---|---|
| 7.1.04 | Langit dan cahaya siang | Buat langit bergradasi hingga horizon, awan dan arah matahari yang konsisten dengan cahaya lingkungan. Bandingkan area terang dan teduh pada eksposur yang sama. Detail dinding dan langit tetap terbaca. |
| 7.1.05 | Bayangan (2, 18) | Kaki tiang, kanstin dan dasar bangunan tampak menyentuh tanah. Rekam peralihan bayangan dekat ke jauh sambil bergerak. Periksa garis putus, kedipan, noda dan bayangan yang terlepas. |
| 7.1.06 | Kedalaman atmosfer (7, 12, 21) | Blok dekat, menengah dan jauh terpisah secara wajar. Perlihatkan arah menuju matahari dengan dan tanpa penghalang. Berkas mengikuti celah objek, pandangan biasa tetap jernih. |

### C. Selesaikan satu contoh setiap jenis aset

| Langkah | Satu fokus | Hasil yang diperiksa sebelum lanjut |
|---|---|---|
| 7.1.07 | Material permukaan kering (3, 4, 10, 16) | Uji aspal, paving dan beton pada satu ruas. Bandingkan tegak dan menyerong, dekat dan jauh. Ukuran butir masuk akal, nat terlihat cekung, tekstur tidak meregang atau berulang mencolok. Uji tekstur 2K pada satu material dahulu dan ukur biayanya. |
| 7.1.08 | Bentuk fasad (13) | Bangun satu ruko dan satu rumah dengan kusen, ceruk jendela, pintu, lis dan teritisan bervolume. Dalam gerak menyamping, kedalaman, siluet dan bayangan berubah sesuai bentuk. Periksa atap serta pertemuan dinding dengan tanah. |
| 7.1.09 | Kaca dan logam (14, 15) | Bandingkan kaca, logam dicat dan plester di bawah cahaya yang sama. Sorotan berpindah sesuai pandangan, kaca memiliki kedalaman, serpihan pada cat tidak berkedip. Uji pintu gulung dan kanopi. |
| 7.1.10 | Vegetasi (6, 17) | Periksa satu pohon peneduh dan satu palma dari bawah, samping dan udara. Cabang menyangga kelompok daun, cahaya menembus celah, batang berpijak, gerak angin tidak menggeser akar. |
| 7.1.11 | Perlengkapan jalan Indonesia (6, 13) | Tempatkan modul tiang, kabel, papan toko, AC, drainase dan detail tepi sesuai fungsi. Kamera pejalan kaki dapat mengikuti jalur tanpa terhalang. Periksa penyangga kabel, jarak bebas dan pengulangan objek pada satu blok. |
| 7.1.12 | Jejak pemakaian (5) | Bandingkan versi bersih dan terpakai. Noda mengikuti limpasan air, bekas ban mengikuti lajur, cat aus di tempat masuk akal. Dua bangunan bertetangga tidak memiliki pola noda identik. |

### D. Uji kondisi yang mengubah respons cahaya

| Langkah | Satu fokus | Hasil yang diperiksa sebelum lanjut |
|---|---|---|
| 7.1.13 | Malam kering (11) | Uji lampu jalan, toko dan jendela. Permukaan sekitar menerima cahaya, arah dan jangkauannya masuk akal, tulisan tetap terbaca. Bandingkan dengan bloom mati untuk memisahkan cahaya yang menerangi jalan dari pijar lensa. |
| 7.1.14 | Pantulan air tenang (9, 15) | Gunakan lokasi air Yogyakarta. Cocokkan posisi pantulan objek tepi air ketika kamera bergerak, termasuk di tepi layar. Periksa peralihan antarpetak dan air pada elevasi berbeda. Catat batas metode yang masih terlihat. |
| 7.1.15 | Jalan basah dan genangan (9, 10, 15) | Bandingkan ruas yang sama saat kering dan basah, siang serta malam. Genangan mengisi cekungan, aspal lembap tetap kasar dan cahaya terpantul sesuai posisi sumber. Periksa area terlindung kanopi. |
| 7.1.16 | Hujan dan riak (19) | Rekam transisi hujan mulai, deras dan reda. Riak mengikuti titik jatuh air, area beratap terlindung dan permukaan tidak mengering seketika. |
| 7.1.17 | Distorsi panas (20) | Uji siang kering dengan efek mati dan aktif. Distorsi halus terlihat di atas aspal jauh dan hilang saat hujan atau malam. Bangunan dekat dan antarmuka tetap stabil. |
| 7.1.18 | Gerak objek (22) | Gunakan objek uji bergerak dengan kamera diam, lalu kamera bergerak dan objek diam. Periksa rekaman serta frame terpisah. Objek diam dan HUD tetap tajam pada uji pertama, tanpa jejak tertinggal saat gerak berhenti. |
| 7.1.19 | Kalibrasi warna akhir (8) | Bandingkan grading mati dan aktif di siang, teduh, malam dan hujan. Warna material tetap dikenali, area terang tidak memutih dan detail gelap terjaga. |

### E. Pastikan hasil bertahan saat menjelajah

| Langkah | Satu fokus | Hasil yang diperiksa sebelum lanjut |
|---|---|---|
| 7.1.20 | Kelancaran dan tingkat detail | Ulangi rute awal pada tiga profil. Bandingkan gambar, waktu frame dan memori. Periksa perpindahan 49 petak, objek yang muncul mendadak, perubahan bentuk, jeda dan kebocoran setelah bolak-balik. |
| 7.1.21 | Penerapan lintas daerah | Uji aturan yang sama di Jakarta, Yogyakarta, Ambon, satu desa dan satu lereng. Sesuaikan aturan lokal jika jalan atau bangunan kehilangan ciri daerah. Jalankan kembali pemeriksaan data nasional. Laporkan cakupan sampel dan wilayah yang belum dilihat. |

Urutan ini mengunci skala sebelum pencahayaan, cahaya sebelum penilaian material, serta malam kering sebelum pantulan basah. Pengukuran biaya dimulai pada langkah pertama dan diulang setiap langkah. Langkah 20 menilai keseluruhan rute setelah efek terintegrasi.

## Cara membandingkan hasil

1. **Kunci lokasi.** Mulai di sekitar `-6.29194,106.79530` di TB Simatupang. Titik ini calon lokasi, belum menjadi posisi kamera yang tervalidasi. Pilih rute pendek yang melintasi fasad, trotoar, simpang dan batas petak. Catat titik awal, belokan, akhir, kecepatan dan durasi. Simpan koordinat kamera final dalam format `INFO_LOKER_VIEW` dari [panduan F10](Overworld-Indonesia.md#arsitektur-prosedural).
2. **Kunci perbandingan.** Gunakan profil `standar` pada laptop sebagai patokan awal, lalu ulangi di `tinggi` untuk efek khusus. Simpan resolusi, FOV, waktu, cuaca, eksposur, versi data, sumber DEM dan commit. Ambil gambar sesudah petak siap. Jika ada parameter yang belum bisa dikunci, catat batasnya dan jangan menyimpulkan perubahan kecil dari pasangan yang berbeda.
3. **Simpan bukti.** Gunakan folder `screenshots/overworld/7.1.NN/` dan nama seperti `jakarta-mata-standar-sebelum.png`. Tautkan pasangan sebelum/sesudah, satu sudut yang paling bermasalah dan rekaman lintasan untuk perubahan gerak. Untuk shader, ambil juga pasangan aktif/mati dengan pengaturan lain tetap. Tandai efek yang belum bisa diisolasi.
4. **Ukur biaya.** Pada perangkat dan pengaturan yang sama, pisahkan pemuatan awal dari tiga lintasan 60 detik setelah pemanasan. Catat median FPS, waktu frame persentil ke-95 dalam ms, jeda terburuk di batas petak dan puncak memori bila tersedia. Cantumkan perangkat, resolusi, profil dan jenis build. Laporkan data yang tidak tersedia. Ukuran mesh saja tidak mengukur kelancaran.
5. **Nilai secara lokal.** Periksa setiap langkah pada rute utama dan satu lokasi pembanding yang relevan. Gunakan Malioboro `-7.79557,110.36548 4.5 -18 8` untuk jalan dan Yogyakarta `-7.80068,110.36551 4 4 9` untuk air. Jangan memakai perbedaan dua lokasi atau profil sebagai bukti peningkatan.

## Aturan penilaian

| Aspek | Pilihan status | Bukti yang harus dicatat |
|---|---|---|
| Teknis | Belum diuji / Gagal / Lulus | Perintah, hasil, peringatan, tes yang dilewati dan log render terkait |
| Kesesuaian visual | Belum dinilai / Belum sesuai / Sebagian / Sesuai pada sampel | Bandingkan kriteria baris dengan referensi dan pasangan gambar. Catat apa yang terlihat membaik, masih salah atau memburuk pada sudut lain. |
| Gerak dan performa | Belum diukur / Memburuk / Stabil / Membaik | Rekaman dan angka sebelum/sesudah yang sebanding, termasuk jeda. Pisahkan hasil laptop dan RX 6600. |
| Keputusan | Belum dimulai / Dikerjakan / Revisi / Terhambat / Selesai | Alasan, cakupan yang benar-benar diuji, siapa yang menilai dan satu tindakan berikutnya |

- **7.1.01 selesai** bila kamera dan rute dapat diulang, hasil awal terdokumentasi dan sasaran waktu frame per profil ditetapkan berdasarkan pengukuran. Visual awal boleh tetap buruk. Perangkat yang belum tersedia tetap berstatus belum diuji.
- **Langkah peningkatan selesai** bila kriteria visualnya terpenuhi pada sampel, bukti teknis relevan lulus dan hasil gerak memenuhi anggaran yang ditetapkan. Jika ada perbaikan tetapi masalah utama masih tampak, tulis **Sebagian** dan **Revisi**. Jika bukti belum tersedia, tulis apa yang kurang. Jangan menutup langkah dengan angka rata-rata yang menyembunyikan kegagalan.
- Jika umpan balik pemain bertentangan dengan ulasan internal, simpan keduanya, ulangi kondisi yang dilaporkan dan buka lagi langkah terkait bila masalah terkonfirmasi. Persetujuan pengguna hanya dicatat bila benar-benar diberikan.
- Laporkan cakupan secara eksplisit. Hasil di beberapa lokasi tidak membuktikan seluruh Indonesia sudah sesuai. Jumlah langkah yang selesai menunjukkan pekerjaan yang ditutup, bukan persentase realisme.

## Catatan progres

**Posisi pada 28 Desember 2026** — **1 dari 21 langkah selesai**, yaitu [7.1.01](../screenshots/overworld/7.1.01/README.md). **7.1.02 dalam revisi** setelah pemeriksaan manual pengguna. Langkah 03–21 belum dimulai. RX 6600 belum diuji.

### Bukti awal tahap 7

Versi pembanding [a364939](https://github.com/adityarach/Info-Loker/commit/a364939). Hasil di bawah berasal dari sesi tahap 7. Kedua gambar ini diambil pada lokasi dan profil berbeda sehingga belum membentuk pasangan sebelum/sesudah.

| Bukti | Yang sudah terlihat atau teruji | Kekurangan dan penilaian |
|---|---|---|
| [Malioboro, standar](../screenshots/overworld_Malioboro_stage7.png) | Kanstin, jalur pemandu, tiang dan bayangan bangunan terbaca. | **Sebagian.** Fasad dan jendela masih berulang, permukaan jalan kurang bervariasi dan langit tampak rata. Belum ada bukti dari ketinggian mata pejalan kaki di Jakarta. |
| [Air Yogyakarta, tinggi](../screenshots/overworld_Water_stage7.png) | Pola riak dan pantulan terlihat pada permukaan air. | **Sebagian.** Tajuk masih bersudut dan tepian air tampak seragam. Gambar diam belum membuktikan akurasi pantulan saat bergerak atau kualitas jalan basah malam hari. |
| Umpan balik pemain | Efek dari 22 teknik belum terasa seperti contoh video. | **Belum sesuai dengan target keseluruhan.** Dampak tiap teknik belum dibuktikan dengan perbandingan aktif/mati. |
| Pengujian sebelumnya | 100 tes biasa dan 4 tes lokal tambahan lulus, Clippy lulus. Tiga profil menghasilkan gambar di Intel Arc terintegrasi. Uji data mencakup 38 pusat provinsi, TB Simatupang dan Natuna. | **Teknis lulus pada cakupan tersebut.** Satu uji jaringan dilewati. Uji pembentukan mesh di 40 lokasi belum menilai visual per lokasi. |
| Gerak dan performa | Ukuran atribut vertex pernah dicatat di tiga lokasi. | **Belum diukur pada rute yang sama.** Waktu frame, kelancaran lintasan dan RX 6600 masih belum terverifikasi. |

### Riwayat pekerjaan 7.1

| Tanggal | Langkah | Teknis | Visual | Gerak dan performa | Keputusan dan tindak lanjut |
|---|---|---|---|---|---|
| 28 Des 2026 | 7.1.01 | Belum diuji | Belum dinilai | Belum diukur | Belum dimulai. Validasi titik TB Simatupang dan simpan kamera pertama. |
| 28 Des 2026 | [7.1.01](../screenshots/overworld/7.1.01/README.md) | 105 tes lokal dan Clippy lulus, uji jaringan dilewati | Belum sesuai. Kusen datar, fasad seragam, trotoar terputus dan langit rata. | 3 × 60 detik per profil. P95 hemat 17,05 ms, standar 17,39 ms, tinggi 25,06 ms. Tujuh jeda di atas 50 ms pada tinggi. | Selesai untuk pengukuran awal Intel Arc. Berikutnya periksa tanah, pemisahan jalan bertingkat dan tapak pada rute yang sama. |
| 28 Des 2026 | 7.1.02 uji awal | Uji kolam perlu koreksi acuan. Uji atlas macet pada poligon berkelompok. | Sebagian. Kolong terlihat, tetapi rumput tampak di tepi aspal Malioboro dan warna tepian kolam berkotak. | Belum diukur pada percobaan awal. | Revisi pemisahan tapak, tepi aspal dan warna tanah di tepi air. |
| 28 Des 2026 | [7.1.02](../screenshots/overworld/7.1.02/README.md) | 112 tes lokal dan Clippy lulus. Uji jaringan dilewati. | Sesuai pada sampel geometri dasar. Ruang bawah JORR 5,63–5,65 m dalam model. Tapak, lereng, batas petak dan air diperiksa. Elevasi dek masih perkiraan. | Stabil. Standar 3 × 60 detik, P95 17,34 ms, terburuk di batas 20,31 ms. | Selesai untuk sampel. Berikutnya periksa sambungan dua arah di mulut Banjarsari IV dan garis rumput tipis di Malioboro. |
| 28 Des 2026 | [7.1.02 eyeballing pengguna](../screenshots/overworld/7.1.02/README.md#temuan-eyeballing-pengguna) | Belum direproduksi. Hasil uji sebelumnya tetap menjadi pembanding. | Sebagian. Banyak bangunan tenggelam, gundukan di tengah kota dan perpotongan jalan dengan bangunan. | Belum diukur ulang. | **Revisi.** Rekam kasus terburuk dari jalan dan udara sebelum memperbaiki geometri. Tunda 7.1.03. |

Setelah setiap sesi, perbarui posisi di atas, tambahkan baris riwayat dan tautkan catatan rinci. Pertahankan baris lama agar revisi dan kemunduran tetap bisa ditelusuri. Salin format berikut untuk setiap percobaan, termasuk yang gagal.

```markdown
### Tanggal · nomor langkah · percobaan · commit build
- Fokus dan kriteria yang diperiksa —
- Perangkat, profil, lokasi, kamera, sumber data dan kondisi —
- Bukti sebelum / sesudah / sudut terburuk / rekaman —
- Referensi dan perbedaan yang diamati —
- Teknis, termasuk tes yang dilewati —
- Visual, bagian yang membaik dan yang masih salah —
- Gerak dan performa sebelum → sesudah —
- Penilai, umpan balik pengguna bila ada dan batas verifikasi —
- Keputusan, alasan dan satu tindakan berikutnya —
```
