"""Finishing pass for Blender MPFB2 exports. Works on bind-space data in glTF meters."""
import argparse
import gc
import json
import struct
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation

OUT = Path(__file__).resolve().parents[2] / "apps/info_loker/assets/models/kota"
TYPES = {5121:'u1', 5123:'<u2', 5125:'<u4', 5126:'<f4'}


class Model:
    def __init__(self, path):
        raw = path.read_bytes()
        size, = struct.unpack_from('<I', raw, 12)
        self.doc = d = json.loads(raw[20:20+size])
        self.buf = bytearray(raw[28+size:])
        self.appended = bytearray()
        self.parts = {n['name']: d['meshes'][n['mesh']]['primitives'][0]
                      for n in d['nodes'] if 'mesh' in n}
        self.nodes = d['nodes']
        self.joints = [self.nodes[i]['name'] for i in d['skins'][0]['joints']]
        self.clips = {a['name']: a for a in d['animations']}

    def arr(self, i):
        a = self.doc['accessors'][i]
        v = self.doc['bufferViews'][a['bufferView']]
        assert 'byteStride' not in v
        start = v.get('byteOffset', 0) + a.get('byteOffset', 0)
        n = {'SCALAR':1, 'VEC2':2, 'VEC3':3, 'VEC4':4, 'MAT4':16}[a['type']]
        buf = self.buf if start < len(self.buf) else self.appended
        return np.frombuffer(buf, TYPES[a['componentType']], a['count']*n,
                             start if buf is self.buf else start-len(self.buf)).reshape(-1,n)

    def part(self, name, key='POSITION'):
        return self.arr(self.parts[name]['attributes'][key])

    def replace(self, i, values):
        gc.collect()
        a = self.doc['accessors'][i]
        raw = values.astype(TYPES[a['componentType']]).tobytes()
        views = self.doc['bufferViews']
        v = dict(buffer=0, byteOffset=len(self.buf)+len(self.appended), byteLength=len(raw))
        if 'target' in views[a['bufferView']]:
            v['target'] = views[a['bufferView']]['target']
        a.update(count=len(values), bufferView=len(views), byteOffset=0)
        views.append(v)
        self.appended += raw + bytes(-len(raw)%4)

    def write(self, path):
        for i, a in enumerate(self.doc['accessors']):
            if 'min' in a and 'bufferView' in a:
                v = self.arr(i)
                a.update(min=v.min(0).tolist(), max=v.max(0).tolist())
        buf = self.buf + self.appended
        self.doc['buffers'][0]['byteLength'] = len(buf)
        data = json.dumps(self.doc, separators=(',',':')).encode()
        data += b' '*(-len(data)%4)
        path.write_bytes(struct.pack('<4sIII4s', b'glTF',2,28+len(buf)+len(data),len(data),b'JSON')
                         + data + struct.pack('<I4s', len(buf), b'BIN\0') + buf)

    def channels(self, clip):
        a = self.clips[clip]
        return {(self.nodes[c['target']['node']]['name'], c['target']['path']):
                self.arr(a['samplers'][c['sampler']]['output']) for c in a['channels']}

    def pose(self, clip):
        ch = self.channels(clip)
        frames = max(map(len, ch.values()))
        world = {}
        def visit(i, parent):
            node = self.nodes[i]
            name = node['name']
            tr = ch.get((name,'translation'),node.get('translation',[0,0,0]))
            rot = ch.get((name,'rotation'),node.get('rotation',[0,0,0,1]))
            if len(tr) == 2:
                tr = np.linspace(*tr, frames)
            if len(rot) == 2:
                rot = np.linspace(*rot, frames)
            m = np.tile(np.eye(4),(frames,1,1))
            m[:,:3,:3] = Rotation.from_quat(rot).as_matrix()
            m[:,:3,3] = tr
            world[name] = parent @ m
            for child in node.get('children', []):
                visit(child,world[name])
        for root in self.doc['scenes'][0]['nodes']:
            visit(root,np.eye(4))
        skin = self.doc['skins'][0]
        inv = self.arr(skin['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1)
        return np.stack([world[j] for j in self.joints],axis=1) @ inv

    def skin(self, part, pose):
        p = self.part(part)
        j = self.part(part,'JOINTS_0')
        w = self.part(part,'WEIGHTS_0')
        return np.einsum('fvjik,vj,vk->fvi',pose[:,j,:3,:],w,np.c_[p,np.ones(len(p))])


def hood(m):
    # Horizontal cuts dynamically scaled to THIS model's measured Eyes_Main height & skull center!
    # Preserves each NPC's authored hijab color (maroon, mustard-cream, sage, etc.)!
    from scipy.interpolate import PchipInterpolator
    eye = m.part('Eyes_Main').mean(0)
    # Reference eye height of baseline female profile was 1.456m, eye z was ~0.120m
    dy = float(eye[1] - 1.456)
    dz = float(eye[2] - 0.120)
    profile = np.array([
        # height, half width, front/back radius, center_z, opening (radians)
        [1.125,.208,.188,.037,0], [1.190,.190,.176,.037,0],
        [1.250,.170,.150,.038,0], [1.292,.138,.128,.040,0],
        [1.330,.102,.106,.047,0], [1.348,.094,.103,.050,0],
        [1.356,.092,.102,.051,.31], [1.380,.092,.105,.052,.56],
        [1.425,.095,.108,.053,.69], [1.469,.094,.110,.053,.70],
        [1.492,.089,.108,.054,.58], [1.505,.086,.107,.054,.38],
        [1.511,.085,.106,.054,0], [1.525,.080,.098,.054,0],
        [1.552,.065,.080,.055,0], [1.568,.045,.057,.055,0],
        [1.577,.023,.030,.055,0], [1.582,.0,.0,.055,0]])
    profile[:, 0] += dy
    profile[:, 3] += dz * 0.5
    y_min, y_max = float(profile[0, 0]), float(profile[-1, 0])
    curve = PchipInterpolator(profile[:,0],profile[:,1:])
    pts, bones, weights, tris = [], [], [], []
    seg = 64
    levels = np.unique(np.r_[profile[:,0],np.linspace(y_min,y_max,60)])
    for row,y in enumerate(levels):
        w, r, z, opening = curve(y)
        yr = y - dy
        head = np.clip((yr-1.301)/.052,0,1)
        neck = (1-head)*np.clip((yr-1.232)/.08,0,1)*.68
        for i in range(seg+1):
            a = opening + (np.pi-opening)*2*i/seg
            drape = np.clip((1.345-yr)/.18,0,1)
            # Shoulder hem lifts smoothly at the sides; gentle natural cloth folds
            lift = drape*(.108*np.sin(a)**2 + .017*np.sin(a))
            fold = drape*(.026*np.cos(9*a+9*yr)+.016*np.sin(14*a-11*yr))
            edge = .0025 if opening>0 and i in (1,seg-1) else 0
            pts.append([(w*(1+fold)+edge)*np.sin(a), y+lift,
                        z+(r*(1+fold)+edge)*np.cos(a)])
            bones.append([m.joints.index(b) for b in ('head','neck_01','spine_03','Root')])
            weights.append([head,neck,1-head-neck,0])
            if row and i:
                k = len(pts)-1
                tris.extend([[k-seg-2,k-seg-1,k],[k-seg-2,k,k-1]])
    p,t = np.array(pts), np.array(tris)
    n = np.zeros_like(p)
    a,b,c = p[t].transpose(1,0,2)
    for j in t.T:
        np.add.at(n,j,np.cross(b-a,c-a))
    for j in range(0,len(n),seg+1):
        if np.linalg.norm(p[j]-p[j+seg]) < .0001:
            n[j] = n[j+seg] = n[j]+n[j+seg]
    n[-seg-1:] = [0,1,0]
    n /= np.maximum(np.linalg.norm(n,axis=1,keepdims=True),1e-12)
    part = m.parts['NPC_Hijab']
    for attr, val in zip(('POSITION','NORMAL','JOINTS_0','WEIGHTS_0'),(p,n,bones,weights)):
        m.replace(part['attributes'][attr],np.array(val))
    m.replace(part['indices'],t.reshape(-1,1))
    mat = m.doc['materials'][part['material']]
    mat['doubleSided'] = True
    # Preserve authored hijab color instead of forcing maroon on every hijab NPC!
    mat['pbrMetallicRoughness']['roughnessFactor'] = 0.88


def tailor(m, female):
    # Retain exposed skin on shorts and short sleeves. Only render those
    # triangles with the matching outfit, keeping the original facial targets.
    part = m.parts['HeroBody']
    idx = part['indices']
    tris = m.arr(idx).reshape(-1,3).copy()
    x,y,z = m.part('HeroBody')[tris].mean(axis=1).T
    x = abs(x)
    waist = .913 if female else .97
    legs = (y > .105) & (y < (.77 if female else .82)) & (x < .26)
    arm = (x > (.19 if female else .21)) & (x < (.366 if female else .416)) & (y > waist-.12)
    inside = (y < .105) | ((x < (.139 if female else .155)) & (y < waist+.245))
    node = next(n for n in m.nodes if n['name']=='HeroBody')
    parent = next(n for n in m.nodes if n['name']=='HeroRig')
    for name,mask in [('BareLegs',legs), ('BareArms',arm)]:
        a = m.doc['accessors']
        new = len(a)
        a.append(a[idx].copy())
        m.replace(new, tris[mask].reshape(-1,1))
        primitive = dict(attributes=part['attributes'],material=part['material'],indices=new)
        parent['children'].append(len(m.nodes))
        m.nodes.append(dict(name=name,skin=node['skin'],mesh=len(m.doc['meshes'])))
        m.doc['meshes'].append(dict(name=name,primitives=[primitive]))
    m.replace(idx,tris[~(legs|arm|inside)].reshape(-1,1))
    # Pull trousers under the shirt, blend the cuff out over the waistband.
    for i in range(3):
        p = m.part(f'Bottom_{i}')
        u = np.clip((p[:,1]-waist+.165)/.125,0,1)
        p[:,0] *= 1-.104*u
        p[:,2] += ((.024 if female else .011)-p[:,2])*.15*u
        p = m.part(f'Top_{i}')
        u = np.clip((waist+.11-p[:,1])/.14,0,1) * (abs(p[:,0])<.207)
        p[:,0] *= 1+u*(.13 if female else .085)
        p[:,2] += (p[:,2]-(.03 if female else .014))*.16*u
        p[:,1] -= u*(.062 if female and i==0 else .024)


def fine_lashes(m):
    # Preserve whole lashes on both eyes. The source contains 1,416 separate
    # strands, heavier than several of the NPC bodies at street distance.
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    part = m.parts['Lashes_Main']
    tris = m.arr(part['indices']).reshape(-1,3)
    n = len(m.part('Lashes_Main'))
    graph = coo_matrix((np.ones(tris.size),(tris.ravel(),np.roll(tris,1,axis=1).ravel())),shape=(n,n))
    count, group = connected_components(graph,directed=False)
    if count < 900:
        return
    keep = group%6 == 0
    idx = np.cumsum(keep)-1
    m.replace(part['indices'],idx[tris[keep[tris[:,0]]]].reshape(-1,1))
    for i in part['attributes'].values():
        m.replace(i,m.arr(i)[keep])


def eyelids(m, body):
    # Lid and lashes share the same closure line, independently of the ten
    # editable face channels. Work relative to each model's eye, in metres.
    eyes = m.part('Eyes_Main')
    center = eyes[eyes[:,0]>0].mean(0)
    for name in (body, 'Lashes_Main'):
        part = m.parts[name]
        pos = m.part(name).copy()
        x = abs(pos[:,0])-center[0]
        y = pos[:,1]-center[1]
        factor = np.clip((.018-abs(x))/.006,0,1)
        if name==body:
            factor *= np.clip((.012-abs(y))/.007,0,1)*np.clip((pos[:,2]-center[2]-.003)/.004,0,1)
        delta = np.zeros_like(pos)
        delta[:,1] = (-.0022-.07*x-y)*factor
        delta[:,2] = .0019*factor
        accessors = m.doc['accessors']
        idx = len(accessors)
        accessors.append(accessors[part['attributes']['POSITION']].copy())
        m.replace(idx,delta)
        targets = part.setdefault('targets',[])
        targets.append({'POSITION':idx})
        mesh = m.doc['meshes'][next(n['mesh'] for n in m.nodes if n['name']==name)]
        mesh.setdefault('weights',[]).append(0.)
        mesh.setdefault('extras',{}).setdefault('targetNames',[]).append('Blink')


def hands(m):
    # Do not edit shared channels in place. The exporter de-duplicates constant
    # finger rotations between Idle, Drive, Wave and Ride.
    def channel(clip, name, values):
        a = m.clips[clip]
        sampler = next(a['samplers'][c['sampler']] for c in a['channels']
                       if m.nodes[c['target']['node']]['name']==name and c['target']['path']=='rotation')
        acc = m.doc['accessors']
        acc.append(acc[sampler['output']].copy())
        sampler['output'] = len(acc)-1
        m.replace(sampler['output'],values)

    def unit(x):
        return x/np.linalg.norm(x)

    def direction_change(a,b):
        a,b = unit(a),unit(b)
        axis = np.cross(a,b)
        return Rotation.from_quat(np.r_[axis,1+a@b]).as_matrix()

    # Solve a two-link reach from shoulder to wrist. The shared handlebars
    # sit 1.109m above the road, 0.325m forward of the motor origin.
    skin = m.doc['skins'][0]
    bind = np.linalg.inv(m.arr(skin['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1))
    matrices = m.pose('Ride')[0] @ bind
    mats = dict(zip(m.joints,matrices))
    for side,sign in [('l',1),('r',-1)]:
        def joint(name):
            return mats[name+'_'+side][:3,3]
        shoulder,elbow,wrist = map(joint,('upperarm','lowerarm','hand'))
        a,b = elbow-shoulder,wrist-elbow
        dest = np.array([.300*sign,.756,.45])
        axis = unit(dest-shoulder)
        distance = np.linalg.norm(dest-shoulder)
        t = (a@a-b@b+distance**2)/(2*distance)
        pole = unit(a-(a@axis)*axis)
        mid = shoulder + t*axis + pole*np.sqrt(max(0,a@a-t*t))
        palm = unit(joint('middle_01')-wrist)
        across = sign*(joint('pinky_01')-joint('index_01'))
        x = unit(across-palm*(across@palm))
        hand = np.stack([x,np.cross(palm,x),palm])
        parent = mats['clavicle_'+side][:3,:3]
        for joint_name,delta in [('upperarm',direction_change(a,mid-shoulder)),
                                 ('lowerarm',direction_change(b,dest-mid)),('hand',hand)]:
            name = joint_name+'_'+side
            rot = delta @ mats[name][:3,:3]
            q = Rotation.from_matrix(parent.T @ rot).as_quat()
            n = len(m.channels('Ride')[name,'rotation'])
            channel('Ride',name,np.tile(q,(n,1)))
            parent = rot

    # Narrower frames share the same MPFB rest skeleton. Add gentle shoulder clearance only where needed.
    eye_height = m.part('Eyes_Main')[:,1].mean()
    if eye_height < 1.51:
        for clip, degrees in [('Idle',3.8),('Walk',2.8),('IdleTalk',3.6),('Sit',5.)]:
            pose = m.pose(clip) @ bind
            for side,sign in [('l',1),('r',-1)]:
                name = 'upperarm_'+side
                shoulder = pose[:,m.joints.index('clavicle_'+side),:3,:3]
                arm = pose[:,m.joints.index(name),:3,:3]
                spread = Rotation.from_euler('z',sign*degrees,degrees=True).as_matrix()
                q = Rotation.from_matrix(shoulder.transpose(0,2,1) @ spread @ arm).as_quat()
                for i in range(1,len(q)):
                    if q[i] @ q[i-1]<0:
                        q[i] *= -1
                count = len(m.channels(clip)[name,'rotation'])
                channel(clip,name,q if len(q)==count else q[[0,-1]])

    # Synthesized Idle/Walk/Jog/Sprint/Marshal already author exact local-X finger curl in Blender;
    # apply extra finger grip curl only to UAL1-retargeted clips here to avoid double-curling.
    for clip, amount in [('IdleTalk',.28),('Ride',1.42),('Drive',1.05),('Sit',.47)]:
        rotations = {joint:v.copy() for (joint,key),v in m.channels(clip).items() if key=='rotation'}
        for name, rot in rotations.items():
            digit = name.split('_')[0]
            strength = {'index':.78,'middle':.92,'ring':1.,'pinky':1.10}.get(digit)
            if strength:
                bend = [13,32,21][int(name.split('_')[1])-1]
                angle = bend*amount*strength
                channel(clip,name,(Rotation.from_quat(rot)*Rotation.from_euler('x',angle,degrees=True)).as_quat())


def polish(m):
    # Correct the one-frame hold at the loop boundary introduced by Blender's
    # frame 1 start. Reuse timestamps across channels exactly once.
    times = {s['input'] for a in m.clips.values() for s in a['samplers']}
    for i in times:
        t = m.arr(i)
        t -= float(t[0,0])
    shoes = 'Shoes_0' if 'HeroBody' in m.parts else 'Shoes_Main'
    for clip in ('Idle','IdleTalk','Walk','Jog','Sprint','Wave','Give','Interact','Marshal'):
        ch = m.channels(clip)
        if clip in ('Walk','Jog','Sprint','Idle','IdleTalk','Marshal'):
            for (_,key),v in ch.items():
                if len(v)<=2 or key=='scale':
                    continue
                if key=='rotation' and v[0] @ v[-1]<0:
                    v *= np.where(v[:,0:1]*v[0,0] < 0,-1,1)
                delta = v[0]-v[-1]
                if np.linalg.norm(delta)<.25:
                    v[-4:] += delta*np.array([.06,.28,.72,1])[:,None]
                if key=='rotation':
                    v /= np.linalg.norm(v,axis=1,keepdims=True)
        pose = m.pose(clip)
        low = m.skin(shoes, pose)[:,:,1].min(axis=1)
        pelvis = ch['pelvis','translation']
        # World up in the MPFB Root frame, preserve airborne phases.
        root = next(n for n in m.nodes if n['name']=='Root')
        up = Rotation.from_quat(root['rotation']).inv().apply([0,1,0])
        shift = np.full(len(pelvis),.003-low.min())
        if clip in ('Idle','IdleTalk','Walk','Wave','Give','Interact','Marshal') and len(pelvis)==len(low):
            shift = .003-low
        pelvis += shift[:,None]*up
    # Fit a socket in joint-local space from eye height and skull center.
    head = m.joints.index('head')
    skin = m.doc['skins'][0]
    inv = m.arr(skin['inverseBindMatrices']).reshape(-1,4,4)[head].T
    eye = m.part('Eyes_Main').mean(0)
    socket = inv @ np.r_[eye-[0,.013,.09],1]
    m.nodes[skin['joints'][head]].setdefault('children',[]).append(len(m.nodes))
    m.nodes.append(dict(name='HelmetSocket', translation=socket[:3].tolist(),
                        rotation=Rotation.from_matrix(inv[:3,:3]).as_quat().tolist()))
    # Relax parted lips over the teeth and soften brow contrast.
    body = 'HeroBody' if 'HeroBody' in m.parts else 'NPCBody'
    p = m.part(body)
    mouth = m.part('Teeth_Main').mean(0)
    x,y,z = (p-mouth).T
    lip = np.exp(-((x/.028)**2+((y-.003)/.012)**2))*np.clip((z-.011)/.009,0,1)
    p[:,1] -= .003*np.tanh((y-.003)*520)*lip
    m.part('Teeth_Main')[:,2] -= .002
    for key,part in m.parts.items():
        mat = m.doc['materials'][part['material']]
        pbr = mat['pbrMetallicRoughness']
        if key.startswith(('Top_', 'Bottom_', 'Suit_', 'Shoes_')):
            mat.update(doubleSided=True,alphaMode='OPAQUE')
        if key.startswith('Brow') and 'NPCBody' in m.parts:
            pbr['baseColorFactor'] = [.082,.058,.042,1]
        if key=='Eyes_Main':
            pbr['roughnessFactor'] = .06 if 'HeroBody' in m.parts else .20
        if key==body and 'metallicRoughnessTexture' not in pbr:
            pbr['roughnessFactor'] = .65
        elif key==body:
            pbr['roughnessFactor'] = 1.0
    fine_lashes(m)
    eyelids(m,body)
    if body=='HeroBody':
        tailor(m,eye[1]<1.5)
    if 'NPC_Hijab' in m.parts:
        hood(m)
        if 'Bottom_Main' in m.parts:
            p = m.part('Bottom_Main')
            u = np.clip((p[:,1]-.78)/.12,0,1)
            p[:,0] *= 1-.12*u
            p[:,2] += (.035-p[:,2])*.15*u
    if 'NPC_Helmet' in m.parts:
        p = m.part('NPC_Helmet')
        p[:,0] *= .863
        p[:,2] = .038+(p[:,2]-.053)*.83
        p[:,1] += .008
    hands(m)
    m.doc['asset'].setdefault('extras',{})['fitted']=True


def verify(m):
    assert len(m.clips)==12, len(m.clips)
    for name,part in m.parts.items():
        assert m.arr(part['indices']).max()<len(m.part(name))
        for attr in part['attributes']:
            assert np.isfinite(m.part(name,attr)).all()
        assert np.allclose(m.part(name,'WEIGHTS_0').sum(1),1,atol=.002)
    assert len(m.part('Lashes_Main')) < 4000
    ride = m.pose('Ride')
    bind = np.linalg.inv(m.arr(m.doc['skins'][0]['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1))
    for side,sign in [('l',1),('r',-1)]:
        i = m.joints.index('hand_'+side)
        wrist = (ride[:,i] @ bind[i])[:,:3,3]
        assert np.linalg.norm(wrist-[.30*sign,.756,.45],axis=1).max()<.025
    for clip in ('Idle','Walk','Jog','Sprint','Marshal'):
        feet = m.skin('Shoes_0' if 'HeroBody' in m.parts else 'Shoes_Main',m.pose(clip))
        low = feet[:,:,1].min(1)
        assert abs(low.min()-.003)<.002,(clip,low.min())
        if clip in ('Idle','Walk','Marshal'):
            assert low.max()<.01,(clip,low.max())


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--source',type=Path,default=OUT)
    parser.add_argument('--verify',action='store_true')
    parser.add_argument('--only',default='',help='Optional comma-separated filename stems')
    args = parser.parse_args()
    only = {s.strip() for s in args.only.split(',') if s.strip()}
    for file in sorted(args.source.glob('npc_*.glb')):
        if only and file.stem not in only:
            continue
        model = Model(file)
        if not args.verify and not model.doc['asset'].get('extras',{}).get('fitted'):
            polish(model)
            model.write(OUT/file.name)
            model = Model(OUT/file.name)
        verify(model)
        print(file.name,'OK')
