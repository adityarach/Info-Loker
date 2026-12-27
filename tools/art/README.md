# Aset Kota Gemah Ripah

Game membaca GLB dari `apps/info_loker/assets/models/kota/` serta papan loker dan tiang dari kit Sculta di `models/kit/`. Jalankan perintah berikut dari direktori utama proyek. Blender dipakai melalui modul Python `bpy` 5.0.1.

## Ruang Gaya v0.31

Untuk membuat ulang model editor dan pemain, siapkan kedua `hero_creator_*.glb` yang sudah melewati tahap `fit_cast.py` di bawah. Gunakan NumPy, SciPy dan Pillow. Untuk mempertahankan tekstur hasil penyuntingan saat ini cukup jalankan perintah verifikasi saja. Pembuatan ulang memakai tekstur, rambut dan bahan dari ekspor sumber yang tersedia saat dijalankan.

```powershell
python tools/art/wardrobe.py
python tools/art/wardrobe.py --verify
```

Sumber alternatif dapat diberikan dengan `--source DIREKTORI`. Hasil `hero_studio_male.glb` dan `hero_studio_female.glb` terpisah dari ekspor awal. Kedua model menggunakan 11 klip sumber. Target kedipan harus terakhir pada HeroBody. Target bahu dan pinggang juga dipasang pada pakaian. Hair_6 khusus untuk penutup kepala. Saat menambah barang, samakan nama bagian dengan logika visibilitas di `creator.rs` dan pertahankan ID barang lama di `creator/shop.rs` untuk kompatibilitas inventaris.

## Penyempurnaan model desktop

Sesudah membangun ulang semua rig dari ekspor awal dan menjalankan `wardrobe.py`, pakai urutan berikut. Jangan transplantasi ulang dari NPC yang sudah menerima koreksi pijakan. Gerakan dasar NPC dan hero harus berasal dari generasi yang sama.

```powershell
python tools/art/sync_hero_walk.py
python tools/art/separate_fabrics.py
python tools/art/plant_feet.py
python tools/art/finish_cloth.py
python tools/art/wardrobe.py --verify
```

`plant_feet.py --out target/gait` menulis salinan uji. Angka yang dicetak adalah rerata selisih gerak maju titik kontak sepatu terhadap laju acuan per interval 1/24 detik dalam mm, sebelum dan sesudah koreksi. Urutannya jalan, joging, lalu sprint. Ini pengukuran klip pada lintasan lurus. Perubahan arah, transisi klip dan kontak dengan rintangan perlu diuji di game.

`finish_cloth.py` memperhalus tepi atasan dan celana, mempertahankan UV dan membagi bobot tulang untuk titik tambahan. Tahap ini juga membentuk lapisan kerah dan menyesuaikan lengkung alis dengan geometri asli untuk mengurangi kedipan detail kecil. Tiga tahap terakhir membaca tanda di metadata GLB untuk mencegah pengolahan dua kali.

## Karakter MPFB2 v0.30

Game memuat delapan model `npc_*.glb` dan dua model `hero_creator_*.glb`. Model dasar diekspor lewat `build_mpfb_hero.py` dan `build_mpfb_npcs.py` dari Blender dengan MPFB2. Untuk mengulangi tahap akhir, salin ekspor awal dari commit `e7c7cbd` ke `target/mpfb-v029` atau gunakan ekspor Blender baru dengan rig dan nama bagian yang sama. Jalankan dari akar proyek dengan NumPy dan SciPy terpasang.

```powershell
python tools/art/fit_cast.py --source target/mpfb-v029
python tools/art/fit_cast.py --verify
```

Skrip menulis GLB ke folder kota. Setelah mengekspor langsung ke folder kota, jalankan `python tools/art/fit_cast.py` tanpa argumen. Model bertanda `fitted` hanya diperiksa. Jangan memakai model lama yang belum diproses sebagai pengganti langsung karena pengendara memerlukan simpul `HelmetSocket`. Simpul mengikuti tulang kepala hingga helm berpindah ke jok. Kontrol wajah 1–10 dipakai editor dan kanal terakhir mengatur kedipan.

Periksa `faces`, `bike_rider`, `creator_full`, `creator_sweater` dan `creator_shorts` setelah mengubah bentuk dasar. Uji geometri memeriksa bobot, indeks, ketinggian sol dan posisi pergelangan. Uji ini belum mencakup seluruh kemungkinan perpotongan kain saat bergerak.

## Kendaraan, bangunan dan tanaman

```powershell
python tools/art/build_district.py --only mobil_city_silver mobil_city_burgundy kopdus pot helm gerobak_bakso gerobak_gorengan merah_putih
python tools/art/build_district.py --only lapak_buah loket_bus pos_ronda apotek_jaga
python tools/art/shopfronts.py
```

Opsi `--only` membatasi berkas yang diganti. Tanpa opsi ini, skrip mengekspor seluruh model dari resep Blender tersebut. Satu unit sama dengan satu meter. Arah depan kendaraan di Blender adalah +Y dan menjadi −Z dalam GLB. Bangunan menghadap +Z dalam GLB.

