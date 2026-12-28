# Info Loker · Jelajah Indonesia

Mode desktop tambahan ini memisahkan eksplorasi geografis dari ekonomi, pekerjaan, NPC dan simpanan Kota Gemah Ripah. Selama menjelajah, simulasi kota dijeda. Mode jelajah memakai kamera terbang dan sudut pandang orang pertama. Misi dan karakter kota belum dipindahkan ke jaringan jalan nasional.

## Cara masuk

* Tekan **F10** dari pembuka, menu, permainan, jeda atau peta kota. Gunakan panah kiri dan kanan untuk memilih salah satu dari 38 pusat provinsi yang terdaftar di OSM.
* Klik titik putih atau lokasi bebas. Gulir untuk memperbesar di sekitar kursor, lalu tahan tombol kanan untuk menggeser peta. Tekan **G** untuk mengetik lintang, bujur dalam derajat desimal. Contohnya `-6.29194, 106.7953`. Tekan Enter untuk memilih koordinat, lalu Enter lagi untuk masuk ke tampilan 3D.
* Gerak dengan WASD, tahan Shift untuk mempercepat. Putar pandangan dengan menyeret tombol kanan atau tombol panah. Q turun dan E naik. Tekan F di ruang terbuka untuk berjalan atau kembali terbang. M atau Esc membuka atlas. F10 kembali langsung ke sesi lama.
* Indeks Geofabrik dapat dipakai offline. Unduhan DEM rinci tambahan dan petak vektor mode standar memerlukan HTTPS dan curl bawaan Windows. Permintaan publik menyertakan nomor petak yang sedang dilihat dan alamat IP. Tidak ada data profil atau simpanan yang dikirim. Cache berada di `%LOCALAPPDATA%\InfoLoker\osm-v1` dengan batas 512 MiB. R mencoba kembali data yang gagal. Aktifkan `INFO_LOKER_OFFLINE=1` sebelum menjalankan game untuk hanya membaca paket dan cache.

## Cakupan dan metode

