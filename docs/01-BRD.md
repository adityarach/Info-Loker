# 01 — Business Requirements Document (BRD)

**Produk**: INFO LOKER · **Versi**: 0.1 (draft) · **Tanggal**: 24 Des 2026

> Konvensi: **[Fakta]** = bersumber dari referensi yang disebut · **[Asumsi]** = perkiraan perencanaan, belum divalidasi · **[Target]** = angka yang kita tetapkan sendiri.

---

## 1. Ringkasan Eksekutif

INFO LOKER adalah game simulasi karier 3D third-person yang sangat kental budaya Indonesia. Pemain memulai dari pekerjaan paling bawah (mis. tukang parkir) lalu memilih jalur karier bercabang — supir angkot, supir ambulans, operator tambang, mandor, hingga bos tambang — dengan risiko nyata: bangkrut, PHK, terlilit pinjol, tertipu loker palsu, atau tersangkut hukum. Ketidakpastian hasil ("jadi apa aku nanti?") adalah pendorong replay.

Rilis bertahap: **Web (demo + rilis penuh) → Desktop → Mobile**.

## 2. Latar Belakang & Peluang Pasar

| Indikator | Nilai | Status | Sumber |
|-----------|-------|--------|--------|
| Jumlah pemain game Indonesia | ±125–175 juta (tergantung definisi) | [Fakta, rentang antar lembaga] | ringkasan pencarian: digitalinasia.com, statsindo.com |
| Pangsa mobile | ±94–95% gamer bergantung pada mobile | [Fakta] | statsindo.com |
| Pendapatan pasar game | ±US$1,9–2,6 miliar/tahun (model Newzoo/Xsolla); pertumbuhan ±8–9% YoY | [Fakta, rentang] | digitalinasia.com, statsindo.com |
| ARPU | Rendah dibanding negara tetangga | [Fakta] | digitalinasia.com (mengutip Niko Partners/Newzoo) |
| Pangsa developer lokal | ±3–5% | [Fakta, perlu verifikasi] | ringkasan pencarian |

> **Catatan verifikasi**: angka di atas berasal dari ringkasan hasil pencarian web, bukan dari laporan Newzoo/Niko Partners asli. Sebelum dipakai di materi investor, beli/unduh laporan primernya.

**Implikasi bagi strategi**
- Pasar sangat **mobile-heavy** → mobile adalah target pendapatan jangka panjang meski dirilis terakhir. Web-first tetap masuk akal karena biaya distribusi nol & cocok untuk validasi cepat.
- ARPU rendah + dominasi F2P kompetitif → game premium naratif butuh **harga terjangkau**, atau model gratis-iklan *rewarded* di mobile.
- Pangsa developer lokal kecil → ada ruang untuk konten **lokal otentik** yang tidak bisa ditiru studio asing.
- **Bukti permintaan konten lokal**: *Bus Simulator Indonesia* (Maleo) menunjukkan simulasi berbalut budaya Indonesia bisa sangat populer di mobile [Fakta umum; angka unduhan belum diverifikasi di dokumen ini]. Judul indie lokal seperti *Coffee Talk* (Toge Productions) dan *A Space for the Unbound* (Mojiken) menunjukkan jalur premium naratif dari Indonesia punya penonton global.

**Celah pasar**: belum ada *career/life sim* 3D yang menjadikan **dunia kerja informal & formal Indonesia** (parkir, angkot, ojol, pelabuhan, tambang, honorer-PNS, pinjol) sebagai inti permainan dengan humor getir yang relatable.

## 3. Tujuan Bisnis (SMART)

| ID | Tujuan | Ukuran [Target] | Tenggat (sejak mulai produksi) |
|----|--------|-----------------|--------------------------------|
| BO-1 | Validasi konsep lewat demo web | ≥ 5.000 sesi demo, D1 retention ≥ 25%, ≥ 30% pemain menyelesaikan 1 run | Bulan 6 |
| BO-2 | Membangun komunitas awal | ≥ 3.000 wishlist/follower gabungan (Steam + itch + sosmed) sebelum rilis desktop | Bulan 9 |
| BO-3 | Rilis premium web+desktop | Rilis penuh v1.0; rating ulasan ≥ 80% positif | Bulan 11 |
| BO-4 | Ekspansi mobile | Rilis Android (lalu iOS bila model terbukti); rating toko ≥ 4,2 | Bulan 14 |
| BO-5 | Balik modal produksi | Lihat §9 (rumus *break-even*) | Bulan 18–24 |
| BO-6 | Menjadi referensi game budaya Indonesia | Liputan media/komunitas gim lokal ≥ 5 artikel; ikut ≥ 1 event (mis. Indonesia Game Developer Exchange / pameran lokal) | Bulan 12 |

