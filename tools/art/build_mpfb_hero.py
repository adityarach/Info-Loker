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
    "Interact", "Give", "Wave", "Drive", "Sit", "Ride",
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

    # Apply realistic CC0 skin (MAKESKIN = clean Principled BSDF image maps for glTF!)
    skin_rel = (
        "skins/young_asian_male/young_asian_male.mhmat"
        if is_male
        else "skins/young_asian_female/young_asian_female.mhmat"
    )
    HS.set_character_skin(ensure_asset(skin_rel), basemesh, skin_type="MAKESKIN", material_instances=False)
    normalize_principled(basemesh, roughness=0.58, max_tex=1024)
    # Warm Indonesian sawo-matang/olive default (live-customizable inside Bevy Creator!)
    tune_mat(basemesh, roughness=0.56, base_factor=(0.86, 0.74, 0.62))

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

    # Core facial parts (always visible) — low-poly opaque eyes (NO separate cornea shell to block iris!)
    eyes_obj = attach("Eyes_Main", "eyes/low-poly/low-poly.mhclo", "Eyes", roughness=0.08, max_tex=512)
    brown_eye_tex = MPFB_DATA / "eyes/materials/brown_eye.png"
    if brown_eye_tex.exists() and eyes_obj.material_slots:
        mat = eyes_obj.material_slots[0].material
        if mat and mat.use_nodes:
            bsdf = next((n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf:
                if "Specular IOR Level" in bsdf.inputs:
                    bsdf.inputs["Specular IOR Level"].default_value = 0.45
                if "Coat Weight" in bsdf.inputs:
                    bsdf.inputs["Coat Weight"].default_value = 0.0
                for lk in list(bsdf.inputs["Roughness"].links):
                    mat.node_tree.links.remove(lk)
                bsdf.inputs["Roughness"].default_value = 0.08
                if bsdf.inputs["Base Color"].is_linked:
                    tn = bsdf.inputs["Base Color"].links[0].from_node
                    if tn.type == "TEX_IMAGE":
                        tn.image = bpy.data.images.load(str(brown_eye_tex), check_existing=True)
                        tn.image.scale(512, 512)
    attach("Teeth_Main", "teeth/teeth_base/teeth_base.mhclo", "Teeth", roughness=0.25, max_tex=512)
    lashes = attach("Lashes_Main", "eyelashes/mindfront_eyelashes_02/mindfront_eyelashes_02.mhclo", "Eyelashes", alpha_mask=True, alpha_cutoff=0.14, roughness=0.98, max_tex=512)
    tune_mat(lashes, roughness=0.98, base_factor=(0.03, 0.025, 0.025))
    for slot in lashes.material_slots:
        if slot.material and slot.material.use_nodes:
            bsdf = next((n for n in slot.material.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
            if bsdf and "Specular IOR Level" in bsdf.inputs:
                bsdf.inputs["Specular IOR Level"].default_value = 0.0

    # Eyebrows (2 crisp fuller CC0 styles — low alpha cutoff so individual hairs stay visible!)
    b0 = attach("Brow_0", "eyebrows/eyebrow002/eyebrow002.mhclo", "Eyebrows", alpha_mask=True, alpha_cutoff=0.10, roughness=0.62, max_tex=512, visible=True)
    b1 = attach("Brow_1", "eyebrows/eyebrow009/eyebrow009.mhclo", "Eyebrows", alpha_mask=True, alpha_cutoff=0.10, roughness=0.62, max_tex=512, visible=False)
    tune_mat(b0, base_factor=(0.06, 0.05, 0.04))
    tune_mat(b1, base_factor=(0.06, 0.05, 0.04))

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

    # Curated CC0 alpha-card hairstyles (default visible = index 0! Clean eye-framing styles first)
    hair_catalog = (
        [
            ("Hair_0", "hair/short04/short04.mhclo", True),                                 # Klimis Pendek
            ("Hair_1", "hair/o4saken_long01/o4saken_long01.mhclo", False),                  # Gondrong Wolf
            ("Hair_2", "hair/short02/short02.mhclo", False),                                # Pendek Rapi
            ("Hair_3", "hair/culturalibre_hair_02/culturalibre_hair_02.mhclo", False),      # Modern Layer
            ("Hair_4", "hair/littleright_bobcut_hair/littleright_bobcut_hair.mhclo", False), # Bob Sedang
        ]
        if is_male
        else [
            ("Hair_0", "hair/long01/long01.mhclo", True),
            ("Hair_1", "hair/littleright_bobcut_hair/littleright_bobcut_hair.mhclo", False),
            ("Hair_2", "hair/ponytail01/ponytail01.mhclo", False),
            ("Hair_3", "hair/toigo_blunt_bob_with_bangs/toigo_blunt_bob_with_bangs.mhclo", False),
            ("Hair_4", "hair/short04/short04.mhclo", False),
        ]
    )
    for hname, hrel, vis in hair_catalog:
        ho = attach(hname, hrel, "Hair", alpha_mask=True, roughness=0.58, max_tex=512, visible=vis)
        tune_mat(ho, roughness=0.62, base_factor=(0.16, 0.13, 0.11))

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
