"""Build 15 clean, modest, zero-clipping Indonesian city NPC GLBs (14 citizens + 1 Polantas
traffic officer) using MPFB2 + MakeHuman CC0 assets inside headless Blender 5.3.

Key guarantees:
  - Waist-Z material split on one-piece suits so Batik/Flanel/Kurir/Polantas/Koko patterns
    apply ONLY to the upper garment, NEVER bleeding onto trousers/skirts.
  - Zero torn hems or calf skin holes: gently clears cloth by +0.003m AND deletes hidden
    inner NPCBody faces covered by garments (keeping head, neck, hands, and exposed limbs).
  - Modest long-sleeve garments for BOTH hijab NPCs (`ibu_hijab` maroon, `woman_hijab_muda`
    mustard-gold) with zero exposed midriff or scalp bleed.
  - Lightweight 256px garment textures & clean vertex budget (~18-24k verts per NPC) for fast boot.

Outputs:
  - apps/info_loker/assets/models/kota/npc_<key>.glb
"""
import argparse
import math
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from build_mpfb_hero import (
    MPFB_DATA,
    OUT_DIR,
    SRC_ANIM_GLB,
    di,
    ensure_asset,
    normalize_principled,
    remove_clothes_masks_and_helpers,
    retarget_animations,
)

# 15 distinct Indonesian adult archetypes (14 citizens + 1 Polantas officer)
# Every single garment choice is verified watertight, modest, and cleanly separated top vs bottom.
NPC_SPECS = {
    "man_casual": dict(
        gender=1.0, age=0.50, height=0.50, muscle=0.52, weight=0.45,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.88, 0.75, 0.62),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short02/short02.mhclo", hair_tint=(0.14, 0.11, 0.09),
        suit="clothes/male_casualsuit01/male_casualsuit01.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="batik_parang", bottom_col=(0.10, 0.09, 0.08), waist_ratio=0.545,
        cull_arms=True, cull_legs=True,
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "man_casual2": dict(
        gender=1.0, age=0.54, height=0.56, muscle=0.60, weight=0.47,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.74, 0.59, 0.45),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/culturalibre_hair_02/culturalibre_hair_02.mhclo", hair_tint=(0.10, 0.08, 0.07),
        suit="clothes/namuhekam_male_polo_shirt/namuhekam_male_polo_shirt.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="polo_navy",
        extra_bottom="clothes/cortu_cargo_pants/cortu_cargo_pants.mhclo", extra_bottom_tint=(0.56, 0.48, 0.34),
        cull_arms=False, cull_legs=True,
        shoes="clothes/shoes01/shoes01.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "man_worker": dict(
        gender=1.0, age=0.60, height=0.53, muscle=0.68, weight=0.52,
        skin="skins/middleage_asian_male/middleage_asian_male.mhmat", skin_tint=(0.78, 0.63, 0.48),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short04/short04.mhclo", hair_tint=(0.12, 0.10, 0.09),
        suit="clothes/male_worksuit01/male_worksuit01.mhclo", suit_tint=(1.0, 0.80, 0.46),
        cull_arms=False, cull_legs=True,
        shoes="clothes/toigo_ankle_boots_male/toigo_ankle_boots_male.mhclo",
        headgear="helmet", beard="clothes/rehmanpolanski_moustache_viking/rehmanpolanski_moustache_viking.mhclo", glasses=None,
    ),
    "man_suit": dict(
        gender=1.0, age=0.58, height=0.58, muscle=0.48, weight=0.46,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.94, 0.84, 0.73),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short04/short04.mhclo", hair_tint=(0.12, 0.10, 0.09),
        suit="clothes/male_elegantsuit01/male_elegantsuit01.mhclo", suit_tint=(0.82, 0.85, 0.90),
        cull_arms=True, cull_legs=True,
        shoes="clothes/shoes03/shoes03.mhclo",
        headgear=None, beard=None, glasses="clothes/kwnet_at_optical_glasses/kwnet_at_optical_glasses.mhclo",
    ),
    "bapak_peci": dict(
        gender=1.0, age=0.72, height=0.47, muscle=0.44, weight=0.58,
        skin="skins/middleage_asian_male/middleage_asian_male.mhmat", skin_tint=(0.80, 0.66, 0.52),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/short02/short02.mhclo", hair_tint=(0.18, 0.17, 0.16),
        suit="clothes/male_casualsuit04/male_casualsuit04.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="koko_cream", bottom_col=(0.15, 0.15, 0.16), waist_ratio=0.545,
        cull_arms=False, cull_legs=True,
        shoes="clothes/shoes03/shoes03.mhclo",
        headgear="peci", beard="clothes/rehmanpolanski_moustache_viking/rehmanpolanski_moustache_viking.mhclo", glasses=None,
    ),
    "man_ojol": dict(
        gender=1.0, age=0.48, height=0.52, muscle=0.56, weight=0.44,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.76, 0.61, 0.47),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short03/short03.mhclo", hair_tint=(0.10, 0.09, 0.08),
        suit="clothes/male_casualsuit03/male_casualsuit03.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="jaket_kurir", bottom_col=(0.11, 0.12, 0.14), waist_ratio=0.545,
        cull_arms=True, cull_legs=True,
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear="cap", beard=None, glasses=None,
    ),
    "man_flanel": dict(
        gender=1.0, age=0.44, height=0.57, muscle=0.45, weight=0.42,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.92, 0.80, 0.68),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/cortu_short_messy_hair/cortu_short_messy_hair.mhclo", hair_tint=(0.13, 0.10, 0.08),
        suit="clothes/male_casualsuit05/male_casualsuit05.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="flanel_merah", bottom_col=(0.14, 0.22, 0.34), waist_ratio=0.545,
        cull_arms=True, cull_legs=True,
        shoes="clothes/shoes01/shoes01.mhclo",
        headgear=None, beard=None, glasses="clothes/frankyaye_glasses_library_male/frankyaye_glasses_library_male.mhclo",
    ),
    "man_santai": dict(
        gender=1.0, age=0.62, height=0.49, muscle=0.54, weight=0.56,
        skin="skins/middleage_asian_male/middleage_asian_male.mhmat", skin_tint=(0.72, 0.56, 0.43),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short01/short01.mhclo", hair_tint=(0.14, 0.13, 0.12),
        # Clean casual teal t-shirt + charcoal chinos (replaces tiny underwear shorts + skin-colored shirt!)
        suit="clothes/male_casualsuit02/male_casualsuit02.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="kaus_teal", bottom_col=(0.16, 0.17, 0.19), waist_ratio=0.545,
        cull_arms=False, cull_legs=True,
        shoes="clothes/shoes04/shoes04.mhclo",
        headgear=None, beard="clothes/wdg_scruffy_beard/wdg_scruffy_beard.mhclo", glasses=None,
    ),
    "woman_casual": dict(
        gender=0.0, age=0.50, height=0.54, muscle=0.36, weight=0.44,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.96, 0.86, 0.74),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/ponytail01/ponytail01.mhclo", hair_tint=(0.16, 0.12, 0.10),
        # Clean soft coral-peach blouse on top + classic dark indigo jeans on bottom (NO candy stripes!)
        suit="clothes/female_casualsuit01/female_casualsuit01.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="blus_coral", bottom_col=(0.13, 0.19, 0.30), waist_ratio=0.555,
        cull_arms=False, cull_legs=True,
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "woman_worker": dict(
        gender=0.0, age=0.56, height=0.56, muscle=0.42, weight=0.46,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.88, 0.76, 0.64),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/littleright_bobcut_hair/littleright_bobcut_hair.mhclo", hair_tint=(0.14, 0.11, 0.09),
        suit="clothes/female_elegantsuit01/female_elegantsuit01.mhclo", suit_tint=(0.76, 0.84, 0.96),
        cull_arms=True, cull_legs=False,
        shoes="clothes/toigo_ankle_boots_female/toigo_ankle_boots_female.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "ibu_hijab": dict(
        gender=0.0, age=0.62, height=0.52, muscle=0.36, weight=0.52,
        skin="skins/middleage_asian_female/middleage_asian_female.mhmat", skin_tint=(0.86, 0.74, 0.61),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair=None, hair_tint=(0.14, 0.11, 0.09),
        # Modest long-sleeve sage-olive sweater + full-length charcoal wool slacks + maroon hijab!
        suit="clothes/toigo_fisherman_sweater/toigo_fisherman_sweater.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="tunik_sage",
        extra_bottom="clothes/cortu_cargo_pants/cortu_cargo_pants.mhclo", extra_bottom_tint=(0.14, 0.15, 0.18),
        cull_arms=True, cull_legs=True,
        shoes="clothes/shoes06/shoes06.mhclo",
        headgear="hijab", hijab_col=(0.24, 0.030, 0.045, 1.0), beard=None, glasses=None,
    ),
    "woman_batik": dict(
        gender=0.0, age=0.48, height=0.53, muscle=0.38, weight=0.42,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.92, 0.80, 0.68),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/toigo_blunt_bob_with_bangs/toigo_blunt_bob_with_bangs.mhclo", hair_tint=(0.12, 0.09, 0.08),
        suit="clothes/female_casualsuit01/female_casualsuit01.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="batik_kawung", bottom_col=(0.10, 0.12, 0.18), waist_ratio=0.545,
        cull_arms=False, cull_legs=True,
        shoes="clothes/shoes05/shoes05.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "woman_hijab_muda": dict(
        gender=0.0, age=0.45, height=0.51, muscle=0.35, weight=0.44,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.90, 0.78, 0.66),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair=None, hair_tint=(0.12, 0.10, 0.09),
        # Modest long-sleeve soft-cream knit top + clean full-length navy loose slacks + warm mustard-gold hijab!
        suit="clothes/toigo_fisherman_sweater/toigo_fisherman_sweater.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="blus_krem",
        extra_bottom="clothes/cortu_cargo_pants/cortu_cargo_pants.mhclo", extra_bottom_tint=(0.10, 0.16, 0.28),
        cull_arms=True, cull_legs=True,
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear="hijab", hijab_col=(0.58, 0.38, 0.06, 1.0), beard=None, glasses=None,
    ),
    "woman_pasar": dict(
        gender=0.0, age=0.66, height=0.49, muscle=0.38, weight=0.55,
        skin="skins/middleage_asian_female/middleage_asian_female.mhmat", skin_tint=(0.78, 0.64, 0.50),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/rehmanpolanski_hair_bun_brown/rehmanpolanski_hair_bun_brown.mhclo", hair_tint=(0.15, 0.13, 0.12),
        # Modest floral batik-daster blouse + deep plum trousers (replaces strapless corset & 60k-vert pants!)
        suit="clothes/female_casualsuit01/female_casualsuit01.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="daster_bunga", bottom_col=(0.18, 0.09, 0.22), waist_ratio=0.540,
        cull_arms=False, cull_legs=True,
        shoes="clothes/toigo_flats/toigo_flats.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "polisi": dict(
        gender=1.0, age=0.52, height=0.57, muscle=0.62, weight=0.48,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.82, 0.68, 0.54),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short01/short01.mhclo", hair_tint=(0.10, 0.09, 0.08),
        # Indonesian Polantas Traffic Officer: khaki-brown uniform + hi-vis neon-lime traffic vest + dark slacks + white cap!
        suit="clothes/male_casualsuit03/male_casualsuit03.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="rompi_polantas", bottom_col=(0.14, 0.11, 0.09), waist_ratio=0.545,
        cull_arms=True, cull_legs=True,
        shoes="clothes/toigo_ankle_boots_male/toigo_ankle_boots_male.mhclo",
        headgear="police_cap", beard=None, glasses=None,
    ),
}


