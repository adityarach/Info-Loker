# 07 — Playbook Pengembangan oleh AI

**Produk**: INFO LOKER · **Versi**: 0.2 (draft) · **Tanggal**: 24 Des 2026

Keputusan Anda: seluruh pembangunan engine/game — desain UI, backend, integrasi, dan lainnya — **ditulis oleh AI** (Gemini). Anda berperan sebagai **product owner, art director, dan penguji**. Dokumen ini mengatur cara kerja agar hasilnya tidak berantakan.

---

## 1. Pembagian Peran

| Dikerjakan AI | Harus dikerjakan/diputuskan Anda (AI tidak bisa) |
|---------------|--------------------------------------------------|
| Menulis kode Rust (core, game, UI, tools, backend), tes, CI | **Akun & identitas**: akun developer Google Play, Apple, Steam; verifikasi identitas/pajak; akun merchant/payment & jaringan iklan |
| Menulis & memvalidasi konten data (event, loker, dialog) | **Menandatangani** keystore/sertifikat rilis, menyimpan rahasia (jangan diberikan ke AI/chat) |
| Menyusun pipeline peta, simulator keseimbangan | **Uji di perangkat fisik** (≥ 3–5 HP Android, 1 iPhone bila ada), laporan rasa main |
| Menghasilkan dokumen, ADR, changelog | **Selera visual/audio**: persetujuan gaya, musik, humor |
| Menulis draf teks toko, kebijakan privasi (draf) | **Keputusan hukum final**, konsultasi penasihat hukum & sensitivity reader |
| Menjalankan build/test/benchmark yang bisa diotomasi | Pembayaran/lisensi aset & musisi; komunikasi komunitas |

## 2. Prinsip Kerja

1. **Spec-first**: tiap fitur dikerjakan dari requirement PRD (ID FR/NFR) + acceptance criteria. Tidak ada fitur tanpa ID.
2. **Kecil & terverifikasi**: unit kerja ≤ ±300 baris perubahan atau ≤ 1 hari; selalu berakhir dengan `cargo fmt`, `cargo clippy`, `cargo test` hijau.
3. **Test-first untuk logika** (`il_core`, pipeline peta): tulis tes dahulu/berdampingan; tes properti & *golden file* untuk pipeline.
4. **Tidak ada API karangan**: sebelum memakai API Bevy/crate, buka docs.rs versi terkunci atau contoh resmi; kutip sumbernya di komentar PR/commit bila baru. Bevy sering berubah → sumber utama kebenaran adalah kompiler + dokumentasi versi itu, **bukan ingatan model**.
5. **Satu sumber kebenaran**: dokumen `docs/` + `content/`; jika kode menyimpang, perbarui dokumen/ADR.
6. **Jujur tentang verifikasi**: AI wajib melaporkan apa yang dijalankan dan hasilnya; "sudah selesai" hanya setelah build/tes benar-benar dijalankan (aturan `verify-before-done`).
7. **Rahasia tidak masuk repo/chat**: `.env`, kunci iklan, kunci payment, keystore — lewat variabel lingkungan/secret manager; `.gitignore` ketat.
8. **Memori proyek**: keputusan penting disimpan (Engram/Obsidian/`docs/decisions`), tanpa menyimpan rahasia.

## 3. Alur Kerja per Tiket

```mermaid
flowchart LR
    A[Pilih tiket dari backlog - ID FR/NFR] --> B[AI membaca spec dan kode terkait]
    B --> C[Rencana singkat: file, tes, risiko]
    C --> D[Tulis tes]
    D --> E[Implementasi]
    E --> F[fmt, clippy, test, content-lint]
    F -->|gagal| E
    F -->|lulus| G[Benchmark/uji manual bila relevan]
    G --> H[Ringkasan perubahan + bukti verifikasi]
    H --> I[Review Anda: demo/playtest singkat]
    I -->|terima| J[Commit, push, update dokumen/ADR]
    I -->|revisi| C
```

