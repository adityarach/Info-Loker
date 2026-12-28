"""Build realistic GTA5-style customizable player GLB using MPFB2 + MakeHuman CC0 assets
inside Blender 5.3 headless.

Outputs:
  - apps/info_loker/assets/models/kota/hero_creator_male.glb (or _female.glb)
  - target/mpfb/preview_<gender>_front.png & _3q.png & _walk.png

Features:
  - Realistic MPFB2 anatomical human mesh (~19k verts -> masked inner torso/pelvis)
  - CC0 photo-derived skin (Principled BSDF BaseColor + Normal + Roughness)
  - High-poly glossy eyes, realistic alpha eyebrows, eyelashes, teeth
  - Toggleable CC0 alpha hair-cards (6 styles + bald), beards/mustaches (3), glasses (2)
  - Toggleable modular CC0 clothes: tops (3), bottoms (3), shoes (2)
  - 10 real facial Blender Shape Keys exported as glTF Morph Targets
  - 11 skeletal animations retargeted from man_casual_anim.glb (UAL1) in world-space delta
"""
import argparse
import gzip
import importlib
import json
import math
import os
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Quaternion, Vector

ROOT = Path(__file__).resolve().parents[2]
MPFB_DATA = Path(
    os.environ.get(
        "MPFB_DATA_DIR",
        r"C:\Users\60293\AppData\Roaming\Blender Foundation\Blender\5.3\extensions\.user\user_default\mpfb\data",
    )
)
MPFB_EXT = Path(
    r"C:\Users\60293\AppData\Roaming\Blender Foundation\Blender\5.3\extensions\user_default\mpfb\data"
)
SRC_ANIM_GLB = ROOT / "apps/info_loker/assets/models/kota/man_casual_anim.glb"
OUT_DIR = ROOT / "apps/info_loker/assets/models/kota"
PREVIEW_DIR = ROOT / "target/mpfb"

ANIM_NAMES = [
    "Idle", "IdleTalk", "Walk", "Jog", "Sprint",
    "Interact", "Give", "Wave", "Drive", "Sit", "Ride", "Marshal",
]

# UAL1 (man_casual_anim.glb) -> MPFB2 `game_engine` bone map
BONE_MAP = {
    "Hips": "pelvis",
    "Abdomen": "spine_01",
    "Torso": "spine_02",
    "Chest": "spine_03",
    "Neck": "neck_01",
    "Head": "head",
    "UpperArm.L": "upperarm_l",
    "LowerArm.L": "lowerarm_l",
    "Hand.L": "hand_l",
    "UpperArm.R": "upperarm_r",
    "LowerArm.R": "lowerarm_r",
    "Hand.R": "hand_r",
    "UpperLeg.L": "thigh_l",
    "LowerLeg.L": "calf_l",
    "Foot.L": "foot_l",
    "UpperLeg.R": "thigh_r",
    "LowerLeg.R": "calf_r",
    "Foot.R": "foot_r",
}


def di(pkg_suffix, attr):
    for name in list(sys.modules):
        if name.endswith(pkg_suffix):
            mod = importlib.import_module(name)
            if hasattr(mod, attr):
                return getattr(mod, attr)
    raise RuntimeError(f"Could not resolve MPFB module {pkg_suffix}.{attr}")


def find_target(*rel_candidates):
    for rel in rel_candidates:
        p = MPFB_EXT / "targets" / rel
        if p.exists():
            return p
        p2 = MPFB_EXT / "targets" / (rel + ".gz")
        if p2.exists():
            return p2
    return None


def list_targets_matching(folder, keywords):
    d = MPFB_EXT / "targets" / folder
    if not d.exists():
        return []
    hits = []
    for f in sorted(d.glob("*.target*")):
        if all(k in f.name for k in keywords):
            hits.append(f)
    return hits


def ensure_asset(rel):
    p = MPFB_DATA / rel
    if not p.exists():
        raise FileNotFoundError(f"Missing CC0 asset: {p}")
    return str(p)


def normalize_principled(obj, *, alpha_mask=False, alpha_cutoff=0.35, glass=False, roughness=None, base_tint=None, max_tex=1024, double_sided=False):
    """Ensure every material on `obj` exports cleanly to glTF Principled BSDF for Bevy 0.20."""
    if not obj.data or not hasattr(obj.data, "materials"):
        return
    for slot in obj.material_slots:
        mat = slot.material
        if not mat or not mat.use_nodes:
            continue
        if double_sided:
            mat.use_backface_culling = False
        nt = mat.node_tree
        bsdf = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if not bsdf:
            continue
        if glass:
            bsdf.inputs["Base Color"].default_value = (0.78, 0.86, 0.92, 0.28)
            bsdf.inputs["Alpha"].default_value = 0.28
            bsdf.inputs["Roughness"].default_value = 0.08
            bsdf.inputs["Metallic"].default_value = 0.05
            mat.surface_render_method = "BLENDED"
            continue
        if base_tint is not None and not bsdf.inputs["Base Color"].is_linked:
            bsdf.inputs["Base Color"].default_value = (*base_tint, 1.0)
        if roughness is not None and not bsdf.inputs["Roughness"].is_linked:
            bsdf.inputs["Roughness"].default_value = roughness
        if alpha_mask:
            # Ensure Alpha is linked from Base Color texture Alpha if MAKESKIN left it unlinked
            inp = bsdf.inputs["Alpha"]
            if not inp.is_linked and bsdf.inputs["Base Color"].is_linked:
                bc_node = bsdf.inputs["Base Color"].links[0].from_node
                if bc_node.type == "TEX_IMAGE" and "Alpha" in bc_node.outputs:
                    nt.links.new(bc_node.outputs["Alpha"], inp)
            if inp.is_linked:
                src_socket = inp.links[0].from_socket
                if src_socket.node.type != "MATH":
                    gt = nt.nodes.new("ShaderNodeMath")
                    gt.operation = "GREATER_THAN"
                    gt.inputs[1].default_value = alpha_cutoff
                    nt.links.new(src_socket, gt.inputs[0])
                    nt.links.new(gt.outputs["Value"], inp)
            mat.use_backface_culling = False
            if hasattr(mat, "surface_render_method"):
                mat.surface_render_method = "DITHERED"
        else:
            # CRITICAL for Bevy glTF! Unlink Alpha on opaque skin/clothes/shoes/eyes/teeth
            # so glTF exports alphaMode=OPAQUE instead of BLEND depth-sorting glitches!
            inp = bsdf.inputs["Alpha"]
            for lk in list(inp.links):
                nt.links.remove(lk)
            inp.default_value = 1.0
            if hasattr(mat, "surface_render_method"):
                mat.surface_render_method = "DITHERED"
        # Downsize huge textures in-place (in memory only!) so GLB stays compact and fast on Intel Arc
        for node in nt.nodes:
            if node.type == "TEX_IMAGE" and node.image is not None:
                im = node.image
                try:
                    w, h = im.size[0], im.size[1]
                    if max(w, h) > max_tex:
                        scale = max_tex / max(w, h)
                        nw = max(4, int(round(w * scale)))
                        nh = max(4, int(round(h * scale)))
                        im.scale(nw, nh)
                except Exception:
                    pass


def add_combined_morph(basemesh, TargetService, name, target_specs):
    """Create a named Blender shape key combining one or more MPFB2 targets."""
    if not target_specs:
        return False
    if basemesh.data.shape_keys is None:
        basemesh.shape_key_add(name="Basis", from_mix=False)
    # Build additive deltas relative to Basis using TargetService temp keys
    basis_co = [v.co.copy() for v in basemesh.data.vertices]
    # Current live basis coordinates with current macro already applied are stored in Basis if just initialized
    sk_basis = basemesh.data.shape_keys.key_blocks[0]
    deltas = [Vector((0.0, 0.0, 0.0)) for _ in range(len(basis_co))]
    loaded = 0
    for path, w in target_specs:
        if path is None or not Path(path).exists():
            continue
        tmp_name = f"__tmp_{name}_{loaded}"
        TargetService.load_target(basemesh, str(path), weight=1.0, name=tmp_name)
        kb = basemesh.data.shape_keys.key_blocks.get(tmp_name)
        if kb is not None:
            for i in range(len(deltas)):
                deltas[i] += (kb.data[i].co - sk_basis.data[i].co) * w
            basemesh.shape_key_remove(kb)
            loaded += 1
    if loaded == 0:
        return False
    sk = basemesh.shape_key_add(name=name, from_mix=False)
    sk.slider_min = 0.0
    sk.slider_max = 1.0
    sk.value = 0.0
    for i in range(len(deltas)):
        sk.data[i].co = sk_basis.data[i].co + deltas[i]
    return True


def remove_clothes_masks_and_helpers(basemesh):
    """Remove clothes Mask modifiers AND permanently strip internal MakeHuman helper vertices
    (not in 'body' vertex group) so glTF exports clean human anatomy with zero helper boxes!
    MUST be called AFTER all mhclo assets (hair/eyes/clothes) have been fitted."""
    for m in list(basemesh.modifiers):
        if m.type == "MASK":
            basemesh.modifiers.remove(m)
    vg = basemesh.vertex_groups.get("body")
    if vg is None:
        return
    # Delete non-body verts via Edit Mode so UV maps, vertex weights & shape keys all stay intact!
    bpy.ops.object.select_all(action="DESELECT")
    basemesh.select_set(True)
    bpy.context.view_layer.objects.active = basemesh
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="DESELECT")
    bpy.ops.object.vertex_group_set_active(group="body")
    bpy.ops.object.vertex_group_select()
    bpy.ops.mesh.select_all(action="INVERT")
    bpy.ops.mesh.delete(type="VERT")
    bpy.ops.object.mode_set(mode="OBJECT")
    print(f"Stripped helper geometry -> HeroBody has {len(basemesh.data.vertices)} clean verts")


def bone_frame(direction, hint):
    """Build pure orthonormal 3x3 basis with col[1] = direction and col[2] aligned to hint."""
    y = direction.normalized()
    h = hint - y * hint.dot(y)
    if h.length < 1e-4:
        alt = Vector((0.0, 0.0, 1.0)) if abs(y.z) < 0.9 else Vector((1.0, 0.0, 0.0))
        h = alt - y * alt.dot(y)
    z = h.normalized()
    x = y.cross(z).normalized()
    z = x.cross(y).normalized()
    return Matrix((x, y, z)).transposed()


