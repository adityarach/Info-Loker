"""Transplant synthesized biomechanical Walk, Jog, and Sprint clips from a freshly built
MPFB2 game_engine rig (npc_man_casual.glb / npc_woman_casual.glb) onto hero_studio_male.glb
and hero_studio_female.glb without touching any Ruang Gaya morphs, skin PBR, or wardrobe parts.
"""
import sys
from pathlib import Path
import numpy as np

from scipy.spatial.transform import Rotation

sys.path.insert(0, str(Path(__file__).resolve().parent))
from fit_cast import Model, OUT


def transplant_clips(src_path: Path, dst_path: Path, clip_names=("Walk", "Jog", "Sprint")):
    src = Model(src_path)
    dst = Model(dst_path)
    dst_node_by_name = {n["name"]: i for i, n in enumerate(dst.nodes) if "name" in n}

    for cname in clip_names:
        sa = src.clips[cname]
        da = dst.clips[cname]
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

            # Append input & output accessors cleanly into dst buffer
            def add_accessor(vals, acc_type):
                raw = vals.astype("<f4").tobytes()
                views = dst.doc["bufferViews"]
                bv_idx = len(views)
                views.append(
                    dict(
                        buffer=0,
                        byteOffset=len(dst.buf) + len(dst.appended),
                        byteLength=len(raw),
                    )
                )
                dst.appended += raw + bytes(-len(raw) % 4)
                accs = dst.doc["accessors"]
                acc_idx = len(accs)
                accs.append(
                    dict(
                        bufferView=bv_idx,
                        componentType=5126,
                        count=len(vals),
                        type=acc_type,
                        min=vals.min(0).tolist() if vals.ndim > 1 else [float(vals.min())],
                        max=vals.max(0).tolist() if vals.ndim > 1 else [float(vals.max())],
                    )
                )
                return acc_idx

            in_acc = add_accessor(in_vals, "SCALAR")
            out_type = "VEC4" if path == "rotation" else "VEC3"
            out_acc = add_accessor(out_vals, out_type)
            s_idx = len(new_samplers)
            new_samplers.append(dict(input=in_acc, output=out_acc, interpolation=samp.get("interpolation", "LINEAR")))
            new_channels.append(dict(sampler=s_idx, target=dict(node=dst_node_by_name[s_node_name], path=path)))

        da["samplers"] = new_samplers
        da["channels"] = new_channels

    # All new accessors are now in `dst.appended`; ground pelvis height in-place & verify!
    shoe = "Shoes_0" if "Shoes_0" in dst.parts else "Shoes_Main"
    root_node = next(n for n in dst.nodes if n.get("name") == "Root")
    up_in_root = Rotation.from_quat(root_node.get("rotation", [0.0, 0.0, 0.0, 1.0])).inv().apply([0.0, 1.0, 0.0])
    for cname in clip_names:
        da = dst.clips[cname]
        pose = dst.pose(cname)
        low = dst.skin(shoe, pose)[:, :, 1].min(1)
        shift = 0.003 - (low if cname == "Walk" else np.full_like(low, low.min()))
        for ch in da["channels"]:
            if dst.nodes[ch["target"]["node"]].get("name") == "pelvis" and ch["target"]["path"] == "translation":
                out_i = da["samplers"][ch["sampler"]]["output"]
                tr_view = dst.arr(out_i)
                tr_view[:] = tr_view + shift[:, None] * up_in_root
                dst.doc["accessors"][out_i]["min"] = tr_view.min(0).tolist()
                dst.doc["accessors"][out_i]["max"] = tr_view.max(0).tolist()
        low_after = dst.skin(shoe, dst.pose(cname))[:, :, 1].min(1)
        assert abs(low_after.min() - 0.003) < 0.002, (dst_path.name, cname, low_after.min())
        if cname == "Walk":
            assert low_after.max() < 0.010, (dst_path.name, cname, low_after.max())
        print(f"  {dst_path.name} [{cname}]: min_y={low_after.min():.4f} max_y={low_after.max():.4f} OK")

    dst.write(dst_path)
    print(f"Synced {clip_names} from {src_path.name} -> {dst_path.name} ({dst_path.stat().st_size / 1e6:.2f} MB)")


if __name__ == "__main__":
    transplant_clips(OUT / "npc_man_casual.glb", OUT / "hero_studio_male.glb")
    transplant_clips(OUT / "npc_woman_casual.glb", OUT / "hero_studio_female.glb")