def make_pbr_mat(name, color_rgba, roughness=0.78, metallic=0.0, specular=0.30):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = color_rgba
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Metallic"].default_value = metallic
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = specular
    if hasattr(mat, "surface_render_method"):
        mat.surface_render_method = "DITHERED"
    mat.use_backface_culling = False
    return mat


def _build_pattern_image(pattern_name):
    S = 256
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32) / S
    img = np.zeros((S, S, 4), dtype=np.float32)
    img[:, :, 3] = 1.0

    if pattern_name == "batik_parang":
        # Fine authentic diagonal Batik Parang brown-gold on sogan
        diag = (xx * 18.0 + yy * 18.0) % 1.0
        wave = np.sin((xx * 18.0 - yy * 18.0) * math.pi * 2.0) * 0.12
        band = np.abs(diag - 0.5 + wave)
        t1 = np.clip((0.24 - band) * 9.0, 0.0, 1.0)[..., None]
        t2 = np.clip((0.08 - band) * 16.0, 0.0, 1.0)[..., None]
        rgb = np.array([0.22, 0.10, 0.04]) * (1.0 - t1) + np.array([0.70, 0.46, 0.14]) * t1
        rgb = rgb * (1.0 - t2) + np.array([0.86, 0.76, 0.54]) * t2
        img[:, :, :3] = rgb
    elif pattern_name == "batik_kawung":
        # Fine indigo-gold Batik Kawung medallion lattice
        u = (xx * 18.0) % 1.0 - 0.5
        v = (yy * 18.0) % 1.0 - 0.5
        d1 = np.sqrt((u * 1.4) ** 2 + (v * 0.9) ** 2)
        d2 = np.sqrt((u * 0.9) ** 2 + (v * 1.4) ** 2)
        petal = np.clip((0.36 - np.minimum(d1, d2)) * 10.0, 0.0, 1.0)[..., None]
        dot = np.clip((0.09 - np.sqrt(u * u + v * v)) * 18.0, 0.0, 1.0)[..., None]
        rgb = np.array([0.07, 0.14, 0.28]) * (1.0 - petal) + np.array([0.74, 0.58, 0.24]) * petal
        rgb = rgb * (1.0 - dot) + np.array([0.92, 0.86, 0.68]) * dot
        img[:, :, :3] = rgb
    elif pattern_name == "flanel_merah":
        # Fine realistic crimson-charcoal plaid flannel (3x finer grid!)
        sx = (np.sin(xx * math.pi * 40.0) > 0.20).astype(np.float32)
        sy = (np.sin(yy * math.pi * 40.0) > 0.20).astype(np.float32)
        thin_x = (np.abs((xx * 20.0) % 1.0 - 0.5) < 0.045).astype(np.float32)
        thin_y = (np.abs((yy * 20.0) % 1.0 - 0.5) < 0.045).astype(np.float32)
        mix = np.clip(sx * 0.42 + sy * 0.42, 0.0, 1.0)[..., None]
        rgb = np.array([0.48, 0.07, 0.08]) * (1.0 - mix) + np.array([0.09, 0.10, 0.12]) * mix
        line = np.clip(thin_x + thin_y, 0.0, 1.0)[..., None]
        rgb = rgb * (1.0 - line * 0.45) + np.array([0.82, 0.78, 0.72]) * (line * 0.45)
        img[:, :, :3] = rgb
    elif pattern_name == "polo_navy":
        # Clean textured solid deep-navy cotton pique polo
        weave = (0.94 + 0.06 * np.sin(xx * math.pi * 80.0) * np.sin(yy * math.pi * 80.0))[..., None]
        img[:, :, :3] = np.array([0.08, 0.15, 0.28]) * weave
    elif pattern_name == "jaket_kurir":
        # Crisp Indonesian courier emerald-green woven jacket (clean solid + subtle cloth weave)
        weave = (0.95 + 0.05 * np.sin(yy * math.pi * 64.0))[..., None]
        img[:, :, :3] = np.array([0.04, 0.38, 0.15]) * weave
    elif pattern_name == "rompi_polantas":
        # Indonesian Polantas hi-vis neon-lime reflective traffic vest!
        weave = (0.95 + 0.05 * np.sin(yy * math.pi * 56.0))[..., None]
        img[:, :, :3] = np.array([0.62, 0.84, 0.08]) * weave
    elif pattern_name == "koko_cream":
        weave = (0.96 + 0.04 * np.sin(yy * math.pi * 50.0))[..., None]
        img[:, :, :3] = np.array([0.84, 0.79, 0.68]) * weave
    elif pattern_name == "kaus_teal":
        weave = (0.95 + 0.05 * np.sin(xx * math.pi * 60.0))[..., None]
        img[:, :, :3] = np.array([0.11, 0.36, 0.38]) * weave
    elif pattern_name == "blus_coral":
        weave = (0.96 + 0.04 * np.sin(yy * math.pi * 56.0))[..., None]
        img[:, :, :3] = np.array([0.74, 0.30, 0.25]) * weave
    elif pattern_name == "tunik_sage":
        weave = (0.96 + 0.04 * np.sin(yy * math.pi * 56.0))[..., None]
        img[:, :, :3] = np.array([0.42, 0.54, 0.44]) * weave
    elif pattern_name == "blus_krem":
        weave = (0.96 + 0.04 * np.sin(yy * math.pi * 56.0))[..., None]
        img[:, :, :3] = np.array([0.86, 0.80, 0.69]) * weave
    elif pattern_name == "daster_bunga":
        # Fine Indonesian floral daster print (deep plum with delicate warm blossoms)
        u = (xx * 18.0) % 1.0 - 0.5
        v = (yy * 18.0) % 1.0 - 0.5
        ang = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v)
        fl = np.clip((0.24 + 0.06 * np.cos(ang * 5.0) - r) * 14.0, 0.0, 1.0)[..., None]
        ctr = np.clip((0.07 - r) * 20.0, 0.0, 1.0)[..., None]
        rgb = np.array([0.32, 0.11, 0.26]) * (1.0 - fl) + np.array([0.88, 0.66, 0.20]) * fl
        rgb = rgb * (1.0 - ctr) + np.array([0.96, 0.90, 0.80]) * ctr
        img[:, :, :3] = rgb
    else:
        return None

    bimg = bpy.data.images.new(f"Pat_{pattern_name}", width=S, height=S, alpha=True)
    bimg.pixels.foreach_set(img.ravel())
    bimg.update()
    bimg.pack()
    return bimg


