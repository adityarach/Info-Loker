"""Build dedicated player hero GLB (`hero_ibot_anim.glb`) styled after the user's
reference photos of Ariyanto / IBOT13 ("gondrong" shoulder-length center-parted wolf cut,
warm light-medium Indonesian olive skin, straight thick dark brows, relaxed almond eyes,
prominent straight nose bridge, subtle wispy mustache & chin stubble, cream streetwear hoodie).

Clones `man_casual_anim.glb` so NPCs remain distinct, preserving ALL 11 animation clips
and exact skeleton/joint IDs.
"""
from io import BytesIO
import json
import math
from math import cos, sin, pi, tau
from pathlib import Path
import struct

import numpy as np
from PIL import Image
from scipy.sparse import coo_matrix

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "apps/info_loker/assets/models/kota/man_casual_anim.glb"
DST = ROOT / "apps/info_loker/assets/models/kota/hero_ibot_anim.glb"

NP_TYPES = {
    5120: np.int8,
    5121: np.uint8,
    5122: np.int16,
    5123: np.uint16,
    5125: np.uint32,
    5126: np.float32,
}

# Warm healthy Indonesian olive-tan (matching photos 1, 3, 5, 6 and natural in Bevy daylight!)
SKIN_LINEAR = np.array([0.485, 0.272, 0.152], dtype=np.float32)


