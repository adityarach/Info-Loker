"""Refine the grounded street cast in bind space, preserving all skeleton and action IDs."""
from pathlib import Path
from io import BytesIO
import argparse
import copy
import struct
import json
import numpy as np
from PIL import Image
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from ground_cast import OUT, types
from street_cast import complexion


def face(data, tri, person):
    # Split vertex normals in the original mesh make cheek edges visible.
    # Weld positions first. Average joint influences by joint, never by slot.
    points, first, inv = np.unique(data["POSITION"].round(6), axis=0,
                                    return_index=True, return_inverse=True)
    tri = inv.ravel()[tri]
    n = len(points)
    graph = coo_matrix((np.ones(tri.size), (tri.ravel(), np.roll(tri, 1, axis=1).ravel())), (n, n))
    count, component = connected_components(graph, directed=False)
    joints = data["JOINTS_0"][first]
    weights = np.zeros((n, int(joints.max())+1))
    np.add.at(weights, (np.arange(n)[:, None], joints), data["WEIGHTS_0"][first])
    # The source nose is a detached solid. Form it directly on the face below.
    for k in range(count):
        patch = points[component == k]
        if patch[:, 2].min() > .14 and abs(patch[:, 0]).max() < .024:
            tri = tri[component[tri[:, 0]] != k]
    used, tri = np.unique(tri.ravel(), return_inverse=True)
    tri = tri.reshape(-1, 3)
    v, weights = points[used].astype(float), weights[used]
    for _ in range(2):
        # Share edge midpoints to keep the surface watertight.
        edges = np.stack((tri, np.roll(tri, -1, axis=1)), axis=2).reshape(-1, 2)
        edges, index = np.unique(np.sort(edges, axis=1), axis=0, return_inverse=True)
        a, b, c = tri.T
        ab, bc, ca = index.reshape(-1, 3).T + len(v)
        tri = np.concatenate([np.column_stack(t) for t in (
            (a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca))])
        v = np.vstack((v, v[edges].mean(1)))
        weights = np.vstack((weights, weights[edges].mean(1)))
        left, right = tri.ravel(), np.roll(tri, 1, axis=1).ravel()
        mat = coo_matrix((np.ones(len(left)), (left, right)), (len(v), len(v))).tocsr()
        mat = mat + mat.T
        count = np.maximum(1, mat.sum(axis=1).A)
        mask = np.clip((v[:, 2:3]-.065)/.055, 0, 1)*np.clip((v[:, 1:2]-1.55)/.05, 0, 1)
        for factor in [.51, .39, -.21]:
            v += mask*factor*((mat @ v)/count - v)

    female = person.startswith(("woman", "ibu"))
    older = person in ("bapak_peci", "man_worker")
    x, y, z = v.T*1000
    u = abs(x)
    def bell(cx, cy, w, h):
        return np.exp(-((u-cx)/w)**2-((y-cy)/h)**2)
    mask = np.clip((z-95)/39, 0, 1)
    # Malar fat pads, brow ridge, orbital rim and shallow lids.
    form = (3.2*bell(43,1658,25,17) + 2.4*bell(38,1709,24,10)
            - 3.8*bell(35,1685,23,17) + 3.3*bell(35,1685,13,7)
            + 1.1*bell(34,1678,13,3) - 0.8*bell(36,1694,11,2))
    # Nasion, dorsum, tip, alae, philtrum and chin. Keep material and
    # topology continuous from the bridge down to the upper lip.
    width = 11.1 if older else 9.6
    form += (11.0*bell(0,1669,width,25) + (14.0 if female else 16.5)*bell(0,1648,11,9)
             + 6.6*bell(11,1643,6,5.7) - 1.8*bell(8,1639,3,2)
             + 1.4*bell(4,1629,2.8,6) + 3.8*bell(6,1619,14,4)
             + 4.3*bell(0,1610,17,4) - 2.4*bell(0,1599,19,4)
             + (4 if older else 2)*bell(0,1587,23,11))
    x *= 1 + mask*bell(52,1612,36,33)*(.065 if older else .025)
    v = np.column_stack((x, y, z+mask*form))*.001
    # Skin-only UV border avoids mirrored features on the rear of the neck.
    uv = np.column_stack((.5+x/280, np.where(z>86,np.clip((1820-y)/280,.005,.996),.996)))
    f = v[tri]
    cross = np.cross(f[:,1]-f[:,0], f[:,2]-f[:,0])
    normal = np.zeros_like(v)
    for idx in tri.T:
        np.add.at(normal,idx,cross)
    normal /= np.maximum(np.linalg.norm(normal,axis=1,keepdims=True),1e-10)
    j = weights.argsort(1)[:, -4:][:,::-1]
    w = np.take_along_axis(weights,j,1)
    w /= w.sum(1,keepdims=True)
    assert len(v)<65535 and np.isfinite(w).all() and j.shape[1]==4
    return dict(POSITION=v,NORMAL=normal,TEXCOORD_0=uv,WEIGHTS_0=w,JOINTS_0=j),tri