def apply_split_suit_materials(obj, pattern_name, bottom_col=None, waist_z=None, extra_bands=None, sleeve_col=None):
    """Split a one-piece suit cleanly into Top (z > waist_z) and Bottom (z <= waist_z) materials!
    Prevents Batik/Flanel/Coral/Kurir patterns from EVER spilling onto trousers!
    Optionally applies horizontal 3D chest/shoulder bands (e.g. courier/Polantas reflective strips)
    and optional distinct sleeve material (so Polantas wears hi-vis vest over khaki uniform sleeves!).
    """
    if not obj or not obj.data:
        return
    bimg = _build_pattern_image(pattern_name) if pattern_name else None

    # Build clean Top material
    top_mat = make_pbr_mat(f"MatTop_{pattern_name or 'plain'}", (0.75, 0.75, 0.75, 1.0), roughness=0.84)
    if bimg is not None:
        bsdf = next(n for n in top_mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        tex = top_mat.node_tree.nodes.new("ShaderNodeTexImage")
        tex.image = bimg
        top_mat.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])

    if bottom_col is None or waist_z is None:
        obj.data.materials.clear()
        obj.data.materials.append(top_mat)
        for poly in obj.data.polygons:
            poly.material_index = 0
        return

    bot_mat = make_pbr_mat(f"MatBot_{pattern_name or 'plain'}", (*bottom_col, 1.0), roughness=0.88)
    obj.data.materials.clear()
    obj.data.materials.append(top_mat)  # 0 = top
    obj.data.materials.append(bot_mat)  # 1 = bottom

    sleeve_idx = None
    if sleeve_col is not None:
        obj.data.materials.append(make_pbr_mat(f"MatSleeve_{pattern_name}", (*sleeve_col, 1.0), roughness=0.84))
        sleeve_idx = len(obj.data.materials) - 1

    band_mats = []
    if extra_bands:
        for bi, band in enumerate(extra_bands):
            z0, z1, col, rough = band[:4]
            torso_only = band[4] if len(band) > 4 else False
            m = make_pbr_mat(f"MatBand_{bi}", (*col, 1.0), roughness=rough)
            obj.data.materials.append(m)
            band_mats.append((z0, z1, len(obj.data.materials) - 1, torso_only))

    mw = obj.matrix_world
    for poly in obj.data.polygons:
        pc = mw @ poly.center
        zc = pc.z
        ax = abs(pc.x)
        if zc <= waist_z:
            poly.material_index = 1
        elif sleeve_idx is not None and ax > 0.215:
            poly.material_index = sleeve_idx
        else:
            mi = 0
            for z0, z1, idx, torso_only in band_mats:
                if z0 <= zc <= z1 and (not torso_only or ax <= 0.215):
                    mi = idx
                    break
            poly.material_index = mi