## 4. Ritme

| Frekuensi | Kegiatan |
|-----------|----------|
| Harian | AI mengerjakan 1–3 tiket kecil; laporan singkat |
| Mingguan | Anda memainkan build terbaru ±30–60 mnt; keputusan prioritas; tinjau peta/visual |
| Tiap 2 minggu | Sprint review + retrospeksi; perbarui backlog & risiko |
| Tiap gate | Laporan gate (G0, G1, ...) dengan data, bukan perasaan |

## 5. Pagar Pengaman Kualitas (Guardrails)

| Risiko pengembangan oleh AI | Pagar pengaman |
|-----------------------------|----------------|
| Halusinasi API Bevy (versi berganti) | Kunci versi; cek docs.rs; kompilasi tiap langkah; `docs/bevy-version-notes.md` |
| Kode bertambah tak terkendali | Batas ukuran PR; `clippy -D warnings`; peninjauan struktur tiap minggu |
| Regresi diam-diam | CI wajib; golden test peta; simulator keseimbangan sebagai tes regresi desain |
| Lisensi tercampur (aset/kode) | `docs/asset-ledger.md` + `cargo deny`/audit lisensi **[verifikasi alat]** |
| Keamanan: kunci bocor, validasi IAP di klien | Pemindai rahasia di CI; validasi pembelian di server; tinjauan keamanan sebelum rilis |
| Konten satir melewati batas | Pemeriksa konten (dokumen 08) di CI + tinjau manual sebelum rilis |
| Konteks terlalu besar | Kerja per crate; dokumen ringkas; gunakan indeks kode & memori (lihat aturan workspace) |
| Ketergantungan pada satu model | Semua keputusan tertulis di repo; AI mana pun bisa melanjutkan dari `docs/` |

## 6. Template Prompt Tiket (untuk Anda atau agen)

```
Tiket: FR-0xx <judul>
Konteks: docs/02-PRD.md §5.x, docs/03-Blueprint.md §y, crate: il_core
Tujuan: <hasil yang terlihat>
Acceptance: <salin dari PRD>
Batasan: Bevy <versi>, tanpa dependensi baru kecuali disetujui; tanpa unwrap produksi
Bukti yang diminta: output fmt/clippy/test, ringkasan perubahan, screenshot/rekaman bila visual
Di luar lingkup: <apa yang tidak boleh disentuh>
```

## 7. Definisi "Selesai" (khusus AI)

- Semua acceptance criteria terkait terpenuhi **dan diuji** (tes otomatis atau langkah manual tertulis).
- `fmt`/`clippy`/`test` hijau; tidak ada peringatan baru.
- Tidak ada rahasia atau path pribadi di repo; aset baru tercatat di ledger.
- Dokumen/ADR/CHANGELOG diperbarui.
- Perubahan di-*commit* dan *push* ke GitHub (sesuai kebiasaan Anda) — **setelah repo dibuat dan Anda setuju remote-nya**.

## 8. Titik Keputusan yang Selalu Minta Persetujuan Anda

1. Menambah dependensi besar / mengganti engine/versi Bevy.
2. Mengubah arah desain (jalur karier, monetisasi, tone).
3. Apa pun yang menyentuh uang, akun, kunci, hukum, atau privasi pemain.
4. Pindah fase (lolos/tidaknya gate).
5. Mengubah cakupan peta (pack baru, transformasi, nama).

## 9. Prasyarat Lingkungan Anda

- Windows dengan toolchain Rust (rustup), target `wasm32-unknown-unknown`; untuk Android: SDK/NDK; iOS memerlukan Mac (**tanpa Mac, iOS tidak dapat dibangun/dirilis**).
- GPU/driver mutakhir untuk uji desktop; beberapa HP Android sebagai perangkat uji.
- Ruang disk besar untuk ekstrak OSM & cache build (puluhan GB) [Asumsi].
- Akun GitHub untuk repo (keputusan remote ada di Anda).
