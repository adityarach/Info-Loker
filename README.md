# INFO LOKER — Dokumen Perencanaan

> *Game simulasi karier 3rd-person bernuansa Indonesia: dari tukang parkir sampai bos tambang... atau bangkrut, terlilit pinjol, kena tipu "loker abal-abal".*

**Vertical Slice v0.31** · 26 Desember 2026 · Windows

[Karakter](screenshots/12_faces.png) · [Pasar](screenshots/29_bonus_pasar.png) · [Simpang](screenshots/30_bonus_simpang.png) · [Gang](screenshots/31_bonus_gang.png) · [Arteri](screenshots/32_bonus_arteri.png)

[Motor dan helm](screenshots/34_bike_rider.png) · [Sweter dan celana pendek](screenshots/51_sweater.png) · [Kabar Dini](screenshots/47_cerita.png) · [Pagi](screenshots/48_langit.png) · [Senja](screenshots/49_senja.png) · [Malam](screenshots/50_malam.png)

Proyek Windows memakai Bevy untuk permainan dan Blender untuk pembuatan model. Dongakkan kamera untuk melihat langit, awan bergerak, dan perubahan cuaca. Versi sebelumnya tersedia di `archive/v0.29-antigravity` pada commit `e7c7cbd`.

Peta dan minimap mengikuti geometri distrik. Rute angkot dan ambulans memakai lajur kiri dengan dua titik putar balik. [Lihat contoh rute halte seberang](screenshots/28_map_angkot.png).

(Prototipe peta OSM v0.6 tersimpan aman di branch `archive/v0.6-osm-prototype`. Screenshot terbaru selalu menggantikan versi lama di folder **`screenshots/`**.)

## Tahap 7.1 · Realisme visual Overworld desktop

**Target visual tahap 7 belum tercapai.** Kanstin dan riak air sudah terlihat pada gambar uji. Fasad masih berulang, tajuk pohon bersudut dan langit tampak rata. Waktu frame siang kering sudah diukur di Intel Arc terintegrasi. Kualitas malam dan hujan belum terverifikasi.

