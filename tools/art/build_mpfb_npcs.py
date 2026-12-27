"""Build 14 realistic, completely distinct Indonesian city NPC GLBs using MPFB2 + MakeHuman CC0
assets inside headless Blender 5.3, with procedural Indonesian fabric textures (Batik Parang,
Batik Kawung, Flanel, Polo garis, Jaket Kurir hijau-hitam, Baju Koko, Daster bunga) so zero NPCs
ever look like clones or share identical shirts.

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
    PREVIEW_DIR,
    SRC_ANIM_GLB,
    di,
    ensure_asset,
    normalize_principled,
    remove_clothes_masks_and_helpers,
    render_preview,
    retarget_animations,
)

# 14 distinct Indonesian adult archetypes (varied builds, ages, faces, hairstyles, headgear & patterned outfits)
NPC_SPECS = {
    "man_casual": dict(
        gender=1.0, age=0.50, height=0.50, muscle=0.52, weight=0.45,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.88, 0.75, 0.62),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short02/short02.mhclo", hair_tint=(0.14, 0.11, 0.09),
        suit="clothes/male_casualsuit01/male_casualsuit01.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="batik_parang",
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "man_casual2": dict(
        gender=1.0, age=0.54, height=0.57, muscle=0.60, weight=0.47,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.74, 0.59, 0.45),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/culturalibre_hair_02/culturalibre_hair_02.mhclo", hair_tint=(0.10, 0.08, 0.07),
        suit="clothes/namuhekam_male_polo_shirt/namuhekam_male_polo_shirt.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="polo_stripe",
        extra_bottom="clothes/cortu_cargo_pants/cortu_cargo_pants.mhclo", extra_bottom_tint=(0.72, 0.62, 0.44),
        shoes="clothes/shoes01/shoes01.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "man_worker": dict(
        gender=1.0, age=0.60, height=0.53, muscle=0.68, weight=0.52,
        skin="skins/middleage_asian_male/middleage_asian_male.mhmat", skin_tint=(0.78, 0.63, 0.48),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short04/short04.mhclo", hair_tint=(0.12, 0.10, 0.09),
        suit="clothes/male_worksuit01/male_worksuit01.mhclo", suit_tint=(1.0, 0.78, 0.45),
        shoes="clothes/toigo_ankle_boots_male/toigo_ankle_boots_male.mhclo",
        headgear="helmet", beard="clothes/rehmanpolanski_moustache_viking/rehmanpolanski_moustache_viking.mhclo", glasses=None,
    ),
    "man_suit": dict(
        gender=1.0, age=0.58, height=0.60, muscle=0.48, weight=0.46,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.94, 0.84, 0.73),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short04/short04.mhclo", hair_tint=(0.12, 0.10, 0.09),
        suit="clothes/male_elegantsuit01/male_elegantsuit01.mhclo", suit_tint=(0.82, 0.85, 0.90),
        shoes="clothes/shoes03/shoes03.mhclo",
        headgear=None, beard=None, glasses="clothes/kwnet_at_optical_glasses/kwnet_at_optical_glasses.mhclo",
    ),
    "bapak_peci": dict(
        gender=1.0, age=0.72, height=0.47, muscle=0.44, weight=0.60,
        skin="skins/middleage_asian_male/middleage_asian_male.mhmat", skin_tint=(0.80, 0.66, 0.52),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/short02/short02.mhclo", hair_tint=(0.18, 0.17, 0.16),
        suit="clothes/male_casualsuit04/male_casualsuit04.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="koko_cream",
        shoes="clothes/shoes03/shoes03.mhclo",
        headgear="peci", beard="clothes/rehmanpolanski_moustache_viking/rehmanpolanski_moustache_viking.mhclo", glasses=None,
    ),
    "man_ojol": dict(
        gender=1.0, age=0.48, height=0.52, muscle=0.56, weight=0.44,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.76, 0.61, 0.47),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short03/short03.mhclo", hair_tint=(0.10, 0.09, 0.08),
        suit="clothes/male_casualsuit03/male_casualsuit03.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="jaket_kurir",
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear="cap", beard=None, glasses=None,
    ),
    "man_flanel": dict(
        gender=1.0, age=0.44, height=0.59, muscle=0.45, weight=0.41,
        skin="skins/young_asian_male/young_asian_male.mhmat", skin_tint=(0.92, 0.80, 0.68),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/cortu_short_messy_hair/cortu_short_messy_hair.mhclo", hair_tint=(0.13, 0.10, 0.08),
        suit="clothes/male_casualsuit05/male_casualsuit05.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="flanel_merah",
        shoes="clothes/shoes01/shoes01.mhclo",
        headgear=None, beard=None, glasses="clothes/frankyaye_glasses_library_male/frankyaye_glasses_library_male.mhclo",
    ),
    "man_santai": dict(
        gender=1.0, age=0.64, height=0.49, muscle=0.54, weight=0.58,
        skin="skins/middleage_asian_male/middleage_asian_male.mhmat", skin_tint=(0.72, 0.56, 0.43),
        brow="eyebrows/eyebrow002/eyebrow002.mhclo",
        hair="hair/short01/short01.mhclo", hair_tint=(0.14, 0.13, 0.12),
        suit="clothes/elvs_crude_t-shirt_male/elvs_crude_t-shirt_male.mhclo", suit_tint=(0.82, 0.34, 0.18),
        extra_bottom="clothes/cortu_jeans_shorts/cortu_jeans_shorts.mhclo", extra_bottom_tint=(0.24, 0.34, 0.52),
        shoes="clothes/shoes04/shoes04.mhclo",
        headgear=None, beard="clothes/wdg_scruffy_beard/wdg_scruffy_beard.mhclo", glasses=None,
    ),
    "woman_casual": dict(
        gender=0.0, age=0.50, height=0.54, muscle=0.36, weight=0.44,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.96, 0.86, 0.74),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/ponytail01/ponytail01.mhclo", hair_tint=(0.16, 0.12, 0.10),
        suit="clothes/female_casualsuit01/female_casualsuit01.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="coral_stripe",
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "woman_worker": dict(
        gender=0.0, age=0.56, height=0.57, muscle=0.42, weight=0.46,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.88, 0.76, 0.64),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/littleright_bobcut_hair/littleright_bobcut_hair.mhclo", hair_tint=(0.14, 0.11, 0.09),
        suit="clothes/female_elegantsuit01/female_elegantsuit01.mhclo", suit_tint=(0.74, 0.82, 0.96),
        shoes="clothes/toigo_ankle_boots_female/toigo_ankle_boots_female.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "ibu_hijab": dict(
        gender=0.0, age=0.62, height=0.52, muscle=0.36, weight=0.54,
        skin="skins/middleage_asian_female/middleage_asian_female.mhmat", skin_tint=(0.86, 0.74, 0.61),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair=None, hair_tint=(0.14, 0.11, 0.09),
        suit="clothes/toigo_fisherman_sweater/toigo_fisherman_sweater.mhclo", suit_tint=(0.74, 0.82, 0.72),
        extra_bottom="clothes/toigo_wool_pants/toigo_wool_pants.mhclo", extra_bottom_tint=(0.18, 0.20, 0.24),
        shoes="clothes/shoes06/shoes06.mhclo",
        headgear="hijab", hijab_col=(0.18, 0.022, 0.036, 1.0), beard=None, glasses=None,
    ),
    "woman_batik": dict(
        gender=0.0, age=0.48, height=0.53, muscle=0.38, weight=0.42,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.92, 0.80, 0.68),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/toigo_blunt_bob_with_bangs/toigo_blunt_bob_with_bangs.mhclo", hair_tint=(0.12, 0.09, 0.08),
        suit="clothes/female_casualsuit02/female_casualsuit02.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="batik_kawung",
        shoes="clothes/shoes05/shoes05.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
    "woman_hijab_muda": dict(
        gender=0.0, age=0.45, height=0.50, muscle=0.35, weight=0.43,
        skin="skins/young_asian_female/young_asian_female.mhmat", skin_tint=(0.90, 0.78, 0.66),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair=None, hair_tint=(0.12, 0.10, 0.09),
        suit="clothes/female_sportsuit01/female_sportsuit01.mhclo", suit_tint=(0.86, 0.80, 0.66),
        shoes="clothes/shoes02/shoes02.mhclo",
        headgear="hijab", hijab_col=(0.46, 0.28, 0.04, 1.0), beard=None, glasses=None,
    ),
    "woman_pasar": dict(
        gender=0.0, age=0.68, height=0.48, muscle=0.38, weight=0.58,
        skin="skins/middleage_asian_female/middleage_asian_female.mhmat", skin_tint=(0.78, 0.64, 0.50),
        brow="eyebrows/eyebrow009/eyebrow009.mhclo",
        hair="hair/rehmanpolanski_hair_bun_brown/rehmanpolanski_hair_bun_brown.mhclo", hair_tint=(0.15, 0.13, 0.12),
        suit="clothes/toigo_bodice-style_top/toigo_bodice-style_top.mhclo", suit_tint=(1.0, 1.0, 1.0),
        pattern="daster_bunga",
        extra_bottom="clothes/toigo_harem_pants/toigo_harem_pants.mhclo", extra_bottom_tint=(0.24, 0.14, 0.30),
        shoes="clothes/toigo_flats/toigo_flats.mhclo",
        headgear=None, beard=None, glasses=None,
    ),
}


def paint_indonesian_fabric(obj, pattern_name):
    """Apply authentic procedural Indonesian fabric patterns (Batik, Flanel, Kurir, Polo, Koko, Daster)
    directly onto the upper-garment texture so zero NPCs wear generic identical MakeHuman shirts."""
    if not obj or not obj.material_slots or not pattern_name:
        return
    S = 256
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32) / S
    img = np.zeros((S, S, 4), dtype=np.float32)
    img[:, :, 3] = 1.0

    if pattern_name == "batik_parang":
        # Classic diagonal Batik Parang brown-gold on cream-sogan
        diag = (xx * 10.0 + yy * 10.0) % 1.0
        wave = np.sin((xx * 10.0 - yy * 10.0) * math.pi * 2.0) * 0.14
        band = np.abs(diag - 0.5 + wave)
        base = np.array([0.24, 0.11, 0.04])
        gold = np.array([0.74, 0.50, 0.16])
        cream = np.array([0.88, 0.78, 0.56])
        t1 = np.clip((0.26 - band) * 8.0, 0.0, 1.0)[..., None]
        t2 = np.clip((0.10 - band) * 14.0, 0.0, 1.0)[..., None]
        rgb = base * (1.0 - t1) + gold * t1
        rgb = rgb * (1.0 - t2) + cream * t2
        img[:, :, :3] = rgb
    elif pattern_name == "batik_kawung":
        # Indigo-gold Batik Kawung oval medallion lattice
        u = (xx * 12.0) % 1.0 - 0.5
        v = (yy * 12.0) % 1.0 - 0.5
        d1 = np.sqrt((u * 1.4) ** 2 + (v * 0.9) ** 2)
        d2 = np.sqrt((u * 0.9) ** 2 + (v * 1.4) ** 2)
        petal = np.clip((0.36 - np.minimum(d1, d2)) * 10.0, 0.0, 1.0)[..., None]
        dot = np.clip((0.10 - np.sqrt(u * u + v * v)) * 18.0, 0.0, 1.0)[..., None]
        rgb = np.array([0.07, 0.14, 0.28]) * (1.0 - petal) + np.array([0.78, 0.62, 0.28]) * petal
        rgb = rgb * (1.0 - dot) + np.array([0.94, 0.88, 0.70]) * dot
        img[:, :, :3] = rgb
    elif pattern_name == "flanel_merah":
        # Bold crimson-charcoal Indonesian plaid flannel
        sx = (np.sin(xx * math.pi * 16.0) > 0.25).astype(np.float32)
        sy = (np.sin(yy * math.pi * 16.0) > 0.25).astype(np.float32)
        thin_x = (np.abs((xx * 8.0) % 1.0 - 0.5) < 0.04).astype(np.float32)
        thin_y = (np.abs((yy * 8.0) % 1.0 - 0.5) < 0.04).astype(np.float32)
        red = np.array([0.56, 0.07, 0.07])
        dark = np.array([0.08, 0.09, 0.11])
        mix = np.clip(sx * 0.45 + sy * 0.45, 0.0, 1.0)[..., None]
        rgb = red * (1.0 - mix) + dark * mix
        line = np.clip(thin_x + thin_y, 0.0, 1.0)[..., None]
        rgb = rgb * (1.0 - line * 0.6) + np.array([0.85, 0.82, 0.76]) * (line * 0.6)
        img[:, :, :3] = rgb
    elif pattern_name == "polo_stripe":
        # Clean horizontal navy-white casual polo stripes
        st = ((yy * 18.0) % 1.0 < 0.34).astype(np.float32)[..., None]
        img[:, :, :3] = np.array([0.09, 0.16, 0.30]) * (1.0 - st) + np.array([0.86, 0.88, 0.90]) * st
    elif pattern_name == "jaket_kurir":
        # Fictional Indonesian courier green-black jacket with bright reflective chest stripe!
        chest = ((yy > 0.56) & (yy < 0.63)).astype(np.float32)[..., None]
        shoulder = (yy > 0.64).astype(np.float32)[..., None]
        green = np.array([0.05, 0.44, 0.18])
        blk = np.array([0.07, 0.08, 0.09])
        refl = np.array([0.78, 0.84, 0.82])
        rgb = green * (1.0 - shoulder) + blk * shoulder
        rgb = rgb * (1.0 - chest) + refl * chest
        img[:, :, :3] = rgb
    elif pattern_name == "koko_cream":
        # Clean cream-ivory Baju Koko with subtle woven vertical embroidery down placket
        placket = (np.abs(xx - 0.5) < 0.06).astype(np.float32)[..., None]
        weave = (0.96 + 0.04 * np.sin(yy * math.pi * 40.0))[..., None]
        rgb = np.array([0.86, 0.82, 0.72]) * weave * (1.0 - placket * 0.25) + np.array([0.62, 0.52, 0.34]) * (placket * 0.25)
        img[:, :, :3] = rgb
    elif pattern_name == "coral_stripe":
        # Soft coral-peach diagonal woven blouse
        st = ((yy * 22.0) % 1.0 < 0.22).astype(np.float32)[..., None]
        img[:, :, :3] = np.array([0.76, 0.34, 0.28]) * (1.0 - st) + np.array([0.92, 0.82, 0.76]) * st
    elif pattern_name == "daster_bunga":
        # Vibrant Indonesian floral daster print (deep plum with warm yellow-white blossoms)
        u = (xx * 10.0) % 1.0 - 0.5
        v = (yy * 10.0) % 1.0 - 0.5
        ang = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v)
        fl = np.clip((0.26 + 0.07 * np.cos(ang * 5.0) - r) * 14.0, 0.0, 1.0)[..., None]
        ctr = np.clip((0.08 - r) * 20.0, 0.0, 1.0)[..., None]
        rgb = np.array([0.30, 0.11, 0.34]) * (1.0 - fl) + np.array([0.88, 0.68, 0.18]) * fl
        rgb = rgb * (1.0 - ctr) + np.array([0.96, 0.92, 0.84]) * ctr
        img[:, :, :3] = rgb
    else:
        return

    bimg = bpy.data.images.new(f"Pat_{pattern_name}", width=S, height=S, alpha=True)
    bimg.pixels.foreach_set(img.ravel())
    bimg.update()
    bimg.pack()

    # Apply to first material slot (shirt/upper garment on casualsuits/tops)
    for slot in obj.material_slots[:1]:
        mat = slot.material
        if not mat or not mat.use_nodes:
            continue
        bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if not bsdf:
            continue
        tex = mat.node_tree.nodes.new("ShaderNodeTexImage")
        tex.image = bimg
        bc = bsdf.inputs["Base Color"]
        if bc.is_linked:
            # Blend 75% Indonesian pattern + 25% original fold shading from source texture!
            orig_sock = bc.links[0].from_socket
            mix = mat.node_tree.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            mix.blend_type = "MULTIPLY"
            mix.inputs["Factor"].default_value = 0.68
            # Lift original fold texture brightness so shading stays crisp
            bc_val = mat.node_tree.nodes.new("ShaderNodeBrightContrast")
            bc_val.inputs["Bright"].default_value = 0.24
            mat.node_tree.links.new(orig_sock, bc_val.inputs["Color"])
            mat.node_tree.links.new(tex.outputs["Color"], mix.inputs["A"])
            mat.node_tree.links.new(bc_val.outputs["Color"], mix.inputs["B"])
            mat.node_tree.links.new(mix.outputs["Result"], bc)
        else:
            mat.node_tree.links.new(tex.outputs["Color"], bc)


def make_pbr_mat(name, color_rgba, roughness=0.75, metallic=0.0, specular=0.35):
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
    return mat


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
    segs = 36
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


def add_cap(rig, hb, col=(0.04, 0.24, 0.11, 1.0)):
    """Snug Indonesian courier/casual baseball cap seated cleanly over forehead."""
    bm = bmesh.new()
    segs = 32
    rx = hb["rx"] + 0.012
    ry = hb["ry"] + 0.015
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
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    bmesh.ops.translate(bm, verts=bm.verts, vec=(hb["cx"], hb["cy"] + 0.005, z_base))
    mesh = bpy.data.meshes.new("NPC_Cap")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("NPC_Cap", mesh)
    bpy.context.collection.objects.link(obj)
    mat = make_pbr_mat("Mat_Cap", col, roughness=0.78, specular=0.18)
    mat.use_backface_culling = False
    obj.data.materials.append(mat)
    parent_and_weight(obj, rig, {"head": lambda _p: 1.0})
    return obj


def add_safety_helmet(rig, hb):
    bm = bmesh.new()
    segs = 36
    rings_n = 12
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
    mat = make_pbr_mat("Mat_Helmet", (0.90, 0.56, 0.02, 1.0), roughness=0.22, specular=0.6)
    mat.use_backface_culling = False
    obj.data.materials.append(mat)
    parent_and_weight(obj, rig, {"head": lambda _p: 1.0})
    return obj


def add_hijab(rig, hb, col=(0.18, 0.022, 0.036, 1.0)):
    bm = bmesh.new()
    segs = 40
    z_bot = hb["z_min"] - 0.145
    z_chin = hb["z_min"] + 0.010
    z_mid = (hb["z_min"] + hb["z_max"]) * 0.5
    z_top = hb["z_max"] + 0.022
    rx = hb["rx"] + 0.020
    ry = hb["ry"] + 0.024
    layers = [
        (z_bot, 1.65, 1.24, 0.0, 0.012),
        (z_bot + 0.065, 1.28, 1.04, 0.0, 0.012),
        (z_chin - 0.025, 0.90, 0.88, 0.0, 0.006),
        (z_chin + 0.012, 0.94, 0.95, 0.56, 0.004),
        (z_mid - 0.025, 1.02, 1.03, 0.72, 0.005),
        (z_mid + 0.035, 1.04, 1.04, 0.70, 0.008),
        (z_top - 0.055, 0.97, 1.01, 0.44, 0.010),
        (z_top - 0.022, 0.76, 0.82, 0.0, 0.012),
        (z_top, 0.25, 0.30, 0.0, 0.012),
    ]
    rings = []
    for z, sx, sy, _open, ys in layers:
        ring = []
        for i in range(segs):
            ang = 2.0 * math.pi * i / segs
            ring.append(bm.verts.new((hb["cx"] + math.cos(ang) * rx * sx, hb["cy"] + ys + math.sin(ang) * ry * sy, z)))
        rings.append(ring)
    for r in range(len(rings) - 1):
        r0, r1 = rings[r], rings[r + 1]
        z_mid_f = (layers[r][0] + layers[r + 1][0]) * 0.5
        for i in range(segs):
            j = (i + 1) % segs
            ang_mid = 2.0 * math.pi * (i + 0.5) / segs
            if math.sin(ang_mid) < -0.45:
                u = math.cos(ang_mid) / 0.72
                v = (z_mid_f - (z_chin + 0.115)) / 0.105
                if u * u + v * v < 1.0:
                    continue
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    top_c = bm.verts.new((hb["cx"], hb["cy"] + 0.012, z_top + 0.006))
    for i in range(segs):
        bm.faces.new((rings[-1][i], rings[-1][(i + 1) % segs], top_c))
    mesh = bpy.data.meshes.new("NPC_Hijab")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("NPC_Hijab", mesh)
    bpy.context.collection.objects.link(obj)
    hmat = make_pbr_mat("Mat_Hijab", col, roughness=0.90, specular=0.12)
    hmat.use_backface_culling = False
    obj.data.materials.append(hmat)

    def w_head(p):
        t = (p.z - (z_chin - 0.04)) / 0.08
        return min(1.0, max(0.0, t))

    def w_neck(p):
        if p.z < z_bot + 0.04:
            return 0.25
        return max(0.0, 1.0 - w_head(p)) * 0.75

    def w_spine(p):
        return max(0.0, 1.0 - w_head(p) - w_neck(p))

    parent_and_weight(obj, rig, {"head": w_head, "neck_01": w_neck, "spine_03": w_spine})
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

    def attach(name, rel, asset_type, *, alpha_mask=False, alpha_cutoff=0.35, roughness=None, max_tex=512, double_sided=False):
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

    eyes = attach("Eyes_Main", "eyes/low-poly/low-poly.mhclo", "Eyes", roughness=0.08, max_tex=256)
    brown_eye = MPFB_DATA / "eyes/materials/brown_eye.png"
    if brown_eye.exists() and eyes.material_slots:
        mat = eyes.material_slots[0].material
        if mat and mat.use_nodes:
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf and bsdf.inputs["Base Color"].is_linked:
                tn = bsdf.inputs["Base Color"].links[0].from_node
                if tn.type == "TEX_IMAGE":
                    tn.image = bpy.data.images.load(str(brown_eye), check_existing=True)
                    tn.image.scale(256, 256)
            tune_simple_mat(eyes, roughness=0.08, specular=0.45)

    attach("Teeth_Main", "teeth/teeth_base/teeth_base.mhclo", "Teeth", roughness=0.28, max_tex=256)
    lashes = attach("Lashes_Main", "eyelashes/mindfront_eyelashes_02/mindfront_eyelashes_02.mhclo", "Eyelashes", alpha_mask=True, alpha_cutoff=0.14, roughness=0.98, max_tex=256)
    tune_simple_mat(lashes, roughness=0.98, specular=0.0, base_factor=(0.03, 0.025, 0.025))
    brow = attach("Brow_Main", spec["brow"], "Eyebrows", alpha_mask=True, alpha_cutoff=0.10, roughness=0.80, max_tex=256)
    tune_simple_mat(brow, base_factor=(0.07, 0.05, 0.04))

    if spec["hair"]:
        ho = attach("Hair_Main", spec["hair"], "Hair", alpha_mask=True, roughness=0.62, max_tex=512)
        tune_simple_mat(ho, roughness=0.64, base_factor=spec["hair_tint"])

    if spec["beard"]:
        bo = attach("Beard_Main", spec["beard"], "Clothes", alpha_mask=True, roughness=0.78, max_tex=256)
        tune_simple_mat(bo, base_factor=(0.14, 0.12, 0.10))

    if spec["glasses"]:
        go = attach("Glasses_Main", spec["glasses"], "Clothes", roughness=0.22, max_tex=256)
        bm = bmesh.new()
        bm.from_mesh(go.data)
        to_del = [f for f in bm.faces if f.calc_area() > 0.00020]
        if to_del:
            bmesh.ops.delete(bm, geom=to_del, context="FACES_ONLY")
            bm.to_mesh(go.data)
            go.data.update()
        bm.free()
        tune_simple_mat(go, roughness=0.22, base_factor=(0.14, 0.15, 0.18))

    suit = attach("Suit_Main", spec["suit"], "Clothes", roughness=0.82, max_tex=512, double_sided=True)
    clothes_objs = [suit]
    if spec.get("extra_bottom"):
        if key == "ibu_hijab":
            for slot in suit.material_slots:
                mat = slot.material
                if mat and mat.use_nodes:
                    for n in mat.node_tree.nodes:
                        if n.type == "TEX_IMAGE" and n.image and "shirt" in n.image.name.lower():
                            px = list(n.image.pixels)
                            for i in range(len(px) // 4):
                                l = 0.2126 * px[i * 4] + 0.7152 * px[i * 4 + 1] + 0.0722 * px[i * 4 + 2]
                                v = min(0.95, max(0.55, 0.58 + l * 0.8))
                                px[i * 4] = px[i * 4 + 1] = px[i * 4 + 2] = v
                            n.image.pixels.foreach_set(px)
                            n.image.update()
                            n.image.pack()
        bot = attach("Bottom_Main", spec["extra_bottom"], "Clothes", roughness=0.86, max_tex=512, double_sided=True)
        tune_simple_mat(bot, roughness=0.86, base_factor=spec["extra_bottom_tint"])
        clothes_objs.append(bot)
    if spec.get("pattern"):
        paint_indonesian_fabric(suit, spec["pattern"])
    tune_simple_mat(suit, roughness=0.84, base_factor=spec["suit_tint"])
    shoes = attach("Shoes_Main", spec["shoes"], "Clothes", roughness=0.68, max_tex=256, double_sided=True)
    clothes_objs.append(shoes)
    for obj in clothes_objs:
        obj.data.update()
        if obj.name == "Suit_Main" and spec.get("extra_bottom"):
            dist = 0.018
        elif obj.name == "Bottom_Main":
            dist = 0.005
        elif obj.name == "Suit_Main":
            dist = 0.012
        else:
            dist = 0.008
        for v in obj.data.vertices:
            v.co += v.normal * dist
        obj.data.update()

    bpy.context.view_layer.update()
    raw_foot_z = min(v.co.z for v in basemesh.data.vertices)
    hb = measure_head(basemesh)

    for m in list(basemesh.modifiers):
        if m.type == "MASK":
            if m.name.lower() != "hide helpers" and "helper" not in m.name.lower():
                try:
                    bpy.ops.object.select_all(action="DESELECT")
                    basemesh.select_set(True)
                    bpy.context.view_layer.objects.active = basemesh
                    bpy.ops.object.modifier_apply(modifier=m.name)
                except Exception as exc:
                    print(f"WARN apply mask {m.name}: {exc}")
    remove_clothes_masks_and_helpers(basemesh)

    bpy.context.view_layer.update()
    if spec["headgear"] == "peci":
        add_peci(rig, hb)
    elif spec["headgear"] == "helmet":
        add_safety_helmet(rig, hb)
    elif spec["headgear"] == "cap":
        add_cap(rig, hb)
    elif spec["headgear"] == "hijab":
        add_hijab(rig, hb, spec.get("hijab_col", (0.18, 0.022, 0.036, 1.0)))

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
