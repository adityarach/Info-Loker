"""Transplant synthesized Idle, Walk, Jog, Sprint, and Marshal clips from freshly built
MPFB2 game_engine rigs (npc_man_casual.glb / npc_woman_casual.glb) onto hero_studio_male.glb
and hero_studio_female.glb without touching Ruang Gaya morphs, skin PBR, or wardrobe parts.

Also applies:
  1. Hero back-shoulder shirt clearance + safe covered-skin culling on HeroBody (fixes torn
     back-shoulder skin bleed on Top_0..4 while keeping V-neck and neck intact).
  2. Female Hair_0 rear tip clearance outside Top_0.
  3. Clean 3D metallic `Prop_Whistle` mesh skinned 100% to `hand_l` aligned mathematically to
     sit directly at the hero's lips during `Marshal` (hidden during all other animations).
  4. Resets `extras['footwork']` so `plant_feet.py` bakes fresh zero-slip feet onto the new clips.
"""
import gc
import math
import sys
from pathlib import Path
import numpy as np
from scipy.spatial.transform import Rotation

sys.path.insert(0, str(Path(__file__).resolve().parent))
from fit_cast import Model, OUT


def _add_accessor(dst: Model, vals: np.ndarray, acc_type: str, comp_type: int = 5126, target=None) -> int:
    gc.collect()
    dtypes = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
    raw = np.ascontiguousarray(vals, dtype=dtypes[comp_type]).tobytes()
    views = dst.doc["bufferViews"]
    bv_idx = len(views)
    bv = dict(
        buffer=0,
        byteOffset=len(dst.buf) + len(dst.appended),
        byteLength=len(raw),
    )
    if target is not None:
        bv["target"] = target
    views.append(bv)
    dst.appended += raw + bytes(-len(raw) % 4)
    accs = dst.doc["accessors"]
    acc_idx = len(accs)
    acc = dict(
        bufferView=bv_idx,
        componentType=comp_type,
        count=len(vals),
        type=acc_type,
    )
    if comp_type == 5126:
        acc["min"] = vals.min(0).tolist() if vals.ndim > 1 else [float(vals.min())]
        acc["max"] = vals.max(0).tolist() if vals.ndim > 1 else [float(vals.max())]
    accs.append(acc)
    return acc_idx