[Rencana 21 langkah](docs/10-Realisme-Overworld.md#urutan-kerja) · [Progres, bukti dan kekurangan](docs/10-Realisme-Overworld.md#catatan-progres) · [Kriteria selesai](docs/10-Realisme-Overworld.md#aturan-penilaian)

**7.1.02 selesai untuk geometri dasar pada sampel.** JORR dan rel MRT kini terpisah dari jalan bawah. Tapak bangunan membatasi paving gang dan kolam kecil mendapat permukaan datar. [Laporan dan 11 pasangan kamera](screenshots/overworld/7.1.02/README.md) · [Denah OSM](screenshots/overworld/7.1.02/denah.svg) · [Video 60 detik](screenshots/overworld/7.1.02/jakarta-standar.mp4). P95 standar 17,34 ms pada Intel Arc. Tinggi dek dan lokasi pilar masih perkiraan. Berikutnya 7.1.03 membahas sambungan jalan, termasuk ujung trotoar Fatmawati dan celah tipis di Malioboro.

**7.1.01** menyimpan [pembanding TB Simatupang](screenshots/overworld/7.1.01/README.md), [video awal](screenshots/overworld/7.1.01/jakarta-standar.mp4) dan [sembilan lintasan awal](screenshots/overworld/7.1.01/hasil.csv).

## Tahap 7 · Jalan dan pencahayaan di Jelajah Indonesia

**Desktop Windows · 28 Desember 2026.** Tekan **F10**, pilih pusat provinsi dan tekan **Enter**. Untuk mencoba lokasi tertentu, tekan **G**, ketik `-7.79557, 110.36548` lalu tekan **Enter** dua kali. Lihat [trotoar di Malioboro](screenshots/overworld_Malioboro_stage7.png) dan [pantulan air di Yogyakarta](screenshots/overworld_Water_stage7.png). Tahap ini berfokus pada lingkungan 3D di F10. NPC, kendaraan dan alur karier tetap di sesi permainan asal.

Gerakkan kamera dengan **WASD**, tahan klik kanan untuk melihat sekitar, **Q/E** untuk turun atau naik. Tekan **F** di tempat terbuka untuk berjalan. **M** membuka atlas, **I** beralih sumber peta jika indeks tersedia, dan **F10** kembali ke sesi semula.

### Memilih kualitas

Jalankan dari akar proyek di PowerShell. Ubah nilai sebelum membuka game. Di folder ZIP yang sudah diekstrak, ganti perintah terakhir dengan `.\info_loker.exe`.

```powershell
$env:INFO_LOKER_FX = 'standar'
.\run-game.ps1
```

- **hemat** memakai material dasar PBR, kabut jarak, bayangan berjenjang dan geometri jalan. Coba profil ini jika gerakan kamera tersendat.
- **standar** menjadi bawaan dan menambahkan detail permukaan, pantulan langit, riak, warna dan bloom. Nilai variabel yang tidak dikenali juga memilih profil ini.
- **tinggi** menambahkan pantulan lingkungan dengan kamera kedua, kabut volumetrik, distorsi panas, relief dekat dan motion blur. Profil ini menonaktifkan MSAA dan membutuhkan lebih banyak pekerjaan GPU. Uji di perangkat tujuan sebelum memilihnya untuk bermain lama.

### Aturan pembentukan jalan

[Pengolah Geofabrik](apps/info_loker/src/overworld/geofabrik.rs) membaca tag OSM per sisi. Nilai khusus kiri atau kanan mengalahkan nilai umum. Jalur `footway=sidewalk` dapat berdiri sendiri, sementara `sidewalk=separate` mencegah pembuatan trotoar tambahan di sisi tersebut. Simpang diberi celah agar kanstin, median dan marka tidak menutup jalan masuk. Jalan satu arah tidak diberi garis putus-putus pembagi arah. Lebar jalan, saluran, median dan detail tepi yang tidak dipetakan dapat diperkirakan dari kelas dan lebar ruas. Peta standar membawa lebih sedikit tag.

[Geometri jalan](apps/info_loker/src/overworld/infrastructure.rs) mengikuti elevasi DEM. Area sempit diperiksa terhadap tapak bangunan. Permukaan trotoar ikut menentukan tinggi langkah. Pemeriksaan gerak mencakup pagar, median, tiang dan bollard. Ukuran, bentuk fasad, posisi detail tambahan dan keausan adalah rekonstruksi prosedural. Kualitas setempat bergantung pada kelengkapan OSM dan resolusi DEM.

### Teknik render yang dipakai

Tabel ini mencatat implementasi di kode. Dampak visual tiap teknik masih perlu dibuktikan secara terpisah. Kolom profil menunjukkan tingkat minimum. Efek yang memerlukan objek tertentu atau arah cahaya tertentu hanya terlihat dalam kondisi yang sesuai.

| No. | Teknik | Profil | Penerapan di F10 |
|---|---|---|---|
| 1 | Procedural geometry | hemat | Memecah ruas menjadi segmen hingga 5 m dan menyusun permukaan, saluran, kanstin serta marka mengikuti medan. |
| 2 | Shadow mapping | hemat | Matahari terarah memakai peta kedalaman untuk bayangan bangunan dan objek. |
| 3 | Procedural texture | hemat | Python membangkitkan pola aspal, dinding, atap, paving dan permukaan lain sebelum kompilasi. |
| 4 | Normal mapping | standar | Shader membaca normal RGB dengan basis tangen dari turunan posisi dan UV. Detail memudar di kejauhan. |
| 5 | Weathering | hemat | Retakan, tambalan, bekas ban dan noda dibakar ke tekstur. Polanya tetap sepanjang permainan. |
| 6 | Procedural instancing | hemat | Bollard dan lensa lampu di petak dekat berbagi mesh serta material per jenis agar bisa dikelompokkan Bevy. |
| 7 | Atmospheric fog | hemat | Kabut jarak linear menyesuaikan ketinggian kamera dan menyamarkan ujung wilayah yang dimuat. |
| 8 | Color grading | standar | Kontras nada tengah 1,045, saturasi akhir 1,055 dan sedikit penyesuaian suhu warna. |
| 9 | Planar reflection | tinggi | Kamera cermin 512 × 288 memakai bidang potong miring. Satu elevasi air dipilih dari petak dekat saat kamera berada di atas air. |
| 10 | PBR texture | hemat | Albedo sRGB dan atlas linear ORM untuk oklusi ambien, kekasaran dan sifat logam. |
| 11 | Emissive bloom | standar | Lensa lampu jalan emisif menghasilkan pijar halus dengan intensitas bloom 0,055. Tiap lensa tidak menambah lampu dinamis. |
| 12 | Volumetric light | tinggi | Sinar matahari dihamburkan dalam volume kabut sekitar kamera dengan 24 langkah sampling. |
| 13 | Procedural modelling | hemat | Merakit pagar, tembok, pembatas, trotoar dengan jalur pemandu, tiang dan kabel melengkung dari fitur peta. |
| 14 | Clearcoat flake shader | standar | Lapisan mengilap dengan variasi serpihan pada seng dan pintu gulung logam. |
| 15 | Dynamic reflection | standar | Pantulan langit berubah menurut pandangan dan normal air. Profil tinggi juga memperbarui pantulan lingkungan setiap frame di sekitar bidang aktif. |
| 16 | Parallax occlusion mapping | tinggi | Maksimal 10 langkah pada genteng, aspal, paving, bata, batu dan kaki dinding. Efek memudar pada jarak 20–68 m. |
| 17 | Leaf translucency | standar | Perkiraan cahaya tembus pada tajuk daun yang disinari dari belakang. |
| 18 | Cascaded shadow map | hemat | Empat tingkat untuk bayangan di nomor 2. Tingkat pertama berakhir pada 48 m dan jangkauan maksimum 685 m. |
| 19 | Ripple simulation | standar | Gelombang berjalan dan riak lingkaran teredam mengubah pantulan. Simulasi analitis ini belum merespons benturan objek. |
| 20 | Heat haze distortion | tinggi | Shader transmisi menggeser sampel gambar hingga 2,6 piksel vertikal di atas segmen aspal tertentu pada jarak 6–105 m. |
| 21 | God rays | tinggi | Berkas cahaya muncul saat penghalang memotong sinar di volume pada nomor 12. Visibilitas bergantung pada sudut kamera. |
| 22 | Per-object motion blur | tinggi | Bevy memakai vektor gerak per objek dengan 4 sampel dan `shutter_angle = 0.32`. Geometri statis yang digabung per petak berbagi transformasi. |

### Pengembangan dan pengujian

- **Runtime** menggunakan Rust edisi 2024 dan Bevy 0.20.1. Blender digunakan untuk model buatan tangan di game. [Pembuat mesh](apps/info_loker/src/overworld/mesh.rs) mengubah koordinat OSM dan DEM langsung menjadi mesh Bevy. [Pengelola petak](apps/info_loker/src/overworld/mod.rs) menjaga 49 petak aktif saat data lengkap, dengan 9 petak dekat, 16 menengah dan 24 jauh. Objek tambahan ikut dilepas bersama petak induknya.
- **Data** berasal dari [© OpenStreetMap contributors, ODbL 1.0](https://www.openstreetmap.org/copyright). Indeks lokal `data/indonesia-z17` sekitar 9,69 GB disimpan terpisah dari ZIP. Arahkan `INFO_LOKER_INDEX` ke folder indeks bila lokasi berbeda. Lihat [panduan pemasangan, sumber, lisensi, DEM dan cache](docs/Overworld-Indonesia.md). `INFO_LOKER_OFFLINE=1` membatasi pembacaan ke data lokal.
- **Material** dihasilkan oleh [overworld_materials.py](tools/overworld_materials.py) dengan Python, NumPy dan Pillow. Jalankan `python tools/overworld_materials.py` bila mengubah generator, lalu kompilasi ulang. Tiga PNG ditanam di executable. Dua atlas dasar memakai sekitar 18,6 MiB, atau sekitar 28 MiB dengan atlas normal dan tinggi. Angka ini mencakup lima mipmap per atlas RGBA8 berukuran 1024 × 1792. Buffer render, mesh dan aset lain dihitung terpisah.
- **Efek** diatur di [effects.rs](apps/info_loker/src/overworld/effects.rs). [nusantara.wesl](apps/info_loker/assets/shaders/nusantara.wesl) memperluas material PBR dan [haze.wesl](apps/info_loker/assets/shaders/haze.wesl) membaca hasil transmisi layar. Simpan folder `assets` bersama executable saat distribusi. Kamera cermin memakai salinan tampilan mesh dasar tanpa membaca target pantulannya sendiri. Air lebih dari 1,5 m dari elevasi acuan memakai perkiraan pantulan langit.

Untuk mengulangi pemeriksaan di Windows, jalankan perintah berikut dari akar repositori dengan Rust, linker yang sesuai, dependensi dan indeks lokal tersedia. Baris pengujian kedua menjalankan uji indeks dan streaming lokal serta melewati uji jaringan.

```powershell
$env:INFO_LOKER_OFFLINE = '1'
.\run-game.ps1 -BuildOnly
cargo test --locked --manifest-path apps/info_loker/Cargo.toml
cargo test --locked --manifest-path apps/info_loker/Cargo.toml -- --ignored --skip stream_outside_seed
cargo clippy --locked --manifest-path apps/info_loker/Cargo.toml --all-targets -- -D warnings
python tools/package_playtest.py
```

Pada pengujian tahap 7 dengan indeks lokal, atribut vertex mesh utama untuk 49 petak memakai 36,5 MiB di TB Simatupang, 65,7 MiB di Yogyakarta dan 41,3 MiB di Ambon. Ukuran ini tidak mencakup objek tambahan, tekstur dan buffer kamera. Pengujian render memakai Intel Arc terintegrasi lewat Vulkan. Uji 7.1.01 mencakup tiga lintasan 60 detik per profil. Performa jangka panjang dan RX 6600 belum diukur. Lihat [cara mengulangi pengukuran](docs/Overworld-Indonesia.md#tingkat-detail-dan-pengujian-laptop).

Untuk menyimpan satu gambar lalu keluar, jalankan contoh ini dalam sesi PowerShell baru. Format kamera adalah lintang,bujur lalu ketinggian dalam meter, arah dari utara dan kemiringan ke bawah dalam derajat. Untuk tampilan air gunakan `tinggi` dan `-7.80068,110.36551 4 4 9`. Tutup sesi ini setelah pengujian agar variabel debug tidak terbawa saat bermain.

```powershell
$env:INFO_LOKER_OFFLINE = '1'
$env:INFO_LOKER_DEBUG = 'overworld_Yogyakarta'
$env:INFO_LOKER_FX = 'standar'
$env:INFO_LOKER_VIEW = '-7.79557,110.36548 4.5 -18 8'
$env:INFO_LOKER_CAPTURE = Join-Path $PWD 'uji-jalan.png'
.\run-game.ps1
```

## Ruang Gaya

Tekan `U` di menu utama, saat jeda, atau di dekat kos. Nomor slot ada di atas panel kiri. Saat memulai karier, pilih profil dan barang gratis dulu. Setelah karier dimulai, uang belanja diambil dari saldo slot aktif.

- Atur model, kulit, mata, empat proporsi tubuh, empat bentuk awal wajah, 14 detail wajah, rambut, alis dan kumis. Putar dengan `Q` dan `E` atau seret karakter. Gunakan `1` sampai `4` untuk kamera wajah, dada, seluruh tubuh dan kaki.
- Coba pakaian, sepatu dan aksesori. Lihat harga tiap barang, total dan sisa saldo di kanan. Pilih **Tinjau pembelian** lalu **Bayar & pakai**, atau tekan `Enter` untuk tiap tahap. Pilihan yang sudah dimiliki bisa langsung disimpan.
- Saldo kurang akan membatalkan pembayaran. **Milikku** melepas barang yang belum dibeli. `Esc` membatalkan konfirmasi, lalu `Esc` lagi mengembalikan tampilan awal.
- Hak pakai mengikuti model barang di karier itu, termasuk saat mengganti warna atau model tubuh. Paket SakuOS membuka komponennya di Ruang Gaya. Membeli potongan terpisah tidak memberi bonus reputasi paket. Karier baru mulai dengan inventaris baru.

Versi sebelum Ruang Gaya tersimpan di [archive/v0.30-sakuos](https://github.com/adityarach/Info-Loker/tree/archive/v0.30-sakuos).

## Uji main desktop Windows

[Lari di Pasar Mangga Muda](screenshots/56_desktop_sprint.png) · [Profil pria](screenshots/57_desktop_profil.png) · [Detail wajah wanita](screenshots/58_desktop_detail.png)

Gunakan `F8` untuk berpindah antara detail penuh dan grafis ringan. Mode ringan mengurangi jarak bayangan dan menonaktifkan dua efek bayangan layar. Pengaturan kembali ke detail penuh saat game dibuka lagi.

Untuk membuat paket uji lokal setelah build, jalankan `python tools/package_playtest.py`. Ekstrak `dist/Info-Loker-Windows-debug.zip` dan jalankan `info_loker.exe` bersama folder `assets`. Build ini untuk pengujian lokal. Paket tidak menyertakan data penyimpanan pemain.

## Cara Main Sekarang (Windows)

```powershell
.\run-game.ps1
```

Launcher memeriksa perubahan kode dengan Cargo. Untuk membangun tanpa membuka jendela, jalankan `.\run-game.ps1 -BuildOnly`.

Atau jalankan langsung binary hasil build: `apps/info_loker/target/debug/info_loker.exe`.

### Shift pertama

1. **Cek tugas di kiri atas.** Roda Takdir menentukan pekerjaan dan titik awal. Kamu sudah punya pekerjaan. Ikuti panah kuning atau buka peta dengan `M`. Gunakan WASD untuk bergerak dan tahan Shift untuk lari.
2. **Tuntaskan target pekerjaanmu.** Di Kopdus, dekati kendaraan bertanda kuning dan tekan `E` untuk melayani tiga kendaraan. Pengunjung yang parkir sendiri dihitung saat kamu membantu mereka keluar. Untuk angkot, layani tiga halte. Untuk ambulans, jemput satu pasien dan antar ke Klinik Harapan. Untuk pekerjaan tambang, selesaikan satu inspeksi.
3. **Tutup hari.** Setelah target selesai, ikuti rute ke Kos Putra. Uang parkir masuk saat dibayar pelanggan. Tekan `Y` untuk lanjut menjaga Kopdus sebelum pukul 22.00 dan tekan lagi untuk selesai. Berhenti dan turun dengan `F` jika berkendara. Tekan `E` di depan kos untuk tidur dan membaca rekap hari itu. Tekan `H` untuk membuka panduan.

[Panduan](screenshots/17_panduan.png) · [Rute](screenshots/11_map.png) · [Akhir shift](screenshots/18_pulang.png)

Bila ingin pindah pekerjaan, buka papan loker dengan `E`. Pilih brosur, hubungi perekrut dengan `C`, periksa lokasi dengan `I`, laporkan penipuan dengan `Q`, atau lamar dengan Enter.

### Kabar Dini

Setelah menyelesaikan satu shift dan tidur di kos, kamu mendapat kabar dari Bu Sari. Bila ada kejadian lain yang sudah jatuh tempo, kejadian itu muncul lebih dahulu. Pilih satu dari dua cara membantu Dini.

* **Periksa lowongan.** Buka papan dengan `E`, pilih brosur, lalu tekan `I`. Ulangi pada brosur berbeda. Setiap pemeriksaan baru memakan waktu 20 menit. Setelah shift, rute kuning mengarah ke papan selama bukti masih kurang.
* **Cari kenalan.** Selesaikan shift, turun dari kendaraan, lalu tekan `T`. Datangi warga yang ditandai dan tekan `E` untuk membantu.

Setelah tugas cerita selesai, tidur di kos untuk membaca kabar berikutnya. Pilihan terakhir menentukan imbalan. Kemajuan cerita tersimpan di slot karier.

### Setelah shift utama

Kamu boleh langsung pulang. Untuk menambah penghasilan, turun dari kendaraan dan tekan `T` sebelum pukul 23.45. Ikuti panah ke lokasi berwarna biru di peta. Tekan `E` di dekat petugas untuk menyelesaikan bantuan. Waktu maju 15 menit dan saldo bertambah Rp12.000. Tekan `T` lagi untuk kembali ke tujuan utama.

| Distrik | Lokasi | Bantuan |
|---|---|---|
| Pasar Mangga Muda | Lapak Buah di timur Kopdus | Susun peti buah |
| Simpang Kemakmuran | Loket Bus di belakang ruko barat daya | Rekap tiket bus |
| Gang Sempit Harapan | Pos Ronda di gang utara kos | Catat jadwal ronda |
| Arteri Medika Jaya | Apotek Jaga di utara pangkalan | Hitung stok perban |

Pembayaran berlaku satu kali per hari di seluruh distrik, termasuk ketika berpindah distrik atau memuat simpanan. Satu kota ini memakai koridor utama yang sama. Bangunan tambahan, gang, dan tugas masing-masing distrik mengikuti kebutuhan permainan.

### Pekerjaan dan kegiatan

- **Tukang Parkir KOPDUS** bertugas memandu empat motor dan dua mobil yang datang bergantian. Perhatikan waktu tunggu dan label masuk atau keluar. Ada yang membayar di muka, saat keluar, atau memberi tip. Setelah melayani tiga kendaraan, kamu bebas lanjut menjaga parkir, membantu warga atau pulang. Ketika kamu meninggalkan area setelah target tercapai, pengunjung bisa parkir sendiri tanpa memberi denda.
- **Sopir angkot** naik dengan `F` di dekat angkot biru. Berhenti di kotak kuning menghadap arah panah. Penumpang berjalan ke pintu dan ongkos masuk sesudah ia naik. Setoran untuk tiga halte Rp25.000. Isi BBM di pangkalan dengan `E` seharga Rp15.000.
- **Sopir ambulans** naik di Klinik Harapan dengan `F`. Tekan `G` untuk sirene. Berhenti di titik jemput, tunggu pasien naik dari belakang, lalu antar kembali ke klinik untuk memperoleh Rp50.000. Panggilan selanjutnya tersedia esok hari.
- **Tambang**: setelah promosi atau rekomendasi kerja tambang, tekan `[E]` di **Kantor Tambang** untuk inspeksi (+Rp 60.000, 2,5 jam). Mulai paling lambat pukul 20.30.
- **Warung Bu Sari**: `[E]` makan nasi bungkus (`-Rp 10.000`, +Sehat +Waras +Relasi).
- **HP (`[Tab]`)**: frame smartphone vertikal **SakuWarga** adaptif kondisi keuangan (**Sultan/Aman** emas-zamrud baterai 100%, **Normal**, **Kritis/Utang** layar retak + baterai 12% merah + peringatan DanaKilat) dengan 4 tab (`Status`, `Chat` gaya gelembung pesan, `Pinjol`, `Toko`).
- **Pulang**: kembali ke **Kos Putra** (`[E]`) untuk tidur (upah proporsional kerja nyata; tidak kerja = Rp 0 upah). Rekap memisahkan upah, pendapatan tunai, komplain, setoran, dan biaya hidup.

| Tombol | Fungsi |
|---|---|
| `V` / `C` / `Enter` di menu | Ganti slot (1–3) / lanjutkan / mulai baru. Tekan Enter lagi untuk menimpa slot terisi, Esc untuk batal. |
| `F5` | Simpan manual saat berjalan atau mengemudi |
| `WASD` / Panah | Jalan third-person atau mengemudi angkot/ambulans di Kota Gemah Ripah |
| `Shift` | Lari cepat (bonus +15% bila beli Sepatu Kerja) |
| Gerak `Mouse` / `Scroll` | Lihat bebas / zoom kamera |
| `E` | Interaksi (Papan Info Loker, Motor Parkir, Warung Bu Sari, BBM, Klinik, Tambang, Kos Putra) |
| `J` / `N` / `Spasi` | Klakson saat menyetir atau di dekat motor / nyalakan lampu siang saat menyetir / rem kendaraan |
| `W` + `R` | Maju dengan bantuan setir di koridor kerja, termasuk putar balik. Lepas R untuk mengemudi manual. Tekan Spasi untuk berhenti di kotak. |
| `F` / `G` | Naik/turun **Angkot** & **Ambulans** / Toggle **Sirene** ambulans |
| `1`–`4` / `C` / `I` / `Q` / `R` / `Enter` | Di Papan Info Loker: pilih brosur, chat perekrut, cek lokasi, lapor scam, ganti brosur (2×/hari), lamar kerja |
| `Tab` (`1`–`4`) | HP In-Game (`Status`, `Ngobrol`, `DanaKilat`, `Toko`) |
| `M` / `H` / `B` / `K` / `Esc` | Peta Distrik Ilustrasi / Panduan / Buku Nasib / Kredit & Lisensi / Menu **Jeda (Pause)** saat bermain |

### Latihan angkot Jakarta

Buka peta dengan `M`, lalu tekan `J`. Latihan ini menjeda karier. Ikuti lajur kiri di ruas Fatmawati–TB Simatupang sepanjang sekitar 393 m. Tekan `W` untuk melaju, `A/D` untuk menyesuaikan posisi dalam lajur dan Spasi untuk mengerem. Berhenti satu detik di dalam kotak kuning pada tiga halte. Gunakan `S` untuk mundur bila terlewat. Tekan `R` untuk mengulang atau Esc untuk kembali ke peta.

[Lihat latihan](screenshots/19_jakarta.png). Sumbu jalan dan tapak gedung memakai data [© OpenStreetMap contributors, ODbL 1.0](https://www.openstreetmap.org/copyright). Lebar jalur, elevasi, fasad, halte, vegetasi dan lalu lintas disesuaikan untuk permainan. Di luar latihan, tahan `R` saat maju untuk mengikuti lajur koridor kerja.

### Distrik dan kendaraan

Kota Gemah Ripah memadukan pusat misi fiktif dengan 103 tapak bangunan dan 21 segmen jalan dari paket Maluku yang telah dianonimkan dan disederhanakan. Ada jalan penghubung serta rumah tambahan yang ditata untuk permainan. Bentuk fasad dan kendaraan merupakan desain orisinal. Sebagian tapak berada di latar, di luar batas jelajah. Data turunan di [neighbourhood.rs](apps/info_loker/src/neighbourhood.rs) bersumber dari [© OpenStreetMap contributors, ODbL 1.0](https://www.openstreetmap.org/copyright).

Motor matik, listrik, bebek klasik dan cruiser hadir di KOPDUS bersama dua mobil keluarga. Bebek modern diparkir di halaman kos. Pengendara datang dari jalur kiri, berbelok ke halaman, dan menunggu aba-aba. Setelah parkir, pelanggan turun lalu berjalan melewati pintu geser Kopdus. Mereka kembali ke kendaraan masing-masing, mundur bergiliran dan bergabung lagi dengan arus lalu lintas. Pedagang bakso dan gorengan menempati tepi halaman. Di deretan ruko ada toko sembako, apotek, bengkel, rumah makan dan laundry. Kendaraan yang bisa dikemudikan pemain adalah angkot dan ambulans. Lampu depan kendaraan aktif menyala otomatis saat gelap. Motor listrik memakai efek suara berbeda dan tidak mengeluarkan asap.

[Suasana dekat kos](screenshots/02_playing_hero.png) · [KOPDUS siang](screenshots/03_parkir.png) · [KOPDUS malam](screenshots/13_parkir_malam.png)

[Belok ke parkiran](screenshots/14_kedatangan.png) · [Turun kendaraan](screenshots/15_pelanggan.png) · [Masuk Kopdus](screenshots/16_pintu.png) · [Wajah karakter](screenshots/12_faces.png)

Aset siap pakai ada di `apps/info_loker/assets/models/kota/`. Blender dan Python hanya diperlukan bila ingin membuat ulang aset. [Cara produksi dan pemeriksaan model](tools/art/README.md).

### Penyimpanan dan pemeriksaan game

Tiga slot tersimpan di `%LOCALAPPDATA%\InfoLoker\saves\`. **Buku Nasib** dibagi antar-slot. Game menyimpan progres saat transaksi, investigasi, pergantian hari, kembali ke menu dan menutup jendela permainan secara normal. Simpan dengan `F5` sebelum menghentikan proses secara paksa.

Save lama `slot_0.json` dan `world_0.json` dibaca sebagai slot 1. Setelah penyimpanan berikutnya, satu file per slot menyimpan karakter dan dunia bersama, termasuk BBM, kendaraan, barang, empat pesan terakhir, status investigasi, dan event yang belum dijawab. Informasi yang tidak pernah dicatat oleh versi lama memakai nilai awal. Kendaraan berhenti saat dimuat. Antrean parkir, lalu lintas, dan animasi NPC dimulai ulang saat memuat slot. Jumlah kendaraan yang sudah diparkir dan pendapatan tetap tersimpan.

Papan menampilkan empat posisi berbeda jika tersedia. Chat dan cek lokasi mengungkap petunjuk pada brosur yang diperiksa. Membuka kembali papan kosong tidak menambah jatah brosur. Upah ambulans memerlukan pengantaran pasien. Pekerjaan interaktif kini melatih keterampilan pendukung untuk promosi.

Workspace desktop terpisah dari simulasi inti. Jalankan keduanya dari root proyek.

```powershell
cargo test --locked --workspace
cargo test --locked --manifest-path apps/info_loker/Cargo.toml
cargo run --locked --release -p balance-sim
```

Untuk uji render, set `INFO_LOKER_DEBUG` ke `langit`, `langit_senja`, `langit_malam`, `cerita`, `bike_rider`, `creator_full`, `creator_shorts`, `creator_sweater`, `bonus_pasar`, `bonus_simpang`, `bonus_gang`, `bonus_arteri`, `menu`, `playing`, `board_chat`, `parkir`, `parkir_angry`, `parkir_malam`, `kedatangan`, `pelanggan`, `pintu`, `angkot`, `map_angkot`, `angkot_turn`, `ambulans`, `phone_broke`, `phone_sultan`, `pause`, `map`, `help`, `pulang`, `jakarta` atau `faces` dan `INFO_LOKER_CAPTURE` ke lokasi PNG sebelum membuka game. Set `INFO_LOKER_SHOW_FPS=1` bila ingin menampilkan angka FPS di HUD. Game menyimpan satu frame lalu keluar. Mode debug tidak menulis save atau Buku Nasib. Hapus kedua variabel dari sesi terminal untuk bermain normal.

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
| 10 | [Realisme Overworld desktop](docs/10-Realisme-Overworld.md) | Urutan tahap 7.1, perbandingan render, hasil pengukuran dan catatan revisi | Pemilik produk, dev, artis, QA |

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