def make_ibot_complexion(res=1024):
    # Exact UV mapping from tailor.py: x in [-140, 140] mm, y in [1820, 1540] mm
    y, x = np.mgrid[1820:1540:complex(res), -140:140:complex(res)]
    u = np.abs(x)
    col = np.broadcast_to(SKIN_LINEAR, (*x.shape, 3)).copy()

    def blend(weight, tint):
        col[:] += np.clip(weight, 0.0, 1.0)[:, :, None] * (np.asarray(tint, dtype=np.float32) - col)

    def oval(cx, cy, w, h, signed=False):
        dx = (x - cx) if signed else (u - cx)
        return np.exp(-((dx / w) ** 2) - ((y - cy) / h) ** 2)

    def stroke(cy, h):
        return np.clip(0.5 + h - np.abs(y - cy), 0.0, 1.0)

    # Soft facial structure shading (keeps outer edge = exact SKIN_LINEAR so neck is seamless!)
    blend(0.24 * oval(70, 1664, 17, 68), [0.18, 0.085, 0.048])        # temple/cheek contour
    blend(0.18 * oval(48, 1602, 24, 15), [0.19, 0.088, 0.050])        # lower jaw taper
    blend(0.11 * oval(0, 1728, 30, 18), [0.85, 0.59, 0.40])           # center-part forehead light
    blend(0.28 * oval(58, 1762, 34, 24), [0.06, 0.032, 0.022])        # soft temple hairline AO
    blend(0.18 * oval(0, 1784, 52, 16), [0.08, 0.045, 0.030])         # soft upper hairline AO
    blend(0.14 * oval(40, 1656, 22, 16), [0.64, 0.23, 0.14])          # subtle warm cheek tint
    blend(0.20 * oval(35, 1697, 25, 9), [0.16, 0.068, 0.036])         # upper orbital shade
    blend(0.16 * oval(35, 1676, 19, 5.5), [0.22, 0.092, 0.050])       # soft lower eye bag
    blend(0.10 * oval(0, 1712, 12, 8), [0.22, 0.095, 0.052])          # brow bridge shadow

    # Relaxed Southeast Asian almond dark-brown eyes (slightly hooded warm expression)
    t = (u - 35.0) / 16.5
    axis = 1686.0 + 0.9 * t
    upper = axis + 6.0 * (1.0 - t * t)
    lower = axis - 4.3 * (1.0 - t * t)
    eye = np.clip(np.minimum(upper - y, y - lower) + 0.5, 0.0, 1.0)
    blend(eye, [0.56, 0.49, 0.42])
    blend(eye * oval(35, 1685, 14.5, 4.0), [0.90, 0.86, 0.78])        # sclera
    r = np.hypot(u - 34.5, y - 1686.5)
    blend(eye * np.clip(7.5 - r, 0.0, 1.0), [0.015, 0.008, 0.006])    # limbal ring
    blend(eye * np.clip(6.2 - r, 0.0, 1.0), [0.055, 0.025, 0.012])    # deep dark brown iris
    blend(eye * np.clip(3.9 - r, 0.0, 1.0), [0.004, 0.003, 0.002])    # pupil
    # Crisp bright catchlight
    blend(eye * np.exp(-((x - np.sign(x) * 34.5 + 2.2) ** 2 + (y - 1688.8) ** 2) / 2.2), [1.0, 0.98, 0.94])
    blend(eye * np.exp(-((x - np.sign(x) * 34.5 - 2.6) ** 2 + (y - 1684.5) ** 2) / 1.0) * 0.45, [0.95, 0.92, 0.88])
    # Natural eyelid creases & lash lines
    blend(stroke(upper + 3.2, 0.65) * 0.48 * (np.abs(t) < 0.96), [0.14, 0.055, 0.032])
    blend(stroke(lower, 0.52) * 0.50 * (np.abs(t) < 0.98), [0.14, 0.058, 0.034])
    blend(stroke(upper, 1.15) * (np.abs(t) < 1.05), [0.012, 0.006, 0.004])

    # Signature bold straight-to-slightly-angled dark eyebrows (matching photos 1, 3, 4, 5)
    b = (u - 36.5) / 29.0
    arch = 1703.5 + 2.0 * (1.0 - (b - 0.10) ** 2) - 3.4 * b * b
    half_h = np.maximum(0.0, 5.8 * (1.0 - 0.26 * np.clip(b, -1, 1)) * (1.0 - np.clip(b, -1, 1) ** 4))
    brow_mask = stroke(arch, half_h) * (np.abs(b) < 1.0)
    rng = np.random.default_rng(13)
    hair_grain = 0.78 + 0.22 * np.clip(np.sin(u * 3.6 + (y - arch) * (0.7 + b) * 1.4), -1, 1)
    blend(brow_mask * np.clip(hair_grain, 0.55, 1.0) * 0.96, [0.011, 0.007, 0.006])

    # Prominent straight nose bridge highlight, side shadows & soft rounded tip/nostrils
    blend(0.24 * oval(11.5, 1664, 4.8, 20), [0.17, 0.072, 0.040])
    blend(0.20 * oval(0, 1668, 4.8, 22), [0.90, 0.64, 0.44])          # straight bridge highlight
    blend(0.24 * oval(0, 1648, 5.8, 6.2), [0.92, 0.66, 0.46])         # rounded tip highlight
    blend(0.56 * oval(9.2, 1639.5, 4.2, 2.0), [0.068, 0.024, 0.013])  # nostrils
    blend(0.22 * oval(0, 1635, 14.5, 2.5), [0.18, 0.072, 0.038])      # under-tip shadow
    blend(0.14 * oval(0, 1627.5, 2.6, 5.5), [0.22, 0.095, 0.055])     # philtrum hollow

    # Balanced natural lips with relaxed subtle smile
    lip = u / 26.5
    mid = 1613.5 + 3.2 * (lip ** 2) - 0.55 * np.cos(lip * 7.0)
    high = mid + (1.0 - np.clip(lip, 0, 1) ** 2) * (4.1 + 1.5 * np.exp(-((u - 5.5) / 4.0) ** 2))
    low = mid - (1.0 - np.clip(lip, 0, 1) ** 2) * 5.8
    lip_mask = np.clip(np.minimum(y - low, high - y) + 0.5, 0.0, 1.0)
    blend(lip_mask * 0.62, [0.40, 0.135, 0.105])
    blend(oval(0, 1610.5, 10.5, 1.7) * 0.28, [0.85, 0.48, 0.36])
    blend(stroke(mid, 0.90) * 0.78 * (lip < 1.0), [0.095, 0.032, 0.022])
    blend(0.45 * oval(26.0, 1617.0, 2.4, 2.2), [0.12, 0.042, 0.024])
    blend(0.16 * oval(0, 1599.5, 14.0, 3.0), [0.14, 0.056, 0.032])

    # Signature subtle wispy mustache ("kumis tipis") & faint chin shadow (matching photos 1 & 5)
    st_band = np.exp(-((y - (1623.0 - 0.06 * u)) / 3.4) ** 2)
    st_lat = np.clip(1.0 - ((u - 13.0) / 14.5) ** 2, 0.0, 1.0) * np.clip((u - 1.4) / 2.8, 0.0, 1.0)
    must_w = st_band * st_lat
    stroke_tex = 0.72 + 0.28 * np.sin(u * 5.6 + y * 0.9)
    blend(must_w * stroke_tex * 0.46, [0.032, 0.018, 0.013])
    chin_w = oval(0, 1587.0, 13.5, 6.2)
    blend(chin_w * 0.16, [0.065, 0.035, 0.022])

    # Subtle natural skin grain (keeps neck/edges completely uniform)
    grain = rng.normal(0.0, 1.0, x.shape).astype(np.float32)
    col *= (1.0 + grain * 0.022 * oval(0, 1656, 62, 84))[:, :, None]

    # Convert linear -> sRGB PNG
    srgb = np.where(col <= 0.0031308, col * 12.92, 1.055 * (np.clip(col, 0.0, 1.0) ** (1.0 / 2.4)) - 0.055)
    buf = BytesIO()
    Image.fromarray(np.uint8(np.clip(srgb * 255.0 + 0.5, 0, 255))).save(buf, format="PNG")
    return buf.getvalue()


