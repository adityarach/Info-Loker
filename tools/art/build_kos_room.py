"""Build a cozy, rounded, beveled Indonesian Kos Putra bedroom (`kos_room.glb`)
plus a real Indonesian wall calendar texture (`kos_kalender.png`) using Blender 5 (bpy).

Local Blender axes: right X, forward Y, up Z. glTF forward is -Z (export_yup=True).
Separate named nodes exported for live Bevy animation:
  - FanStand (weighted base, speed buttons, telescoping pole)
  - FanHead  (oscillating wire cage + motor housing, pivoted at pole top)
  - FanBlades (spinning 3-blade hub, child of FanHead!)
  - CurtainL / CurtainR (gentle breeze sway)
"""
import math
from math import cos, sin, pi, tau
from pathlib import Path
from collections import defaultdict

import bpy
import bmesh
from mathutils import Vector, Euler
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OUT_MODEL = ROOT / "apps/info_loker/assets/models/kota/kos_room.glb"
OUT_TEX = ROOT / "apps/info_loker/assets/textures/kos_kalender.png"
FONT_BOLD = ROOT / "apps/info_loker/assets/fonts/Poppins-Bold.ttf"
FONT_REG = ROOT / "apps/info_loker/assets/fonts/Poppins-Regular.ttf"