def cloth(person, top):
    # Cloth is sampled in metres in the bind pose. The weave deforms with
    # the garment, including during arm swings and the motorcycle pose.
    y, x = np.mgrid[1.62:.92:384j,-.64:.64:640j] if top else np.mgrid[1.09:.02:512j,-.64:.64:640j]
    u = abs(x)
    grain = np.random.default_rng(42).normal(0,.018,x.shape)
    value = .946+grain+.014*np.sin((x+y)*1330)
    def ridge(distance, spread):
        return np.exp(-(distance/spread)**2)
    if top:
        for h in [1.076,1.116,1.176,1.252]:
            line = y - h - .025*np.sin(x*17+h*21)
            value += (.024*ridge(line-.01,.012)-.075*ridge(line,.008))*ridge(u-.115,.098)
        value -= .11*ridge(u-.164,.028)
        value -= .14*ridge(y-1.452+.16*u,.013)
        if person=="man_casual":
            value -= .34*ridge(x,.003)
            value += .04*ridge(u-.005,.002)
            value -= .28*ridge(y-1.058,.003)
            value -= .19*ridge(u-.123+(y-1.108)*.67,.004)*ridge(y-1.121,.063)
            value -= .098*ridge(y-1.033,.019)*(.5+.5*np.cos(1190*x))
    else:
        value -= .15*ridge(u-.164,.006)
        value -= .11*ridge(y-.992,.009)
        value += .042*ridge(u-.095,.045)*ridge(y-.805,.15)
        crease = y-.548+.015*np.sin(57*x)
        value -= .13*ridge(crease,.012)
    raw = np.clip(value*255,0,255).astype('u1')
    buf=BytesIO()
    Image.fromarray(np.repeat(raw[:,:,None],3,axis=2)).save(buf,format="PNG")
    return buf.getvalue()