## 4. Ruang Lingkup Bisnis

**Dalam lingkup**
- Game single-player offline-first, 3D third-person, bahasa Indonesia (Inggris kemudian).
- 3 platform bertahap: web (PWA), desktop (Windows prioritas; macOS/Linux menyusul), mobile (Android lalu iOS).
- Konten: dunia fiksi, ±10 jalur karier (bertahap), puluhan ending, musik & audio orisinal bernuansa Nusantara.
- Cloud save & statistik ending global (opsional, fase akhir).

**Di luar lingkup (v1.0)**
- Multiplayer/PvP, ekonomi antarpemain.
- Gacha, loot box, simulasi judi (nyata maupun virtual).
- Penggunaan merek, tokoh, partai, atau perusahaan nyata.
- Konsol (Switch/PlayStation/Xbox) — dievaluasi pasca-v1.0.

## 5. Pemangku Kepentingan

| Peran | Kepentingan |
|-------|-------------|
| Pemilik produk / kreator | Visi, keputusan akhir, pembiayaan |
| Tim pengembang (programmer, artis, audio, writer) | Eksekusi |
| Konsultan budaya per daerah (sensitivity reader) | Otentisitas & keamanan SARA |
| Komunitas pemain & streamer lokal | Playtest, promosi organik |
| Platform (Steam, itch.io, Google Play, App Store) | Kepatuhan kebijakan, distribusi |
| Regulator (Komdigi — klasifikasi gim/IGRS, PSE) | Kepatuhan hukum |

## 6. Segmen & Persona

| Persona | Profil | Kebutuhan | Platform utama |
|---------|--------|-----------|----------------|
| **Raka (22), fresh graduate** | Sedang cari kerja, scroll grup "Info Loker" tiap hari | Humor relatable, "coba-coba hidup lain" | Mobile, web |
| **Bu Dewi (35), pekerja kantoran** | Nostalgia pekerjaan masa muda, suka sim santai | Cerita, pilihan moral, sesi pendek | Mobile, desktop |
| **Bimo (28), gamer PC/streamer** | Suka game pilihan-konsekuensi (mis. Papers, Please) | Replayability, ending tersembunyi, konten stream-able | Desktop |
| **Diaspora/gamer global** | Penasaran budaya Indonesia | Lokalisasi Inggris, kesan otentik | Desktop, web |

## 7. Proposisi Nilai & Diferensiasi

1. **Satu-satunya game "jalur karier Indonesia"** dengan cabang tak terduga (supir ambulans → bos tambang).
2. **Papan Info Loker + loker palsu** = hook unik, edukatif (literasi digital: waspada penipuan lowongan).
3. **Konsekuensi nyata, bukan menang terus**: ending buruk sama menariknya dengan ending sukses → konten viral/stream-able.
4. **Audio-visual otentik**: musik daerah orisinal (dangdut koplo, gamelan, keroncong, sape, dsb.), suasana pasar/terminal/pelabuhan.
5. **Web-first**: bisa dicoba tanpa instal → friksi rendah, cocok untuk pasar dengan penyimpanan perangkat terbatas.

## 8. Model Bisnis & Monetisasi

| Platform | Model | Harga/Skema [Asumsi] | Catatan |
|----------|-------|----------------------|---------|
| Web | Demo gratis (Bab 1) → beli penuh / kode aktivasi | Rp 49.000–79.000 sekali beli | Pembayaran lokal (QRIS/e-wallet/VA) via payment gateway lokal seperti Midtrans atau Xendit — *pilihan, belum dievaluasi* |
| Desktop | Premium, Steam/itch.io | Rp 59.000–99.000 (Steam regional pricing) | Achievements & cloud save |
| Mobile | **TERKUNCI**: gratis + iklan *rewarded* opsional (tanpa popup/interstitial) + pembelian item (kosmetik, kemudahan non-pay-to-win) | IAP Rp 9.000–59.000 [Asumsi] | Detail item & titik iklan ditetapkan di gate G3 |
| Pasca-rilis | DLC jalur karier baru ("Paket Jalur Politik", "Paket Hiburan") | Rp 19.000–39.000 | Roadmap live-ops |