Saat mengubah rangka kendaraan, sesuaikan posisi lensa dan knalpot di `effects.rs`, serta posisi sumbu roda dan batas tabrakan di `motion.rs`. Nama simpul `Wheel_` menandai titik putar roda. Simpul `Stand` mengatur standar tengah motor. Kedua mobil memakai jarak sumbu roda 2,64 m. Pintu kanan mobil memakai engsel `DriverDoor`. Pintu geser Kopdus memakai `ShopL` dan `ShopR`. Pertahankan nama ini ketika mengekspor ulang. Skrip papan toko memakai Pillow dan Poppins dari direktori aset.

## Karakter

```powershell
python tools/art/ground_cast.py
python tools/art/ground_cast.py --finish
python tools/art/street_cast.py
python tools/art/tailor.py
python tools/art/ground_cast.py --verify
```

Perintah pertama memproses delapan model dari `models/chars/` ke `target/art-staging/` dengan NumPy dan SciPy. Gunakan hasilnya sebagai bahan kerja di Blender. Sebelum memakai ulang hasil tahap awal, periksa susunan dan urutan klip animasi di Blender sesuai daftar di `anims.rs`. Model dengan wajah, peci dan hijab sudah tersedia dalam paket siap pakai.

Perintah kedua memproses model lokal yang sudah diekspor ke `models/kota/`. Perintah ini melenturkan sendi jari dan mengukur tinggi sol tiap klip untuk menyesuaikan panggul. Model yang sudah memiliki penanda `grounded_cast` dilewati. Pada rig dengan tulang paha terpisah dari panggul, kedua paha mengikuti perpindahan panggul. Klip mengemudi mempertahankan pose kursi. Klip berlari mempertahankan fase melayang di antara pijakan.

Perintah ketiga memakai Pillow, NumPy dan SciPy untuk menghaluskan rahang dan pipi, menggambar fitur wajah pada tekstur kulit, mengatur arah pandang, serta menambahkan pose motor `Ride` di indeks 10. Sumber tahap ini adalah delapan GLB lokal hasil `--finish` sebelum penambahan `Ride`. Untuk menyetel ulang, gunakan `--source` dengan direktori salinan GLB tahap tersebut (tersedia pada commit `5241662`, direktori `apps/info_loker/assets/models/kota/`). GLB dengan penanda `street_cast` dilewati.

Tahap keempat menyatukan titik sudut kulit kepala, membentuk hidung, pipi, dan rahang, serta membuat koordinat tekstur pakaian pada pose awal. Masukan yang telah ditandai `tailored` dilewati. Untuk menghasilkan ulang model v0.24, gunakan `python tools/art/tailor.py --source DIREKTORI` dengan delapan berkas `*_anim.glb` dari `apps/info_loker/assets/models/kota/` pada commit `ce22d62`. Hasilnya ditulis ke direktori model game. Urutan klip dan bobot tulang tangan serta telapak kaki dipertahankan.

Perintah terakhir mengukur ulang delapan GLB tanpa menulis aset. Toleransi kontak pada sampel animasi datar sebesar 1 mm, atau 3 mm untuk posisi duduk. Pengukuran ini tidak mencakup transisi antarklip, permukaan bertingkat atau gerakan kamera.

## Peta

`python tools/art/neighbourhood.py` memerlukan berkas lokal `packs/p1_real_ri/out/chunk*.json`. Hasilnya tersedia di `apps/info_loker/src/neighbourhood.rs`. Jalan penghubung serta lokasi misi berada di `district.rs`. Data peta berasal dari [© OpenStreetMap contributors, ODbL 1.0](https://www.openstreetmap.org/copyright).

Untuk melihat hasil render, ikuti [petunjuk game](../../README.md) dan gunakan mode `playing`, `faces`, `parkir` dan `parkir_malam`. Untuk memeriksa tahapan kunjungan, gunakan `kedatangan` (belok dari jalan), `pelanggan` (membuka pintu mobil dan turun), atau `pintu` (masuk toko). Dua mode terakhir memulai kendaraan uji sesudah aba-aba masuk. Waktu simulasi untuk ketiga gambar dikunci hanya saat perekaman PNG.

### Koridor Jakarta

Jalankan `python tools/art/simatupang.py` dengan bpy 5, NumPy, Pillow dan Shapely 2.1. Skrip membaca [ekstrak OSM](simatupang_osm.json) dalam meter ke timur dan selatan dari 106,7953° BT, 6,29194° LS. Ekstrak dan sumbu rute merupakan data turunan [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright) dengan [lisensi ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).

Untuk memperbarui data, simpan [XML OSM](https://api.openstreetmap.org/api/0.6/map?bbox=106.7934,-6.2938,106.7990,-6.2902) di `target/simatupang.osm` dan tambahkan `--refresh`. Skrip hanya menyimpan koordinat dan kelas fitur yang diperlukan oleh model. Jalankan format Rust setelah pembuatan ulang. Periksa posisi marka, halte dan papan di `jakarta.rs` jika geometri jalan berubah.