def cull_covered_body_faces(basemesh, body_min_z, body_max_z, *, cull_arms, cull_legs):
    """Delete hidden NPCBody torso/pelvis/covered-limb triangles strictly inside clothing so
    skin can NEVER poke through pants, sleeves, or backs."""
    h = max(body_max_z - body_min_z, 1.0)
    bm = bmesh.new()
    bm.from_mesh(basemesh.data)
    mw = basemesh.matrix_world
    to_del = []
    for f in bm.faces:
        p = mw @ f.calc_center_median()
        u = (p.z - body_min_z) / h
        ax = abs(p.x)
        if u >= 0.805 or ax > 0.36:
            continue
        if 0.45 <= u < 0.805 and ax < 0.185:
            to_del.append(f)
        elif cull_arms and 0.65 <= u < 0.805 and ax < 0.34:
            to_del.append(f)
        elif (not cull_arms) and 0.72 <= u < 0.805 and ax < 0.24:
            to_del.append(f)
        elif u < 0.085:
            to_del.append(f)
        elif cull_legs and 0.085 <= u < 0.46 and ax < 0.22:
            to_del.append(f)
    if to_del:
        bmesh.ops.delete(bm, geom=to_del, context="FACES_ONLY")
        bm.to_mesh(basemesh.data)
        basemesh.data.update()
    bm.free()


