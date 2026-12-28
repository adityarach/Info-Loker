"""Build 7 realistic Indonesian road vehicles in headless Blender 5.0+ using:
1. Unified full-height Catmull-Clark Subdivision Surface (SUBSURF level 2) unibody shells
   with TRUE stepped automotive hood-to-windshield cowls, vertical bumper fascias, crisp
   fender/shoulder creases, and full driver headroom (zero driver head poking through roof).
2. Exact-curvature shell-offset (-0.055m) hollow cabins + Boolean-intersected curved glass
   with dark rubber weatherstrip/frit borders.
3. Exact-curvature recessed multi-element headlamps (dark inner shroud, chrome reflector rings,
   LED projectors, DRL light blades, amber indicators, flush clear lenses), recessed grilles,
   sculpted lower fog-light intakes, and flush LED taillights.
4. Flush stamped-metal door shutlines & hood panel seams, crisp PIL-textured Indonesian
   license plates (`B 1482 KGR`, etc.), contoured wide radial tires, exposed 3D concave alloy
   rims + brake discs + calipers, mirrors, wipers, shark-fin antenna, and hollow RHD interior.
5. NEW 7th vehicle: `mobil_polisi.glb` (Indonesian Polantas patrol car with blue/yellow
   livery stripe + roof blue/red LED rotator lightbar).

Local Blender axes: right +X, forward +Y, up +Z. glTF forward is -Z.
"""
from collections import defaultdict
import math
from math import cos, pi, sin, tau
from pathlib import Path
import bpy
import bmesh
from mathutils import Euler, Vector
from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parents[2] / "apps/info_loker/assets/models/kota"
OUT.mkdir(parents=True, exist_ok=True)

palette = {}
parts = defaultdict(list)
group = "body"

BLACK = "111418"
GLOSS_BLK = "0a0d11"
RUBBER = "15181d"
SEAM = "080a0d"
TYRE = "101216"
WELL = "080a0d"
TRIM = "1e222a"
STEEL = "788290"
ROTOR = "9aa3ad"
CALIPER_RED = "b81c20"
CHROME = "dce4eb"
SILVER = "bfc9d2"
LAMP = "fff8e4"
DRL = "e4f7ff"
BRAKE = "d81c22"
BRAKE_LENS = "brake_lens"
AMBER = "ff9814"
WHITE = "f2f0e8"
POL_BLUE = "0d2f7a"
POL_LIGHT_BLUE = "2272d6"
POL_YELLOW = "e8b814"
STROBE_BLUE = "1874ff"
STROBE_RED = "ff1e24"
INTERIOR = "1b1f27"
LEATHER = "2d323d"
LEATHER_HI = "48505e"
GLASS = "car_glass"
SMOKED = "smoked_glass"
LENS_GLASS = "lens_glass"


def mat(color):
    if color in palette:
        return palette[color]
    if color in (GLASS, SMOKED, LENS_GLASS, BRAKE_LENS):
        m = bpy.data.materials.new(color)
        if color == GLASS:
            alpha, col = 0.27, (0.10, 0.22, 0.32, 1.0)
        elif color == SMOKED:
            alpha, col = 0.64, (0.04, 0.06, 0.09, 1.0)
        elif color == BRAKE_LENS:
            alpha, col = 0.72, (0.74, 0.04, 0.05, 1.0)
        else:
            alpha, col = 0.18, (0.88, 0.94, 1.00, 1.0)
        m.diffuse_color = (*col[:3], alpha)
        m.blend_method = "BLEND"
        m.use_nodes = True
        bsdf = m.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = col
        bsdf.inputs["Metallic"].default_value = 0.08
        bsdf.inputs["Roughness"].default_value = 0.04
        bsdf.inputs["Alpha"].default_value = alpha
        if color == BRAKE_LENS:
            bsdf.inputs["Emission Color"].default_value = (0.78, 0.05, 0.05, 1.0)
            bsdf.inputs["Emission Strength"].default_value = 0.42
        palette[color] = m
        return m
    m = bpy.data.materials.new(color)
    rgb = [((int(color[i:i + 2], 16) / 255.0) ** 2.2) for i in (0, 2, 4)]
    m.diffuse_color = (*rgb, 1.0)
    is_chrome = color in (CHROME, SILVER, STEEL, ROTOR)
    is_light = color in (LAMP, DRL, BRAKE, AMBER, STROBE_BLUE, STROBE_RED)
    is_gloss_blk = color in (GLOSS_BLK,)
    is_matte = color in (TYRE, WELL, BLACK, RUBBER, SEAM, TRIM, INTERIOR, LEATHER, LEATHER_HI)
    m.metallic = (
        0.95 if color == CHROME else
        0.84 if color in (SILVER, ROTOR) else
        0.74 if color == STEEL else
        0.0 if (is_matte or is_light) else
        0.16 if is_gloss_blk else
        0.18
    )
    m.roughness = (
        0.09 if color == CHROME else
        0.19 if color in (SILVER, ROTOR) else
        0.28 if color == STEEL else
        0.08 if is_light else
        0.14 if is_gloss_blk else
        0.92 if color in (TYRE, WELL, RUBBER, SEAM) else
        0.72 if is_matte else
        0.18
    )
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
    bsdf.inputs["Metallic"].default_value = m.metallic
    bsdf.inputs["Roughness"].default_value = m.roughness
    if is_light:
        bsdf.inputs["Emission Color"].default_value = (*rgb, 1.0)
        bsdf.inputs["Emission Strength"].default_value = 2.4 if color in (STROBE_BLUE, STROBE_RED) else (1.1 if color in (DRL, LAMP) else 0.75)
    palette[color] = m
    return m