Batas pilihan berasal dari [relasi Indonesia 304751](https://www.openstreetmap.org/relation/304751), versi 268. Semua cincin luar dan dalam ikut dihitung. Negara tetangga ditampilkan redup pada atlas. Petak perbatasan dapat menampilkan objek tetangga sebagai konteks. Pemilihan lokasi dan pusat gerak dibatasi oleh relasi. Ini bukan peta untuk navigasi atau penetapan batas hukum.

Atlas 4608 × 2048 memakai air dari vektor OSM z7 dan elevasi dari 144 petak Mapzen z7. Relief cadangan disimpan sebagai PNG abu-abu 16 bit dengan nilai nol meter pada 12000. Detail awal berisi 120 petak vektor z14 dan 56 DEM z12, termasuk jendela awal 38 pusat provinsi serta DEM untuk TB Simatupang dan Natuna. DEM rinci di luar cakupan paket atau cache memerlukan jaringan. Garis pantai dan pulau kecil pada atlas nasional mengalami penyederhanaan. Koordinat tetap bisa dipilih dengan G.

Pembacaan dilakukan langsung oleh Rust dan Bevy. Mode lokal membaca data OSM dari indeks Geofabrik. Mode standar memakai skema OpenMapTiles. Pusat koordinat memakai presisi ganda dalam proyeksi Web Mercator. Sebelum render, objek digeser relatif terhadap posisi pemain dengan koreksi skala lintang. Maksimum 7 × 7 petak aktif sekitar 300 m per sisi, tiga pekerjaan pembuatan mesh sekaligus dan dua unggahan mesh per frame. Petak lama dilepas saat keluar dari jangkauan. Model desktop sebelumnya dan jalur Blender tetap tersedia.

Terrain memakai format Terrarium dengan elevasi meter = 256R + G + B/256 − 32768. Sampel z12 berjarak sekitar 38 m di khatulistiwa. Elevasi negatif dibatasi ke permukaan laut. Lereng diinterpolasi dan detail kontur bergantung resolusi sumber. Saat DEM detail tidak tersedia game beralih ke relief nasional z7. Perbedaan antarsumber, pemotongan fitur di batas petak, estimasi tinggi, lebar jalan dan bentuk atap dapat menimbulkan ketidakakuratan lokal. Wilayah tanpa data bangunan tidak diisi permukiman rekaan.

Bangunan mengikuti tapak poligon dengan lubang, tinggi tampilan dan ketinggian dasar yang tersedia. Fasad, pintu, bidang jendela, kanopi, atap dan vegetasi merupakan interpretasi prosedural. Toko dan masjid memakai klasifikasi POI yang berada dalam poligon. Acuan bentuk mencakup [studi fasad ruko](https://journal.lppmunindra.ac.id/index.php/Jurnal_Desain/article/download/26349/7478), [Monas dari Kementerian Kebudayaan](https://museum.kemenbud.go.id/museum/profile/monumen%2Bnasional) dan [detail api dari Dinas Kebudayaan Jakarta](https://dinaskebudayaan.jakarta.go.id/cagar-budaya/bangunan/monumen-nasional/). Tinggi dan warna bangunan lain tidak diverifikasi satu per satu.

### Tanah dan tapak 7.1.02

[Pemeriksaan Fatmawati dan Yogyakarta](../screenshots/overworld/7.1.02/README.md) membedakan data sumber dan hasil perkiraan. Permukaan jalan dasar dipotong mengikuti segitiga DEM. Jalan selebar maksimal 5,2 m juga dipotong pada pertemuan dengan tapak bangunan dasar. Tepi pendekat dan sambungan trotoar masih perlu diperiksa terpisah. Lantai bangunan memakai elevasi maksimum yang diambil di tepi dan bagian dalam tapak, sedangkan dinding dilanjutkan ke bawah titik terendah.

Pada indeks Geofabrik, `bridge=yes` dan urutan `layer` membedakan jalan layang serta rel MRT di atas jalan bawah. Tinggi dek, ramp, pembatas tepi dan penyangga diperkirakan. Pijakan jalan bawah tetap terpisah dari jalan tol dan rel. Pembatas OSM dengan layer bukan nol tidak dipasang di tanah. Untuk kolam kecil yang seluruh poligonnya berada di satu petak z14, generator dapat memotong tanah dan membentuk bidang air datar. Lihat [batas penerapan](../screenshots/overworld/7.1.02/README.md#sumber-dan-perkiraan).

### Arsitektur prosedural

Generator mempertahankan tapak OSM, lubang halaman dan batas tabrakan. Pada mode Geofabrik, `building:material`, `building:colour`, `roof:material`, `roof:colour`, `roof:shape`, `building:levels` dan tinggi dipakai bila tersedia. Jumlah lantai visual dibatasi oleh tinggi bersih setelah ruang atap diperhitungkan. Pada masjid sederhana, kubah dimasukkan ke tinggi total. Atap datar eksplisit dan tapak berhalaman tidak diberi kubah otomatis.

* Rumah kampung memakai variasi dinding, daun jendela kayu dan ventilasi. Rumah modern memakai pintu dengan kaca samping dan aksen batu. Rumah deret memakai modul pintu dan jendela berulang.
* Ruko dan warung memakai etalase dan kanopi. Kantor memakai modul kaca, masjid memakai bukaan lengkung dan gudang memakai pintu gulung. Teks TOKO dan WARUNG merupakan penanda jenis generik, bukan nama usaha. Fungsi mengikuti tag bangunan atau titik usaha dan tempat ibadah yang masuk poligon. Kafe dan restoran kecil dapat memakai tampilan warung.
* Bangunan yang tidak punya klasifikasi detail memakai perkiraan dari ukuran, bentuk atap, tinggi dan lokasi. Bentuknya dapat berbeda dari lapangan. Makin jauh petak, makin sedikit detail fasad yang dibuat. Pintu dan kanopi tidak mengubah area berjalan.

Untuk memeriksa tampilan yang sama di desktop, tetapkan `INFO_LOKER_DEBUG=overworld_Yogyakarta` dan `INFO_LOKER_VIEW=-7.79557,110.36548 3.8 -43 -4` sebelum membuka game. Format tampilan adalah lintang,bujur diikuti ketinggian dalam meter, arah dan kemiringan kamera dalam derajat. Arah nol menghadap utara. Kemiringan positif mengarah ke bawah. Pengaturan ini hanya dipakai saat mode debug Overworld aktif.

### Material dan lingkungan

Mode F10 memakai dua atlas dasar 1024 × 1792 yang tertanam di executable. Satu atlas memuat warna sRGB. Atlas linear memuat oklusi ambien, kekasaran dan sifat logam di kanal merah, hijau dan biru. Keduanya dipakai bersama oleh semua petak, termasuk saat offline. Ada 28 bidang tekstur dan lima tingkat resolusi (mipmap). Total data kedua atlas dalam format RGBA8 sekitar 18,6 MiB. Profil `standar` dan `tinggi` juga memuat atlas ketiga dengan normal RGB dan ketinggian linear dalam alfa, sehingga totalnya sekitar 28 MiB. Angka ini hanya mencakup data tekstur atlas. Untuk membuat ulang tekstur prosedural dari sumber proyek, jalankan `python tools/overworld_materials.py` dengan NumPy dan Pillow sebelum kompilasi Rust.

* Mode Geofabrik membaca `roof:material` dan `surface` jika tersedia. Contohnya seng, genteng, aspal, paving dan kerikil. Material yang kosong diperkirakan dari jenis bangunan atau jalan. Tekstur ini bukan foto tiap lokasi.
* Sisi depan rumah dan ruko diperkirakan dari arah jalan terdekat dalam radius 65 m. Jika tidak ada jalan di dekatnya, sisi terpanjang yang memenuhi syarat dipakai sebagai perkiraan. Pintu, kaca, kanopi dan etalase adalah detail visual. Pintu tidak membuka interior.
* Mode lokal memakai titik OSM `natural=tree`, `power=pole` dan `highway=street_lamp`. Pohon dan tiang mengikuti ketinggian medan dan masuk pemeriksaan tabrakan. Sebagian vegetasi di area hijau dibuat prosedural. Area jalan, bangunan dan air disaring sebelum penempatan. Lensa lampu jalan di petak dekat memakai material emisif. Pantulan cahaya di sekitar lensa memakai bloom pada profil standar dan tinggi. Tiap tiang tidak menambah sumber cahaya dinamis.

### Jalan dan efek visual tahap 7

Jalankan dari PowerShell dengan `$env:INFO_LOKER_FX='standar'` lalu `.\info_loker.exe` di folder hasil ekstraksi. Pilih `hemat` untuk material dasar, `standar` untuk normal permukaan, riak dan bloom, atau `tinggi` untuk kamera pantulan air, kabut volumetrik, relief dekat, distorsi panas dan motion blur. Mulai ulang game setelah mengganti profil. Pertahankan folder `assets/shaders` di samping aplikasi.

Di Malioboro coba **G** lalu `-7.79557, 110.36548`. Di sekitar Benteng Vredeburg coba `-7.80068, 110.36551`. Tekan Enter dua kali. Kelengkapan detail bergantung pada indeks lokal dan DEM. Mesin membaca tag sisi trotoar, saluran tepi, median, penyeberangan, pagar dan jalur listrik udara. Saat data kurang lengkap, lebar, pola kanstin, bollard dan detail lain bisa berupa perkiraan. Model kabel mengikuti simpul garis dengan lengkung buatan. Penampang jalan mengikuti relief setempat.

### Tingkat detail dan pengujian laptop

Sembilan petak di sekitar pemain memakai permukaan 48 × 48 dan fasad lengkap. Sebanyak 16 petak berikutnya memakai 24 × 24, lalu 24 petak luar memakai 16 × 16. Semua tingkat mengikuti diagonal DEM dan memakai 48 segmen di setiap sisi luar. Petak yang jauh memakai lebih sedikit bidang untuk pohon, marka dan jendela. Tapak, batas air, jembatan dan letak batang tetap sama saat detail berubah.

Jendela data mengikuti pemain saat melewati tepi petak. Pusat detail baru bergeser setelah pemain bergerak sekitar 30 m melewati batas agar gerakan bolak-balik tidak memicu pembangunan ulang berulang kali. Mesh pengganti dipasang saat siap. Satu unggahan pertama dengan setidaknya 32.768 vertex menunda unggahan berikutnya sampai frame selanjutnya.

Uji CPU berikut memerlukan indeks lokal. Jalankan dari akar proyek. Uji pertama memeriksa perpindahan dan jumlah objek di Bevy. Dua perintah pengukuran membandingkan ukuran atribut vertex pada 49 petak yang sama di TB Simatupang, Yogyakarta dan Ambon. Setiap vertex memakai 32 byte untuk posisi, normal, warna RGBA8 dan koordinat tekstur UV16. Tes membaca ukuran atribut langsung dari mesh Bevy. Angka ini tidak mencakup seluruh RAM proses, VRAM atau FPS.

```powershell
$env:INFO_LOKER_OFFLINE = '1'
cargo test --manifest-path apps/info_loker/Cargo.toml headless_lod_stream -- --ignored
$env:INFO_LOKER_TEST_FULL_DETAIL = '1'
cargo test --manifest-path apps/info_loker/Cargo.toml partition_budget -- --ignored --nocapture
Remove-Item Env:INFO_LOKER_TEST_FULL_DETAIL
cargo test --manifest-path apps/info_loker/Cargo.toml partition_budget -- --ignored --nocapture
```

## Sumber dan lisensi

* © OpenStreetMap contributors. [Hak cipta dan atribusi OSM](https://www.openstreetmap.org/copyright). Basis data OSM dan turunannya dalam folder `assets/indonesia`, termasuk batas, daftar lokasi dan vektor MVT, tersedia di bawah [Open Database License 1.0](https://opendatacommons.org/licenses/odbl/1-0/). File data terpisah dari kode dan aset game lain.
* [OpenFreeMap](https://openfreemap.org/) dan © [OpenMapTiles](https://openmaptiles.org/schema/) untuk penyediaan tile dan skema vektor. Paket awal memakai versi `20261220_080001_pt`. Versi unduhan dinamis mengikuti metadata penyedia dan bisa berbeda dari paket.
* [Mapzen Terrain Tiles di AWS](https://registry.opendata.aws/terrain-tiles/). Global GMTED2010 and SRTM terrain data courtesy of the U.S. Geological Survey. Global ETOPO1 terrain data U.S. National Oceanic and Atmospheric Administration. [Sumber dan ketentuan atribusi](https://github.com/tilezen/joerd/blob/master/docs/attribution.md).

## Ekstrak mentah nasional

Di Windows, jalankan `python tools/download_indonesia.py` dari akar proyek dengan Python 3.11 atau lebih baru. Perintah yang sama melanjutkan potongan tersimpan setelah laptop dimatikan. Lihat progres tanpa mengunduh ulang dengan `python tools/download_indonesia.py --status`. Status `verified` berarti panjang dan MD5 berkas sesuai dengan publikasi Geofabrik. Proses menyimpan versi sumber di `data/geofabrik/snapshot.json` agar perubahan harian tidak mencampur potongan.

Berkas akhir `data/indonesia-latest.osm.pbf` merupakan salinan [ekstrak Geofabrik](https://download.geofabrik.de/asia/indonesia.html) yang juga mencakup Timor-Leste. Generator desktop membaca hasil indeksnya tanpa memuat PBF ke RAM. Berkas mentah tidak masuk Git atau ZIP game. Pengunduhan dan verifikasi memakai CPU serta disk tanpa GPU.

## Indeks lokal dan pembagian dunia

Saat masuk ke tampilan 3D dengan F10 lalu Enter, game mencari `data/indonesia-z17/manifest.json` di folder proyek atau di samping folder aset. Atur `INFO_LOKER_INDEX` ke direktori indeks bila disimpan di disk lain. Baris **Geofabrik 3D** menunjukkan bahwa sumber mesh adalah indeks lokal. Tekan **I** saat berada di dunia 3D untuk beralih ke peta standar dan tekan lagi untuk kembali. Pergantian ini membangun ulang petak di sekitar posisi pemain. Jika indeks tidak ada atau tidak bisa dibaca, game memakai peta standar.

Pembaca Rust memakai koordinat Web Mercator z17 yang sama dengan renderer. Setiap perpindahan petak memperbarui jendela 7 × 7, mempertahankan objek yang masih diperlukan, dan melepas kandidat di luar jangkauan. Pencarian dan pembacaan file dijalankan pada worker I/O. Hasil dari lokasi lama diabaikan bila pemain sudah berpindah. Data lokal yang lolos penyaringan diubah ke koordinat meter per petak, lalu dibentuk menjadi mesh beserta geometri tabrakan. Jumlah mentah pada baris indeks bisa berbeda dengan jumlah tapak yang dirender karena bagian bangunan, relasi, dan penyaringan tag.

### Geometri lokal

* Tapak, bagian gedung, tinggi, lantai, bentuk atap dan elevasi dasar mengikuti atribut OSM bila tersedia. Nilai yang hilang diestimasi. Rangkaian way dalam multipolygon disambung berdasarkan ID node dan mempertahankan halaman dalam. Relasi yang tidak lengkap dilewati. Pencarian tambahan dibatasi hingga 512 anggota di luar jendela per pembaruan. Tidak semua relasi kompleks dapat dibentuk.
* Jalan mengikuti titik OSM dan mengambil lebar eksplisit atau perkiraan dari lajur dan kelas. Terowongan tidak digambar sebagai jalan permukaan. Penyeberangan jembatan dapat dilalui di atas aliran air. Jembatan memakai tinggi pendekatan, tanpa simulasi struktur lengkap.
* Sungai dan perairan memakai garis serta poligon lokal. Di area pesisir, lapisan laut terpisah hanya tersedia bila petak vektor bawaan atau cache memiliki poligon laut. Mode lokal tidak mengunduh vektor baru untuk melengkapi laut. Elevasi permukaan memakai DEM Mapzen dan interpolasi relief nasional bila detail tidak tersedia. Ketajaman kontur dan sambungan antarpetak bergantung pada DEM tetangga yang tersedia.
* Uji offline dilakukan tanpa render GPU. Di PowerShell, set `$env:INFO_LOKER_OFFLINE='1'`, lalu jalankan `cargo test --manifest-path apps/info_loker/Cargo.toml local_mesh_national -- --ignored --nocapture` dari akar proyek dengan indeks terpasang. Uji ini membangun mesh di 38 pusat provinsi, TB Simatupang, dan Natuna.

### Menyiapkan indeks di komputer lain

Untuk pemindahan tanpa membangun ulang, salin seluruh folder `data/indonesia-z17` ke folder `data` di samping executable. Gunakan sistem berkas yang mendukung file di atas 4 GB seperti NTFS. PBF asli tidak dibutuhkan saat bermain. Paket ZIP dan Git tidak memuat indeks nasional. Jika ingin membuatnya kembali dari PBF urut ID yang sudah diunduh, jalankan dari akar proyek dengan Rust dan ruang kosong sekitar 12 GB di luar PBF.

```powershell
cargo run --release --locked -p osm-baker --features pbf -- index
cargo run --release --locked -p osm-baker --features pbf -- query --lat -6.29194 --lon 106.7953
cargo run --release --locked -p osm-baker --features pbf -- query --places apps/info_loker/assets/indonesia/places.tsv
```

Perintah `index` menolak tujuan yang sudah ada. Pilih `--input FILE --out FOLDER_BARU` untuk versi lain. Penyortiran menggunakan berkas sementara di direktori berakhiran `.building`. Nama akhir baru dipasang setelah penulisan selesai. Untuk membaca versi lain, tambahkan `--index FOLDER_BARU` ke `query`. Radius standar 3, rentang 0 sampai 8 petak. Opsi `--dump` mengeluarkan geometri dan tag dalam JSON per baris setelah ringkasan.

### Struktur dan batas data

* `records.bin` menyimpan titik bertag, geometri way dengan ID titik dan koordinat E7, serta anggota relasi berikut perannya. Titik tanpa tag tersedia melalui geometri dan anggota relasi. `objects.idx` memetakan tipe dan ID ke posisi rekaman.
* `cells.idx` memuat referensi terurut dari petak ke objek serta referensi balik anggota ke relasi. `pages.idx` memuat satu entri per 256 referensi. Fitur panjang direferensikan di tingkat lebih kasar, lalu disaring dengan pemeriksaan potongan garis dan poligon. Luas poligon yang melingkupi jendela tetap diperhitungkan. Relasi dapat dicari dengan `Index::parents` dan `Index::object`. Jumlah bangunan di ringkasan menghitung way dengan tag building, belum menggabungkan multipolygon menjadi bangunan tunggal.
* Indeks mempertahankan cakupan PBF Geofabrik termasuk Timor-Leste dan area perbatasan. Relasi 304751 tetap membatasi pusat jelajah. Snapshot `indonesia-261226.osm.pbf` menghasilkan indeks 9.691.855.244 byte. Semua 50.992.045 way memiliki koordinat lengkap. Pada 72.231 relasi, 52 referensi ke node tidak memiliki koordinat. Audit menemukan 7.652 ID way dan 78 ID relasi anggota yang tidak ada di ekstrak. ID dan peran tetap disimpan. Pemroses multipolygon harus memeriksa kelengkapan anggota.
* Data indeks turunan © OpenStreetMap contributors, [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Untuk pengujian dengan indeks nasional tersedia, jalankan `cargo test --release -p osm-baker --features pbf local_indonesia_pack -- --ignored` dan `cargo test --manifest-path apps/info_loker/Cargo.toml cpu_stream_rejects_stale_position -- --ignored`.

## Membangun ulang

Jalankan di akar repositori dengan Python 3.11 dan paket requests, Pillow, numpy, shapely, mapbox-vector-tile. `python tools/indonesia.py` memakai cache sumber di `data/atlas` dan `data/304751.osm`. Gunakan direktori kerja baru untuk mengambil snapshot terbaru yang konsisten. Ikutkan folder `assets/indonesia` dan dokumen ini saat mendistribusikan ZIP. `python tools/package_playtest.py` melakukannya setelah build desktop.

Uji lokal memakai `cargo test --manifest-path apps/info_loker/Cargo.toml overworld`. Uji koneksi terpisah memakai `cargo test --manifest-path apps/info_loker/Cargo.toml stream_outside_seed -- --ignored` dengan cache kosong.
