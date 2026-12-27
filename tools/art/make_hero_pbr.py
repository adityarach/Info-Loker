"""Synthesize GTA5/FiveM-tier CC0 PBR textures for hero_creator_{male,female}.glb.

Reads installed CC0 MPFB2 source textures (young_asian_{male,female}, Aksel_Skin_NRM
high-pass pores with eye/scar zone masked out, brown_eye, curated hair cards) and writes
optimized PBR maps into `target/mpfb/pbr/`:
  - skin_{male,female}_{diff,nrm,rough}.png  (2048x2048)
  - brown_eye_crisp.png                      (1024x1024)
  - hair_<id>_{diff,nrm}.png                 (1024x1024, neutralized luminance + crisp normals)
"""
from pathlib import Path
import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
MPFB = Path(
    r"C:\Users\60293\AppData\Roaming\Blender Foundation\Blender\5.3\extensions\.user\user_default\mpfb\data"
)
OUT = ROOT / "target/mpfb/pbr"


def gauss_blur_np(arr, radius):
    if radius <= 0.1:
        return arr
    im = Image.fromarray(np.clip(arr * 255.0, 0, 255).astype(np.uint8))
    return np.asarray(im.filter(ImageFilter.GaussianBlur(radius=radius)), dtype=np.float32) / 255.0


def height_to_normal(h, strength=2.2):
    """Convert scalar heightfield [0..1] into OpenGL tangent-space RGB normal [0..255]."""
    dy = np.zeros_like(h)
    dx = np.zeros_like(h)
    dx[:, 1:-1] = (h[:, 2:] - h[:, :-2]) * 0.5
    dy[1:-1, :] = (h[2:, :] - h[:-2, :]) * 0.5
    nx = -dx * strength
    ny = dy * strength  # OpenGL +Y up (glTF tangent normal)
    nz = np.ones_like(h)
    inv_len = 1.0 / np.maximum(np.sqrt(nx * nx + ny * ny + nz * nz), 1e-6)
    rgb = np.stack([nx * inv_len * 0.5 + 0.5, ny * inv_len * 0.5 + 0.5, nz * inv_len * 0.5 + 0.5], axis=-1)
    return np.clip(rgb * 255.0, 0, 255).astype(np.uint8)