def _build_whistle_world_mesh(mouth_w: np.ndarray):
    """Build a recognizable classic Indonesian jukir silver pea whistle in glTF world space
    positioned right at the hero's lips (`mouth_w` = (x, y, z) where +Z is forward, +Y is up).
    Returns (verts Nx3, normals Nx3, tris Mx3)."""
    mx, my, mz = float(mouth_w[0]), float(mouth_w[1]), float(mouth_w[2])
    verts = []
    tris = []

    def add_box(cx, cy, cz, sx, sy, sz, pitch_deg=0.0):
        base = len(verts)
        hx, hy, hz = sx * 0.5, sy * 0.5, sz * 0.5
        corners = np.array([
            [-hx, -hy, -hz], [hx, -hy, -hz], [hx, hy, -hz], [-hx, hy, -hz],
            [-hx, -hy,  hz], [hx, -hy,  hz], [hx, hy,  hz], [-hx, hy,  hz],
        ], dtype=np.float32)
        if abs(pitch_deg) > 1e-3:
            corners = Rotation.from_euler("x", pitch_deg, degrees=True).apply(corners).astype(np.float32)
        corners += np.array([cx, cy, cz], dtype=np.float32)
        verts.extend(corners.tolist())
        faces = [
            (0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7),
            (0, 1, 5), (0, 5, 4), (2, 3, 7), (2, 7, 6),
            (1, 2, 6), (1, 6, 5), (3, 0, 4), (3, 4, 7),
        ]
        for a, b, c in faces:
            tris.append([base + a, base + b, base + c])

    def add_x_cylinder(cx, cy, cz, radius, width, segs=18):
        """Horizontal drum cylinder along X (classic pea-whistle chamber)."""
        base = len(verts)
        hx = width * 0.5
        for sx in (-hx, hx):
            for i in range(segs):
                a = 2.0 * math.pi * i / segs
                verts.append([cx + sx, cy + radius * math.sin(a), cz + radius * math.cos(a)])
        c_l = len(verts)
        verts.append([cx - hx, cy, cz])
        c_r = len(verts)
        verts.append([cx + hx, cy, cz])
        for i in range(segs):
            ni = (i + 1) % segs
            # Outer barrel
            tris.append([base + i, base + ni, base + segs + ni])
            tris.append([base + i, base + segs + ni, base + segs + i])
            # Left cap (-X)
            tris.append([c_l, base + ni, base + i])
            # Right cap (+X)
            tris.append([c_r, base + segs + i, base + segs + ni])

    # 1. Flat mouthpiece entering lips cleanly (z = mz + 0.002 .. mz + 0.028)
    add_box(mx, my - 0.001, mz + 0.015, 0.015, 0.0085, 0.026, pitch_deg=6.0)
    # 2. Classic round metallic pea-chamber barrel right in front of lips (z = mz + 0.036)
    add_x_cylinder(mx, my - 0.005, mz + 0.036, radius=0.0125, width=0.0175, segs=20)
    # 3. Top air-window collar bridge connecting mouthpiece to drum
    add_box(mx, my + 0.003, mz + 0.028, 0.0165, 0.007, 0.016, pitch_deg=2.0)
    # 4. Small metal lanyard eyelet ring at front tip of whistle (z = mz + 0.050)
    add_x_cylinder(mx, my - 0.006, mz + 0.050, radius=0.0042, width=0.0045, segs=12)

    p = np.array(verts, dtype=np.float32)
    t = np.array(tris, dtype=np.uint32)
    n = np.zeros_like(p)
    a, b, c = p[t].transpose(1, 0, 2)
    fn = np.cross(b - a, c - a)
    for j in t.T:
        np.add.at(n, j, fn)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    return p, n.astype(np.float32), t


