"""Soften welded character surfaces and calibrate the UAL1 clips against shoe soles."""
from pathlib import Path
import argparse
import struct
import json
import numpy as np
from scipy.spatial.transform import Rotation

ROOT = Path(__file__).resolve().parents[2] / "apps/info_loker/assets/models"
OUT = ROOT / 'kota'
OUT.mkdir(exist_ok=True)
STAGING = ROOT.parents[3] / "target/art-staging"
types = {5121:'u1',5123:'<u2',5125:'<u4',5126:'<f4'}


def relax_hands(gltf, arr):
    # Both hand rigs point along +Y, with the palm facing -Z. The two
    # skeletons start numbering phalanges at different indices.
    names=[n['name'] for n in gltf["nodes"]]
    first=1 if "Index1.L" in names else 2
    touched=set()
    for anim in gltf['animations']:
        strength={"Idle":.78,"IdleTalk":.39,"Walk":.72,"Jog":1.13,"Sprint":1.28,"Sit":.46}.get(anim['name'])
        if not strength:
            continue
        for ch in anim['channels']:
            if ch['target']['path']!='rotation':
                continue
            node=names[ch['target']['node']].split('.')[0]
            if not node[-1].isdigit():
                continue
            coefficient={"Index":.72,"Middle":.92,"Ring":1.05,"Pinky":1.16}.get(node[:-1])
            if not coefficient:
                continue
            idx=anim["samplers"][ch["sampler"]]["output"]
            if idx in touched:
                continue
            touched.add(idx)
            q=arr(idx)
            angle=[19.,31.,16.][int(node[-1])-first]*coefficient*strength
            q[:]=(Rotation.from_quat(q)*Rotation.from_euler("x",-angle,degrees=True)).as_quat()


