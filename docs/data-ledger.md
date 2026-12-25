# Ledger Data Peta & Aset — INFO LOKER

Dokumen wajib sesuai [08-Legal-Compliance-Satire.md](08-Legal-Compliance-Satire.md) §1 & §5.

## Data Peta

| ID | Sumber | Tanggal ekstrak | Hash / Versi | Lisensi | Atribusi wajib | Status |
|----|--------|-----------------|--------------|---------|----------------|--------|
| `p1_demo_gemah` | Sintetis internal (`osm-baker demo-pack`) | 2026-12-25 | seed `20261225` | Internal | Tidak (simulasi demo), manifest tetap menyertakan format atribusi OSM | Aktif (dev/test) |
| `p1_real_ri` | Geofabrik Indonesia (`maluku-latest.osm.pbf`, 25,7 MB) — bbox `[-3.702,128.174,-3.688,128.188]`, rotasi 137° + mirror X | 2026-12-25 | 144 chunk, 3.766 bangunan, 933 segmen jalan, 150 slot, 1.439 tag dibuang, 0 bocor | ODbL 1.0 | `© OpenStreetMap contributors` + ODbL 1.0 + https://www.openstreetmap.org/copyright | **Aktif** (dimuat otomatis oleh `apps/info_loker`) |
| `p1_kota_padat` | OpenStreetMap (ekstrak Geofabrik cadangan) | Belum diunduh | — | ODbL 1.0 | `© OpenStreetMap contributors` + ODbL 1.0 + https://www.openstreetmap.org/copyright | Cadangan |

## Aset Visual / Audio

| ID | Jenis | Pembuat / Sumber | Lisensi | Bukti / Catatan | Dipakai di |
|----|-------|------------------|---------|-----------------|------------|
| `spike_primitives` | Mesh primitif prosedural | Kode internal (`il_spike_bevy`) | Internal | Dibuat dengan primitif bawaan Bevy 0.20.1 | `crates/il_spike_bevy` |
