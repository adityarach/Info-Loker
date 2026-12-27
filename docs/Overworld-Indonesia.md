# Info Loker · Jelajah Indonesia

Mode desktop tambahan ini memisahkan eksplorasi geografis dari ekonomi, pekerjaan, NPC dan simpanan Kota Gemah Ripah. Selama menjelajah, simulasi kota dijeda. Mode jelajah memakai kamera terbang dan sudut pandang orang pertama. Misi dan karakter kota belum dipindahkan ke jaringan jalan nasional.

## Cara masuk

* Tekan **F10** dari pembuka, menu, permainan, jeda atau peta kota. Gunakan panah kiri dan kanan untuk memilih salah satu dari 38 pusat provinsi yang terdaftar di OSM.
* Klik titik putih atau lokasi bebas. Gulir untuk memperbesar di sekitar kursor, lalu tahan tombol kanan untuk menggeser peta. Tekan **G** untuk mengetik lintang, bujur dalam derajat desimal. Contohnya `-6.29194, 106.7953`. Tekan Enter untuk memilih koordinat, lalu Enter lagi untuk masuk ke tampilan 3D.
* Gerak dengan WASD, tahan Shift untuk mempercepat. Putar pandangan dengan menyeret tombol kanan atau tombol panah. Q turun dan E naik. Tekan F di ruang terbuka untuk berjalan atau kembali terbang. M atau Esc membuka atlas. F10 kembali langsung ke sesi lama.
* Detail di luar paket memerlukan koneksi HTTPS dan curl bawaan Windows. Permintaan publik menyertakan nomor petak yang sedang dilihat dan alamat IP. Tidak ada data profil atau simpanan yang dikirim. Cache berada di `%LOCALAPPDATA%\InfoLoker\osm-v1` dengan batas 512 MiB. R mencoba kembali data yang gagal. Aktifkan `INFO_LOKER_OFFLINE=1` sebelum menjalankan game untuk hanya membaca paket dan cache.

## Cakupan dan metode

