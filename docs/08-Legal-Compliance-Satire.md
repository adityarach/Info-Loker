# 08 — Kepatuhan Hukum, Lisensi Data, & Pedoman Satir Berani

**Produk**: INFO LOKER · **Versi**: 0.2 (draft) · **Tanggal**: 24 Des 2026

> **Bukan nasihat hukum.** Dokumen ini daftar periksa kerja. Hal bertanda **[konfirmasi hukum]** wajib ditinjau penasihat hukum sebelum rilis komersial. Sumber riset: ringkasan pencarian web (osmfoundation.org, openstreetmap.org, komdigi.go.id, dll.), belum diverifikasi ke teks resmi.

---

## 1. Lisensi Data Peta (OpenStreetMap)

| Hal | Aturan kerja | Status |
|-----|--------------|--------|
| Lisensi | OSM = ODbL | Fakta (umum) |
| Status game | Game/aset 3D hasil olahan umumnya masuk kategori **Produced Work**: kode/aset Anda tidak wajib dibuka | **[konfirmasi hukum]** |
| Syarat Produced Work | Atribusi wajib; aset bukan sarana mudah mengekstrak data vektor OSM | **[konfirmasi hukum]** |
| Atribusi | “© OpenStreetMap contributors” + ODbL + tautan https://www.openstreetmap.org/copyright di: layar Kredit/Tentang, halaman toko, situs | Wajib |
| Basis data turunan | Jangan mendistribusikan graf/footprint olahan dalam format terbuka; simpan olahan internal; kirim mesh ter-bake | **[konfirmasi hukum]** terutama untuk graf navigasi di klien |
| Sumber unduhan | Ekstrak (Geofabrik/planet) untuk massal; hindari beban API publik | Praktik baik |
| DEM/elevasi | Lisensi terpisah; catat atribusi per sumber | Cek per sumber |
| Pencatatan | `docs/data-ledger.md`: sumber, tanggal ekstrak, hash, lisensi, atribusi | Wajib |

## 2. Pelindungan Data & Privasi

- Buang tag OSM yang berisi nama orang/bisnis/kontak/alamat (dokumen 05 §5.2) — mengurangi risiko data pribadi dan klaim pihak ketiga.
- Data pemain: minimal (UU PDP No. 27/2022 — **[konfirmasi hukum]**); analytics opt-in; tanpa ID iklan di build anak; kebijakan privasi memuat iklan & pembelian.
- Iklan: hanya *rewarded* atas pilihan pemain; patuhi kebijakan jaringan iklan & toko (tanpa popup/interstitial sesuai keputusan Anda).
- Pembelian dalam game: kosmetik/kemudahan non-pay-to-win; tanpa loot box/gacha; harga jelas dalam Rupiah; fitur *restore purchase*.

## 3. Klasifikasi Usia & Regulasi Indonesia

- Klasifikasi gim (IGRS) dan kewajiban PSE: ringkasan pencarian menyebut klasifikasi kini wajib (merujuk Perpres 19/2024 dan aturan turunan); **nomor peraturan dan prosedur harus dicek di komdigi.go.id** **[konfirmasi hukum]**.
- Tone "sangat berani" kemungkinan menaikkan rating ke **15+**. Rancang daftar isi konten (kekerasan, bahasa kasar, tema dewasa, utang/penipuan) agar jawaban kuesioner jujur.
- Peringatan konten di layar awal: tema satir, penipuan, kekerasan ringan.

## 4. Pedoman Satir Berani (Batas Operasional)

Anda memilih satir **sangat berani**. Berani ≠ sembrono. Aturannya:

### 4.1 Boleh dan didorong
- Menyentil **sistem & situasi**: pungli, birokrasi berbelit, kontrak kerja abu-abu, upah tak layak, "orang dalam", pinjol/rentenir, investasi bodong, loker palsu, izin tambang yang dipermainkan, kerusakan lingkungan, K3 diabaikan, janji politik.
- Menampilkan **korupsi dan penipuan sebagai kejahatan dengan konsekuensi** (ending: tertangkap, jadi buron, hidup dalam ketakutan) — bukan sesuatu yang dihadiahi tanpa harga.
- Tokoh antagonis fiktif yang eksplisit buruk; institusi fiktif ("Dinas Perhubungan Kota Gemah Ripah" boleh sebagai nama **fiktif**, tidak merujuk instansi nyata).
- Humor gelap tentang kemiskinan **dari sudut pandang pelaku yang bermartabat** ("ketawa miris"), bukan menertawakan korban.

