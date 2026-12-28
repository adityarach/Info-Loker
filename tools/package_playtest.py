"""Bundle only the local Windows playtest build, game data and player notes."""
import argparse
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps/info_loker"
NOTES = """INFO LOKER   |   Uji main desktop Windows
Ekstrak seluruh isi ZIP ke satu folder. Buka info_loker.exe.
Tunggu hingga persiapan grafis selesai. File save tersimpan di profil Windows.

WASD untuk berjalan, Shift untuk lari. Gerakkan mouse untuk melihat sekitar.
Ikuti penanda kuning ke tempat kerja. Tekan E untuk berinteraksi.
H membuka panduan. M membuka peta. F5 menyimpan permainan.
U membuka Ruang Gaya dari menu, saat jeda atau di dekat kos.
F8 beralih antara detail penuh dan grafis ringan.
F10 membuka Jelajah Indonesia. Pilih titik lalu Enter untuk turun ke 3D.
G memasukkan lintang, bujur. M ke atlas, F10 kembali ke permainan.
I berganti antara Geofabrik 3D dan peta standar bila indeks lokal tersedia.
INFO_LOKER_FX mengatur efek F10. Pilih hemat, standar (bawaan), atau tinggi.
Untuk efek lengkap, buka PowerShell di folder ini dan jalankan
$env:INFO_LOKER_FX='tinggi'
.\\info_loker.exe
Letakkan data/indonesia-z17 di samping info_loker.exe untuk membaca indeks.
ZIP tidak menyertakan indeks 9,69 GB. Peta standar tetap bisa dipakai.
Peta standar dan elevasi rinci tambahan memakai OpenFreeMap dan Mapzen.
Set INFO_LOKER_OFFLINE=1 untuk memakai hanya data lokal.
Baca PETA-INDONESIA.md untuk sumber data dan lisensi.

Kredit lengkap tersedia di menu game.
Karakter MPFB2 / MakeHuman dan animasi Quaternius (CC0).
Peta memuat data © OpenStreetMap contributors (ODbL 1.0).
https://www.openstreetmap.org/copyright
Font Poppins, Courier Prime, Cutive Mono dan Patrick Hand (SIL OFL 1.1).
https://openfontlicense.org/
"""


def package(profile):
    exe = APP / "target" / profile / "info_loker.exe"
    if not exe.is_file():
        raise SystemExit(f"Build belum ada di {exe}")
    dest = ROOT / "dist" / f"Info-Loker-Windows-{profile}.zip"
    dest.parent.mkdir(exist_ok=True)
    temp = dest.with_suffix(".tmp")
    with ZipFile(temp, "w", ZIP_DEFLATED, compresslevel=5) as archive:
        archive.write(exe, "info_loker.exe")
        archive.write(ROOT / "docs/Overworld-Indonesia.md", "PETA-INDONESIA.md")
        archive.writestr("BACA-DULU.txt", NOTES.encode("utf-8-sig"))
        for asset in sorted((APP / "assets").rglob("*")):
            if asset.is_file() and asset.suffix.lower() in {".glb",".ttf",".wesl",".png",".mvt",".tsv"}:
                archive.write(asset, asset.relative_to(APP))
    with ZipFile(temp) as archive:
        bad = archive.testzip()
        if bad:
            raise ValueError(f"CRC gagal untuk {bad}")
        for file in ["info_loker.exe","assets/indonesia/atlas.png","assets/indonesia/relief.png",
                     "assets/indonesia/14-13053-8473.mvt","assets/fonts/Poppins-Regular.ttf",
                     "assets/shaders/nusantara.wesl", "assets/shaders/haze.wesl",
                     "assets/models/kota/hero_studio_male.glb",
                     "assets/models/kota/hero_studio_female.glb"]:
            archive.getinfo(file)
    temp.replace(dest)
    print(dest, dest.stat().st_size, "bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", choices=("debug","release"), default="debug")
    package(parser.parse_args().profile)