Batas pilihan berasal dari [relasi Indonesia 304751](https://www.openstreetmap.org/relation/304751), versi 268. Semua cincin luar dan dalam ikut dihitung. Negara tetangga ditampilkan redup pada atlas. Petak perbatasan dapat menampilkan objek tetangga sebagai konteks. Pemilihan lokasi dan pusat gerak dibatasi oleh relasi. Ini bukan peta untuk navigasi atau penetapan batas hukum.

Atlas 4608 × 2048 memakai air dari vektor OSM z7 dan elevasi dari 144 petak Mapzen z7. Relief cadangan disimpan sebagai PNG abu-abu 16 bit dengan nilai nol meter pada 12000. Detail awal berisi 120 petak vektor z14 dan 54 DEM z12, termasuk jendela awal di seluruh 38 pusat provinsi. Data area lain diambil sesuai posisi. Belum ada salinan offline rinci seluruh Indonesia. Garis pantai dan pulau kecil pada atlas nasional mengalami penyederhanaan. Koordinat tetap bisa dipilih dengan G.

Pembacaan dilakukan langsung oleh Rust dan Bevy. OSM diproses lewat skema OpenMapTiles. Pusat koordinat memakai presisi ganda dalam proyeksi Web Mercator. Sebelum render, objek digeser relatif terhadap posisi pemain dengan koreksi skala lintang. Maksimum 7 × 7 petak aktif sekitar 300 m per sisi, tiga pekerjaan pembuatan mesh sekaligus dan dua unggahan mesh per frame. Petak lama dilepas saat keluar dari jangkauan. Model desktop sebelumnya dan jalur Blender tetap tersedia.

Terrain memakai format Terrarium dengan elevasi meter = 256R + G + B/256 − 32768. Sampel z12 berjarak sekitar 38 m di khatulistiwa. Elevasi negatif dibatasi ke permukaan laut. Lereng diinterpolasi dan detail kontur bergantung resolusi sumber. Saat DEM detail tidak tersedia game beralih ke relief nasional z7. Perbedaan antarsumber, pemotongan fitur di batas petak, estimasi tinggi, lebar jalan dan bentuk atap dapat menimbulkan ketidakakuratan lokal. Wilayah tanpa data bangunan tidak diisi permukiman rekaan.

Bangunan mengikuti tapak poligon dengan lubang, tinggi tampilan dan ketinggian dasar yang tersedia. Fasad, pintu, bidang jendela, kanopi, atap dan vegetasi merupakan interpretasi prosedural. Toko dan masjid memakai klasifikasi POI yang berada dalam poligon. Acuan bentuk mencakup [studi fasad ruko](https://journal.lppmunindra.ac.id/index.php/Jurnal_Desain/article/download/26349/7478), [Monas dari Kementerian Kebudayaan](https://museum.kemenbud.go.id/museum/profile/monumen%2Bnasional) dan [detail api dari Dinas Kebudayaan Jakarta](https://dinaskebudayaan.jakarta.go.id/cagar-budaya/bangunan/monumen-nasional/). Tinggi dan warna bangunan lain tidak diverifikasi satu per satu.

## Sumber dan lisensi

* © OpenStreetMap contributors. [Hak cipta dan atribusi OSM](https://www.openstreetmap.org/copyright). Basis data OSM dan turunannya dalam folder `assets/indonesia`, termasuk batas, daftar lokasi dan vektor MVT, tersedia di bawah [Open Database License 1.0](https://opendatacommons.org/licenses/odbl/1-0/). File data terpisah dari kode dan aset game lain.
* [OpenFreeMap](https://openfreemap.org/) dan © [OpenMapTiles](https://openmaptiles.org/schema/) untuk penyediaan tile dan skema vektor. Paket awal memakai versi `20261220_080001_pt`. Versi unduhan dinamis mengikuti metadata penyedia dan bisa berbeda dari paket.
* [Mapzen Terrain Tiles di AWS](https://registry.opendata.aws/terrain-tiles/). Global GMTED2010 and SRTM terrain data courtesy of the U.S. Geological Survey. Global ETOPO1 terrain data U.S. National Oceanic and Atmospheric Administration. [Sumber dan ketentuan atribusi](https://github.com/tilezen/joerd/blob/master/docs/attribution.md).

## Ekstrak mentah nasional

Di Windows, jalankan `python tools/download_indonesia.py` dari akar proyek dengan Python 3.11 atau lebih baru. Perintah yang sama melanjutkan potongan tersimpan setelah laptop dimatikan. Lihat progres tanpa mengunduh ulang dengan `python tools/download_indonesia.py --status`. Status `verified` berarti panjang dan MD5 berkas sesuai dengan publikasi Geofabrik. Proses menyimpan versi sumber di `data/geofabrik/snapshot.json` agar perubahan harian tidak mencampur potongan.

Berkas akhir `data/indonesia-latest.osm.pbf` merupakan salinan [ekstrak Geofabrik](https://download.geofabrik.de/asia/indonesia.html) yang juga mencakup Timor-Leste. Data ini disiapkan untuk pemrosesan lokal dan belum menggantikan tile yang dibaca game. Berkas mentah tidak masuk Git atau ZIP game. Pengunduhan dan verifikasi memakai CPU serta disk tanpa GPU.

## Membangun ulang

Jalankan di akar repositori dengan Python 3.11 dan paket requests, Pillow, numpy, shapely, mapbox-vector-tile. `python tools/indonesia.py` memakai cache sumber di `data/atlas` dan `data/304751.osm`. Gunakan direktori kerja baru untuk mengambil snapshot terbaru yang konsisten. Ikutkan folder `assets/indonesia` dan dokumen ini saat mendistribusikan ZIP. `python tools/package_playtest.py` melakukannya setelah build desktop.

Uji lokal memakai `cargo test --manifest-path apps/info_loker/Cargo.toml overworld`. Uji koneksi terpisah memakai `cargo test --manifest-path apps/info_loker/Cargo.toml stream_outside_seed -- --ignored` dengan cache kosong.