**Prinsip etis monetisasi**: tidak ada gacha, loot box, *pay-to-win*, ataupun mekanik judi — konsisten dengan tema game yang justru menyindir pinjol & investasi bodong.

## 9. Biaya & Pembiayaan (Kasar, [Asumsi])

Kategori biaya dan *driver*-nya — angka rupiah harus dikunci setelah ukuran tim pasti (pertanyaan terbuka #1):

| Kategori | Driver | Catatan |
|----------|--------|---------|
| Tim inti | gaji/honor × bulan (±14 bulan) | Komponen terbesar |
| Aset 3D & animasi | jumlah lokasi, karakter (NPC modular), kendaraan | Bisa dipangkas dengan kit modular + aset berlisensi/AI-assisted yang diperiksa lisensinya |
| Musik & SFX | ±25 lagu orisinal + SFX ambient | Gunakan musisi daerah; **jangan** pakai lagu eksisting (hak cipta/royalti) |
| Konsultan budaya | ±8–10 sesi *sensitivity read* | Murah dibanding risiko kontroversi |
| Lisensi & akun | Steam (biaya pendaftaran per judul), Google Play, Apple Developer (tahunan), domain/hosting | Cek tarif terbaru di tiap platform |
| Pemasaran | trailer, kit media, kirim kunci ke streamer lokal, event | ±10–15% total biaya [Asumsi] |
| Legal & kepatuhan | IGRS, PSE, kebijakan privasi, cek merek dagang judul | |
| Kontingensi | | **15–20%** |

**Rumus break-even**: `unit_terjual = total_biaya / (harga_rata2 × porsi_bersih)`. Porsi bersih (setelah komisi platform & pajak) [Asumsi] ±55–65%. Contoh ilustrasi: bila total biaya Rp 600 juta dan harga rata-rata Rp 65.000 dengan porsi bersih 60% → ±15.400 unit. *Angka contoh saja, bukan prediksi.*

## 10. Risiko Bisnis

| ID | Risiko | Prob. | Dampak | Mitigasi |
|----|--------|-------|--------|----------|
| BR-1 | ARPU rendah → penjualan premium sulit | Tinggi | Tinggi | Harga terjangkau; demo gratis; opsi mobile F2P-etis; regional pricing |
| BR-2 | Kontroversi SARA / dianggap menghina profesi/daerah | Sedang | Tinggi | Dunia fiksi, *sensitivity reader*, pedoman konten (Blueprint §I), humor menyasar **situasi/sistem**, bukan kelompok |
| BR-3 | Scope creep (banyak jalur karier × minigame) | Tinggi | Tinggi | Vertical slice dulu; *signature minigame* 1 per pekerjaan + aksi bersama; gate per fase |
| BR-4 | Performa 3D di web/mobile kurang | Sedang | Tinggi | Spike teknis Fase 0; anggaran performa; opsi turun ke 2.5D |
| BR-5 | Pelanggaran hak cipta (musik/aset/merek) | Sedang | Tinggi | Aset orisinal/berlisensi jelas; parodi merek orisinal; arsip lisensi |
| BR-6 | Kegagalan klasifikasi/regulasi (IGRS/PSE) | Rendah–Sedang | Tinggi | Ajukan sejak beta; konten sesuai rating 13+/15+ |
| BR-7 | Pasar tidak melihat nilai (hook lemah) | Sedang | Tinggi | Playtest demo web dini; ukur KPI BO-1 sebagai gate |
| BR-8 | Ketergantungan 1–2 orang kunci | Sedang | Sedang | Dokumentasi (dokumen ini), *data-driven content* agar writer tak bergantung dev |
| BR-9 | Kepatuhan lisensi data OSM (ODbL) & klaim "basis data turunan" | Rendah–Sedang | Tinggi | Atribusi wajib, kirim mesh ter-bake bukan vektor terbuka, ledger data, konsultasi hukum (dokumen 05 & 08) |
| BR-10 | Satir sangat berani + peta berbasis lokasi nyata → risiko pencemaran nama/dikenali | Sedang | Tinggi | Kolase & transformasi, nama & entitas 100% fiktif, batas merah (dokumen 08 §4), tinjauan hukum |
| BR-11 | Seluruh kode ditulis AI tanpa tim manusia → kualitas, keamanan, lisensi | Sedang | Tinggi | Playbook (dokumen 07): spec-first, tes wajib, CI, tinjauan keamanan, ledger lisensi |
| BR-12 | Stack Rust/Bevy belum 1.0, API berubah; jembatan iklan/IAP mobile mahal | Sedang | Tinggi | Spike G0 (dokumen 09), pintu keluar ke TS + Babylon.js / fallback WebView |

## 11. Regulasi & Kepatuhan (Indonesia)

| Area | Ketentuan | Tindakan | Status verifikasi |
|------|-----------|----------|-------------------|
| Klasifikasi gim (IGRS) | Klasifikasi usia gim di Indonesia dikelola Kemkomdigi via sistem IGRS. Hasil pencarian menyebut klasifikasi kini **wajib** menyusul Perpres No. 19/2024 tentang percepatan industri gim nasional dan peraturan turunannya | Daftarkan gim, rancang konten agar rating 13+/15+ | **Nomor & pasal peraturan perlu dicek langsung** di komdigi.go.id / igrs — hasil pencarian saling berbeda soal nomor permen |
| Penyelenggara Sistem Elektronik (PSE) | Penerbit yang mendistribusikan produk digital di Indonesia umumnya wajib terdaftar PSE privat | Daftar bila menerbitkan sendiri (web store) | Perlu konfirmasi legal |
| Pelindungan data pribadi | UU No. 27/2022 (UU PDP) bila mengumpulkan data (akun, analytics, cloud save) | Kebijakan privasi, minimisasi data, persetujuan eksplisit | Nomor UU sesuai pengetahuan umum; konfirmasi ke konsultan hukum |
| Hak cipta | UU No. 28/2014 tentang Hak Cipta | Musik/ilustrasi orisinal atau lisensi tertulis; hindari sampling lagu populer | Konfirmasi ke konsultan hukum |
| Konten sensitif | SARA, rokok/narkoba, judi, kekerasan | Pedoman konten (Blueprint §I): tanpa rokok eksplisit, tanpa judi, kekerasan non-grafis | — |
| Kebijakan platform | Steam, Google Play, App Store (termasuk aturan IAP, iklan, konten anak) | Review kebijakan di Fase 5/6 | — |

> Dokumen ini **bukan nasihat hukum**. Konsultasikan ke penasihat hukum sebelum rilis komersial.

## 12. Kriteria Sukses Bisnis per Gate

| Gate | Pertanyaan | Lolos jika |
|------|-----------|-----------|
| G0 (akhir Fase 0) | Teknis & visual layak? | Prototipe 3D ≥ 30 FPS di Android menengah (browser) & ≥ 60 FPS desktop; gaya visual disetujui |
| G1 (akhir Vertical Slice) | Hook-nya seru? | 20 playtester: ≥ 60% bilang "mau main lagi"; rata-rata ≥ 1 run penuh |
| G2 (Beta web) | Ada minat nyata? | BO-1 tercapai |
| G3 (sebelum mobile) | Model mobile mana? | Data konversi demo → beli, retensi, kebiasaan sesi |
| G4 (pasca-v1.0) | Lanjut live-ops? | Ulasan ≥ 80% positif & penjualan mendekati break-even |

## 13. Asumsi & Ketergantungan

- A1–A6 (lihat [README](../README.md)).
- Ketergantungan: ketersediaan musisi daerah, konsultan budaya, keputusan harga setelah riset kompetitor harga di Steam/Play Store.
- **Belum ada data** tentang anggaran & ukuran tim yang sebenarnya, serta riset kuantitatif minat pemain — keduanya harus dikumpulkan (survei kecil ±100 responden di komunitas gim/media sosial disarankan sebelum Fase 2).
