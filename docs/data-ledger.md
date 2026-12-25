# Ledger Data Peta & Aset — INFO LOKER

Dokumen wajib sesuai [08-Legal-Compliance-Satire.md](08-Legal-Compliance-Satire.md) §1 & §5.

## Data Peta

| ID | Sumber | Tanggal ekstrak | Hash / Versi | Lisensi | Atribusi wajib | Status |
|----|--------|-----------------|--------------|---------|----------------|--------|
| `p1_demo_gemah` | Sintetis internal (`osm-baker demo-pack`) | 2026-12-25 | seed `20261225` | Internal | Tidak (simulasi demo), manifest tetap menyertakan format atribusi OSM | Aktif (dev/test) |
| `p1_real_ri` | Geofabrik Indonesia (`maluku-latest.osm.pbf`, 25,7 MB) — bbox `[-3.702,128.174,-3.688,128.188]`, rotasi 137° + mirror X | 2026-12-25 | 145 chunk, 3.766 bangunan, 933 segmen jalan, 335 `road_paths`, 42.577 tri, 150 slot, 1.439 tag dibuang, 0 bocor, normal jalan & atap 100% `+Y` | ODbL 1.0 | `© OpenStreetMap contributors` + ODbL 1.0 + https://www.openstreetmap.org/copyright | **Arsip** (branch `archive/v0.6-osm-prototype`) |
| `v07_district` | Distrik terkurasi Kota Gemah Ripah (`apps/info_loker/src/district.rs`) | 2026-12-25 | ~124×124 m area aktif + latar blok kota melingkar, aspal/trotoar kanstin/conblock parkir, `ground_height()` presisi | Internal | Tidak (100% tata letak fiktif) | **Aktif** (v0.7) |
| `p1_kota_padat` | OpenStreetMap (ekstrak Geofabrik cadangan) | Belum diunduh | — | ODbL 1.0 | `© OpenStreetMap contributors` + ODbL 1.0 + https://www.openstreetmap.org/copyright | Cadangan |

## Aset Visual / Audio / Tipografi

| ID | Jenis | Pembuat / Sumber | Lisensi | Bukti / Catatan | Dipakai di |
|----|-------|------------------|---------|-----------------|------------|
| `quaternius_humans_ual1` | 6 karakter manusia beranimasi baked (`.glb`: `man_casual_anim`, `man_casual2_anim`, `man_worker_anim`, `man_suit_anim`, `woman_casual_anim`, `woman_worker_anim`; 10 klip: `Idle`, `IdleTalk`, `Walk`, `Jog`, `Sprint`, `Interact`, `Give`, `Wave`, `Drive`, `Sit`) | [Quaternius](https://quaternius.com) (`modular_men`, `modular_women`, `Universal Animation Library` / `UAL1.glb`) | CC0 1.0 Universal | Retargeted headless via Blender 5.3.0; public domain; tercatat di Kredit | `apps/info_loker/assets/models/chars/` |
| `sculta_kit_v07` | 10 model arsitektur/kendaraan/properti watertight (`.glb`: `kos_mawar`, `ruko_2lt`, `warung_pos`, `papan_loker`, `tiang_listrik`, `motor_matic`, `motor_matic_white`, `motor_matic_teal`, `angkot`, `ambulans`) | Dibuat dengan resep internal menggunakan [Sculta](https://github.com/wrong-nebula/sculta) v0.5.1 (GPL-3.0, **alat build-time eksternal di luar repo**, tidak ditautkan ke binary game) | Internal (output geometri) | Semua mesh lolos cek `WT=ok NM=0 B=0` | `apps/info_loker/assets/models/kit/` |
| `quaternius_nature` | 5 model pohon & semak tropis (`.glb`: `palm_1`, `palm_2`, `tree_1`, `tree_2`, `bush_1`) | [Quaternius](https://quaternius.com) (`nature_pack`) via `trebeljahr/quaternius-showcase` | CC0 1.0 Universal | Public domain; tercatat di Kredit | `apps/info_loker/assets/models/nature/` |
| `quaternius_street` | 3 model properti jalan (`.glb`: `streetlight`, `sign_noparking`, `traffic_light`) | [Quaternius](https://quaternius.com) (`street_pack`) via `trebeljahr/quaternius-showcase` | CC0 1.0 Universal | Public domain; tercatat di Kredit | `apps/info_loker/assets/models/props/` |
| `procedural_pbr_tex` | Tekstur PBR 256×256 (albedo + normal) | Kode internal (`apps/info_loker/src/textures.rs`) | Internal | Aspal, fasad rumah/kos, fasad ruko, dak beton, genteng, tanah, conblock | `apps/info_loker` |
| `signage_textures_v08` | 12 tekstur signage, poster & awning PNG (`papan_loker_face`, `warung_sign`, `kos_sign`, `pasar_sign`, `klinik_sign`, `tambang_sign`, `poster_tiang`, `etalase_gorengan`, `angkot_rear`, `awning_teal`, `awning_red`, `awning_amber`) | Dibuat secara internal via Python Pillow memakai font OFL `Poppins-Bold.ttf` | Internal | Seluruh nama fiktif generik (aman legal) | `apps/info_loker/assets/textures/` |
| `procedural_wav_sfx` | Efek suara WAV PCM 16-bit | Kode internal (`apps/info_loker/src/sfx.rs`) | Internal | Peluit parkir, notif, klik, gaji cair, scam buzzer, promosi | `apps/info_loker` |
| `font_poppins` | Font UI (`Poppins-Regular.ttf`, `Poppins-Bold.ttf`) | Indian Type Foundry via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
| `font_courier_prime` | Font mesin ketik brosur (`CourierPrime-Regular.ttf`) | Quote-Unquote Apps via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
| `font_cutive_mono` | Font fotokopi brosur (`CutiveMono-Regular.ttf`) | Vernon Adams via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
| `font_patrick_hand` | Font catatan spidol (`PatrickHand-Regular.ttf`) | Patrick Wagesreiter via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
