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
        archive.writestr("BACA-DULU.txt", NOTES.encode("utf-8-sig"))
        for asset in sorted((APP / "assets").rglob("*")):
            if asset.is_file() and asset.suffix.lower() in {".glb",".ttf",".wesl",".png"}:
                archive.write(asset, asset.relative_to(APP))
    with ZipFile(temp) as archive:
        bad = archive.testzip()
        if bad:
            raise ValueError(f"CRC gagal untuk {bad}")
        for file in ["info_loker.exe","assets/fonts/Poppins-Regular.ttf",
                     "assets/models/kota/hero_studio_male.glb",
                     "assets/models/kota/hero_studio_female.glb"]:
            archive.getinfo(file)
    temp.replace(dest)
    print(dest, dest.stat().st_size, "bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", choices=("debug","release"), default="debug")
    package(parser.parse_args().profile)