def _ensure_whistle_prop(dst: Model):
    """Add or update `Prop_Whistle` skinned 100% to `hand_l` positioned accurately at hero lips
    in `Marshal` frame 12 (hidden by default in Bevy, shown ONLY while playing Marshal!)."""
    hand_idx = dst.joints.index("hand_l")
    pose_m = dst.pose("Marshal")
    f_ref = min(12, len(pose_m) - 1)
    m_hand = pose_m[f_ref, hand_idx]  # 4x4: bind -> world at Marshal frame 12
    m_hand_inv = np.linalg.inv(m_hand)

    # Exact mouth position in Marshal frame 12 (accounts for torso angle & micro-nod!)
    teeth_m = dst.skin("Teeth_Main", pose_m[f_ref : f_ref + 1])[0]
    mouth_w = teeth_m.mean(0)
    # Shift slightly forward onto outer lips surface
    mouth_w = np.array([mouth_w[0], mouth_w[1] - 0.002, mouth_w[2] + 0.010], dtype=np.float32)

    p_w, n_w, tris = _build_whistle_world_mesh(mouth_w)
    # Transform from posed world space -> exact bind space of hand_l!
    p_bind = (m_hand_inv[:3, :3] @ p_w.T).T + m_hand_inv[:3, 3]
    n_bind = (m_hand_inv[:3, :3] @ n_w.T).T
    n_bind /= np.maximum(np.linalg.norm(n_bind, axis=1, keepdims=True), 1e-9)

    nv = len(p_bind)
    joints = np.zeros((nv, 4), dtype=np.uint8)
    joints[:, 0] = hand_idx
    weights = np.zeros((nv, 4), dtype=np.float32)
    weights[:, 0] = 1.0

    # Ensure crisp metallic chrome-silver PBR material exists for Prop_Whistle
    mat_idx = next(
        (i for i, mt in enumerate(dst.doc["materials"]) if mt.get("name") == "WhistleChromeMat"),
        None,
    )
    if mat_idx is None:
        mat_idx = len(dst.doc["materials"])
        dst.doc["materials"].append(
            dict(
                name="WhistleChromeMat",
                doubleSided=True,
                pbrMetallicRoughness=dict(
                    baseColorFactor=[0.84, 0.87, 0.91, 1.0],
                    metallicFactor=0.88,
                    roughnessFactor=0.22,
                ),
            )
        )

    pos_acc = _add_accessor(dst, p_bind.astype(np.float32), "VEC3", 5126, target=34962)
    nrm_acc = _add_accessor(dst, n_bind.astype(np.float32), "VEC3", 5126, target=34962)
    jnt_acc = _add_accessor(dst, joints, "VEC4", 5121, target=34962)
    wgt_acc = _add_accessor(dst, weights, "VEC4", 5126, target=34962)
    idx_acc = _add_accessor(dst, tris.reshape(-1), "SCALAR", 5123, target=34963)

    prim = dict(
        attributes=dict(
            POSITION=pos_acc,
            NORMAL=nrm_acc,
            JOINTS_0=jnt_acc,
            WEIGHTS_0=wgt_acc,
        ),
        indices=idx_acc,
        material=mat_idx,
    )

    existing = next((n for n in dst.nodes if n.get("name") == "Prop_Whistle"), None)
    if existing is not None:
        dst.doc["meshes"][existing["mesh"]]["primitives"] = [prim]
    else:
        mesh_idx = len(dst.doc["meshes"])
        dst.doc["meshes"].append(dict(name="Prop_Whistle", primitives=[prim]))
        hero_body_node = next(n for n in dst.nodes if n.get("name") == "HeroBody")
        parent_node = next(n for n in dst.nodes if n.get("name") == "HeroRig")
        node_idx = len(dst.nodes)
        dst.nodes.append(dict(name="Prop_Whistle", skin=hero_body_node["skin"], mesh=mesh_idx))
        parent_node.setdefault("children", []).append(node_idx)

    dst.parts["Prop_Whistle"] = prim
    # Verify landed whistle sits dead-center at lips during Marshal!
    check_w = dst.skin("Prop_Whistle", pose_m[f_ref : f_ref + 1])[0]
    err = float(np.linalg.norm(check_w.mean(0) - (mouth_w + np.array([0.0, -0.004, 0.032]))))
    assert err < 0.015, f"Whistle placement drift {err:.4f}m"
    print(f"  Baked 3D Prop_Whistle on hand_l -> lips target ({mouth_w[0]:+.3f},{mouth_w[1]:+.3f},{mouth_w[2]:+.3f}) OK")


