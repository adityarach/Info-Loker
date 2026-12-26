"""Finish localized, grounded GLBs with a shaped face, skin albedo and motorcycle pose.
Usage: python tools/art/street_cast.py [--source <grounded cast directory>]
"""
import argparse
import copy
from io import BytesIO
import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.spatial.transform import Rotation

from ground_cast import OUT, types


def complexion(rgb, female, mature, variant=0):
    # Coordinates in mm on the front of the bind mesh. Keep the edge at
    # exactly the body's skin colour so the neck remains seamless.
    y, x = np.mgrid[1820:1540:512j, -140:140:512j]
    u = abs(x)
    color = np.broadcast_to(rgb, (*x.shape, 3)).copy()

    def blend(weight, tint):
        color[:] += np.clip(weight, 0, 1)[:, :, None]*(np.asarray(tint)-color)

    def oval(cx, cy, w, h):
        return np.exp(-((u-cx)/w)**2-((y-cy)/h)**2)

    def stroke(cy, h):
        return np.clip(.5 + h - abs(y-cy), 0, 1)

    blend(.13*oval(42,1652,23,16), [.55,.095,.048])
    blend(.20*oval(36,1686,27,17), [.10,.033,.018])
    blend(.08*oval(0,1725,48,24), [.96,.67,.45])
    # Lash lines follow the upper and lower lids. Cut the iris at the lids.
    if variant:
        # Cast shadows at the temples and along the nose. Soft gradients
        # retain the skin tone through the transition to the unpainted neck.
        blend(.21*oval(73,1667,16,62), [.11,.038,.021])
        blend(.22*oval(23,1584,29,12), [.12,.04,.02])
        blend(.16*oval(14,1660,6,19), [.09,.035,.014])
        blend(.15*oval(5,1638,13,4), [.12,.026,.014])
        blend(.16*oval(38,1669,18,4), [.83,.46,.23])
        blend(.25*oval(34,1696,24,7), [.105,.037,.017])
        blend(.13*oval(39,1677,20,6), [.15,.036,.012])
        if mature:
            blend(.26*oval(17,1590,29,19), [.08,.047,.036])
    t = (u-36)/(17 if female else 16)
    axis = 1686 + (1.9 if female else .75)*t
    upper = axis + (7.3 if female else 6.1)*(1-t*t)
    lower = axis - 4.6*(1-t*t)
    eye = np.clip(np.minimum(upper-y, y-lower)+.5,0,1)
    if variant:
        blend(eye, [.49,.43,.37])
        blend(eye*oval(36,1684,15,4), [.87,.83,.73])
    else:
        blend(eye, [.64,.57,.48])
    r = np.hypot(u-35, y-1687)
    blend(eye*np.clip(7.6-r,0,1), [.017,.008,.005])
    blend(eye*np.clip(6.3-r,0,1), [.099,.038,.011])
    blend(eye*np.clip(4.1-r,0,1), [.006,.004,.003])
    blend(eye*np.exp(-((x-np.sign(x)*35+2)**2+(y-1689)**2)/2.3), [1.,.97,.93])
    if variant:
        blend(eye*np.clip(6.9-r,0,1)*.75, [.032,.014,.008])
        blend(eye*np.clip(4.4-r,0,1), [.004,.002,.001])
        blend(eye*oval(34,1689,.96,.96)*.87, [1.,1.,.96])
        blend(eye*oval(38,1684,1.3,1.1), [.11,.044,.016])
    blend(stroke(upper+4, .66)*.43*(abs(t)<.97), [.115,.04,.024])
    blend(stroke(lower,.57)*.55*(abs(t)<1.), [.10,.037,.017])
    blend(stroke(upper,1.2 if female else 1.)*(abs(t)<1.045), [.016,.006,.004])
    # Individual brows, with a softly tapered tail.
    b=(u-38)/25
    arch=1707+(4 if female else 2.5)*(1-(b-.23)**2) - 3*b*b
    height=np.maximum(0,(3 if female else 4.3)*(1-.34*b)*(1-b**4))
    blend(stroke(arch,height)*.92*(abs(b)<1), [.028,.013,.009])
    blend(.22*oval(13,1652,4,12), [.12,.052,.029])
    blend(.54*oval(8,1639,4,1.8), [.062,.021,.011])
    blend(.18*oval(0,1649,5,7), [.85,.52,.32])
    blend(.15*oval(0,1599,14,3), [.09,.031,.017])
    lip=u/(24 if female else 26)
    mid=1614 + 3.9*lip**2 - .75*np.cos(lip*7)
    high=mid+(1-lip**2)*(4.3+1.7*np.exp(-((u-6)/4)**2))
    low=mid-(1-lip**2)*5.6
    blend(np.clip(np.minimum(y-low,high-y)+.5,0,1)*(.86 if female else .58), [.38,.071,.053])
    blend(oval(0,1611,11,1.4)*.24,[.99,.53,.37])
    blend(stroke(mid,.93)*.80*(lip<1),[.084,.022,.014])
    blend(.48*oval(25,1618,2.2,2.3),[.093,.025,.014])
    if mature:
        blend(.21*oval(36,1673,16,1.7),[.08,.03,.012])
        blend(.18*oval(27,1629,4,13),[.08,.03,.012])
    if variant:
        grain = np.random.default_rng(variant).normal(0,1,x.shape)
        color *= (1+grain*.028*oval(0,1660,66,90))[:,:,None]
        if mature:
            blend(.14*(grain>1.35)*oval(20,1591,35,19), [.046,.021,.015])
        hair = np.sin(u*3.9 + (y-arch)*(.7+b)*1.6)
        blend(.33*stroke(arch,height+1)*np.maximum(0,hair)*(abs(b)<1), [.043,.014,.007])
    srgb=np.where(color<=.0031308,color*12.92,1.055*color**(1/2.4)-.055)
    data=BytesIO()
    Image.fromarray(np.uint8(np.clip(srgb*255+.5,0,255))).save(data,format="PNG")
    return data.getvalue()


