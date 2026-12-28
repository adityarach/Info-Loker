"""Generate crisp Indonesian landmark, Dishub Halte, and City Gateway signboard textures."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2] / "apps" / "info_loker" / "assets"
TEX = ROOT / "textures"
FONT_BOLD = str(ROOT / "fonts" / "Poppins-Bold.ttf")
FONT_REG = str(ROOT / "fonts" / "Poppins-Regular.ttf")


def fnt(bold: bool, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(FONT_BOLD if bold else FONT_REG, size)


def draw_centered(draw: ImageDraw.ImageDraw, cx: float, cy: float, text: str, font, fill):
    bb = draw.textbbox((0, 0), text, font=font)
    w = bb[2] - bb[0]
    h = bb[3] - bb[1]
    draw.text((cx - w / 2 - bb[0], cy - h / 2 - bb[1]), text, font=font, fill=fill)


def make_banner(
    filename: str,
    bg: tuple[int, int, int],
    accent: tuple[int, int, int],
    border: tuple[int, int, int],
    title: str,
    subtitle: str,
    title_col=(255, 255, 255),
    sub_col=(246, 232, 186),
    w: int = 1024,
    h: int = 256,
    title_sz: int = 58,
    sub_sz: int = 28,
):
    img = Image.new("RGB", (w, h), bg)
    d = ImageDraw.Draw(img)
    # Top & bottom trim bars
    d.rectangle([0, 0, w, 18], fill=accent)
    d.rectangle([0, h - 18, w, h], fill=accent)
    d.rectangle([14, 14, w - 15, h - 15], outline=border, width=5)
    # Subtle Indonesian diamond corner ornaments
    for cx, cy in [(46, 46), (w - 46, 46), (46, h - 46), (w - 46, h - 46)]:
        pts = [(cx, cy - 12), (cx + 12, cy), (cx, cy + 12), (cx - 12, cy)]
        d.polygon(pts, fill=border)
    draw_centered(d, w / 2, h * 0.42, title, fnt(True, title_sz), title_col)
    draw_centered(d, w / 2, h * 0.74, subtitle, fnt(False, sub_sz), sub_col)
    img.save(TEX / filename)


def make_spbu_totem():
    w, h = 384, 768
    img = Image.new("RGB", (w, h), (210, 28, 36))
    d = ImageDraw.Draw(img)
    d.rectangle([10, 10, w - 11, h - 11], outline=(245, 245, 242), width=6)
    # White header band
    d.rectangle([20, 24, w - 20, 168], fill=(248, 248, 245))
    d.rectangle([20, 148, w - 20, 168], fill=(26, 98, 184))
    draw_centered(d, w / 2, 72, "SPBU 34.101", fnt(True, 44), (206, 24, 34))
    draw_centered(d, w / 2, 120, "GEMAH RIPAH · PASTI PAS", fnt(True, 20), (36, 42, 52))
    # Price rows (LED digital look)
    rows = [
        ("PERTALIT", "Rp 10.000", (34, 168, 86)),
        ("PERTAMAK", "Rp 12.950", (28, 104, 198)),
        ("SOLAR BIO", "Rp 6.800", (222, 152, 22)),
    ]
    y = 205
    for name, price, badge in rows:
        d.rounded_rectangle([26, y, w - 26, y + 126], radius=14, fill=(24, 28, 32), outline=(235, 235, 230), width=3)
        d.rounded_rectangle([38, y + 14, w - 38, y + 54], radius=8, fill=badge)
        draw_centered(d, w / 2, y + 34, name, fnt(True, 24), (255, 255, 255))
        draw_centered(d, w / 2, y + 90, price, fnt(True, 38), (255, 214, 72))
        y += 148
    # Footer amenities
    d.rounded_rectangle([26, y + 12, w - 26, h - 28], radius=12, fill=(248, 248, 244))
    draw_centered(d, w / 2, y + 48, "BUKA 24 JAM", fnt(True, 26), (196, 26, 36))
    draw_centered(d, w / 2, y + 84, "MUSHOLA · TOILET · ANGIN", fnt(False, 19), (42, 48, 56))
    img.save(TEX / "sign_spbu_totem.png")


def main():
    make_banner(
        "sign_gerbang_kota.png",
        bg=(16, 76, 54),
        accent=(212, 166, 42),
        border=(244, 212, 114),
        title="SELAMAT DATANG  ·  KOTA GEMAH RIPAH",
        subtitle="LEMBAH PRIANGAN  ·  JALUR UTAMA HARAPAN JAYA",
        w=1536,
        h=256,
        title_sz=54,
        sub_sz=28,
    )
    make_banner(
        "sign_spbu_canopy.png",
        bg=(214, 26, 34),
        accent=(246, 246, 244),
        border=(255, 255, 255),
        title="SPBU 34.101  ·  GEMAH RIPAH",
        subtitle="PASTI PAS!  ·  PERTALIT · PERTAMAK · SOLAR  ·  BUKA 24 JAM",
        title_col=(255, 255, 255),
        sub_col=(255, 236, 174),
        w=1536,
        h=256,
        title_sz=62,
        sub_sz=28,
    )
    make_spbu_totem()
    make_banner(
        "sign_masjid.png",
        bg=(14, 88, 60),
        accent=(218, 174, 48),
        border=(242, 206, 98),
        title="MASJID AGUNG AL-IKHLAS",
        subtitle="KOTA GEMAH RIPAH  ·  SHOLAT BERJAMAAH & KAJIAN WARGA",
        title_col=(255, 252, 236),
        sub_col=(244, 218, 128),
        title_sz=54,
        sub_sz=24,
    )
    make_banner(
        "sign_smk.png",
        bg=(22, 56, 116),
        accent=(238, 242, 248),
        border=(252, 212, 68),
        title="SMK NEGERI 1 GEMAH RIPAH",
        subtitle="JL. RAYA KEMAKMURAN NO. 72  ·  TERAKREDITASI A",
        title_col=(255, 255, 255),
        sub_col=(228, 238, 255),
        title_sz=50,
        sub_sz=25,
    )
    make_banner(
        "sign_terminal.png",
        bg=(24, 52, 92),
        accent=(242, 192, 26),
        border=(248, 204, 44),
        title="TERMINAL BAYANGAN BARAT",
        subtitle="DISHUB TRAYEK 04: PASAR · SPBU · MASJID · SMK · KELURAHAN",
        title_col=(255, 214, 52),
        sub_col=(244, 248, 255),
        title_sz=50,
        sub_sz=23,
    )
    make_banner(
        "sign_kelurahan.png",
        bg=(118, 28, 34),
        accent=(226, 184, 62),
        border=(246, 224, 148),
        title="KANTOR KELURAHAN GEMAH RIPAH",
        subtitle="KECAMATAN HARAPAN  ·  PELAYANAN TERPADU WARGA",
        title_col=(255, 250, 238),
        sub_col=(246, 224, 152),
        title_sz=46,
        sub_sz=24,
    )
    make_banner(
        "sign_halte_dishub.png",
        bg=(18, 76, 156),
        accent=(246, 202, 32),
        border=(255, 255, 255),
        title="HALTE ANGKOT",
        subtitle="TRAYEK 04 · GEMAH RIPAH",
        w=512,
        h=192,
        title_sz=48,
        sub_sz=22,
    )
    print("Generated 8 Indonesian landmark & gateway textures in", TEX)


if __name__ == "__main__":
    main()