def _fix_hero_back_shoulders_and_hair(dst: Model, is_female: bool):
    """Fix Hero back-shoulder shirt tear (Point 4) & female Hair_0 back cloth clipping idempotently:
    1. Inflate rear upper-shoulder/collar cloth on Top_0..4 where it came too close to HeroBody
       (prevents skin poking through back shoulders in Idle/Walk/Marshal).
    2. Safely cull strictly covered inner upper-back HeroBody triangles well below every top's
       collar line (preserving front V-neck, neck, and shoulders cleanly!).
    3. On female hero, gently nudge rear hanging Hair_0 tips back away from Top_0."""
    extras = dst.doc.setdefault("asset", {}).setdefault("extras", {})
    if extras.get("back_shoulder_v2"):
        return

    body_p = dst.part("HeroBody").copy()
    # 1. Push rear upper-back/shoulder region of Top_0..4 smoothly outward along -Z (back) & +Y (up)
    y_lo = 1.21 if is_female else 1.28
    y_hi = 1.40 if is_female else 1.46
    for ti in range(5):
        tname = f"Top_{ti}"
        if tname not in dst.parts:
            continue
        tp = dst.part(tname)
        # Smooth bell-shaped outward clearance on upper back & rear trapezius shoulder seam
        back_mask = np.clip((-tp[:, 2] + 0.015) / 0.065, 0.0, 1.0)
        y_mid = 0.5 * (y_lo + y_hi)
        y_half = 0.5 * (y_hi - y_lo)
        height_mask = np.clip(1.0 - np.abs(tp[:, 1] - y_mid) / y_half, 0.0, 1.0)
        x_mask = np.clip((0.23 - np.abs(tp[:, 0])) / 0.06, 0.0, 1.0)
        w = back_mask * height_mask * x_mask
        # Top_0 (default white t-shirt) had 10.8mm back-collar intrusion; give it +17mm clearance!
        z_push = (0.017 if ti == 0 else 0.010) * w
        y_lift = (0.010 if ti == 0 else 0.005) * w
        tp[:, 2] -= z_push
        tp[:, 1] += y_lift

        # Also check any individual Top_k back/shoulder vertex still within 8mm of HeroBody
        # (coarse vectorized upper-torso guard across y in [1.14..1.43])
        if ti == 0:
            near_b = body_p[(body_p[:, 1] > y_lo - 0.06) & (body_p[:, 1] < y_hi) & (body_p[:, 2] < 0.02)]
            if len(near_b) > 0:
                cand = np.where((tp[:, 1] > y_lo - 0.05) & (tp[:, 1] < y_hi) & (tp[:, 2] < 0.01))[0]
                if len(cand) > 0:
                    dmat = np.linalg.norm(tp[cand, None, :] - near_b[None, :, :], axis=2)
                    nearest_i = dmat.argmin(axis=1)
                    min_d = dmat[np.arange(len(cand)), nearest_i]
                    too_close = min_d < 0.0095
                    if np.any(too_close):
                        idx_c = cand[too_close]
                        nb_pts = near_b[nearest_i[too_close]]
                        out = tp[idx_c] - nb_pts
                        # Bias escape backward (-Z) and slightly up (+Y)
                        out[:, 2] = np.minimum(out[:, 2], -0.005)
                        out[:, 1] = np.maximum(out[:, 1], 0.002)
                        out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-6)
                        tp[idx_c] = nb_pts + out * 0.0105
        del tp

    # 2. Cull strictly hidden upper-back HeroBody triangles covered by ALL 5 tops
    # (well below the lowest rear collar line & away from arms/V-neck front!)
    part_b = dst.parts["HeroBody"]
    idx_acc = part_b["indices"]
    tris = dst.arr(idx_acc).reshape(-1, 3).copy()
    centers = body_p[tris].mean(axis=1)
    bx, by, bz = np.abs(centers[:, 0]), centers[:, 1], centers[:, 2]
    back_lo = 1.13 if is_female else 1.20
    back_hi = 1.31 if is_female else 1.385
    hidden_upper_back = (by > back_lo) & (by < back_hi) & (bz < -0.022) & (bx < (0.155 if is_female else 0.172))
    removed = int(hidden_upper_back.sum())
    if removed > 0:
        dst.replace(idx_acc, tris[~hidden_upper_back].reshape(-1, 1))
        print(f"  Culled {removed} hidden upper-back HeroBody tris (y={back_lo:.2f}..{back_hi:.2f}, z<-0.022)")

    # 3. On female hero, gently pull long back Hair_0 tips outward so they drape cleanly over Top_0
    if is_female and "Hair_0" in dst.parts:
        hp = dst.part("Hair_0")
        drape = np.clip((1.36 - hp[:, 1]) / 0.12, 0.0, 1.0) * np.clip((-0.03 - hp[:, 2]) / 0.05, 0.0, 1.0)
        hp[:, 2] -= 0.020 * drape
        print("  Cleared female Hair_0 rear tips over Top_0")

    extras["back_shoulder_v2"] = 1