def convert(path):
    original = path.read_bytes()
    size = struct.unpack_from("<I",original,12)[0]
    g = json.loads(original[20:20+size])
    if g['asset']['extras'].get('tailored'):
        return
    assert g['asset']['extras']['street_cast']
    binary = bytearray(original[28+size:])
    person = path.stem.removesuffix('_anim')
    def view(raw):
        views = g['bufferViews']
        views.append(dict(buffer=0,byteOffset=len(binary),byteLength=len(raw)))
        binary.extend(raw)
        binary.extend(bytes(-len(binary)%4))
        return len(views)-1

    def read(i):
        a = g['accessors'][i]
        v = g['bufferViews'][a['bufferView']]
        dtype = types[a['componentType']]
        return np.frombuffer(binary,dtype,count=v['byteLength']//np.dtype(dtype).itemsize,
                             offset=v.get('byteOffset',0)+a.get('byteOffset',0)).reshape(a['count'],-1).copy()

    def replace(i, values):
        a = g['accessors'][i]
        values = np.asarray(values,dtype=types[a['componentType']])
        a.update(bufferView=view(values.tobytes()),byteOffset=0,count=len(values))
        if 'min' in a:
            a.update(min=values.min(0).tolist(),max=values.max(0).tolist())

    def texture(raw):
        g['images'].append(dict(bufferView=view(raw),mimeType='image/png'))
        g['textures'].append(dict(source=len(g['images'])-1))
        return dict(index=len(g['textures'])-1)

    skin = next(m for m in g['materials'] if m['name']=='Skin')['pbrMetallicRoughness']
    tone = {'man_worker':.76, 'man_casual2':.82, 'woman_worker':.88, 'woman_casual':1.08,
            'bapak_peci':.93,'man_suit':.92}.get(person,1.)
    rgb = np.asarray(skin['baseColorFactor'][:3])*tone*.91
    skin.update(baseColorFactor=[*rgb,1.],roughnessFactor=.65)
    fabric = {}
    for mesh in g['meshes']:
        for p in mesh['primitives']:
            mat = g['materials'][p['material']]
            name = mat['name']
            ix = p['attributes']
            if name=='Complexion':
                data,tri = face({k:read(i) for k,i in ix.items()},read(p['indices']).reshape(-1,3),person)
                for k,v in data.items():
                    replace(ix[k],v)
                replace(p['indices'],tri.reshape(-1,1))
                raw = complexion(rgb, person.startswith(('woman','ibu')),person in ('man_worker','bapak_peci'),sum(person.encode()))
                pbr=mat['pbrMetallicRoughness']
                image=g['textures'][pbr['baseColorTexture']['index']]['source']
                g['images'][image]['bufferView']=view(raw)
                pbr['roughnessFactor']=.77
            elif mesh['name'].endswith(('_Body','_Legs')) and name!='Skin':
                top = mesh['name'].endswith('_Body')
                if top not in fabric:
                    fabric[top] = texture(cloth(person,top))
                x,y,_ = read(ix['POSITION']).T
                uv = np.stack([.5+x/1.28,(1.62-y)/.7 if top else (1.09-y)/1.07],axis=1)
                replace(ix['TEXCOORD_0'],np.clip(uv,.001,.999))
                woven = copy.deepcopy(mat)
                woven['name'] = name+'_fabric'
                woven['pbrMetallicRoughness'].update(baseColorTexture=fabric[top],roughnessFactor=.86)
                p['material'] = len(g['materials'])
                g['materials'].append(woven)
    g['asset']['extras']['tailored']=1
    # Drop superseded buffers so another set of eyes/textures is never uploaded.
    active = {a['bufferView'] for a in g['accessors']} | {im['bufferView'] for im in g['images']}
    indices = {old:i for i,old in enumerate(sorted(active))}
    compact=bytearray()
    for i in indices:
        v = g['bufferViews'][i]
        start = v.get('byteOffset',0)
        v['byteOffset']=len(compact)
        compact.extend(binary[start:start+v['byteLength']])
        compact.extend(bytes(-len(compact)%4))
    g['bufferViews']=[g['bufferViews'][i] for i in indices]
    for a in g['accessors']+g['images']:
        a['bufferView']=indices[a['bufferView']]
    g['buffers'][0]['byteLength']=len(compact)
    meta=json.dumps(g,separators=(',',':')).encode()
    meta+=b' '*(-len(meta)%4)
    header=struct.pack('<4sIII4s',b'glTF',2,28+len(meta)+len(compact),len(meta),b'JSON')
    (OUT/path.name).write_bytes(header+meta+struct.pack('<I4s',len(compact),b'BIN\0')+compact)
    print(person,len(compact))


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source',type=Path,default=OUT)
    for model in sorted(parser.parse_args().source.glob('*_anim.glb')):
        convert(model)
