# Ledger Data Peta & Aset — INFO LOKER

Dokumen wajib sesuai [08-Legal-Compliance-Satire.md](08-Legal-Compliance-Satire.md) §1 & §5.

## Data Peta

| ID | Sumber | Tanggal ekstrak | Hash / Versi | Lisensi | Atribusi wajib | Status |
|----|--------|-----------------|--------------|---------|----------------|--------|
| `p1_demo_gemah` | Sintetis internal (`osm-baker demo-pack`) | 2026-12-25 | seed `20261225` | Internal | Tidak (simulasi demo), manifest tetap menyertakan format atribusi OSM | Aktif (dev/test) |
| `p1_real_ri` | Geofabrik Indonesia (`maluku-latest.osm.pbf`, 25,7 MB) — bbox `[-3.702,128.174,-3.688,128.188]`, rotasi 137° + mirror X | 2026-12-25 | 145 chunk, 3.766 bangunan, 933 segmen jalan, 335 `road_paths`, 42.577 tri, 150 slot, 1.439 tag dibuang, 0 bocor | ODbL 1.0 | `© OpenStreetMap contributors` + ODbL 1.0 + https://www.openstreetmap.org/copyright | **Aktif** (dimuat otomatis oleh `apps/info_loker`) |
| `p1_kota_padat` | OpenStreetMap (ekstrak Geofabrik cadangan) | Belum diunduh | — | ODbL 1.0 | `© OpenStreetMap contributors` + ODbL 1.0 + https://www.openstreetmap.org/copyright | Cadangan |

## Aset Visual / Audio / Tipografi

| ID | Jenis | Pembuat / Sumber | Lisensi | Bukti / Catatan | Dipakai di |
|----|-------|------------------|---------|-----------------|------------|
| `spike_primitives` | Mesh primitif prosedural | Kode internal (`il_spike_bevy`) | Internal | Dibuat dengan primitif bawaan Bevy 0.20.1 | `crates/il_spike_bevy` |
| `procedural_pbr_tex` | Tekstur PBR 256×256 (albedo + normal) | Kode internal (`apps/info_loker/src/textures.rs`) | Internal | Aspal tropis, fasad ruko, genteng terakota, tanah, conblock | `apps/info_loker` |
| `procedural_wav_sfx` | Efek suara WAV PCM 16-bit | Kode internal (`apps/info_loker/src/sfx.rs`) | Internal | Peluit parkir, notif, klik, gaji cair, scam buzzer, promosi | `apps/info_loker` |
| `cesium_man_glb` | Model 3D karakter beranimasi (`CesiumMan.glb`, 427,8 KB) | © 2017 Cesium via `KhronosGroup/glTF-Sample-Assets` | CC BY 4.0 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/models/CesiumMan.glb` |
| `font_poppins` | Font UI (`Poppins-Regular.ttf`, `Poppins-Bold.ttf`) | Indian Type Foundry via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
| `font_courier_prime` | Font mesin ketik brosur (`CourierPrime-Regular.ttf`) | Quote-Unquote Apps via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
| `font_cutive_mono` | Font fotokopi brosur (`CutiveMono-Regular.ttf`) | Vernon Adams via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
| `font_patrick_hand` | Font catatan spidol (`PatrickHand-Regular.ttf`) | Patrick Wagesreiter via Google Fonts | SIL OFL 1.1 | Atribusi ditampilkan di layar **Kredit & Lisensi** | `apps/info_loker/assets/fonts/` |