def sculpt_ibot_face(pos):
    """Subtle likeness refinement on Casual_Head Complexion mesh (positions in metres, glTF Y-up)."""
    v = pos.copy().astype(np.float64)
    # glTF coordinates: x right, y up (1.50..1.83), z forward (+Z front face)
    x = v[:, 0] * 1000.0
    y = v[:, 1] * 1000.0
    z = v[:, 2] * 1000.0
    u = np.abs(x)

    def bell(cx, cy, w, h):
        return np.exp(-((u - cx) / w) ** 2 - ((y - cy) / h) ** 2)

    mask = np.clip((z - 95.0) / 38.0, 0.0, 1.0)
    # Slightly straighter, firmer nose bridge + clean slightly rounded tip
    dz = (
        2.8 * bell(0, 1672, 9.0, 22.0)
        + 3.2 * bell(0, 1647, 10.5, 8.0)
        + 1.4 * bell(10.5, 1642, 5.5, 5.0)
        # Mild straighter brow ridge
        + 1.6 * bell(34, 1708, 22.0, 8.0)
        # Defined oval-to-tapered jaw & gentle rounded chin
        + 1.8 * bell(0, 1585, 21.0, 10.0)
        - 1.0 * bell(48, 1605, 18.0, 20.0)
    )
    dx_scale = 1.0 + mask * (-0.028 * bell(56, 1612, 24, 28) + 0.022 * bell(44, 1658, 22, 18))
    v[:, 0] = (x * dx_scale) * 0.001
    v[:, 2] = (z + mask * dz) * 0.001
    return v.astype(np.float32)