def make_calendar_texture():
    w, h = 512, 640
    img = Image.new("RGB", (w, h), (246, 240, 226))
    d = ImageDraw.Draw(img)
    # Border & red header khas kalender toko/kosan Indonesia
    d.rectangle([0, 0, w, 148], fill=(168, 36, 34))
    d.rectangle([0, 148, w, 158], fill=(224, 174, 72))
    fb = ImageFont.truetype(str(FONT_BOLD), 46)
    fs = ImageFont.truetype(str(FONT_BOLD), 24)
    fn = ImageFont.truetype(str(FONT_REG), 28)
    d.text((w // 2, 54), "KOPDUS", fill=(255, 244, 214), font=fb, anchor="mm")
    d.text((w // 2, 108), "DESEMBER 2026", fill=(255, 222, 152), font=fs, anchor="mm")
    days = ["MIN", "SEN", "SEL", "RAB", "KAM", "JUM", "SAB"]
    for i, name in enumerate(days):
        cx = 44 + i * 70
        col = (176, 36, 32) if i == 0 else (48, 52, 58)
        d.text((cx, 196), name, fill=col, font=ImageFont.truetype(str(FONT_BOLD), 19), anchor="mm")
    d.line([(20, 222), (w - 20, 222)], fill=(195, 184, 164), width=3)
    day = 1
    for row in range(5):
        for col in range(7):
            if row == 0 and col < 2:
                continue
            if day > 31:
                break
            cx = 44 + col * 70
            cy = 272 + row * 68
            if day == 26:
                d.ellipse([cx - 24, cy - 22, cx + 24, cy + 22], fill=(168, 36, 34))
                fill = (255, 248, 232)
            elif col == 0 or day == 25:
                fill = (176, 36, 32)
            else:
                fill = (38, 42, 48)
            d.text((cx, cy), str(day), fill=fill, font=fn, anchor="mm")
            day += 1
    d.rectangle([24, 594, w - 24, 622], fill=(228, 218, 196))
    d.text((w // 2, 608), "KOTA GEMAH RIPAH  •  JANGAN LUPA BAYAR KOS",
           fill=(98, 72, 48), font=ImageFont.truetype(str(FONT_BOLD), 14), anchor="mm")
    img.save(OUT_TEX)


bpy.ops.wm.read_factory_settings(use_empty=True)
palette = {}
parts = defaultdict(list)
group = "room"

def mat(key, hex_col=None, metallic=0.04, roughness=0.62, emissive=None, image_path=None):
    if key in palette:
        return palette[key]
    m = bpy.data.materials.new(key)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    if image_path:
        tex = m.node_tree.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(str(image_path), check_existing=True)
        m.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    else:
        col = hex_col or key
        rgb = [((int(col[i:i+2], 16) / 255.0) ** 2.2) for i in (0, 2, 4)]
        bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
        m.diffuse_color = (*rgb, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if emissive:
        rgb = [((int(emissive[i:i+2], 16) / 255.0) ** 2.2) for i in (0, 2, 4)]
        bsdf.inputs["Emission Color"].default_value = (*rgb, 1.0)
        bsdf.inputs["Emission Strength"].default_value = 2.0
    palette[key] = m
    return m


def shape(points, faces, mkey, smooth=False, bevel=0.0, segs=3):
    parts[group].append((points, faces, mkey, smooth, bevel, segs))


def box(c, size, mkey, b=0.018, rot=(0, 0, 0), smooth=False, segs=3):
    m = Euler(rot).to_matrix()
    p = [Vector(c) + m @ Vector((i * size[0] / 2, j * size[1] / 2, k * size[2] / 2))
         for k in (-1, 1) for i, j in [(-1, -1), (1, -1), (1, 1), (-1, 1)]]
    shape(p, [(3, 2, 1, 0), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)],
          mkey, smooth, min(b, min(size) * 0.46), segs)


def skin(rows, mkey, caps=True, smooth=True):
    n = len(rows[0])
    p = [v for row in rows for v in row]
    faces = [(j + i, j + (i + 1) % n, j + n + (i + 1) % n, j + n + i)
             for j in range(0, len(p) - n, n) for i in range(n)]
    if caps:
        faces += [tuple(reversed(range(n))), tuple(range(len(p) - n, len(p)))]
    shape(p, faces, mkey, smooth)


def tube(a, b, r0, mkey, n=16, r1=None):
    a, b = Vector(a), Vector(b)
    axis = (b - a).normalized()
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    skin([[c + (u * cos(i * tau / n) + v * sin(i * tau / n)) * r for i in range(n)]
          for c, r in [(a, r0), (b, r1 if r1 is not None else r0)]], mkey)


def ring(center, normal, major_r, minor_r, mkey, seg_maj=28, seg_min=10):
    c = Vector(center)
    axis = Vector(normal).normalized()
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    rows = []
    for i in range(seg_maj + 1):
        a = i * tau / seg_maj
        rad = u * cos(a) + v * sin(a)
        pt = c + rad * major_r
        rows.append([pt + (rad * cos(j * tau / seg_min) + axis * sin(j * tau / seg_min)) * minor_r
                     for j in range(seg_min)])
    skin(rows, mkey, caps=False, smooth=True)


def lathe(center, profile_rz, mkey, n=24):
    cx, cy, cz = center
    rows = [[Vector((cx + r * cos(i * tau / n), cy + r * sin(i * tau / n), cz + z))
             for i in range(n)] for r, z in profile_rz]
    skin(rows, mkey, caps=True, smooth=True)


def build():
    global group
    make_calendar_texture()

    # Palette hangat khas kosan Indonesia
    mat("wall", "d7e1d1", roughness=0.88)
    mat("floor", "d2c5ae", roughness=0.45)
    mat("baseboard", "593b27", roughness=0.58)
    mat("ceiling", "ebe6dc", roughness=0.92)
    mat("wood_dark", "5a351f", roughness=0.50)
    mat("wood_warm", "825132", roughness=0.48)
    mat("brass", "cfa24b", metallic=0.86, roughness=0.28)
    mat("chrome", "c8d2d8", metallic=0.88, roughness=0.22)
    mat("sheet", "efeae0", roughness=0.88)
    mat("blanket", "1f5a6d", roughness=0.86)
    mat("blanket_trim", "d49f4e", roughness=0.82)
    mat("guling", "dfcfb4", roughness=0.85)
    mat("pillow", "f5f2ea", roughness=0.88)
    mat("lamp_base", "345966", roughness=0.28)
    mat("lamp_shade", "ffefc2", roughness=0.80, emissive="ffd98a")
    mat("fan_white", "e6ebec", roughness=0.35)
    mat("fan_blade", "3c9db0", roughness=0.25)
    mat("fan_wire", "9aa8b0", metallic=0.65, roughness=0.34)
    mat("curtain", "c9a87c", roughness=0.90)
    mat("rug", "9c5838", roughness=0.95)
    mat("rug_trim", "dfbe86", roughness=0.92)
    mat("laptop", "2c3138", metallic=0.45, roughness=0.36)
    mat("screen", "5fa8bd", roughness=0.18, emissive="2c7185")
    mat("mug", "ede6d6", roughness=0.28)
    mat("coffee", "331f12", roughness=0.22)
    mat("sandal", "2d6ea3", roughness=0.68)
    mat("basket", "9e7748", roughness=0.85)
    mat("book_a", "8c332d", roughness=0.68)
    mat("book_b", "2f6653", roughness=0.68)
    mat("kalender", image_path=OUT_TEX, roughness=0.72)

    # 1. Room shell + subtle tiled floor + baseboard trim
    group = "room"
    box((0, 0, -0.06), (4.8, 4.2, 0.12), "floor", 0.005)
    box((0, 0, 2.94), (4.8, 4.2, 0.12), "ceiling", 0.005)
    for c, sz in [
        ((0, 2.10, 1.45), (4.8, 0.14, 2.9)),
        ((0, -2.10, 1.45), (4.8, 0.14, 2.9)),
        ((-2.40, 0, 1.45), (0.14, 4.2, 2.9)),
        ((2.40, 0, 1.45), (0.14, 4.2, 2.9)),
    ]:
        box(c, sz, "wall", 0.004)
    # Wood baseboards around floor edge
    for c, sz in [
        ((0, 2.02, 0.06), (4.68, 0.04, 0.12)),
        ((0, -2.02, 0.06), (4.68, 0.04, 0.12)),
        ((-2.32, 0, 0.06), (0.04, 4.08, 0.12)),
        ((2.32, 0, 0.06), (0.04, 4.08, 0.12)),
    ]:
        box(c, sz, "baseboard", 0.008)

    # Window casing + wooden rod + pleated sill on back wall (y_bl = +2.00 -> glTF z = -2.00)
    wx, wy, wz = -0.62, 1.98, 1.72
    box((wx, wy, wz - 0.45), (1.30, 0.16, 0.05), "wood_warm", 0.012)  # sill ledge
    box((wx, wy, wz + 0.44), (1.26, 0.10, 0.06), "wood_warm", 0.010)
    for sx in (-0.59, 0.59):
        box((wx + sx, wy, wz), (0.07, 0.10, 0.90), "wood_warm", 0.010)
    tube((wx - 0.78, wy - 0.09, wz + 0.54), (wx + 0.78, wy - 0.09, wz + 0.54), 0.018, "wood_dark", 12)
    for sx in (-0.79, 0.79):
        lathe((wx + sx, wy - 0.09, wz + 0.54), [(0.032, 0), (0.012, 0)], "brass", 10) if False else box(
            (wx + sx, wy - 0.09, wz + 0.54), (0.05, 0.05, 0.05), "brass", 0.02, smooth=True)

    # Framed Indonesian wall calendar (Blender +Y wall at y = +2.01 -> glTF z = -2.01)
    cx, cy, cz = 1.36, 2.00, 1.66
    box((cx, cy + 0.01, cz), (0.64, 0.035, 0.78), "wood_warm", 0.010)
    shape([(cx - 0.28, cy - 0.012, cz - 0.35), (cx + 0.28, cy - 0.012, cz - 0.35),
           (cx + 0.28, cy - 0.012, cz + 0.35), (cx - 0.28, cy - 0.012, cz + 0.35)],
          [(0, 1, 2, 3)], "kalender", False, 0.0)

    # 2. Cozy sculpted Single Bed (`dipan`) centered at (1.42, 0.58)
    bx, by = 1.42, 0.58
    for lx in (-0.54, 0.54):
        for ly in (-0.92, 0.92):
            tube((bx + lx, by + ly, 0.0), (bx + lx, by + ly, 0.26), 0.042, "wood_dark", 12, 0.052)
    # Rounded wooden bed frame rails
    box((bx, by, 0.28), (1.22, 1.98, 0.14), "wood_warm", 0.028, smooth=True)
    # Slatted headboard with curved top cap & finials
    for sx in (-0.56, 0.56):
        tube((bx + sx, by + 0.98, 0.24), (bx + sx, by + 0.98, 1.06), 0.042, "wood_dark", 12, 0.038)
        box((bx + sx, by + 0.98, 1.08), (0.095, 0.095, 0.075), "wood_dark", 0.032, smooth=True)
    box((bx, by + 0.98, 0.98), (1.14, 0.075, 0.11), "wood_dark", 0.026, smooth=True)
    box((bx, by + 0.98, 0.44), (1.14, 0.065, 0.08), "wood_warm", 0.020, smooth=True)
    for k in range(-4, 5):
        box((bx + k * 0.115, by + 0.98, 0.71), (0.045, 0.032, 0.48), "wood_warm", 0.010, smooth=True)
    # Rounded puffed mattress (top z ≈ 0.50!)
    box((bx, by, 0.41), (1.16, 1.92, 0.18), "sheet", 0.058, smooth=True, segs=4)
    # Draped blanket with curved fold & side overhangs (no hard boxy slab!)
    b_rows = []
    for iy in range(10):
        vy = by - 0.95 + iy * (1.18 / 9.0)
        fold = 0.028 if iy == 9 else 0.0
        pts = []
        for ix in range(13):
            u = ix / 12.0 * 2.0 - 1.0
            vx = bx + u * 0.615
            if abs(u) > 0.90:
                vz = 0.36 + (1.0 - abs(u)) * 1.48
            else:
                vz = 0.516 + 0.014 * cos(u * pi * 0.5) + fold
            pts.append(Vector((vx, vy, vz)))
        b_rows.append(pts)
    skin(b_rows, "blanket", caps=False, smooth=True)
    # Accent gold trim stripe along blanket fold
    box((bx, by + 0.21, 0.538), (1.17, 0.09, 0.022), "blanket_trim", 0.008, smooth=True)
    # Draped back lip along foot edge
    box((bx, by - 0.96, 0.42), (1.20, 0.05, 0.18), "blanket", 0.020, smooth=True)
    # Puffed curved pillow (`bantal`) centered near head
    p_rows = []
    for j in range(11):
        v = j / 10.0 * 2.0 - 1.0
        py = by + 0.70 + v * 0.19
        p_prof = math.sqrt(max(0.0, 1.0 - v * v))
        row = []
        for i in range(16):
            a = i * tau / 16
            rx = cos(a) * 0.33 * (0.90 + 0.10 * p_prof)
            rz = sin(a) * 0.075 * p_prof + (0.018 * p_prof)
            row.append(Vector((bx - 0.04 + rx, py, 0.545 + rz)))
        p_rows.append(row)
    skin(p_rows, "pillow", caps=True, smooth=True)
    # Pinched-end Indonesian bolster (`guling`) resting snugly along inner wall edge
    g_rows = []
    gx, gy, gz = 1.84, 0.62, 0.585
    for j in range(15):
        v = j / 14.0 * 2.0 - 1.0
        r = 0.095 * (1.0 - 0.85 * (abs(v) ** 4.0))
        if abs(v) > 0.88:
            r = 0.032 + 0.020 * (abs(v) - 0.88) / 0.12
        g_rows.append([Vector((gx + r * cos(i * tau / 16), gy + v * 0.46, gz + r * sin(i * tau / 16)))
                       for i in range(16)])
    skin(g_rows, "guling", caps=True, smooth=True)
    for sy in (-0.39, 0.39):
        ring((gx, gy + sy, gz), (0, 1, 0), 0.046, 0.008, "wood_dark", 14, 6)

    # 3. Nightstand (`nakas`) + ceramic bedside dome lamp
    nx, ny = 0.44, 1.56
    for lx in (-0.21, 0.21):
        for ly in (-0.19, 0.19):
            tube((nx + lx, ny + ly, 0.0), (nx + lx, ny + ly, 0.16), 0.022, "wood_dark", 10, 0.028)
    box((nx, ny, 0.35), (0.50, 0.46, 0.38), "wood_warm", 0.022, smooth=True)
    box((nx, ny, 0.555), (0.54, 0.50, 0.036), "wood_dark", 0.015, smooth=True)
    box((nx, ny - 0.232, 0.40), (0.42, 0.024, 0.16), "wood_dark", 0.008, smooth=True)
    box((nx, ny - 0.252, 0.40), (0.042, 0.028, 0.042), "brass", 0.018, smooth=True)
    # Turned ceramic base + flared lampshade
    lathe((nx, ny, 0.573), [
        (0.088, 0.0), (0.095, 0.025), (0.072, 0.07), (0.092, 0.135),
        (0.064, 0.195), (0.032, 0.225), (0.016, 0.265)
    ], "lamp_base", 22)
    lathe((nx, ny, 0.78), [(0.165, 0.0), (0.135, 0.10), (0.092, 0.19)], "lamp_shade", 24)
    # Small book resting on nightstand
    box((nx + 0.14, ny - 0.08, 0.588), (0.14, 0.20, 0.028), "book_a", 0.006, (0, 0, 0.28), smooth=True)

    # 4. Study desk + curved chair + laptop + mug + laundry basket
    dx, dy = -1.52, 1.42
    for lx in (-0.48, 0.48):
        for ly in (-0.22, 0.22):
            tube((dx + lx, dy + ly, 0.0), (dx + lx, dy + ly, 0.72), 0.024, "wood_dark", 10, 0.030)
    box((dx, dy, 0.73), (1.12, 0.56, 0.042), "wood_warm", 0.018, smooth=True)
    box((dx + 0.28, dy - 0.01, 0.62), (0.42, 0.50, 0.16), "wood_dark", 0.015, smooth=True)
    box((dx + 0.28, dy - 0.266, 0.62), (0.04, 0.024, 0.04), "brass", 0.016, smooth=True)
    # Open laptop angled toward chair
    box((dx - 0.12, dy - 0.02, 0.76), (0.34, 0.23, 0.016), "laptop", 0.006, (0, 0, -0.18), smooth=True)
    box((dx - 0.10, dy + 0.10, 0.86), (0.34, 0.014, 0.22), "laptop", 0.006, (-0.22, 0, -0.18), smooth=True)
    box((dx - 0.10, dy + 0.091, 0.86), (0.30, 0.006, 0.19), "screen", 0.002, (-0.22, 0, -0.18))
    # Ceramic coffee mug
    lathe((dx + 0.30, dy - 0.08, 0.751), [(0.042, 0.0), (0.044, 0.092)], "mug", 18)
    lathe((dx + 0.30, dy - 0.08, 0.832), [(0.038, 0.0), (0.038, 0.006)], "coffee", 16)
    # Stacked books on left edge
    box((dx - 0.40, dy + 0.08, 0.765), (0.16, 0.22, 0.028), "book_b", 0.005, (0, 0, 0.15), smooth=True)
    box((dx - 0.40, dy + 0.08, 0.793), (0.14, 0.20, 0.025), "book_a", 0.005, (0, 0, -0.12), smooth=True)
    # Chair tucked neatly at desk
    chx, chy = -1.46, 0.78
    for lx in (-0.18, 0.18):
        for ly in (-0.18, 0.18):
            tube((chx + lx, chy + ly, 0.0), (chx + lx, chy + ly, 0.44), 0.018, "wood_dark", 10)
    box((chx, chy, 0.45), (0.42, 0.42, 0.045), "wood_warm", 0.020, smooth=True)
    for lx in (-0.17, 0.17):
        tube((chx + lx, chy - 0.18, 0.44), (chx + lx, chy - 0.22, 0.88), 0.017, "wood_dark", 10)
    box((chx, chy - 0.21, 0.78), (0.38, 0.036, 0.20), "wood_warm", 0.016, (0.09, 0, 0), smooth=True)
    # Woven basket in corner
    lathe((-2.06, 0.56, 0.0), [(0.16, 0.0), (0.21, 0.40)], "basket", 18)
    ring((-2.06, 0.56, 0.40), (0, 0, 1), 0.21, 0.018, "wood_warm", 18, 8)

    # 5. Soft woven rug (`karpet`) + pair of rubber sandals (`sandal jepit`) beside bed
    box((-0.02, 0.44, 0.010), (1.16, 1.56, 0.020), "rug", 0.010, smooth=True)
    box((-0.02, 0.44, 0.011), (1.02, 1.42, 0.019), "rug_trim", 0.008, smooth=True)
    box((-0.02, 0.44, 0.012), (0.94, 1.34, 0.019), "rug", 0.008, smooth=True)
    for sx, yaw in [(0.56, 0.12), (0.71, -0.08)]:
        box((sx, 0.10, 0.014), (0.105, 0.255, 0.022), "sandal", 0.011, (0, 0, yaw), smooth=True)
        ring((sx, 0.12, 0.036), (0, 1, 0), 0.044, 0.007, "sheet", 12, 6)

    # 6. Animated Oscillating Standing Fan (`FanStand`, `FanHead`, `FanBlades`)
    fx, fy = -0.28, 1.48
    group = "FanStand"
    lathe((fx, fy, 0.0), [(0.21, 0.0), (0.20, 0.035), (0.11, 0.075), (0.055, 0.095)], "fan_white", 26)
    for i, col in enumerate(("fan_blade", "blanket_trim", "book_a")):
        box((fx - 0.045 + i * 0.045, fy - 0.115, 0.068), (0.028, 0.042, 0.018), col, 0.006, smooth=True)
    tube((fx, fy, 0.08), (fx, fy, 0.66), 0.028, "fan_white", 16)
    tube((fx, fy, 0.66), (fx, fy, 1.08), 0.018, "chrome", 16)
    box((fx, fy, 1.09), (0.07, 0.09, 0.09), "fan_white", 0.026, smooth=True)

    group = "FanHead"
    # Motor housing + concentric wire cage (real see-through safety grille!)
    tube((fx, fy + 0.08, 1.13), (fx, fy - 0.07, 1.13), 0.082, "fan_white", 18, 0.064)
    for r in (0.24, 0.18, 0.11, 0.05):
        ring((fx, fy - 0.11, 1.13), (0, 1, 0), r, 0.005, "fan_wire", 28, 6)
    ring((fx, fy - 0.06, 1.13), (0, 1, 0), 0.24, 0.008, "fan_white", 28, 6)
    for k in range(8):
        a = k * tau / 8
        tube((fx, fy - 0.11, 1.13), (fx + 0.24 * cos(a), fy - 0.11, 1.13 + 0.24 * sin(a)), 0.004, "fan_wire", 6)

    group = "FanBlades"
    # Central spinner + 3 curved translucent-blue plastic fan blades
    lathe((fx, fy - 0.09, 1.13), [(0.042, 0.0), (0.038, 0.025)], "fan_white", 14)
    for k in range(3):
        a = k * tau / 3
        bx_c = fx + 0.125 * cos(a)
        bz_c = 1.13 + 0.125 * sin(a)
        box((bx_c, fy - 0.082, bz_c), (0.16, 0.010, 0.078), "fan_blade", 0.005, (0.0, -a, 0.28), smooth=True)

    # 7. Pleated draped curtains (`CurtainL`, `CurtainR`) beside window
    for name, side in (("CurtainL", -1), ("CurtainR", 1)):
        group = name
        cx0 = wx + side * 0.56
        c_rows = []
        for iz in range(10):
            zf = wz + 0.52 - iz * (1.28 / 9.0)
            row = []
            for ix in range(11):
                u = ix / 10.0
                px = cx0 + side * (-0.12 + u * 0.36)
                pleat = 0.032 * sin(u * pi * 5.0)
                py = wy - 0.09 + pleat
                row.append(Vector((px, py, zf)))
            c_rows.append(row)
        skin(c_rows, "curtain", caps=False, smooth=True)

    # Bake every group into separate glTF nodes with correct pivots!
    pivots = {
        "FanHead": Vector((fx, fy, 1.13)),
        "FanBlades": Vector((fx, fy - 0.082, 1.13)),
        "CurtainL": Vector((wx - 0.56, wy - 0.09, wz + 0.52)),
        "CurtainR": Vector((wx + 0.56, wy - 0.09, wz + 0.52)),
    }
    objs = {}
    for label, solids in parts.items():
        bm = bmesh.new()
        mats = []
        for pts, faces, mkey, smooth, b, segs in solids:
            vs = [bm.verts.new(v) for v in pts]
            if mkey not in mats:
                mats.append(mkey)
            mi = mats.index(mkey)
            new_faces = []
            for row in faces:
                f = bm.faces.new([vs[k] for k in row])
                f.material_index = mi
                f.smooth = smooth and len(row) <= 4
                new_faces.append(f)
            if mkey == "kalender" and len(vs) == 4:
                uv_layer = bm.loops.layers.uv.verify()
                coords = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                for loop, uv in zip(new_faces[0].loops, coords):
                    loop[uv_layer].uv = uv
            if b:
                edges = list({e for v in vs for e in v.link_edges})
                res = bmesh.ops.bevel(bm, geom=edges + vs, offset=b, segments=segs, affect='EDGES', clamp_overlap=True)
                for f in res['faces']:
                    f.smooth = True
                    f.material_index = mi
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        center = pivots.get(label, Vector((0, 0, 0)))
        for v in bm.verts:
            v.co -= center
        mesh = bpy.data.meshes.new(label)
        bm.to_mesh(mesh)
        bm.free()
        for mkey in mats:
            mesh.materials.append(palette[mkey])
        obj = bpy.data.objects.new(label, mesh)
        bpy.context.collection.objects.link(obj)
        obj.location = center
        objs[label] = obj

    # Parent FanBlades under FanHead so spinning stays aligned during oscillation!
    if "FanBlades" in objs and "FanHead" in objs:
        fb = objs["FanBlades"]
        fh = objs["FanHead"]
        fb.parent = fh
        fb.location = pivots["FanBlades"] - pivots["FanHead"]

    OUT_MODEL.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(OUT_MODEL),
        export_format="GLB",
        export_animations=False,
        export_yup=True,
        export_cameras=False,
    )
    print(f"Exported {OUT_MODEL} with nodes={list(objs.keys())}")


if __name__ == "__main__":
    build()
