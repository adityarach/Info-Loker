"""Round low-poly garment silhouettes without changing UV islands or rig names."""
import argparse
from pathlib import Path
import numpy as np

from wardrobe import Tailor, OUT, verify


def normalise(a):
    return a / np.maximum(np.linalg.norm(a, axis=1, keepdims=True), 1e-9)


def refine(m, name):
    part = m.parts[name]
    attrs = part['attributes']
    p = m.part(name)
    tris = m.arr(part['indices']).reshape(-1,3).astype(int)
    edges, inverse = np.unique(np.sort(tris[:, [[0,1],[1,2],[2,0]]].reshape(-1,2), axis=1),
                               axis=0, return_inverse=True)
    i,j = edges.T
    # Share the projected edge between UV islands to avoid hairline cracks.
    xyz, ids = np.unique(p.round(5), axis=0, return_inverse=True)
    ids = ids.ravel()
    normal = np.zeros_like(xyz)
    np.add.at(normal, ids, m.part(name,'NORMAL'))
    n = normalise(normal)[ids]
    chord = p[j]-p[i]
    def projected(k):
        return (chord*n[k]).sum(1,keepdims=True)*n[k]
    correction = np.clip((projected(j)-projected(i))*.117, -.006,.006)
    mid = (p[i]+p[j])*.5 + correction
    points = np.vstack([p,mid])
    normals = np.vstack([n,normalise(n[i]+n[j])])
    # Roll a fine hem around open cuffs, neckline and waist. UV seams are
    # internal edges in the welded topology and receive no trim.
    unique, index = np.unique(np.sort(ids[edges],axis=1),axis=0,
                                      return_inverse=True)
    boundary = np.bincount(index.ravel()[inverse.ravel()],minlength=len(unique))==1
    border = np.r_[np.isin(ids, unique[boundary]),boundary[index.ravel()]]
    points[border] += normals[border]*.0013
    # Shallow folds at the shirt hem and the trouser knees.
    x,y,z = points.T
    h = m.part('Eyes_Main')[:,1].mean()/1.56
    height = y/h
    if name.startswith('Top'):
        weight = np.exp(-((height-1.0)/.108)**2)*np.clip((.20-abs(x))/.045,0,1)
    else:
        weight = np.exp(-((height-.48)/.105)**2)
    fold = np.sin(108*height + 16*x + 9*z)*weight
    points += .0023*fold[:,None]*normals
    normal_shift = np.zeros_like(normals)
    normal_shift[:,1] = -.17*weight*np.cos(108*height + 16*x + 9*z)
    attrs['POSITION']=m.put(points)
    attrs['NORMAL']=m.put(normalise(normals+normal_shift))

    def extend(a):
        return np.vstack([a,(a[i]+a[j])*.5])
    attrs['TEXCOORD_0'] = m.put(extend(m.part(name,'TEXCOORD_0')), 'VEC2')
    tint = np.ones_like(points)
    tint[border] *= .64
    tint *= 1 + .06*fold[:,None]
    attrs['COLOR_0']=m.put(tint)
    for shape in part['targets']:
        shape['POSITION']=m.put(extend(m.arr(shape['POSITION'])))

    # Combine influences by joint before retaining the four largest.
    weights = m.part(name,'WEIGHTS_0')
    bones = m.part(name,'JOINTS_0')
    total = np.zeros((len(edges),len(m.joints)))
    rows = np.arange(len(edges))[:,None]
    for k in (i,j):
        np.add.at(total,(rows,bones[k]),weights[k]*.5)
    order = np.argsort(-total,axis=1)[:,:4]
    w = total[rows,order]
    attrs['WEIGHTS_0'] = m.put(np.vstack([weights,w/w.sum(axis=1,keepdims=True)]),'VEC4')
    attrs['JOINTS_0'] = m.put(np.vstack([bones,order]),'VEC4',5123)
    a,b,c = tris.T
    ab,bc,ca = inverse.reshape(-1,3).T+len(p)
    indices = np.vstack([np.c_[a,ab,ca],np.c_[ab,b,bc],np.c_[ca,bc,c],np.c_[ab,bc,ca]])
    assert indices.max()<65536 and indices.max()<len(points)
    part['indices']=m.put(indices.reshape(-1,1),'SCALAR',5123)