def _eval_periodic(knots, u):
    """Smooth periodic Catmull-Rom spline over normalized phase u in [0, 1)."""
    u = u % 1.0
    n = len(knots)
    # Find enclosing segment
    idx = 0
    for i in range(n):
        t0 = knots[i][0]
        t1 = knots[(i + 1) % n][0] + (1.0 if i == n - 1 else 0.0)
        uu = u + (1.0 if u < knots[0][0] else 0.0)
        if t0 <= uu <= t1:
            idx = i
            local_t = (uu - t0) / max(t1 - t0, 1e-6)
            break
    else:
        local_t = 0.0
    p0 = knots[(idx - 1) % n][1]
    p1 = knots[idx][1]
    p2 = knots[(idx + 1) % n][1]
    p3 = knots[(idx + 2) % n][1]
    t = local_t
    t2 = t * t
    t3 = t2 * t
    return 0.5 * (
        (2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3
    )


def _set_world_bone_rot(dst_rig, db_name, target_world_rot, dst_mw_rot, dst_mw_rot_inv, frame):
    db_p = dst_rig.pose.bones.get(db_name)
    if db_p is None:
        return
    parent = db_p.parent
    if parent is None:
        rest_local = db_p.bone.matrix_local.to_3x3().to_quaternion().to_matrix()
        basis = rest_local.transposed() @ (dst_mw_rot_inv @ target_world_rot)
    else:
        rest_rel = (
            parent.bone.matrix_local.to_3x3().to_quaternion().to_matrix().transposed()
            @ db_p.bone.matrix_local.to_3x3().to_quaternion().to_matrix()
        )
        par_cur = (dst_mw_rot @ parent.matrix.to_3x3()).to_quaternion().to_matrix()
        basis = (par_cur @ rest_rel).transposed() @ target_world_rot
    db_p.rotation_mode = "QUATERNION"
    db_p.rotation_quaternion = basis.to_quaternion().normalized()
    db_p.keyframe_insert(data_path="rotation_quaternion", frame=frame)
    bpy.context.view_layer.update()


def _relax_fingers(dst_rig, frame, curl_scale=1.0, sides=("l", "r"), thumb_curl=16.0):
    """Apply natural relaxed finger curvature around each phalanx's true anatomical hinge
    axis (local +X on MPFB2 game_engine rig) so hands never look like splayed robot claws."""
    specs = [
        ("index", (14.0, 22.0, 14.0)),
        ("middle", (18.0, 26.0, 16.0)),
        ("ring", (22.0, 30.0, 18.0)),
        ("pinky", (26.0, 34.0, 20.0)),
    ]
    for side in sides:
        for fname, degs in specs:
            for seg_i, deg in enumerate(degs, 1):
                pb = dst_rig.pose.bones.get(f"{fname}_0{seg_i}_{side}")
                if pb is None:
                    continue
                pb.rotation_mode = "QUATERNION"
                pb.rotation_quaternion = Quaternion((1.0, 0.0, 0.0), math.radians(deg * curl_scale))
                pb.keyframe_insert(data_path="rotation_quaternion", frame=frame)
        for tseg, tdeg in (("thumb_01", 8.0), ("thumb_02", thumb_curl), ("thumb_03", 10.0)):
            tb = dst_rig.pose.bones.get(f"{tseg}_{side}")
            if tb is not None:
                tb.rotation_mode = "QUATERNION"
                tb.rotation_quaternion = Quaternion((1.0, 0.0, 0.0), math.radians(tdeg * curl_scale))
                tb.keyframe_insert(data_path="rotation_quaternion", frame=frame)


def _compute_anatomical_bases(dst_rig, dst_mw_rot):
    """Build zero-twist world-space standing bases on MPFB2 game_engine rig:
    - `rest_w`: exact orthonormal world rotation of every bone in rest pose.
    - `arm_base`: pure coronal drop (world Y) + pure elbow-hinge unbend (world X) so arms
      hang naturally beside hips with palms facing inward toward thighs (ZERO axial twist!).
    - `leg_base`: pure coronal adduction (world Y) removing MPFB2's +6°/-6° splayed A-pose
      thighs/calves so feet stand/walk on a natural ~16 cm anatomical track beneath hips."""
    rest_w = {}
    for b in dst_rig.data.bones:
        rest_w[b.name] = (dst_mw_rot @ b.matrix_local.to_3x3()).to_quaternion().to_matrix()

    arm_base = {}
    leg_base = {}
    for side, sgn in (("l", 1.0), ("r", -1.0)):
        ub = dst_rig.data.bones[f"upperarm_{side}"]
        lb = dst_rig.data.bones[f"lowerarm_{side}"]
        u_dir = (dst_mw_rot @ (ub.tail_local - ub.head_local)).normalized()
        l_dir = (dst_mw_rot @ (lb.tail_local - lb.head_local)).normalized()
        # Measure exact coronal splay of upperarm from vertical (-Z) and drop to ~6° relaxed hang
        splay_deg = math.degrees(math.atan2(sgn * u_dir.x, max(-u_dir.z, 1e-4)))
        drop_deg = max(0.0, splay_deg - 6.2)
        q_drop = Matrix.Rotation(math.radians(sgn * drop_deg), 3, "Y")
        # Measure exact sagittal elbow bend after coronal drop and unbend purely around world X
        l_dropped = q_drop @ l_dir
        elbow_rest_deg = math.degrees(math.atan2(-l_dropped.y, max(-l_dropped.z, 1e-4)))
        q_unbend = Matrix.Rotation(math.radians(elbow_rest_deg), 3, "X")
        arm_base[f"upperarm_{side}"] = q_drop @ rest_w[f"upperarm_{side}"]
        arm_base[f"lowerarm_{side}"] = q_unbend @ q_drop @ rest_w[f"lowerarm_{side}"]
        arm_base[f"hand_{side}"] = q_unbend @ q_drop @ rest_w[f"hand_{side}"]

        # Measure & remove MPFB2's outward A-pose thigh/calf splay (was ~+6° each -> 36cm apart!)
        tb = dst_rig.data.bones[f"thigh_{side}"]
        cb = dst_rig.data.bones[f"calf_{side}"]
        t_dir = (dst_mw_rot @ (tb.tail_local - tb.head_local)).normalized()
        c_dir = (dst_mw_rot @ (cb.tail_local - cb.head_local)).normalized()
        t_splay = math.degrees(math.atan2(sgn * t_dir.x, max(-t_dir.z, 1e-4)))
        t_fwd = math.degrees(math.atan2(-t_dir.y, max(-t_dir.z, 1e-4)))
        c_splay = math.degrees(math.atan2(sgn * c_dir.x, max(-c_dir.z, 1e-4)))
        c_fwd = math.degrees(math.atan2(-c_dir.y, max(-c_dir.z, 1e-4)))
        # Adduct thigh slightly past vertical (-1.2° inward) so foot lands directly under hip center
        q_thigh = (
            Matrix.Rotation(math.radians(sgn * (t_splay + 1.2)), 3, "Y")
            @ Matrix.Rotation(math.radians(t_fwd), 3, "X")
        )
        q_calf = (
            Matrix.Rotation(math.radians(sgn * (c_splay + 0.4)), 3, "Y")
            @ Matrix.Rotation(math.radians(c_fwd), 3, "X")
        )
        q_foot = Matrix.Rotation(math.radians(sgn * (c_splay * 0.45)), 3, "Y")
        leg_base[f"thigh_{side}"] = q_thigh @ rest_w[f"thigh_{side}"]
        leg_base[f"calf_{side}"] = q_calf @ rest_w[f"calf_{side}"]
        leg_base[f"foot_{side}"] = q_foot @ rest_w[f"foot_{side}"]
        if f"ball_{side}" in rest_w:
            leg_base[f"ball_{side}"] = q_foot @ rest_w[f"ball_{side}"]

    return rest_w, arm_base, leg_base


def _solve_2bone_ik_world(shoulder, a_len, b_len, target, pole_hint):
    """Exact 2-bone analytical IK in world space returning elbow position."""
    to_t = target - shoulder
    dist = to_t.length
    max_reach = max(a_len + b_len - 0.004, 0.05)
    min_reach = abs(a_len - b_len) + 0.01
    d = max(min_reach, min(dist, max_reach))
    axis = to_t.normalized() if dist > 1e-5 else Vector((0.0, -1.0, 0.0))
    along = (a_len * a_len - b_len * b_len + d * d) / (2.0 * d)
    bend = math.sqrt(max(a_len * a_len - along * along, 0.0))
    pole = pole_hint - axis * pole_hint.dot(axis)
    if pole.length < 1e-4:
        pole = Vector((0.0, 0.0, -1.0)) - axis * (-axis.z)
    pole.normalize()
    return shoulder + axis * along + pole * bend


def _synthesize_idle_clip(dst_rig, n_frames, dst_mw_rot, dst_mw_rot_inv, dst_mw_inv):
    """Synthesize calm, grounded, anatomically natural standing Idle with relaxed hanging arms
    (palms facing inward toward thighs, NEVER supinated outward!), narrow balanced stance,
    gentle chest breathing, and subtle organic weight shift & head glance."""
    rest_w, arm_base, leg_base = _compute_anatomical_bases(dst_rig, dst_mw_rot)

    act = bpy.data.actions.new(name="Idle")
    act.use_fake_user = True
    dst_rig.animation_data.action = act
    if hasattr(act, "slots") and len(act.slots) > 0:
        dst_rig.animation_data.action_slot = act.slots[0]

    d_pelvis = dst_rig.pose.bones["pelvis"]
    d_rest_w = dst_rig.matrix_world @ d_pelvis.bone.head_local

    for fi in range(n_frames + 1):
        frame = fi + 1
        p = fi / float(n_frames)
        ang = p * 2.0 * math.pi
        breath = math.sin(ang)
        sway = math.sin(ang * 0.5) if fi < n_frames else 0.0
        # Periodic weight sway over full cycle
        w_sway = math.sin(ang)

        # Gentle grounded pelvis micro-shift
        dz = -0.008 + 0.0025 * breath
        dx = 0.008 * w_sway
        target_arm = dst_mw_inv @ (d_rest_w + Vector((dx, 0.0, dz)))
        d_pelvis.location = d_pelvis.bone.matrix_local.inverted() @ target_arm
        d_pelvis.keyframe_insert(data_path="location", frame=frame)

        # Upright natural human posture
        q_pelv = Matrix.Rotation(math.radians(1.2 * w_sway), 3, "Y") @ Matrix.Rotation(math.radians(-1.0), 3, "X")
        _set_world_bone_rot(dst_rig, "pelvis", q_pelv @ rest_w["pelvis"], dst_mw_rot, dst_mw_rot_inv, frame)
        for bname, p_deg, r_deg, y_deg in [
            ("spine_01", 0.5, -0.5 * w_sway, 0.0),
            ("spine_02", 0.8 + 0.9 * breath, -0.6 * w_sway, 0.0),
            ("spine_03", 1.1 + 1.2 * breath, -0.4 * w_sway, 1.0 * math.sin(ang)),
            ("neck_01", -0.5, 0.0, 1.4 * math.sin(ang)),
            ("head", -0.8 + 0.7 * math.sin(ang * 2.0), 0.6 * math.cos(ang), 3.0 * math.sin(ang)),
        ]:
            if bname not in rest_w:
                continue
            q_s = (
                Matrix.Rotation(math.radians(y_deg), 3, "Z")
                @ Matrix.Rotation(math.radians(r_deg), 3, "Y")
                @ Matrix.Rotation(math.radians(p_deg), 3, "X")
            )
            _set_world_bone_rot(dst_rig, bname, q_s @ rest_w[bname], dst_mw_rot, dst_mw_rot_inv, frame)

        # Relaxed arms hanging close to sides with soft 11° elbow bend & inward-facing palms!
        for side, sgn in (("l", 1.0), ("r", -1.0)):
            cname = f"clavicle_{side}"
            if cname in rest_w:
                q_cl = Matrix.Rotation(math.radians(sgn * (-1.2 + 0.5 * breath)), 3, "Y")
                _set_world_bone_rot(dst_rig, cname, q_cl @ rest_w[cname], dst_mw_rot, dst_mw_rot_inv, frame)
            # Small comfortable clearance from hips (-2.5° outward) & relaxed 2° forward hang
            q_ua = (
                Matrix.Rotation(math.radians(-1.5 + 0.8 * breath), 3, "X")
                @ Matrix.Rotation(math.radians(sgn * -2.8), 3, "Y")
            )
            _set_world_bone_rot(dst_rig, f"upperarm_{side}", q_ua @ arm_base[f"upperarm_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            q_la = q_ua @ Matrix.Rotation(math.radians(-(11.5 + 1.2 * breath)), 3, "X")
            _set_world_bone_rot(dst_rig, f"lowerarm_{side}", q_la @ arm_base[f"lowerarm_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            # Subtle wrist relaxation keeping palms facing thighs
            q_ha = q_la @ Matrix.Rotation(math.radians(3.0), 3, "X")
            _set_world_bone_rot(dst_rig, f"hand_{side}", q_ha @ arm_base[f"hand_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)

        # Balanced, natural street stance (feet ~19 cm apart, relaxed slightly unlocked knees)
        for side, sgn in (("l", 1.0), ("r", -1.0)):
            out_splay = sgn * -1.8  # comfortable ~2° natural stance width (NOT wide A-pose!)
            q_th = Matrix.Rotation(math.radians(out_splay), 3, "Y") @ Matrix.Rotation(math.radians(-2.5), 3, "X")
            q_ca = Matrix.Rotation(math.radians(out_splay), 3, "Y") @ Matrix.Rotation(math.radians(3.0), 3, "X")
            q_ft = Matrix.Rotation(math.radians(sgn * 4.0), 3, "Z") @ Matrix.Rotation(math.radians(-0.5), 3, "X")
            _set_world_bone_rot(dst_rig, f"thigh_{side}", q_th @ leg_base[f"thigh_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            _set_world_bone_rot(dst_rig, f"calf_{side}", q_ca @ leg_base[f"calf_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            _set_world_bone_rot(dst_rig, f"foot_{side}", q_ft @ leg_base[f"foot_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            if f"ball_{side}" in leg_base:
                _set_world_bone_rot(dst_rig, f"ball_{side}", q_ft @ leg_base[f"ball_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)

        _relax_fingers(dst_rig, frame, curl_scale=0.68)

    track = dst_rig.animation_data.nla_tracks.new()
    track.name = "Idle"
    strip = track.strips.new("Idle", 1, act)
    strip.name = "Idle"
    print(f"  Synthesized natural Idle: frames 1..{n_frames + 1}")
    return act


def _synthesize_marshal_clip(dst_rig, n_frames, dst_mw_rot, dst_mw_rot_inv, dst_mw_inv):
    """Synthesize authentic Indonesian Juru Parkir (Tukang Parkir) marshaling animation:
    - Left hand holds 3D whistle cleanly at the lips (2-bone IK + natural lowered elbow pole).
    - Right hand performs chest-height Indonesian parking gestures:
      0.00..0.64: two crisp inward beckon sweeps ('terus... terus...')
      0.64..0.88: crisp open-palm forward halt ('op! stop!')
      0.88..1.00: smooth return to beckon start.
    NEVER raises arms high overhead!"""
    rest_w, arm_base, leg_base = _compute_anatomical_bases(dst_rig, dst_mw_rot)

    # Measure exact mouth center in rest world space (from Teeth_Main if present, else head bone)
    teeth = bpy.data.objects.get("Teeth_Main")
    head_b = dst_rig.data.bones["head"]
    head_rest_w = dst_rig.matrix_world @ head_b.head_local
    if teeth is not None and teeth.data and len(teeth.data.vertices) > 0:
        tpts = [teeth.matrix_world @ v.co for v in teeth.data.vertices]
        mouth_rest = sum(tpts, Vector((0.0, 0.0, 0.0))) / len(tpts)
    else:
        mouth_rest = head_rest_w + Vector((0.0, -0.072, -0.025))

    # Measure upperarm_l and lowerarm_l bone lengths
    ua_l = dst_rig.data.bones["upperarm_l"]
    la_l = dst_rig.data.bones["lowerarm_l"]
    ha_l = dst_rig.data.bones["hand_l"]
    a_len = ((dst_rig.matrix_world @ ua_l.tail_local) - (dst_rig.matrix_world @ ua_l.head_local)).length
    b_len = ((dst_rig.matrix_world @ la_l.tail_local) - (dst_rig.matrix_world @ la_l.head_local)).length
    u_rest_dir = (dst_mw_rot @ (ua_l.tail_local - ua_l.head_local)).normalized()
    l_rest_dir = (dst_mw_rot @ (la_l.tail_local - la_l.head_local)).normalized()

    # Right arm smooth periodic curves: chest-height beckons ('terus... terus...') then forward 'op!'
    # Upper arm stays relaxed below shoulder (-26°..-36° during beckon, -56° for forward chest-height 'op!')
    r_ua_pitch_k = [(0.00, -26.0), (0.15, -34.0), (0.30, -26.0), (0.45, -34.0), (0.60, -56.0), (0.84, -56.0), (0.94, -30.0)]
    r_ua_abduct_k = [(0.00, 14.0), (0.15, 16.0), (0.30, 14.0), (0.45, 16.0), (0.60, 8.0), (0.84, 8.0), (0.94, 13.0)]
    r_elbow_k = [(0.00, 56.0), (0.15, 102.0), (0.30, 54.0), (0.45, 102.0), (0.60, 26.0), (0.84, 24.0), (0.94, 52.0)]
    r_stop_k = [(0.00, 0.0), (0.48, 0.0), (0.59, 1.0), (0.85, 1.0), (0.95, 0.0)]

    # Exact world-space right-hand target for unmistakable Indonesian 'OP! STOP!' open palm facing forward (-Y),
    # fingers pointing UP (+Z), thumb inward (+X)
    e_x_stop = Vector((0.0, -0.97, -0.24)).normalized()
    e_z_stop = Vector((0.0, 0.24, -0.97)).normalized()
    e_y_stop = e_z_stop.cross(e_x_stop).normalized()
    e_z_stop = e_x_stop.cross(e_y_stop).normalized()
    r_hand_stop_w = Matrix((e_x_stop, e_y_stop, e_z_stop)).transposed() @ arm_base["hand_r"]
    # Exact world-space right-hand target for inward chest beckon ('terus... terus...'):
    # palm faces chest/back (+Y) & inward (+X), fingers angled up-inward
    e_x_beck = Vector((0.55, 0.80, -0.22)).normalized()
    e_z_beck = Vector((-0.38, -0.02, -0.92)).normalized()
    e_y_beck = e_z_beck.cross(e_x_beck).normalized()
    e_z_beck = e_x_beck.cross(e_y_beck).normalized()
    r_hand_beck_w = Matrix((e_x_beck, e_y_beck, e_z_beck)).transposed() @ arm_base["hand_r"]

    act = bpy.data.actions.new(name="Marshal")
    act.use_fake_user = True
    dst_rig.animation_data.action = act
    if hasattr(act, "slots") and len(act.slots) > 0:
        dst_rig.animation_data.action_slot = act.slots[0]

    d_pelvis = dst_rig.pose.bones["pelvis"]
    d_rest_w = dst_rig.matrix_world @ d_pelvis.bone.head_local

    for fi in range(n_frames + 1):
        frame = fi + 1
        p = fi / float(n_frames)
        ang = p * 2.0 * math.pi

        # 1. Grounded attentive stance with subtle weight shift synced to beckon/stop
        dz = -0.012 + 0.004 * math.sin(2.0 * ang)
        dx = -0.010 * math.sin(ang)
        target_arm = dst_mw_inv @ (d_rest_w + Vector((dx, 0.0, dz)))
        d_pelvis.location = d_pelvis.bone.matrix_local.inverted() @ target_arm
        d_pelvis.keyframe_insert(data_path="location", frame=frame)

        # Torso angled ~8° left so right marshaling arm has clear sightline to the driver
        q_pelv = Matrix.Rotation(math.radians(5.0), 3, "Z") @ Matrix.Rotation(math.radians(-2.0), 3, "X")
        _set_world_bone_rot(dst_rig, "pelvis", q_pelv @ rest_w["pelvis"], dst_mw_rot, dst_mw_rot_inv, frame)

        # Whistle puff micro-nod on beat 1 (0.15), beat 2 (0.47), and long stop blow (0.68..0.82)
        nod = -2.2 * math.exp(-((p - 0.16) / 0.07) ** 2) - 2.2 * math.exp(-((p - 0.48) / 0.07) ** 2) - 3.0 * math.exp(-((p - 0.74) / 0.09) ** 2)
        for bname, y_deg, p_deg in [
            ("spine_01", 6.5, -1.5),
            ("spine_02", 8.0, -2.0),
            ("spine_03", 9.0, -2.2),
            ("neck_01", 3.5, -1.5 + nod * 0.4),
            ("head", 0.0, -1.0 + nod),
        ]:
            if bname not in rest_w:
                continue
            q_s = Matrix.Rotation(math.radians(y_deg), 3, "Z") @ Matrix.Rotation(math.radians(p_deg), 3, "X")
            _set_world_bone_rot(dst_rig, bname, q_s @ rest_w[bname], dst_mw_rot, dst_mw_rot_inv, frame)

        # 2. Legs: stable slightly wider street-marshal stance (~24 cm apart)
        for side, sgn in (("l", 1.0), ("r", -1.0)):
            splay = sgn * -3.2
            q_th = Matrix.Rotation(math.radians(splay), 3, "Y") @ Matrix.Rotation(math.radians(-4.5), 3, "X")
            q_ca = Matrix.Rotation(math.radians(splay), 3, "Y") @ Matrix.Rotation(math.radians(6.5), 3, "X")
            q_ft = Matrix.Rotation(math.radians(sgn * 7.0), 3, "Z") @ Matrix.Rotation(math.radians(-1.5), 3, "X")
            _set_world_bone_rot(dst_rig, f"thigh_{side}", q_th @ leg_base[f"thigh_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            _set_world_bone_rot(dst_rig, f"calf_{side}", q_ca @ leg_base[f"calf_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            _set_world_bone_rot(dst_rig, f"foot_{side}", q_ft @ leg_base[f"foot_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            if f"ball_{side}" in leg_base:
                _set_world_bone_rot(dst_rig, f"ball_{side}", q_ft @ leg_base[f"ball_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)

        # 3. LEFT ARM: exact 2-bone world IK bringing left hand & whistle right to lips!
        if "clavicle_l" in rest_w:
            q_cl_l = Matrix.Rotation(math.radians(8.0), 3, "Z") @ Matrix.Rotation(math.radians(-6.0), 3, "Y")
            _set_world_bone_rot(dst_rig, "clavicle_l", q_cl_l @ rest_w["clavicle_l"], dst_mw_rot, dst_mw_rot_inv, frame)

        # Measure live head & left shoulder world positions after torso + clavicle update
        head_cur_w = dst_rig.matrix_world @ dst_rig.pose.bones["head"].head
        mouth_cur = mouth_rest + (head_cur_w - head_rest_w)
        shoulder_l = dst_rig.matrix_world @ dst_rig.pose.bones["upperarm_l"].head
        # Place wrist cleanly left-front-below lips so fingertips support the whistle from below-side
        # without ever blocking the face or nose (male taller rig gets slightly lower Z offset).
        is_tall_rig = mouth_rest.z > 1.45
        wrist_goal = mouth_cur + (
            Vector((0.096, -0.092, -0.112)) if is_tall_rig else Vector((0.086, -0.090, -0.076))
        )
        # Natural lowered forward-left elbow pole (relaxed near ribs, zero chicken-wing!)
        elbow_l = _solve_2bone_ik_world(shoulder_l, a_len, b_len, wrist_goal, Vector((0.52, -0.28, -0.80)))

        u_goal = (elbow_l - shoulder_l).normalized()
        l_goal = (wrist_goal - elbow_l).normalized()
        q_ua_l = u_rest_dir.rotation_difference(u_goal).to_matrix() @ rest_w["upperarm_l"]
        _set_world_bone_rot(dst_rig, "upperarm_l", q_ua_l, dst_mw_rot, dst_mw_rot_inv, frame)
        q_la_l = l_rest_dir.rotation_difference(l_goal).to_matrix() @ rest_w["lowerarm_l"]
        _set_world_bone_rot(dst_rig, "lowerarm_l", q_la_l, dst_mw_rot, dst_mw_rot_inv, frame)

        # Keep left wrist straight & graceful: blend forearm axis toward whistle side grip
        whistle_grip = mouth_cur + Vector((0.012, -0.036, -0.006))
        f_dir = ((whistle_grip - wrist_goal).normalized() * 0.58 + l_goal * 0.42).normalized()
        e_z = -f_dir
        up_h = Vector((0.0, 0.0, -1.0))
        e_y = (up_h - e_z * up_h.dot(e_z)).normalized()
        e_x = e_y.cross(e_z).normalized()
        e_y = e_z.cross(e_x).normalized()
        r_hand_l = Matrix((e_x, e_y, e_z)).transposed() @ arm_base["hand_l"]
        _set_world_bone_rot(dst_rig, "hand_l", r_hand_l, dst_mw_rot, dst_mw_rot_inv, frame)

        # Left hand fingers gently pinch the whistle barrel (index/thumb pinched, others naturally curled)
        _relax_fingers(dst_rig, frame, curl_scale=0.95, sides=("l",), thumb_curl=18.0)

        # 4. RIGHT ARM: chest-height Indonesian jukir beckon ('terus... terus...') & open-palm halt ('op!')
        ua_p = _eval_periodic(r_ua_pitch_k, p)
        ua_ab = _eval_periodic(r_ua_abduct_k, p)
        el_b = _eval_periodic(r_elbow_k, p)
        stop_w = max(0.0, min(1.0, _eval_periodic(r_stop_k, p)))

        if "clavicle_r" in rest_w:
            q_cl_r = Matrix.Rotation(math.radians(-5.0), 3, "Z") @ Matrix.Rotation(math.radians(2.0), 3, "Y")
            _set_world_bone_rot(dst_rig, "clavicle_r", q_cl_r @ rest_w["clavicle_r"], dst_mw_rot, dst_mw_rot_inv, frame)

        q_ua_r = (
            Matrix.Rotation(math.radians(ua_p), 3, "X")
            @ Matrix.Rotation(math.radians(ua_ab), 3, "Y")
        )
        _set_world_bone_rot(dst_rig, "upperarm_r", q_ua_r @ arm_base["upperarm_r"], dst_mw_rot, dst_mw_rot_inv, frame)
        # Rotate forearm smoothly: neutral during beckon, slight supination/pronation alignment for open-palm 'op!'
        q_la_r = q_ua_r @ Matrix.Rotation(math.radians(-el_b), 3, "X")
        _set_world_bone_rot(dst_rig, "lowerarm_r", q_la_r @ arm_base["lowerarm_r"], dst_mw_rot, dst_mw_rot_inv, frame)
        # Smooth world-space hand orientation: beckon palm toward chest -> crisp vertical open palm forward ('op!')
        q_beck_local = r_hand_beck_w.to_quaternion()
        q_stop_local = r_hand_stop_w.to_quaternion()
        r_ha_r = q_beck_local.slerp(q_stop_local, stop_w).to_matrix()
        _set_world_bone_rot(dst_rig, "hand_r", r_ha_r, dst_mw_rot, dst_mw_rot_inv, frame)
        # Open flat fingers during 'op!' halt, slightly softer during beckon
        r_curl = 0.14 if stop_w > 0.5 else 0.30
        _relax_fingers(dst_rig, frame, curl_scale=r_curl, sides=("r",), thumb_curl=8.0)

    track = dst_rig.animation_data.nla_tracks.new()
    track.name = "Marshal"
    strip = track.strips.new("Marshal", 1, act)
    strip.name = "Marshal"
    print(f"  Synthesized Indonesian Jukir Marshal (whistle+signal): frames 1..{n_frames + 1}")
    return act


def _synthesize_locomotion_clip(dst_rig, name, n_frames, dst_mw_rot, dst_mw_rot_inv, dst_mw_inv):
    """Synthesize biomechanically grounded human Walk / Jog / Sprint on MPFB2 game_engine rig
    (Physiopedia / UMich gait norms: narrow ~8cm step width, 31° calm walk hip ROM,
    zero-twist hanging arms with palms inward beside hips). Phase 0.00 = L heel strike, 0.50 = R."""
    rest_w, arm_base, leg_base = _compute_anatomical_bases(dst_rig, dst_mw_rot)

    # Biomechanical gait parameters per locomotion mode (Left heel strike = 0.00, Right = 0.50)
    if name == "Walk":
        # Real-world street walk (Physiopedia / NIH norms):
        # Hip +18.5° flex at heel strike -> -12.5° ext at toe-off (~31° ROM, natural unhurried step!)
        # Knee 3° -> 14° loading cushion -> 3° mid-stance -> 26° pre-swing -> 52° mid-swing
        # Arms swing calmly beside hips (+9.5° back NEVER behind butt, -14.5° forward)
        thigh_k = [(0.00, -20.5), (0.12, -13.0), (0.28, 1.0), (0.48, 14.0), (0.62, 6.0), (0.78, -15.5), (0.92, -21.5)]
        knee_k = [(0.00, 3.0), (0.13, 14.5), (0.34, 3.5), (0.50, 27.5), (0.68, 53.0), (0.85, 21.0), (0.95, 4.0)]
        ankle_k = [(0.00, -8.0), (0.10, 1.5), (0.33, -4.5), (0.50, 16.5), (0.64, 9.0), (0.79, -4.5), (0.93, -7.5)]
        ball_k = [(0.00, 0.0), (0.35, 0.0), (0.49, -24.0), (0.60, -10.5), (0.72, 0.0)]
        arm_k = [(0.00, 11.5), (0.24, 0.5), (0.50, -17.0), (0.76, -1.0)]
        elbow_k = [(0.00, 10.5), (0.25, 16.5), (0.54, 25.5), (0.80, 15.5)]
        bob_amp, bob_base, lat_amp = 0.017, -0.012, 0.012
        pelv_yaw, pelv_roll, lean = 4.2, 2.2, -1.8
        arm_abduct = 2.6
    elif name == "Jog":
        thigh_k = [(0.00, -29.0), (0.14, -14.0), (0.30, 9.5), (0.46, 25.0), (0.62, 7.5), (0.78, -23.0), (0.92, -31.0)]
        knee_k = [(0.00, 14.0), (0.15, 32.0), (0.34, 15.0), (0.52, 48.0), (0.69, 80.0), (0.86, 35.0), (0.95, 14.0)]
        ankle_k = [(0.00, -8.0), (0.12, 3.5), (0.35, 8.5), (0.49, 22.0), (0.68, 9.0), (0.85, -4.5)]
        ball_k = [(0.00, 0.0), (0.35, 0.0), (0.48, -30.0), (0.60, -9.0), (0.74, 0.0)]
        arm_k = [(0.00, 24.0), (0.25, 1.5), (0.50, -26.0), (0.75, 1.5)]
        elbow_k = [(0.00, 62.0), (0.25, 72.0), (0.50, 84.0), (0.75, 70.0)]
        bob_amp, bob_base, lat_amp = 0.032, -0.028, 0.010
        pelv_yaw, pelv_roll, lean = 6.5, 3.2, -6.0
        arm_abduct = 4.0
    else:  # Sprint
        thigh_k = [(0.00, -40.0), (0.15, -16.0), (0.30, 15.0), (0.47, 34.0), (0.63, 10.0), (0.78, -31.0), (0.92, -42.0)]
        knee_k = [(0.00, 16.0), (0.14, 34.0), (0.34, 15.0), (0.52, 58.0), (0.69, 98.0), (0.86, 40.0), (0.95, 16.0)]
        ankle_k = [(0.00, -6.0), (0.12, 5.0), (0.34, 12.0), (0.49, 25.0), (0.68, 10.0), (0.86, -4.0)]
        ball_k = [(0.00, 0.0), (0.34, 0.0), (0.48, -34.0), (0.60, -9.0), (0.75, 0.0)]
        arm_k = [(0.00, 36.0), (0.25, 3.0), (0.50, -38.0), (0.75, 2.0)]
        elbow_k = [(0.00, 72.0), (0.25, 82.0), (0.50, 92.0), (0.75, 78.0)]
        bob_amp, bob_base, lat_amp = 0.038, -0.038, 0.008
        pelv_yaw, pelv_roll, lean = 8.0, 3.8, -10.5
        arm_abduct = 5.5

    act = bpy.data.actions.new(name=name)
    act.use_fake_user = True
    dst_rig.animation_data.action = act
    if hasattr(act, "slots") and len(act.slots) > 0:
        dst_rig.animation_data.action_slot = act.slots[0]

    d_pelvis = dst_rig.pose.bones["pelvis"]
    d_rest_w = dst_rig.matrix_world @ d_pelvis.bone.head_local

    for fi in range(n_frames + 1):
        frame = fi + 1
        p = fi / float(n_frames)
        ang = p * 2.0 * math.pi

        # 1. Pelvis translation (subtle natural bob + light weight shift over stance foot)
        dz = bob_base - bob_amp * math.cos(2.0 * ang - 0.30)
        dx = lat_amp * math.sin(ang)
        target_arm = dst_mw_inv @ (d_rest_w + Vector((dx, 0.0, dz)))
        d_pelvis.location = d_pelvis.bone.matrix_local.inverted() @ target_arm
        d_pelvis.keyframe_insert(data_path="location", frame=frame)

        # 2. Pelvis -> Spine -> Neck -> Head chain (gentle counter-rotation, stable head)
        pyaw = -pelv_yaw * math.cos(ang)
        proll = pelv_roll * math.sin(ang)
        ppitch = lean * 0.45 + 1.0 * math.cos(2.0 * ang)
        q_pelv = (
            Matrix.Rotation(math.radians(pyaw), 3, "Z")
            @ Matrix.Rotation(math.radians(proll), 3, "Y")
            @ Matrix.Rotation(math.radians(ppitch), 3, "X")
        )
        _set_world_bone_rot(dst_rig, "pelvis", q_pelv @ rest_w["pelvis"], dst_mw_rot, dst_mw_rot_inv, frame)

        for bname, yaw_frac, roll_frac, pitch_frac in [
            ("spine_01", -0.35, -0.35, 0.20),
            ("spine_02", -0.85, -0.65, 0.35),
            ("spine_03", -1.25, -0.85, 0.55),
            ("neck_01", -0.40, -0.30, 0.15),
            ("head", -0.08, -0.06, 0.05),
        ]:
            if bname not in rest_w:
                continue
            q_s = (
                Matrix.Rotation(math.radians(pyaw * yaw_frac), 3, "Z")
                @ Matrix.Rotation(math.radians(proll * roll_frac), 3, "Y")
                @ Matrix.Rotation(math.radians(lean * pitch_frac + (0.5 * math.sin(2.0 * ang) if bname == "head" else 0.0)), 3, "X")
            )
            _set_world_bone_rot(dst_rig, bname, q_s @ rest_w[bname], dst_mw_rot, dst_mw_rot_inv, frame)

        # 3. Clavicles + Arms (zero-twist contralateral swing, palms stay facing inward beside hips!)
        for side, sgn, off in (("l", 1.0, 0.0), ("r", -1.0, 0.5)):
            u = (p + off) % 1.0
            a_pitch = _eval_periodic(arm_k, u)
            e_bend = _eval_periodic(elbow_k, u)
            cname = f"clavicle_{side}"
            if cname in rest_w:
                q_cl = (
                    Matrix.Rotation(math.radians(sgn * a_pitch * 0.18 - pyaw * 0.9), 3, "Z")
                    @ Matrix.Rotation(math.radians(sgn * (-1.2 - 0.05 * a_pitch)), 3, "Y")
                )
                _set_world_bone_rot(dst_rig, cname, q_cl @ rest_w[cname], dst_mw_rot, dst_mw_rot_inv, frame)

            q_ua = (
                Matrix.Rotation(math.radians(-pyaw * 0.7), 3, "Z")
                @ Matrix.Rotation(math.radians(a_pitch), 3, "X")
                @ Matrix.Rotation(math.radians(sgn * -arm_abduct), 3, "Y")
            )
            _set_world_bone_rot(dst_rig, f"upperarm_{side}", q_ua @ arm_base[f"upperarm_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            q_la = q_ua @ Matrix.Rotation(math.radians(-e_bend), 3, "X")
            _set_world_bone_rot(dst_rig, f"lowerarm_{side}", q_la @ arm_base[f"lowerarm_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            w_lag = -2.5 * math.sin(u * 2.0 * math.pi) + 2.5
            q_ha = q_la @ Matrix.Rotation(math.radians(w_lag), 3, "X")
            _set_world_bone_rot(dst_rig, f"hand_{side}", q_ha @ arm_base[f"hand_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)

        # 4. Legs + Feet + Toe-Off Roll using anatomically adducted narrow `leg_base`!
        for side, off in (("l", 0.0), ("r", 0.5)):
            u = (p + off) % 1.0
            th = _eval_periodic(thigh_k, u)
            kn = _eval_periodic(knee_k, u)
            ak = _eval_periodic(ankle_k, u)
            bl = _eval_periodic(ball_k, u)
            q_th = Matrix.Rotation(math.radians(th), 3, "X")
            q_ca = Matrix.Rotation(math.radians(th + kn), 3, "X")
            q_ft = Matrix.Rotation(math.radians(th + kn + ak), 3, "X")
            q_bl = Matrix.Rotation(math.radians(th + kn + ak + bl), 3, "X")
            _set_world_bone_rot(dst_rig, f"thigh_{side}", q_th @ leg_base[f"thigh_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            _set_world_bone_rot(dst_rig, f"calf_{side}", q_ca @ leg_base[f"calf_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            _set_world_bone_rot(dst_rig, f"foot_{side}", q_ft @ leg_base[f"foot_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)
            if f"ball_{side}" in leg_base:
                _set_world_bone_rot(dst_rig, f"ball_{side}", q_bl @ leg_base[f"ball_{side}"], dst_mw_rot, dst_mw_rot_inv, frame)

        # 5. Natural relaxed finger curl (around true local +X phalanx hinge!)
        _relax_fingers(dst_rig, frame, curl_scale=0.72 if name == "Walk" else 1.25)

    track = dst_rig.animation_data.nla_tracks.new()
    track.name = name
    strip = track.strips.new(name, 1, act)
    strip.name = name
    print(f"  Synthesized natural {name}: frames 1..{n_frames + 1}")
    return act


def retarget_animations(dst_rig, src_glb):
    """Import man_casual_anim.glb, retarget all 11 clips onto MPFB2 `game_engine` rig
    in world-space rotation delta, and leave clean named Actions linked to dst_rig."""
    before = set(bpy.data.objects)
    before_acts = set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=str(src_glb))
    imported = [o for o in bpy.data.objects if o not in before]
    src_rig = next((o for o in imported if o.type == "ARMATURE"), None)
    if src_rig is None:
        raise RuntimeError("No armature found in source animation GLB!")

    # Compute PURE orthonormal rotation mapping per bone (strip scale=100 from glTF source rig!)
    bpy.context.view_layer.update()
    src_rig.data.pose_position = "REST"
    dst_rig.data.pose_position = "REST"
    bpy.context.view_layer.update()

    # Align upper limbs AND measure lower-arm alignment separately so standing clips
    # do NOT inherit MPFB2's +43 deg forward-bent REST forearm angle (which caused robot/claw arms!)
    src_mw_rot = src_rig.matrix_world.to_quaternion().to_matrix()
    dst_mw_rot = dst_rig.matrix_world.to_quaternion().to_matrix()
    q_align_map = {}
    for sb_n, db_n in [
        ("UpperArm.L", "upperarm_l"),
        ("UpperArm.R", "upperarm_r"),
        ("LowerArm.L", "lowerarm_l"),
        ("LowerArm.R", "lowerarm_r"),
        ("UpperLeg.L", "thigh_l"),
        ("UpperLeg.R", "thigh_r"),
    ]:
        sb = src_rig.data.bones.get(sb_n)
        db = dst_rig.data.bones.get(db_n)
        if sb is None or db is None:
            continue
        s_dir = (src_mw_rot @ (sb.tail_local - sb.head_local)).normalized()
        d_dir = (dst_mw_rot @ (db.tail_local - db.head_local)).normalized()
        q_align_map[sb_n] = d_dir.rotation_difference(s_dir).to_matrix()

    rest_pairs = {}
    for sb_name, db_name in BONE_MAP.items():
        sb = src_rig.data.bones.get(sb_name)
        db = dst_rig.data.bones.get(db_name)
        if sb is None or db is None:
            continue
        r_src = (src_mw_rot @ sb.matrix_local.to_3x3()).to_quaternion().to_matrix()
        r_dst = (dst_mw_rot @ db.matrix_local.to_3x3()).to_quaternion().to_matrix()
        if sb_name in q_align_map:
            r_dst_aligned = q_align_map[sb_name] @ r_dst
        elif sb_name == "Hand.L":
            r_dst_aligned = q_align_map.get("LowerArm.L", Matrix.Identity(3)) @ r_dst
        elif sb_name == "Hand.R":
            r_dst_aligned = q_align_map.get("LowerArm.R", Matrix.Identity(3)) @ r_dst
        elif sb_name in ("LowerLeg.L", "Foot.L"):
            r_dst_aligned = q_align_map.get("UpperLeg.L", Matrix.Identity(3)) @ r_dst
        elif sb_name in ("LowerLeg.R", "Foot.R"):
            r_dst_aligned = q_align_map.get("UpperLeg.R", Matrix.Identity(3)) @ r_dst
        else:
            r_dst_aligned = r_dst
        # Also store seated fallback (upper-arm inherited) for Drive/Sit/Ride
        if sb_name in ("LowerArm.L", "Hand.L"):
            r_dst_seated = q_align_map.get("UpperArm.L", Matrix.Identity(3)) @ r_dst
        elif sb_name in ("LowerArm.R", "Hand.R"):
            r_dst_seated = q_align_map.get("UpperArm.R", Matrix.Identity(3)) @ r_dst
        else:
            r_dst_seated = r_dst_aligned
        # World rotation delta: R_dst_pose = (R_src_pose @ R_src_rest^-1) @ R_dst_aligned
        rest_pairs[sb_name] = (db_name, r_src, r_src.transposed(), r_dst_aligned, r_dst_seated)

    src_hips_rest_z = (src_rig.matrix_world @ src_rig.data.bones["Hips"].head_local).z
    src_foot_rest_z = (src_rig.matrix_world @ src_rig.data.bones["Foot.L"].tail_local).z
    dst_pelvis_rest_z = (dst_rig.matrix_world @ dst_rig.data.bones["pelvis"].head_local).z
    dst_foot_rest_z = (dst_rig.matrix_world @ dst_rig.data.bones["foot_l"].tail_local).z
    hip_scale = abs(dst_pelvis_rest_z - dst_foot_rest_z) / max(abs(src_hips_rest_z - src_foot_rest_z), 0.1)
    print(f"Retarget hip_scale={hip_scale:.3f} src_leg={src_hips_rest_z-src_foot_rest_z:.3f} dst_leg={dst_pelvis_rest_z-dst_foot_rest_z:.3f}")

    src_rig.data.pose_position = "POSE"
    dst_rig.data.pose_position = "POSE"

    src_actions = {a.name: a for a in bpy.data.actions if a not in before_acts}
    print(f"Found {len(src_actions)} source actions: {sorted(src_actions.keys())}")
    retargeted = []

    dst_rig.animation_data_create()
    src_rig.animation_data_create()

    dst_mw_inv = dst_rig.matrix_world.inverted()
    dst_mw_rot_inv = dst_mw_rot.transposed()

    for name in ANIM_NAMES:
        if name == "Idle":
            _synthesize_idle_clip(dst_rig, 48, dst_mw_rot, dst_mw_rot_inv, dst_mw_inv)
            retargeted.append(name)
            continue
        if name == "Marshal":
            _synthesize_marshal_clip(dst_rig, 36, dst_mw_rot, dst_mw_rot_inv, dst_mw_inv)
            retargeted.append(name)
            continue
        if name in ("Walk", "Jog", "Sprint"):
            n_frames = {"Walk": 32, "Jog": 22, "Sprint": 16}[name]
            _synthesize_locomotion_clip(dst_rig, name, n_frames, dst_mw_rot, dst_mw_rot_inv, dst_mw_inv)
            retargeted.append(name)
            continue
        src_act = src_actions.get(name)
        if src_act is None:
            src_act = next((a for k, a in src_actions.items() if k.split("|")[-1].startswith(name) or k.endswith(name)), None)
        if src_act is None:
            print(f"  WARN: missing action {name}")
            continue
        src_rig.animation_data.action = src_act
        if hasattr(src_act, "slots") and len(src_act.slots) > 0:
            src_rig.animation_data.action_slot = src_act.slots[0]
        f_start = int(round(src_act.frame_range[0]))
        f_end = int(round(src_act.frame_range[1]))
        if f_end <= f_start:
            f_end = f_start + 1

        new_act = bpy.data.actions.new(name=name)
        new_act.use_fake_user = True
        dst_rig.animation_data.action = new_act
        if hasattr(new_act, "slots") and len(new_act.slots) > 0:
            dst_rig.animation_data.action_slot = new_act.slots[0]

        for frame in range(f_start, f_end + 1):
            bpy.context.scene.frame_set(frame)
            bpy.context.view_layer.update()

            # Root hips world translation delta -> pelvis local location
            s_hips = src_rig.pose.bones["Hips"]
            d_pelvis = dst_rig.pose.bones["pelvis"]
            s_hips_w = src_rig.matrix_world @ s_hips.head
            s_hips_r = src_rig.matrix_world @ src_rig.data.bones["Hips"].head_local
            delta_w = (s_hips_w - s_hips_r) * hip_scale
            d_rest_w = dst_rig.matrix_world @ d_pelvis.bone.head_local
            target_arm = dst_mw_inv @ (d_rest_w + delta_w)
            d_pelvis.location = d_pelvis.bone.matrix_local.inverted() @ target_arm
            d_pelvis.keyframe_insert(data_path="location", frame=frame)

            # Rotate in topological order (parents before children!) using pure orthonormal 3x3 rotations
            is_seated = name in ("Drive", "Sit", "Ride")
            is_standing = name in ("Idle", "IdleTalk", "Walk", "Jog", "Sprint", "Wave", "Give", "Interact")
            phase = (frame - f_start) / max(float(f_end - f_start), 1.0)
            for sb_name, (db_name, _r_src, r_src_inv, r_dst_al, r_dst_st) in rest_pairs.items():
                sb_p = src_rig.pose.bones[sb_name]
                db_p = dst_rig.pose.bones[db_name]
                s_cur_w = (src_mw_rot @ sb_p.matrix.to_3x3()).to_quaternion().to_matrix()
                world_delta_q = (s_cur_w @ r_src_inv).to_quaternion()

                if is_standing:
                    # Relax UAL1's forward goblin hunch & stiff neck so humans stand tall and natural
                    if sb_name in ("Torso", "Chest", "Neck"):
                        world_delta_q = Quaternion().slerp(world_delta_q, 0.30)
                    elif sb_name == "Head":
                        world_delta_q = Quaternion().slerp(world_delta_q, 0.45)
                    elif sb_name in ("UpperLeg.L", "UpperLeg.R") and name in ("Idle", "IdleTalk"):
                        # Keep knees comfortably straight instead of half-squatting in Idle
                        world_delta_q = Quaternion().slerp(world_delta_q, 0.32)
                    elif sb_name in ("UpperArm.L", "UpperArm.R") and name in ("Idle", "IdleTalk"):
                        # Gently pull arms slightly outward away from ribs (relaxed natural hang)
                        sgn = 1.0 if sb_name.endswith(".L") else -1.0
                        world_delta_q = Quaternion((0.0, 1.0, 0.0), math.radians(sgn * -4.0)) @ world_delta_q
                    elif sb_name in ("LowerArm.L", "LowerArm.R") and name in ("Idle", "IdleTalk"):
                        # Keep full natural downward swing (identity would be horizontal T-pose!)
                        pass
                    # Add subtle breathing & organic head sway during Idle / IdleTalk
                    if name in ("Idle", "IdleTalk"):
                        ang = phase * 2.0 * math.pi
                        if sb_name == "Chest":
                            world_delta_q = Quaternion((1.0, 0.0, 0.0), math.radians(1.6 * math.sin(ang))) @ world_delta_q
                        elif sb_name == "Head":
                            yaw_sw = 2.8 * math.sin(ang) if name == "Idle" else 4.5 * math.sin(ang * 2.0)
                            world_delta_q = Quaternion((0.0, 0.0, 1.0), math.radians(yaw_sw)) @ world_delta_q

                r_dst = r_dst_st if is_seated else r_dst_al
                d_target_w = world_delta_q.to_matrix() @ r_dst
                parent = db_p.parent
                if parent is None:
                    rest_local = db_p.bone.matrix_local.to_3x3().to_quaternion().to_matrix()
                    basis = rest_local.transposed() @ (dst_mw_rot_inv @ d_target_w)
                else:
                    rest_rel = (
                        parent.bone.matrix_local.to_3x3().to_quaternion().to_matrix().transposed()
                        @ db_p.bone.matrix_local.to_3x3().to_quaternion().to_matrix()
                    )
                    par_cur = (dst_mw_rot @ parent.matrix.to_3x3()).to_quaternion().to_matrix()
                    basis = (par_cur @ rest_rel).transposed() @ d_target_w
                db_p.rotation_mode = "QUATERNION"
                db_p.rotation_quaternion = basis.to_quaternion().normalized()
                db_p.keyframe_insert(data_path="rotation_quaternion", frame=frame)
                bpy.context.view_layer.update()
            if name in ("Idle", "IdleTalk"):
                _relax_fingers(dst_rig, frame, curl_scale=0.85)

        # Push onto NLA track so glTF exporter exports ALL 11 animations reliably!
        track = dst_rig.animation_data.nla_tracks.new()
        track.name = name
        strip = track.strips.new(name, f_start, new_act)
        strip.name = name
        retargeted.append(name)
        print(f"  Retargeted {name}: frames {f_start}..{f_end}")

    dst_rig.animation_data.action = bpy.data.actions.get("Idle")

    # Clean up imported source objects & actions
    for o in imported:
        bpy.data.objects.remove(o, do_unlink=True)
    for a in src_actions.values():
        bpy.data.actions.remove(a, do_unlink=True)
    return retargeted


def render_preview(rig, out_png, cam_loc, target, frame=1, act_name="Idle"):
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = 960
    scene.render.resolution_y = 960
    scene.render.film_transparent = False
    scene.world = bpy.data.worlds.new("StudioWorld")
    scene.world.use_nodes = True
    bg = scene.world.node_tree.nodes["Background"]
    bg.inputs[0].default_value = (0.18, 0.21, 0.24, 1.0)
    bg.inputs[1].default_value = 1.0

    # Set pose (temporarily mute NLA tracks AND assign slotted action for Blender 5.x!)
    saved_mute = []
    if rig.animation_data:
        for tr in rig.animation_data.nla_tracks:
            saved_mute.append((tr, tr.mute))
            tr.mute = True
        prev_nla = rig.animation_data.use_nla
        rig.animation_data.use_nla = False
        if act_name in bpy.data.actions:
            act = bpy.data.actions[act_name]
            rig.animation_data.action = act
            if hasattr(act, "slots") and len(act.slots) > 0:
                rig.animation_data.action_slot = act.slots[0]
        scene.frame_set(frame)
        bpy.context.view_layer.update()

    # Temporary studio lights & camera
    tmp = []
    for name, ltype, loc, rot, energy, color in [
        ("Key", "AREA", (1.6, -2.4, 2.2), (math.radians(64), 0, math.radians(32)), 180.0, (1.0, 0.94, 0.86)),
        ("Fill", "AREA", (-2.0, -2.2, 1.7), (math.radians(74), 0, math.radians(-38)), 75.0, (0.82, 0.90, 1.0)),
        ("Rim", "AREA", (-0.8, 2.2, 2.4), (math.radians(-62), 0, math.radians(155)), 140.0, (0.92, 0.96, 1.0)),
    ]:
        ld = bpy.data.lights.new(name, type=ltype)
        ld.energy = energy
        ld.color = color
        if ltype == "AREA":
            ld.size = 1.8
        lo = bpy.data.objects.new(name, ld)
        lo.location = loc
        lo.rotation_euler = rot
        scene.collection.objects.link(lo)
        tmp.append(lo)

    cd = bpy.data.cameras.new("PreviewCam")
    cd.lens = 62
    co = bpy.data.objects.new("PreviewCam", cd)
    co.location = cam_loc
    direction = Vector(target) - Vector(cam_loc)
    co.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(co)
    scene.camera = co
    tmp.append(co)

    scene.render.filepath = str(out_png)
    bpy.ops.render.render(write_still=True)

    for o in tmp:
        bpy.data.objects.remove(o, do_unlink=True)
    if rig.animation_data:
        rig.animation_data.use_nla = prev_nla
        for tr, m in saved_mute:
            tr.mute = m


def build_hero(gender="male"):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    HS = di("mpfb.services.humanservice", "HumanService")
    TS = di("mpfb.services.targetservice", "TargetService")
    RS = di("mpfb.services.rigservice", "RigService")

    is_male = gender == "male"
    # MPFB2 age scale: 0.50 = young adult (~25 yrs); 0.34 was ~12 yr child (caused 1.39m body inside 1.70m rig!)
    macro = {
        "gender": 1.0 if is_male else 0.0,
        "age": 0.52,
        "muscle": 0.56 if is_male else 0.38,
        "weight": 0.46 if is_male else 0.44,
        "height": 0.52 if is_male else 0.55,
        "proportions": 0.55,
        "cupsize": 0.5,
        "firmness": 0.5,
        "race": {"asian": 0.78, "african": 0.05, "caucasian": 0.17},
    }
    print(f"Creating MPFB2 {gender} human...")
    basemesh = HS.create_human(
        mask_helpers=True,
        detailed_helpers=False,
        extra_vertex_groups=True,
        feet_on_ground=False,
        scale=0.1,
        macro_detail_dict=macro,
    )
    basemesh.name = "HeroBody"

    # CRITICAL: Bake macro shape keys BEFORE adding/refitting the rig so joints match the
    # EXACT evaluated adult body (<1.5cm arm/elbow offset instead of 24cm collapse!).
    TS.bake_targets(basemesh)

    # Add game_engine 53-bone rig and refit all joints to the baked adult mesh
    rig = HS.add_builtin_rig(basemesh, "game_engine", import_weights=True)
    rig.name = "HeroRig"
    RS.refit_existing_armature(rig, basemesh)
    bpy.context.view_layer.update()
    zs_check = [(basemesh.matrix_world @ v.co).z for v in basemesh.data.vertices]
    print(f"Baked+refitted {gender} height={max(zs_check)-min(zs_check):.3f}m")
    for bname in ("upperarm_l", "lowerarm_l", "hand_l"):
        gi = basemesh.vertex_groups[bname].index
        pts = [basemesh.matrix_world @ v.co for v in basemesh.data.vertices if any(g.group == gi and g.weight > 0.7 for g in v.groups)]
        if pts:
            va = sum(pts, start=Vector((0, 0, 0))) / len(pts)
            pb = rig.data.bones[bname]
            bmid = rig.matrix_world @ ((pb.head_local + pb.tail_local) * 0.5)
            print(f"  RigFit {bname}: delta={(va - bmid).length:.3f}m")

    # Also normalize material properties cleanly for Bevy glTF!
    def tune_mat(obj, *, roughness=None, base_factor=None, glass_slot_hint=None):
        if not obj or not obj.data:
            return
        for slot in obj.material_slots:
            mat = slot.material
            if not mat or not mat.use_nodes:
                continue
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if not bsdf:
                continue
            if glass_slot_hint and glass_slot_hint in mat.name.lower():
                bsdf.inputs["Base Color"].default_value = (0.85, 0.92, 0.98, 0.16)
                for lk in list(bsdf.inputs["Alpha"].links):
                    mat.node_tree.links.remove(lk)
                bsdf.inputs["Alpha"].default_value = 0.16
                bsdf.inputs["Roughness"].default_value = 0.05
                mat.surface_render_method = "BLENDED"
                continue
            if roughness is not None:
                for lk in list(bsdf.inputs["Roughness"].links):
                    mat.node_tree.links.remove(lk)
                bsdf.inputs["Roughness"].default_value = roughness
            if base_factor is not None:
                # If linked to a texture, tint cleanly via Mix MULTIPLY so texture detail stays 100% crisp!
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

    # Apply realistic CC0 skin + synthesized 2048px dermal PBR maps (Diffuse + Micro-Pore Normal + T-Zone Roughness!)
    skin_rel = (
        "skins/young_asian_male/young_asian_male.mhmat"
        if is_male
        else "skins/young_asian_female/young_asian_female.mhmat"
    )
    HS.set_character_skin(ensure_asset(skin_rel), basemesh, skin_type="MAKESKIN", material_instances=False)
    normalize_principled(basemesh, roughness=None, max_tex=2048)

    pbr_dir = ROOT / "target/mpfb/pbr"
    def wire_pbr_maps(obj, diff_path=None, nrm_path=None, orm_path=None, nrm_strength=1.0, *, max_tex=1024, alpha_mask=False, alpha_cutoff=0.22, double_sided=False, roughness=None, specular=None):
        for slot in obj.material_slots:
            mat = slot.material
            if not mat or not mat.use_nodes:
                continue
            nt = mat.node_tree
            bsdf = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if not bsdf:
                continue
            if double_sided:
                mat.use_backface_culling = False
            if diff_path and Path(diff_path).exists():
                im = bpy.data.images.load(str(diff_path), check_existing=False)
                if max(im.size[0], im.size[1]) > max_tex:
                    sc = max_tex / max(im.size[0], im.size[1])
                    im.scale(max(4, int(round(im.size[0] * sc))), max(4, int(round(im.size[1] * sc))))
                im.colorspace_settings.name = "sRGB"
                im.pack()
                tex = nt.nodes.new("ShaderNodeTexImage")
                tex.image = im
                for lk in list(bsdf.inputs["Base Color"].links):
                    nt.links.remove(lk)
                nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
                if alpha_mask:
                    for lk in list(bsdf.inputs["Alpha"].links):
                        nt.links.remove(lk)
                    gt = nt.nodes.new("ShaderNodeMath")
                    gt.operation = "GREATER_THAN"
                    gt.inputs[1].default_value = alpha_cutoff
                    nt.links.new(tex.outputs["Alpha"], gt.inputs[0])
                    nt.links.new(gt.outputs["Value"], bsdf.inputs["Alpha"])
                    mat.use_backface_culling = False
                    if hasattr(mat, "surface_render_method"):
                        mat.surface_render_method = "DITHERED"
                else:
                    for lk in list(bsdf.inputs["Alpha"].links):
                        nt.links.remove(lk)
                    bsdf.inputs["Alpha"].default_value = 1.0
            if orm_path and Path(orm_path).exists():
                im_r = bpy.data.images.load(str(orm_path), check_existing=False)
                r_cap = min(max_tex, 1024)
                if max(im_r.size[0], im_r.size[1]) > r_cap:
                    sc = r_cap / max(im_r.size[0], im_r.size[1])
                    im_r.scale(max(4, int(round(im_r.size[0] * sc))), max(4, int(round(im_r.size[1] * sc))))
                im_r.colorspace_settings.name = "Non-Color"
                im_r.pack()
                tr = nt.nodes.new("ShaderNodeTexImage")
                tr.image = im_r
                sep = nt.nodes.new("ShaderNodeSeparateColor")
                nt.links.new(tr.outputs["Color"], sep.inputs["Color"])
                for lk in list(bsdf.inputs["Roughness"].links):
                    nt.links.remove(lk)
                nt.links.new(sep.outputs["Green"], bsdf.inputs["Roughness"])
                for lk in list(bsdf.inputs["Metallic"].links):
                    nt.links.remove(lk)
                nt.links.new(sep.outputs["Blue"], bsdf.inputs["Metallic"])
            elif roughness is not None:
                for lk in list(bsdf.inputs["Roughness"].links):
                    nt.links.remove(lk)
                bsdf.inputs["Roughness"].default_value = roughness
            if specular is not None and "Specular IOR Level" in bsdf.inputs:
                bsdf.inputs["Specular IOR Level"].default_value = specular
            if nrm_path and Path(nrm_path).exists():
                im_n = bpy.data.images.load(str(nrm_path), check_existing=False)
                n_cap = 512 if alpha_mask else min(max_tex, 1024)
                if max(im_n.size[0], im_n.size[1]) > n_cap:
                    sc = n_cap / max(im_n.size[0], im_n.size[1])
                    im_n.scale(max(4, int(round(im_n.size[0] * sc))), max(4, int(round(im_n.size[1] * sc))))
                im_n.colorspace_settings.name = "Non-Color"
                im_n.pack()
                tn = nt.nodes.new("ShaderNodeTexImage")
                tn.image = im_n
                nmap = nt.nodes.new("ShaderNodeNormalMap")
                nmap.inputs["Strength"].default_value = nrm_strength
                nt.links.new(tn.outputs["Color"], nmap.inputs["Color"])
                for lk in list(bsdf.inputs["Normal"].links):
                    nt.links.remove(lk)
                nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

    wire_pbr_maps(
        basemesh,
        diff_path=pbr_dir / f"skin_{gender}_diff.png",
        nrm_path=pbr_dir / f"skin_{gender}_nrm.png",
        orm_path=pbr_dir / f"skin_{gender}_rough.png",
        nrm_strength=0.24 if is_male else 0.18,
        max_tex=1280,
        alpha_mask=False,
        specular=0.38,
    )

    # Build real facial Morph Targets on HeroBody!
    morph_defs = [
        ("jaw_width", [(find_target("chin/chin-bones-incr.target"), 1.0)]),
        ("chin_length", [(find_target("chin/chin-height-incr.target"), 1.0)]),
        ("chin_prominent", [(find_target("chin/chin-prominent-incr.target"), 1.0)]),
        ("cheek_bones", [
            (find_target("cheek/l-cheek-bones-incr.target"), 1.0),
            (find_target("cheek/r-cheek-bones-incr.target"), 1.0),
        ]),
        ("cheek_full", [
            (find_target("cheek/l-cheek-volume-incr.target"), 1.0),
            (find_target("cheek/r-cheek-volume-incr.target"), 1.0),
        ]),
        ("nose_width", [(find_target("nose/nose-flaring-incr.target"), 1.0)]),
        ("nose_curve", [(find_target("nose/nose-curve-convex.target"), 1.0)]),
        ("nose_length", [(find_target("nose/nose-scale-vert-incr.target"), 1.0)]),
        ("lip_full", list_targets_matching("mouth", ["scale-vert-incr"])[:1] and [(list_targets_matching("mouth", ["scale-vert-incr"])[0], 1.0)] or []),
        ("brow_height", [(p, 1.0) for p in list_targets_matching("eyebrows", ["trans-up"])[:2]]),
    ]
    added_morphs = []
    for mname, specs in morph_defs:
        specs = [(p, w) for (p, w) in specs if p is not None]
        if add_combined_morph(basemesh, TS, mname, specs):
            added_morphs.append(mname)
    print(f"Added {len(added_morphs)} morph targets: {added_morphs}")

    # Helper to attach CC0 asset cleanly
    def attach(name, rel, asset_type, *, alpha_mask=False, alpha_cutoff=0.35, glass=False, roughness=None, tint=None, max_tex=512, visible=True, double_sided=False):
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
        normalize_principled(obj, alpha_mask=alpha_mask, alpha_cutoff=alpha_cutoff, glass=glass, roughness=roughness, base_tint=tint, max_tex=max_tex, double_sided=double_sided)
        obj.hide_render = not visible
        return obj

    # Core facial parts (always visible) — crisp wet glossy eyes (no cloudy cornea shell!)
    eyes_obj = attach("Eyes_Main", "eyes/low-poly/low-poly.mhclo", "Eyes", roughness=0.06, max_tex=1024)
    crisp_eye_tex = pbr_dir / "brown_eye_crisp.png"
    brown_eye_tex = crisp_eye_tex if crisp_eye_tex.exists() else (MPFB_DATA / "eyes/materials/brown_eye.png")
    if brown_eye_tex.exists():
        wire_pbr_maps(eyes_obj, diff_path=brown_eye_tex, max_tex=1024, alpha_mask=False, roughness=0.06, specular=0.72)
    attach("Teeth_Main", "teeth/teeth_base/teeth_base.mhclo", "Teeth", roughness=0.25, max_tex=512)
    lashes = attach("Lashes_Main", "eyelashes/mindfront_eyelashes_02/mindfront_eyelashes_02.mhclo", "Eyelashes", alpha_mask=True, alpha_cutoff=0.14, roughness=0.98, max_tex=512)
    tune_mat(lashes, roughness=0.98, base_factor=(0.03, 0.025, 0.025))
    for slot in lashes.material_slots:
        if slot.material and slot.material.use_nodes:
            bsdf = next((n for n in slot.material.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf and "Specular IOR Level" in bsdf.inputs:
                bsdf.inputs["Specular IOR Level"].default_value = 0.0

    # Photorealistic hair-strand Mindfront eyebrows (1024px crisp individual hairs!)
    if is_male:
        b0 = attach("Brow_0", "eyebrows/mindfront_eyebrows_06/mindfront_eyebrows_06.mhclo", "Eyebrows", alpha_mask=True, alpha_cutoff=0.14, roughness=0.58, max_tex=1024, visible=True, double_sided=True)
        b1 = attach("Brow_1", "eyebrows/mindfront_eyebrows_07/mindfront_eyebrows_07.mhclo", "Eyebrows", alpha_mask=True, alpha_cutoff=0.14, roughness=0.58, max_tex=1024, visible=False, double_sided=True)
    else:
        b0 = attach("Brow_0", "eyebrows/mindfront_eyebrows_09/mindfront_eyebrows_09.mhclo", "Eyebrows", alpha_mask=True, alpha_cutoff=0.14, roughness=0.58, max_tex=1024, visible=True, double_sided=True)
        b1 = attach("Brow_1", "eyebrows/mindfront_eyebrows_11/mindfront_eyebrows_11.mhclo", "Eyebrows", alpha_mask=True, alpha_cutoff=0.14, roughness=0.58, max_tex=1024, visible=False, double_sided=True)
    _ = (b0, b1)

    def normalize_fabric_albedo(obj, target_luma=0.78, desaturate=True):
        """Lift/neutralize dark or strongly-colored CC0 fabric textures in-memory so Bevy
        Character Creator color swatches (Khaki, Denim Biru, Navy, Maroon, etc.) multiply true!
        Walks upstream through MAKESKIN MIX_RGB/MIX nodes to find `diffuseTexture` reliably."""
        if not obj or not obj.data:
            return
        seen = set()

        def find_albedo_images(sock, visited):
            found = []
            if sock in visited or not sock.is_linked:
                return found
            visited.add(sock)
            for lk in sock.links:
                node = lk.from_node
                if node.type == "TEX_IMAGE" and node.image is not None:
                    found.append(node.image)
                else:
                    for inp in node.inputs:
                        if inp.type in ("RGBA", "VALUE"):
                            found.extend(find_albedo_images(inp, visited))
            return found

        for slot in obj.material_slots:
            mat = slot.material
            if not mat or not mat.use_nodes:
                continue
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if not bsdf or not bsdf.inputs["Base Color"].is_linked:
                continue
            for im in find_albedo_images(bsdf.inputs["Base Color"], set()):
                if im.name in seen:
                    continue
                seen.add(im.name)
                try:
                    px = list(im.pixels)
                    n = len(px) // 4
                    if n == 0:
                        continue
                    lums = [
                        0.2126 * px[i * 4] + 0.7152 * px[i * 4 + 1] + 0.0722 * px[i * 4 + 2]
                        for i in range(0, n, max(1, n // 8192))
                        if px[i * 4 + 3] > 0.5
                    ]
                    mean_l = sum(lums) / max(len(lums), 1)
                    if mean_l < 0.003:
                        continue
                    inv_mean = 1.0 / max(mean_l, 0.003)
                    after_sum = 0.0
                    after_cnt = 0
                    for i in range(n):
                        r, g, b = px[i * 4], px[i * 4 + 1], px[i * 4 + 2]
                        if desaturate:
                            lum = 0.2126 * r + 0.7152 * g + 0.0722 * b
                            ratio = min(2.2, lum * inv_mean)
                            v = min(0.98, max(0.32, target_luma * (0.68 + 0.32 * ratio)))
                            px[i * 4] = v
                            px[i * 4 + 1] = v
                            px[i * 4 + 2] = v
                            if i % max(1, n // 4096) == 0:
                                after_sum += v
                                after_cnt += 1
                        else:
                            gain = min(20.0, target_luma * inv_mean)
                            px[i * 4] = min(1.0, r * gain)
                            px[i * 4 + 1] = min(1.0, g * gain)
                            px[i * 4 + 2] = min(1.0, b * gain)
                    im.pixels.foreach_set(px)
                    im.update()
                    im.pack()
                    if after_cnt > 0:
                        print(f"  AlbedoNorm {im.name}: {mean_l:.3f} -> {after_sum / after_cnt:.3f}")
                except Exception as exc:
                    print(f"WARN normalize_fabric_albedo({im.name}): {exc}")

    # Curated GTA5/FiveM & Ibot13 CC0 hair-card hairstyles (zero face-blocking bangs!)
    hair_catalog = (
        [
            ("Hair_0", "hair/short02/short02.mhclo", "short02", True),                                      # Pendek Tekstur (clean default!)
            ("Hair_1", "hair/sonntag78_junglebook_hair/sonntag78_junglebook_hair.mhclo", "junglebook", False), # Gondrong Ibot13
            ("Hair_2", "hair/culturalibre_hair_05/culturalibre_hair_05.mhclo", "cult05", False),             # Modern Samping
            ("Hair_3", "hair/culturalibre_hair_02/culturalibre_hair_02.mhclo", "cult02", False),             # Layer Rapi
            ("Hair_4", "hair/short04/short04.mhclo", "short04", False),                                      # Klimis Rapi
        ]
        if is_male
        else [
            ("Hair_0", "hair/culturalibre_hair_01/culturalibre_hair_01.mhclo", "cult01", True),              # Panjang Berlapis
            ("Hair_1", "hair/toigo_curled_under_bob_with_bangs/toigo_curled_under_bob_with_bangs.mhclo", "toigo_bob", False), # Bob Poni Halus
            ("Hair_2", "hair/ponytail01/ponytail01.mhclo", "ponytail01", False),                             # Kuncir Kuda
            ("Hair_3", "hair/bob01/bob01.mhclo", "bob01", False),                                            # Bob Belah
            ("Hair_4", "hair/toigo_blunt_bob_with_bangs/toigo_blunt_bob_with_bangs.mhclo", "blunt_bob", False), # Bob Tegas
        ]
    )
    for hname, hrel, hid, vis in hair_catalog:
        ho = attach(hname, hrel, "Hair", alpha_mask=True, alpha_cutoff=0.22, roughness=0.64, max_tex=1024, visible=vis, double_sided=True)
        wire_pbr_maps(
            ho,
            diff_path=pbr_dir / f"hair_{hid}_diff.png",
            nrm_path=pbr_dir / f"hair_{hid}_nrm.png",
            nrm_strength=0.62,
            max_tex=1024,
            alpha_mask=True,
            alpha_cutoff=0.22,
            double_sided=True,
            roughness=0.64,
            specular=0.14,
        )

    # Facial hair (male only — clean mustache option; omitted chunky feather beard!)
    if is_male:
        m0 = attach("Beard_0", "clothes/rehmanpolanski_moustache_viking/rehmanpolanski_moustache_viking.mhclo", "Clothes", alpha_mask=True, roughness=0.72, max_tex=512, visible=False)
        tune_mat(m0, base_factor=(0.14, 0.11, 0.10))

    # Glasses (both genders — sleek dark gunmetal / tortoiseshell frames with clear lens cutout!)
    g0 = attach("Glasses_0", "clothes/kwnet_at_optical_glasses/kwnet_at_optical_glasses.mhclo", "Clothes", glass=False, roughness=0.20, max_tex=256, visible=False)
    g1 = attach("Glasses_1", "clothes/toigo_round_glasses_leopard/toigo_round_glasses_leopard.mhclo", "Clothes", glass=False, roughness=0.22, max_tex=256, visible=False)
    for go in (g0, g1):
        tune_mat(go, roughness=0.18, glass_slot_hint="glass")
        tune_mat(go, roughness=0.18, glass_slot_hint="lens")
        if go.name == "Glasses_0":
            import bmesh
            bm = bmesh.new()
            bm.from_mesh(go.data)
            to_del = [f for f in bm.faces if f.calc_area() > 0.00020]
            if to_del:
                bmesh.ops.delete(bm, geom=to_del, context="FACES_ONLY")
                bm.to_mesh(go.data)
                go.data.update()
            bm.free()
            # Darken bright silver frame to sleek dark charcoal/gunmetal
            tune_mat(go, roughness=0.22, base_factor=(0.16, 0.17, 0.20))

    # Modular clothes (remove mask modifiers so switching shorts/t-shirt never leaves holes in arms/legs!)
    if is_male:
        tops = [
            ("Top_0", "clothes/elvs_crude_t-shirt_male/elvs_crude_t-shirt_male.mhclo", True),
            ("Top_1", "clothes/namuhekam_male_polo_shirt/namuhekam_male_polo_shirt.mhclo", False),
            ("Top_2", "clothes/toigo_fisherman_sweater/toigo_fisherman_sweater.mhclo", False),
        ]
        bottoms = [
            ("Bottom_0", "clothes/cortu_cargo_pants/cortu_cargo_pants.mhclo", True),
            ("Bottom_1", "clothes/toigo_wool_pants/toigo_wool_pants.mhclo", False),
            ("Bottom_2", "clothes/cortu_jeans_shorts/cortu_jeans_shorts.mhclo", False),
        ]
        shoes = [
            ("Shoes_0", "clothes/shoes02/shoes02.mhclo", True),
            ("Shoes_1", "clothes/toigo_ankle_boots_male/toigo_ankle_boots_male.mhclo", False),
        ]
    else:
        tops = [
            ("Top_0", "clothes/toigo_basic_tucked_t-shirt/toigo_basic_tucked_t-shirt.mhclo", True),
            ("Top_1", "clothes/joepal_crude_t-shirt_female/joepal_crude_t-shirt_female.mhclo", False),
            ("Top_2", "clothes/toigo_fisherman_sweater/toigo_fisherman_sweater.mhclo", False),
        ]
        bottoms = [
            ("Bottom_0", "clothes/cortu_cargo_pants/cortu_cargo_pants.mhclo", True),
            ("Bottom_1", "clothes/toigo_wool_pants/toigo_wool_pants.mhclo", False),
            ("Bottom_2", "clothes/cortu_jeans_shorts/cortu_jeans_shorts.mhclo", False),
        ]
        shoes = [
            ("Shoes_0", "clothes/shoes02/shoes02.mhclo", True),
            ("Shoes_1", "clothes/toigo_ankle_boots_female/toigo_ankle_boots_female.mhclo", False),
        ]
    # Also set clean vertex normal push on clothes to avoid knee/elbow skin poking during Sit/Ride bends
    def push_outward(obj, dist=0.006):
        if not obj or obj.type != "MESH":
            return
        mesh = obj.data
        mesh.update()
        # Use Blender smooth vertex normals (shape-key-free on clothes)
        for v in mesh.vertices:
            v.co += v.normal * dist
        mesh.update()

    for grp in (tops, bottoms, shoes):
        for gname, grel, vis in grp:
            obj = attach(gname, grel, "Clothes", roughness=0.82, max_tex=512, visible=vis, double_sided=True)
            if gname.startswith("Bottom_"):
                normalize_fabric_albedo(obj, target_luma=0.72, desaturate=True)
                push_outward(obj, 0.015 if gname == "Bottom_0" else 0.013)
            elif gname.startswith("Top_"):
                normalize_fabric_albedo(obj, target_luma=0.82, desaturate=True)
                push_outward(obj, 0.013)
            elif gname.startswith("Shoes_"):
                normalize_fabric_albedo(obj, target_luma=0.68, desaturate=True)
                push_outward(obj, 0.008)

    # Permanently strip internal MakeHuman helper vertices & clothes Mask modifiers
    # AFTER all mhclo assets have been fitted!
    remove_clothes_masks_and_helpers(basemesh)

    # Align rig root vertically so character shoes rest cleanly on ground z = 0.000!
    bpy.context.view_layer.update()
    foot_z = min(v.co.z for v in basemesh.data.vertices)
    if abs(foot_z) > 0.001:
        rig.location.z = -foot_z
        bpy.context.view_layer.update()
    print(f"Grounded rig by z={rig.location.z:.3f} (body raw min_z={foot_z:.3f})")

    # Retarget all 11 animations from man_casual_anim.glb
    retargeted = retarget_animations(rig, SRC_ANIM_GLB)
    print(f"Retargeted {len(retargeted)} animations: {retargeted}")

    # Render quick Blender EEVEE verification previews aimed at EVALUATED pose head!
    PREVIEW_DIR.mkdir(parents=True, exist_ok=True)
    if rig.animation_data:
        for tr in rig.animation_data.nla_tracks:
            tr.mute = True
        rig.animation_data.use_nla = False
        idle = bpy.data.actions.get("Idle")
        if idle:
            rig.animation_data.action = idle
            if hasattr(idle, "slots") and len(idle.slots) > 0:
                rig.animation_data.action_slot = idle.slots[0]
    bpy.context.scene.frame_set(1)
    bpy.context.view_layer.update()
    # Also render directly from a clean unlinked Action pose (aimed at center of face!)
    head_p = rig.matrix_world @ rig.pose.bones["head"].head
    face_z = head_p.z + 0.08
    head_y = head_p.y
    head_x = head_p.x
    print(f"Preview camera aiming at face=({head_x:.3f},{head_y:.3f},{face_z:.3f})")
    render_preview(rig, PREVIEW_DIR / f"preview_{gender}_front.png", (head_x, head_y - 0.68, face_z), (head_x, head_y, face_z - 0.01), frame=1, act_name="Idle")
    render_preview(rig, PREVIEW_DIR / f"preview_{gender}_3q.png", (head_x + 0.34, head_y - 0.60, face_z + 0.02), (head_x, head_y, face_z - 0.02), frame=1, act_name="Idle")
    render_preview(rig, PREVIEW_DIR / f"preview_{gender}_idle_full.png", (0.45, -2.95, 1.05), (0.0, 0.0, 0.88), frame=1, act_name="Idle")
    render_preview(rig, PREVIEW_DIR / f"preview_{gender}_full.png", (0.72, -3.05, 1.05), (0.0, 0.0, 0.88), frame=10, act_name="Walk")

    # Check also an alternate GTA5-style Creator look (gondrong/bob + polo + glasses)
    for o in bpy.data.objects:
        if o.name in ("Hair_0", "Top_0"):
            o.hide_render = True
        elif o.name in ("Hair_1", "Top_1", "Glasses_0", "Beard_0"):
            o.hide_render = False
    render_preview(rig, PREVIEW_DIR / f"preview_{gender}_alt.png", (head_x + 0.28, head_y - 1.15, face_z - 0.16), (head_x, head_y, face_z - 0.22), frame=1, act_name="Idle")

    # Restore NLA tracks unmuted before glTF export so ALL 11 clips export cleanly!
    if rig.animation_data:
        for tr in rig.animation_data.nla_tracks:
            tr.mute = False
        rig.animation_data.use_nla = True

    # Unhide ALL meshes for export (Bevy toggles visibility dynamically in Creator & gameplay!)
    for o in bpy.data.objects:
        if o.type == "MESH":
            o.hide_render = False
            o.hide_viewport = False

    # Select rig + all child meshes for clean glTF export
    bpy.ops.object.select_all(action="DESELECT")
    rig.select_set(True)
    for o in bpy.data.objects:
        if o.type == "MESH":
            o.select_set(True)
    bpy.context.view_layer.objects.active = rig

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_glb = OUT_DIR / f"hero_creator_{gender}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(out_glb),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_skins=True,
        export_morph=True,
        export_morph_normal=True,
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
    parser.add_argument("--gender", choices=["male", "female"], default="male")
    args = parser.parse_args(argv)
    build_hero(args.gender)


if __name__ == "__main__":
    main()