def build_gondrong_hair():
    """Build layered jet-black shoulder-length center-parted wolf-cut ("gondrong") hair mesh
    in glTF Y-up metres, mathematically fitted to measured Complexion skull surface:
      y=1.81: zmax=+0.124, y=1.77: zmax=+0.159, y=1.75: zmax=+0.165, y=1.73: zmax=+0.168
      y=1.71 (brows): zmax=+0.168 (|x|<=0.065), y=1.686 (eyes): zmax=+0.165
      ORIG_HAIR envelope: x in [-0.114, 0.114], y in [1.625, 1.866], z in [-0.087, 0.169].
    """
    verts = []
    faces = []
    CZ = 0.046

    def add_strand(spine_pts, widths, thick=0.011, n_across=4):
        base = len(verts)
        k = len(spine_pts)
        ring_n = n_across * 2
        for i in range(k):
            p = np.asarray(spine_pts[i], dtype=np.float64)
            if i == 0:
                tang = np.asarray(spine_pts[1]) - p
            elif i == k - 1:
                tang = p - np.asarray(spine_pts[i - 1])
            else:
                tang = np.asarray(spine_pts[i + 1]) - np.asarray(spine_pts[i - 1])
            tang = tang / max(np.linalg.norm(tang), 1e-8)
            out = np.array([p[0], (p[1] - 1.715) * 0.30, p[2] - CZ])
            if np.linalg.norm(out) < 1e-5:
                out = np.array([0.0, 1.0, 0.0])
            out = out / np.linalg.norm(out)
            side = np.cross(tang, out)
            if np.linalg.norm(side) < 1e-5:
                side = np.array([1.0, 0.0, 0.0])
            else:
                side = side / np.linalg.norm(side)
            out = np.cross(side, tang)
            out = out / max(np.linalg.norm(out), 1e-8)

            u_len = i / max(k - 1, 1)
            root_soft = min(1.0, u_len / 0.20 + 0.45)
            tip_taper = max(0.10, 1.0 - (u_len ** 2.2) * 0.88)
            w = widths[i] * root_soft
            th = thick * root_soft * tip_taper
            for j in range(ring_n):
                ang = j * tau / ring_n
                pt = p + side * (w * cos(ang)) + out * (th * sin(ang))
                verts.append(pt)
        for i in range(k - 1):
            r0 = base + i * ring_n
            r1 = base + (i + 1) * ring_n
            for j in range(ring_n):
                jn = (j + 1) % ring_n
                faces.append((r0 + j, r0 + jn, r1 + jn, r1 + j))
        faces.append(tuple(range(base + ring_n - 1, base - 1, -1)))
        end = base + (k - 1) * ring_n
        faces.append(tuple(range(end, end + ring_n)))

    # 1. Rounded two-lobe crown cap fitted tightly to skull + ORIG_HAIR envelope,
    #    with a crisp narrow center-part groove ("belah tengah") and V-shaped forehead reveal.
    lat_n, lon_n = 24, 48
    base_cap = len(verts)
    for ir in range(lat_n):
        v = ir / (lat_n - 1)
        theta = v * (pi * 0.62)
        for il in range(lon_n):
            phi = il * tau / lon_n
            sx = sin(phi) * sin(theta)
            cz = cos(phi) * sin(theta)
            sy = cos(theta)
            # Soft two-lobe fullness on left/right crown framing the center part (no sharp top peak!)
            part_groove = 0.011 * math.exp(-((sx / 0.14) ** 2)) * (0.35 + 0.65 * max(0.0, cz))
            lobe_lift = 0.010 * math.exp(-(((abs(sx) - 0.38) / 0.30) ** 2)) * max(0.0, sy)
            # Hug real skull closely: at y=1.77 z=0.159, at y=1.75 z=0.165, top y=1.842
            px = sx * (0.114 + 0.008 * math.sin(v * pi * 0.85))
            pz = cz * 0.130 + CZ
            py = sy * 0.125 + 1.716 + lobe_lift - part_groove
            # Subtle organic strand ripples
            py += 0.0020 * sin(phi * 18.0) * v
            px += 0.0020 * sin(phi * 15.0 + v * 3.5) * v
            # Front inverted-V opening: stays LOW over the temples, opens cleanly ONLY over center forehead/eyes/brows!
            if cz > 0.08:
                # Triangular curtain opening: crisp narrow belah-tengah reveal up to y~1.77, clear above brows
                v_open = math.exp(-((sx / (0.24 + 0.36 * v)) ** 2))
                py += 0.118 * (cz ** 0.72) * v_open * (v ** 0.96)
                # Gently tuck lower central rim against forehead without pulling temples backward!
                pz -= 0.016 * (cz ** 1.15) * v_open * v
            if cz < -0.05:
                py -= (-cz) * v * 0.075
            verts.append(np.array([px, py, pz]))
    for ir in range(lat_n - 1):
        for il in range(lon_n):
            inext = (il + 1) % lon_n
            a = base_cap + ir * lon_n + il
            b = base_cap + ir * lon_n + inext
            c = base_cap + (ir + 1) * lon_n + inext
            d = base_cap + (ir + 1) * lon_n + il
            faces.append((a, d, c, b))

    # 2. Continuous Cohesive Shoulder-Length Wolf-Cut Skirt (no stiff separated strips!)
    #    Wraps smoothly around sides & back from crown/temples down to hoodie collar (y ~ 1.505),
    #    with organic wave flutes and a soft outward J-flip ONLY at the feathered bottom third.
    sk_rows, sk_cols = 22, 46
    # Azimuth arc around the head from right temple (az = +0.58 rad from +Z!) around back (+pi) to left temple (-0.58)!
    az_start = 0.68
    az_end = tau - 0.68
    skirt_base = len(verts)
    for ir in range(sk_rows):
        t = ir / (sk_rows - 1)
        for ic in range(sk_cols):
            u = ic / (sk_cols - 1)
            az = az_start + u * (az_end - az_start)
            # Distance from front gap edges (0 at temple edge, 1 at back center)
            front_dist = min(u, 1.0 - u) * 2.0
            sin_az = sin(az)
            cos_az = cos(az)
            # Soft layered drop: starts cleanly INSIDE the rounded dome (y=1.755, NO crown spikes!)
            drop_len = 0.212 + 0.062 * (front_dist ** 0.55) + 0.008 * sin(u * 26.0)
            y = 1.755 - drop_len * (t ** 1.02)
            # Hug head/neck smoothly, then gently flare out at bottom tips (matching photos 1, 3, 6!)
            rx_base = 0.106 + 0.012 * math.sin(min(1.0, t * 1.35) * pi * 0.5)
            rz_base = 0.116 + 0.008 * math.sin(min(1.0, t * 1.35) * pi * 0.5)
            # Gentle neck tuck around middle, soft wolf-cut flip at bottom 42%
            tuck = -0.014 * math.sin(t * pi) * (0.45 + 0.55 * front_dist)
            flare_mask = max(0.0, (t - 0.50) / 0.50) ** 1.55
            side_boost = 0.58 + 0.42 * abs(sin_az)
            flare = (0.054 * side_boost + 0.010 * sin(u * 38.0 + 0.7)) * flare_mask
            # Natural wavy ridges along the hair flow
            wave_r = (0.0055 * sin(u * 42.0 + t * 2.8) + 0.0035 * sin(u * 20.0 - t * 4.0)) * (0.3 + 0.7 * t)
            # Push temple edge gracefully behind cheekbones so cheeks & eyes stay 100% open
            edge_back = (1.0 - min(1.0, front_dist / 0.22)) * 0.022 * t
            # Deep inward tuck at top root so skirt hides 100% seamlessly inside rounded crown dome
            root_in = -0.028 * ((1.0 - min(1.0, t / 0.28)) ** 2)
            rx = rx_base + tuck + flare + wave_r + root_in
            rz = rz_base + tuck + flare * 0.72 + wave_r * 0.8 + root_in
            px = sin_az * rx
            pz = CZ + cos_az * rz - edge_back
            # Soft jagged feathered tips along bottom hem (natural wolf-cut layers!)
            y += (0.012 * sin(u * 44.0) + 0.007 * cos(u * 71.0)) * (t ** 2.2)
            verts.append(np.array([px, y, pz]))
    # Closed thickness: inner shell offset slightly inward so NO hollow gap visible from low camera angles
    inner_base = len(verts)
    for ir in range(sk_rows):
        t = ir / (sk_rows - 1)
        for ic in range(sk_cols):
            p_out = verts[skirt_base + ir * sk_cols + ic]
            dx, dz = p_out[0], p_out[2] - CZ
            ln = max(math.hypot(dx, dz), 1e-5)
            thick_in = 0.014 * (1.0 - 0.55 * (t ** 2.0))
            verts.append(np.array([p_out[0] - dx / ln * thick_in, p_out[1], p_out[2] - dz / ln * thick_in]))
    for ir in range(sk_rows - 1):
        for ic in range(sk_cols - 1):
            a = skirt_base + ir * sk_cols + ic
            b = a + 1
            c = a + sk_cols + 1
            d = a + sk_cols
            faces.append((a, b, c, d))
            ia = inner_base + ir * sk_cols + ic
            ib = ia + 1
            ic_i = ia + sk_cols + 1
            id_i = ia + sk_cols
            faces.append((ia, id_i, ic_i, ib))
    # Stitch bottom hem & front temple edges
    r_last = (sk_rows - 1) * sk_cols
    for ic in range(sk_cols - 1):
        faces.append((skirt_base + r_last + ic, skirt_base + r_last + ic + 1, inner_base + r_last + ic + 1, inner_base + r_last + ic))
    for ir in range(sk_rows - 1):
        a = skirt_base + ir * sk_cols
        faces.append((a, a + sk_cols, inner_base + (ir + 1) * sk_cols, inner_base + ir * sk_cols))
        b = skirt_base + ir * sk_cols + (sk_cols - 1)
        faces.append((b, inner_base + ir * sk_cols + (sk_cols - 1), inner_base + (ir + 1) * sk_cols + (sk_cols - 1), b + sk_cols))

    # 3. Signature "Belah Tengah" Curtain Bangs sitting ON the measured forehead surface!
    #    Measured forehead: y=1.81 z=0.124 | y=1.77 z=0.159 | y=1.75 z=0.165 | y=1.73 z=0.168
    #    Sweeps from center part (x=±0.008, y=1.818) diagonally outward over upper temples,
    #    leaving a crisp natural V-triangle of forehead + BOTH brows & eyes 100% clear!
    for s in (-1.0, 1.0):
        curtain_layers = [
            # Front feather lock framing upper forehead & outer brow tail (stays ABOVE/OUTSIDE brow!)
            [
                [s * 0.012, 1.820, 0.130],
                [s * 0.030, 1.798, 0.154],
                [s * 0.052, 1.772, 0.168],
                [s * 0.074, 1.744, 0.164],
                [s * 0.095, 1.714, 0.148],
                [s * 0.108, 1.680, 0.128],
                [s * 0.116, 1.646, 0.104],
            ],
            # Main lush curtain drape filling forehead corner cleanly
            [
                [s * 0.016, 1.818, 0.126],
                [s * 0.038, 1.794, 0.150],
                [s * 0.062, 1.766, 0.164],
                [s * 0.086, 1.734, 0.154],
                [s * 0.104, 1.696, 0.132],
                [s * 0.116, 1.654, 0.106],
                [s * 0.126, 1.608, 0.080],
            ],
            # Soft mid-temple wave blending bangs seamlessly into shoulder-length skirt
            [
                [s * 0.022, 1.818, 0.118],
                [s * 0.048, 1.792, 0.142],
                [s * 0.076, 1.760, 0.148],
                [s * 0.098, 1.720, 0.132],
                [s * 0.114, 1.676, 0.106],
                [s * 0.122, 1.622, 0.076],
                [s * 0.130, 1.568, 0.050],
            ],
            # Outer cheek-framing wisp with gentle outward wolf-cut flick at jaw
            [
                [s * 0.032, 1.816, 0.104],
                [s * 0.064, 1.786, 0.126],
                [s * 0.092, 1.750, 0.128],
                [s * 0.112, 1.706, 0.108],
                [s * 0.122, 1.652, 0.082],
                [s * 0.128, 1.594, 0.056],
                [s * 0.144, 1.540, 0.034],
            ],
        ]
        layer_widths = [0.024, 0.030, 0.032, 0.030]
        for pts_raw, w0 in zip(curtain_layers, layer_widths):
            # Smoothly subdivide 7 control points into 13 smooth spline samples
            pts = []
            ws = []
            ctrl = np.asarray(pts_raw, dtype=np.float64)
            ts_src = np.linspace(0.0, 1.0, len(ctrl))
            for k in range(13):
                t = k / 12.0
                pt = [float(np.interp(t, ts_src, ctrl[:, c])) for c in range(3)]
                # Slight soft arch puff along mid-bang
                pt[2] += 0.004 * math.sin(t * pi)
                pts.append(pt)
                ws.append(w0 * (0.58 + 0.42 * min(1.0, t / 0.25)) * (1.0 - 0.62 * (t ** 2.0)))
            add_strand(pts, ws, thick=0.011, n_across=4)

    # 4. Chunky layered accent locks nestled inside crown & riding on skirt for wolf-cut texture
    for i, az_off in enumerate([-1.15, -0.78, -0.40, 0.0, 0.40, 0.78, 1.15, 1.50, -1.50]):
        az = pi + az_off
        drop = 0.256 - 0.014 * (az_off * az_off) + 0.008 * sin(i * 1.9)
        flare = 0.054 + 0.014 * abs(sin(az))
        pts = []
        ws = []
        for k in range(11):
            t = k / 10.0
            root_in = -0.024 * ((1.0 - min(1.0, t / 0.28)) ** 2)
            rx = 0.106 + root_in + 0.014 * math.sin(min(1.0, t * 1.35) * pi * 0.5) - 0.014 * math.sin(t * pi) + flare * (max(0.0, t - 0.50) / 0.50) ** 1.55
            rz = 0.116 + root_in + 0.010 * math.sin(min(1.0, t * 1.35) * pi * 0.5) - 0.010 * math.sin(t * pi) + flare * 0.72 * (max(0.0, t - 0.50) / 0.50) ** 1.55
            x = sin(az + 0.06 * sin(t * pi * 1.8 + i)) * rx
            z = CZ + cos(az) * rz
            y = 1.750 - drop * (t ** 1.03)
            pts.append([x, y, z])
            ws.append(0.032 * (0.50 + 0.50 * min(1.0, t / 0.25)) * (1.0 - 0.58 * (t ** 2.0)))
        add_strand(pts, ws, thick=0.010, n_across=4)

    v_arr = np.asarray(verts, dtype=np.float32)
    f_arr = []
    for f in faces:
        if len(f) == 4:
            f_arr.append((f[0], f[1], f[2]))
            f_arr.append((f[0], f[2], f[3]))
        else:
            for k in range(1, len(f) - 1):
                f_arr.append((f[0], f[k], f[k + 1]))
    idx_arr = np.asarray(f_arr, dtype=np.uint16)

    # Compute smooth vertex normals
    tri = v_arr[idx_arr].astype(np.float64)
    cr = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
    nrm = np.zeros_like(v_arr, dtype=np.float64)
    for col in range(3):
        np.add.at(nrm, idx_arr[:, col], cr)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-10)

    n = len(v_arr)
    uv = np.zeros((n, 2), dtype=np.float32)
    joints = np.zeros((n, 4), dtype=np.uint8)
    joints[:, 0] = 6  # Strictly bound to Head bone (slot 6)!
    weights = np.zeros((n, 4), dtype=np.float32)
    weights[:, 0] = 1.0
    return v_arr, nrm.astype(np.float32), uv, joints, weights, idx_arr.ravel()