def make_plate_material(plate_text, bg=(18, 20, 24), fg=(242, 242, 238)):
    """Generate a real crisp textured Indonesian license plate (e.g. `B 1482 KGR · 08.29`)."""
    key = f"Plate_{plate_text}"
    if key in palette:
        return palette[key]
    w, h = 256, 80
    im = Image.new("RGBA", (w, h), (*bg, 255))
    dr = ImageDraw.Draw(im)
    dr.rectangle([4, 4, w - 5, h - 5], outline=fg, width=3)
    try:
        f_big = ImageFont.truetype("arialbd.ttf", 34)
        f_sm = ImageFont.truetype("arialbd.ttf", 14)
    except Exception:
        f_big = ImageFont.load_default()
        f_sm = f_big
    bb = dr.textbbox((0, 0), plate_text, font=f_big)
    tw = bb[2] - bb[0]
    dr.text(((w - tw) // 2, 10), plate_text, fill=fg, font=f_big)
    sub = "08 · 29"
    bb2 = dr.textbbox((0, 0), sub, font=f_sm)
    dr.text(((w - (bb2[2] - bb2[0])) // 2, 54), sub, fill=fg, font=f_sm)

    import numpy as np
    arr = np.asarray(im.transpose(Image.FLIP_TOP_BOTTOM), dtype=np.float32) / 255.0
    bimg = bpy.data.images.new(key, width=w, height=h, alpha=True)
    bimg.pixels.foreach_set(arr.ravel())
    bimg.update()
    bimg.pack()

    m = bpy.data.materials.new(key)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    tex = m.node_tree.nodes.new("ShaderNodeTexImage")
    tex.image = bimg
    m.node_tree.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.35
    bsdf.inputs["Metallic"].default_value = 0.15
    palette[key] = m
    return m


def shape(points, faces, col, smooth=True, bevel=0.0):
    parts[group].append((points, faces, col, smooth, bevel))


def box(c, size, col, b=0.008, rot=(0.0, 0.0, 0.0)):
    m = Euler(rot).to_matrix()
    pts = [
        Vector(c) + m @ Vector((i * size[0] * 0.5, j * size[1] * 0.5, k * size[2] * 0.5))
        for k in (-1, 1)
        for i, j in [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    ]
    faces = [(3, 2, 1, 0), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]
    shape(pts, faces, col, True, min(b, min(size) * 0.34))


def skin(rows, col, caps=True, smooth=True):
    n = len(rows[0])
    pts = [v for row in rows for v in row]
    faces = [(j + i, j + (i + 1) % n, j + n + (i + 1) % n, j + n + i)
             for j in range(0, len(pts) - n, n) for i in range(n)]
    if caps:
        faces += [tuple(reversed(range(n))), tuple(range(len(pts) - n, len(pts)))]
    shape(pts, faces, col, smooth)


def tube(a, b, r, col, n=14, tip=None):
    a, b = Vector(a), Vector(b)
    if (b - a).length < 1e-5:
        return
    axis = (b - a).normalized()
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    skin([[c + (u * cos(i * tau / n) + v * sin(i * tau / n)) * rad for i in range(n)]
          for c, rad in ((a, r), (b, r if tip is None else tip))], col)


def oval(c, size, col, segs=16, rings=10):
    x, y, z = c
    w, d, h = size
    skin([[
        (x + w * cos(a) * cos(b), y + d * sin(a), z + h * cos(a) * sin(b))
        for b in (j * tau / segs for j in range(segs))
    ] for a in (-1.48 + 2.96 * i / rings for i in range(rings + 1))], col)


def strut(a, b, w, d, col, bevel=0.006):
    a, b = Vector(a), Vector(b)
    mid = (a + b) * 0.5
    vec = b - a
    length = vec.length
    if length < 1e-4:
        return
    z_axis = vec.normalized()
    ref = Vector((1.0, 0.0, 0.0)) if abs(z_axis.x) < 0.85 else Vector((0.0, 1.0, 0.0))
    y_axis = z_axis.cross(ref).normalized()
    x_axis = y_axis.cross(z_axis).normalized()
    hx, hy, hz = w * 0.5, d * 0.5, length * 0.5
    pts = [
        mid + x_axis * (sx * hx) + y_axis * (sy * hy) + z_axis * (sz * hz)
        for sz in (-1, 1)
        for sx, sy in [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    ]
    faces = [(3, 2, 1, 0), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]
    shape(pts, faces, col, True, min(bevel, min(w, d) * 0.32))


# ---------------------------------------------------------------------------
# BOOLEAN & EXACT-CURVATURE SHELL HELPERS
# ---------------------------------------------------------------------------
def _bm_to_obj(bm, name, mat_name=None):
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    if mat_name:
        me.materials.append(mat(mat_name))
    obj = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(obj)
    return obj


def _apply_bool(target_obj, cutter_obj, op="DIFFERENCE"):
    mod = target_obj.modifiers.new("_Bool", "BOOLEAN")
    mod.operation = op
    mod.solver = "MANIFOLD"
    mod.object = cutter_obj
    bpy.context.view_layer.objects.active = target_obj
    try:
        bpy.ops.object.modifier_apply(modifier="_Bool")
    except RuntimeError:
        mod.solver = "EXACT"
        bpy.ops.object.modifier_apply(modifier="_Bool")


def _remove_obj(obj):
    me = obj.data
    bpy.data.objects.remove(obj, do_unlink=True)
    if me and me.users == 0:
        bpy.data.meshes.remove(me, do_unlink=True)


def _clone_shell(src_obj, name, normal_offset=0.0, mat_name=None):
    me = src_obj.data.copy()
    me.name = name
    me.materials.clear()
    if mat_name:
        me.materials.append(mat(mat_name))
    obj = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(obj)
    if abs(normal_offset) > 1e-6:
        bm = bmesh.new()
        bm.from_mesh(me)
        bm.normal_update()
        for v in bm.verts:
            v.co += v.normal * normal_offset
        bm.to_mesh(me)
        bm.free()
        me.update()
    return obj


def _make_box_bm(center, size, rot=(0.0, 0.0, 0.0)):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    m = Euler(rot).to_matrix().to_4x4()
    cx, cy, cz = center
    sx, sy, sz = size
    for v in bm.verts:
        p = Vector((v.co.x * sx, v.co.y * sy, v.co.z * sz))
        v.co = (m @ p) + Vector((cx, cy, cz))
    return bm


def _make_prism_x_bm(yz_poly, x0, x1):
    bm = bmesh.new()
    v0 = [bm.verts.new((x0, y, z)) for y, z in yz_poly]
    v1 = [bm.verts.new((x1, y, z)) for y, z in yz_poly]
    n = len(yz_poly)
    bm.faces.new(list(reversed(v0)))
    bm.faces.new(v1)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((v0[i], v0[j], v1[j], v1[i]))
    return bm


def _make_prism_y_bm(xz_poly, y0, y1):
    bm = bmesh.new()
    v0 = [bm.verts.new((x, y0, z)) for x, z in xz_poly]
    v1 = [bm.verts.new((x, y1, z)) for x, z in xz_poly]
    n = len(xz_poly)
    bm.faces.new(list(reversed(v0)))
    bm.faces.new(v1)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((v0[i], v0[j], v1[j], v1[i]))
    return bm


def _make_cyl_y_bm(cx, cz, r, y0, y1, segs=24):
    poly = [(cx + r * cos(tau * i / segs), cz + r * sin(tau * i / segs)) for i in range(segs)]
    return _make_prism_y_bm(poly, y0, y1)


def snap_to_shell(shell_obj, pt, push_out=0.0):
    ok, loc, norm, _ = shell_obj.closest_point_on_mesh(Vector(pt))
    if not ok:
        return Vector(pt)
    return loc + norm * push_out


def slice_flush_patch(ref_shell, cutter_bm, mat_name, thickness=0.008, push_out=0.003):
    outer = _clone_shell(ref_shell, "_PatchOut", normal_offset=push_out, mat_name=mat_name)
    inner = _clone_shell(ref_shell, "_PatchIn", normal_offset=push_out - thickness, mat_name=mat_name)
    _apply_bool(outer, inner, "DIFFERENCE")
    _remove_obj(inner)
    cutter = _bm_to_obj(cutter_bm, "_PatchCut", mat_name)
    _apply_bool(outer, cutter, "INTERSECT")
    _remove_obj(cutter)
    for poly in outer.data.polygons:
        poly.use_smooth = True
    return outer


def carve_recess(body_obj, cutter_bm, recess_mat):
    cutter = _bm_to_obj(cutter_bm, "_RecessCut", recess_mat)
    _apply_bool(body_obj, cutter, "DIFFERENCE")
    _remove_obj(cutter)


def add_panel_seam_line(ref_shell, pts_3d, width=0.005, push_out=0.0015):
    """Trace a continuous matte dark panel shutline flush onto `ref_shell` (zero specular dots!)."""
    snapped = [snap_to_shell(ref_shell, p, push_out) for p in pts_3d]
    for i in range(len(snapped) - 1):
        tube(snapped[i], snapped[i + 1], width * 0.5, SEAM, n=6)


def add_door_shutlines(ref_shell, y_front_seam, y_mid_seam, y_rear_seam, z_sill, z_belt):
    """Add crisp matte front & rear door shutlines + rocker sill accent on both sides."""
    for s in (-1.0, 1.0):
        for ys in (y_front_seam, y_mid_seam, y_rear_seam):
            pts = [(s * 1.25, ys, z_sill + (z_belt - z_sill) * k / 10.0) for k in range(11)]
            add_panel_seam_line(ref_shell, pts, width=0.006, push_out=0.0015)
        # Lower dark rocker molding strip along side skirt
        sill_pts = [snap_to_shell(ref_shell, (s * 1.25, y_rear_seam + (y_front_seam - y_rear_seam) * k / 10.0, z_sill + 0.02), 0.004)
                    for k in range(11)]
        for k in range(10):
            strut(sill_pts[k], sill_pts[k + 1], 0.018, 0.036, BLACK, 0.003)


def add_hood_seam(ref_shell, y_cowl, y_front, hw_cowl, hw_front, z_hood):
    """Crisp matte hood shutline framing left/right hood edges and front hood brow."""
    for s in (-1.0, 1.0):
        pts = [
            (s * (hw_cowl + (hw_front - hw_cowl) * k / 8.0),
             y_cowl + (y_front - y_cowl) * k / 8.0,
             z_hood + 0.35)
            for k in range(9)
        ]
        add_panel_seam_line(ref_shell, pts, width=0.006, push_out=0.0015)
    brow_pts = [(-hw_front + 2.0 * hw_front * k / 10.0, y_front, z_hood + 0.25) for k in range(11)]
    add_panel_seam_line(ref_shell, brow_pts, width=0.006, push_out=0.0015)


# ---------------------------------------------------------------------------
# UNIFIED FULL-HEIGHT SUBSURF AUTOMOTIVE UNIBODY
# ---------------------------------------------------------------------------
def build_unified_unibody(
    stations,
    paint,
    wheel_x, wy_f, wy_r, wr, w_thick,
    subsurf_levels=2,
    arch_extra=0.056,
    arch_col=None,
    square_arch=False,
    end_crease=0.72,
    belt_crease=0.58,
    roof_crease=0.48,
):
    bm = bmesh.new()
    rings = []
    for st in stations:
        y = st["y"]
        zb, zm, zs, zr, zt = st["zb"], st["zm"], st["zs"], st["zr"], st["zt"]
        wb, wm, ws, wtop = st["wb"], st["wm"], st["ws"], st["wr"]
        bow = st.get("bow", 0.0)
        sgn_bow = 1.0 if y < 0 else -1.0
        wmax = max(wb, wm, ws, wtop, 0.1)

        def pt(x, z, bow_scale=1.0):
            u = (abs(x) / wmax) ** 2
            return (x, y + sgn_bow * bow * bow_scale * u, z)

        coords = [
            pt(0.0, zb, 0.85),
            pt(wb * 0.68, zb + 0.010, 0.90),
            pt(wb, zb + 0.050, 0.95),
            pt(wm, zm, 1.00),
            pt(ws, zs, 0.96),
            pt(wtop, zr, 0.88),
            pt(wtop * 0.54, zt - 0.008, 0.72),
            pt(0.0, zt, 0.65),
            pt(-wtop * 0.54, zt - 0.008, 0.72),
            pt(-wtop, zr, 0.88),
            pt(-ws, zs, 0.96),
            pt(-wm, zm, 1.00),
            pt(-wb, zb + 0.050, 0.95),
            pt(-wb * 0.68, zb + 0.010, 0.90),
        ]
        rings.append([bm.verts.new(c) for c in coords])

    n_ring = len(rings[0])
    for r_i in range(len(rings) - 1):
        r0, r1 = rings[r_i], rings[r_i + 1]
        for k in range(n_ring):
            kn = (k + 1) % n_ring
            bm.faces.new((r0[k], r0[kn], r1[kn], r1[k]))

    for end_idx, flip in ((0, True), (-1, False)):
        st = stations[end_idx]
        ring = rings[end_idx]
        zc = (st["zb"] + st["zt"]) * 0.50
        yc = st["y"] + (0.018 if end_idx == -1 else -0.018)
        inner = []
        for v in ring:
            p = Vector((v.co.x * 0.74, yc, zc + (v.co.z - zc) * 0.74))
            inner.append(bm.verts.new(p))
        center_v = bm.verts.new((0.0, yc + (0.006 if end_idx == -1 else -0.006), zc))
        for k in range(n_ring):
            kn = (k + 1) % n_ring
            if flip:
                bm.faces.new((ring[kn], ring[k], inner[k], inner[kn]))
                bm.faces.new((inner[kn], inner[k], center_v))
            else:
                bm.faces.new((ring[k], ring[kn], inner[kn], inner[k]))
                bm.faces.new((inner[k], inner[kn], center_v))

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    for f in bm.faces:
        f.smooth = True

    mesh = bpy.data.meshes.new("_UnifiedBody")
    bm.to_mesh(mesh)
    bm.free()

    crease_attr = mesh.attributes.new(name="crease_edge", type="FLOAT", domain="EDGE")
    belt_verts, sill_verts, roof_verts = set(), set(), set()
    end_verts = set(range(0, n_ring)) | set(range((len(stations) - 1) * n_ring, len(stations) * n_ring))
    for r_i in range(len(stations)):
        base = r_i * n_ring
        sill_verts.update((base + 2, base + 12))
        belt_verts.update((base + 4, base + 10))
        roof_verts.update((base + 5, base + 9))
    creases = [0.0] * len(mesh.edges)
    for ei, e in enumerate(mesh.edges):
        v0, v1 = e.vertices[0], e.vertices[1]
        if v0 in belt_verts and v1 in belt_verts:
            creases[ei] = belt_crease
        elif v0 in roof_verts and v1 in roof_verts:
            creases[ei] = roof_crease
        elif v0 in sill_verts and v1 in sill_verts:
            creases[ei] = 0.52
        elif v0 in end_verts and v1 in end_verts:
            creases[ei] = end_crease
    crease_attr.data.foreach_set("value", creases)

    mesh.materials.append(mat(paint))
    body_obj = bpy.data.objects.new("_UnifiedBody", mesh)
    bpy.context.collection.objects.link(body_obj)

    sub = body_obj.modifiers.new("Subsurf", "SUBSURF")
    sub.levels = subsurf_levels
    sub.render_levels = subsurf_levels
    bpy.context.view_layer.objects.active = body_obj
    bpy.ops.object.modifier_apply(modifier="Subsurf")

    ref_shell = _clone_shell(body_obj, "_RefShell", 0.0, paint)

    # Cut 4 circular or trapezoidal wheel-arch wells
    r_arch = wr + arch_extra
    arch_bm = bmesh.new()
    for sx in (-wheel_x, wheel_x):
        side = math.copysign(1.0, sx)
        x_in = sx - side * (w_thick + 0.16)
        x_out = sx + side * (w_thick + 0.45)
        for wy in (wy_r, wy_f):
            if square_arch:
                prof = [
                    (wy - r_arch * 1.06, -0.05),
                    (wy - r_arch * 1.02, wr + r_arch * 0.42),
                    (wy - r_arch * 0.60, wr + r_arch * 0.98),
                    (wy + r_arch * 0.60, wr + r_arch * 0.98),
                    (wy + r_arch * 1.02, wr + r_arch * 0.42),
                    (wy + r_arch * 1.06, -0.05),
                ]
            else:
                prof = [(wy - r_arch * 1.04, -0.05)]
                segs = 28
                for k in range(segs + 1):
                    a = pi - pi * k / segs
                    prof.append((wy + r_arch * cos(a), wr + r_arch * sin(a)))
                prof.append((wy + r_arch * 1.04, -0.05))
            v_in = [arch_bm.verts.new((x_in, yy, zz)) for yy, zz in prof]
            v_out = [arch_bm.verts.new((x_out, yy, zz)) for yy, zz in prof]
            np = len(prof)
            arch_bm.faces.new(list(reversed(v_in)))
            arch_bm.faces.new(v_out)
            for k in range(np):
                kn = (k + 1) % np
                arch_bm.faces.new((v_in[k], v_in[kn], v_out[kn], v_out[k]))
    carve_recess(body_obj, arch_bm, WELL)

    flare_col = arch_col or paint
    for sx in (-wheel_x, wheel_x):
        side = math.copysign(1.0, sx)
        for wy in (wy_r, wy_f):
            if square_arch:
                x0 = sx - side * (w_thick + 0.04)
                x1 = sx + side * (w_thick + 0.145)
                pts_a = [
                    (wy - r_arch * 1.06, wr - 0.12),
                    (wy - r_arch * 1.00, wr + r_arch * 0.44),
                    (wy - r_arch * 0.60, wr + r_arch * 0.99),
                    (wy + r_arch * 0.60, wr + r_arch * 0.99),
                    (wy + r_arch * 1.00, wr + r_arch * 0.44),
                    (wy + r_arch * 1.06, wr - 0.12),
                ]
                for idx in range(len(pts_a) - 1):
                    y0, z0 = pts_a[idx]
                    y1, z1 = pts_a[idx + 1]
                    strut(((x0 + x1) * 0.5, y0, z0), ((x0 + x1) * 0.5, y1, z1),
                          abs(x1 - x0), 0.072, flare_col, 0.014)
            else:
                segs = 22
                lip_in = sx + side * (w_thick - 0.03)
                lip_out = sx + side * (w_thick + 0.032)
                rows = []
                for k in range(segs + 1):
                    a = 0.06 + (pi - 0.12) * k / segs
                    ca, sa = cos(a), sin(a)
                    r0, r1 = r_arch - 0.004, r_arch + 0.032
                    rows.append([
                        (lip_in, wy + r0 * ca, wr + r0 * sa),
                        (lip_out, wy + r0 * ca, wr + r0 * sa),
                        (lip_out - side * 0.014, wy + r1 * ca, wr + r1 * sa),
                        (lip_in, wy + r1 * ca, wr + r1 * sa),
                    ])
                skin(rows, flare_col, caps=False, smooth=True)

    return body_obj, ref_shell


def carve_cabin_and_windows(
    body_obj,
    ref_shell,
    *,
    cabin_y_rear, cabin_y_front, cabin_hw, floor_z, roof_z,
    ws_y_bot, ws_y_top, ws_z_bot, ws_z_top, ws_hw_bot, ws_hw_top,
    rw_y_bot, rw_y_top, rw_z_bot, rw_z_top, rw_hw_bot, rw_hw_top,
    side_wins,
    mirror_pos,
    paint,
    door_handles_y,
    chrome_belt_span=None,
    black_b_pillar=None,
    black_roof_span=None,
    shark_fin_y=None,
):
    extra_objs = []

    # Exact -0.055m offset inner cabin hull -> mathematically solid 5.5cm roof & pillars!
    inner_hull = _clone_shell(ref_shell, "_CabHull", normal_offset=-0.055, mat_name=INTERIOR)
    cab_clip = _bm_to_obj(
        _make_box_bm(
            (0.0, (cabin_y_front + cabin_y_rear) * 0.5, (floor_z + roof_z) * 0.5),
            (cabin_hw * 2.4, cabin_y_front - cabin_y_rear, roof_z - floor_z),
        ),
        "_CabClip",
        INTERIOR,
    )
    _apply_bool(inner_hull, cab_clip, "INTERSECT")
    _remove_obj(cab_clip)
    _apply_bool(body_obj, inner_hull, "DIFFERENCE")
    _remove_obj(inner_hull)

    # Front windshield opening + exact-curvature front glass
    ws_poly = [(-ws_hw_bot, ws_z_bot), (ws_hw_bot, ws_z_bot), (ws_hw_top, ws_z_top), (-ws_hw_top, ws_z_top)]
    ws_y0, ws_y1 = min(ws_y_top, ws_y_bot) - 0.35, max(ws_y_top, ws_y_bot) + 0.55
    carve_recess(body_obj, _make_prism_y_bm(ws_poly, ws_y0, ws_y1), RUBBER)
    extra_objs.append(slice_flush_patch(ref_shell, _make_prism_y_bm(ws_poly, ws_y0, ws_y1), GLASS, 0.010, -0.012))

    # Rear window opening + exact-curvature rear glass
    rw_poly = [(-rw_hw_bot, rw_z_bot), (rw_hw_bot, rw_z_bot), (rw_hw_top, rw_z_top), (-rw_hw_top, rw_z_top)]
    rw_y0, rw_y1 = min(rw_y_top, rw_y_bot) - 0.55, max(rw_y_top, rw_y_bot) + 0.35
    carve_recess(body_obj, _make_prism_y_bm(rw_poly, rw_y0, rw_y1), RUBBER)
    extra_objs.append(slice_flush_patch(ref_shell, _make_prism_y_bm(rw_poly, rw_y0, rw_y1), SMOKED, 0.010, -0.012))

    # Side windows + exact-curvature flush glass
    for yz_poly, is_rear in side_wins:
        g_mat = SMOKED if is_rear else GLASS
        for side in (-1.0, 1.0):
            x0, x1 = (0.35, 1.40) if side > 0 else (-1.40, -0.35)
            carve_recess(body_obj, _make_prism_x_bm(yz_poly, x0, x1), RUBBER)
            extra_objs.append(slice_flush_patch(ref_shell, _make_prism_x_bm(yz_poly, x0, x1), g_mat, 0.010, -0.012))

    if black_b_pillar:
        by, bw, bz0, bz1 = black_b_pillar
        b_poly = [(by - bw * 0.5, bz0), (by + bw * 0.5, bz0), (by + bw * 0.46, bz1), (by - bw * 0.46, bz1)]
        for side in (-1.0, 1.0):
            x0, x1 = (0.45, 1.35) if side > 0 else (-1.35, -0.45)
            extra_objs.append(slice_flush_patch(ref_shell, _make_prism_x_bm(b_poly, x0, x1), GLOSS_BLK, 0.008, 0.003))

    if black_roof_span:
        ry0, ry1, rz = black_roof_span
        roof_cut = _make_box_bm((0.0, (ry0 + ry1) * 0.5, rz + 0.45), (2.4, ry1 - ry0, 0.90))
        extra_objs.append(slice_flush_patch(ref_shell, roof_cut, GLOSS_BLK, 0.010, 0.004))

    # Dual windshield wipers parked cleanly along cowl
    for sx_a, sx_b in ((-0.54, -0.04), (0.04, 0.54)):
        pa = snap_to_shell(ref_shell, (sx_a, ws_y_bot + 0.03, ws_z_bot - 0.01), 0.016)
        pb = snap_to_shell(ref_shell, (sx_b, ws_y_bot - 0.03, ws_z_bot + 0.03), 0.016)
        strut(pa, pb, 0.018, 0.014, BLACK, 0.004)

    # Sculpted aerodynamic wing mirrors with amber LED repeater strips
    mx, my, mz = mirror_pos
    for s in (-1.0, 1.0):
        base = snap_to_shell(ref_shell, (s * (mx - 0.05), my, mz - 0.02), -0.010)
        tip = Vector((s * (mx + 0.145), my - 0.04, mz + 0.045))
        strut(base, tip, 0.036, 0.038, GLOSS_BLK, 0.008)
        oval(tip, (0.092, 0.056, 0.054), paint)
        box((tip.x, tip.y + 0.048, tip.z), (0.072, 0.012, 0.014), AMBER, 0.003)
        box((tip.x, tip.y - 0.050, tip.z), (0.078, 0.008, 0.042), SILVER, 0.003)

    # Flush sculpted door handles snapped right onto the door skin
    for dy, dz in door_handles_y:
        for s in (-1.0, 1.0):
            hp = snap_to_shell(ref_shell, (s * 1.15, dy, dz), 0.011)
            box(hp, (0.028, 0.145, 0.030), CHROME if chrome_belt_span else paint, 0.008)
            box((hp.x - s * 0.008, hp.y, hp.z), (0.016, 0.115, 0.044), GLOSS_BLK, 0.004)

    if chrome_belt_span:
        cy0, cy1, _cx, cz = chrome_belt_span
        for s in (-1.0, 1.0):
            pts = [snap_to_shell(ref_shell, (s * 1.25, cy0 + (cy1 - cy0) * k / 8.0, cz), 0.007) for k in range(9)]
            for k in range(8):
                strut(pts[k], pts[k + 1], 0.014, 0.020, CHROME, 0.004)

    if shark_fin_y is not None:
        p_ant = snap_to_shell(ref_shell, (0.0, shark_fin_y, roof_z + 0.30), 0.0)
        strut(p_ant + Vector((0.0, 0.06, 0.0)), p_ant + Vector((0.0, -0.05, 0.068)), 0.028, 0.055, paint, 0.008)

    for poly in body_obj.data.polygons:
        poly.use_smooth = True
    return extra_objs


def add_flush_headlamp(body_obj, ref_shell, extra_objs, x_in, x_out, z_bot, z_top, y_front,
                       skew_z=0.04, drl_bottom=True, round_halo=False):
    for s in (-1.0, 1.0):
        if round_halo:
            cx, cz = s * (x_in + x_out) * 0.5, (z_bot + z_top) * 0.5
            r = (x_out - x_in) * 0.5
            carve_recess(body_obj, _make_cyl_y_bm(cx, cz, r, y_front - 0.11, y_front + 0.35, 22), GLOSS_BLK)
            extra_objs.append(slice_flush_patch(ref_shell, _make_cyl_y_bm(cx, cz, r * 0.96, y_front - 0.14, y_front + 0.35, 22), LENS_GLASS, 0.008, 0.002))
            p = snap_to_shell(ref_shell, (cx, y_front + 0.3, cz), -0.032)
            tube((p.x, p.y - 0.025, p.z), (p.x, p.y + 0.010, p.z), r * 0.88, DRL, 22)
            tube((p.x, p.y - 0.020, p.z), (p.x, p.y + 0.015, p.z), r * 0.72, GLOSS_BLK, 20)
            oval((p.x, p.y + 0.012, p.z), (r * 0.42, 0.024, r * 0.42), LAMP)
            continue

        xa, xb = (s * x_in, s * x_out) if s > 0 else (s * x_out, s * x_in)
        if s > 0:
            xz = [(xa, z_bot), (xb, z_bot + skew_z), (xb, z_top + skew_z), (xa, z_top)]
        else:
            xz = [(xa, z_bot + skew_z), (xb, z_bot), (xb, z_top), (xa, z_top + skew_z)]
        p_in = snap_to_shell(ref_shell, (s * x_in, y_front + 0.5, (z_bot + z_top) * 0.5), 0.0)
        p_out = snap_to_shell(ref_shell, (s * x_out, y_front + 0.5, (z_bot + z_top) * 0.5), 0.0)
        y_back = min(p_in.y, p_out.y) - 0.085
        y_hi = max(p_in.y, p_out.y) + 0.30

        carve_recess(body_obj, _make_prism_y_bm(xz, y_back, y_hi), GLOSS_BLK)
        extra_objs.append(slice_flush_patch(ref_shell, _make_prism_y_bm(xz, y_back - 0.02, y_hi), LENS_GLASS, 0.008, 0.002))

        for frac, rad in ((0.28, 0.034), (0.68, 0.040)):
            px = s * (x_in + (x_out - x_in) * frac)
            pz = (z_bot + z_top) * 0.5 + skew_z * frac
            p = snap_to_shell(ref_shell, (px, y_hi, pz), -0.042)
            oval(p, (rad * 1.15, 0.024, rad * 1.15), CHROME)
            oval(p + Vector((0.0, 0.012, 0.0)), (rad * 0.85, 0.020, rad * 0.85), LAMP)
        z_drl = (z_bot + 0.018) if drl_bottom else (z_top - 0.018)
        p0 = snap_to_shell(ref_shell, (s * (x_in + 0.015), y_hi, z_drl), -0.022)
        p1 = snap_to_shell(ref_shell, (s * (x_out - 0.015), y_hi, z_drl + skew_z * 0.85), -0.022)
        strut(p0, p1, 0.018, 0.018, DRL, 0.004)
        pa = snap_to_shell(ref_shell, (s * (x_out - 0.024), y_hi, z_top + skew_z - 0.024), -0.028)
        oval(pa, (0.024, 0.016, 0.020), AMBER)


def add_flush_taillamp(body_obj, ref_shell, extra_objs, x_in, x_out, z_bot, z_top, y_rear,
                       full_bar=False, vertical_col=False):
    if full_bar:
        xz = [(-x_out, z_bot), (x_out, z_bot), (x_out, z_top), (-x_out, z_top)]
        p_c = snap_to_shell(ref_shell, (0.0, y_rear - 0.5, (z_bot + z_top) * 0.5), 0.0)
        p_e = snap_to_shell(ref_shell, (x_out, y_rear - 0.5, (z_bot + z_top) * 0.5), 0.0)
        y_hi, y_lo = max(p_c.y, p_e.y) + 0.075, min(p_c.y, p_e.y) - 0.30
        carve_recess(body_obj, _make_prism_y_bm(xz, y_lo, y_hi), GLOSS_BLK)
        extra_objs.append(slice_flush_patch(ref_shell, _make_prism_y_bm(xz, y_lo, y_hi + 0.02), BRAKE_LENS, 0.010, 0.003))
        pts = [snap_to_shell(ref_shell, (x_out * (-0.94 + 1.88 * k / 10), y_lo, (z_bot + z_top) * 0.5), -0.018)
               for k in range(11)]
        for k in range(10):
            strut(pts[k], pts[k + 1], 0.016, 0.022, BRAKE, 0.004)
        return

    for s in (-1.0, 1.0):
        xa, xb = (s * x_in, s * x_out) if s > 0 else (s * x_out, s * x_in)
        xz = [(xa, z_bot), (xb, z_bot), (xb, z_top), (xa, z_top)]
        p_in = snap_to_shell(ref_shell, (s * x_in, y_rear - 0.5, (z_bot + z_top) * 0.5), 0.0)
        p_out = snap_to_shell(ref_shell, (s * x_out, y_rear - 0.5, (z_bot + z_top) * 0.5), 0.0)
        y_hi, y_lo = max(p_in.y, p_out.y) + 0.075, min(p_in.y, p_out.y) - 0.30
        carve_recess(body_obj, _make_prism_y_bm(xz, y_lo, y_hi), GLOSS_BLK)
        extra_objs.append(slice_flush_patch(ref_shell, _make_prism_y_bm(xz, y_lo, y_hi + 0.02), BRAKE_LENS, 0.010, 0.003))
        pm = snap_to_shell(ref_shell, (s * (x_in + x_out) * 0.5, y_lo, (z_bot + z_top) * 0.5), -0.022)
        if vertical_col:
            strut(pm + Vector((0, 0, -(z_top - z_bot) * 0.35)), pm + Vector((0, 0, (z_top - z_bot) * 0.35)),
                  0.036, 0.018, BRAKE, 0.005)
        else:
            p0 = snap_to_shell(ref_shell, (s * (x_in + 0.02), y_lo, (z_bot + z_top) * 0.5 + 0.015), -0.022)
            p1 = snap_to_shell(ref_shell, (s * (x_out - 0.02), y_lo, (z_bot + z_top) * 0.5 + 0.015), -0.022)
            strut(p0, p1, 0.020, 0.028, BRAKE, 0.005)
        pr = snap_to_shell(ref_shell, (s * (x_in + 0.05), y_lo, z_bot + 0.032), -0.022)
        box(pr, (0.075, 0.016, 0.028), DRL, 0.004)


def add_flush_grille(body_obj, ref_shell, hw_bot, hw_top, z_bot, z_top, y_front, depth=0.075,
                     slats=3, slat_col=TRIM, vertical_slots=0, chrome_frame=False, armor_grid=False):
    xz = [(-hw_bot, z_bot), (hw_bot, z_bot), (hw_top, z_top), (-hw_top, z_top)]
    p_c = snap_to_shell(ref_shell, (0.0, y_front + 0.5, (z_bot + z_top) * 0.5), 0.0)
    p_e = snap_to_shell(ref_shell, (max(hw_bot, hw_top), y_front + 0.5, (z_bot + z_top) * 0.5), 0.0)
    y_back, y_hi = min(p_c.y, p_e.y) - depth, max(p_c.y, p_e.y) + 0.30
    carve_recess(body_obj, _make_prism_y_bm(xz, y_back, y_hi), GLOSS_BLK)

    if armor_grid:
        for row in range(6):
            u = (row + 0.5) / 6.0
            z = z_bot + (z_top - z_bot) * u
            hw = hw_bot + (hw_top - hw_bot) * u
            for ci in range(-3, 4):
                x = ci * (hw * 0.27)
                p = snap_to_shell(ref_shell, (x, y_hi, z), -0.024)
                box(p, (hw * 0.21, 0.022, (z_top - z_bot) * 0.088), CHROME, 0.005)
    elif vertical_slots > 0:
        for i in range(vertical_slots):
            frac = (i + 0.5) / vertical_slots * 2.0 - 1.0
            x = frac * hw_top * 0.88
            p0 = snap_to_shell(ref_shell, (x, y_hi, z_bot + 0.025), -0.022)
            p1 = snap_to_shell(ref_shell, (x, y_hi, z_top - 0.025), -0.022)
            strut(p0, p1, 0.024, 0.020, slat_col, 0.005)
    elif slats > 0:
        for s_i in range(slats):
            u = (s_i + 1) / (slats + 1)
            z = z_bot + (z_top - z_bot) * u
            hw = (hw_bot + (hw_top - hw_bot) * u) * 0.94
            pts = [snap_to_shell(ref_shell, (-hw + 2.0 * hw * k / 6, y_hi, z), -0.024) for k in range(7)]
            for k in range(6):
                strut(pts[k], pts[k + 1], 0.018, 0.018, slat_col, 0.004)

    if chrome_frame:
        for z_bar, hw in ((z_bot + 0.008, hw_bot), (z_top - 0.008, hw_top)):
            pts = [snap_to_shell(ref_shell, (-hw + 2.0 * hw * k / 6, y_hi, z_bar), -0.004) for k in range(7)]
            for k in range(6):
                strut(pts[k], pts[k + 1], 0.020, 0.020, CHROME, 0.005)


def add_textured_plates(ref_shell, extra_objs, plate_text, z_front, z_rear,
                        bg=(18, 20, 24), fg=(242, 242, 238), y_override=None):
    """Attach crisp UV-mapped Indonesian license plates front & rear."""
    pmat = make_plate_material(plate_text, bg, fg)
    for tag, z_pos, sgn in (("F", z_front, 1.0), ("R", z_rear, -1.0)):
        if y_override is not None:
            p = Vector((0.0, y_override[0 if sgn > 0 else 1], z_pos))
        else:
            p = snap_to_shell(ref_shell, (0.0, sgn * 3.4, z_pos), 0.011)
        bm = bmesh.new()
        uv_layer = bm.loops.layers.uv.new("UVMap")
        hw, hh = 0.215, 0.062
        if sgn > 0:
            # Front plate faces +Y: standing in front looking -Y, viewer-left is +X, viewer-right is -X!
            coords = [(hw, 0, -hh), (-hw, 0, -hh), (-hw, 0, hh), (hw, 0, hh)]
            uvs = [(0, 0), (1, 0), (1, 1), (0, 1)]
        else:
            # Rear plate faces -Y: standing behind looking +Y, viewer-left is -X, viewer-right is +X!
            coords = [(-hw, 0, -hh), (hw, 0, -hh), (hw, 0, hh), (-hw, 0, hh)]
            uvs = [(0, 0), (1, 0), (1, 1), (0, 1)]
        verts = [bm.verts.new(Vector(c) + p) for c in coords]
        f = bm.faces.new(verts)
        for loop, uv in zip(f.loops, uvs):
            loop[uv_layer].uv = uv
        me = bpy.data.meshes.new(f"_Plate_{tag}")
        bm.to_mesh(me)
        bm.free()
        me.materials.append(pmat)
        obj = bpy.data.objects.new(f"_Plate_{tag}", me)
        bpy.context.collection.objects.link(obj)
        extra_objs.append(obj)
        # Backing frame
        box(p - Vector((0.0, sgn * 0.006, 0.0)), (0.44, 0.012, 0.132), BLACK, 0.003)


def wheel(x, y, radius, half_w, spokes=5, caliper_col=CALIPER_RED, rim_col=SILVER):
    global group
    saved = group
    group = f"Wheel_{x:.3f}_{y:.3f}_{radius:.3f}"
    side = math.copysign(1.0, x)
    segs = 28
    rim_r = radius * 0.62
    prof = [
        (rim_r, -half_w * 0.86),
        (rim_r + (radius - rim_r) * 0.48, -half_w * 1.03),
        (radius - 0.018, -half_w * 0.94),
        (radius, -half_w * 0.72),
        (radius, half_w * 0.72),
        (radius - 0.018, half_w * 0.94),
        (rim_r + (radius - rim_r) * 0.48, half_w * 1.03),
        (rim_r, half_w * 0.86),
    ]
    rows = []
    for i in range(segs + 1):
        a = tau * i / segs
        ca, sa = cos(a), sin(a)
        rows.append([(x + dx, y + r * ca, radius + r * sa) for r, dx in prof])
    skin(rows, TYRE, caps=False, smooth=True)

    barrel_out = x + side * half_w * 0.90
    barrel_mid = x + side * half_w * 0.48
    barrel_in = x - side * half_w * 0.72
    drum_end = x + side * half_w * 0.06
    tube((barrel_in, y, radius), (drum_end, y, radius), rim_r * 0.94, GLOSS_BLK, 24)
    wall_rows = []
    for i in range(segs + 1):
        a = tau * i / segs
        ca, sa = cos(a), sin(a)
        wall_rows.append([
            (drum_end, y + rim_r * 0.95 * ca, radius + rim_r * 0.95 * sa),
            (barrel_out, y + rim_r * 0.95 * ca, radius + rim_r * 0.95 * sa),
            (barrel_out, y + rim_r * 0.88 * ca, radius + rim_r * 0.88 * sa),
            (drum_end, y + rim_r * 0.88 * ca, radius + rim_r * 0.88 * sa),
        ])
    skin(wall_rows, rim_col, caps=False, smooth=True)

    rotor_x = x + side * half_w * 0.14
    tube((rotor_x - side * 0.018, y, radius), (rotor_x + side * 0.018, y, radius), rim_r * 0.74, ROTOR, 20)
    cal_a = 0.40 if y > 0 else pi - 0.40
    box((rotor_x + side * 0.020, y + rim_r * 0.56 * cos(cal_a), radius + rim_r * 0.56 * sin(cal_a)),
        (0.044, 0.075, 0.105), caliper_col, 0.010)

    tube((barrel_mid - side * 0.03, y, radius), (barrel_mid + side * 0.025, y, radius), rim_r * 0.28, rim_col, 16)
    tube((barrel_mid + side * 0.024, y, radius), (barrel_mid + side * 0.032, y, radius), rim_r * 0.16, GLOSS_BLK, 14)
    for k in range(spokes):
        a = tau * k / spokes
        for sgn in (-1, 1):
            a_out = a + sgn * (0.14 if spokes <= 6 else 0.07)
            p_hub = (barrel_mid + side * 0.008, y + rim_r * 0.22 * cos(a), radius + rim_r * 0.22 * sin(a))
            p_rim = (barrel_out - side * 0.010, y + rim_r * 0.88 * cos(a_out), radius + rim_r * 0.88 * sin(a_out))
            strut(p_hub, p_rim, 0.022, 0.026, rim_col, 0.005)
    group = saved


def add_interior(seat_z=0.46, dash_y=0.78, bench_y=-0.72, width=1.34):
    hw = width * 0.5
    box((0.0, dash_y, seat_z + 0.34), (width, 0.38, 0.22), INTERIOR, 0.024)
    box((0.0, dash_y - 0.12, seat_z + 0.46), (0.30, 0.04, 0.15), GLOSS_BLK, 0.008)
    box((0.0, dash_y - 0.14, seat_z + 0.46), (0.26, 0.01, 0.11), DRL, 0.003)
    box((0.0, dash_y - 0.32, seat_z + 0.10), (0.24, 0.62, 0.22), TRIM, 0.018)
    sx = hw * 0.54
    sw = Vector((sx, dash_y - 0.24, seat_z + 0.40))
    tube((sx, dash_y - 0.04, seat_z + 0.33), sw, 0.032, BLACK, 10)
    ring_pts = [sw + Vector((0.155 * cos(a), -0.055 * sin(a), 0.155 * sin(a)))
                for a in (i * tau / 18 for i in range(18))]
    for i in range(18):
        tube(ring_pts[i], ring_pts[(i + 1) % 18], 0.016, BLACK, 8)
    oval(sw, (0.062, 0.030, 0.056), TRIM)
    for side in (-1, 1):
        cx = side * sx
        box((cx, dash_y - 0.62, seat_z + 0.05), (0.48, 0.46, 0.12), LEATHER, 0.024)
        box((cx, dash_y - 0.84, seat_z + 0.38), (0.46, 0.13, 0.56), LEATHER, 0.024, (-0.18, 0, 0))
        box((cx, dash_y - 0.90, seat_z + 0.72), (0.23, 0.09, 0.17), LEATHER_HI, 0.022, (-0.12, 0, 0))
    box((0.0, bench_y, seat_z + 0.06), (width - 0.06, 0.46, 0.13), LEATHER, 0.024)
    box((0.0, bench_y - 0.22, seat_z + 0.38), (width - 0.06, 0.13, 0.52), LEATHER, 0.024, (-0.15, 0, 0))
    for hx in (-hw * 0.55, 0.0, hw * 0.55):
        box((hx, bench_y - 0.26, seat_z + 0.70), (0.21, 0.08, 0.15), LEATHER_HI, 0.018)


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    palette.clear()
    parts.clear()


def _mesh_from_shapes(name, items):
    bm = bmesh.new()
    mats = []
    for points, faces, col, smooth, bevel in items:
        m = mat(col)
        if m not in mats:
            mats.append(m)
        mi = mats.index(m)
        sub = bmesh.new()
        verts = [sub.verts.new(p) for p in points]
        for face in faces:
            try:
                f = sub.faces.new([verts[i] for i in face])
                f.material_index = mi
                f.smooth = smooth
            except ValueError:
                pass
        bmesh.ops.recalc_face_normals(sub, faces=list(sub.faces))
        if bevel > 0.0 and sub.edges:
            bmesh.ops.bevel(sub, geom=list(sub.edges), offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)
        vmap = {v: bm.verts.new(v.co) for v in sub.verts}
        for f in sub.faces:
            try:
                nf = bm.faces.new([vmap[v] for v in f.verts])
                nf.material_index = f.material_index
                nf.smooth = f.smooth
            except ValueError:
                pass
        sub.free()
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in mats:
        mesh.materials.append(m)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    return obj


def bake(filename, body_obj, ref_shell, extra_objs, door_hinge):
    _remove_obj(ref_shell)

    created = [body_obj] + extra_objs
    for name, items in parts.items():
        if not items:
            continue
        obj = _mesh_from_shapes(name, items)
        if name.startswith("Wheel_"):
            _, sx, sy, sz = name.split("_")
            pivot = Vector((float(sx), float(sy), float(sz)))
            for v in obj.data.vertices:
                v.co -= pivot
            obj.location = pivot
            obj.data.update()
        created.append(obj)

    door_empty = bpy.data.objects.new("DriverDoor", None)
    door_empty.location = Vector(door_hinge)
    bpy.context.collection.objects.link(door_empty)
    created.append(door_empty)

    bpy.context.view_layer.update()
    low = 999.0
    for obj in created:
        if obj.type != "MESH":
            continue
        for v in obj.data.vertices:
            wz = (obj.matrix_world @ v.co).z
            if wz < low:
                low = wz
    if abs(low) > 1e-4 and low < 100.0:
        for obj in created:
            obj.location.z -= low
        bpy.context.view_layer.update()

    bpy.ops.object.select_all(action="DESELECT")
    for obj in created:
        obj.select_set(True)
    out_path = OUT / f"{filename}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out_path),
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_normals=True,
        export_materials="EXPORT",
    )
    tris = sum(len(o.data.polygons) for o in created if o.type == "MESH")
    print(f"Exported {out_path.name}: {tris} polys, {out_path.stat().st_size / 1024:.1f} KB, low={low:.4f}")


# ===========================================================================
# 1. TOYOTA YARIS BAKPAO (XP90) — deep ruby metallic, crisp cowl step & steep hatchback tail
# ===========================================================================
def build_bakpao():
    clear_scene()
    paint = "7a1117"  # Deep Ruby Metallic (stays true rich red under bright ACES HDR daylight!)
    wy_r, wy_f, wr, wx = -1.24, 1.24, 0.295, 0.745
    stations = [
        dict(y=-1.92, zb=0.25, zm=0.58, zs=0.96, zr=1.00, zt=1.02, wb=0.73, wm=0.80, ws=0.77, wr=0.70, bow=0.09),
        dict(y=-1.84, zb=0.23, zm=0.62, zs=1.00, zr=1.18, zt=1.22, wb=0.77, wm=0.85, ws=0.81, wr=0.72, bow=0.08),
        dict(y=-1.60, zb=0.21, zm=0.63, zs=1.00, zr=1.52, zt=1.57, wb=0.79, wm=0.87, ws=0.84, wr=0.69, bow=0.05),
        dict(y=-1.06, zb=0.20, zm=0.63, zs=1.00, zr=1.57, zt=1.62, wb=0.80, wm=0.88, ws=0.85, wr=0.68, bow=0.02),
        dict(y=-0.08, zb=0.20, zm=0.63, zs=0.99, zr=1.57, zt=1.63, wb=0.80, wm=0.88, ws=0.85, wr=0.68, bow=0.02),
        dict(y=0.52,  zb=0.20, zm=0.62, zs=0.98, zr=1.50, zt=1.55, wb=0.80, wm=0.87, ws=0.84, wr=0.68, bow=0.04),
        # Crisp cowl step where windshield meets horizontal Yaris Bakpao bonnet!
        dict(y=1.08,  zb=0.21, zm=0.60, zs=0.96, zr=1.00, zt=1.03, wb=0.79, wm=0.87, ws=0.83, wr=0.73, bow=0.07),
        dict(y=1.22,  zb=0.21, zm=0.59, zs=0.94, zr=0.96, zt=0.99, wb=0.79, wm=0.86, ws=0.82, wr=0.72, bow=0.08),
        dict(y=1.68,  zb=0.22, zm=0.58, zs=0.86, zr=0.88, zt=0.91, wb=0.77, wm=0.84, ws=0.79, wr=0.69, bow=0.10),
        dict(y=1.88,  zb=0.22, zm=0.55, zs=0.80, zr=0.82, zt=0.84, wb=0.74, wm=0.80, ws=0.76, wr=0.64, bow=0.11),
        dict(y=1.95,  zb=0.24, zm=0.52, zs=0.74, zr=0.76, zt=0.78, wb=0.70, wm=0.76, ws=0.71, wr=0.58, bow=0.12),
    ]
    body, ref = build_unified_unibody(stations, paint, wx, wy_f, wy_r, wr, 0.102, end_crease=0.76, belt_crease=0.56, roof_crease=0.46)
    extra = carve_cabin_and_windows(
        body, ref,
        cabin_y_rear=-1.68, cabin_y_front=1.02, cabin_hw=0.68, floor_z=0.26, roof_z=1.61,
        ws_y_bot=1.10, ws_y_top=0.54, ws_z_bot=1.03, ws_z_top=1.45, ws_hw_bot=0.63, ws_hw_top=0.51,
        rw_y_bot=-1.84, rw_y_top=-1.56, rw_z_bot=1.06, rw_z_top=1.45, rw_hw_bot=0.62, rw_hw_top=0.54,
        side_wins=[
            ([(0.82, 1.03), (0.36, 1.39), (-0.16, 1.42), (-0.16, 1.04)], False),
            ([(-0.26, 1.04), (-0.26, 1.42), (-1.02, 1.40), (-1.12, 1.06)], False),
            ([(-1.20, 1.07), (-1.12, 1.38), (-1.46, 1.36), (-1.54, 1.12)], True),
        ],
        mirror_pos=(0.82, 0.72, 1.03),
        paint=paint,
        door_handles_y=[(0.02, 0.91), (-0.86, 0.92)],
        black_b_pillar=(-0.21, 0.11, 1.01, 1.44),
        shark_fin_y=-1.24,
    )
    add_door_shutlines(ref, 0.86, -0.21, -1.16, 0.28, 0.99)
    add_hood_seam(ref, 1.14, 1.84, 0.73, 0.60, 0.92)
    # Rear wiper on tailgate glass
    pw0 = snap_to_shell(ref, (-0.04, -2.1, 1.09), 0.014)
    pw1 = snap_to_shell(ref, (0.28, -2.1, 1.14), 0.014)
    strut(pw0, pw1, 0.016, 0.014, BLACK, 0.003)
    add_flush_grille(body, ref, 0.44, 0.52, 0.27, 0.46, 1.95, depth=0.075, slats=2, slat_col=TRIM)
    add_flush_grille(body, ref, 0.26, 0.32, 0.62, 0.75, 1.95, depth=0.065, slats=1, slat_col=CHROME, chrome_frame=True)
    p_em = snap_to_shell(ref, (0.0, 2.3, 0.69), -0.006)
    oval(p_em, (0.052, 0.015, 0.034), CHROME)
    add_flush_headlamp(body, ref, extra, 0.37, 0.69, 0.66, 0.82, 1.95, skew_z=0.055, drl_bottom=True)
    add_flush_taillamp(body, ref, extra, 0.46, 0.74, 0.78, 1.04, -1.92, vertical_col=True)
    for s in (-1.0, 1.0):
        pf = snap_to_shell(ref, (s * 0.58, 2.2, 0.36), -0.005)
        oval(pf, (0.056, 0.020, 0.048), GLOSS_BLK)
        oval(pf + Vector((0, 0.008, 0)), (0.032, 0.012, 0.030), LAMP)
    for sx in (-wx, wx):
        for wy in (wy_r, wy_f):
            wheel(sx, wy, wr, 0.102, spokes=5, caliper_col=STEEL, rim_col=SILVER)
    add_interior(seat_z=0.44, dash_y=0.72, bench_y=-0.68, width=1.32)
    add_textured_plates(ref, extra, "B 1482 KGR", 0.49, 0.58)
    bake("mobil_bakpao", body, ref, extra, (0.80, 0.74, 0.90))


# ===========================================================================
# 2. HONDA JAZZ RS (GK5) — crisp wedge nose, Solid Wing V-grille, sharp hatchback tail
# ===========================================================================
def build_hatch_sport():
    clear_scene()
    paint = "b87a08"  # Rich Rallye Amber-Yellow Metallic (vivid & sporty under HDR sky!)
    wy_r, wy_f, wr, wx = -1.28, 1.28, 0.300, 0.755
    stations = [
        dict(y=-1.98, zb=0.22, zm=0.58, zs=0.96, zr=1.02, zt=1.04, wb=0.73, wm=0.81, ws=0.78, wr=0.71, bow=0.08),
        dict(y=-1.88, zb=0.20, zm=0.61, zs=1.00, zr=1.26, zt=1.30, wb=0.77, wm=0.85, ws=0.82, wr=0.72, bow=0.07),
        dict(y=-1.60, zb=0.19, zm=0.61, zs=1.00, zr=1.53, zt=1.57, wb=0.79, wm=0.88, ws=0.84, wr=0.69, bow=0.04),
        dict(y=-0.92, zb=0.19, zm=0.61, zs=0.99, zr=1.55, zt=1.60, wb=0.80, wm=0.89, ws=0.85, wr=0.68, bow=0.02),
        dict(y=0.05,  zb=0.19, zm=0.60, zs=0.97, zr=1.54, zt=1.59, wb=0.80, wm=0.89, ws=0.84, wr=0.68, bow=0.02),
        dict(y=0.64,  zb=0.19, zm=0.59, zs=0.95, zr=1.47, zt=1.51, wb=0.80, wm=0.88, ws=0.83, wr=0.68, bow=0.04),
        dict(y=1.24,  zb=0.19, zm=0.57, zs=0.92, zr=0.96, zt=0.99, wb=0.79, wm=0.87, ws=0.82, wr=0.73, bow=0.07),
        dict(y=1.38,  zb=0.19, zm=0.56, zs=0.90, zr=0.92, zt=0.95, wb=0.79, wm=0.86, ws=0.81, wr=0.72, bow=0.08),
        dict(y=1.80,  zb=0.20, zm=0.54, zs=0.82, zr=0.84, zt=0.86, wb=0.77, wm=0.84, ws=0.78, wr=0.68, bow=0.10),
        dict(y=1.97,  zb=0.20, zm=0.51, zs=0.76, zr=0.78, zt=0.80, wb=0.74, wm=0.80, ws=0.75, wr=0.63, bow=0.11),
        dict(y=2.04,  zb=0.22, zm=0.48, zs=0.70, zr=0.72, zt=0.74, wb=0.70, wm=0.75, ws=0.70, wr=0.57, bow=0.12),
    ]
    body, ref = build_unified_unibody(stations, paint, wx, wy_f, wy_r, wr, 0.105, end_crease=0.80, belt_crease=0.68, roof_crease=0.58)
    extra = carve_cabin_and_windows(
        body, ref,
        cabin_y_rear=-1.72, cabin_y_front=1.14, cabin_hw=0.69, floor_z=0.25, roof_z=1.58,
        ws_y_bot=1.26, ws_y_top=0.66, ws_z_bot=0.99, ws_z_top=1.42, ws_hw_bot=0.63, ws_hw_top=0.51,
        rw_y_bot=-1.88, rw_y_top=-1.58, rw_z_bot=1.06, rw_z_top=1.44, rw_hw_bot=0.63, rw_hw_top=0.55,
        side_wins=[
            ([(0.92, 0.99), (0.44, 1.37), (-0.12, 1.40), (-0.12, 1.02)], False),
            ([(-0.22, 1.02), (-0.22, 1.40), (-1.04, 1.38), (-1.14, 1.05)], False),
            ([(-1.24, 1.06), (-1.16, 1.37), (-1.52, 1.35), (-1.60, 1.11)], True),
        ],
        mirror_pos=(0.83, 0.84, 1.00),
        paint=paint,
        door_handles_y=[(0.06, 0.90), (-0.86, 0.92)],
        black_b_pillar=(-0.17, 0.11, 0.99, 1.42),
        shark_fin_y=-1.26,
    )
    add_door_shutlines(ref, 0.94, -0.17, -1.20, 0.26, 0.97)
    add_hood_seam(ref, 1.28, 1.94, 0.72, 0.60, 0.88)
    pw0 = snap_to_shell(ref, (-0.04, -2.2, 1.09), 0.014)
    pw1 = snap_to_shell(ref, (0.28, -2.2, 1.14), 0.014)
    strut(pw0, pw1, 0.016, 0.014, BLACK, 0.003)
    add_flush_grille(body, ref, 0.42, 0.48, 0.58, 0.73, 2.04, depth=0.070, slats=0, chrome_frame=True)
    add_flush_grille(body, ref, 0.58, 0.52, 0.24, 0.44, 2.04, depth=0.075, slats=2, slat_col=GLOSS_BLK)
    add_flush_headlamp(body, ref, extra, 0.40, 0.72, 0.62, 0.77, 2.04, skew_z=0.05, drl_bottom=True)
    add_flush_taillamp(body, ref, extra, 0.52, 0.75, 0.76, 1.40, -1.98, vertical_col=True)
    box((0.0, -1.80, 1.55), (1.32, 0.28, 0.055), paint, 0.016)
    p_dif = snap_to_shell(ref, (0.0, -2.3, 0.29), 0.004)
    box(p_dif, (1.28, 0.06, 0.12), GLOSS_BLK, 0.012)
    for sx in (-wx, wx):
        for wy in (wy_r, wy_f):
            wheel(sx, wy, wr, 0.105, spokes=6, caliper_col=CALIPER_RED, rim_col=SILVER)
    add_interior(seat_z=0.44, dash_y=0.80, bench_y=-0.72, width=1.34)
    add_textured_plates(ref, extra, "B 2791 RPH", 0.46, 0.56)
    bake("mobil_hatch_sport", body, ref, extra, (0.81, 0.86, 0.89))


# ===========================================================================
# 3. BYD ATTO 1 / SEAGULL — angular EV hatchback, closed nose, floating black roof
# ===========================================================================
def build_ev_kompak():
    clear_scene()
    paint = "68881a"  # Crisp Sprout Lime Metallic (stays saturated lime under bright daylight!)
    wy_r, wy_f, wr, wx = -1.24, 1.24, 0.295, 0.745
    stations = [
        dict(y=-1.88, zb=0.22, zm=0.58, zs=0.96, zr=1.04, zt=1.06, wb=0.73, wm=0.81, ws=0.78, wr=0.71, bow=0.08),
        dict(y=-1.78, zb=0.20, zm=0.61, zs=1.00, zr=1.34, zt=1.38, wb=0.77, wm=0.85, ws=0.82, wr=0.72, bow=0.06),
        dict(y=-1.52, zb=0.19, zm=0.61, zs=1.00, zr=1.54, zt=1.58, wb=0.79, wm=0.87, ws=0.84, wr=0.69, bow=0.04),
        dict(y=-0.82, zb=0.19, zm=0.61, zs=0.99, zr=1.56, zt=1.60, wb=0.80, wm=0.88, ws=0.84, wr=0.68, bow=0.02),
        dict(y=0.08,  zb=0.19, zm=0.60, zs=0.97, zr=1.54, zt=1.58, wb=0.80, wm=0.88, ws=0.84, wr=0.68, bow=0.02),
        dict(y=0.64,  zb=0.19, zm=0.59, zs=0.95, zr=1.47, zt=1.51, wb=0.80, wm=0.87, ws=0.83, wr=0.68, bow=0.04),
        dict(y=1.18,  zb=0.19, zm=0.57, zs=0.92, zr=0.96, zt=0.99, wb=0.79, wm=0.86, ws=0.82, wr=0.72, bow=0.07),
        dict(y=1.34,  zb=0.19, zm=0.56, zs=0.89, zr=0.91, zt=0.94, wb=0.78, wm=0.85, ws=0.80, wr=0.71, bow=0.08),
        dict(y=1.72,  zb=0.20, zm=0.54, zs=0.81, zr=0.83, zt=0.85, wb=0.76, wm=0.82, ws=0.77, wr=0.67, bow=0.10),
        dict(y=1.86,  zb=0.20, zm=0.51, zs=0.76, zr=0.78, zt=0.80, wb=0.73, wm=0.79, ws=0.74, wr=0.62, bow=0.11),
        dict(y=1.92,  zb=0.22, zm=0.48, zs=0.70, zr=0.72, zt=0.74, wb=0.69, wm=0.74, ws=0.69, wr=0.56, bow=0.12),
    ]
    body, ref = build_unified_unibody(stations, paint, wx, wy_f, wy_r, wr, 0.102, end_crease=0.82, belt_crease=0.72, roof_crease=0.60)
    extra = carve_cabin_and_windows(
        body, ref,
        cabin_y_rear=-1.64, cabin_y_front=1.10, cabin_hw=0.68, floor_z=0.25, roof_z=1.58,
        ws_y_bot=1.20, ws_y_top=0.66, ws_z_bot=0.99, ws_z_top=1.42, ws_hw_bot=0.62, ws_hw_top=0.51,
        rw_y_bot=-1.78, rw_y_top=-1.52, rw_z_bot=1.08, rw_z_top=1.44, rw_hw_bot=0.62, rw_hw_top=0.54,
        side_wins=[
            ([(0.88, 0.99), (0.44, 1.37), (-0.12, 1.40), (-0.12, 1.02)], False),
            ([(-0.22, 1.02), (-0.22, 1.40), (-1.00, 1.38), (-1.10, 1.06)], True),
            ([(-1.20, 1.08), (-1.12, 1.37), (-1.46, 1.35), (-1.52, 1.13)], True),
        ],
        mirror_pos=(0.82, 0.80, 1.00),
        paint=GLOSS_BLK,
        door_handles_y=[(0.04, 0.90), (-0.82, 0.93)],
        black_b_pillar=(-0.17, 0.12, 1.00, 1.42),
        black_roof_span=(-1.74, 0.64, 1.46),
        shark_fin_y=-1.20,
    )
    add_door_shutlines(ref, 0.90, -0.17, -1.16, 0.26, 0.97)
    add_hood_seam(ref, 1.24, 1.84, 0.71, 0.59, 0.87)
    add_flush_grille(body, ref, 0.54, 0.44, 0.25, 0.44, 1.92, depth=0.075, slats=2, slat_col=GLOSS_BLK)
    add_flush_headlamp(body, ref, extra, 0.36, 0.70, 0.62, 0.76, 1.92, skew_z=0.065, drl_bottom=False)
    add_flush_taillamp(body, ref, extra, 0.0, 0.72, 0.90, 1.02, -1.88, full_bar=True)
    box((0.0, -1.72, 1.56), (1.30, 0.24, 0.052), GLOSS_BLK, 0.014)
    for sx in (-wx, wx):
        for wy in (wy_r, wy_f):
            wheel(sx, wy, wr, 0.102, spokes=5, caliper_col=STEEL, rim_col=SILVER)
    add_interior(seat_z=0.44, dash_y=0.76, bench_y=-0.68, width=1.32)
    add_textured_plates(ref, extra, "B 1904 EVR", 0.46, 0.56)
    bake("mobil_ev_kompak", body, ref, extra, (0.80, 0.82, 0.89))


# ===========================================================================
# 4. JEEP WRANGLER JL RUBICON — boxy off-roader, 7-slot grille, round halo LEDs, spare tire
# ===========================================================================
def build_suv_kotak():
    clear_scene()
    paint = "2d3f28"  # Deep Tactical Military Olive
    wy_r, wy_f, wr, wx = -1.42, 1.42, 0.390, 0.855
    stations = [
        dict(y=-2.02, zb=0.38, zm=0.78, zs=1.18, zr=1.84, zt=1.88, wb=0.80, wm=0.86, ws=0.84, wr=0.78, bow=0.02),
        dict(y=-1.92, zb=0.36, zm=0.78, zs=1.18, zr=1.88, zt=1.91, wb=0.83, wm=0.88, ws=0.86, wr=0.80, bow=0.01),
        dict(y=-1.42, zb=0.35, zm=0.78, zs=1.18, zr=1.88, zt=1.92, wb=0.84, wm=0.89, ws=0.87, wr=0.80, bow=0.01),
        dict(y=0.0,   zb=0.35, zm=0.78, zs=1.18, zr=1.88, zt=1.92, wb=0.84, wm=0.89, ws=0.87, wr=0.80, bow=0.01),
        dict(y=0.76,  zb=0.35, zm=0.78, zs=1.18, zr=1.86, zt=1.90, wb=0.84, wm=0.89, ws=0.87, wr=0.80, bow=0.01),
        dict(y=1.08,  zb=0.35, zm=0.78, zs=1.18, zr=1.24, zt=1.28, wb=0.84, wm=0.89, ws=0.86, wr=0.78, bow=0.02),
        dict(y=1.68,  zb=0.36, zm=0.78, zs=1.15, zr=1.20, zt=1.24, wb=0.82, wm=0.86, ws=0.83, wr=0.74, bow=0.03),
        dict(y=2.04,  zb=0.38, zm=0.76, zs=1.12, zr=1.16, zt=1.19, wb=0.79, wm=0.83, ws=0.80, wr=0.70, bow=0.04),
        dict(y=2.10,  zb=0.40, zm=0.74, zs=1.08, zr=1.12, zt=1.14, wb=0.75, wm=0.79, ws=0.76, wr=0.66, bow=0.04),
    ]
    body, ref = build_unified_unibody(
        stations, paint, wx, wy_f, wy_r, wr, 0.132,
        arch_extra=0.068, arch_col=BLACK, square_arch=True,
        end_crease=0.86, belt_crease=0.78, roof_crease=0.78,
    )
    extra = carve_cabin_and_windows(
        body, ref,
        cabin_y_rear=-1.82, cabin_y_front=0.98, cabin_hw=0.74, floor_z=0.40, roof_z=1.89,
        ws_y_bot=1.08, ws_y_top=0.76, ws_z_bot=1.26, ws_z_top=1.78, ws_hw_bot=0.71, ws_hw_top=0.69,
        rw_y_bot=-2.00, rw_y_top=-1.92, rw_z_bot=1.24, rw_z_top=1.78, rw_hw_bot=0.68, rw_hw_top=0.66,
        side_wins=[
            ([(0.82, 1.24), (0.68, 1.78), (-0.06, 1.78), (-0.06, 1.24)], False),
            ([(-0.18, 1.24), (-0.18, 1.78), (-0.98, 1.78), (-0.98, 1.24)], False),
            ([(-1.12, 1.24), (-1.12, 1.78), (-1.82, 1.78), (-1.82, 1.24)], True),
        ],
        mirror_pos=(0.86, 0.72, 1.28),
        paint=BLACK,
        door_handles_y=[(0.02, 1.08), (-0.88, 1.08)],
        black_roof_span=(-2.04, 0.80, 1.81),
    )
    add_door_shutlines(ref, 0.88, -0.12, -1.04, 0.44, 1.18)
    add_flush_grille(body, ref, 0.42, 0.44, 0.76, 1.08, 2.10, depth=0.075, slats=0, vertical_slots=7, slat_col=paint)
    add_flush_headlamp(body, ref, extra, 0.48, 0.72, 0.80, 1.04, 2.10, round_halo=True)
    box((0.0, 2.22, 0.50), (1.76, 0.24, 0.22), BLACK, 0.020)
    box((0.0, -2.14, 0.50), (1.76, 0.22, 0.22), BLACK, 0.020)
    for s in (-1.0, 1.0):
        box((s * 0.46, 2.34, 0.54), (0.06, 0.10, 0.06), CALIPER_RED, 0.012)
        tube((s * 0.91, -1.00, 0.38), (s * 0.91, 0.96, 0.38), 0.044, BLACK, 10)
        box((s * 0.78, -2.04, 0.90), (0.14, 0.11, 0.26), BRAKE, 0.018)
        box((s * 0.68, -0.58, 1.94), (0.055, 2.38, 0.055), BLACK, 0.012)
    for ry in (-1.50, -0.76, 0.0, 0.46):
        box((0.0, ry, 1.95), (1.36, 0.05, 0.042), STEEL, 0.008)
    sp_y, sp_z = -2.18, 1.04
    tube((0.0, sp_y + 0.12, sp_z), (0.0, sp_y - 0.12, sp_z), 0.38, TYRE, 26)
    tube((0.0, sp_y - 0.10, sp_z), (0.0, sp_y - 0.14, sp_z), 0.22, BLACK, 18)
    oval((0.0, sp_y - 0.148, sp_z), (0.095, 0.032, 0.095), STEEL)
    for sx in (-wx, wx):
        for wy in (wy_r, wy_f):
            wheel(sx, wy, wr, 0.132, spokes=5, caliper_col=CALIPER_RED, rim_col=BLACK)
    add_interior(seat_z=0.70, dash_y=0.78, bench_y=-0.88, width=1.40)
    add_textured_plates(ref, extra, "B 7701 JPR", 0.50, 0.50, y_override=(2.35, -2.26))
    bake("mobil_suv_kotak", body, ref, extra, (0.83, 0.86, 1.00))


# ===========================================================================
# 5. TOYOTA ALPHARD (AH30) — tall VIP MPV, flush chromed armor grille, jet black
# ===========================================================================
def build_mpv_mewah():
    clear_scene()
    paint = "0b0e12"  # Jet Black Pearl
    wy_r, wy_f, wr, wx = -1.48, 1.48, 0.340, 0.845
    stations = [
        dict(y=-2.36, zb=0.24, zm=0.66, zs=1.08, zr=1.84, zt=1.88, wb=0.81, wm=0.89, ws=0.86, wr=0.79, bow=0.05),
        dict(y=-2.18, zb=0.22, zm=0.68, zs=1.09, zr=1.89, zt=1.94, wb=0.86, wm=0.92, ws=0.89, wr=0.80, bow=0.04),
        dict(y=-1.48, zb=0.21, zm=0.68, zs=1.09, zr=1.90, zt=1.95, wb=0.88, wm=0.94, ws=0.90, wr=0.81, bow=0.02),
        dict(y=0.0,   zb=0.21, zm=0.68, zs=1.09, zr=1.90, zt=1.95, wb=0.88, wm=0.94, ws=0.90, wr=0.81, bow=0.02),
        dict(y=0.86,  zb=0.21, zm=0.68, zs=1.09, zr=1.86, zt=1.91, wb=0.88, wm=0.94, ws=0.90, wr=0.80, bow=0.03),
        dict(y=1.62,  zb=0.22, zm=0.66, zs=1.06, zr=1.10, zt=1.14, wb=0.87, wm=0.93, ws=0.88, wr=0.78, bow=0.04),
        dict(y=2.14,  zb=0.22, zm=0.64, zs=1.02, zr=1.05, zt=1.08, wb=0.85, wm=0.91, ws=0.86, wr=0.76, bow=0.05),
        dict(y=2.38,  zb=0.23, zm=0.62, zs=0.98, zr=1.01, zt=1.03, wb=0.83, wm=0.89, ws=0.84, wr=0.74, bow=0.06),
        dict(y=2.45,  zb=0.25, zm=0.58, zs=0.93, zr=0.96, zt=0.98, wb=0.80, wm=0.86, ws=0.81, wr=0.70, bow=0.06),
    ]
    body, ref = build_unified_unibody(stations, paint, wx, wy_f, wy_r, wr, 0.112, end_crease=0.82, belt_crease=0.66, roof_crease=0.60)
    extra = carve_cabin_and_windows(
        body, ref,
        cabin_y_rear=-2.24, cabin_y_front=1.42, cabin_hw=0.77, floor_z=0.28, roof_z=1.92,
        ws_y_bot=1.62, ws_y_top=0.88, ws_z_bot=1.14, ws_z_top=1.78, ws_hw_bot=0.75, ws_hw_top=0.66,
        rw_y_bot=-2.34, rw_y_top=-2.22, rw_z_bot=1.18, rw_z_top=1.76, rw_hw_bot=0.72, rw_hw_top=0.66,
        side_wins=[
            ([(1.32, 1.14), (0.76, 1.76), (-0.18, 1.78), (-0.18, 1.15)], False),
            ([(-0.32, 1.15), (-0.32, 1.78), (-1.32, 1.78), (-1.32, 1.15)], True),
            ([(-1.46, 1.15), (-1.46, 1.78), (-2.04, 1.76), (-2.12, 1.17)], True),
        ],
        mirror_pos=(0.89, 1.02, 1.12),
        paint=paint,
        door_handles_y=[(0.06, 0.98), (-0.54, 0.98)],
        chrome_belt_span=(-2.12, 1.32, 0.90, 1.10),
        shark_fin_y=-1.68,
    )
    add_door_shutlines(ref, 1.12, -0.25, -1.39, 0.30, 1.09)
    add_flush_grille(body, ref, 0.44, 0.48, 0.32, 0.94, 2.45, depth=0.072, armor_grid=True, chrome_frame=True)
    add_flush_headlamp(body, ref, extra, 0.50, 0.78, 0.80, 0.94, 2.45, skew_z=0.02, drl_bottom=True)
    add_flush_taillamp(body, ref, extra, 0.44, 0.80, 0.88, 1.10, -2.36)
    pr = snap_to_shell(ref, (0.0, -2.8, 1.06), 0.008)
    box(pr, (1.52, 0.030, 0.044), CHROME, 0.008)
    for s in (-1.0, 1.0):
        box((s * 0.91, 0.0, 0.28), (0.020, 2.28, 0.036), CHROME, 0.006)
    box((0.0, -2.20, 1.91), (1.58, 0.26, 0.056), paint, 0.016)
    for sx in (-wx, wx):
        for wy in (wy_r, wy_f):
            wheel(sx, wy, wr, 0.112, spokes=10, caliper_col=STEEL, rim_col=CHROME)
    add_interior(seat_z=0.66, dash_y=0.96, bench_y=-0.96, width=1.48)
    add_textured_plates(ref, extra, "B 1001 VIP", 0.38, 0.64)
    bake("mobil_mpv_mewah", body, ref, extra, (0.89, 1.04, 1.00))


# ===========================================================================
# 6. DENZA D9 — futuristic luxury EV MPV, flush waterfall chrome grille, arrow LED bar
# ===========================================================================
def build_ev_mpv():
    clear_scene()
    paint = "0c2a38"  # Deep Midnight Emerald-Navy Metallic
    wy_r, wy_f, wr, wx = -1.52, 1.52, 0.335, 0.845
    stations = [
        dict(y=-2.40, zb=0.23, zm=0.64, zs=1.06, zr=1.80, zt=1.84, wb=0.80, wm=0.88, ws=0.85, wr=0.78, bow=0.05),
        dict(y=-2.18, zb=0.21, zm=0.66, zs=1.07, zr=1.86, zt=1.90, wb=0.86, wm=0.92, ws=0.88, wr=0.79, bow=0.04),
        dict(y=-1.52, zb=0.20, zm=0.66, zs=1.07, zr=1.87, zt=1.91, wb=0.88, wm=0.94, ws=0.89, wr=0.80, bow=0.02),
        dict(y=0.0,   zb=0.20, zm=0.66, zs=1.07, zr=1.87, zt=1.91, wb=0.88, wm=0.94, ws=0.89, wr=0.80, bow=0.02),
        dict(y=0.88,  zb=0.20, zm=0.66, zs=1.07, zr=1.83, zt=1.88, wb=0.88, wm=0.93, ws=0.89, wr=0.79, bow=0.03),
        dict(y=1.68,  zb=0.21, zm=0.64, zs=1.04, zr=1.08, zt=1.11, wb=0.87, wm=0.92, ws=0.87, wr=0.77, bow=0.05),
        dict(y=2.18,  zb=0.21, zm=0.62, zs=1.00, zr=1.03, zt=1.05, wb=0.85, wm=0.90, ws=0.85, wr=0.75, bow=0.06),
        dict(y=2.42,  zb=0.22, zm=0.60, zs=0.95, zr=0.98, zt=1.00, wb=0.82, wm=0.88, ws=0.83, wr=0.73, bow=0.06),
        dict(y=2.50,  zb=0.24, zm=0.56, zs=0.90, zr=0.93, zt=0.95, wb=0.79, wm=0.85, ws=0.80, wr=0.69, bow=0.07),
    ]
    body, ref = build_unified_unibody(stations, paint, wx, wy_f, wy_r, wr, 0.110, end_crease=0.80, belt_crease=0.64, roof_crease=0.58)
    extra = carve_cabin_and_windows(
        body, ref,
        cabin_y_rear=-2.26, cabin_y_front=1.46, cabin_hw=0.77, floor_z=0.27, roof_z=1.88,
        ws_y_bot=1.68, ws_y_top=0.88, ws_z_bot=1.12, ws_z_top=1.75, ws_hw_bot=0.74, ws_hw_top=0.65,
        rw_y_bot=-2.36, rw_y_top=-2.22, rw_z_bot=1.16, rw_z_top=1.72, rw_hw_bot=0.71, rw_hw_top=0.65,
        side_wins=[
            ([(1.36, 1.12), (0.78, 1.73), (-0.22, 1.75), (-0.22, 1.13)], False),
            ([(-0.34, 1.13), (-0.34, 1.75), (-1.36, 1.75), (-1.36, 1.13)], True),
            ([(-1.50, 1.13), (-1.50, 1.75), (-2.04, 1.73), (-2.12, 1.15)], True),
        ],
        mirror_pos=(0.88, 1.04, 1.10),
        paint=paint,
        door_handles_y=[(0.06, 0.96), (-0.56, 0.96)],
        chrome_belt_span=(-2.12, 1.36, 0.89, 1.08),
        shark_fin_y=-1.72,
    )
    add_door_shutlines(ref, 1.16, -0.28, -1.44, 0.29, 1.07)
    add_flush_grille(body, ref, 0.44, 0.48, 0.32, 0.88, 2.50, depth=0.072, slats=0, vertical_slots=9, slat_col=CHROME, chrome_frame=True)
    add_flush_headlamp(body, ref, extra, 0.50, 0.77, 0.79, 0.92, 2.50, skew_z=0.025, drl_bottom=False)
    add_flush_taillamp(body, ref, extra, 0.0, 0.78, 0.92, 1.04, -2.40, full_bar=True)
    for s in (-1.0, 1.0):
        p0 = snap_to_shell(ref, (s * 1.1, -2.14, 1.12), 0.006)
        p1 = snap_to_shell(ref, (s * 1.1, -2.10, 1.74), 0.006)
        strut(p0, p1, 0.032, 0.026, SILVER, 0.008)
    box((0.0, -2.24, 1.87), (1.56, 0.28, 0.054), paint, 0.016)
    for sx in (-wx, wx):
        for wy in (wy_r, wy_f):
            wheel(sx, wy, wr, 0.110, spokes=8, caliper_col=STEEL, rim_col=SILVER)
    add_interior(seat_z=0.64, dash_y=0.98, bench_y=-0.98, width=1.48)
    add_textured_plates(ref, extra, "B 8899 DZN", 0.36, 0.62)
    bake("mobil_ev_mpv", body, ref, extra, (0.88, 1.06, 0.98))


# ===========================================================================
# 7. MOBIL PATROLI POLANTAS — True 3-box patrol sedan + blue/yellow livery + LED lightbar!
# ===========================================================================
def build_mobil_polisi():
    clear_scene()
    paint = "d8dde2"  # Crisp Indonesian Polantas Pearl White
    wy_r, wy_f, wr, wx = -1.36, 1.36, 0.320, 0.785
    stations = [
        # Crisp 3-box sedan rear trunk deck!
        dict(y=-2.24, zb=0.24, zm=0.62, zs=0.98, zr=1.01, zt=1.03, wb=0.74, wm=0.82, ws=0.79, wr=0.72, bow=0.09),
        dict(y=-2.10, zb=0.22, zm=0.64, zs=1.03, zr=1.06, zt=1.08, wb=0.78, wm=0.86, ws=0.83, wr=0.75, bow=0.07),
        dict(y=-1.68, zb=0.21, zm=0.64, zs=1.04, zr=1.07, zt=1.09, wb=0.80, wm=0.88, ws=0.85, wr=0.76, bow=0.05),
        dict(y=-1.56, zb=0.21, zm=0.64, zs=1.04, zr=1.09, zt=1.11, wb=0.81, wm=0.89, ws=0.86, wr=0.75, bow=0.04),
        # Sloped rear sedan windshield up to cabin roof!
        dict(y=-0.98, zb=0.21, zm=0.64, zs=1.02, zr=1.55, zt=1.60, wb=0.82, wm=0.90, ws=0.87, wr=0.71, bow=0.02),
        dict(y=0.08,  zb=0.21, zm=0.64, zs=1.01, zr=1.56, zt=1.61, wb=0.82, wm=0.90, ws=0.87, wr=0.71, bow=0.02),
        dict(y=0.68,  zb=0.21, zm=0.63, zs=0.99, zr=1.48, zt=1.53, wb=0.82, wm=0.89, ws=0.85, wr=0.71, bow=0.04),
        # Crisp sedan cowl step + strong front hood!
        dict(y=1.24,  zb=0.21, zm=0.61, zs=0.96, zr=1.00, zt=1.03, wb=0.81, wm=0.88, ws=0.84, wr=0.75, bow=0.07),
        dict(y=1.44,  zb=0.21, zm=0.60, zs=0.93, zr=0.96, zt=0.98, wb=0.80, wm=0.87, ws=0.82, wr=0.73, bow=0.08),
        dict(y=1.94,  zb=0.22, zm=0.58, zs=0.86, zr=0.88, zt=0.90, wb=0.78, wm=0.85, ws=0.79, wr=0.69, bow=0.09),
        dict(y=2.14,  zb=0.22, zm=0.55, zs=0.80, zr=0.82, zt=0.84, wb=0.75, wm=0.81, ws=0.76, wr=0.64, bow=0.10),
        dict(y=2.22,  zb=0.24, zm=0.52, zs=0.74, zr=0.76, zt=0.78, wb=0.71, wm=0.77, ws=0.72, wr=0.59, bow=0.11),
    ]
    body, ref = build_unified_unibody(stations, paint, wx, wy_f, wy_r, wr, 0.110, end_crease=0.80, belt_crease=0.66, roof_crease=0.54)
    extra = carve_cabin_and_windows(
        body, ref,
        cabin_y_rear=-1.58, cabin_y_front=1.14, cabin_hw=0.71, floor_z=0.26, roof_z=1.59,
        ws_y_bot=1.26, ws_y_top=0.68, ws_z_bot=1.02, ws_z_top=1.44, ws_hw_bot=0.65, ws_hw_top=0.54,
        rw_y_bot=-1.60, rw_y_top=-1.02, rw_z_bot=1.12, rw_z_top=1.46, rw_hw_bot=0.64, rw_hw_top=0.55,
        side_wins=[
            ([(0.96, 1.03), (0.46, 1.39), (-0.12, 1.42), (-0.12, 1.04)], False),
            ([(-0.22, 1.04), (-0.22, 1.42), (-0.98, 1.40), (-1.28, 1.08)], False),
        ],
        mirror_pos=(0.85, 0.84, 1.03),
        paint=POL_BLUE,
        door_handles_y=[(0.06, 0.92), (-0.86, 0.93)],
        black_b_pillar=(-0.17, 0.11, 1.01, 1.44),
        shark_fin_y=-0.88,
    )
    add_door_shutlines(ref, 0.94, -0.17, -1.24, 0.28, 1.00)
    add_hood_seam(ref, 1.30, 2.10, 0.73, 0.60, 0.92)
    add_flush_grille(body, ref, 0.48, 0.54, 0.56, 0.74, 2.22, depth=0.075, slats=3, slat_col=CHROME, chrome_frame=True)
    add_flush_grille(body, ref, 0.56, 0.52, 0.26, 0.44, 2.22, depth=0.075, slats=2, slat_col=GLOSS_BLK)
    add_flush_headlamp(body, ref, extra, 0.44, 0.75, 0.64, 0.79, 2.22, skew_z=0.035, drl_bottom=True)
    add_flush_taillamp(body, ref, extra, 0.44, 0.76, 0.82, 0.98, -2.24)

    # Authentic Indonesian Polantas blue + sky-blue + yellow side livery bands (exact-curvature!)
    for side in (-1.0, 1.0):
        x0, x1 = (0.55, 1.35) if side > 0 else (-1.35, -0.55)
        extra.append(slice_flush_patch(ref, _make_prism_x_bm([(-2.12, 0.58), (2.05, 0.58), (2.05, 0.75), (-2.12, 0.75)], x0, x1), POL_BLUE, 0.006, 0.004))
        extra.append(slice_flush_patch(ref, _make_prism_x_bm([(-2.02, 0.76), (1.95, 0.76), (1.95, 0.83), (-2.02, 0.83)], x0, x1), POL_LIGHT_BLUE, 0.006, 0.004))
        extra.append(slice_flush_patch(ref, _make_prism_x_bm([(-1.92, 0.52), (1.85, 0.52), (1.85, 0.57), (-1.92, 0.57)], x0, x1), POL_YELLOW, 0.006, 0.004))
    # Hood navy-blue stripe accent
    hood_cut = _make_box_bm((0.0, 1.72, 1.05), (0.68, 0.72, 0.45))
    extra.append(slice_flush_patch(ref, hood_cut, POL_BLUE, 0.006, 0.004))

    # Sleek roof LED Police Lightbar (Blue left / White center / Red-Blue right!)
    box((0.0, -0.18, 1.66), (1.06, 0.20, 0.055), BLACK, 0.012)
    box((-0.34, -0.18, 1.71), (0.36, 0.18, 0.088), STROBE_BLUE, 0.018)
    box((0.0, -0.18, 1.71), (0.28, 0.17, 0.082), WHITE, 0.016)
    box((0.34, -0.18, 1.71), (0.36, 0.18, 0.088), STROBE_RED, 0.018)
    for sx in (-0.48, 0.48):
        strut((sx, -0.18, 1.58), (sx, -0.18, 1.66), 0.04, 0.12, BLACK, 0.006)

    for sx in (-wx, wx):
        for wy in (wy_r, wy_f):
            wheel(sx, wy, wr, 0.110, spokes=5, caliper_col=STEEL, rim_col=BLACK)
    add_interior(seat_z=0.46, dash_y=0.82, bench_y=-0.76, width=1.36)
    add_textured_plates(ref, extra, "1204-VII", 0.48, 0.62, bg=(12, 34, 96), fg=(244, 212, 48))
    bake("mobil_polisi", body, ref, extra, (0.82, 0.84, 0.92))


if __name__ == "__main__":
    build_bakpao()
    build_hatch_sport()
    build_ev_kompak()
    build_suv_kotak()
    build_mpv_mewah()
    build_ev_mpv()
    build_mobil_polisi()