def eyebrows(m, name):
    # Replace subpixel hair triangles with tapered surfaces fitted to the same
    # brow arches. Small strands on the edge were flickering under SMAA.
    source = m.part(name)
    points, colours, normals, faces = [], [], [], []
    for side in (-1, 1):
        v = source[source[:,0]*side>0]
        s = abs(v[:,0])
        for i,t in enumerate(np.linspace(0,1,49)):
            x = s.min()+t*np.ptp(s)
            region = v[abs(s-x)<.0026]
            center = np.median(region[:,1])
            depth = np.quantile(region[:,2],.85)
            height = np.ptp(np.quantile(region[:,1],[.06,.94]))* .435
            width = np.clip(min(.16+t*7,(1-t)*2.65),.1,1.)
            for j,h in enumerate(np.linspace(-1,1,7)):
                k = len(points)
                points.append([side*x,center+h*height*width,depth+.00065*(1-h*h)])
                normals.append([side*t*.42,h*.28,1.])
                shade = .28+1.45*abs(h)**2+.55*t**4
                colours.append([shade,shade*.77,shade*.65])
                if i and j:
                    pair = [[k-8,k-1,k],[k-8,k,k-7]]
                    faces.extend(pair if side==1 else [a[::-1] for a in pair])
    size = len(points)
    part = m.parts[name]
    part['attributes'] = dict(POSITION=m.put(points),NORMAL=m.put(normalise(np.array(normals))),
        JOINTS_0=m.put(np.tile([m.joints.index('head'),0,0,0],(size,1)),'VEC4',5123),
        WEIGHTS_0=m.put(np.tile([1.,0.,0.,0.],(size,1)),'VEC4'),COLOR_0=m.put(colours))
    part['indices']=m.put(np.array(faces).reshape(-1,1),'SCALAR',5123)


def collar(m):
    # Bring the loose crew neck in along both shoulders and raise the front seam.
    slot = 'Top_0' if m.part('Eyes_Main')[:,1].mean()>1.5 else 'Top_1'
    x,y,z = m.part(slot).T
    high = np.clip((y-y.max()+.168)/.103,0,1)
    inset = high*np.clip((.170-abs(x))/.067,0,1)
    x *= 1-.235*inset
    y += .027*inset*np.clip((z-.025)/.072,0,1)
    y -= .012*inset*np.clip((.055-z)/.052,0,1)
    z += (.026-z)*.115*inset

    # The sweater and track jacket share a ribbed collar. Clear the neck
    # all the way around the front, including its inside row of vertices.
    for key in ('Top_2','Top_4'):
        x,y,z = m.part(key).T
        collar = np.clip((y-y.max()+.095)/.052,0,1)*np.clip((.108-abs(x))/.043,0,1)
        front = np.clip((z-.008)/.044,0,1)
        z += .011*collar*front
        x *= 1+.082*collar
        y += .004*front*collar
        knit_band(m,key)


def knit_band(m,key):
    # Sew a rounded, skinned inner collar over the faceted neckline of the export.
    part = m.parts[key]
    attrs = part['attributes']
    count = len(m.part(key))
    female = m.part('Eyes_Main')[:,1].mean() < 1.5
    base = 1.342 if female else 1.417
    size = .94 if female else 1.
    segments = 48
    points, normals, uv, faces = [], [], [], []
    for row,(rise,width,depth,slope) in enumerate([
        (-.033,.084,.092,.05),(-.005,.080,.088,.16),
        (.020,.077,.088,.35),(.024,.074,.083,1.35),
        (.023,.061,.068,3.),(.008,.045,.042,1.3)]):
        for col in range(segments):
            theta = 2*np.pi*col/segments
            sn,cs = np.sin(theta), np.cos(theta)
            points.append([width*sn*size,base+rise-.007*cs,.019+depth*cs*size])
            normals.append([sn,slope,cs])
            uv.append([.5+.055*sn,.912+.003*row])
            if row:
                i = count + (row-1)*segments
                a,b = i+col,i+(col+1)%segments
                faces.extend([[a,b,b+segments],[a,b+segments,a+segments]])
    extension = dict(POSITION=points, NORMAL=normalise(np.array(normals)), TEXCOORD_0=uv,
                     JOINTS_0=np.tile([m.joints.index('neck_01'),m.joints.index('spine_03'),0,0],(len(points),1)),
                     WEIGHTS_0=np.tile([.55,.45,0,0],(len(points),1)),
                     COLOR_0=np.full((len(points),3),.82))
    for name,old in attrs.items():
        a = m.doc['accessors'][old]
        attrs[name]=m.put(np.vstack([m.arr(old),extension[name]]),a['type'],a['componentType'])
    part['indices']=m.put(np.vstack([m.arr(part['indices']),np.array(faces).reshape(-1,1)]),'SCALAR',5123)
    for target in part['targets']:
        target['POSITION']=m.put(np.vstack([m.arr(target['POSITION']),np.zeros_like(points)]))


if __name__=='__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--source',type=Path,default=OUT)
    for path in sorted(parser.parse_args().source.glob('hero_studio_*.glb')):
        model = Tailor(path)
        extras = model.doc['asset']['extras']
        if not extras.get('rolled_hems'):
            for name in ('Top_0','Top_1','Bottom_0','Bottom_2'):
                refine(model,name)
            extras['rolled_hems']=1
        if not extras.get('fitted_brows'):
            for name in ('Brow_0','Brow_1'):
                eyebrows(model,name)
            collar(model)
            extras['fitted_brows']=1
            verify(model)
            model.write(OUT/path.name)
        verify(Tailor(OUT/path.name))
        print(path.name, 'OK')