def convert(path):
    source=bytearray(path.read_bytes())
    size=struct.unpack_from("<I",source,12)[0]
    g=json.loads(source[20:20+size])
    if g["asset"].get("extras",{}).get("street_cast"):
        return
    assert g["asset"]["extras"]["grounded_cast"]
    nodes=g["nodes"]
    access=g["accessors"]
    views=g["bufferViews"]
    materials=g["materials"]
    names={n["name"]:i for i,n in enumerate(nodes)}
    parents={child:i for i,n in enumerate(nodes) for child in n.get("children",[])}
    binary=source[28+size:]
    extra=bytearray()
    female=path.name.startswith(("woman","ibu"))
    mature=path.name.startswith("bapak")

    def array(idx):
        a=access[idx]
        v=views[a["bufferView"]]
        data=extra if v.get("byteOffset",0)>=len(binary) else binary
        offset=v.get("byteOffset",0)+a.get("byteOffset",0)-(len(binary) if data is extra else 0)
        return np.frombuffer(data,types[a["componentType"]],count=v["byteLength"]//np.dtype(types[a["componentType"]]).itemsize,offset=offset).reshape(a["count"],-1)

    def add(data):
        views.append(dict(buffer=0,byteOffset=len(binary)+len(extra),byteLength=len(data)))
        extra.extend(data)
        extra.extend(bytes(-len(extra)%4))
        return len(views)-1

    def new(idx,values):
        a=access[idx].copy()
        raw=np.asarray(values,dtype=types[a["componentType"]]).tobytes()
        a.update(bufferView=add(raw),byteOffset=0,count=len(values))
        if "min" in a:
            a.update(min=values.min(0).tolist(),max=values.max(0).tolist())
        access.append(a)
        return len(access)-1

    def bounds(idx):
        v=array(idx)
        access[idx].update(min=v.min(0).tolist(),max=v.max(0).tolist())

    # Replace protruding eye blocks, brow wedges and mouth strips. Keep
    # accessories and any scalp triangles sharing eyebrow material.
    for mesh in g["meshes"]:
        for p in list(mesh["primitives"]):
            mat=materials[p["material"]]
            name=mat["name"]
            attr=p["attributes"]
            idx=attr["POSITION"]
            v=array(idx)
            if name.startswith("M_"):
                for node in nodes:
                    if node.get("mesh")==g["meshes"].index(mesh):
                        node.pop("mesh")
                        node.pop("skin",None)
            if name in ("Hair","Hair_Blond","Hair_Brown","DarkBrown","Eyebrows"):
                mat["pbrMetallicRoughness"]["baseColorFactor"]=[.036,.018,.012,1.]
            if "Body" in mesh["name"] and name=="Skin":
                # Slim the palm and fingers about each wrist, fade into the forearm.
                joints=g["skins"][0]["joints"]
                ids=np.array([nodes[i]["name"] for i in joints])
                weight=array(attr["WEIGHTS_0"])
                for suffix in (".L",".R"):
                    selection=np.array([n.endswith(suffix) and n.startswith(("Hand","Thumb","Pinky","Index","Ring","Middle")) for n in ids])
                    mask=(selection[array(attr["JOINTS_0"])]*weight).sum(axis=1,keepdims=True)
                    mask=np.clip(mask,0,1)
                    wrist=np.linalg.inv(array(g["skins"][0]["inverseBindMatrices"])[joints.index(names["Hand"+suffix])].reshape(4,4).T)[:3,3]
                    v[:]-=(v-wrist)*mask*.16
                bounds(idx)
            if "Head" not in mesh["name"]:
                continue
            if name in ("Eye","Brown","Eyebrows","Hair_Brown","DarkBrown"):
                tri=array(p["indices"]).reshape(-1,3)
                center=v[tri].mean(1)
                keep=~((center[:,2]>.119)&(center[:,1]<1.721)&(abs(center[:,0])<.075))
                if not keep.any():
                    mesh["primitives"].remove(p)
                elif not keep.all():
                    p["indices"]=new(p["indices"],tri[keep].reshape(-1,1))
            if name!="Skin":
                continue
            x,y,z=v.T
            # Round cheek and jaw, soften the nose bridge, form shallow orbits.
            front=np.clip((z-.075)/.045,0,1)
            x*=1+front*np.exp(-((y-1.609)/.048)**2)*(.07 if female else .12)
            z+=front*(.004*np.exp(-((abs(x)-.044)/.024)**2-((y-1.65)/.018)**2)
                    -.003*np.exp(-((abs(x)-.036)/.021)**2-((y-1.687)/.013)**2))
            uv=array(attr["TEXCOORD_0"])
            uv[:,0]=.5+x/.28
            uv[:,1]=np.where(z>.086,np.clip((1.82-y)/.28,.005,.996),.996)
            bounds(idx)
            face=copy.deepcopy(mat)
            face["name"]="Complexion"
            pbr=face["pbrMetallicRoughness"]
            pixel=complexion(pbr["baseColorFactor"][:3],female,mature)
            images=g.setdefault("images",[])
            images.append(dict(bufferView=add(pixel),mimeType="image/png"))
            textures=g.setdefault("textures",[])
            textures.append(dict(source=len(images)-1))
            pbr.update(baseColorTexture=dict(index=len(textures)-1),baseColorFactor=[1.,1.,1.,1.],roughnessFactor=.79)
            p["material"]=len(materials)
            materials.append(face)


    # Reindex after deleting the now unused mouth strips.
    used=sorted({n["mesh"] for n in nodes if "mesh" in n})
    g["meshes"]=[g["meshes"][i] for i in used]
    for n in nodes:
        if "mesh" in n:
            n["mesh"]=used.index(n["mesh"])

    drive=next(a for a in g["animations"] if a["name"]=="Drive")
    def channels(clip):
        return {(c["target"]["node"],c["target"]["path"]):clip["samplers"][c["sampler"]] for c in clip["channels"]}

    if female:
        # On this rig the thighs are siblings of the pelvis.
        samplers=channels(drive)
        hips=names["Hips"]
        hip=samplers[hips,"translation"]
        for side in (".L",".R"):
            i=names["UpperLeg"+side]
            s=samplers[i,"translation"]
            val=array(hip["output"])-nodes[hips]["translation"]+nodes[i]["translation"]
            s.update(input=hip["input"],output=new(s["output"],val))

    ride=copy.deepcopy(drive)
    ride["name"]="Ride"
    g["animations"].append(ride)
    samplers=channels(ride)

    def orientation(i):
        s=samplers.get((i,"rotation"))
        local=Rotation.from_quat(array(s["output"])[0] if s else nodes[i].get("rotation",[0,0,0,1]))
        return orientation(parents[i])*local if i in parents else local

    def rotate(i,world_delta):
        par=orientation(parents[i])
        s=samplers[i,"rotation"]
        q=Rotation.from_quat(array(s["output"]))
        s["output"]=new(s["output"],(par.inv()*world_delta*par*q).as_quat())

    def aim(i,j,d):
        s=samplers.get((j,"translation"))
        v=array(s["output"])[0] if s else nodes[j]["translation"]
        delta=Rotation.align_vectors(np.array(d),orientation(i).apply(v))[0]
        rotate(i,delta)

    # Tilt upper body forward and bring the hands to the wider handlebar.
    for bone in ("Torso","Chest"):
        if bone in names and (names[bone],"rotation") in samplers:
            rotate(names[bone],Rotation.from_euler("x",21 if bone=="Torso" else 11,degrees=True))
    for suffix,sign in [(".L",1),(".R",-1)]:
        def bone(name):
            return names[name+suffix]
        foot=bone("Foot")
        upright=orientation(foot)
        aim(bone("UpperLeg"),bone("LowerLeg"),[sign*.117,-.21,.326])
        aim(bone("LowerLeg"),foot,[sign*.025,-.413,-.202])
        rotate(foot,upright*orientation(foot).inv())
        aim(bone("UpperArm"),bone("LowerArm"),[sign*.120,-.189,.168])
        aim(bone("LowerArm"),bone("Hand"),[sign*.044,-.113,.263])
        aim(bone("Hand"),bone("Middle2"),[sign*.024,-.049,.096])
    # Lift the gaze and add a slow, mild change in focus. Keep the
    # first and last added rotation identical to preserve the loop seam.
    for clip in g["animations"]:
        if clip["name"] not in ("Idle","IdleTalk","Walk","Ride","Jog"):
            continue
        samplers=channels(clip)
        s=samplers[names["Head"],"rotation"]
        q=Rotation.from_quat(array(s["output"]))
        par=orientation(parents[names["Head"]])
        length=len(array(s["output"]))
        phase=np.linspace(0,np.pi*2,length)+len(path.name)*1.61
        idle=clip["name"].startswith("Idle")
        pitch=-28 if clip["name"]=="Ride" else -6
        extra_rot=Rotation.from_euler("yx",np.stack([(4.8 if idle else 1.2)*np.sin(phase),
                                  pitch+(1.6 if idle else .45)*np.cos(phase)],axis=1),degrees=True)
        s["output"]=new(s["output"],(par.inv()*extra_rot*par*q).as_quat())
    g["asset"]["extras"]["street_cast"]=1
    g["buffers"][0]["byteLength"]=len(binary)+len(extra)
    header=json.dumps(g,separators=(",",":")).encode()
    header+=b" "*(-len(header)%4)
    length=28+len(header)+len(binary)+len(extra)
    out=struct.pack("<4sIII4s",b"glTF",2,length,len(header),b"JSON")
    out+=header+struct.pack("<I4s",len(binary)+len(extra),b"BIN\0")
    (OUT/path.name).write_bytes(out+binary+extra)
    print(path.name)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source",type=Path,default=OUT)
    for path in sorted(parser.parse_args().source.glob("*_anim.glb")):
        convert(path)