### 4.2 Batas merah (tidak boleh)
1. **Tuduhan/penggambaran kejahatan yang dikaitkan dengan orang, perusahaan, partai, atau instansi nyata**, termasuk mirip nama/logo/warna/singkatan.
2. **Replika kawasan nyata yang dikenali + skandal** (mis. satu tambang/pabrik/kantor nyata yang direplikasi persis lalu dikaitkan dengan korupsi) → kolase & transformasi wajib (dokumen 05 §5.3); tidak ada landmark ikonik.
3. **SARA**: penghinaan atau stereotip etnis, agama, ras, antar-golongan; menjadikan ritual/tempat ibadah sebagai bahan lelucon. Tempat ibadah hanya latar netral/hormat.
4. **Mendorong kekerasan, bunuh diri, narkoba, atau perilaku berbahaya**; konten seksual; eksploitasi anak.
5. **Penggunaan lagu/merek/karakter berhak cipta/merek dagang** tanpa lisensi.
6. **Data pribadi nyata** di peta atau dialog.

### 4.3 Proses pemeriksaan
| Titik | Pemeriksaan |
|-------|-------------|
| Penulisan konten | Daftar periksa 6 butir §4.2 pada setiap event/dialog/ending |
| CI | Pemindai nama nyata (dokumen 05 §5.2) + daftar kata terlarang/entitas nyata (`content/blocklist.txt`) |
| Akhir Alpha & Beta | *Sensitivity read* oleh penutur/penduduk budaya yang digambarkan |
| Sebelum rilis | Tinjauan hukum atas konten satir yang paling tajam **[konfirmasi hukum]** |
| Pasca-rilis | Kanal laporan, prosedur *takedown*/koreksi cepat |

> Catatan: Indonesia memiliki regulasi tentang pencemaran nama baik dan konten elektronik (UU ITE dan perubahannya). Pasal dan penafsirannya tidak diuraikan di sini karena belum diverifikasi — **[konfirmasi hukum]**. Strategi paling aman: **semua entitas/tokoh fiktif, lokasi dikolase, tak ada nama nyata**.

## 5. Hak Cipta & Aset

- Musik, SFX, tekstur, model: orisinal atau berlisensi tertulis; AI-generatif hanya jika ketentuan lisensi/penggunaan komersial jelas dan terdokumentasi **[konfirmasi hukum]**.
- `docs/asset-ledger.md` (kolom: id, jenis, sumber/pembuat, lisensi, tautan bukti, atribusi, tanggal, dipakai di).
- Tidak ada sampling/cover lagu populer; instrumen & genre daerah boleh, komposisi baru.
- Font: lisensi komersial & embed (cek tiap font).
- Perangkat lunak: cek lisensi crate (MIT/Apache umumnya aman; GPL/AGPL perlu perhatian) via audit lisensi **[verifikasi alat]**.

## 6. Daftar Periksa Pra-Rilis

- [ ] Atribusi OSM terpampang (Kredit/Tentang + halaman toko)
- [ ] Pemindai nama nyata lulus pada seluruh artefak
- [ ] Ledger aset & data lengkap
- [ ] Kebijakan privasi & S&K (draf AI, ditinjau hukum)
- [ ] Klasifikasi IGRS selesai; kuesioner toko konsisten
- [ ] PSE (bila menerbitkan sendiri) diurus
- [ ] Mekanik iklan sesuai kebijakan (rewarded, opsional)
- [ ] IAP: restore purchase, validasi server, tanpa loot box
- [ ] Sensitivity read & tinjauan hukum konten satir
- [ ] Peringatan konten tampil di awal