def multi_octave_pores(h, w, seed=42):
    """Seamless organic skin micro-pore + subtle cell heightfield [0..1]."""
    rng = np.random.default_rng(seed)
    # Fine dermal pores (~200-350px scale) + medium skin grain + faint broad unevenness
    n1 = rng.random((h // 2, w // 2), dtype=np.float32)
    n1 = np.asarray(Image.fromarray((n1 * 255).astype(np.uint8)).resize((w, h), Image.BILINEAR), dtype=np.float32) / 255.0
    n1 = gauss_blur_np(n1, 0.8)
    n2 = rng.random((h // 6, w // 6), dtype=np.float32)
    n2 = np.asarray(Image.fromarray((n2 * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC), dtype=np.float32) / 255.0
    n3 = rng.random((h // 16, w // 16), dtype=np.float32)
    n3 = np.asarray(Image.fromarray((n3 * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC), dtype=np.float32) / 255.0
    # Pore dimples (sharper negative pits than raised bumps)
    pits = np.clip((n1 - 0.58) * 3.0, 0.0, 1.0) ** 1.4
    pores = 0.55 * n2 + 0.30 * n3 - 0.45 * pits
    pores = (pores - pores.min()) / max(pores.max() - pores.min(), 1e-5)
    return pores.astype(np.float32)


def make_face_masks(size=2048):
    """Approximate facial anatomy masks in MakeHuman standard UV coordinates.

    Recall from `face_crops.png`: rotated-90-CCW crop was [0.66..0.97 X, 0.33..0.69 Y],
    meaning in ORIGINAL UV space (u=col/W, v=row/H):
      - Face midline is roughly v = 0.50 (horizontal axis runs vertically in original UV)
      - Forehead sits near u = 0.82..0.92, eyes ~ u = 0.78..0.81, nose ~ u = 0.72..0.77,
        lips ~ u = 0.68..0.715, chin ~ u = 0.64..0.68, ears near v = 0.38 / 0.62!
    Better yet: compute masks in the upright rotated crop (easier to verify!) and rotate back.
    """
    cw, ch = int(size * 0.31), int(size * 0.36)  # ~635 x 737
    # Build upright crop (rotate 90 CCW -> cw x ch transposed to ch x cw!)
    yy, xx = np.mgrid[0:cw, 0:ch].astype(np.float32)
    ux = xx / float(ch)  # 0..1 left-to-right across face
    uy = yy / float(cw)  # 0..1 chin(0) -> eyes(0.55) -> forehead(0.85) -> scalp(1.0)
    # Note: in `face_crops.png`, chin was TOP (uy~0.08) and scalp was BOTTOM (uy~0.92)!
    def ell(cx, cy, rx, ry):
        d = ((ux - cx) / rx) ** 2 + ((uy - cy) / ry) ** 2
        return np.clip(1.0 - d, 0.0, 1.0) ** 1.6

    # Coordinates measured directly from young_asian_male face crop array (midline cx=0.520):
    # eye_L=(0.423,0.424), eye_R=(0.617,0.427), nostril_L=(0.496,0.285), mouth=(0.520,0.176)
    cx = 0.520
    mouth = ell(cx, 0.176, 0.072, 0.044)
    upper_lip = mouth * np.clip((uy - 0.174) / 0.024, 0.0, 1.0)
    lower_lip = mouth * np.clip((0.182 - uy) / 0.024, 0.0, 1.0)
    lip_seam = ell(cx, 0.178, 0.062, 0.008)
    philtrum = ell(cx, 0.236, 0.018, 0.028)
    nostrils = ell(cx - 0.024, 0.285, 0.014, 0.011) + ell(cx + 0.024, 0.285, 0.014, 0.011)
    nose_tip = ell(cx, 0.305, 0.032, 0.030)
    nose_bridge = ell(cx, 0.382, 0.024, 0.080)
    eye_l = ell(0.423, 0.425, 0.050, 0.034)
    eye_r = ell(0.617, 0.425, 0.050, 0.034)
    eyes = np.clip(eye_l + eye_r, 0.0, 1.0)
    lash_l = ell(0.423, 0.415, 0.038, 0.011)
    lash_r = ell(0.617, 0.415, 0.038, 0.011)
    lashline = np.clip(lash_l + lash_r, 0.0, 1.0)
    cheek_l = ell(0.355, 0.318, 0.095, 0.082)
    cheek_r = ell(0.685, 0.318, 0.095, 0.082)
    cheeks = np.clip(cheek_l + cheek_r, 0.0, 1.0)
    forehead = ell(cx, 0.565, 0.18, 0.105)
    chin = ell(cx, 0.090, 0.072, 0.050)
    jaw = ell(cx, 0.145, 0.21, 0.13) * np.clip((0.23 - uy) / 0.11, 0.0, 1.0)

    def place_back(crop_mask):
        full = np.zeros((size, size), dtype=np.float32)
        rot = Image.fromarray(np.clip(crop_mask * 255.0, 0, 255).astype(np.uint8)).rotate(-90, expand=True)
        x0, y0 = int(size * 0.66), int(size * 0.33)
        x1, y1 = int(size * 0.97), int(size * 0.69)
        rot = rot.resize((x1 - x0, y1 - y0), Image.BILINEAR)
        full[y0:y1, x0:x1] = np.asarray(rot, dtype=np.float32) / 255.0
        return full

    return {
        k: place_back(v)
        for k, v in {
            "mouth": mouth,
            "upper_lip": upper_lip,
            "lower_lip": lower_lip,
            "lip_seam": lip_seam,
            "philtrum": philtrum,
            "nostrils": np.clip(nostrils, 0, 1),
            "nose_tip": nose_tip,
            "nose_bridge": nose_bridge,
            "eyes": eyes,
            "lashline": lashline,
            "cheeks": cheeks,
            "forehead": forehead,
            "chin": chin,
            "jaw": jaw,
            "face": ell(0.50, 0.35, 0.30, 0.33),
        }.items()
    }


def build_skin_set(gender, src_diff_path, aksel_nrm_path, size=2048):
    is_male = gender == "male"
    src = Image.open(src_diff_path).convert("RGB").resize((size, size), Image.LANCZOS)
    rgb = np.asarray(src, dtype=np.float32) / 255.0
    masks = make_face_masks(size)

    # 1. Enrich Diffuse (keep neutral enough for creator.rs SKIN_TONES multiply!)
    # Subtle lip richness + soft natural parting (smooth, youthful, zero blotches!)
    lip_col = np.array([0.52, 0.24, 0.23], dtype=np.float32) if is_male else np.array([0.62, 0.25, 0.27], dtype=np.float32)
    lip_w = masks["mouth"][..., None] * (0.28 if is_male else 0.38)
    rgb = rgb * (1.0 - lip_w) + (rgb * 0.58 + lip_col * 0.42) * lip_w
    rgb *= 1.0 - masks["lip_seam"][..., None] * (0.14 if is_male else 0.12)

    # Subtle subsurface blush on cheeks & nose tip (smooth healthy tone)
    blush = np.array([1.05, 0.95, 0.92], dtype=np.float32) if is_male else np.array([1.07, 0.93, 0.92], dtype=np.float32)
    blush_w = (masks["cheeks"] * (0.22 if is_male else 0.28) + masks["nose_tip"] * 0.20)[..., None]
    rgb = rgb * (1.0 - blush_w) + np.clip(rgb * blush, 0.0, 1.0) * blush_w

    # Eye socket depth + FiveM subtle lashline definition + clean nostril rim
    rgb *= 1.0 - masks["eyes"][..., None] * (0.10 if is_male else 0.12)
    rgb *= 1.0 - masks["lashline"][..., None] * (0.24 if is_male else 0.38)
    rgb *= 1.0 - masks["nostrils"][..., None] * 0.14
    rgb *= 1.0 - masks["philtrum"][..., None] * 0.05

    # Lift diffuse slightly & softly smooth noisy blotches/wrinkles outside eyes, nostrils, and lips!
    rgb = np.clip(rgb * 1.05, 0.0, 1.0)
    detail_keep = np.clip(masks["eyes"] + masks["nostrils"] + masks["mouth"] + masks["lashline"], 0.0, 1.0)[..., None]
    smooth_rgb = np.asarray(
        Image.fromarray(np.clip(rgb * 255.0, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(radius=3.5)),
        dtype=np.float32,
    ) / 255.0
    rgb = smooth_rgb * (1.0 - detail_keep) * 0.58 + rgb * (1.0 - (1.0 - detail_keep) * 0.58)

    diff_out = OUT / f"skin_{gender}_diff.png"
    diff_im = Image.fromarray(np.clip(rgb * 255.0, 0, 255).astype(np.uint8)).resize((1024, 1024), Image.LANCZOS)
    diff_im.save(diff_out, optimize=True, compress_level=9)

    # 2. Build Clean Smooth Satin Normal Map (NO wrinkles, NO goosebumps, NO Aksel torso grooves!)
    rng = np.random.default_rng(11 if is_male else 23)
    fine = rng.normal(0.0, 0.012 if is_male else 0.006, (size // 2, size // 2)).astype(np.float32)
    nx = np.asarray(Image.fromarray(np.clip((fine + 0.5) * 255.0, 0, 255).astype(np.uint8)).resize((size, size), Image.BILINEAR), dtype=np.float32) / 255.0 - 0.5
    fine_y = rng.normal(0.0, 0.012 if is_male else 0.006, (size // 2, size // 2)).astype(np.float32)
    ny = np.asarray(Image.fromarray(np.clip((fine_y + 0.5) * 255.0, 0, 255).astype(np.uint8)).resize((size, size), Image.BILINEAR), dtype=np.float32) / 255.0 - 0.5
    nz = np.sqrt(np.maximum(1.0 - nx * nx - ny * ny, 0.25))
    nrm_final = np.clip(np.stack([nx * 0.5 + 0.5, ny * 0.5 + 0.5, nz * 0.5 + 0.5], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    nrm_out = OUT / f"skin_{gender}_nrm.png"
    Image.fromarray(nrm_final).resize((1024, 1024), Image.LANCZOS).save(nrm_out, optimize=True, compress_level=9)

    # 3. Clean Smooth Biological T-Zone Roughness Map (zero blotches!)
    rough = np.full((size, size), 0.58 if is_male else 0.54, dtype=np.float32)
    rough -= masks["forehead"] * 0.16
    rough -= masks["nose_bridge"] * 0.18
    rough -= masks["nose_tip"] * 0.20
    rough -= masks["cheeks"] * 0.11
    rough -= masks["chin"] * 0.12
    rough -= masks["mouth"] * 0.26
    rough = np.clip(rough, 0.26, 0.68)
    # glTF ORM packing: R=AO(1.0), G=Roughness, B=Metallic(0.0)
    orm = np.stack([
        np.full_like(rough, 255, dtype=np.uint8),
        np.clip(rough * 255.0, 0, 255).astype(np.uint8),
        np.zeros_like(rough, dtype=np.uint8),
    ], axis=-1)
    rough_out = OUT / f"skin_{gender}_rough.png"
    Image.fromarray(orm).resize((512, 512), Image.LANCZOS).save(rough_out, optimize=True, compress_level=9)
    print(f"Skin {gender}: {diff_out.name}, {nrm_out.name}, {rough_out.name} (rough range {rough.min():.2f}..{rough.max():.2f})")


def build_crisp_eye():
    src = Image.open(MPFB / "eyes/materials/brown_eye.png").convert("RGB").resize((1024, 1024), Image.LANCZOS)
    arr = np.asarray(src, dtype=np.float32) / 255.0
    # Brighten clean white sclera without clipping iris, boost warm radial iris clarity
    lum = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]
    sclera = np.clip((lum - 0.42) / 0.20, 0.0, 1.0)[..., None]
    arr = arr * (1.0 - sclera) + np.clip(arr * 1.24, 0.0, 0.96) * sclera
    # Deepen rich dark brown iris ring + crisp subtle contrast
    iris = np.clip((0.40 - lum) / 0.28, 0.0, 1.0)[..., None]
    arr = arr * (1.0 - iris * 0.25) + np.clip((arr - 0.14) * 1.22 + 0.12, 0.0, 1.0) * (iris * 0.25)
    im = Image.fromarray(np.clip(arr * 255.0, 0, 255).astype(np.uint8))
    im = im.filter(ImageFilter.UnsharpMask(radius=1.2, percent=95, threshold=2)).resize((512, 512), Image.LANCZOS)
    out = OUT / "brown_eye_crisp.png"
    im.save(out, optimize=True, compress_level=9)
    print(f"Eye: {out.name}")


def build_hair_maps():
    catalog = [
        ("bob01", MPFB / "hair/bob01/bob01_diffuse.png", None, False),
        ("junglebook", MPFB / "hair/sonntag78_junglebook_hair/Hairblackseamless2png.png", None, True),
        ("cult01", MPFB / "hair/culturalibre_hair_01/diffuse_black.png", MPFB / "hair/culturalibre_hair_01/normals.png", False),
        ("short02", MPFB / "hair/short02/short02_diffuse.png", MPFB / "hair/short02/short02_normal.png", False),
        ("cult02", MPFB / "hair/culturalibre_hair_02/male02_diffuse_black.png", None, False),
        ("cult05", MPFB / "hair/culturalibre_hair_05/hair_05.png", None, False),
        ("toigo_bob", MPFB / "hair/toigo_curled_under_bob_with_bangs/BlondHair.png", MPFB / "hair/toigo_curled_under_bob_with_bangs/BakedHairNORMAL.png", False),
        ("ponytail01", MPFB / "hair/ponytail01/ponytail01_diffuse.png", None, False),
        ("short04", MPFB / "hair/short04/short04_diffuse.png", None, False),
        ("blunt_bob", MPFB / "hair/toigo_blunt_bob_with_bangs/BlondHair.png", MPFB / "hair/toigo_blunt_bob_with_bangs/BakedHairNORMAL.png", False),
    ]
    for hid, diff_p, nrm_p, strip_bottom in catalog:
        if not diff_p.exists():
            # Fallback glob for Toigo hair PNGs
            cands = [p for p in diff_p.parent.glob("*.png") if "norm" not in p.name.lower() and "spec" not in p.name.lower()]
            if not cands:
                print(f"  SKIP {hid}: missing {diff_p}")
                continue
            diff_p = cands[0]
        if nrm_p is not None and not nrm_p.exists():
            ncands = [p for p in diff_p.parent.glob("*.png") if "norm" in p.name.lower()]
            nrm_p = ncands[0] if ncands else None

        im = Image.open(diff_p).convert("RGBA").resize((1024, 1024), Image.LANCZOS)
        rgba = np.asarray(im, dtype=np.float32) / 255.0
        rgb = rgba[..., :3]
        alpha = rgba[..., 3]
        if strip_bottom:
            # Remove bottom white seam strip on Hairblackseamless2png.png
            alpha[-16:, :] = 0.0
            bright_strip = (rgb.mean(axis=-1) > 0.72)
            bright_strip[:-40, :] = False
            alpha[bright_strip] = 0.0

        # Neutralize to crisp high-contrast strand grayscale so creator.rs HAIR_COLORS multiply TRUE
        # (fixes reddish tint on bob01, bright washout on o4saken, dull black lock-in!)
        lum = 0.2126 * rgb[..., 0] + 0.7152 * rgb[..., 1] + 0.0722 * rgb[..., 2]
        valid = alpha > 0.25
        if valid.any():
            p10, p92 = np.percentile(lum[valid], [10, 92])
            span = max(p92 - p10, 0.08)
            norm_l = np.clip((lum - p10) / span, 0.0, 1.0)
            # Rich root-to-highlight curve: dark crevices 0.30 -> crisp gleaming strands 0.94!
            strand_v = 0.30 + 0.64 * (norm_l ** 0.85)
        else:
            strand_v = lum

        out_rgba = np.stack([strand_v, strand_v, strand_v, alpha], axis=-1)
        out_diff = OUT / f"hair_{hid}_diff.png"
        Image.fromarray(np.clip(out_rgba * 255.0, 0, 255).astype(np.uint8)).save(out_diff, optimize=True, compress_level=9)

        out_nrm = OUT / f"hair_{hid}_nrm.png"
        if nrm_p is not None and nrm_p.exists():
            nim = Image.open(nrm_p).convert("RGB").resize((512, 512), Image.LANCZOS)
            nim.save(out_nrm, optimize=True, compress_level=9)
            src_tag = "native"
        else:
            # Synthesize crisp anisotropic-feeling hair strand normal from normalized luminance!
            nrm = height_to_normal(strand_v * np.clip(alpha * 2.0, 0.0, 1.0), strength=4.2)
            Image.fromarray(nrm).resize((512, 512), Image.LANCZOS).save(out_nrm, optimize=True, compress_level=9)
            src_tag = "sobel"
        print(f"Hair {hid}: {out_diff.name} + {out_nrm.name} ({src_tag})")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    build_skin_set(
        "male",
        MPFB / "skins/young_asian_male/young_lightskinned_male_diffuse3.png",
        MPFB / "skins/mindfront_aksel_skin/Aksel_Skin_NRM.png",
        size=2048,
    )
    build_skin_set(
        "female",
        MPFB / "skins/young_asian_female/young_lightskinned_female_diffuse3.png",
        MPFB / "skins/mindfront_aksel_skin/Aksel_Skin_NRM.png",
        size=2048,
    )
    build_crisp_eye()
    build_hair_maps()
    print(f"ALL PBR MAPS READY in {OUT}")


if __name__ == "__main__":
    main()