def convert(path, output, finish=False, verify=False):
    data = bytearray(path.read_bytes())
    length, = struct.unpack_from('<I',data,12)
    gltf = json.loads(data[20:20+length])
    nodes = gltf['nodes']
    if finish and not verify and gltf['asset'].get('extras',{}).get('grounded_cast'):
        return
    def arr(idx):
        a = gltf['accessors'][idx]
        view = gltf['bufferViews'][a['bufferView']]
        k = {'VEC2':2,'SCALAR':1,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']]
        return np.ndarray((a['count'],k),dtype=types[a['componentType']],buffer=data,
                          offset=28+length+view.get('byteOffset',0)+a.get('byteOffset',0))
    if verify:
        assert finish
    elif finish:
        relax_hands(gltf,arr)
        gltf['asset'].setdefault('extras',{})['grounded_cast']=1
    else:
        for mat in gltf['materials']:
            m = mat['pbrMetallicRoughness']
            m.update(metallicFactor=0,roughnessFactor=.76 if 'Skin' not in mat['name'] else .62)
            if 'Skin' in mat['name']:
                m['baseColorFactor'][:3]=[.49,.245,.128] if 'Darker' not in mat['name'] else [.36,.166,.088]
            if 'Blond' in mat['name']:
                m['baseColorFactor'][:3]=[.059,.031,.019]
            if mat['name']=='Purple':
                m['baseColorFactor'][:3]=[.024,.19,.21]
    extra = bytearray()
    initial_size = len(data)-length-28

    def replace(idx, values):
        a = gltf['accessors'][idx]
        old = gltf['bufferViews'][a['bufferView']]
        a['bufferView'] = len(gltf['bufferViews'])
        a['count'] = len(values)
        a['byteOffset'] = 0
        if 'min' in a:
            a.update(min=values.min(axis=0).tolist(),max=values.max(axis=0).tolist())
        raw = values.astype(types[a['componentType']]).tobytes()
        view = dict(buffer=0,byteLength=len(raw),byteOffset=initial_size+len(extra))
        if 'target' in old:
            view['target']=old['target']
        gltf['bufferViews'].append(view)
        extra.extend(raw)
        extra.extend(bytes(-len(extra)%4))

    def round_surface(prim, welded_normals):
        # Split each triangle at projected edge midpoints. Interpolate the entire
        # joint distribution before selecting the four strongest bones.
        attrs=prim['attributes']
        p,n,j,w,uv=[arr(attrs[k]) for k in ('POSITION','NORMAL','JOINTS_0','WEIGHTS_0','TEXCOORD_0')]
        t=arr(prim['indices']).reshape(-1,3)
        edges=np.stack([t,np.roll(t,-1,axis=1)],axis=-1).reshape(-1,2)
        pairs,idx=np.unique(np.sort(edges,axis=1),axis=0,return_inverse=True)
        a,b=pairs.T
        na,nb=welded_normals[a],welded_normals[b]
        delta=p[b]-p[a]
        def dot(u,v):
            return (u*v).sum(axis=1,keepdims=True)
        lift=nb*dot(delta,nb)-na*dot(delta,na)
        factor=np.clip(dot(na,nb),0.,1.)*.112
        mid=(p[a]+p[b])*.5+np.clip(factor*lift,-.004,.004)
        normal=n[a]+n[b]
        normal/=np.maximum(np.linalg.norm(normal,axis=1,keepdims=True),1e-7)
        dense=np.zeros((len(a),int(j.max())+1))
        for endpoint in (a,b):
            np.add.at(dense,(np.arange(len(a))[:,None],j[endpoint]),w[endpoint]*.5)
        dense=np.pad(dense,((0,0),(0,max(0,4-dense.shape[1]))))
        bones=np.argsort(-dense,axis=1)[:,:4]
        weights=np.take_along_axis(dense,bones,axis=1)
        weights/=np.maximum(weights.sum(axis=1,keepdims=True),1e-7)
        if "COLOR_0" in attrs:
            color=arr(attrs["COLOR_0"]).astype(float)
            replace(attrs["COLOR_0"],np.vstack((color,(color[a]+color[b])*.5)))
        x,y,z=t.T
        xy,yz,zx=(idx.reshape(-1,3)+len(p)).T
        tris=np.array([[x,xy,zx],[xy,y,yz],[zx,yz,z],[xy,yz,zx]]).transpose(0,2,1)
        assert tris.max()<65535
        replace(prim['indices'],tris.reshape(-1,1))
        for key,values in [('POSITION',mid),('NORMAL',normal),('JOINTS_0',bones),
                           ('WEIGHTS_0',weights),('TEXCOORD_0',(uv[a]+uv[b])*.5)]:
            replace(attrs[key],np.vstack((arr(attrs[key]),values)))

    soles = []
    for mesh in gltf['meshes']:
        for prim in mesh['primitives']:
            attr = prim['attributes']
            pos,norm = (arr(attr[k]) for k in ['POSITION','NORMAL'])
            if finish:
                if 'Feet' in mesh['name'] or 'Shoe' in mesh['name']:
                    soles.append((np.c_[pos,np.ones(len(pos))],arr(attr['JOINTS_0']),arr(attr['WEIGHTS_0'])))
                continue
            # Preserve UV and skinning splits. Blend the normals across coincident vertices.
            _,weld = np.unique(pos.round(5),axis=0,return_inverse=True)
            weld = weld.flatten()
            sums = np.zeros((weld.max()+1,3))
            np.add.at(sums,weld,norm)
            avg = sums[weld]
            avg /= np.maximum(np.linalg.norm(avg,axis=1,keepdims=True),1e-7)
            n = norm*.12+avg*.88
            norm[:]=n/np.maximum(np.linalg.norm(n,axis=1,keepdims=True),1e-7)
            if 'Feet' in mesh['name'] or 'Shoe' in mesh['name']:
                soles.append((np.c_[pos,np.ones(len(pos))],arr(attr['JOINTS_0']),arr(attr['WEIGHTS_0'])))
            if len(pos)>120:
                round_surface(prim,avg)
    skin = gltf['skins'][0]
    inverse = arr(skin['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1)
    parents = {child:i for i,node in enumerate(nodes) for child in node.get('children',[])}
    hips = next(i for i,n in enumerate(nodes) if n['name']=='Hips')
    assert soles, path
    used = {}
    for anim in gltf['animations']:
        if anim['name'] in ('Drive','Ride'):
            continue
        samples = {}
        for ch in anim['channels']:
            s=anim['samplers'][ch['sampler']]
            samples[ch['target']['node'],ch['target']['path']]=s
        hip = samples[hips,'translation']['output']
        if not verify and hip in used:
            for leg,sampler in used[hip].items():
                samples[leg,'translation'].update(sampler)
            continue
        used[hip]={}
        times = arr(samples[hips,'translation']['input']).flatten()
        mats = {}
        def world(i):
            if i in mats:
                return mats[i]
            def component(key,fallback):
                if (i,key) not in samples:
                    return np.tile(nodes[i].get(key,fallback),(len(times),1))
                s=samples[i,key]
                return np.stack([np.interp(times,arr(s['input']).flatten(),x) for x in arr(s['output']).T],axis=1)
            m = np.tile(np.eye(4),(len(times),1,1))
            m[:,:3,:3] = Rotation.from_quat(component('rotation',[0,0,0,1])).as_matrix()*component('scale',[1,1,1])[:,None,:]
            m[:,:3,3] = component('translation',[0,0,0])
            mats[i] = world(parents[i])@m if i in parents else m
            return mats[i]
        if not finish and anim['name'] in ('Idle','IdleTalk'):
            # Relax the wide action stance. Preserve bone lengths, breathing
            # and foot orientation while bringing both feet under the pelvis.
            ids={node['name']:i for i,node in enumerate(nodes)}
            def orientation(i):
                m=world(i)[0,:3,:3]
                return Rotation.from_matrix(m/np.linalg.norm(m,axis=0))
            def turn(i,delta):
                if (i,'rotation') not in samples:
                    return
                parent=orientation(parents[i])
                q=arr(samples[i,'rotation']['output'])
                q[:]=(parent.inv()*delta*parent*Rotation.from_quat(q)).as_quat()
                mats.clear()
            def align(start,end,target):
                i,k=ids[start],ids[end]
                source=world(k)[0,:3,3]-world(i)[0,:3,3]
                turn(i,Rotation.align_vectors(np.array(target),source)[0])
            for suffix,side in [('.L',1),('.R',-1)]:
                foot=ids['Foot'+suffix]
                old=orientation(foot)
                align('UpperLeg'+suffix,'LowerLeg'+suffix,[side*.014,-.42,.072+side*.041])
                align('LowerLeg'+suffix,'Foot'+suffix,[side*.019,-.50,-.095+side*.032])
                turn(foot,old*orientation(foot).inv())
                if anim['name']=='Idle':
                    align('UpperArm'+suffix,'LowerArm'+suffix,[side*.046,-.18,-.045])
                    align('LowerArm'+suffix,'Hand'+suffix,[side*.015,-.23,.077])
                    align('Hand'+suffix,'Middle2'+suffix,[-side*.009,-.09,.026])
        joint = np.stack([world(j) for j in skin['joints']],axis=1)@inverse
        ground = np.full(len(times),np.inf)
        for v,j,w in soles:
            weights=w/np.maximum(w.sum(axis=1,keepdims=True),1e-8)
            y=np.einsum('tnij,nj,ni->tn',joint[:,j,1,:],v,weights)
            ground=np.minimum(ground,y.min(axis=1))
        if verify:
            # For runs require a contact interval, while preserving flight.
            limit = .003 if anim['name']=='Sit' else .001
            error = abs(ground.min()) if anim['name'] in ('Jog','Sprint') else np.abs(ground).max()
            assert error < limit, (path,anim['name'],error)
            continue
        # On the second rig each thigh is a sibling of Hips. Its bind offset
        # must travel with the pelvis, even when the original clip keys only
        # the pelvis. Never overwrite a constant shared by different clips.
        siblings=[i for i in nodes[parents[hips]]['children']
                  if nodes[i]['name'].startswith("UpperLeg.")]
        v=arr(hip)
        scale=world(parents[hips])[:,1,1]
        rest_y=nodes[hips]['translation'][1]
        if siblings:
            ground+=(v[:,1]-rest_y)*scale
        # Retain the airborne part of running strides.
        if anim['name'] in ('Jog','Sprint'):
            ground=np.full(len(times),ground.min())
        assert np.abs(ground).max()<.30,(path,anim['name'],ground)
        print(path.stem,anim['name'],np.round([ground.min(),ground.max()],3))
        v[:,1]-=ground/scale
        for leg in siblings:
            sampler=samples[leg,'translation']
            values=np.tile(nodes[leg]['translation'],(len(v),1))
            values[:,1]+=v[:,1]-rest_y
            new_index=len(gltf['accessors'])
            gltf['accessors'].append(dict(gltf['accessors'][sampler['output']]))
            replace(new_index,values)
            sampler.update(input=samples[hips,'translation']['input'],output=new_index)
            used[hip][leg]=sampler
        gltf['accessors'][hip].update(min=v.min(axis=0).tolist(),max=v.max(axis=0).tolist())
    for mesh in gltf['meshes']:
        for prim in mesh['primitives']:
            assert len({gltf['accessors'][k]['count'] for k in prim['attributes'].values()})==1
    if verify:
        print(path.name,"OK")
        return
    gltf['buffers'][0]['byteLength']=initial_size+len(extra)
    header=json.dumps(gltf,separators=(',',':')).encode()
    header+=b' '*(-len(header)%4)
    out=bytearray(data[:12])+struct.pack('<I4s',len(header),b'JSON')+header+data[20+length:]
    out.extend(extra)
    struct.pack_into('<I',out,20+len(header),initial_size+len(extra))
    struct.pack_into('<I',out,8,len(out))
    (output/path.name).write_bytes(out)


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--finish",action="store_true",help="Calibrate the localized rigs in place")
    parser.add_argument("--verify",action="store_true",help="Measure samples without editing the cast")
    args=parser.parse_args()
    finish=args.finish or args.verify
    source=OUT if finish else ROOT/'chars'
    output=OUT if finish else STAGING
    output.mkdir(parents=True,exist_ok=True)
    for path in sorted(source.glob('*_anim.glb')):
        convert(path,output,finish,args.verify)