def build():
    raw = bytearray(SRC.read_bytes())
    clen = struct.unpack_from("<I", raw, 12)[0]
    g = json.loads(raw[20:20 + clen])
    binary = bytearray(raw[28 + clen:])
    extra = bytearray()
    access = g["accessors"]
    views = g["bufferViews"]
    materials = g["materials"]

    def read_acc(idx):
        a = access[idx]
        v = views[a["bufferView"]]
        data = extra if v.get("byteOffset", 0) >= len(binary) else binary
        off = v.get("byteOffset", 0) + a.get("byteOffset", 0) - (len(binary) if data is extra else 0)
        dt = NP_TYPES[a["componentType"]]
        comps = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        return np.frombuffer(data, dt, count=a["count"] * comps, offset=off).reshape(a["count"], comps)

    def add_bytes(b):
        views.append({"buffer": 0, "byteOffset": len(binary) + len(extra), "byteLength": len(b)})
        extra.extend(b)
        extra.extend(bytes((-len(extra)) % 4))
        return len(views) - 1

    def add_acc(arr, comp_type, acc_type, target=None):
        arr = np.asarray(arr, dtype=NP_TYPES[comp_type])
        bv = add_bytes(arr.tobytes())
        if target is not None:
            views[bv]["target"] = target
        d = {
            "bufferView": bv,
            "byteOffset": 0,
            "componentType": comp_type,
            "count": int(arr.shape[0]),
            "type": acc_type,
        }
        if acc_type in ("VEC2", "VEC3", "VEC4") and comp_type == 5126:
            d["min"] = arr.min(0).tolist()
            d["max"] = arr.max(0).tolist()
        elif acc_type == "SCALAR":
            d["min"] = [int(arr.min())]
            d["max"] = [int(arr.max())]
        access.append(d)
        return len(access) - 1

    # 1. Replace Complexion image (index 0) with custom Ariyanto/Ibot13 1024x1024 likeness texture!
    face_png = make_ibot_complexion(1024)
    img0 = g["images"][0]
    img0["bufferView"] = add_bytes(face_png)
    img0["mimeType"] = "image/png"

    # 2. Match Skin, Hair, and streetwear cream hoodie materials cleanly!
    for m in materials:
        name = m.get("name", "")
        pbr = m.setdefault("pbrMetallicRoughness", {})
        if name == "Skin":
            pbr["baseColorFactor"] = [float(SKIN_LINEAR[0]), float(SKIN_LINEAR[1]), float(SKIN_LINEAR[2]), 1.0]
            pbr["roughnessFactor"] = 0.68
        elif name == "Complexion":
            pbr["roughnessFactor"] = 0.66
        elif name == "Hair":
            # Deep natural jet-black gondrong hair (soft natural matte sheen, not plastic gloss)
            pbr["baseColorFactor"] = [0.008, 0.007, 0.007, 1.0]
            pbr["roughnessFactor"] = 0.68
            pbr["metallicFactor"] = 0.01
            m["doubleSided"] = True
        elif name == "Purple_fabric":
            # Cream streetwear hoodie matching photo 3 (makes jet-black gondrong hair pop!)
            pbr["baseColorFactor"] = [0.78, 0.73, 0.64, 1.0]
            pbr["roughnessFactor"] = 0.88
        elif name == "LightBlue_fabric":
            # Dark charcoal streetwear shorts
            pbr["baseColorFactor"] = [0.045, 0.050, 0.060, 1.0]
        elif name == "Purple":
            # Clean dark-slate sneakers
            pbr["baseColorFactor"] = [0.040, 0.042, 0.050, 1.0]

    # 3. Sculpt Casual_Head Complexion mesh + swap Hair mesh for shoulder-length gondrong!
    for mesh in g["meshes"]:
        if "Head" not in mesh.get("name", ""):
            continue
        for pr in mesh["primitives"]:
            mname = materials[pr["material"]].get("name", "")
            if mname == "Complexion":
                pos = read_acc(pr["attributes"]["POSITION"])
                new_pos = sculpt_ibot_face(pos)
                # Recompute smooth normals
                idx = read_acc(pr["indices"]).ravel().reshape(-1, 3)
                tri = new_pos[idx].astype(np.float64)
                cr = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
                nrm = np.zeros_like(new_pos, dtype=np.float64)
                for c_i in range(3):
                    np.add.at(nrm, idx[:, c_i], cr)
                nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-10)
                pr["attributes"]["POSITION"] = add_acc(new_pos, 5126, "VEC3", 34962)
                pr["attributes"]["NORMAL"] = add_acc(nrm.astype(np.float32), 5126, "VEC3", 34962)
            elif mname == "Hair":
                hv, hn, huv, hj, hw, hidx = build_gondrong_hair()
                pr["attributes"]["POSITION"] = add_acc(hv, 5126, "VEC3", 34962)
                pr["attributes"]["NORMAL"] = add_acc(hn, 5126, "VEC3", 34962)
                pr["attributes"]["TEXCOORD_0"] = add_acc(huv, 5126, "VEC2", 34962)
                pr["attributes"]["JOINTS_0"] = add_acc(hj, 5121, "VEC4", 34962)
                pr["attributes"]["WEIGHTS_0"] = add_acc(hw, 5126, "VEC4", 34962)
                pr["indices"] = add_acc(hidx.reshape(-1, 1), 5123, "SCALAR", 34963)
                print(f"Replaced Hair with gondrong wolf-cut: {len(hv)} verts, {len(hidx)//3} tris")

    g.setdefault("asset", {}).setdefault("extras", {})["hero_ibot"] = 1
    full_bin = bytes(binary) + bytes(extra)
    bpad = (-len(full_bin)) % 4
    full_bin += b"\x00" * bpad
    g["buffers"][0]["byteLength"] = len(full_bin)
    jbytes = json.dumps(g, separators=(",", ":")).encode("utf-8")
    jpad = (-len(jbytes)) % 4
    jbytes += b" " * jpad
    total = 12 + 8 + len(jbytes) + 8 + len(full_bin)

    out = bytearray()
    out += struct.pack("<III", 0x46546C67, 2, total)
    out += struct.pack("<II", len(jbytes), 0x4E4F534A) + jbytes
    out += struct.pack("<II", len(full_bin), 0x004E4942) + full_bin
    DST.write_bytes(out)
    print(f"Wrote {DST} ({len(out)} bytes)")


if __name__ == "__main__":
    build()