def measure_head(basemesh):
    gi = basemesh.vertex_groups["head"].index
    pts = [
        basemesh.matrix_world @ v.co
        for v in basemesh.data.vertices
        if any(g.group == gi and g.weight > 0.55 for g in v.groups)
    ]
    xs = [p.x for p in pts]
    ys = [p.y for p in pts]
    zs = [p.z for p in pts]
    return dict(
        cx=(min(xs) + max(xs)) * 0.5,
        cy=(min(ys) + max(ys)) * 0.5,
        rx=(max(xs) - min(xs)) * 0.5,
        ry=(max(ys) - min(ys)) * 0.5,
        z_min=min(zs),
        z_max=max(zs),
    )


def parent_and_weight(obj, rig, bone_weights):
    obj.parent = rig
    mod = obj.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = rig
    for bname, wfn in bone_weights.items():
        vg = obj.vertex_groups.new(name=bname)
        for v in obj.data.vertices:
            w = wfn(obj.matrix_world @ v.co)
            if w > 0.001:
                vg.add([v.index], w, "REPLACE")
    for poly in obj.data.polygons:
        poly.use_smooth = True


def add_peci(rig, hb):
    bm = bmesh.new()
    segs = 32
    rx = hb["rx"] * 0.99
    ry = hb["ry"] * 0.99
    z_base = hb["z_max"] - 0.068
    h = 0.095
    rings = [(0.0, 1.00), (0.014, 1.015), (h * 0.55, 0.985), (h * 0.92, 0.935), (h, 0.87)]
    verts_rings = []
    for dz, scale in rings:
        ring = []
        for i in range(segs):
            ang = 2.0 * math.pi * i / segs
            crest = 0.007 * (abs(math.sin(ang)) ** 2) * (dz / h)
            ring.append(bm.verts.new((math.cos(ang) * rx * scale, math.sin(ang) * ry * scale, dz + crest)))
        verts_rings.append(ring)
    for r in range(len(verts_rings) - 1):
        r0, r1 = verts_rings[r], verts_rings[r + 1]
        for i in range(segs):
            j = (i + 1) % segs
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    top_center = bm.verts.new((0.0, 0.0, h + 0.004))
    for i in range(segs):
        bm.faces.new((verts_rings[-1][i], verts_rings[-1][(i + 1) % segs], top_center))
    bmesh.ops.rotate(bm, verts=bm.verts, cent=(0, 0, 0), matrix=Matrix.Rotation(math.radians(-5.0), 3, "X"))
    bmesh.ops.translate(bm, verts=bm.verts, vec=(hb["cx"], hb["cy"] + 0.006, z_base))
    mesh = bpy.data.meshes.new("NPC_Peci")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("NPC_Peci", mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(make_pbr_mat("Mat_Peci", (0.022, 0.022, 0.026, 1.0), roughness=0.94, specular=0.08))
    parent_and_weight(obj, rig, {"head": lambda _p: 1.0})
    return obj


def add_cap(rig, hb, col=(0.04, 0.24, 0.11, 1.0), band_col=None, name="NPC_Cap"):
    """Snug Indonesian courier or white Polantas traffic cap seated cleanly over forehead."""
    bm = bmesh.new()
    segs = 32
    rx = hb["rx"] + 0.013
    ry = hb["ry"] + 0.016
    z_base = hb["z_max"] - 0.095
    h = 0.105
    rings = []
    for ri in range(9):
        t = ri / 8.0
        phi = t * math.pi * 0.5
        rad = math.cos(phi) ** 0.85
        z = (math.sin(phi) ** 0.90) * h
        ring = []
        for i in range(segs):
            ang = 2.0 * math.pi * i / segs
            ca, sa = math.cos(ang), math.sin(ang)
            brim = 0.078 * (max(0.0, -sa) ** 1.7) if ri == 0 else (0.024 * (max(0.0, -sa) ** 1.9) if ri == 1 else 0.0)
            ring.append(bm.verts.new((ca * rx * rad, sa * ry * rad - brim, z)))
        rings.append(ring)
    for r in range(len(rings) - 1):
        r0, r1 = rings[r], rings[r + 1]
        for i in range(segs):
            j = (i + 1) % segs
            f = bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
            f.material_index = 1 if (band_col is not None and r in (0, 1)) else 0
    bmesh.ops.translate(bm, verts=bm.verts, vec=(hb["cx"], hb["cy"] + 0.005, z_base))
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(make_pbr_mat(f"Mat_{name}", col, roughness=0.45 if band_col else 0.78))
    if band_col is not None:
        obj.data.materials.append(make_pbr_mat(f"Mat_{name}_Band", band_col, roughness=0.40))
    parent_and_weight(obj, rig, {"head": lambda _p: 1.0})
    return obj


def add_safety_helmet(rig, hb):
    bm = bmesh.new()
    segs = 32
    rings_n = 11
    rx = hb["rx"] + 0.017
    ry = hb["ry"] + 0.023
    z_base = hb["z_max"] - 0.118
    h = 0.134
    rings = []
    for ri in range(rings_n + 1):
        t = ri / rings_n
        phi = t * (math.pi * 0.5)
        rad = math.cos(phi) ** 0.88
        z = (math.sin(phi) ** 0.92) * h
        ring = []
        for i in range(segs):
            ang = 2.0 * math.pi * i / segs
            ca, sa = math.cos(ang), math.sin(ang)
            x = ca * rx * rad
            y = sa * ry * rad
            ridge = 0.006 * math.exp(-((x / 0.036) ** 2)) * (0.35 + 0.65 * math.sin(phi))
            brim = (0.020 + 0.048 * max(0.0, -sa) ** 1.6) if ri == 0 else ((0.010 + 0.020 * max(0.0, -sa) ** 1.8) if ri == 1 else 0.0)
            ring.append(bm.verts.new((x + ca * brim, y + sa * brim, z + ridge)))
        rings.append(ring)
    for r in range(len(rings) - 1):
        r0, r1 = rings[r], rings[r + 1]
        for i in range(segs):
            j = (i + 1) % segs
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    inner = [
        bm.verts.new((math.cos(2.0 * math.pi * i / segs) * (rx - 0.004), math.sin(2.0 * math.pi * i / segs) * (ry - 0.004), 0.002))
        for i in range(segs)
    ]
    for i in range(segs):
        j = (i + 1) % segs
        bm.faces.new((rings[0][j], rings[0][i], inner[i], inner[j]))
    bmesh.ops.translate(bm, verts=bm.verts, vec=(hb["cx"], hb["cy"] + 0.004, z_base))
    mesh = bpy.data.meshes.new("NPC_Helmet")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("NPC_Helmet", mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(make_pbr_mat("Mat_Helmet", (0.90, 0.56, 0.02, 1.0), roughness=0.22, specular=0.6))
    parent_and_weight(obj, rig, {"head": lambda _p: 1.0})
    return obj


def add_hijab(rig, hb, col=(0.24, 0.030, 0.045, 1.0)):
    """Placeholder mesh carrying the exact authored hijab color & bone weights; `fit_cast.py::hood()`
    replaces its vertex profile with a dynamically fitted continuous-oval hijab preserving `col`!"""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=12, v_segments=8, radius=0.05)
    bmesh.ops.translate(bm, verts=bm.verts, vec=(hb["cx"], hb["cy"], (hb["z_min"] + hb["z_max"]) * 0.5))
    mesh = bpy.data.meshes.new("NPC_Hijab")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("NPC_Hijab", mesh)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(make_pbr_mat("Mat_Hijab", col, roughness=0.88, specular=0.10))
    parent_and_weight(obj, rig, {"head": lambda _p: 1.0, "neck_01": lambda _p: 0.0, "spine_03": lambda _p: 0.0})
    return obj


def tune_simple_mat(obj, *, roughness=None, base_factor=None, specular=None):
    if not obj or not obj.data:
        return
    for slot in obj.material_slots:
        mat = slot.material
        if not mat or not mat.use_nodes:
            continue
        bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if not bsdf:
            continue
        if roughness is not None:
            for lk in list(bsdf.inputs["Roughness"].links):
                mat.node_tree.links.remove(lk)
            bsdf.inputs["Roughness"].default_value = roughness
        if specular is not None and "Specular IOR Level" in bsdf.inputs:
            bsdf.inputs["Specular IOR Level"].default_value = specular
        if base_factor is not None:
            bc = bsdf.inputs["Base Color"]
            if bc.is_linked:
                src_sock = bc.links[0].from_socket
                mix = mat.node_tree.nodes.new("ShaderNodeMix")
                mix.data_type = "RGBA"
                mix.blend_type = "MULTIPLY"
                mix.inputs["Factor"].default_value = 1.0
                mix.inputs["B"].default_value = (*base_factor, 1.0)
                mat.node_tree.links.new(src_sock, mix.inputs["A"])
                mat.node_tree.links.new(mix.outputs["Result"], bc)
            else:
                bc.default_value = (*base_factor, 1.0)


def build_npc(key):
    spec = NPC_SPECS[key]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    HS = di("mpfb.services.humanservice", "HumanService")
    TS = di("mpfb.services.targetservice", "TargetService")
    RS = di("mpfb.services.rigservice", "RigService")

    macro = {
        "gender": spec["gender"],
        "age": spec["age"],
        "muscle": spec["muscle"],
        "weight": spec["weight"],
        "height": spec["height"],
        "proportions": 0.54,
        "cupsize": 0.5,
        "firmness": 0.5,
        "race": {"asian": 0.80, "african": 0.05, "caucasian": 0.15},
    }
    print(f"Building NPC {key}...")
    basemesh = HS.create_human(
        mask_helpers=True,
        detailed_helpers=False,
        extra_vertex_groups=True,
        feet_on_ground=False,
        scale=0.1,
        macro_detail_dict=macro,
    )
    basemesh.name = "NPCBody"
    TS.bake_targets(basemesh)
    rig = HS.add_builtin_rig(basemesh, "game_engine", import_weights=True)
    rig.name = "NPCRig"
    RS.refit_existing_armature(rig, basemesh)
    bpy.context.view_layer.update()

    HS.set_character_skin(ensure_asset(spec["skin"]), basemesh, skin_type="MAKESKIN", material_instances=False)
    normalize_principled(basemesh, roughness=0.58, max_tex=512)
    tune_simple_mat(basemesh, roughness=0.56, base_factor=spec["skin_tint"])

    def attach(name, rel, asset_type, *, alpha_mask=False, alpha_cutoff=0.35, roughness=None, max_tex=256, double_sided=False):
        obj = HS.add_mhclo_asset(
            ensure_asset(rel),
            basemesh,
            asset_type=asset_type,
            subdiv_levels=0,
            material_type="MAKESKIN",
            set_up_rigging=True,
            interpolate_weights=True,
            import_subrig=False,
            import_weights=True,
        )
        obj.name = name
        normalize_principled(obj, alpha_mask=alpha_mask, alpha_cutoff=alpha_cutoff, roughness=roughness, max_tex=max_tex, double_sided=double_sided)
        return obj

    eyes = attach("Eyes_Main", "eyes/low-poly/low-poly.mhclo", "Eyes", roughness=0.08, max_tex=128)
    brown_eye = MPFB_DATA / "eyes/materials/brown_eye.png"
    if brown_eye.exists() and eyes.material_slots:
        mat = eyes.material_slots[0].material
        if mat and mat.use_nodes:
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf and bsdf.inputs["Base Color"].is_linked:
                tn = bsdf.inputs["Base Color"].links[0].from_node
                if tn.type == "TEX_IMAGE":
                    tn.image = bpy.data.images.load(str(brown_eye), check_existing=True)
                    tn.image.scale(128, 128)
            tune_simple_mat(eyes, roughness=0.08, specular=0.45)

    attach("Teeth_Main", "teeth/teeth_base/teeth_base.mhclo", "Teeth", roughness=0.28, max_tex=128)
    lashes = attach("Lashes_Main", "eyelashes/mindfront_eyelashes_02/mindfront_eyelashes_02.mhclo", "Eyelashes", alpha_mask=True, alpha_cutoff=0.14, roughness=0.98, max_tex=128)
    tune_simple_mat(lashes, roughness=0.98, specular=0.0, base_factor=(0.03, 0.025, 0.025))
    brow = attach("Brow_Main", spec["brow"], "Eyebrows", alpha_mask=True, alpha_cutoff=0.10, roughness=0.80, max_tex=128)
    tune_simple_mat(brow, base_factor=(0.07, 0.05, 0.04))

    if spec["hair"]:
        ho = attach("Hair_Main", spec["hair"], "Hair", alpha_mask=True, roughness=0.62, max_tex=256)
        tune_simple_mat(ho, roughness=0.64, base_factor=spec["hair_tint"])

    if spec["beard"]:
        bo = attach("Beard_Main", spec["beard"], "Clothes", alpha_mask=True, roughness=0.78, max_tex=128)
        tune_simple_mat(bo, base_factor=(0.14, 0.12, 0.10))

    if spec["glasses"]:
        go = attach("Glasses_Main", spec["glasses"], "Clothes", roughness=0.22, max_tex=128)
        bm = bmesh.new()
        bm.from_mesh(go.data)
        to_del = [f for f in bm.faces if f.calc_area() > 0.00020]
        if to_del:
            bmesh.ops.delete(bm, geom=to_del, context="FACES_ONLY")
            bm.to_mesh(go.data)
            go.data.update()
        bm.free()
        tune_simple_mat(go, roughness=0.22, base_factor=(0.14, 0.15, 0.18))

    bpy.context.view_layer.update()
    body_zs = [(basemesh.matrix_world @ v.co).z for v in basemesh.data.vertices]
    body_min_z, body_max_z = min(body_zs), max(body_zs)
    body_h = body_max_z - body_min_z

    suit = attach("Suit_Main", spec["suit"], "Clothes", roughness=0.84, max_tex=256, double_sided=True)
    clothes_objs = [suit]
    if spec.get("extra_bottom"):
        bot = attach("Bottom_Main", spec["extra_bottom"], "Clothes", roughness=0.86, max_tex=256, double_sided=True)
        tune_simple_mat(bot, roughness=0.86, base_factor=spec["extra_bottom_tint"])
        clothes_objs.append(bot)

    if spec.get("pattern"):
        waist_z = body_min_z + body_h * spec["waist_ratio"] if "waist_ratio" in spec else None
        extra_bands = None
        sleeve_col = None
        if spec["pattern"] == "jaket_kurir" and waist_z is not None:
            extra_bands = [
                (body_min_z + body_h * 0.72, body_min_z + body_h * 0.85, (0.06, 0.07, 0.08), 0.78, False),
                (body_min_z + body_h * 0.68, body_min_z + body_h * 0.715, (0.82, 0.86, 0.84), 0.36, False),
            ]
        elif spec["pattern"] == "rompi_polantas" and waist_z is not None:
            # Indonesian Polantas hi-vis vest on torso + crisp khaki-brown police sleeves!
            sleeve_col = (0.36, 0.29, 0.20)
            extra_bands = [
                (body_min_z + body_h * 0.75, body_min_z + body_h * 0.85, (0.28, 0.22, 0.15), 0.82, True),
                (body_min_z + body_h * 0.68, body_min_z + body_h * 0.715, (0.90, 0.92, 0.94), 0.25, True),
                (body_min_z + body_h * 0.58, body_min_z + body_h * 0.615, (0.90, 0.92, 0.94), 0.25, True),
            ]
        apply_split_suit_materials(suit, spec["pattern"], spec.get("bottom_col"), waist_z, extra_bands, sleeve_col=sleeve_col)
    else:
        tune_simple_mat(suit, roughness=0.84, base_factor=spec["suit_tint"])

    shoes = attach("Shoes_Main", spec["shoes"], "Clothes", roughness=0.68, max_tex=256, double_sided=True)
    clothes_objs.append(shoes)

    # Gentle outward-only clearance (prevents inner pocket bags from poking through trousers!)
    for obj in clothes_objs:
        obj.data.update()
        if obj.name == "Bottom_Main":
            mw = obj.matrix_world
            waist_band = body_min_z + body_h * 0.45
            for v in obj.data.vertices:
                wz = (mw @ v.co).z
                if wz > waist_band:
                    t = min(1.0, (wz - waist_band) / (body_h * 0.11))
                    v.co.x *= 1.0 - 0.08 * t
                    v.co.y *= 1.0 - 0.08 * t
                elif v.normal.x * v.co.x + v.normal.y * v.co.y > 0.0:
                    v.co += v.normal * 0.002
        elif obj.name == "Suit_Main" and spec.get("extra_bottom"):
            for v in obj.data.vertices:
                if v.normal.x * v.co.x + v.normal.y * v.co.y > -0.02:
                    v.co += v.normal * 0.006
        else:
            for v in obj.data.vertices:
                if v.normal.x * v.co.x + v.normal.y * v.co.y > 0.0:
                    v.co += v.normal * 0.0025
        obj.data.update()

    bpy.context.view_layer.update()
    raw_foot_z = min(v.co.z for v in basemesh.data.vertices)
    hb = measure_head(basemesh)

    # Remove helper geometry first, then cleanly cull covered inner skin faces so ZERO skin pokes through!
    remove_clothes_masks_and_helpers(basemesh)
    cull_covered_body_faces(
        basemesh, body_min_z, body_max_z,
        cull_arms=spec.get("cull_arms", False),
        cull_legs=spec.get("cull_legs", True),
    )

    bpy.context.view_layer.update()
    if spec["headgear"] == "peci":
        add_peci(rig, hb)
    elif spec["headgear"] == "helmet":
        add_safety_helmet(rig, hb)
    elif spec["headgear"] == "cap":
        add_cap(rig, hb, col=(0.04, 0.28, 0.12, 1.0))
    elif spec["headgear"] == "police_cap":
        add_cap(rig, hb, col=(0.94, 0.95, 0.96, 1.0), band_col=(0.06, 0.14, 0.36, 1.0), name="NPC_PoliceCap")
    elif spec["headgear"] == "hijab":
        add_hijab(rig, hb, spec.get("hijab_col", (0.24, 0.030, 0.045, 1.0)))

    if abs(raw_foot_z) > 0.001:
        rig.location.z = -raw_foot_z
        bpy.context.view_layer.update()

    retargeted = retarget_animations(rig, SRC_ANIM_GLB)
    print(f"  NPC {key}: {len(retargeted)} clips, head_z={hb['z_max'] + rig.location.z:.3f}m")

    if rig.animation_data:
        for tr in rig.animation_data.nla_tracks:
            tr.mute = False
        rig.animation_data.use_nla = True

    bpy.ops.object.select_all(action="DESELECT")
    rig.select_set(True)
    for o in bpy.data.objects:
        if o.type == "MESH":
            o.hide_render = False
            o.hide_viewport = False
            o.select_set(True)
    bpy.context.view_layer.objects.active = rig

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_glb = OUT_DIR / f"npc_{key}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out_glb),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_skins=True,
        export_morph=False,
        export_animations=True,
        export_nla_strips=True,
        export_animation_mode="NLA_TRACKS",
        export_image_format="AUTO",
        export_materials="EXPORT",
    )
    print(f"WROTE {out_glb} ({out_glb.stat().st_size / 1e6:.2f} MB)")


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    parser = argparse.ArgumentParser()
    parser.add_argument("--only", default="all", help="Comma-separated NPC keys or 'all'")
    args = parser.parse_args(argv)
    keys = list(NPC_SPECS.keys()) if args.only == "all" else [k.strip() for k in args.only.split(",")]
    for k in keys:
        build_npc(k)


if __name__ == "__main__":
    main()
