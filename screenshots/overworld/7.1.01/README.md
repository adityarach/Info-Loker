# 7.1.01 · Kondisi awal koridor TB Simatupang

28 Desember 2026 · Windows 11 · [Rencana](../../../docs/10-Realisme-Overworld.md) · [Alat uji e64c259](https://github.com/adityarach/Info-Loker/commit/e64c2596ebf73fc0ad5fa4cda2dd62f0f4dd3587)

**Keputusan — pembanding tersedia, tampilan masih belum sesuai sasaran.** Ini dokumentasi keadaan sebelum perbaikan. Pada rute ini geometri jalan dapat diikuti, tetapi banyak bangunan terlihat seperti blok berulang. Belum ada perbandingan sesudah perbaikan atau persetujuan visual dari pemain.

[Rekaman rute 60 detik](jakarta-standar.mp4) · [Hasil sembilan lintasan](hasil.csv) · [Data pengukuran asli](pengukuran.zip)

![Kamera 1,74 m di Jalan RS Fatmawati](jakarta-mata-standar-sebelum.png)

## Apa yang tampak di game

| Bukti profil standar | Terlihat | Kekurangan yang perlu diperiksa |
|---|---|---|
| [Simpang dari udara](jakarta-udara-standar-sebelum.png) | Cabang jalan, zebra cross, jalan layang dan dua jalur utama terbaca. | Ruang di sisi jalan sangat kosong. Beberapa ujung bidang tampak terputus. Periksa elevasi, pemisahan level dan batas tapak terhadap denah sebelum menambah detail. |
| [Setinggi mata](jakarta-mata-standar-sebelum.png) · [pengulangan](jakarta-ulang-standar-sebelum.png) | Ada jalur pemandu, batas trotoar dan bayangan. | Ujung trotoar terpotong tegak dan jauh dari beberapa pintu. Langit rata dan bayangan besar memotong jalan dengan batas tajam. |
| [Fasad dekat](jakarta-dekat-standar-sebelum.png) | Pola bingkai dan kaca bisa dibedakan. | Kusen hampir rata dengan dinding. Kaca dan kisi terlihat seperti gambar yang diregangkan. |
| [Fasad dari seberang](jakarta-seberang-standar-sebelum.png) | Lebar muka bangunan terbaca. | Deretan jendela nyaris sama dan area depan kosong. Belum ada cukup ciri untuk mengenali tempat tanpa HUD. |

**Catatan gerak berdasarkan sampel frame video.** Pada 00:00–00:05 garis penyeberangan dan trotoar terlihat jelas. Sekitar 00:15–00:24 jalur pemandu berhenti dan kamera masuk ke bayangan lebar. Sekitar 00:34–00:41 profil tepi jalan berubah beberapa kali. Pada 00:46 kamera berbelok ke gang dan pada 00:51–00:59 pola pintu dan jendela kembali berulang. Kedekatan bangunan kiri dengan gang perlu diperiksa pada langkah 02. Bukti ini belum memastikan adanya tabrakan fisik.

Dibandingkan dengan [acuan kualitas](../../../docs/10-Realisme-Overworld.md#acuan-kualitas), kepadatan ruang tepi, variasi fasad dan kedalaman atmosfer masih kurang. Tidak ada pengujian hujan, malam atau perbandingan gerak langsung dengan kedua video referensi pada langkah ini.

## Kamera dan rute terkunci

Sumber lokal Geofabrik z17 melalui `data/indonesia-z17` beserta DEM lokal. HUD menampilkan **Geofabrik + DEM**. Ekstrak `indonesia-latest.osm.pbf` berukuran 1.745.421.756 byte, format indeks 1. Perekaman offline membatasi unduhan baru. Isi cache DEM tidak dibekukan. Pertahankan salinan indeks dan cache untuk perbandingan selanjutnya.

Kamera 1600 × 900 piksel fisik, FOV vertikal 45°, siang dengan matahari tetap dan permukaan kering. Eksposur mengikuti bawaan kamera F10 versi ini. Waktu shader dan urutan selesainya tugas pemuatan bisa berbeda. Gunakan profil dan kondisi yang sama untuk perbandingan. Berikut argumen `-View` dalam urutan lintang,bujur, ketinggian, arah dan kemiringan ke bawah. Ketinggian 1,74 m diukur dari permukaan jalan. Untuk udara, lokasi adalah titik acuan kamera terbang F10 yang otomatis mundur saat ketinggian di atas 10 m.

| Label | Nilai kamera |
|---|---|
| mata | `-6.291060,106.795182 1.74 -21 3` |
| ulang | `-6.291060,106.795182 1.74 -21 3` |
| dekat | `-6.290723,106.795079 1.74 -66 -5` |
| seberang | `-6.290723,106.795332 1.74 -90 -3` |
| udara | `-6.29194,106.7953 88 0 56` |

Pengambilan `mata` dan `ulang` dilakukan dalam dua proses berbeda. Log menunjukkan pose, resolusi dan FOV sama. Dari 1.440.000 piksel RGB, 907 berbeda (0,063%). Selisih kanal terbesar 8 dari 255. Simpan keduanya sebagai ukuran variasi pengulangan, tanpa menganggap gambar identik.

**Rute kamera uji.** Dari simpang Kartini–TB Simatupang, ke utara di jalur barat Jalan RS Fatmawati, melintasi batas petak lalu berbelok ke Jalan Banjarsari IV. Arah 0° ke utara. Kamera bergerak otomatis sekitar 3,6 m/detik, tinggi 1,74 m dan pitch 3°. Posisinya diinterpolasi menurut waktu. Ini pengujian tampilan dan pemuatan petak dengan jalur kamera terarah. Kamera melewati titik yang ditentukan tanpa melakukan uji gerak pemain melalui input atau penolakan tabrakan.

| Detik | Lintang, bujur acuan | Arah | Penanda |
|---|---|---|---|
| 0 | `-6.2920029,106.7951943` | 1,9° | Awal |
| 35 | `-6.2908809,106.7951852` | -24° | Melihat ke sisi trotoar |
| 40 | `-6.2907183,106.7951888` | -4° | Sekitar batas petak |
| 45 | `-6.2905530,106.7951925` | -15° | Mendekati belokan |
| 47 | `-6.2904982,106.7951735` | -68° | Masuk gang |
| 60 | `-6.2904488,106.7947487` | -83° | Akhir |

[Semua titik rute dan cara interpolasi](../../../apps/info_loker/src/overworld/benchmark.rs). Perekaman memakai 1.200 frame dengan langkah waktu tetap 1/20 detik, diekspor ke H.264 1280 × 720, 20 fps tanpa audio. Angka 20 fps adalah kecepatan video. Pengukuran performa di bawah berasal dari proses terpisah tanpa perekaman gambar.

## Hasil pengukuran dan sasaran untuk perubahan berikutnya

Tiga lintasan per profil, total 31.872 interval frame. FPS median dan P95 di bawah memakai nilai tengah dari tiga hasil. Kolom terburuk memakai maksimum ketiga lintasan. Anggaran sementara adalah batas P95 untuk mendeteksi penurunan pada laptop ini. Saya menambahkan toleransi 10% ke P95 awal dan membulatkan ke atas ke milidetik utuh.

| Profil | FPS median | FPS rata-rata per lintasan | P95 awal | Terburuk di batas petak | Terburuk di rute | Puncak RAM proses | Sasaran P95 |
|---|---:|---:|---:|---:|---:|---:|---:|
| hemat | 59,99 | 59,98–60,00 | 17,05 ms | 18,09 ms | 26,56 ms | 6,642 GiB | ≤ 19 ms |
| standar | 59,99 | 59,80–59,95 | 17,39 ms | 25,08 ms | 45,16 ms | 6,638 GiB | ≤ 20 ms |
| tinggi | 59,82 | 57,04–57,34 | 25,06 ms | 35,62 ms | 53,53 ms | 6,655 GiB | ≤ 28 ms |

**Interpretasi.** Standar cukup dekat dengan hemat untuk titik awal. Pada tinggi, tujuh interval melampaui 50 ms, sementara pada dua profil lain tidak ada. Tinggi belum konsisten pada 60 FPS. Profil hemat dan standar juga belum menjamin setiap frame berada di bawah 16,67 ms. Target P95 di atas adalah usulan pemantauan perubahan terhadap versi awal, terpisah dari sasaran akhir permainan.

Semua lintasan melintasi batas pada detik 39,68–39,69. Jumlah petak terlihat sempat turun dari 49 ke 42 saat jendela data bergeser. Jeda terburuk setiap profil terjadi di luar rentang batas yang diukur. Perlu memeriksa perubahan jumlah petak langsung saat pengujian streaming sebelum menyimpulkan ada lubang yang terlihat. Ulangi pengukuran jika median P95 melebihi anggaran, ada tambahan jeda panjang atau rekaman memperlihatkan kemunduran meski angka stabil.

## Metode dan batas pengukuran

- Intel Core Ultra 7 165H, iGPU Intel Arc, driver 101.8991, Vulkan, RAM terdeteksi 15,5 GiB. Build lokal Cargo `dev` teroptimasi. Uji ini memakai salinan kerja yang juga memuat perubahan lokal lain yang sudah ada. Commit alat uji hanya memuat berkas pengukuran. Identitas executable dan manifest tersedia di arsip.
- Satu proses per profil dengan urutan standar, hemat lalu tinggi. Setiap proses menjalankan lintasan 60 detik tiga kali. Kamera kembali ke awal dan menunggu jendela 49 petak siap selama lima detik sebelum setiap lintasan. Waktu pemuatan awal, pengembalian kamera dan penulisan statistik dikeluarkan. Perubahan beban latar dan suhu laptop tidak dikendalikan.
- Waktu frame adalah selang jam nyata antara dua pemanggilan sistem kamera Bevy di tahap Update, termasuk saat pemuatan berlangsung. Angka tersebut tidak mengukur waktu GPU terpisah maupun waktu presentasi monitor. FPS median memakai median dari 1000 dibagi waktu frame dalam ms. FPS rata-rata memakai jumlah frame dibagi durasi. P95 memakai peringkat yang dibulatkan ke atas. Makin rendah P95, makin konsisten sebagian besar frame.
- Batas z17 dari (104418, 67831) ke (104418, 67830) dilewati satu kali per lintasan. Kolom `edge_max_ms` memakai jeda terbesar dalam rentang satu detik sebelum dan sesudah perpindahan. Kolom `max_ms` mencakup seluruh lintasan. Kedekatan waktu belum membuktikan sebab jeda.
- Memori adalah puncak working set seluruh proses Windows yang dibaca setiap 500 ms, termasuk pemanasan. Satu nilai per profil dipakai ulang di tiga baris. VRAM, daya, suhu dan RX 6600 belum diukur.

## Cara mengulang dari akar proyek

Jalankan saat tidak ada build atau render lain. Gunakan label baru untuk setiap percobaan agar hasil lokal sebelumnya tetap tersedia. Skrip membuat direktori di `dist/benchmark`. Pengukuran lokal memerlukan indeks Indonesia. Gunakan PowerShell terpisah untuk mengisolasi variabel debug.

```powershell
.\run-game.ps1 -BuildOnly
foreach ($p in 'standar','hemat','tinggi') {
    powershell -NoProfile -File tools/overworld_replay.ps1 -Mode timing -Profile $p -Label uji01
    if ($LASTEXITCODE -ne 0) { throw "Pengukuran $p gagal" }
}
python tools/overworld_stats.py --label uji01
```

Untuk gambar diam dan video, gunakan sesi tersendiri. Ganti nilai kamera dan label untuk setiap sudut dari tabel.

```powershell
powershell -NoProfile -File tools/overworld_replay.ps1 -Mode still -Label mata01 -View "-6.291060,106.795182 1.74 -21 3"
powershell -NoProfile -File tools/overworld_replay.ps1 -Mode movie -Label film01
ffmpeg -framerate 20 -i dist/benchmark/film01-standar-movie/%04d.png -frames:v 1200 -vf scale=1280:720 -an -c:v libx264 -crf 19 -preset veryfast -pix_fmt yuv420p -movflags +faststart dist/film01.mp4
```

Untuk memeriksa angka tanpa menjalankan game, ekstrak `pengukuran.zip` ke folder baru, lalu jalankan `python tools/overworld_stats.py --root <folder-hasil-ekstraksi>` dengan mengganti penanda folder. [Peluncur](../../../tools/overworld_replay.ps1) dan [perhitungan](../../../tools/overworld_stats.py) tersedia di repositori.

**Pemeriksaan teknis.** 101 tes biasa dan 4 tes lokal tambahan lulus, termasuk uji kontinuitas rute dan perpindahan petak. Satu uji jaringan dilewati. Clippy lulus. Pada pengambilan video, peluncur PowerShell awal melaporkan kegagalan setelah 1.200 frame tersimpan. Pencatatan kode keluar di Windows PowerShell diperbaiki untuk sesi berikutnya. Seluruh frame berhasil dikodekan, durasi dan jumlah frame diverifikasi dengan ffprobe dan video berhasil didekode penuh dengan FFmpeg.

Asisten menilai hasil berdasarkan gambar diam dan sampel frame rekaman. Umpan balik pemain sebelum langkah ini menyatakan efek visual kurang terlihat. Belum ada penilaian pemain atas rute ini. Berikutnya periksa geometri dan elevasi terhadap OSM serta DEM di simpang dan gang yang sama pada 7.1.02.