def transplant_clips(
    src_path: Path,
    dst_path: Path,
    clip_names=("Idle", "Walk", "Jog", "Sprint", "Marshal"),
    is_female=False,
):
    src = Model(src_path)
    dst = Model(dst_path)
    dst_node_by_name = {n["name"]: i for i, n in enumerate(dst.nodes) if "name" in n}

    for cname in clip_names:
        sa = src.clips[cname]
        if cname in dst.clips:
            da = dst.clips[cname]
        else:
            da = dict(name=cname, samplers=[], channels=[])
            dst.doc["animations"].append(da)
            dst.clips[cname] = da

        new_samplers = []
        new_channels = []
        for ch in sa["channels"]:
            s_node_name = src.nodes[ch["target"]["node"]].get("name")
            if s_node_name not in dst_node_by_name:
                continue
            path = ch["target"]["path"]
            if path not in ("translation", "rotation", "scale"):
                continue
            samp = sa["samplers"][ch["sampler"]]
            in_vals = src.arr(samp["input"]).reshape(-1)
            out_vals = src.arr(samp["output"])

            in_acc = _add_accessor(dst, in_vals, "SCALAR", 5126)
            out_type = "VEC4" if path == "rotation" else "VEC3"
            out_acc = _add_accessor(dst, out_vals, out_type, 5126)
            s_idx = len(new_samplers)
            new_samplers.append(dict(input=in_acc, output=out_acc, interpolation=samp.get("interpolation", "LINEAR")))
            new_channels.append(dict(sampler=s_idx, target=dict(node=dst_node_by_name[s_node_name], path=path)))

        da["samplers"] = new_samplers
        da["channels"] = new_channels

    # Ground pelvis cleanly on all transplanted clips
    shoe = "Shoes_0" if "Shoes_0" in dst.parts else "Shoes_Main"
    root_node = next(n for n in dst.nodes if n.get("name") == "Root")
    up_in_root = Rotation.from_quat(root_node.get("rotation", [0.0, 0.0, 0.0, 1.0])).inv().apply([0.0, 1.0, 0.0])
    for cname in clip_names:
        da = dst.clips[cname]
        pose = dst.pose(cname)
        low = dst.skin(shoe, pose)[:, :, 1].min(1)
        exact = cname in ("Idle", "Walk", "Marshal")
        shift = 0.003 - (low if exact else np.full_like(low, low.min()))
        for ch in da["channels"]:
            if dst.nodes[ch["target"]["node"]].get("name") == "pelvis" and ch["target"]["path"] == "translation":
                out_i = da["samplers"][ch["sampler"]]["output"]
                tr_view = dst.arr(out_i)
                tr_view[:] = tr_view + shift[:, None] * up_in_root
                dst.doc["accessors"][out_i]["min"] = tr_view.min(0).tolist()
                dst.doc["accessors"][out_i]["max"] = tr_view.max(0).tolist()
                del tr_view
        low_after = dst.skin(shoe, dst.pose(cname))[:, :, 1].min(1)
        assert abs(low_after.min() - 0.003) < 0.002, (dst_path.name, cname, low_after.min())
        if exact:
            assert low_after.max() < 0.010, (dst_path.name, cname, low_after.max())
        print(f"  {dst_path.name} [{cname}]: min_y={low_after.min():.4f} max_y={low_after.max():.4f} OK")

    # Apply hero back-shoulder tear fix + bake 3D whistle prop on hand_l!
    _fix_hero_back_shoulders_and_hair(dst, is_female=is_female)
    _ensure_whistle_prop(dst)

    # Clear footwork marker so plant_feet.py bakes zero-slip contact on the new locomotion clips
    dst.doc.setdefault("asset", {}).setdefault("extras", {}).pop("footwork", None)

    dst.write(dst_path)
    print(f"Synced {clip_names} + BackFix + Whistle -> {dst_path.name} ({dst_path.stat().st_size / 1e6:.2f} MB)")


if __name__ == "__main__":
    transplant_clips(OUT / "npc_man_casual.glb", OUT / "hero_studio_male.glb", is_female=False)
    transplant_clips(OUT / "npc_woman_casual.glb", OUT / "hero_studio_female.glb", is_female=True)
