"""Generate studio mugshot height-chart backdrop texture for GTA 5-style Character Creator."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "apps/info_loker/assets/textures/dukcapil_wall.png"
FONT_BOLD = ROOT / "apps/info_loker/assets/fonts/Poppins-Bold.ttf"
FONT_REG = ROOT / "apps/info_loker/assets/fonts/Poppins-Regular.ttf"


def main():
    w, h = 1024, 1024
    # Subtle off-white concrete plaster studio backdrop (neutral so skin/hair tones read accurately!)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    nx = (x - w * 0.5) / (w * 0.5)
    ny = (y - h * 0.44) / (h * 0.5)
    vig = np.clip(1.0 - 0.24 * (nx * nx + ny * ny * 0.85), 0.72, 1.0)
    rng = np.random.default_rng(77)
    plaster = rng.normal(0.0, 2.6, (h, w)).astype(np.float32)
    # Soft vertical concrete panel seams
    seam = np.zeros((h, w), dtype=np.float32)
    for sx in (180, 512, 844):
        seam -= 6.0 * np.exp(-((x - sx) / 1.8) ** 2)
    base = np.zeros((h, w, 3), dtype=np.float32)
    base[:, :, 0] = (206.0 + plaster + seam) * vig
    base[:, :, 1] = (208.0 + plaster + seam) * vig
    base[:, :, 2] = (205.0 + plaster + seam) * vig
    img = Image.fromarray(np.uint8(np.clip(base, 0, 255)))
    draw = ImageDraw.Draw(img)

    f_hdr = ImageFont.truetype(str(FONT_BOLD), 30)
    f_sub = ImageFont.truetype(str(FONT_REG), 18)
    f_num = ImageFont.truetype(str(FONT_BOLD), 26)
    f_sm = ImageFont.truetype(str(FONT_REG), 15)

    # Top ID strip (subtle Indonesian civic vibe — 100% fictional city name!)
    draw.rectangle([0, 0, w, 92], fill=(28, 42, 46))
    draw.rectangle([0, 92, w, 96], fill=(224, 178, 56))
    draw.text((w // 2, 34), "DUKCAPIL  ·  KOTA GEMAH RIPAH", fill=(242, 240, 232), font=f_hdr, anchor="mm")
    draw.text((w // 2, 68), "PENDAFTARAN KARTU WARGA BARU  ·  STUDIO FOTO", fill=(198, 212, 206), font=f_sm, anchor="mm")

    # Height chart lines matching world wall span 2.4 m tall (floor y=0.0 at bottom px=h, top y=2.40 m at top px=0)
    # Every 10 cm from 120 cm to 200 cm, minor ticks every 5 cm
    px_per_m = h / 2.40
    for cm in range(120, 205, 5):
        ym = cm / 100.0
        py = int(round(h - ym * px_per_m))
        if cm % 10 == 0:
            draw.line([(90, py), (w - 90, py)], fill=(120, 128, 128), width=3)
            label = f"{cm} cm"
            draw.text((130, py - 18), label, fill=(72, 82, 86), font=f_num, anchor="lm")
            draw.text((w - 130, py - 18), label, fill=(72, 82, 86), font=f_num, anchor="rm")
        else:
            draw.line([(160, py), (w - 160, py)], fill=(164, 170, 168), width=1)

    # Bottom subtle baseboard & registration line
    draw.rectangle([0, h - 42, w, h], fill=(56, 62, 64))
    draw.text((w // 2, h - 21), "FORMAT IDENTITAS RESMI  ·  NO. SERI KGR-01", fill=(184, 194, 192), font=f_sub, anchor="mm")

    OUT.parent.mkdir(parents=True, exist_ok=True)
    img.save(OUT, format="PNG")
    print(f"Wrote {OUT} ({OUT.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
